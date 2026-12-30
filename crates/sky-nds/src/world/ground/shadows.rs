//! Match ground shadows already emitted by the game. A character's shadow
//! setting alone is not evidence that a shadow was submitted this frame.
use super::{ACTOR_BYTES, Actor, Fragment, Ground, half, heap, word};

const GRAPHICS: usize = 0x000b_0508;
const WAN: usize = 0x000b_0524;
const SPECIES: usize = 0x000b_12d0;
const SPECIES_COUNT: usize = 1155;
const SPECIES_SIZE: usize = 68;
const SLOTS: usize = 96;
const SLOT_SIZE: usize = 56;
const GROUP_MAX: usize = 112;

pub(super) struct Tables<'a> {
    pub(super) grouped: &'a [u8],
    species: &'a [u8],
    sprites: &'a [u8],
}

impl<'a> Tables<'a> {
    pub(super) fn read(ram: &'a [u8]) -> Option<Self> {
        let control = heap(ram, word(ram, GRAPHICS), 0x68)?;
        let count = word(control, 0x40) as usize;
        if !(1..=GROUP_MAX).contains(&count)
            || word(control, 0x20) != GROUP_MAX as u32
            || word(control, 0x38) != 0x0700_0000
            || word(control, 0x64) != 0x0640_0000
        {
            return None;
        }
        let grouped = heap(ram, word(control, 0x3c), count * 8)?;
        let base = word(ram, SPECIES).checked_sub(8)?;
        let md = heap(ram, base, 8 + SPECIES_SIZE * SPECIES_COUNT)?;
        if &md[..4] != b"MD\0\0" || word(md, 4) != SPECIES_COUNT as u32 {
            return None;
        }
        let sprites = heap(ram, word(ram, WAN), SLOT_SIZE * SLOTS)?;
        Some(Self {
            grouped,
            species: &md[8..],
            sprites,
        })
    }

    pub(super) fn unique(&self, attributes: [u16; 3]) -> bool {
        let mut matches = self.grouped.as_chunks::<8>().0.iter().filter(|row| {
            half(&row[..], 4) == attributes[2]
                && half(&row[..], 0) == attributes[0]
                && half(&row[..], 2) == attributes[1]
        });
        matches.next().is_some() && matches.next().is_none()
    }

    // Both the animation and its optional shadow need the same live WAN slot.
    pub(super) fn resource(&self, ram: &[u8], record: &[u8]) -> Option<(u8, u32)> {
        let ctrl = &record[0x198..];
        let species = usize::from(half(record, 0x0a));
        let sprite = usize::from(half(ctrl, 0x70));
        let md = self.species.as_chunks::<SPECIES_SIZE>().0.get(species)?;
        let wan = self.sprites.as_chunks::<SLOT_SIZE>().0.get(sprite)?;
        if wan[0x21] != 2
            || half(wan, 0x22) != 2
            || half(wan, 0x24) != half(md, 0x10)
            || half(wan, 0x2c) as i16 <= 0
        {
            return None;
        }
        let address = word(wan, 0x30);
        let source = heap(ram, address, 4)?;
        let anim = heap(ram, word(source, 0), 4)?;
        let frames = word(ctrl, 0x54);
        if word(anim, 0) != frames {
            return None;
        }
        heap(ram, frames, 4)?;
        Some((md[0x2e], address))
    }
}

impl Ground<'_> {
    /// Require one matching entry in the game's grouped list. The consumer
    /// must still enforce one-to-one association in actual hardware OAM.
    pub(crate) fn shadows(&self) -> impl Iterator<Item = Fragment> + '_ {
        let state = Tables::read(self.ram);
        self.actors()
            .filter_map(move |actor| self.shadow(state.as_ref()?, actor))
    }

    pub(super) fn shadow(&self, tables: &Tables<'_>, actor: Actor) -> Option<Fragment> {
        let shadow = self.shadow_layout(tables, actor)?;
        tables.unique(shadow.attributes).then_some(shadow)
    }

    // Geometry alone is not a submission. Only the previously witnessed
    // stationary crossing may compare this layout without a new command.
    pub(super) fn shadow_layout(&self, tables: &Tables<'_>, actor: Actor) -> Option<Fragment> {
        let start = usize::from(actor.id) * ACTOR_BYTES;
        let record = &self.actors[start..start + ACTOR_BYTES];
        let ctrl = &record[0x198..];
        let priority = half(ctrl, 0x1a);
        let x = actor.x - self.camera.0;
        let y = actor.y - self.camera.1;
        if !self.linear_objects
            || word(record, 0x16c) != 0
            || !matches!(half(record, 0x12a), 0x0300 | 0x0302)
            || half(ctrl, 2) != 0x0231
            || half(ctrl, 0x60) != 0
            || !matches!(priority, 0x0800 | 0x0c00)
            || i32::from(half(ctrl, 0x1c) as i16) != x
            || i32::from(half(ctrl, 0x1e) as i16) != y
            || !(-64..320).contains(&x)
            || !(-64..256).contains(&y)
        {
            return None;
        }

        let (size, _) = tables.resource(self.ram, record)?;
        let sprite = usize::from(half(ctrl, 0x70));
        let frames = word(ctrl, 0x54);

        // The small and medium shadows are independent 8 bpp objects. They
        // have their own offsets and may remain grouped after body culling.
        let (radius, attr0, tile) = match size {
            0 => (4, 0x2000, 960),
            1 => (8, 0x6000, 961),
            _ => return None,
        };
        let left = x + i32::from(half(ctrl, 0x24) as i16) - radius;
        let top = y + i32::from(half(ctrl, 0x26) as i16) - 4;
        if !(-80..320).contains(&left) || !(-80..256).contains(&top) {
            return None;
        }
        let attributes = [
            attr0 | (top as u16 & 255),
            left as u16 & 511,
            priority | tile,
        ];
        // Reserve an impossible body sprite slot (127) in bits 36..42.
        // Changes to the body pose or OAM sort order do not change this key.
        let identity = (u64::from(actor.kind) << 48)
            | (u64::from(actor.id) << 43)
            | (127_u64 << 36)
            | ((sprite as u64) << 29)
            | (u64::from((frames - 0x0200_0000) / 4) << 9)
            | u64::from(size);
        Some(Fragment {
            identity,
            attributes,
            x: left,
            y: top,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ACTORS, Layer};
    use super::*;

    const GRAPH: usize = 0x10_0000;
    const LIST: usize = 0x10_0100;
    const MD: usize = 0x11_0000;
    const ENTRY: usize = MD + 8 + 3 * SPECIES_SIZE;
    const SLOT: usize = 0x13_0000;
    const SOURCE: usize = 0x14_0000;
    const TABLE: usize = SOURCE + 0x80;
    const PEOPLE: usize = 0x15_0000;
    const CTRL: usize = PEOPLE + 0x198;

    fn ptr(at: usize) -> u32 {
        0x0200_0000 + at as u32
    }

    fn put(ram: &mut [u8], at: usize, n: u16) {
        ram[at..at + 2].copy_from_slice(&n.to_le_bytes());
    }

    fn group(n: usize, ram: &mut [u8], attributes: [u16; 3]) {
        for (i, attr) in attributes.into_iter().enumerate() {
            put(ram, LIST + n * 8 + i * 2, attr);
        }
    }

    fn fixture() -> Vec<u8> {
        let mut ram = vec![0; 0x40_0000];
        for (at, n) in [
            (GRAPHICS, ptr(GRAPH)),
            (GRAPH + 0x20, 112),
            (GRAPH + 0x38, 0x0700_0000),
            (GRAPH + 0x3c, ptr(LIST)),
            (GRAPH + 0x40, 2),
            (GRAPH + 0x64, 0x0640_0000),
            (SPECIES, ptr(MD + 8)),
            (MD, 0x444d),
            (MD + 4, 1155),
            (WAN, ptr(SLOT)),
            (SLOT + 0x30, ptr(SOURCE)),
            (SOURCE, ptr(SOURCE + 0x40)),
            (SOURCE + 0x40, ptr(TABLE)),
            (PEOPLE + 0x38, 0x0232_23ac),
            (PEOPLE + 0x3c, ptr(PEOPLE)),
            (PEOPLE + 0x15c, 20 * 256),
            (PEOPLE + 0x160, 22 * 256),
            (PEOPLE + 0x164, 28 * 256),
            (PEOPLE + 0x168, 30 * 256),
            (CTRL + 0x54, ptr(TABLE)),
        ] {
            ram[at..at + 4].copy_from_slice(&n.to_le_bytes());
        }
        for (at, n) in [
            (ENTRY + 0x10, 123),
            (ENTRY + 0x2e, 1),
            (SLOT + 0x20, 0x0200),
            (SLOT + 0x22, 2),
            (SLOT + 0x24, 123),
            (SLOT + 0x2c, 1),
            (PEOPLE + 2, 45),
            (PEOPLE + 4, 1),
            (PEOPLE + 0x0a, 3),
            (PEOPLE + 0x40, 3),
            (PEOPLE + 0x12a, 0x300),
            (CTRL + 2, 0x231),
            (CTRL + 0x1a, 0x800),
            (CTRL + 0x1c, 4),
            (CTRL + 0x1e, 6),
            (CTRL + 0x24, (-2i16) as u16),
            (CTRL + 0x26, 1),
        ] {
            put(&mut ram, at, n);
        }
        group(0, &mut ram, [0x6003, 0x1fa, 0x800 | 961]);
        ram
    }

    fn scene(ram: &[u8]) -> Ground<'_> {
        Ground {
            ram,
            camera: (20, 20),
            queued_camera: (20, 20),
            bounds: (512, 384),
            identity: 1,
            first: 3,
            layers: [Layer::default(); 2],
            actors: &ram[PEOPLE..PEOPLE + ACTORS * ACTOR_BYTES],
            actor_base: ptr(PEOPLE),
            linear_objects: true,
        }
    }

    #[test]
    fn shadow_uses_signed_offsets_and_keeps_its_key_through_sort_and_pose_changes() {
        let mut ram = fixture();
        let first = scene(&ram).shadows().next().unwrap();
        assert_eq!((first.x, first.y), (-6, 3));
        assert_eq!(first.identity >> 36 & 127, 127);
        group(1, &mut ram, first.attributes);
        group(0, &mut ram, [0; 3]);
        put(&mut ram, CTRL + 0x3a, 9);
        assert_eq!(scene(&ram).shadows().next(), Some(first));
        put(&mut ram, PEOPLE + 2, 46);
        assert_ne!(
            scene(&ram).shadows().next().unwrap().identity,
            first.identity
        );
    }

    #[test]
    fn small_shadow_requires_its_own_priority_and_width() {
        let mut ram = fixture();
        ram[ENTRY + 0x2e] = 0;
        put(&mut ram, CTRL + 0x1a, 0xc00);
        assert_eq!(scene(&ram).shadows().count(), 0);
        group(0, &mut ram, [0x2003, 0x1fe, 0xc00 | 960]);
        let small = scene(&ram).shadows().next().unwrap();
        assert_eq!((small.x, small.y), (-2, 3));
        put(&mut ram, CTRL + 0x1a, 0x800);
        assert_eq!(scene(&ram).shadows().count(), 0);
    }

    #[test]
    fn absent_ambiguous_stale_or_unsafe_shadows_cannot_claim_an_entry() {
        let mut ram = fixture();
        let expected = scene(&ram).shadows().next().unwrap();
        group(1, &mut ram, expected.attributes);
        assert_eq!(scene(&ram).shadows().count(), 0);
        group(1, &mut ram, [0; 3]);
        for (at, n) in [
            (GRAPH + 0x40, 0),
            (GRAPH + 0x40, 113),
            (GRAPH + 0x3e, u16::MAX),
            (LIST, 0),
            (LIST + 2, 0),
            (LIST + 4, 0),
            (MD, 0),
            (MD + 4, 1154),
            (ENTRY + 0x2e, 2),
            (SLOT + 0x24, 124),
            (SLOT + 0x2c, 0),
            (SOURCE + 0x40, 0),
            (PEOPLE + 0x0a, 1155),
            (PEOPLE + 0x12a, 0x380),
            (PEOPLE + 0x16c, 1),
            (CTRL + 0x1c, 516),
            (CTRL + 0x1e, 262),
            (CTRL + 0x60, 1),
            (CTRL + 0x70, 96),
        ] {
            let old = half(&ram, at);
            put(&mut ram, at, n);
            assert_eq!(scene(&ram).shadows().count(), 0, "offset {at:#x}");
            put(&mut ram, at, old);
        }
        let mut disabled = scene(&ram);
        disabled.linear_objects = false;
        assert_eq!(disabled.shadows().count(), 0);
    }
}
