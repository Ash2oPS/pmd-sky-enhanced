//! Derive cut lines from the loaded tile variations, not from RGB thresholds.
//! The background colours always come from the current frame's CGRAM.
use crate::{
    video::{
        compositor,
        memory::{BG, Memory},
        presentation::stage::veil,
    },
    world::dungeon::{Dungeon, relief::Profile},
};
use sky_relief::{
    NORTH, SIDE, SOUTH, Sample, Surface,
    batch::{HEIGHT, LEFT, STRIDE, TINT, TOP, WIDTH},
};
const PITCH: usize = WIDTH + 2 * SIDE;
pub(super) const SIZE: usize = PITCH * (HEIGHT + NORTH + SOUTH);

/// The room radius is deliberately rounded inward. At its edge the
/// published veil can be darker than scanout. Never relax the radius.
pub(super) fn conservative_edge(atlas: &[u32], at: usize, actual: u32) -> bool {
    if atlas[at + HEIGHT * STRIDE] & 0xff0000 == 0 {
        return false;
    }
    let c = |shift: u32| ((actual >> shift) & 31) as u16;
    let raw = c(19) | (c(11) << 5) | (c(3) << 10);
    compositor::output(raw, 0) == actual && compositor::output(veil(raw), 0) == atlas[at]
}

fn row(memory: &Memory, tile: u16, y: usize) -> u32 {
    let line = (y & 7) ^ if tile & 2048 != 0 { 7 } else { 0 };
    let address = 0x18000 + usize::from(tile & 1023) * 32 + 4 * line;
    memory.tile_row(BG[0], address, false) as u32
}
fn ink(tile: u16, bits: u32, x: usize) -> usize {
    let col = (x & 7) ^ if tile & 1024 != 0 { 7 } else { 0 };
    usize::from(tile >> 12) * 16 + ((bits >> (4 * col)) & 15) as usize
}

struct Inks {
    apron: [bool; 256],
    center: [bool; 256],
    average: u32,
}

fn roles(memory: &Memory, profile: &Profile, pal: &[u16; 256]) -> Inks {
    let mut flags = [0u8; 256];
    let mut sums = [0u32; 3];
    for (class, blocks) in profile.patterns.iter().enumerate() {
        for (i, &tile) in blocks.iter().enumerate() {
            for y in 0..8 {
                let data = row(memory, tile, y);
                for x in 0..8 {
                    let k = ink(tile, data, x);
                    flags[k] |= 1 << class;
                    if class == 2 && i < 9 {
                        let color = compositor::output(pal[k], 0);
                        for (v, s) in sums.iter_mut().zip([16, 8, 0]) {
                            *v += (color >> s) & 255;
                        }
                    }
                }
            }
        }
    }
    let mut apron = [false; 256];
    for (i, &role) in flags.iter().enumerate() {
        if i % 16 != 0 && role & 4 != 0 {
            for (j, pixel) in pal.iter().enumerate() {
                if flags[j] & 1 == 0 && pal[i] == *pixel {
                    apron[j] = true;
                }
            }
        }
    }
    // Occasional matches with a cycling ink are not a change of geometry.
    // These are the non-permanent matches in the C2SP modular sets.
    match profile.theme {
        52 => apron[169] = false,
        57 => apron[182] = false,
        112 => {
            apron[183] = false;
            apron[191] = false;
        }
        _ => {}
    }
    let [r, g, b] = sums.map(|v| (v + 288) / 576);
    Inks {
        apron,
        center: flags.map(|v| v & 2 != 0),
        average: 0xff000000 | r << 16 | g << 8 | b,
    }
}

impl Inks {
    fn sample(&self, theme: u16, base: Surface, k: usize) -> Sample {
        if theme >= 170 {
            // Fixed paintings have no universal wall mask. Keep unassigned
            // areas on the continuous plane. Never lift a whole collision cell.
            return match (theme, k) {
                (170, 38 | 45..=47 | 116 | 162..=169 | 180..=182)
                | (174, 1 | 54..=63 | 106..=111 | 168..=175 | 184..=191)
                | (177, 185..=191)
                | (191, 161..=166 | 177..=182) => Surface::Water,
                (179 | 183, _) if sky_relief::ground::summit_sky(theme, k) => Surface::Void,
                (189, 1..=8 | 28..=30 | 49..=62 | 65..=78 | 124 | 145..=158) => Surface::Void,
                (182, 172 | 173 | 181..=191) => Surface::Lava,
                (195, 170..=175) => Surface::Recess,
                // In 194 the animated fissures cross the playable floor.
                _ => Surface::Floor,
            }
            .into();
        }
        if matches!(theme, 26 | 27) && base == Surface::Void {
            // Both the wall and secondary motifs paint a lip. Their four
            // depth inks differ in RGB on theme 27, even without a fade.
            return if matches!(k, 1 | 49 | 97 | 145) {
                Surface::Void
            } else {
                Surface::Floor
            }
            .into();
        }
        let floor_ink = match base {
            Surface::Floor => false,
            Surface::Wall | Surface::Shoal => self.apron[k],
            _ => !self.center[k],
        };
        Sample {
            surface: base,
            floor_ink,
        }
    }
}

/// Read the same 3x3 group of characters, palette and flips as the mesh.
/// A candidate must still connect to the floor before it can transmit light.
pub(in super::super) struct Contours<'a> {
    inks: Inks,
    profile: Profile,
    memory: &'a Memory,
}

impl<'a> Contours<'a> {
    pub(in super::super) fn new(map: &Dungeon<'_>, memory: &'a Memory, io: &[u8]) -> Option<Self> {
        let profile = map.relief_profile(io)?;
        if profile.theme >= 170 {
            return None;
        }
        let pal = std::array::from_fn(|i| memory.color(0, false, i) & 0x7fff);
        Some(Self {
            inks: roles(memory, &profile, &pal),
            profile,
            memory,
        })
    }

    pub(in super::super) fn edge(&self, map: &Dungeon<'_>, x: i32, y: i32) -> Option<[u32; 24]> {
        let base = map.relief_surface(&self.profile, x, y)?;
        if matches!(base, Surface::Floor | Surface::Water | Surface::Lava) {
            return None;
        }
        let mut rows = [0; 24];
        for dy in (0..24).step_by(8) {
            for dx in (0..24).step_by(8) {
                let (tile, _) = map.extension(x + dx, y + dy)?;
                for j in 0..8 {
                    let bits = row(self.memory, tile, j);
                    for i in 0..8 {
                        let k = ink(tile, bits, i);
                        if !k.is_multiple_of(16)
                            && self.inks.sample(self.profile.theme, base, k).floor_ink
                        {
                            rows[dy as usize + j] |= 1 << (dx as usize + i);
                        }
                    }
                }
            }
        }
        Some(rows)
    }
}

// The shoreline pass owns bit zero. Keep the two channel bounds in the
// remaining bytes, with a zero word denoting an unrestricted frame.
pub(super) fn write_fade(atlas: &mut [u32], master: u16) {
    let (low, high) = super::super::stage::channel_limits(master);
    let weight = if matches!(master >> 14, 1 | 2) {
        (master & 31).min(16) as u8
    } else {
        0
    };
    atlas[TINT * STRIDE + 10] = u32::from_le_bytes([0, weight, low, 255 - high]);
}

pub(super) fn raster(
    map: &Dungeon<'_>,
    memory: &Memory,
    profile: &Profile,
    samples: &mut [Sample],
    atlas: &mut [u32],
) -> Option<()> {
    let pal = std::array::from_fn(|i| memory.color(0, false, i) & 0x7fff);
    let colors = pal.map(|c| compositor::output(c, profile.brightness));
    let dark = pal.map(|c| compositor::output(veil(c), profile.brightness));
    let inks = roles(memory, profile, &pal);
    atlas[TINT * STRIDE] = inks.average;
    write_fade(atlas, profile.brightness);
    let vegetation = sky_relief::batch::tree_ground(profile.theme);
    if let Some(slot) = vegetation {
        atlas[TINT * STRIDE + 446] = colors[slot];
        // The two alternate centre motifs supply shadowed undergrowth.
        // Only read ordinary tiles from the publicly loaded tileset.
        for variant in 0..2 {
            for y in 0..24 {
                let dst = (sky_relief::batch::HUD + y) * STRIDE + 256 + 24 * variant;
                for col in 0..3 {
                    let tile = profile.patterns[0][9 * (1 + variant) + 3 * (y / 8) + col];
                    let bits = row(memory, tile, y);
                    for x in 0..8 {
                        atlas[dst + col * 8 + x] = colors[ink(tile, bits, x)];
                    }
                }
            }
        }
    }
    if matches!(profile.theme, 179 | 183) {
        atlas[TINT * STRIDE + 447] = colors[97];
    }
    let (cx, cy) = map.camera();
    let x0 = cx - (LEFT + SIDE) as i32;
    let y0 = cy - (TOP + NORTH) as i32;
    // The geometry margin needs topology only. Ask once per 24x24 cell,
    // keeping the exact public base pattern for undiscovered neighbours.
    let mut y = 0;
    while y < HEIGHT + NORTH + SOUTH {
        let wy = y0 + y as i32;
        let bottom = (y + 24 - wy.rem_euclid(24) as usize).min(HEIGHT + NORTH + SOUTH);
        let mut x = 0;
        while x < PITCH {
            let wx = x0 + x as i32;
            let right = (x + 24 - wx.rem_euclid(24) as usize).min(PITCH);
            let surface = map.relief_surface(profile, wx, wy)?;
            for j in y..bottom {
                samples[j * PITCH + x..j * PITCH + right].fill(surface.into());
            }
            x = right;
        }
        y = bottom;
    }
    let mut y = 0;
    while y < HEIGHT {
        let wy = cy + y as i32 - TOP as i32;
        // A lit tile has one descriptor for all eight rows. Under the
        // visibility veil retain the scanline intersections instead.
        let rows = if profile.full_light {
            (8 - (wy & 7) as usize).min(HEIGHT - y)
        } else {
            1
        };
        let mut x = 0;
        while x < WIDTH {
            let wx = cx + x as i32 - LEFT as i32;
            let (tile, dim) = map.extension(wx, wy)?;
            let mut size = (8 - (wx & 7) as usize).min(WIDTH - x);
            if !profile.full_light
                && size > 1
                && map.extension(wx + size as i32 - 1, wy)? != (tile, dim)
            {
                size =
                    (1..size).find(|&j| map.extension(wx + j as i32, wy) != Some((tile, dim)))?;
            }
            let palette = if dim { &dark } else { &colors };
            for line in 0..rows {
                let bits = row(memory, tile, (wy + line as i32) as usize);
                let pos = (NORTH + y + line) * PITCH + SIDE + x;
                let dst = (y + line) * STRIDE + x;
                if dim {
                    atlas[dst + HEIGHT * STRIDE..dst + HEIGHT * STRIDE + size].fill(0xff0000);
                }
                let samples = &mut samples[pos..pos + size];
                let (paint, meta) = atlas.split_at_mut(HEIGHT * STRIDE);
                for (j, pixel) in paint[dst..dst + size].iter_mut().enumerate() {
                    let mut k = ink(tile, bits, wx as usize + j);
                    if k.is_multiple_of(16) {
                        // The fixed painting may end inside the projection
                        // margin. Transparent BG3 exposes the backdrop, not
                        // colour zero of the tile's local palette bank.
                        if profile.theme < 170 {
                            return None;
                        }
                        k = 0;
                    }
                    samples[j] = inks.sample(profile.theme, samples[j].surface, k);
                    // This byte is replaced with the terrain kind after the
                    // tree silhouettes have been separated from the ground.
                    if vegetation.is_some() && samples[j].surface == Surface::Wall {
                        meta[dst + j] |= (k as u32) << 8;
                    }
                    *pixel = palette[k];
                }
            }
            x += size;
        }
        y += rows;
    }
    if profile.theme == 189 {
        for line in samples
            .as_chunks_mut::<PITCH>()
            .0
            .iter_mut()
            .skip(NORTH)
            .take(HEIGHT)
        {
            ridge(&mut line[SIDE..SIDE + WIDTH]);
        }
    }
    Some(())
}

// The distant mountains share an entire 8px motif with the ridge. A
// detached highlight surrounded by sky is not a floating block. Likewise
// the glints on this single, continuous summit must not punch holes in it.
fn ridge(row: &mut [Sample]) {
    let mut x = 0;
    while x < row.len() {
        let start = x;
        x += 1;
        while x < row.len() && row[x] == row[start] {
            x += 1;
        }
        if start > 0 && x < row.len() && x - start <= 8 && row[start - 1] == row[x] {
            let material = row[x];
            row[start..x].fill(material);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lens_limits_match_scanout_in_both_directions_and_clear_on_reuse() {
        let flags = TINT * STRIDE + 10;
        let mut atlas = vec![0; flags + 1];
        for mode in [1, 2, 0, 3] {
            for weight in 0..32 {
                let master = mode << 14 | weight;
                write_fade(&mut atlas, master);
                let [shore, amount, low, lost] = atlas[flags].to_le_bytes();
                assert_eq!(shore, 0);
                assert_eq!(
                    amount,
                    if matches!(mode, 1 | 2) {
                        weight.min(16) as u8
                    } else {
                        0
                    }
                );
                let range = low..=255 - lost;
                for gray in 0..32 {
                    let value = compositor::output(gray * 0x421, master) as u8;
                    assert!(range.contains(&value));
                }
                if amount == 16 {
                    assert_eq!(range, if mode == 1 { 255..=255 } else { 0..=0 });
                }
            }
        }
    }

    fn material(theme: u16, k: usize) -> Surface {
        let inks = Inks {
            apron: [false; 256],
            center: [false; 256],
            average: 0,
        };
        inks.sample(theme, Surface::Void, k).surface
    }

    #[test]
    fn painted_water_and_lava_keep_their_shores() {
        for (t, wet, dry) in [
            (170, 162, 183),
            (174, 54, 53),
            (177, 185, 184),
            (191, 161, 167),
        ] {
            assert_eq!(material(t, wet), Surface::Water);
            assert_eq!(material(t, dry), Surface::Floor);
        }
        assert_eq!(material(182, 181), Surface::Lava);
        assert_eq!(material(182, 180), Surface::Floor);
        assert_eq!(material(194, 185), Surface::Floor);
        assert_eq!(material(195, 170), Surface::Recess);
        assert_eq!(material(195, 101), Surface::Floor);
    }

    #[test]
    fn distant_peaks_stay_below_a_continuous_ridge() {
        let mut row = [Sample::from(Surface::Void); 48];
        row[2..10].fill(Surface::Floor.into());
        row[14..44].fill(Surface::Floor.into());
        row[30] = Surface::Void.into();
        ridge(&mut row);
        for (x, p) in row.iter().enumerate() {
            assert_eq!(p.surface == Surface::Floor, (14..44).contains(&x));
        }
    }

    #[test]
    fn abyss_and_lip_use_distinct_inks() {
        for t in [26, 27] {
            for k in [1, 49, 97, 145] {
                assert_eq!(material(t, k), Surface::Void);
                assert_eq!(material(t, k + 1), Surface::Floor);
            }
        }
    }

    #[test]
    fn only_a_darker_copy_of_the_same_pixel_is_an_allowed_edge() {
        let mut atlas = vec![0; HEIGHT * STRIDE + 1];
        atlas[0] = compositor::output(veil(0x7fff), 0);
        assert!(!conservative_edge(&atlas, 0, 0xffffffff));
        atlas[HEIGHT * STRIDE] = 0xff0000;
        assert!(conservative_edge(&atlas, 0, 0xffffffff));
        assert!(!conservative_edge(&atlas, 0, 0xff000000));
    }
}
