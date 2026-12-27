//! A silent, bounded marker experiment. No samples, sound device, game or assets.
//! The deterministic scheduler measures modeled time. The threaded check only
//! tests delivery and generation changes, never real-time suitability of mpsc.
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError, sync_channel};
use std::thread;

const CAPACITY: usize = 960;
const BURST_MS: u32 = 4;
const NORMAL: u32 = 2; // speed in half units
const SOURCE_PER_MS: u32 = 48; // synthetic marker rate, independent of the DS clock

#[derive(Debug, Clone, Copy)]
struct Marker {
    epoch: u32,
    serial: u64,
}

#[derive(Default)]
struct Pull {
    read: usize,
    retired: usize,
    closed: bool,
}

// All queue work in one modeled callback, including stale data, is bounded.
// std::sync::mpsc has no real-time guarantee. This is a lab transport only.
fn pull(
    rx: &Receiver<Marker>,
    wanted: usize,
    expected: Option<u32>,
    mut deliver: impl FnMut(Marker),
) -> Pull {
    let mut batch = Pull::default();
    while batch.read < wanted && batch.read + batch.retired < CAPACITY {
        match rx.try_recv() {
            Ok(marker) if expected.is_some_and(|epoch| marker.epoch != epoch) => {
                batch.retired += 1;
            }
            Ok(marker) => {
                deliver(marker);
                batch.read += 1;
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                batch.closed = true;
                break;
            }
        }
    }
    batch
}

#[derive(Default, Debug)]
struct Stats {
    offered: usize,
    peak: usize,
    rejected: usize,
    retired: usize,
    delivered: usize,
    stale: usize,
    missing: usize,
    worst_shortfall: usize,
    last_serial: u64,
}

impl Stats {
    fn queued(&self) -> usize {
        self.offered - self.rejected - self.retired - self.delivered
    }
}

#[derive(Clone, Copy)]
struct Policy {
    pace: bool,
    invalidate: bool,
}

const CANDIDATE: Policy = Policy {
    pace: true,
    invalidate: true,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Playing,
    Paused,
    Unfocused,
}

struct Model {
    tx: SyncSender<Marker>,
    rx: Receiver<Marker>,
    policy: Policy,
    source: u64,
    epoch: u32,
    rate: u32,
    halves: u32,
    state: State,
    fraction: u32,
    demand: usize,
    stats: Stats,
}

impl Model {
    fn new(policy: Policy) -> Self {
        let (tx, rx) = sync_channel(CAPACITY);
        Self {
            tx,
            rx,
            policy,
            source: 0,
            epoch: 0,
            rate: 48_000,
            halves: NORMAL,
            state: State::Playing,
            fraction: 0,
            demand: 0,
            stats: Stats::default(),
        }
    }

    fn transition(&mut self, state: State, rate: u32, halves: u32) {
        assert!(matches!(rate, 44_100 | 48_000));
        assert!(matches!(halves, NORMAL | 3 | 4 | 6 | 8 | 16));
        if self.state != state || self.rate != rate {
            // Stopping or reopening the device cancels outstanding requests.
            // Speed changes alone do not shrink a pending callback.
            self.demand = 0;
            self.fraction = 0;
        }
        self.state = state;
        self.rate = rate;
        self.halves = halves;
        self.epoch += 1;
        if self.policy.invalidate {
            // Controller and producer are quiescent at this boundary. A late
            // producer still carrying the old epoch is checked again by pull.
            let removed = pull(&self.rx, CAPACITY, Some(self.epoch), |_| {
                panic!("new generation published before cutover")
            });
            self.stats.retired += removed.retired;
            assert_eq!(self.stats.queued(), 0);
        }
    }

    // One virtual millisecond. Every logical source marker counts, even when
    // output is muted. The paced variant selects IDs, never processes audio.
    fn produce_ms(&mut self, starved: bool) {
        if self.state == State::Paused {
            return;
        }
        let base = self.source;
        let generated = SOURCE_PER_MS * self.halves / NORMAL;
        self.source += u64::from(generated);
        if self.state == State::Unfocused {
            return;
        }
        self.fraction += self.rate;
        let frames = self.fraction / 1_000;
        self.fraction %= 1_000;
        self.demand += frames as usize;
        if starved {
            return;
        }
        let count = if self.policy.pace { frames } else { generated };
        for i in 1..=count {
            let marker = Marker {
                epoch: self.epoch,
                serial: base + u64::from(i * generated / count),
            };
            self.stats.offered += 1;
            match self.tx.try_send(marker) {
                Ok(()) => self.stats.peak = self.stats.peak.max(self.stats.queued()),
                Err(TrySendError::Full(_)) => self.stats.rejected += 1,
                Err(TrySendError::Disconnected(_)) => panic!("missing consumer"),
            }
        }
    }

    // True when this callback contained at least one current marker.
    fn callback(&mut self) -> bool {
        let wanted = std::mem::take(&mut self.demand);
        let epoch = self.epoch;
        let mut current = false;
        let stats = &mut self.stats;
        let batch = pull(
            &self.rx,
            wanted,
            self.policy.invalidate.then_some(epoch),
            |marker| {
                assert!(marker.serial > stats.last_serial);
                assert!(marker.serial <= self.source);
                stats.last_serial = marker.serial;
                if marker.epoch == epoch {
                    current = true;
                } else {
                    stats.stale += 1;
                }
            },
        );
        stats.delivered += batch.read;
        stats.retired += batch.retired;
        stats.missing += wanted - batch.read;
        stats.worst_shortfall = stats.worst_shortfall.max(wanted - batch.read);
        assert!(stats.queued() <= CAPACITY);
        current
    }

    fn run(&mut self, millis: u32) {
        for t in 1..=millis {
            self.produce_ms(false);
            if t.is_multiple_of(BURST_MS) {
                self.callback();
            }
        }
    }
}

#[derive(Debug, Default)]
struct Recovery {
    runs: u32,
    worst_ms: u32,
    peak: usize,
    final_debt: usize,
    stale: usize,
    rejected: usize,
    retired: usize,
    missing: usize,
    worst_shortfall: usize,
}

// Vary the transition phase relative to the device callback for each speed.
fn sweep(policy: Policy) -> Recovery {
    let mut result = Recovery::default();
    for halves in [3, 4, 6, 8, 16] {
        for phase in 0..BURST_MS {
            let mut probe = Model::new(policy);
            probe.transition(State::Playing, 48_000, halves);
            probe.run(80 + phase);
            probe.transition(State::Playing, 48_000, NORMAL);
            let mut first = None;
            let duration = 40 - phase;
            for ms in 1..=duration {
                probe.produce_ms(false);
                if (phase + ms).is_multiple_of(BURST_MS) && probe.callback() {
                    first.get_or_insert(ms);
                }
            }
            assert_eq!(
                probe.source,
                u64::from((80 + phase) * 24 * halves + duration * 48)
            );
            let stats = probe.stats;
            assert!(stats.peak <= CAPACITY);
            // Enough time at x1 has passed for every queued marker to come
            // from that new rate. Queue depth and source age must agree.
            assert_eq!(probe.source - stats.last_serial, stats.queued() as u64);
            result.runs += 1;
            result.worst_ms = result.worst_ms.max(first.expect("normal output stalled"));
            result.peak = result.peak.max(stats.peak);
            result.final_debt = result.final_debt.max(stats.queued());
            result.rejected += stats.rejected;
            result.retired += stats.retired;
            result.stale += stats.stale;
            result.missing += stats.missing;
            result.worst_shortfall = result.worst_shortfall.max(stats.worst_shortfall);
        }
    }
    result
}

// 600 consecutive speed intervals. Device demand follows a separate schedule.
fn repeated_switches() -> Stats {
    let mut probe = Model::new(CANDIDATE);
    let halves = [NORMAL, 3, 4, 6, 8, 16];
    for ms in 0..10_200 {
        if ms % 17 == 0 {
            probe.transition(State::Playing, 44_100, halves[(ms / 17) % halves.len()]);
        }
        probe.produce_ms(false);
        if matches!(ms % 10, 1 | 6 | 9) {
            // Callbacks after 2, 5 and 3 ms, always finishing on fresh data.
            assert!(probe.callback());
            assert_eq!(probe.stats.last_serial, probe.source);
            assert_eq!(probe.stats.queued(), 0);
        }
    }
    assert_eq!(probe.source, 100 * 17 * 24 * 39);
    assert_eq!(probe.stats.offered, 44_100 * 102 / 10);
    assert_eq!(probe.stats.rejected + probe.stats.stale, 0);
    assert_eq!(probe.stats.retired, probe.stats.missing);
    probe.stats
}

fn interruptions() -> Stats {
    let mut probe = Model::new(CANDIDATE);
    probe.run(7);
    probe.transition(State::Paused, 48_000, NORMAL);
    let at_pause = probe.source;
    probe.run(10_000);
    assert_eq!(probe.source, at_pause);
    assert_eq!(probe.stats.queued(), 0);
    probe.transition(State::Playing, 48_000, NORMAL);
    probe.run(7);
    assert!(probe.stats.last_serial > at_pause);
    probe.transition(State::Unfocused, 48_000, NORMAL);
    let delivered = probe.stats.delivered;
    probe.run(500);
    assert_eq!(probe.stats.delivered, delivered);
    assert_eq!(probe.source, at_pause + 507 * 48);
    probe.transition(State::Playing, 48_000, NORMAL);
    probe.run(7);
    probe.transition(State::Playing, 44_100, NORMAL);
    let prior = probe.stats.delivered;
    for _ in 0..100 {
        for period in [2, 5, 3] {
            for _ in 0..period {
                probe.produce_ms(false);
            }
            assert!(probe.callback());
        }
    }
    assert_eq!(probe.stats.delivered - prior, 44_100);
    probe.transition(State::Playing, 48_000, NORMAL);
    probe.run(4);
    assert_eq!(probe.stats.last_serial, probe.source);
    assert_eq!(probe.stats.queued(), 0);
    assert_eq!(
        probe.stats.stale + probe.stats.missing + probe.stats.rejected,
        0
    );
    probe.stats
}

fn faults() -> Stats {
    let mut probe = Model::new(CANDIDATE);
    for _ in 0..32 {
        probe.produce_ms(false);
        // No callback was requested while the consumer was suspended.
        probe.demand = 0;
    }
    assert_eq!(probe.stats.queued(), CAPACITY);
    assert_eq!(probe.stats.rejected, 32 * 48 - CAPACITY);
    probe.transition(State::Playing, 48_000, NORMAL);
    for _ in 0..BURST_MS {
        probe.produce_ms(true);
    }
    assert!(!probe.callback());
    assert_eq!(probe.stats.missing, 192);
    probe.run(4);
    assert_eq!(probe.stats.last_serial, probe.source);
    assert_eq!(probe.stats.queued(), 0);
    probe.stats
}

// The driver may block when the channel fills so every marker is exercised.
// The consumer uses only try_recv. No scheduling timing is inferred here.
fn concurrent() -> (usize, usize) {
    const FRESH: usize = 96_000;
    let (tx, rx) = sync_channel(CAPACITY);
    let (ready, start) = sync_channel(0);
    for serial in 1..=CAPACITY {
        tx.try_send(Marker {
            epoch: 1,
            serial: serial as u64,
        })
        .unwrap();
    }
    let consumer = thread::spawn(move || {
        let flushed = pull(&rx, 192, Some(2), |_| panic!("old data escaped"));
        assert_eq!(flushed.retired, CAPACITY);
        ready.send(()).unwrap();
        let mut read = 0;
        let mut retired = flushed.retired;
        loop {
            let batch = pull(&rx, 192, Some(2), |marker| {
                read += 1;
                assert_eq!(marker.epoch, 2);
                assert_eq!(marker.serial, (CAPACITY + 1 + read) as u64);
            });
            retired += batch.retired;
            if batch.closed {
                return (read, retired);
            }
            thread::yield_now();
        }
    });
    start.recv().unwrap();
    // Simulate one old publication that raced the generation change.
    tx.send(Marker {
        epoch: 1,
        serial: (CAPACITY + 1) as u64,
    })
    .unwrap();
    for serial in CAPACITY + 2..=CAPACITY + FRESH + 1 {
        tx.send(Marker {
            epoch: 2,
            serial: serial as u64,
        })
        .unwrap();
    }
    drop(tx);
    let result = consumer.join().unwrap();
    assert_eq!(result, (FRESH, CAPACITY + 1));
    result
}

fn main() {
    for pace in [false, true] {
        for invalidate in [false, true] {
            let result = sweep(Policy { pace, invalidate });
            println!("pace={pace} invalidate={invalidate} {result:?}");
            if pace && invalidate {
                assert_eq!(result.stale + result.rejected + result.final_debt, 0);
                assert!(result.worst_ms <= BURST_MS);
            }
        }
    }
    println!("repeated_switches {:?}", repeated_switches());
    println!("interruptions {:?}", interruptions());
    println!("faults {:?}", faults());
    let (fresh, retired) = concurrent();
    println!("threaded delivered={fresh} retired={retired}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_speed_overflows_and_leaks_old_data_without_a_cutover() {
        let negative = sweep(Policy {
            pace: false,
            invalidate: false,
        });
        // Independent queue-depth calculation in EXP-0010.
        assert_eq!(negative.rejected, 195_888);
        assert_eq!(negative.stale, 17_928);
        assert_eq!(negative.worst_ms, 23);
        assert_eq!(negative.final_debt, CAPACITY - 192);
    }

    #[test]
    fn pacing_and_epoch_invalidation_address_different_failures() {
        let paced = sweep(Policy {
            pace: true,
            invalidate: false,
        });
        let fenced = sweep(Policy {
            pace: false,
            invalidate: true,
        });
        let both = sweep(CANDIDATE);
        assert_eq!(paced.rejected, 0);
        assert!(paced.stale > 0);
        assert!(fenced.rejected > 0);
        assert_eq!(fenced.stale, 0);
        assert_eq!(both.runs, 20);
        assert_eq!(both.worst_ms, BURST_MS);
        assert_eq!(both.peak, 192);
        assert_eq!(both.rejected + both.stale + both.final_debt, 0);
        assert_eq!(both.retired, 5 * (48 + 96 + 144));
        assert_eq!(both.missing, both.retired);
        assert_eq!(both.worst_shortfall, 144);
    }

    #[test]
    fn repeated_switches_keep_fractional_demand_and_no_old_markers() {
        let stats = repeated_switches();
        assert_eq!(stats.peak, 220);
        // Count demand before the most recent speed change in each callback
        // interval independently of the queue, marker and fractional budget.
        let demand = |millis: usize| millis * 44_100 / 1_000;
        let mut missing = 0;
        let mut worst = 0;
        for start in (0..10_200).step_by(10) {
            for (a, b) in [(0, 2), (2, 7), (7, 10)] {
                let cutover = (start + b - 1) / 17 * 17;
                let lost = demand(cutover).saturating_sub(demand(start + a));
                missing += lost;
                worst = worst.max(lost);
            }
        }
        assert_eq!(stats.worst_shortfall, worst);
        assert_eq!(stats.missing, missing);
    }

    #[test]
    fn pause_focus_and_route_have_independent_effects() {
        assert_eq!(interruptions().retired, 3 * 144);
    }

    #[test]
    fn overload_and_starvation_recover_after_a_new_generation() {
        assert_eq!(faults().retired, CAPACITY);
    }

    #[test]
    fn late_publication_cannot_cross_the_generation_fence() {
        concurrent();
    }
}
