//! This clock only switches two presentation images. It must not simulate
//! missing time while the player is in another window.
use sky_nds::selection::{BOTTOM_WIDTH, Menu, SLEEP_HEIGHT, SLEEP_Y, TOP_WIDTH};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Clock {
    stamp: u64,
    phase: usize,
    elapsed: Duration,
    previous: Option<Instant>,
}

impl Clock {
    fn sample(&mut self, now: Instant, active: bool, ms: [u32; 2]) -> usize {
        let last = self.previous.take();
        if active {
            self.previous = Some(now);
            if let Some(t) = last {
                self.elapsed += now.saturating_duration_since(t);
                let period = Duration::from_millis(u64::from(ms[self.phase]));
                if self.elapsed >= period {
                    self.phase ^= 1;
                    let remainder = self.elapsed - period;
                    self.elapsed = if remainder < Duration::from_millis(ms[self.phase].into()) {
                        remainder
                    } else {
                        Duration::ZERO
                    };
                }
            }
        }
        self.phase
    }
}

#[derive(Default)]
pub(super) struct Animation {
    clock: Clock,
    displayed: usize,
    band: Vec<u32>,
}

impl Animation {
    pub fn prepare(&mut self, menu: &Menu) {
        let stamp = menu.sleep_revision();
        if stamp != self.clock.stamp {
            self.clock = Clock {
                stamp,
                ..Clock::default()
            };
        }
        self.displayed = 0;
        if stamp != 0 {
            self.band.resize(BOTTOM_WIDTH * SLEEP_HEIGHT, 0);
        }
    }

    pub fn advance(
        &mut self,
        menu: &Menu,
        now: Instant,
        active: bool,
        single: bool,
        top: &mut [u32],
        bottom: &mut [u32],
    ) -> bool {
        let Some(ms) = menu.sleep_ms() else {
            return false;
        };
        let phase = self.clock.sample(now, active, ms);
        if !active || phase == self.displayed || !menu.draw_sleep(phase, &mut self.band) {
            return false;
        }
        let (target, width) = if single {
            (top, TOP_WIDTH)
        } else {
            (bottom, BOTTOM_WIDTH)
        };
        let x = (width - BOTTOM_WIDTH) / 2;
        for (y, row) in self.band.as_chunks::<BOTTOM_WIDTH>().0.iter().enumerate() {
            let at = (SLEEP_Y + y) * width + x;
            target[at..at + BOTTOM_WIDTH].copy_from_slice(row);
        }
        self.displayed = phase;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_sleep_only_advances_while_focused() {
        let mut clock = Clock::default();
        let now = Instant::now();
        let mut sample =
            |ms, active| clock.sample(now + Duration::from_millis(ms), active, [501, 585]);
        for (ms, active, expected) in [
            (0, true, 0),
            (500, true, 0),
            (501, true, 1),
            (1085, true, 1),
            (1086, true, 0),
            (1586, true, 0),
            (1587, false, 0),
            (60000, false, 0),
            (60001, true, 0),
            (60002, true, 1),
        ] {
            assert_eq!(sample(ms, active), expected)
        }
    }
}
