//! No device or packet ownership crosses threads. The producer can drop a
//! late batch, but it never waits on the device or resubmits old samples.
use super::{CAPACITY, Device, Queue, SAMPLES, format, native};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
    mpsc::{self, Receiver, SyncSender},
};
use std::time::{Duration, Instant};
#[cfg(test)]
mod tests;

const RETRY: Duration = Duration::from_secs(1);
const MAX_AGE: Duration = Duration::from_millis(34);
const STALLED: Duration = Duration::from_millis(250);
const STOP: u64 = u64::MAX;

struct Batch {
    epoch: u64,
    at: Instant,
    count: usize,
    samples: [i16; SAMPLES],
}

impl Batch {
    fn new(epoch: u64, at: Instant, data: &[i16]) -> Self {
        let mut batch = Self {
            epoch,
            at,
            count: data.len(),
            samples: [0; SAMPLES],
        };
        batch.samples[..data.len()].copy_from_slice(data);
        batch
    }
}

struct Route<D: Device> {
    queue: Option<Queue<D>>,
    epoch: u64,
    loss: Option<Instant>,
    busy: Option<Instant>,
}

impl<D: Device> Route<D> {
    fn new() -> Self {
        Self {
            queue: None,
            epoch: 0,
            loss: None,
            busy: None,
        }
    }

    fn retire(&mut self, shared: &AtomicU64, now: impl Fn() -> Instant) {
        if let Some(mut q) = self.queue.take()
            && !q.shutdown()
        {
            // Unknown ownership: never accumulate more failed handles/headers.
            shared.store(STOP, Ordering::Release);
        }
        self.loss = Some(now());
        self.busy = None;
    }

    fn accept(
        &mut self,
        batch: &Batch,
        shared: &AtomicU64,
        now: impl Fn() -> Instant,
        open: &mut impl FnMut() -> Option<D>,
    ) {
        let epoch = shared.load(Ordering::Acquire);
        if epoch == STOP {
            return;
        }
        if self.epoch != epoch {
            self.epoch = epoch;
            self.busy = None;
            if let Some(q) = &mut self.queue {
                q.clear();
                if q.failed {
                    self.retire(shared, now);
                    return;
                }
            }
        }
        if batch.epoch != epoch
            || batch.count == 0
            || self
                .loss
                .is_some_and(|lost| batch.at.saturating_duration_since(lost) < RETRY)
            || now().saturating_duration_since(batch.at) > MAX_AGE
        {
            return;
        }
        if self.queue.is_none() {
            let Some(device) = open() else {
                self.loss = Some(now());
                return;
            };
            self.queue = Some(Queue::new(device));
            self.loss = None;
        }
        // Opening can cross a pause or take longer than the entire playout
        // budget. The original batch is not eligible after either event.
        let at = now();
        if shared.load(Ordering::Acquire) != epoch
            || at.saturating_duration_since(batch.at) > MAX_AGE
        {
            return;
        }
        if let Some(queue) = &mut self.queue {
            if queue.submit_if(&batch.samples[..batch.count], || {
                shared.load(Ordering::Acquire) == epoch
                    && now().saturating_duration_since(batch.at) <= MAX_AGE
            }) {
                self.busy = None;
            } else if queue.failed
                || at.saturating_duration_since(*self.busy.get_or_insert(at)) >= STALLED
            {
                self.retire(shared, now);
            }
        }
    }
}

pub struct Audio {
    tx: SyncSender<Batch>,
    epoch: Arc<AtomicU64>,
    finished: Receiver<()>,
}

impl Audio {
    /// Begin silently. Unsupported rates or a failed worker launch leave the
    /// player muted. The first active batch requests the default device.
    pub fn open(rate: u32) -> Option<Self> {
        let pcm = format(rate)?;
        Self::spawn(move || native::Output::open(&pcm))
    }

    fn spawn<D: Device>(mut open: impl FnMut() -> Option<D> + Send + 'static) -> Option<Self> {
        let (tx, rx) = mpsc::sync_channel(2);
        let (done, finished) = mpsc::sync_channel(1);
        let epoch = Arc::new(AtomicU64::new(0));
        let shared = Arc::clone(&epoch);
        std::thread::Builder::new()
            .name("sky-wave".into())
            .spawn(move || {
                let mut route = Route::new();
                while let Ok(batch) = rx.recv() {
                    route.accept(&batch, &shared, Instant::now, &mut open);
                    if shared.load(Ordering::Acquire) == STOP {
                        break;
                    }
                }
                drop(route);
                let _ = done.send(());
            })
            .ok()?;
        Some(Self {
            tx,
            epoch,
            finished,
        })
    }

    pub fn submit(&mut self, samples: &[i16]) {
        let epoch = self.epoch.load(Ordering::Acquire);
        if epoch == STOP || !samples.len().is_multiple_of(2) {
            return;
        }
        let now = Instant::now();
        let first = samples.len().saturating_sub(CAPACITY * SAMPLES);
        for data in samples[first..].chunks(SAMPLES) {
            if self.tx.try_send(Batch::new(epoch, now, data)).is_err() {
                break;
            }
        }
    }

    /// Invalidate already queued samples immediately. Wake the worker even if
    /// the game is paused. If the channel is full it already has a wakeup.
    pub fn clear(&mut self) {
        let previous = self
            .epoch
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_add(1));
        if let Ok(n) = previous {
            let _ = self.tx.try_send(Batch::new(n + 1, Instant::now(), &[]));
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.epoch.store(STOP, Ordering::Release);
        let _ = self.tx.try_send(Batch::new(STOP, Instant::now(), &[]));
        // Shutdown only. A wedged driver cannot indefinitely block exit.
        // The worker still owns all of its storage if this timeout expires.
        let _ = self.finished.recv_timeout(Duration::from_millis(100));
    }
}
