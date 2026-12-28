//! Fake endpoint only. No driver, host playback, or recording.
use super::*;
use crate::audio::{Packet, WAVERR_STILLPLAYING};
use std::sync::mpsc::Sender;
mod menu;

#[derive(Debug, PartialEq, Eq)]
enum Notice {
    Open,
    Reset,
    Write(i16),
    Close,
}

#[derive(Default)]
struct Sink {
    notices: Option<Sender<Notice>>,
    fault: bool,
    reset_error: bool,
    close_error: bool,
    held: bool,
    prepared: usize,
    writes: usize,
}

impl Sink {
    fn notify(&self, event: Notice) {
        if let Some(report) = &self.notices {
            let _ = report.send(event);
        }
    }
}

impl Device for Sink {
    fn prepare(&mut self, _: &Packet) -> u32 {
        self.prepared += 1;
        assert!(self.prepared <= CAPACITY);
        0
    }
    fn write(&mut self, p: &Packet) -> u32 {
        if self.fault {
            return 1;
        }
        self.writes += 1;
        self.notify(Notice::Write(p.pcm[0]));
        0
    }
    fn unprepare(&mut self, _: &Packet) -> u32 {
        if self.held {
            return WAVERR_STILLPLAYING;
        }
        self.prepared -= 1;
        0
    }
    fn reset(&mut self) -> u32 {
        self.held = false;
        self.notify(Notice::Reset);
        u32::from(self.reset_error)
    }
    fn close(&mut self) -> u32 {
        assert_eq!(self.prepared, 0);
        self.notify(Notice::Close);
        u32::from(self.close_error)
    }
}

#[test]
fn expired_after_prepare_releases_the_unsent_packet_without_playback() {
    let mut q = Queue::new(Sink::default());
    assert!(!q.submit_if(&[17, 23], || false));
    assert_eq!((q.device.prepared, q.device.writes, q.next), (0, 0, 0));
    assert!(!q.failed);
    assert!(q.submit_if(&[22, 33], || true));
    assert_eq!((q.device.prepared, q.device.writes, q.next), (1, 1, 1));
}

#[test]
fn age_limit_and_pause_during_open_discard_stale_batches() {
    let epoch = AtomicU64::new(0);
    let mut route = Route::new();
    let t = Instant::now();
    let old = Batch::new(0, t, &[11, 22]);
    route.accept(&old, &epoch, || t, &mut || {
        epoch.store(1, Ordering::Release);
        Some(Sink::default())
    });
    let mut never = || panic!("unexpected reopen");
    route.accept(&old, &epoch, || t, &mut never);
    let fresh = Batch::new(1, t, &[33, 44]);
    route.accept(
        &fresh,
        &epoch,
        || t + MAX_AGE + Duration::from_nanos(1),
        &mut never,
    );
    assert_eq!(route.queue.as_ref().unwrap().device.writes, 0);
    let new = Batch::new(1, t + MAX_AGE, &[55, 66]);
    route.accept(&new, &epoch, || t + 2 * MAX_AGE, &mut never);
    assert_eq!(route.queue.as_ref().unwrap().device.writes, 1);
    epoch.store(STOP, Ordering::Release);
    route.accept(&new, &epoch, || t + 2 * MAX_AGE, &mut never);
    assert_eq!(route.queue.as_ref().unwrap().device.writes, 1);
}

#[test]
fn absence_fault_and_stall_back_off_without_replaying() {
    let epoch = AtomicU64::new(0);
    let t = Instant::now();
    let mut route = Route::<Sink>::new();
    let mut attempts = 0;
    for ms in 0..=2000 {
        let now = t + Duration::from_millis(ms);
        let batch = Batch::new(0, now, &[ms as i16, 0]);
        route.accept(&batch, &epoch, || now, &mut || {
            attempts += 1;
            match ms {
                0 => None,
                1000 => Some(Sink {
                    fault: true,
                    ..Default::default()
                }),
                2000 => Some(Sink {
                    held: true,
                    ..Default::default()
                }),
                _ => panic!("unbounded retry"),
            }
        });
    }
    assert_eq!(attempts, 3);
    let q = route.queue.as_ref().unwrap();
    assert_eq!(q.device.writes, 1);
    assert_eq!(q.slots[0].packet.pcm[0], 2000);
    for ms in 2001..2254 {
        let now = t + Duration::from_millis(ms);
        route.accept(
            &Batch::new(0, now, &[1, 2]),
            &epoch,
            || now,
            &mut || panic!(),
        );
    }
    assert_eq!(route.queue.as_ref().unwrap().device.writes, CAPACITY);
    let now = t + Duration::from_millis(2254);
    route.accept(
        &Batch::new(0, now, &[3, 4]),
        &epoch,
        || now,
        &mut || panic!(),
    );
    assert!(route.queue.is_none());
    assert_eq!(route.loss, Some(now));
}

#[test]
fn uncertain_close_blocks_successors() {
    let epoch = AtomicU64::new(0);
    let t = Instant::now();
    let mut route = Route::new();
    route.accept(&Batch::new(0, t, &[7, 8]), &epoch, || t, &mut || {
        Some(Sink {
            reset_error: true,
            close_error: true,
            ..Default::default()
        })
    });
    epoch.store(1, Ordering::Release);
    route.accept(&Batch::new(1, t, &[]), &epoch, || t, &mut || panic!());
    assert!(route.queue.is_none());
    assert_eq!(epoch.load(Ordering::Acquire), STOP);
    let late = t + 2 * RETRY;
    route.accept(
        &Batch::new(1, late, &[1, 2]),
        &epoch,
        || late,
        &mut || panic!(),
    );
}

#[test]
fn slow_opener_never_holds_the_producer_or_plays_queued_pre_pause_audio() {
    let (observations, rx) = mpsc::channel();
    let (resume, gate) = mpsc::channel();
    let limit = Duration::from_secs(5);
    let mut audio = Audio::spawn(move || {
        observations.send(Notice::Open).unwrap();
        gate.recv_timeout(limit).unwrap();
        Some(Sink {
            notices: Some(observations.clone()),
            ..Default::default()
        })
    })
    .unwrap();
    audio.submit(&[11, 0]);
    assert_eq!(rx.recv_timeout(limit).unwrap(), Notice::Open);
    audio.submit(&[12, 0]);
    audio.submit(&[13, 0]);
    audio.submit(&[14, 0]);
    audio.clear();
    resume.send(()).unwrap();
    assert_eq!(rx.recv_timeout(limit).unwrap(), Notice::Reset);
    audio.submit(&[42, 0]);
    assert_eq!(rx.recv_timeout(limit).unwrap(), Notice::Write(42));
    drop(audio);
    assert_eq!(rx.recv_timeout(limit).unwrap(), Notice::Reset);
    assert_eq!(rx.recv_timeout(limit).unwrap(), Notice::Close);
    assert!(rx.try_recv().is_err());
}
