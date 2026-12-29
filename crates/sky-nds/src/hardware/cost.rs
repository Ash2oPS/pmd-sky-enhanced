//! Opt-in test counters. No wall time is read in a regular build.
//! Sample different phases in different bus slices so a child timer never
//! contributes to its parent's duration. Report inclusive estimates separately.
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Part {
    Nine,
    Seven,
    Devices,
    Mix,
    Card,
    Clock,
    Scanout,
}

const STRIDE: u8 = 251;

#[derive(Default, Clone, Copy)]
pub(crate) struct Total {
    pub count: u64,
    pub ns: u64,
}
impl Total {
    fn push(&mut self, ns: u64) {
        self.count += 1;
        self.ns += ns;
    }
}

#[derive(Default)]
pub(crate) struct Counts {
    pub slices: u64,
    pub phases: [Total; 7],
    pub ai: Total,
    pub busy: Total,
    pub pages: Vec<u64>,
}

#[derive(Default)]
pub(crate) struct Meter {
    cursor: u8,
    pub dungeon: bool,
    pub counts: Option<Box<Counts>>,
}

impl Meter {
    pub fn enabled(offset: u8) -> Self {
        Self {
            cursor: offset % STRIDE,
            counts: Some(Box::new(Counts {
                pages: vec![0; 1024],
                ..Counts::default()
            })),
            ..Self::default()
        }
    }

    #[inline]
    pub fn advance(&mut self) {
        if let Some(counts) = &mut self.counts {
            counts.slices += 1;
            self.cursor = (self.cursor + 1) % STRIDE;
            if self.cursor == Part::Clock as u8 {
                let t = Instant::now();
                counts.phases[Part::Clock as usize].push(t.elapsed().as_nanos() as u64);
            }
        }
    }

    #[inline]
    pub fn start(&self, part: Part) -> Option<Instant> {
        (self.counts.is_some() && (part == Part::Scanout || self.cursor == part as u8))
            .then(Instant::now)
    }

    #[inline]
    pub fn stop(&mut self, part: Part, start: Option<Instant>) {
        if let Some(start) = start {
            let ns = start.elapsed().as_nanos() as u64;
            self.counts.as_mut().unwrap().phases[part as usize].push(ns);
        }
    }

    #[inline]
    pub fn nine(&mut self, sample: Option<(u32, u64, Instant)>, retired: u64) {
        if let Some((pc, before, start)) = sample {
            let ns = start.elapsed().as_nanos() as u64;
            let counts = self.counts.as_mut().unwrap();
            counts.phases[Part::Nine as usize].push(ns);
            if retired == before {
                return;
            }
            counts.busy.push(ns);
            let page = pc.wrapping_sub(crate::boot::MAIN) >> 12;
            if let Some(bin) = counts.pages.get_mut(page as usize) {
                *bin += 1;
            }
            // First PC of an active ARM9 slice. These EU ranges identify
            // candidate decisions, not a call tree or all AI work.
            if self.dungeon
                && matches!(pc, 0x022f_9b50..0x022f_9ba0 | 0x0230_8d6c..0x0230_9068 |
                    0x0230_f388..0x0230_fbd8 | 0x0231_a2e0..0x0231_aec0 | 0x0231_b300..0x0231_b70c)
            {
                counts.ai.push(ns);
            }
        }
    }
}
