//! Bind a stationary dungeon item to its current cell, entity and record.
use super::{
    CAMERA, CELLS, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, RAM_BASE, cell, half, point, word,
};

const GRAPHICS: usize = 0xb0508;
const ITEM_POINTERS: usize = 0x12b28 + 0xa0;
const FIRST_ITEM: usize = ENTITIES + 20 * ENTITY_SIZE;
const RECORDS: usize = 0x3e40;
const COUNT: usize = 64;

#[path = "items/witness.rs"]
mod witness;

fn rows(ram: &[u8], address: u32, length: usize) -> Option<&[u8]> {
    let start = address.checked_sub(RAM_BASE)? as usize;
    if start < 0x90000 || start & 3 != 0 {
        return None;
    }
    ram.get(..0x2dcb80)?.get(start..start.checked_add(length)?)
}

fn attributes(row: &[u8; 8]) -> [u16; 3] {
    [half(row, 0), half(row, 2), half(row, 4)]
}

/// Establish the hardware command list before using it. During sprint, validate
/// the next *item* commands independently, never use them as displayed poses.
impl Dungeon<'_> {
    pub(crate) fn submitted_count(&self, attrs: &[[u16; 3]; 128]) -> Option<usize> {
        let control = rows(self.ram, word(self.ram, GRAPHICS), 0x68)?;
        let count = word(control, 0x40) as usize;
        let empty = |a: &[u16; 3]| a[0] & 0x300 == 0x200;
        let live = attrs.iter().position(empty)?;
        if !self.linear_objects
            || !(2..112).contains(&count)
            || !(2..112).contains(&live)
            || word(control, 0x20) != 112
            || word(control, 0x38) != 0x0700_0000
            || word(control, 0x64) != 0x0640_0000
            || !attrs[live..].iter().all(empty)
        {
            return None;
        }
        let grouped = rows(self.ram, word(control, 0x3c), 8 * count)?
            .as_chunks::<8>()
            .0;
        if !self.pending_scroll() {
            return grouped
                .iter()
                .map(attributes)
                .eq(attrs[..live].iter().copied())
                .then_some(live);
        }
        let (nx, ny) = point(self.scene.data, CAMERA + 8);
        for &a in &attrs[..live] {
            let Some(item) = self.floor_item(a) else {
                continue;
            };
            let (x, y) = (item.x + self.origin.0 - nx, item.y + self.origin.1 - ny);
            let next = [0x2000 | (y as u16 & 255), 0x4000 | (x as u16 & 511), a[2]];
            let expected = usize::from(in_range(x, y));
            if grouped
                .iter()
                .map(attributes)
                .filter(|&b| b == next)
                .count()
                != expected
            {
                return None;
            }
        }
        Some(live)
    }

    /// Invert a stationary 16 by 16 submission. A cell is 24 by 24 and
    /// its top-left inset is four pixels. Y=192..216 really is the bottom.
    pub(crate) fn floor_item(&self, attrs: [u16; 3]) -> Option<Fragment> {
        let [a, b, c] = attrs;
        if a & 0xff00 != 0x2000 || b & 0xfe00 != 0x4000 {
            return None;
        }
        let x = ((i32::from(b) + 24) & 511) - 24;
        let y = ((i32::from(a) + 32) & 255) - 32;
        if !in_range(x, y) {
            return None;
        }
        self.item_at(x, y, c)
    }

    fn item_at(&self, x: i32, y: i32, c: u16) -> Option<Fragment> {
        // A reused graphic must match the six-byte record still on this cell.
        let kind = match c {
            0xbd12 => 8,
            0x1d28 => 99,
            0x6d32 => 122,
            0x3d1c => 183,
            _ => return None,
        };
        let (wx, wy) = (x + self.origin.0, y + self.origin.1);
        if wx.rem_euclid(24) != 4 || wy.rem_euclid(24) != 4 {
            return None;
        }
        let location = cell((wx.div_euclid(24), wy.div_euclid(24)))?;
        let data = self.scene.data;
        let at = CELLS + 20 * location;
        let pointer = word(data, at + 16);
        let entity = pointer.checked_sub(self.scene.address)? as usize;
        let offset = entity.checked_sub(FIRST_ITEM)?;
        if offset >= COUNT * ENTITY_SIZE || !offset.is_multiple_of(ENTITY_SIZE) {
            return None;
        }
        let slot = offset / ENTITY_SIZE;
        let record = RECORDS + 6 * slot;
        if !self.known(wx, wy)
            || !self.scene.in_sight(location)
            || half(data, at + 2) != 3
            || word(data, ITEM_POINTERS + 4 * slot) != pointer
            || word(data, entity) != 3
            || cell(point(data, entity + 4)) != Some(location)
            || word(data, entity + 12) as i32 != wx * 256
            || word(data, entity + 16) as i32 != wy * 256
            || word(data, entity + 0x1c) != 0
            || data[entity + 0x20] != 1
            || data[entity + 0x22] != 0
            || half(data, entity + 0x26) != 0
            || word(data, entity + 0xb4) != self.scene.address + record as u32
            || data[record] != 1
            || half(data, record + 4) != kind
        {
            return None;
        }
        Some(Fragment {
            // Actor keys have bit 63 set. Keep the floor, cell, entity slot
            // and texture stable across OAM reordering and camera movement.
            identity: (1 << 62) | ((slot as u64) << 32) | ((location as u64) << 16) | u64::from(c),
            attributes: [0x2000 | (y as u16 & 255), 0x4000 | (x as u16 & 511), c],
            x,
            y,
        })
    }
}

// Keep a single unambiguous lift of each coordinate. In particular there
// is no authority to turn an offscreen bottom item into a top item.
fn in_range(x: i32, y: i32) -> bool {
    (-24..=286).contains(&x) && (-32..=216).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::super::{CELL_COUNT, HIDDEN, Scene, WIDTH};
    use super::*;

    const BASE: usize = 0x10_0000;
    const GRAPHICS_AT: usize = 0xc3000;
    const GROUP: usize = 0xc4000;
    const ADDRESS: u32 = RAM_BASE + BASE as u32;
    const CELL: usize = 13 * WIDTH + 31;
    const X: i32 = 31 * 24 + 4;
    const Y: i32 = 13 * 24 + 4;
    const ENTITY: usize = FIRST_ITEM + 63 * ENTITY_SIZE;
    const AT: usize = CELLS + CELL * 20;
    const POINTER: usize = ITEM_POINTERS + 4 * 63;
    const INFO: usize = RECORDS + 6 * 63;
    const ATTR: [u16; 3] = [0x2000, 0x4030, 0xbd12];

    fn write(buf: &mut [u8], at: usize, n: u32) {
        buf[at..at + 4].copy_from_slice(&n.to_le_bytes());
    }

    fn fixture() -> Vec<u8> {
        let mut ram = vec![0; 0x2dcb80];
        let data = &mut ram[BASE..];
        for at in [POINTER, AT + 16] {
            write(data, at, ADDRESS + ENTITY as u32);
        }
        data[AT + 2] = 3;
        write(data, ENTITY, 3);
        write(data, ENTITY + 4, (13 << 16) | 31);
        write(data, ENTITY + 12, X as u32 * 256);
        write(data, ENTITY + 16, Y as u32 * 256);
        data[ENTITY + 0x20] = 1;
        write(data, ENTITY + 0xb4, ADDRESS + INFO as u32);
        data[INFO] = 1;
        data[INFO + 4] = 8;
        ram
    }

    fn map(ram: &[u8], y: i32) -> Dungeon<'_> {
        Dungeon {
            scene: Scene {
                data: &ram[BASE..BASE + CAMERA + 72],
                address: ADDRESS,
                focus: (29, 19),
                room: 0xff,
                range: 2,
                lit: true,
                revealed: false,
                resetting: false,
            },
            ram,
            origin: (X - 48, Y - y),
            terrain: None,
            awaiting_start: false,
            linear_objects: true,
            slots: [0; CELL_COUNT],
        }
    }

    #[test]
    fn a_whole_cell_step_preserves_identity_without_aliasing_the_bottom() {
        let ram = fixture();
        let id = map(&ram, 0).floor_item(ATTR).unwrap().identity;
        assert_eq!(id >> 62, 1);
        for y in [-32, -30, -28, -26, -24, -4, 0, 182, 192, 216] {
            let a = [0x2000 | (y as u16 & 255), ATTR[1], ATTR[2]];
            let item = map(&ram, y).floor_item(a).unwrap();
            assert_eq!((item.x, item.y, item.identity), (48, y, id));
            assert!(map(&ram, y + 1).floor_item(a).is_none());
            assert!(map(&ram, y + 256).floor_item(a).is_none());
        }
        let room = map(&ram, 0);
        for bit in [0x100, 0x200, 0x400, 0x800, 0x1000, 0x2000, 0x4000] {
            assert!(room.floor_item([ATTR[0] ^ bit, ATTR[1], ATTR[2]]).is_none());
        }
        assert!(room.floor_item([ATTR[0], ATTR[1], 0xbd11]).is_none());
        assert!(room.floor_item([ATTR[0], ATTR[1], 0x3d1c]).is_none());
    }

    #[test]
    fn each_item_descriptor_requires_its_own_discovered_live_record() {
        let mut ram = fixture();
        let pairs = [(8, 0xbd12), (99, 0x1d28), (122, 0x6d32), (183, 0x3d1c)];
        for (kind, c) in pairs {
            ram[BASE + INFO + 4] = kind;
            let mut view = map(&ram, 72);
            view.origin.0 = X - 286;
            let at = [0x2048, 0x411e, c];
            let seen = view.floor_item(at).unwrap();
            assert_eq!(seen.x, 286);
            for (other, tile) in pairs {
                assert_eq!(
                    view.floor_item([at[0], at[1], tile]).is_some(),
                    other == kind
                );
            }
            view.slots[CELL] |= HIDDEN;
            assert!(view.floor_item(at).is_none());
            assert!(view.witnessed_item(seen.identity).is_none());
            for offset in [
                ENTITY,
                ENTITY + 32,
                AT + 16,
                POINTER,
                INFO,
                INFO + 4,
                INFO + 5,
            ] {
                ram[BASE + offset] ^= 1;
                let view = map(&ram, 72);
                assert!(view.witnessed_item(seen.identity).is_none());
                ram[BASE + offset] ^= 1;
            }
        }
    }

    #[test]
    fn signed_item_anchor_never_wraps_to_the_opposite_edge() {
        let ram = fixture();
        let id = map(&ram, 0).floor_item(ATTR).unwrap().identity;
        for x in [-48, 48, 304] {
            for y in [-48, 72, 240] {
                let mut view = map(&ram, y);
                view.origin.0 = X - x;
                let (item, _) = view.witnessed_item(id).unwrap();
                assert_eq!((item.x, item.y), (x, y));
                assert_eq!(
                    view.floor_item(item.attributes).is_some(),
                    (x, y) == (48, 72)
                );
            }
        }
    }

    #[test]
    fn one_stale_link_or_visibility_bit_cancels_the_item() {
        let mut ram = fixture();
        for at in [
            POINTER,
            AT + 2,
            AT + 16,
            ENTITY,
            ENTITY + 4,
            ENTITY + 6,
            ENTITY + 12,
            ENTITY + 16,
            ENTITY + 0x1c,
            ENTITY + 0x20,
            ENTITY + 0x22,
            ENTITY + 0x26,
            ENTITY + 0xb4,
            INFO,
        ] {
            ram[BASE + at] ^= 1;
            assert!(map(&ram, 0).floor_item(ATTR).is_none(), "{at:#x}");
            ram[BASE + at] ^= 1;
        }
        let mut room = map(&ram, 0);
        room.slots[CELL] |= HIDDEN;
        assert!(room.floor_item(ATTR).is_none());
        room.slots[CELL] = 0;
        room.scene.lit = false;
        assert!(room.floor_item(ATTR).is_none());
        for pointer in [0, u32::MAX, ADDRESS + (ENTITY + ENTITY_SIZE) as u32] {
            write(&mut ram, BASE + AT + 16, pointer);
            assert!(map(&ram, 0).floor_item(ATTR).is_none());
        }
    }

    #[test]
    fn a_witness_revalidates_location_visibility_record_and_allocation() {
        let mut ram = fixture();
        let id = map(&ram, 0).floor_item(ATTR).unwrap().identity;
        let check = |bytes: &[u8]| {
            let mut view = map(bytes, 192);
            view.origin.0 = X + 120;
            view.witnessed_item(id)
        };
        let (p, record) = check(&ram).unwrap();
        assert_eq!((p.x, p.y, p.identity), (-120, 192, id));
        assert_eq!(p.attributes, [0x20c0, 0x4188, 0xbd12]);
        assert!(map(&ram, 0).witnessed_item(id ^ 1 << 16).is_none());
        assert!(map(&ram, 0).witnessed_item(id ^ 1 << 32).is_none());
        assert!(map(&ram, 0).witnessed_item(u64::MAX).is_none());
        for at in [
            POINTER,
            AT + 2,
            AT + 16,
            ENTITY + 4,
            ENTITY + 12,
            ENTITY + 0x20,
            INFO,
        ] {
            ram[BASE + at] ^= 1;
            assert!(check(&ram).is_none());
            ram[BASE + at] ^= 1;
        }
        ram[BASE + INFO + 3] = 1;
        assert_ne!(check(&ram).unwrap().1, record);
        let mut hidden = map(&ram, 0);
        hidden.slots[CELL] |= HIDDEN;
        assert!(hidden.witnessed_item(id).is_none());
        write(&mut ram, BASE + ENTITIES, 1);
        let c = BASE + ENTITIES + 0x2c;
        write(&mut ram, c + 0x32, 0x10e);
        assert!(check(&ram).is_some());
        // A wide allocation reaches the item from a lower starting tile.
        ram[c + 0x41] = 16;
        assert!(check(&ram).is_none());
    }

    #[test]
    fn artificial_reveal_or_hidden_display_never_licenses_a_missing_item() {
        use super::super::terrain::Terrain;
        let mut ram = fixture();
        let source = |ram: &[u8]| {
            let mut view = map(ram, 0);
            let mut io = [0; 0x54];
            write(&mut io, 0, 0x0f08);
            write(&mut io, 12, 0x4002);
            write(&mut io, 0x50, 0x0808_3e41);
            view.terrain = Terrain::read(&view.scene, &io, &mut |_| 0);
            view.item_source()
        };
        assert_eq!(source(&ram), None);
        ram[BASE + CAMERA + 0x24] = 1;
        assert_eq!(source(&ram), Some((ADDRESS, false)));
        for offset in [0x14, 0x18, 0x1c, 0x21, 0x23, 0x2d, 0x31, 0x35] {
            ram[BASE + CAMERA + offset] = 1;
            assert_eq!(source(&ram), None);
            ram[BASE + CAMERA + offset] = 0;
        }
    }

    #[test]
    fn submission_is_current_or_the_verified_next_sprint_coordinate() {
        let mut ram = fixture();
        let mut attrs = [[0x200, 0, 0]; 128];
        attrs[0] = ATTR;
        attrs[1] = [0x2020, 0x4020, 0x0c01];
        write(&mut ram, GRAPHICS, RAM_BASE + GRAPHICS_AT as u32);
        write(&mut ram, GRAPHICS_AT + 0x20, 112);
        write(&mut ram, GRAPHICS_AT + 0x38, 0x0700_0000);
        write(&mut ram, GRAPHICS_AT + 0x3c, RAM_BASE + GROUP as u32);
        write(&mut ram, GRAPHICS_AT + 0x40, 2);
        write(&mut ram, GRAPHICS_AT + 0x64, 0x0640_0000);
        for (i, attr) in attrs[..2].iter().enumerate() {
            let at = GROUP + 8 * i;
            write(&mut ram, at, u32::from(attr[0]) | u32::from(attr[1]) << 16);
            write(&mut ram, at + 4, u32::from(attr[2]));
        }
        assert_eq!(map(&ram, 0).submitted_count(&attrs), Some(2));
        attrs[127] = ATTR;
        assert_eq!(map(&ram, 0).submitted_count(&attrs), None);
        attrs[127][0] = 0x200;
        ram[GROUP] = 232;
        assert_eq!(map(&ram, 0).submitted_count(&attrs), None);
        ram[BASE + CAMERA + 0x2c] = 1;
        write(
            &mut ram,
            BASE + CAMERA + 8,
            (X - 48) as u32 | ((Y + 24) as u32) << 16,
        );
        assert_eq!(map(&ram, 0).submitted_count(&attrs), Some(2));
        ram[GROUP] = 231;
        assert_eq!(map(&ram, 0).submitted_count(&attrs), None);
        ram[GROUP] = 232;
        for pointer in [
            0,
            u32::MAX,
            RAM_BASE + GROUP as u32 + 1,
            RAM_BASE + 0x2dcb78,
        ] {
            write(&mut ram, GRAPHICS_AT + 0x3c, pointer);
            assert_eq!(map(&ram, 0).submitted_count(&attrs), None);
        }
    }
}
