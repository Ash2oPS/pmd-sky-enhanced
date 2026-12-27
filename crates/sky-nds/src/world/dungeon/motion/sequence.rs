//! An animation step is not the same as a sprite frame ID. A WAN can
//! reuse identical artwork several times at different offsets and durations.
use super::{half, heap, word};

pub(super) struct Sequence<'a> {
    pub start: u32,
    pub steps: &'a [[u8; 12]],
    pub duration: u16,
}

impl<'a> Sequence<'a> {
    pub(super) fn read(ram: &'a [u8], header: &[u8], animation: u8, direction: u8) -> Option<Self> {
        // Only groups whose clock and provenance were observed. Group 4
        // is species-specific. It never inherits a guessed action name.
        if !matches!(animation, 0 | 1 | 4 | 6 | 7) {
            return None;
        }
        Self::parse(ram, header, animation, direction)
    }

    /// The two-piece 4-bit attack only supplies a disk, never a Motion.
    pub(super) fn contact(ram: &'a [u8], header: &[u8], direction: u8) -> Option<Self> {
        Self::parse(ram, header, 2, direction)
    }

    fn parse(ram: &'a [u8], header: &[u8], animation: u8, direction: u8) -> Option<Self> {
        if direction >= 8 || u16::from(animation) >= half(header, 12) {
            return None;
        }
        let at = usize::from(animation) * 8;
        let groups = heap(ram, word(header, 8), at + 8)?;
        if half(groups, at + 4) != 8 || half(groups, at + 6) != 0 {
            return None;
        }
        let directions = heap(ram, word(groups, at), 32)?;
        let start = word(directions, usize::from(direction) * 4);
        let mut duration = 0;
        for i in 0..=32 {
            let frame = heap(ram, start.checked_add(i * 12)?, 12)?;
            if frame[0] == 0 {
                let steps = heap(ram, start, i as usize * 12)?.as_chunks::<12>().0;
                return (duration > 0).then_some(Self {
                    start,
                    steps,
                    duration,
                });
            }
            duration += u16::from(frame[0]);
        }
        None
    }

    /// Check both the pointer/countdown and elapsed-time clocks. A final
    /// held step has zero ticks left, while the last visible tick is D-1.
    pub(super) fn clock(&self, c: &[u8]) -> Option<(usize, u16)> {
        if self.start != word(c, 0x48)
            || half(c, 4) != 1
            || half(c, 0x62) != 0
            || !matches!(
                word(c, 0),
                0x0231_8000 | 0x0231_8800 | 0x0231_a000 | 0x0231_a800
            )
        {
            return None;
        }
        let advance = word(c, 0x4c).checked_sub(self.start)?;
        if advance == 0 || !advance.is_multiple_of(12) {
            return None;
        }
        let index = advance as usize / 12 - 1;
        let step = self.steps.get(index)?;
        let remaining = half(c, 6);
        if half(step, 2) != half(c, 0x3a)
            || word(step, 4) != word(c, 0x20)
            || word(step, 8) != word(c, 0x24)
            || remaining > u16::from(step[0])
            || (remaining == 0 && (index + 1 != self.steps.len() || half(c, 0) & 0x2000 == 0))
        {
            return None;
        }
        let with_delay = self.steps[..=index]
            .iter()
            .map(|s| u16::from(s[0]))
            .sum::<u16>()
            - remaining;
        let clock = half(c, 12)
            .checked_add(half(c, 10))?
            .checked_sub(half(c, 8))?;
        (with_delay == clock).then_some((index, clock))
    }

    /// A dirty controller has announced its next step. Restrict possible
    /// uploaded instructions to the previous three ticks. A step may reuse
    /// the exact same picture with different body and disk displacements.
    pub(super) fn uploaded(&self, c: &[u8]) -> Option<impl Iterator<Item = (usize, u16)> + '_> {
        let (now, time) = self.clock(c)?;
        let range = if half(c, 0) & 0x800 != 0 {
            now.saturating_sub(3)..now
        } else {
            now..now + 1
        };
        let resident = half(c, 0x3c);
        Some(range.filter_map(move |i| {
            let end = self.interval(i)?.end;
            (half(&self.steps[i], 2) == resident && time < end + 3)
                .then_some((i, time.min(end - 1)))
        }))
    }

    pub(super) fn interval(&self, index: usize) -> Option<core::ops::Range<u16>> {
        let d = u16::from(self.steps.get(index)?[0]);
        let start = self.steps[..index]
            .iter()
            .map(|s| u16::from(s[0]))
            .sum::<u16>();
        Some(start..start + d)
    }
}
