//! Nominal guest periods and independent display opportunities.
//!
//! One foreground thread supplies monotonic samples in nanoseconds from one
//! origin. Never credit a future presentation timestamp or a sleep request.
//! No host clock, allocation, I/O, waiting, input sampling or rendering here.

use crate::FRAME_CYCLES;

#[cfg(test)]
mod tests;

const SECOND_NS: u64 = 1_000_000_000;
pub(crate) const BUS_HZ: u64 = 33_513_982;
const PERIOD: u64 = FRAME_CYCLES as u64 * SECOND_NS;
const MAX_PENDING: u64 = 4;
const MAX_BATCH: u8 = 2;
const ONE_Q16: u32 = 1 << 16;

/// A local rational clock. The remainder is always strictly below the cost.
#[derive(Debug)]
struct Phase {
    last: u64,
    remainder: u64,
}

impl Phase {
    fn new(now_ns: u64) -> Self {
        Self {
            last: now_ns,
            remainder: 0,
        }
    }

    fn advance(&mut self, now_ns: u64, rate: u64, cost: u64) -> u64 {
        // A stale sample must not move the anchor backwards and double-credit
        // time at the next poll. All supported rates accrue <1 period/ns.
        let elapsed = now_ns.saturating_sub(self.last);
        self.last = self.last.max(now_ns);
        let credit = u128::from(elapsed) * u128::from(rate) + u128::from(self.remainder);
        self.remainder = (credit % u128::from(cost)) as u64;
        (credit / u128::from(cost)) as u64
    }

    fn wait(&self, rate: u64, cost: u64) -> u64 {
        (cost - self.remainder).div_ceil(rate)
    }
}

/// Work offered at one sample. Only a successful `Pacer::commit` retires work.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[must_use]
pub struct Pulse {
    /// Newly reserved steps. No more steps are offered while these are held.
    pub steps: u8,
    /// All whole steps still due at this sample, including reservations.
    pub pending: u8,
    /// Relative to the sample. Zero means work is due. Park while paused.
    pub wait_ns: u64,
    /// Excess wall-time periods excluded since the previous poll. No guest
    /// step, input or audio sequence number is advanced by this amount.
    pub rephased: u64,
}

/// One owner per machine, independent of how many displays observe it.
///
/// The first frame is due after one complete nominal guest period. Finish each
/// batch serially before sleeping. If execution fails after any side effect,
/// stop the session instead of replaying the failed command.
#[derive(Debug)]
pub struct Pacer {
    phase: Phase,
    on_pause: u64,
    pending: u8,
    offered: u8,
    history: u8,
    paused: bool,
}

impl Pacer {
    pub fn new(now_ns: u64) -> Self {
        Self {
            phase: Phase::new(now_ns),
            on_pause: 0,
            pending: 0,
            offered: 0,
            history: 0,
            paused: false,
        }
    }

    fn accrue(&mut self, now_ns: u64) -> u64 {
        let total = u64::from(self.pending) + self.phase.advance(now_ns, BUS_HZ, PERIOD);
        self.pending = total.min(MAX_PENDING) as u8;
        total.saturating_sub(MAX_PENDING)
    }

    /// Reserve up to two steps. Existing offers stay valid across a second
    /// poll. A long stall slows guest time instead of skipping guest steps.
    pub fn poll(&mut self, now_ns: u64) -> Pulse {
        let mut rephased = std::mem::take(&mut self.on_pause);
        if self.paused {
            self.phase.last = self.phase.last.max(now_ns);
            return Pulse {
                steps: 0,
                pending: self.pending,
                wait_ns: i64::MAX as u64,
                rephased,
            };
        }
        rephased += self.accrue(now_ns);
        let steps = if self.offered == 0 {
            self.offered = self.pending.min(MAX_BATCH);
            self.offered
        } else {
            0
        };
        Pulse {
            steps,
            pending: self.pending,
            wait_ns: if self.pending == 0 {
                self.phase.wait(BUS_HZ, PERIOD)
            } else {
                0
            },
            rephased,
        }
    }

    /// Nominal host deadline of the next reserved step, rounded toward the
    /// first nanosecond with sufficient credit. Sample before executing it.
    /// A display can use this timestamp without ever calling into the guest.
    pub fn reserved_ns(&self) -> Option<u64> {
        if self.offered == 0 {
            return None;
        }
        let excess = self.phase.remainder + u64::from(self.pending - 1) * PERIOD;
        Some(self.phase.last.saturating_sub(excess / BUS_HZ))
    }

    /// Acknowledge one successful guest frame after sampling its input once.
    /// Fails without mutation outside a live reservation.
    #[must_use]
    pub fn commit(&mut self) -> bool {
        if self.offered == 0 {
            return false;
        }
        self.offered -= 1;
        self.pending -= 1;
        self.history = (self.history + 1).min(2);
        true
    }

    /// Weight of the newer of the last two completed frames in Q16.
    /// 65536 selects only the newest frame. No prediction of future states.
    /// Call after committing the batch and keep independent history for cuts.
    pub fn alpha_q16(&self) -> u32 {
        if self.history < 2 || self.pending != 0 {
            return ONE_Q16;
        }
        ((u128::from(self.phase.remainder) << 16) / u128::from(PERIOD)) as u32
    }

    /// Close the last active interval at a guest frame boundary. Unused
    /// reservations become available again on resume. Never interrupt a step.
    pub fn pause(&mut self, now_ns: u64) {
        if !self.paused {
            self.on_pause += self.accrue(now_ns);
            self.offered = 0;
            self.paused = true;
        }
    }

    /// Keep earned credit, exclude the absence, and preserve the time origin.
    /// Repeated resume calls while active cannot erase foreground time.
    pub fn resume(&mut self, now_ns: u64) {
        if self.paused {
            self.phase.last = self.phase.last.max(now_ns);
            self.paused = false;
        }
    }
}

/// At most one submission opportunity, even after many missed deadlines.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[must_use]
pub struct DisplayPulse {
    pub present: bool,
    pub wait_ns: u64,
    pub missed: u64,
}

/// Optional software deadlines for a fixed-rate output. Use a separate
/// instance per display. Recreate it after detachment, suspend or a mode
/// change. For VRR use actual display callbacks directly, not this fallback.
#[derive(Debug)]
pub struct Cadence {
    phase: Phase,
    hz: u16,
}

impl Cadence {
    pub fn new(now_ns: u64, hz: u16) -> Option<Self> {
        (1..=480).contains(&hz).then_some(Self {
            phase: Phase::new(now_ns),
            hz,
        })
    }

    pub fn poll(&mut self, now_ns: u64) -> DisplayPulse {
        let rate = u64::from(self.hz);
        let count = self.phase.advance(now_ns, rate, SECOND_NS);
        DisplayPulse {
            present: count != 0,
            missed: count.saturating_sub(1),
            wait_ns: self.phase.wait(rate, SECOND_NS),
        }
    }
}
