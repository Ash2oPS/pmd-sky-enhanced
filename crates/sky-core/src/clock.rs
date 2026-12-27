//! Integer scheduling. One logical tick is the nominal NTR video period,
//! not a promise that game logic advances every video period.
use std::time::Duration;

pub const BUS_HZ: u128 = 33_513_982;
pub const FRAME_CYCLES: u128 = 2_130 * 263;
const COST: u128 = FRAME_CYCLES * 2 * 1_000_000_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Speed {
    #[default]
    Normal = 2,
    OneAndHalf = 3,
    Double = 4,
    Triple = 6,
    Quadruple = 8,
    Eightfold = 16,
}

impl Speed {
    pub const ALL: [Self; 6] = [
        Self::Normal,
        Self::OneAndHalf,
        Self::Double,
        Self::Triple,
        Self::Quadruple,
        Self::Eightfold,
    ];
    pub fn halves(self) -> u8 {
        self as u8
    }
}

#[derive(Default, Debug)]
pub struct Clock {
    credit: u128,
    paused: bool,
}

impl Clock {
    /// Feed elapsed foreground time once. Accrued ticks keep their old rate.
    /// Drain backlog with zero elapsed time, preserving every logical step.
    pub fn due(&mut self, elapsed: Duration, speed: Speed, limit: u32) -> u32 {
        if self.paused {
            return 0;
        }
        let scaled = elapsed.as_nanos() * BUS_HZ * u128::from(speed.halves());
        self.credit = self.credit.saturating_add(scaled);
        let steps = (self.credit / COST).min(u128::from(limit));
        self.credit -= steps * COST;
        steps as u32
    }

    /// The caller must reset its wall-time baseline on resume.
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn pending(&self) -> u128 {
        self.credit / COST
    }
}

/// Independent presentation cadence. Coalesces only *presentation* work.
/// One caller owns each output. No sleep, device, or simulation dependencies.
#[derive(Debug)]
pub struct Presentation {
    hz: u16,
    phase: u128,
    attached: bool,
}

impl Presentation {
    pub fn new(hz: u16) -> Option<Self> {
        (1..=480).contains(&hz).then_some(Self {
            hz,
            phase: 0,
            attached: true,
        })
    }
    pub fn attach(&mut self, attached: bool) {
        self.attached = attached;
        self.phase = 0;
    }
    /// Number of opportunities, not a count of physical screen refreshes.
    pub fn advance(&mut self, elapsed: Duration) -> u64 {
        if !self.attached {
            return 0;
        }
        let total = self.phase + elapsed.as_nanos() * u128::from(self.hz);
        self.phase = total % 1_000_000_000;
        (total / 1_000_000_000).min(u64::MAX as u128) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_cycle_vectors_keep_fractional_credit() {
        for (rate, ticks, cycles) in [
            (Speed::Normal, 215_373, 534_330u128),
            (Speed::OneAndHalf, 323_060, 521_400),
            (Speed::Eightfold, 1_722_991, 353_310),
        ] {
            let mut clock = Clock::default();
            assert_eq!(clock.due(Duration::from_secs(3600), rate, u32::MAX), ticks);
            assert_eq!(clock.credit, cycles * 2_000_000_000);
        }
        let mut clock = Clock::default();
        let n = clock.due(Duration::from_nanos(333_333_333), Speed::Normal, 1000)
            + clock.due(Duration::from_nanos(666_666_667), Speed::OneAndHalf, 1000)
            + clock.due(Duration::from_secs(1), Speed::Eightfold, 1000);
        assert_eq!(n, 558);
        assert_eq!(clock.credit, 422_290_677_837_994);
    }

    #[test]
    fn exact_for_an_hour_even_with_jitter() {
        for speed in Speed::ALL {
            let mut clock = Clock::default();
            let mut left = 3_600_000_000_000u64;
            let mut count = 0u128;
            let mut jitter = 4u64;
            while left != 0 {
                jitter = jitter.wrapping_mul(48271).wrapping_add(1);
                let delta = left.min(1_000_000 + jitter % 70_000_000);
                count += u128::from(clock.due(Duration::from_nanos(delta), speed, 12));
                left -= delta;
            }
            assert_eq!(
                count + clock.pending(),
                3600 * BUS_HZ * u128::from(speed.halves()) / (2 * FRAME_CYCLES)
            );
        }
    }

    #[test]
    fn pause_and_change_rate_never_reprice_steps() {
        let mut clock = Clock::default();
        let first = clock.due(Duration::from_secs(1), Speed::Eightfold, 10);
        let debt = clock.pending();
        clock.pause(true);
        assert_eq!(clock.due(Duration::from_secs(3600), Speed::Normal, 10), 0);
        assert_eq!(clock.pending(), debt);
        clock.pause(false);
        let more = clock.due(Duration::ZERO, Speed::Normal, u32::MAX);
        assert_eq!(first + more, 478);
        assert_eq!(clock.due(Duration::from_secs(1), Speed::Normal, 100), 60);
    }

    #[test]
    fn separate_surfaces_have_no_catch_up_after_detach() {
        assert!(Presentation::new(0).is_none());
        let mut top = Presentation::new(120).unwrap();
        let mut bottom = Presentation::new(60).unwrap();
        assert_eq!(top.advance(Duration::from_millis(100)), 12);
        assert_eq!(bottom.advance(Duration::from_millis(100)), 6);
        bottom.attach(false);
        assert_eq!(top.advance(Duration::from_millis(100)), 12);
        assert_eq!(bottom.advance(Duration::from_millis(100)), 0);
        bottom.attach(true);
        assert_eq!(bottom.advance(Duration::from_millis(16)), 0);
        assert_eq!(bottom.advance(Duration::from_millis(1)), 1);
    }
}
