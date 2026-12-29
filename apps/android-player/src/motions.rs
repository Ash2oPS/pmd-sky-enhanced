//! Validated local motion sheets. Only the original engine decides what is visible.
//! All file access, validation and index allocation precede the first request.
#![forbid(unsafe_code)]

use super::library::{Form, Forms, read_art};
use std::path::Path;

#[cfg(test)]
#[path = "motions/tests.rs"]
mod tests;

const MAX_BYTES: usize = 128 * 1024 * 1024;
const MAX_COUNT: usize = 20_000;
// One offset per eight variable-sized poses keeps the index small even for
// sheets with hundreds of one-pixel frames. Lookup skips at most seven poses.
const BLOCK: usize = 8;

#[derive(Clone, Copy)]
pub struct Request {
    pub animation: u8,
    pub direction: u8,
    pub frame: u8,
    pub frames: u8,
    pub elapsed: u16,
    pub duration: u16,
}

impl Request {
    // Each observed WAN step spans 1..=255 ticks. Even a delayed or held
    // display carries elapsed time strictly inside the visible step.
    fn valid(self) -> bool {
        if !(1..=32).contains(&self.frames)
            || self.frame >= self.frames
            || self.elapsed >= self.duration
        {
            return false;
        }
        let before = u16::from(self.frame);
        let remaining = u16::from(self.frames - self.frame);
        self.duration <= u16::from(self.frames) * 255
            && (before..(before + 1) * 255).contains(&self.elapsed)
            && (remaining..=remaining * 255).contains(&(self.duration - self.elapsed))
    }
}

#[derive(Clone, Copy)]
pub struct Pose<'a> {
    pub width: usize,
    pub height: usize,
    pub anchor_x: i32,
    pub anchor_y: i32,
    /// Straight 0xAARRGGBB in little-endian order, fully opaque or all-zero.
    pub pixels: &'a [u8],
}

impl<'a> Pose<'a> {
    fn take(bytes: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let (&[w, h, x, y], rest) = bytes.split_first_chunk::<4>()?;
        let width = usize::from(w);
        let height = usize::from(h);
        let (pixels, rest) = rest.split_at_checked(width * height * 4)?;
        Some((
            Self {
                width,
                height,
                anchor_x: i32::from(x as i8),
                anchor_y: i32::from(y as i8),
                pixels,
            },
            rest,
        ))
    }

    // The white anchor can lie outside the cropped ink. The smallest even
    // source cell containing both still has to fit the importer profile.
    fn minimum(extent: usize, anchor: i32) -> Option<usize> {
        let bound = (extent as i32).max(anchor + 1) - anchor.min(0);
        (extent > 0 && bound <= 128).then_some((bound as usize).next_multiple_of(2))
    }

    fn validate(self) -> Option<(usize, usize)> {
        let w = Self::minimum(self.width, self.anchor_x)?;
        let h = Self::minimum(self.height, self.anchor_y)?;
        let mut left = false;
        let mut right = false;
        for (y, row) in self.pixels.chunks_exact(self.width * 4).enumerate() {
            let mut opaque = false;
            for pixel in row.as_chunks::<4>().0 {
                if pixel[3] == 255 {
                    opaque = true;
                } else if *pixel != [0; 4] {
                    return None;
                }
            }
            if !opaque && (y == 0 || y + 1 == self.height) {
                return None;
            }
            left |= row[3] == 255;
            right |= row[row.len() - 1] == 255;
        }
        (left && right).then_some((w, h))
    }
}

struct Animation {
    key: (Form, u8),
    directions: u8,
    frames: u8,
    ends: u32,
    block: u32,
}

pub struct Motions {
    bytes: Vec<u8>,
    entries: Vec<Animation>,
    blocks: Vec<u32>,
    // Form zero is only permitted for a species with one known primary.
    unique: [u16; 493],
}

impl Motions {
    pub fn covers_team_form(&self, form: Form) -> bool {
        [0, 1, 6, 7]
            .into_iter()
            .all(|index| self.entry(form, index).is_some_and(|a| a.directions == 8))
    }

    pub fn open(root: &Path, forms: &Forms) -> Option<Self> {
        Self::parse(read_art(root, "motions.sky", MAX_BYTES)?, |form| {
            forms.valid(form)
        })
    }

    fn parse(bytes: Vec<u8>, valid: impl Fn(Form) -> bool) -> Option<Self> {
        if bytes.len() > MAX_BYTES {
            return None;
        }
        let input = bytes.strip_prefix(b"SKYMOTN1")?;
        let (header, mut input) = input.split_first_chunk::<4>()?;
        let count = u32::from_le_bytes(*header) as usize;
        // Minimum is an 8-byte key, one duration and a one-pixel pose.
        if !(1..=MAX_COUNT).contains(&count) || input.len() < count * 18 {
            return None;
        }
        let mut entries = Vec::<Animation>::new();
        entries.try_reserve_exact(count).ok()?;
        let mut blocks = Vec::new();
        let mut unique = [0; 493];
        for _ in 0..count {
            let (&[n0, n1, p0, p1, animation, rank, directions, frames], next) =
                input.split_first_chunk::<8>()?;
            let form = Form(u16::from_le_bytes([n0, n1]), u16::from_le_bytes([p0, p1]));
            let key = (form, animation);
            if !valid(form)
                || entries.last().is_some_and(|prev| prev.key >= key)
                || !matches!(animation, 0 | 1 | 4 | 6 | 7)
                || !(1..=3).contains(&rank)
                || !matches!(directions, 1 | 8)
                || !(1..=64).contains(&frames)
            {
                return None;
            }
            if form.1 == 0 {
                let primary = unique.get_mut(usize::from(form.0))?;
                if *primary == 0 {
                    *primary = (1..600).find(|&p| valid(Form(form.0, p)))?;
                }
            }
            let n = usize::from(frames);
            let d = usize::from(directions);
            let (times, next_poses) = next.split_at_checked(n * 2)?;
            let mut last = 0;
            for end in times.as_chunks::<2>().0 {
                let tick = u16::from_le_bytes(*end);
                if tick <= last {
                    return None;
                }
                last = tick;
            }
            // File and index caps keep both offsets well below u32::MAX.
            entries.push(Animation {
                key,
                directions,
                frames,
                ends: (bytes.len() - next.len()) as u32,
                block: blocks.len() as u32,
            });
            input = next_poses;
            blocks.try_reserve(d * n.div_ceil(BLOCK)).ok()?;
            let (mut width, mut height) = (0, 0);
            for _ in 0..d {
                for step in 0..n {
                    if step.is_multiple_of(BLOCK) {
                        blocks.push((bytes.len() - input.len()) as u32);
                    }
                    let (pose, rest) = Pose::take(input)?;
                    let (w, h) = pose.validate()?;
                    width = width.max(w);
                    height = height.max(h);
                    input = rest;
                }
            }
            if width * n > 4096 || width * n * height * d > 1_048_576 {
                return None;
            }
        }
        if !input.is_empty() {
            return None;
        }
        Some(Self {
            bytes,
            entries,
            blocks,
            unique,
        })
    }

    fn entry(&self, form: Form, animation: u8) -> Option<&Animation> {
        let lookup = |id| {
            let index = self
                .entries
                .binary_search_by_key(&(id, animation), |a| a.key)
                .ok()?;
            self.entries.get(index)
        };
        lookup(form).or_else(|| {
            if form.1 == 0 || *self.unique.get(usize::from(form.0))? != form.1 {
                return None;
            }
            lookup(Form(form.0, 0))
        })
    }

    /// Keep a proven step when counts agree. Otherwise project the nominal
    /// phase into the local cumulative ticks with an exclusive upper bound.
    pub fn pose(&self, form: Form, request: Request) -> Option<Pose<'_>> {
        if !request.valid() {
            return None;
        }
        let entry = self.entry(form, request.animation)?;
        if request.direction >= entry.directions {
            return None;
        }
        let count = usize::from(entry.frames);
        let step = if entry.frames == request.frames {
            usize::from(request.frame)
        } else {
            let start = entry.ends as usize;
            let times = self.bytes.get(start..start + 2 * count)?.as_chunks::<2>().0;
            let total = u32::from(u16::from_le_bytes(*times.last()?));
            let tick = (u32::from(request.elapsed) * total) / u32::from(request.duration);
            times.partition_point(|end| u32::from(u16::from_le_bytes(*end)) <= tick)
        };
        if step >= count {
            return None;
        }
        let block = entry.block as usize
            + usize::from(request.direction) * count.div_ceil(BLOCK)
            + step / BLOCK;
        let offset = *self.blocks.get(block)? as usize;
        let mut input = self.bytes.get(offset..)?;
        for _ in 0..step % BLOCK {
            input = Pose::take(input)?.1;
        }
        Some(Pose::take(input)?.0)
    }
}
