//! C2SP visual roles for the already admitted terrain plane.
//! Do not turn a collision flag into a height or reveal an undiscovered cell.
use super::{CAMERA, CELLS, Dungeon, GEN, PATTERNS, half, word};
use sky_relief::{Cell, Secondary, Surface, Wall};

const RULES: usize = 0x12162;
pub(super) const SECONDARY: usize = 0xa206c;

pub(crate) struct Profile {
    pub theme: u16,
    pub brightness: u16,
    pub full_light: bool,
    pub patterns: [[u16; 27]; 3],
    secondary: Secondary,
    roles: [u8; 256],
}

impl Dungeon<'_> {
    pub(crate) fn relief_profile(&self, io: &[u8]) -> Option<Profile> {
        self.terrain.as_ref()?;
        let data = self.scene.data;
        io.get(..0x6e)?;
        if word(io, 0) & 0x0703_0887 != 0x0001_0800
            || half(io, 0xe) != 0x5e1b
            || (half(io, 0x6c) & 31 != 0 && !matches!(half(io, 0x6c) >> 14, 1 | 2))
            || data[CAMERA + 0x35] > 1
        {
            return None;
        }
        let theme = half(data, GEN + 0x10);
        if theme >= 199 {
            return None;
        }
        let secondary = match self.ram.get(SECONDARY + usize::from(theme))? {
            0 => Secondary::Water,
            1 => Secondary::Lava,
            2 => Secondary::Void,
            _ => return None,
        };
        let mut profile = Profile {
            theme,
            brightness: half(io, 0x6c),
            secondary,
            full_light: self.scene.lit,
            roles: [0; 256],
            patterns: [[0; 27]; 3],
        };
        // Fixed painted backdrops use a different block map. Do not interpret
        // their empty adjacency table as an ordinary floor.
        if theme >= 170 {
            return Some(profile);
        }
        let rules = data.get(RULES..RULES + 3 * 768)?;
        for (i, &id) in rules.iter().enumerate() {
            profile.roles[usize::from(id)] |= 1 << (i / 768);
        }
        for (i, blocks) in profile.patterns.iter_mut().enumerate() {
            for (variant, block) in blocks.as_chunks_mut::<9>().0.iter_mut().enumerate() {
                let id = rules[i * 768 + 765 + variant];
                if id == 0 {
                    return None;
                }
                let at = PATTERNS + 18 * usize::from(id);
                for (j, out) in block.iter_mut().enumerate() {
                    *out = half(data, at + 2 * j);
                }
            }
        }
        Some(profile)
    }

    pub(crate) fn relief_surface(&self, p: &Profile, x: i32, y: i32) -> Option<Surface> {
        if p.theme >= 170 {
            return Some(Surface::Floor);
        }
        let class = if let Some(n) = self.index(x, y) {
            let at = CELLS + n * 20;
            if self.known(x, y) {
                match half(self.scene.data, at) & 3 {
                    0 => Cell::Wall,
                    1 => Cell::Floor,
                    2 => Cell::Secondary,
                    _ => Cell::Chasm,
                }
            } else {
                let base = half(self.scene.data, at + 4);
                match p.roles.get(usize::from(base))? {
                    1 => Cell::Wall,
                    2 => Cell::Secondary,
                    4 => Cell::Floor,
                    3 if matches!(p.theme, 26 | 27) && p.secondary == Secondary::Void => {
                        Cell::Chasm
                    }
                    _ => return None,
                }
            }
        } else {
            Cell::Wall
        };
        // These two EU wall sets depict the lip of an open abyss. Their
        // secondary pattern can be blank. A chasm cell overrides the theme.
        let wall = match p.theme {
            26 | 27 => Wall::Open,
            113 | 118 => Wall::Shoal,
            _ => Wall::Raised,
        };
        Surface::resolve(class, Some(wall), Some(p.secondary))
    }
}
