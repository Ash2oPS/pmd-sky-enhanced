//! Two observed sleep frames, with the original offsets, palettes and timing.
//! Ground props and characters use different WAN layouts. No animation may
//! substitute another species, nor borrow an unrelated scene's frame index.
use super::{Image, color, half, word};
use crate::{machine::Machine, world::portrait::px};

pub(super) struct Pose {
    dx: i32,
    dy: i32,
    body: Image,
}

impl Pose {
    pub(super) fn place(&self, image: &mut Image, x: i32, y: i32) {
        for (i, &pixel) in self.body.pixels.iter().enumerate() {
            if pixel != 0 {
                image.put(
                    x + self.dx + (i % self.body.width) as i32,
                    y + self.dy + (i / self.body.width) as i32,
                    pixel,
                );
            }
        }
    }
}

fn character<'a>(machine: &'a Machine, kind: u16, bank: &[u8]) -> Option<&'a [u8]> {
    machine.art_identity(kind)?;
    let table = machine.menu_file(b"BALANCE", b"monster.md")?;
    let index = half(table, 8 + 68 * usize::from(kind) + 16)?;
    let file = machine.menu_file(b"MONSTER", bank)?;
    let count = word(file, 4)?;
    if word(file, 0)? != 0 || count != 599 || index >= count {
        return None;
    }
    let at = word(file, 8 + index * 8)?;
    let len = word(file, 12 + index * 8)?;
    if at < 8 + count * 8 || !(32..=1_048_576).contains(&len) {
        return None;
    }
    file.get(at..at.checked_add(len)?)
}

struct Sprite<'a> {
    blob: &'a [u8],
    anim: &'a [u8],
    pictures: &'a [u8],
    images: usize,
    palette: &'a [u8],
}

impl<'a> Sprite<'a> {
    fn open(data: &'a [u8], kind: usize) -> Option<Self> {
        if !data.starts_with(b"SIR0") {
            return None;
        }
        let sub = data.get(word(data, 4)?..)?.get(..12)?;
        if half(sub, 8)? != kind {
            return None;
        }
        let anim = data.get(word(sub, 0)?..)?.get(..16)?;
        let bank = data.get(word(sub, 4)?..)?.get(..16)?;
        if half(bank, 10)? != 0 {
            return None;
        }
        let palette = data.get(word(bank, 4)?..)?.get(..16)?;
        if word(palette, 4)? != 0x10_0000 {
            return None;
        }
        let images = half(bank, 14)?;
        Some(Self {
            blob: data,
            anim,
            pictures: data.get(word(bank, 0)?..)?.get(..4 * images)?,
            images,
            palette: data.get(word(palette, 0)?..)?.get(..64)?,
        })
    }

    fn sequence(&self, group: usize, dir: usize) -> Option<&'a [u8]> {
        let d = self.blob;
        let groups = d.get(word(self.anim, 8)?..)?;
        if group >= half(self.anim, 12)? {
            return None;
        }
        let count = half(groups, group * 8 + 4)?;
        let index = match count {
            1 => 0,
            8 if dir < 8 => dir,
            _ => return None,
        };
        let dirs = d.get(word(groups, group * 8)?..)?.get(..count * 4)?;
        let seq = word(dirs, 4 * index)?;
        if seq < 16 {
            return None;
        }
        d.get(seq..)
    }

    fn parts(&self, step: &[u8], character: bool) -> Option<&'a [u8]> {
        let frame = half(step, 2)?;
        let start = word(self.anim, 0)?;
        let span = if character {
            word(self.anim, 4)?.checked_sub(start)?
        } else {
            4
        };
        if span > 4096 || frame * 4 >= span || !span.is_multiple_of(4) {
            return None;
        }
        let frames = self.blob.get(start..)?.get(..span)?;
        self.blob.get(word(frames, 4 * frame)?..)
    }

    fn piece(&self, step: &[u8], part: &[u8]) -> Option<Pose> {
        let y = half(part, 4)?;
        let x = half(part, 6)?;
        let pic = half(part, 0)?;
        if pic >= self.images || half(part, 8)? & 0xf000 != 0 {
            return None;
        }
        let size = x >> 14;
        let (width, height) = match y >> 14 {
            0 => (8 << size, 8 << size),
            1 => [(16, 8), (32, 8), (32, 16), (64, 32)][size],
            2 => [(8, 16), (8, 32), (16, 32), (32, 64)][size],
            _ => return None,
        };
        let packed = unpack(self.blob, word(self.pictures, pic * 4)?, width * height / 2)?;
        let mut pixels = vec![0; width * height];
        for line in 0..height {
            let v = if x & 0x2000 == 0 {
                line
            } else {
                height - 1 - line
            };
            for col in 0..width {
                let u = if x & 0x1000 == 0 {
                    col
                } else {
                    width - 1 - col
                };
                let at = (v / 8 * width / 8 + u / 8) * 32 + v % 8 * 4 + u % 8 / 2;
                let index = usize::from((packed[at] >> (4 * (u % 2))) & 15);
                if index != 0 {
                    pixels[line * width + col] = color(&self.palette[index * 4..]);
                }
            }
        }
        if pixels.iter().all(|&p| p == 0) {
            return None;
        }
        let dx = (x & 511) as i32 - 256 + i32::from(half(step, 4)? as i16);
        let dy = i32::from(part[4] as i8) + i32::from(half(step, 6)? as i16);
        if dx.abs() > 40 || dy.abs() > 40 {
            return None;
        }
        Some(Pose {
            dx,
            dy,
            body: Image { width, pixels },
        })
    }

    fn sleep(&self, group: usize, direction: usize) -> Option<Motion> {
        let seq = self.sequence(group, direction)?.get(..36)?;
        // EventSleep is only meaningful for the starters. Other actors may
        // have unrelated scripted actions in that slot. Verify both steps.
        if (seq[0], seq[12], seq[24]) != (30, 35, 0)
            && !(group == 5 && (seq[0], seq[12], seq[24]) == (35, 35, 0))
        {
            return None;
        }
        let read = |step: &[u8]| {
            let mut pieces = Vec::new();
            for part in self.parts(step, true)?.as_chunks::<10>().0.iter().take(4) {
                if pieces.is_empty() && half(part, 8)? & 0xf3ff != 0 {
                    return None;
                }
                pieces.push(self.piece(step, part)?);
                if half(part, 6)? & 0x800 != 0 {
                    return Some(pieces);
                }
            }
            None
        };
        Some(Motion {
            frames: [read(&seq[..12])?, read(&seq[12..24])?],
            ticks: [seq[0], seq[12]],
        })
    }
}

pub(super) struct Motion {
    frames: [Vec<Pose>; 2],
    pub ticks: [u8; 2],
}

impl Motion {
    pub fn draw(&self, phase: usize, image: &mut Image, x: i32, y: i32) {
        // Earlier OBJ records are in front where parts overlap.
        for piece in self.frames[phase].iter().rev() {
            piece.place(image, x, y);
        }
    }

    // Include both steps. Reframing on the second pose alone would make
    // the whole room appear to move when a character takes a breath.
    pub fn rows(&self) -> (i32, i32) {
        let mut min = i32::MAX;
        let mut max = i32::MIN;
        for part in self.frames.iter().flatten() {
            for (i, row) in part.body.pixels.chunks_exact(part.body.width).enumerate() {
                if row.iter().any(|&p| p != 0) {
                    min = min.min(i as i32 + part.dy);
                    max = max.max(i as i32 + part.dy)
                }
            }
        }
        (min, max)
    }
}

/// Prefer the original two bed poses. Evolved partners do not have this
/// cutscene group, but their own dungeon sheet contains the Sleep group.
fn original_sleep(machine: &Machine, kind: u16, direction: usize) -> Option<Motion> {
    if let Some(poses) = character(machine, kind, b"m_ground.bin")
        .and_then(|d| Sprite::open(d, 1))
        .and_then(|s| s.sleep(13, direction))
    {
        return Some(poses);
    }
    let raw = px::monster(character(machine, kind, b"monster.bin")?)?;
    Sprite::open(&raw, 1)?.sleep(5, direction)
}

pub(super) fn sleep(
    machine: &Machine,
    kind: u16,
    direction: usize,
    extra: Option<&dyn crate::selection::PartyArt>,
) -> Option<Motion> {
    let original = original_sleep(machine, kind, direction)?;
    if !machine.uses_portrait_standin(kind) {
        return Some(original);
    }
    let Some(art) = extra else {
        return Some(original);
    };
    // Only substitute a complete Sleep pair. Keep the existing clock, bed
    // positions and camera. Never borrow a walk pose or another form.
    let pose = |frame: u8| {
        let d = art.drawing(crate::video::presentation::Action {
            kind,
            member: None,
            animation: 5,
            direction: direction as u8,
            frame,
            frames: 2,
            elapsed: u16::from(original.ticks[0]) * u16::from(frame),
            duration: original.ticks.into_iter().map(u16::from).sum(),
        })?;
        if !(1..=64).contains(&d.width)
            || !(1..=64).contains(&d.height)
            || d.pixels.len() != d.width * d.height * 4
            || !(-40..=40).contains(&d.anchor_x)
            || !(-40..=40).contains(&d.anchor_y)
        {
            return None;
        }
        let pixels: Vec<_> = d
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| u32::from_le_bytes(*p))
            .collect();
        if pixels.iter().all(|&p| p == 0) || pixels.iter().any(|&p| p != 0 && p >> 24 != 255) {
            return None;
        }
        Some(vec![Pose {
            dx: -d.anchor_x,
            dy: -d.anchor_y,
            body: Image {
                width: d.width,
                pixels,
            },
        }])
    };
    if let (Some(first), Some(second)) = (pose(0), pose(1)) {
        return Some(Motion {
            frames: [first, second],
            ticks: original.ticks,
        });
    }
    Some(original)
}

pub(super) fn bedding(machine: &Machine, night: bool) -> Option<[Pose; 2]> {
    let name = if night {
        b"h02p99c1.wan"
    } else {
        b"h02p99a1.wan"
    };
    let sprite = Sprite::open(machine.menu_file(b"GROUND", name)?, 0)?;
    let step = sprite.sequence(0, 0)?.get(..12)?;
    let parts = sprite.parts(step, false)?.get(..20)?;
    if half(parts, 6)? & 0x800 != 0 || half(parts, 16)? & 0x800 == 0 {
        return None;
    }
    Some([
        sprite.piece(step, &parts[..10])?,
        sprite.piece(step, &parts[10..])?,
    ])
}

// Assemble a single packed texture. Empty runs have no payload. Reject gaps,
// trailing runs, partial tiles and pointers outside this image.
fn unpack(data: &[u8], mut at: usize, bytes: usize) -> Option<Vec<u8>> {
    if !(32..=2048).contains(&bytes) {
        return None;
    }
    let mut dst = vec![0; bytes];
    let mut n = 0;
    for _ in 0..=64 {
        let row = data.get(at..)?.get(..12)?;
        let offset = word(row, 0)?;
        let len = word(row, 4)?;
        if len == 0 {
            return (n == bytes).then_some(dst);
        }
        if len > bytes - n || !len.is_multiple_of(32) {
            return None;
        }
        if offset != 0 {
            dst[n..n + len].copy_from_slice(data.get(offset..)?.get(..len)?);
        }
        n += len;
        at += 12;
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::{
        machine::Machine,
        selection::PartyArt,
        video::presentation::{Action, Drawing, DungeonArt},
    };

    struct Markers(bool);

    impl PartyArt for Markers {
        fn refresh(&mut self) -> bool {
            false
        }
        fn portrait(&self, _: u16, _: u8, _: &mut [u32]) -> bool {
            false
        }
    }

    impl DungeonArt for Markers {
        fn drawing(&self, a: Action) -> Option<Drawing<'_>> {
            assert!(a.member.is_none() && a.animation == 5 && a.frames == 2);
            assert!(matches!(a.direction, 2 | 6) && a.elapsed < a.duration);
            if self.0 && a.frame == 1 {
                return None;
            }
            Some(Drawing {
                width: 1,
                height: 1,
                anchor_x: 0,
                anchor_y: 1,
                pixels: if a.frame == 0 {
                    &[0, 2, 4, 255]
                } else {
                    &[1, 3, 5, 255]
                },
            })
        }
    }

    #[test]
    #[ignore = "requires a verified local image"]
    fn private_families_use_complete_sleep_pairs_only() {
        let m = Machine::new(crate::families::tests::source().with_families().unwrap());
        for kind in (537..=551).chain(1137..=1151) {
            for direction in [2, 6] {
                let native = super::sleep(&m, kind, direction, None).expect("native sleep missing");
                let partial = super::sleep(&m, kind, direction, Some(&Markers(true))).unwrap();
                let full = super::sleep(&m, kind, direction, Some(&Markers(false))).unwrap();
                assert_eq!(native.ticks, full.ticks);
                assert_eq!(native.rows(), partial.rows());
                assert_eq!(full.rows(), (-1, -1));
                for (i, color) in [0xff040200, 0xff050301].into_iter().enumerate() {
                    let render = |motion: &super::Motion| {
                        let mut image = super::Image {
                            width: 128,
                            pixels: vec![0; 128 * 128],
                        };
                        motion.draw(i, &mut image, 64, 64);
                        image.pixels
                    };
                    assert!(render(&native) == render(&partial));
                    assert_eq!(render(&full)[128 * 63 + 64], color);
                }
            }
        }
    }

    #[test]
    fn sparse_images_must_end_at_the_explicit_size() {
        let mut body = [0; 64];
        body[4] = 32;
        assert_eq!(super::unpack(&body, 0, 32), Some(vec![0; 32]));
        assert!(super::unpack(&body, 0, 64).is_none());
        body[0] = 33;
        assert!(super::unpack(&body, 0, 32).is_none());
        body[0] = 32;
        body[32] = 11;
        assert_eq!(super::unpack(&body, 0, 32).unwrap()[0], 11);
        body[16] = 32;
        assert!(super::unpack(&body, 0, 32).is_none());
    }
}
