//! Match the submitted OAM and its live graphics *before* scanout. After
//! VBlank the game may already have reused both banks. Read only the
//! surviving pixels and their recorded object owners at that point.
use super::{Attr, Kind, Memory, Profile, cuts, profile, resident};
use crate::video::{HEIGHT, Video, WIDTH, memory::OBJ};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Impact,
    Wake,
    Bubble,
    Spray,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Glow {
    pub x: i32,
    pub y: i32,
    pub power: u8,
    /// Flux-weighted RGB, without alpha.
    pub color: u32,
    /// Inclusive width and height of the visible bright pixels.
    pub spread: (u8, u8),
    pub family: Family,
}

#[derive(Clone, Copy, Debug, Default)]
struct Part {
    owner: u8,
    x: u8,
    y: u8,
    w: u8,
    h: u8,
}

/// At most eight rectangles. The nine-part spray emits only from its
/// three tips. No texture, palette, pixel buffer or game pointer survives.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Witness {
    family: Family,
    pub strip: Option<(i32, i32)>,
    parts: [Part; 8],
}

// Profiles local to the light detector must not authorize border extension.
// The code includes priority and palette: 0x0f40 and 0x6f40 differ both in
// their shape and in the number of non-black palette entries.
fn descriptor(attr @ [a, b, code]: Attr) -> Option<(Family, Profile)> {
    use Family::*;
    let (family, size, opaque, indices) = match code {
        0x0e08 => (Wake, 8, 52, 3),
        0x0e0b => (Wake, 8, 24, 3),
        0x0f40 => (Wake, 8, 22, 3),
        0x0f41 => (Wake, 8, 49, 4),
        0x0f42 => (Wake, 16, 70, 4),
        0x0f44 => (Wake, 16, 104, 4),
        0x0f48 => (Bubble, 16, 112, 4),
        0x0f4a => (Bubble, 16, 15, 3),
        0x0f4c => (Bubble, 16, 13, 2),
        0x6f40 | 0x6f42 => return Some((Spray, profile(attr)?)),
        _ => return Some((Impact, profile(attr).filter(|p| p.kind == Kind::Impact)?)),
    };
    let allowed = if matches!(code, 0x0f4a | 0x0f4c) {
        0x31ff
    } else {
        511
    };
    if a & 0xff00 != 0x2000 || b & !allowed != if size == 16 { 0x4000 } else { 0 } {
        return None;
    }
    Some((
        family,
        Profile {
            kind: Kind::Impact,
            w: size,
            h: size,
            opaque,
            indices,
        },
    ))
}

pub(super) fn candidate(attr: Attr) -> bool {
    descriptor(attr).is_some()
}

fn origin([a, b, _]: Attr) -> (i32, i32) {
    (
        ((i32::from(b) + 256) & 511) - 256,
        ((i32::from(a) + 64) & 255) - 64,
    )
}

// A compact group shares one local coordinate chart, even when it crosses
// the edge. Reject a set straddling a hardware wrap far outside the panel.
fn wake(group: &[Attr]) -> bool {
    match group {
        [[_, _, 0x0e08]] => return true,
        // The small core and first wisp can straddle an unrelated actor.
        // Never sample the intervening owner.
        [core @ [_, _, 0x0e0b], gap, wisp @ [_, _, 0x0f40]] => {
            let (x, y) = origin(*core);
            let (u, v) = origin(*wisp);
            return !candidate(*gap) && (x - u).abs() <= 2 && (y - v).abs() <= 2;
        }
        [[_, _, 0x0f41], [_, _, 0x0f40]]
        | [[_, _, 0x0f42], [_, _, 0x0f41], [_, _, 0x0f40]]
        | [[_, _, 0x0f44], [_, _, 0x0f42], [_, _, 0x0f41]] => {}
        _ => return false,
    }
    let center = |a: Attr| {
        let (x, y) = origin(a);
        let half = if a[1] & 0x4000 == 0 { 4 } else { 8 };
        (x + half, y + half)
    };
    let (x, y) = center(group[0]);
    group[1..].iter().all(|&a| {
        let (u, v) = center(a);
        (x - u).abs() <= 10 && (y - v).abs() <= 10
    })
}

fn bubble(group: &[Attr]) -> bool {
    // All four flips must imply the same origin. The draw order changes
    // during the animation, as does the position of the satellites in OAM.
    let (ring, satellites) = match group.len() {
        4 => (group, &[][..]),
        5 => (&group[1..], &group[..1]),
        6 => (&group[..4], &group[4..]),
        _ => return false,
    };
    let code = ring[0][2];
    if !matches!(code, 0x0f4a | 0x0f4c) {
        return false;
    }
    let mut flips = 0;
    let mut anchor = None;
    for &a in ring {
        let flip = (a[1] >> 12) & 3;
        let (x, y) = origin(a);
        let base = (x - 16 * i32::from(flip & 1), y - 16 * i32::from(flip >> 1));
        if a[2] != code || anchor.replace(base).is_some_and(|p| p != base) {
            return false;
        }
        flips |= 1 << flip;
    }
    let Some((x, y)) = anchor else { return false };
    flips == 15
        && !matches!(satellites, [a, b] if a == b)
        && satellites.iter().all(|&a| {
            let (u, v) = origin(a);
            a[2] == 0x0f48 && (u - x - 8).abs() <= 20 && (v - y - 8).abs() <= 20
        })
}

fn spray(group: &[Attr], memory: &Memory) -> bool {
    if group.len() != 9 {
        return false;
    }
    let (x, y) = origin(group[0]);
    for (i, &a) in group.iter().enumerate() {
        let row = (i / 3) as i32;
        let column = i % 3;
        let code = if row < 2 { 0x6f40 } else { 0x6f42 };
        let pos = (x + 16 * column as i32, y + [0, 40, 16][column] - row * 6);
        if a[2] != code || origin(a) != pos {
            return false;
        }
    }
    // Same live silhouette for the dark head and bright tip. A recycled
    // texture with matching population counts alone is insufficient.
    let start = |a: Attr| usize::from(a[2] & 1023) * 128;
    let (head, tip) = (start(group[0]), start(group[6]));
    (0..256).all(|i| (memory.byte(OBJ[0], head + i) == 0) == (memory.byte(OBJ[0], tip + i) == 0))
}

/// The caller has already checked the floor, display, banks and complete
/// submitted prefix. Never consult a disabled slot beyond that prefix.
pub(super) fn observe(active: &[Attr], memory: &Memory) -> Option<Witness> {
    if active.len() > 128 {
        return None;
    }
    let first = active.iter().position(|&a| candidate(a))?;
    let last = active.iter().rposition(|&a| candidate(a))?;
    let group = &active[first..=last];
    let (family, head) = descriptor(group[0])?;
    let valid = match family {
        Family::Impact => group.len() <= 8 && cuts::bound_group(group, 0, head, memory),
        Family::Wake => wake(group),
        Family::Bubble => bubble(group),
        Family::Spray => spray(group, memory),
    };
    if !valid {
        return None;
    }
    let mut parts = [Part::default(); 8];
    let mut n = 0;
    for (i, &a) in group.iter().enumerate() {
        if group[0][2] == 0x0e0b && i == 1 {
            continue;
        }
        let (kind, p) = descriptor(a)?;
        // cuts::bound_group has already checked all secondary impact textures.
        let check = match family {
            Family::Impact => i == 0,
            Family::Wake => true,
            Family::Bubble | Family::Spray => !group[..i].iter().any(|b| b[2] == a[2]),
        };
        if kind != family || (check && !resident(memory, a, p, false)) {
            return None;
        }
        if family == Family::Spray && i < 6 {
            continue;
        }
        let (x, y) = origin(a);
        let (l, t) = (x.max(0), y.max(0));
        let (r, b) = ((x + p.w).min(WIDTH as i32), (y + p.h).min(HEIGHT as i32));
        if l < r && t < b {
            *parts.get_mut(n)? = Part {
                owner: 128 + (first + i) as u8,
                x: l as u8,
                y: t as u8,
                w: (r - l) as u8,
                h: (b - t) as u8,
            };
            n += 1;
        }
    }
    let strip = (family == Family::Spray).then(|| origin(group[0]));
    (n != 0).then_some(Witness {
        family,
        parts,
        strip,
    })
}

#[derive(Default)]
struct Ink {
    x: u32,
    y: u32,
    lit: u32,
    energy: u32,
    rgb: [u32; 3],
    bounds: [u32; 4],
}

impl Ink {
    fn sample(&mut self, part: Part, owners: &[u8], pixels: &[u32]) {
        let (x, y) = (u32::from(part.x), u32::from(part.y));
        for v in y..y + u32::from(part.h) {
            for u in x..x + u32::from(part.w) {
                let at = v as usize * WIDTH + u as usize;
                if owners[at] != part.owner {
                    continue;
                }
                let [b, g, r, _] = pixels[at].to_le_bytes().map(u32::from);
                let flux = (r + g + b).saturating_sub(395);
                if flux == 0 {
                    continue;
                }
                if self.lit == 0 {
                    self.bounds = [u, v, u, v];
                }
                let [l, t, right, bottom] = self.bounds;
                self.bounds = [l.min(u), t.min(v), right.max(u), bottom.max(v)];
                self.x += u;
                self.y += v;
                self.lit += 1;
                self.energy += flux;
                // At most 8 * 16 * 16 pixels, each contributing <= 370 * 255.
                for (sum, c) in self.rgb.iter_mut().zip([r, g, b]) {
                    *sum += flux * c;
                }
            }
        }
    }

    fn glow(&self, family: Family) -> Option<Glow> {
        if self.energy < 420 || self.lit < 4 {
            return None;
        }
        let [l, t, r, b] = self.bounds;
        let [red, green, blue] = self.rgb.map(|n| (n + self.energy / 2) / self.energy);
        Some(Glow {
            x: ((self.x + self.lit / 2) / self.lit) as i32,
            y: ((self.y + self.lit / 2) / self.lit) as i32,
            power: ((self.energy + 1500) / 195).min(88) as u8,
            color: (red << 16) | (green << 8) | blue,
            spread: ((r - l + 1).min(255) as u8, (b - t + 1) as u8),
            family,
        })
    }
}

pub(crate) fn scan(witness: Witness, video: &Video) -> Option<Glow> {
    let owners = video.owners.as_deref()?.get(..WIDTH * HEIGHT)?;
    let pixels = video.screens().1;
    let mut best = Ink::default();
    for part in witness.parts {
        if part.owner == 0 {
            break;
        }
        if witness.family == Family::Spray {
            // The three shafts can lie in separate rooms. Never put a light
            // between them, or combine several sub-threshold reflections.
            let mut tip = Ink::default();
            tip.sample(part, owners, pixels);
            if tip.lit >= 4 && tip.energy > best.energy {
                best = tip;
            }
        } else {
            best.sample(part, owners, pixels);
        }
    }
    best.glow(witness.family)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OTHER: Attr = [0x0010, 0x8010, 0x0c02];

    fn start(code: u16) -> u32 {
        0x0640_0000 + u32::from(code & 1023) * 128
    }

    // Synthetic opaque prefixes with cycling palette entries. The two
    // shafts share coverage but only the first uses a black palette entry.
    fn graphics(v: &mut Video, textures: &[(u16, u32, u32)]) {
        v.set_bank(1, 0x82);
        v.set_bank(6, 0x80);
        for i in 1..=4 {
            v.write8(true, 0x0689_4000 + 2 * i, 1);
            if i != 1 {
                v.write8(true, 0x0689_4c00 + 2 * i, 1);
            }
        }
        v.set_bank(6, 0x85);
        for &(code, count, colors) in textures {
            let first = if code == 0x6f42 { 2 } else { 1 };
            for i in 0..count {
                v.write8(true, start(code) + i, first + (i % colors) as u8);
            }
        }
    }

    fn paint(v: &mut Video, owner: u8, x: usize, y: usize, count: usize, color: u32) {
        let at = y * WIDTH + x;
        let tags = v
            .owners
            .get_or_insert_with(|| vec![0; WIDTH * HEIGHT].into_boxed_slice());
        tags[at..at + count].fill(owner);
        v.panels[1][at..at + count].fill(color);
    }

    fn quad(code: u16, side: u16) -> [Attr; 4] {
        let size = if side == 16 { 0x4000 } else { 0 };
        std::array::from_fn(|i| {
            let flip = i as u16;
            let x = 16 + (flip & 1) * side;
            let y = 16 + (flip >> 1) * side;
            [0x2000 | y, size | (flip << 12) | x, code]
        })
    }

    #[test]
    fn vblank_slot_and_bank_reuse_cannot_move_or_erase_the_scanned_impact() {
        let mut v = Video::new();
        graphics(&mut v, &[(0x0e00, 41, 3)]);
        let [a, b, c, d] = quad(0x0e00, 8);
        let batch = [OTHER, OTHER, OTHER, OTHER, a, b, c, d];
        let before = observe(&batch, &v.memory).unwrap();
        assert!(observe(&batch[..7], &v.memory).is_none());
        assert_eq!(scan(before, &v), None);
        v.memory.oam.fill(0xff);
        v.set_bank(1, 0);
        v.set_bank(6, 0);
        assert!(observe(&batch, &v.memory).is_none());
        // A window, an unrelated actor and the same owner outside its
        // submitted rectangle all fail, even though their pixels are white.
        for (owner, x) in [(0, 16), (131, 16), (132, 32)] {
            paint(&mut v, owner, x, 16, 8, 0xffff_ffff);
            assert_eq!(scan(before, &v), None);
        }
        paint(&mut v, 132, 16, 16, 8, 0xff40_4040);
        assert_eq!(scan(before, &v), None);
        paint(&mut v, 132, 16, 16, 3, 0xffff_ffff);
        assert_eq!(scan(before, &v), None);
        paint(&mut v, 132, 16, 16, 8, 0xff78_dcff);
        assert_eq!(
            scan(before, &v),
            Some(Glow {
                x: 20,
                y: 16,
                power: 15,
                color: 0x78dcff,
                spread: (8, 1),
                family: Family::Impact,
            })
        );
        paint(&mut v, 132, 20, 16, 4, 0xffdc_a578);
        let glow = scan(before, &v).unwrap();
        assert_eq!((glow.color, glow.power), (0x9bc8cf, 14));
    }

    #[test]
    fn eight_part_burst_keeps_the_inner_pair_and_checks_its_own_texture() {
        let mut v = Video::new();
        graphics(&mut v, &[(0x0e50, 26, 2), (0x0e51, 12, 2)]);
        let parts: [Attr; 8] = std::array::from_fn(|i| {
            let flip = (i % 4) as u16;
            let inner = i >= 4;
            let (shape, code, left, dx, dy) = if inner {
                (0x2000, 0x0e51, 224, 8, 24)
            } else {
                (0xa000, 0x0e50, 216, 24, 16)
            };
            let x = left + dx * (flip & 1);
            let y = 160 + dy * (flip >> 1);
            paint(
                &mut v,
                128 + i as u8,
                x as usize,
                y as usize,
                8,
                0xffff_ffff,
            );
            [shape | y, (flip << 12) | x, code]
        });
        let witness = observe(&parts, &v.memory).unwrap();
        let g = scan(witness, &v).unwrap();
        assert_eq!((g.x, g.y, g.power, g.spread), (232, 170, 88, (32, 25)));
        v.write8(true, start(0x0e51) + 12, 2);
        assert!(observe(&parts, &v.memory).is_none());
    }

    #[test]
    fn out_of_range_hud_item_affine_and_wrong_palette_never_authorize_light() {
        let mut v = Video::new();
        graphics(&mut v, &[(0x0e08, 52, 3)]);
        let core = [0x20ff, 0x01fc, 0x0e08]; // x = -4, y = -1
        for rejected in [
            OTHER,
            [0x2000, 0x4000, 0x1d28],
            [0x2000, 0, 0x01dd],
            [0x2100, 0, 0x0e08],
            [0x2200, 0, 0x0e08],
            [0x2400, 0, 0x0e08],
            [0x2000, 0x1000, 0x0e08],
            [0x2000, 0, 0x1e08],
            [0x2000, 0, 0x6f40],
            [0x2000, 0x4000, 0x0f40],
        ] {
            assert!(!candidate(rejected));
        }
        assert!(observe(&[], &v.memory).is_none());
        assert!(observe(&[core; 129], &v.memory).is_none());
        assert!(observe(&[[0x20ff, 0x01f8, 0x0e08]], &v.memory).is_none());
        let mut prefix = [OTHER; 128];
        prefix[127] = core;
        let proof = observe(&prefix, &v.memory).unwrap();
        paint(&mut v, 255, 0, 0, 8, 0xffff_ffff);
        let g = scan(proof, &v).unwrap();
        assert_eq!((g.family, g.x, g.y, g.spread), (Family::Wake, 2, 0, (4, 1)));
        v.write8(true, start(0x0e08) + 52, 1);
        assert!(observe(&prefix, &v.memory).is_none());
    }

    #[test]
    fn wake_skips_the_actor_between_core_and_wisp_and_requires_every_texture() {
        let mut v = Video::new();
        graphics(
            &mut v,
            &[
                (0x0e0b, 24, 3),
                (0x0f40, 22, 3),
                (0x0f41, 49, 4),
                (0x0f42, 70, 4),
                (0x0f44, 104, 4),
            ],
        );
        let core = [0x2010, 16, 0x0e0b];
        let wisp = [0x2011, 16, 0x0f40];
        let a = [0x200f, 16, 0x0f41];
        let b = [0x200a, 0x400d, 0x0f42];
        let c = [0x2008, 0x400c, 0x0f44];
        let witness = observe(&[core, OTHER, wisp], &v.memory).unwrap();
        paint(&mut v, 129, 16, 17, 8, 0xffff_ffff);
        assert_eq!(scan(witness, &v), None);
        paint(&mut v, 130, 16, 17, 8, 0xff78_dcff);
        assert_eq!(scan(witness, &v).unwrap().family, Family::Wake);
        assert!(observe(&[core, c, wisp], &v.memory).is_none());
        assert!(observe(&[wisp, a], &v.memory).is_none());
        assert!(observe(&[a, wisp], &v.memory).is_some());
        assert!(observe(&[b, a, wisp], &v.memory).is_some());
        assert!(observe(&[c, b, a], &v.memory).is_some());
        assert!(observe(&[c, b, [0x200f, 48, 0x0f41]], &v.memory).is_none());
        v.write8(true, start(0x0f40), 0);
        assert!(observe(&[b, a, wisp], &v.memory).is_none());
        assert!(observe(&[core, OTHER, wisp], &v.memory).is_none());
    }

    #[test]
    fn both_quadrant_orders_require_one_anchor_and_distinct_close_satellites() {
        let mut v = Video::new();
        graphics(
            &mut v,
            &[(0x0f48, 112, 4), (0x0f4a, 15, 3), (0x0f4c, 13, 2)],
        );
        let u = [0x2011, 0x4013, 0x0f48];
        let w = [0x2019, 0x4012, 0x0f48];
        for code in [0x0f4a, 0x0f4c] {
            let [a, b, c, d] = quad(code, 16);
            let proof = observe(&[a, b, c, d], &v.memory).unwrap();
            assert_eq!(proof.family, Family::Bubble);
            assert!(observe(&[u, a, b, d, c], &v.memory).is_some());
            assert!(observe(&[a, b, d, c, u, w], &v.memory).is_some());
            assert!(observe(&[a, b, d, d], &v.memory).is_none());
            assert!(observe(&[a, b, c, d, u, u], &v.memory).is_none());
            assert!(observe(&[a, b, c, d, u, [0x2019, 0x40a0, 0x0f48]], &v.memory).is_none());
            let mut off = c;
            off[0] += 1;
            assert!(observe(&[a, b, off, d], &v.memory).is_none());
        }
    }

    #[test]
    fn a_complete_wave_uses_the_strongest_visible_tip_without_adding_dim_columns() {
        let mut v = Video::new();
        graphics(&mut v, &[(0x6f40, 76, 2), (0x6f42, 76, 2)]);
        let mut wave: [Attr; 9] = std::array::from_fn(|i| {
            let x = 16 + 16 * (i % 3) as u16;
            let y = 36 + [0, 40, 16][i % 3] - 6 * (i / 3) as u16;
            [0x2000 | y, 0x4000 | x, if i < 6 { 0x6f40 } else { 0x6f42 }]
        });
        let proof = observe(&wave, &v.memory).unwrap();
        paint(&mut v, 128, 16, 36, 16, 0xffff_ffff);
        // 4 * (155 + 155 + 155 - 395) = 280 for each independent tip.
        paint(&mut v, 134, 16, 24, 4, 0xff9b_9b9b);
        paint(&mut v, 135, 32, 64, 4, 0xff9b_9b9b);
        assert_eq!(scan(proof, &v), None);
        paint(&mut v, 135, 32, 64, 8, 0xff78_dcff);
        paint(&mut v, 136, 48, 40, 8, 0xffff_ffff);
        let glow = scan(proof, &v).unwrap();
        assert_eq!((glow.family, glow.x, glow.y), (Family::Spray, 52, 40));
        assert!(observe(&wave[..8], &v.memory).is_none());
        wave[1][0] += 1;
        assert!(observe(&wave, &v.memory).is_none());
        wave[1][0] -= 1;
        v.write8(true, start(0x6f42), 0);
        v.write8(true, start(0x6f42) + 76, 2);
        assert!(observe(&wave, &v.memory).is_none());
    }
}
