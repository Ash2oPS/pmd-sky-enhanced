//! Build both phases from independent actor pictures. The camera, bed
//! objects and their ground plane remain stationary throughout a loop.
use super::{Image, map, room};
use crate::{
    machine::Machine,
    selection::{BOTTOM_WIDTH, SLEEP_HEIGHT, SLEEP_Y},
    summary::Rest,
};

pub(in crate::selection) struct Sleep {
    pub frames: [Image; 2],
    pub scale: i32,
    pub ticks: Option<[u8; 2]>,
    #[cfg(test)]
    origin: Point,
}

type Point = (i32, i32);
struct Setting {
    map: u16,
    scale: i32,
    origin: Point,
    partner: Point,
    hero: Point,
    guest_bed: Option<Point>,
}

impl Setting {
    fn scene(map: u16, scale: i32, center: Point, mut partner: Point, mut hero: Point) -> Self {
        // The script can put the pair directly on the ground, closer than
        // two straw beds fit. Keep their midpoint and make space on each side.
        if hero.0 - partner.0 < 48 && (hero.1 - partner.1).abs() < 40 {
            let mid = (hero.0 + partner.0) / 2;
            partner.0 = mid - 24;
            hero.0 = mid + 24;
        }
        Self {
            map,
            scale,
            origin: (center.0 - 620 / scale, center.1 - 384 / scale),
            hero,
            partner,
            guest_bed: None,
        }
    }

    fn beds(&self) -> impl Iterator<Item = Point> {
        // Both occupied beds are mandatory, even on a new campsite. The
        // object origin lies three pixels to the right of the actor's feet.
        [self.partner, self.hero]
            .into_iter()
            .map(|(x, y)| (x + 3, y - 1))
            .chain(self.guest_bed)
    }

    fn from(place: Rest, map: Option<u16>) -> Self {
        use Rest::*;
        // A verified midpoint supersedes the usual base for this arc.
        // Reuse the script's partner and hero positions, never the boss room.
        match (place, map) {
            (ExpeditionCamp, Some(id @ 27))
            | (Guild, Some(id @ (30 | 35 | 56)))
            | (FutureRuins, Some(id @ 48))
            | (TemporalTower, Some(id @ 68))
            | (Sharpedo | SharpedoNursery, Some(id @ (90 | 177))) => {
                return Self::scene(id, 5, (228, 269), (213, 285), (245, 285));
            }
            (HiddenLand, Some(60)) => {
                return Self::scene(60, 5, (228, 187), (213, 197), (245, 197));
            }
            (Guild, Some(74)) => return Self::scene(74, 5, (300, 254), (281, 269), (321, 269)),
            // Move the camp clear of beach rocks and the relay's supplies.
            (Beach, Some(11)) => return Self::scene(11, 4, (374, 167), (350, 178), (398, 188)),
            (SpacialRift, Some(98)) => {
                return Self::scene(98, 5, (228, 270), (209, 285), (245, 285));
            }
            (DarkCrater, Some(102)) => {
                return Self::scene(102, 5, (228, 187), (209, 197), (249, 197));
            }
            (SkyPeak, Some(164)) => return Self::scene(164, 5, (235, 278), (216, 294), (264, 294)),
            (SkyPeak, Some(id @ (157..=163 | 165))) => {
                let y = if matches!(id, 161 | 163 | 165) {
                    254
                } else {
                    298
                };
                return Self::scene(id, 5, (228, y - 12), (209, y), (249, y));
            }
            _ => {}
        }
        match place {
            Beach => Self::scene(12, 4, (267, 180), (241, 205), (289, 205)),
            Guild => Self {
                map: if map == Some(212) { 212 } else { 211 },
                scale: 8,
                origin: (115, 128),
                partner: (157, 185),
                hero: (205, 185),
                guest_bed: None,
            },
            Expedition => Self::scene(23, 4, (360, 246), (321, 258), (369, 261)),
            ExpeditionMountain => Self::scene(24, 4, (339, 180), (325, 185), (373, 190)),
            ExpeditionCamp if map == Some(26) => {
                Self::scene(26, 5, (253, 258), (237, 277), (269, 277))
            }
            ExpeditionCamp => Self::scene(25, 4, (300, 388), (281, 389), (321, 389)),
            Future => Self::scene(45, 4, (385, 154), (369, 181), (409, 181)),
            FutureFalls => Self::scene(46, 5, (326, 186), (305, 205), (345, 205)),
            FutureRuins => Self::scene(47, 4, (370, 221), (353, 245), (393, 245)),
            FutureForest if map == Some(51) => {
                Self::scene(51, 5, (276, 358), (249, 373), (305, 373))
            }
            FutureForest => Self::scene(50, 5, (276, 251), (257, 261), (297, 261)),
            SharpedoRefuge => Self {
                guest_bed: Some((544, 228)),
                ..Self::scene(223, 4, (494, 197), (481, 229), (509, 181))
            },
            SharpedoNursery if map == Some(223) => Self {
                guest_bed: Some((528, 180)),
                ..Self::scene(223, 4, (499, 193), (477, 221), (525, 221))
            },
            SharpedoNursery => Self {
                guest_bed: Some((312, 180)),
                ..Self::scene(222, 4, (283, 193), (261, 221), (309, 221))
            },
            Sharpedo if map == Some(223) => Self::scene(223, 4, (499, 198), (477, 221), (525, 221)),
            Sharpedo => Self::scene(222, 4, (283, 198), (261, 221), (309, 221)),
            HiddenLand => Self::scene(59, 5, (227, 333), (213, 349), (245, 349)),
            TemporalTower => Self::scene(67, 5, (300, 273), (285, 293), (317, 293)),
            SkyPeak => Self::scene(156, 5, (322, 158), (309, 165), (337, 165)),
            SpacialRift => Self::scene(97, 5, (241, 170), (221, 173), (261, 173)),
            DarkCrater => Self::scene(101, 4, (180, 213), (161, 233), (201, 233)),
        }
    }
}

impl Sleep {
    pub(super) fn new(
        machine: &Machine,
        place: Option<Rest>,
        map: Option<u16>,
        [hero, partner]: [Option<u16>; 2],
        extra: Option<&dyn crate::selection::PartyArt>,
    ) -> Option<Self> {
        let (scene, mut background) = place
            .and_then(|place| {
                let scene = Setting::from(place, map);
                let image = map::read(machine, scene.map)?;
                Some((scene, image))
            })
            .unwrap_or_else(neutral);
        let pieces = room::bedding(machine, matches!(scene.map, 212 | 223))?;
        let mut upper = i32::MAX;
        let mut lower = i32::MIN;
        for (x, y) in scene.beds() {
            // Verified union of the two object pieces, in unscaled pixels.
            upper = upper.min(y - 15);
            lower = lower.max(y + 12);
            for piece in &pieces {
                piece.place(&mut background, x, y)
            }
        }
        let left = partner.and_then(|kind| room::sleep(machine, kind, 2, extra));
        let right = hero.and_then(|kind| room::sleep(machine, kind, 6, extra));
        let (x0, mut y0) = scene.origin;
        let scale = scene.scale;
        for (motion, y) in [(&left, scene.partner.1), (&right, scene.hero.1)] {
            if let Some(pose) = motion {
                let (a, b) = pose.rows();
                upper = upper.min(y + a);
                lower = lower.max(y + b);
            }
        }
        let lo = lower + 1 - ((SLEEP_Y + SLEEP_HEIGHT - 4) as i32 / scale);
        let hi = upper - (SLEEP_Y + 4).div_ceil(scale as usize) as i32;
        if lo > hi {
            return None;
        }
        y0 = y0.clamp(lo, hi);
        let w = BOTTOM_WIDTH.div_ceil(scale as usize);
        let h = 610usize.div_ceil(scale as usize);
        let start = usize::try_from(x0).ok()?;
        let first = usize::try_from(y0).ok()?;
        if start + w > background.width || first + h > background.pixels.len() / background.width {
            return None;
        }
        let mut still = Vec::with_capacity(w * h);
        for row in first..first + h {
            let at = row * background.width + start;
            still.extend_from_slice(&background.pixels[at..at + w])
        }
        let frames = std::array::from_fn(|i| {
            let mut image = Image {
                width: w,
                pixels: still.clone(),
            };
            for (p, (x, y)) in [(&left, scene.partner), (&right, scene.hero)] {
                if let Some(motion) = p {
                    motion.draw(i, &mut image, x - x0, y - y0)
                }
            }
            image
        });
        // Share one UI timer. When two different rhythms are paired,
        // use the hero's timing for the duo.
        let ticks = right
            .or(left)
            .filter(|_| frames[0].pixels != frames[1].pixels)
            .map(|p| p.ticks);
        Some(Self {
            frames,
            scale,
            ticks,
            #[cfg(test)]
            origin: (x0, y0),
        })
    }

    pub(in crate::selection) fn band(&self, n: usize, dst: &mut [u32]) -> bool {
        if dst.len() != BOTTOM_WIDTH * SLEEP_HEIGHT || n >= self.frames.len() {
            return false;
        }
        let src = &self.frames[n];
        let s = self.scale as usize;
        for y in 0..SLEEP_HEIGHT {
            let at = y * BOTTOM_WIDTH;
            if y != 0 && !(y + SLEEP_Y).is_multiple_of(s) {
                dst.copy_within(at - BOTTOM_WIDTH..at, at);
                continue;
            }
            let start = (y + SLEEP_Y) / s * src.width;
            for (chunk, &pixel) in dst[at..at + BOTTOM_WIDTH]
                .chunks_mut(s)
                .zip(&src.pixels[start..])
            {
                chunk.fill(if pixel == 0 { 0xff10103a } else { pixel })
            }
        }
        true
    }
}

#[cfg(test)]
impl Sleep {
    /// Compare the visible pixels from each straw object with both poses.
    /// A floor or a painted shadow cannot satisfy this check.
    pub(in crate::selection) fn verify_beds(
        &self,
        machine: &Machine,
        rest: Option<Rest>,
        map: Option<u16>,
    ) {
        let scene = rest.map_or_else(|| neutral().0, |p| Setting::from(p, map));
        let pieces = room::bedding(machine, matches!(scene.map, 212 | 223)).unwrap();
        let base = &self.frames[0];
        let mut occupied = vec![false; base.pixels.len()];
        let mut count = 0;
        for (x, y) in scene.beds() {
            let mut bed = Image {
                width: base.width,
                pixels: vec![0; base.pixels.len()],
            };
            for part in &pieces {
                part.place(&mut bed, x - self.origin.0, y - self.origin.1);
            }
            let mut visible = [0; 2];
            let mut opaque = 0;
            for (p, &pixel) in bed.pixels.iter().enumerate() {
                if pixel == 0 {
                    continue;
                }
                opaque += 1;
                let top = p / bed.width * self.scale as usize;
                assert!(
                    top >= SLEEP_Y && top + self.scale as usize <= SLEEP_Y + SLEEP_HEIGHT,
                    "clipped bed in {rest:?}"
                );
                assert!(!occupied[p], "beds overlap in {rest:?}");
                occupied[p] = true;
                for (n, image) in self.frames.iter().enumerate() {
                    visible[n] += usize::from(image.pixels[p] == pixel)
                }
            }
            assert_eq!(opaque, 891, "truncated straw object in {rest:?}");
            assert!(
                visible.into_iter().all(|n| n >= 320),
                "bed obscured in {rest:?}, pixels {visible:?}"
            );
            count += 1;
        }
        assert_eq!(count, 2 + usize::from(scene.guest_bed.is_some()));
    }
}

// With incomplete story information, show a neutral woven background
// instead of disclosing a future area or asserting a false location.
fn neutral() -> (Setting, Image) {
    let scene = Setting::scene(0, 7, (100, 60), (76, 66), (124, 66));
    let pixels = (0..200 * 120)
        .map(|i| {
            let (x, y) = (i % 200, i / 200);
            if (x ^ y) & 4 == 0 {
                0xff635229
            } else {
                0xff4a3918
            }
        })
        .collect();
    (scene, Image { width: 200, pixels })
}
