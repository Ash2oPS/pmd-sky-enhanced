//! Arbitrary descriptors authored for these tests. No cartridge or capture required.
use super::*;

#[path = "tests/relief.rs"]
mod relief_view;
#[path = "tests/scroll.rs"]
mod scroll;

const START: usize = 0x10_0000;
const BASE: u32 = RAM_BASE + START as u32;
const MAP: usize = 0x1_1800;

fn write16(bytes: &mut [u8], at: usize, n: u16) {
    bytes[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn write32(bytes: &mut [u8], at: usize, n: u32) {
    bytes[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn tile(x: usize, y: usize) -> usize {
    START + CELLS + 20 * (y * 56 + x)
}
fn packed(x: usize, y: usize) -> u32 {
    (x | (y << 16)) as u32
}

struct Fixture {
    ram: Vec<u8>,
    io: [u8; 32],
    map: [u16; 2048],
}

impl Fixture {
    fn new(x: usize, y: usize) -> Self {
        let mut ram = vec![0; DUNGEON_PTR + 8];
        write32(&mut ram, OVERLAY_GROUP, 14);
        write32(&mut ram, DUNGEON_PTR, BASE);
        write32(&mut ram, DUNGEON_PTR + 4, BASE);
        for n in 0..1792 {
            let at = tile(n % 56, n / 56);
            write32(&mut ram, START + POINTERS + 4 * n, RAM_BASE + at as u32);
            write16(&mut ram, at + 2, 3);
            write16(&mut ram, at + 4, 1);
            ram[at + 7] = 255;
        }
        let entity = BASE + ENTITIES as u32;
        write32(&mut ram, START + CAMERA, packed(x, y));
        write32(&mut ram, START + CAMERA + 16, entity);
        ram[START + CAMERA + 0x2f] = 1;
        write32(&mut ram, tile(x, y) + 12, entity);
        write32(&mut ram, START + ENTITIES, 1);
        write32(&mut ram, START + ENTITIES + 4, packed(x, y));
        write32(&mut ram, START + GEN + 0x8c1c, packed(x, y));
        let mut io = [0; 32];
        write32(&mut io, 0, (1 << 27) | 0x0021_1810);
        write16(&mut io, 14, 0x4300);
        let mut s = Self {
            ram,
            io,
            map: [0; 2048],
        };
        s.pattern(1, 0xac10);
        s.pattern(399, 0xb840);
        s.pattern(417, 0x3c80);
        s.pattern(427, 0x9c60);
        s.pan(x as i32 * 24 - 116, y as i32 * 24 - 92);
        s
    }

    fn pattern(&mut self, id: usize, first: u16) {
        for k in 0..9 {
            write16(
                &mut self.ram,
                START + PATTERNS + 18 * id + 2 * k,
                first + k as u16,
            );
        }
    }

    // Populate the native circular buffer independently in world-pixel coordinates.
    fn pan(&mut self, x: i32, y: i32) {
        write16(&mut self.io, 28, x as u16 & 511);
        write16(&mut self.io, 30, y as u16 & 255);
        write16(&mut self.ram, START + CAMERA + 8, x as u16);
        write16(&mut self.ram, START + CAMERA + 10, y as u16);
        for row in (0..768).step_by(8) {
            for col in (0..1344).step_by(8) {
                if col >= x - 7 && col < x + 256 && row >= y - 7 && row < y + 192 {
                    let k = row / 8 % 3 * 3 + col / 8 % 3;
                    self.map[Self::index(col, row)] = 0xac10 + k as u16;
                }
            }
        }
    }

    fn index(x: i32, y: i32) -> usize {
        let col = x as usize % 512 / 8;
        (col / 32) * 1024 + (y as usize % 256 / 8) * 32 + col % 32
    }

    fn probe(&self) -> Option<Dungeon<'_>> {
        Dungeon::probe(&self.ram, &self.io, |at| self.map[(at - MAP) / 2])
    }

    fn trap(&mut self, x: usize, y: usize) -> usize {
        let offset = ENTITIES + 84 * ENTITY_SIZE;
        let entity = START + offset;
        write32(&mut self.ram, tile(x, y) + 16, BASE + offset as u32);
        write32(&mut self.ram, entity, 2);
        write32(&mut self.ram, entity + 4, packed(x, y));
        write32(&mut self.ram, entity + 0xb4, BASE + 0x3fc4);
        self.ram[entity + 32] = 1;
        self.ram[START + 0x3fc4] = 17;
        entity
    }
}

const OVERLAY_MAP: usize = 0x1_6000;
const DMA_TABLE: usize = START + 0x12162;

impl Fixture {
    fn terrain_io(&self) -> [u8; 0x54] {
        let mut io = [0; 0x54];
        io[..32].copy_from_slice(&self.io);
        io[0] |= 8;
        io[1] |= 7;
        write16(&mut io, 0x0c, 0x4c02);
        write16(&mut io, 0x50, 0x3e41);
        write16(&mut io, 0x52, 0x0808);
        io
    }

    fn overlay(&self, io: &[u8], opaque: Option<usize>) -> Dungeon<'_> {
        Dungeon::probe(&self.ram, io, |at| {
            if (MAP..MAP + 4096).contains(&at) {
                self.map[(at - MAP) / 2]
            } else {
                assert!(at < 32 || (OVERLAY_MAP..OVERLAY_MAP + 1536).contains(&at));
                u16::from(opaque == Some(at))
            }
        })
        .unwrap()
    }

    fn terrain(&self) -> Dungeon<'_> {
        self.overlay(&self.terrain_io(), None)
    }
}

#[test]
fn extending_bare_terrain_never_grants_discovery_or_trap_visibility() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x24] = 1;
    f.trap(29, 12);
    write16(&mut f.ram, tile(29, 12) + 2, 0);
    let view = f.terrain();
    let x = 29 * 24;
    let y = 12 * 24;
    assert!(x > view.camera().0 + 256);
    assert_eq!(view.entry(x, y), None);
    assert!(!view.known(x, y));
    assert_eq!(view.extension(x, y), Some((0xac10, false)));
    assert_eq!(view.actors().count(), 0);
    write16(&mut f.ram, tile(29, 12) + 2, 3);
    assert_eq!(f.terrain().extension(x, y), Some((0x3c80, false)));
    f.ram[START + CAMERA + 0x24] = 0;
    f.ram[START + CAMERA + 0x21] = 2;
    assert_eq!(f.terrain().extension(x, y), Some((0xac10, true)));
}

#[test]
fn stairs_remain_ordinary_terrain_outside_camera_range_even_in_full_light() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x24] = 1;
    write16(&mut f.ram, tile(30, 12), 0x200);
    write16(&mut f.ram, START + GEN + 20, 27);
    write32(&mut f.ram, START + GEN + 0x8c20, packed(30, 12));
    let view = f.terrain();
    assert_eq!(view.entry(30 * 24, 12 * 24), Some(0x9c60));
    assert_eq!(view.extension(30 * 24, 12 * 24), Some((0xac10, false)));
}

#[test]
fn corridor_and_room_masks_keep_their_own_reference_frame() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x21] = 2;
    let view = f.terrain();
    let (x, y) = view.camera();
    let dark = |u, v| view.extension(x + u, y + v).unwrap().1;
    assert!(!dark(128, 96));
    assert!(!dark(128, 50));
    assert!(dark(128, 48));
    assert!(dark(-1, 96));
    assert!(dark(256, 96));

    f.ram[START + 0xeee4] = 1;
    f.ram[tile(23, 12) + 7] = 0;
    write32(&mut f.ram, START + 0xeee8 + 2, packed(18, 9));
    write32(&mut f.ram, START + 0xeee8 + 6, packed(31, 16));
    let view = f.terrain();
    let dark = |u, v| view.extension(u, v).unwrap().1;
    assert!(!dark(17 * 24, 12 * 24));
    assert!(dark(17 * 24 - 1, 12 * 24));
    assert!(dark(17 * 24, 8 * 24));
    assert!(!dark(17 * 24 + 32, 8 * 24));
    assert!(!dark(32 * 24 - 1, 12 * 24));
    assert!(dark(32 * 24, 12 * 24));
    f.pan(x + 8, y + 7);
    assert_eq!(
        f.terrain().extension(17 * 24, 12 * 24),
        Some((0xac10, false))
    );
}

#[test]
fn exterior_uses_a_checked_wall_and_euclidean_tile_coordinates() {
    let mut f = Fixture::new(1, 1);
    f.ram[START + CAMERA + 0x21] = 2;
    f.ram[DMA_TABLE + 3 * 255] = 1;
    f.ram[DMA_TABLE + 3 * 768 + 1] = 1;
    let view = f.terrain();
    assert_eq!(view.extension(-1, -1), Some((0xac18, true)));
    assert_eq!(view.extension(-24, -24), Some((0xac10, true)));
    assert_eq!(view.extension(1344, 0), Some((0xac10, true)));
    assert_eq!(view.extension(i32::MAX, i32::MIN), None);
    assert_eq!(view.entry(-1, -1), None);
    f.ram[DMA_TABLE + 3 * 768 + 1] = 2;
    assert_eq!(f.terrain().extension(-1, -1), None);
    f.ram[DMA_TABLE + 3 * 255] = 2;
    assert_eq!(f.terrain().extension(-1, -1), None);
}

#[test]
fn opaque_or_unqualified_secondary_planes_refuse_the_extension_only() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x24] = 1;
    let io = f.terrain_io();
    for at in [0, 30, OVERLAY_MAP, OVERLAY_MAP + 1534] {
        let view = f.overlay(&io, Some(at));
        assert!(view.entry(0, 0).is_some());
        assert_eq!(view.extension(0, 0), None);
    }
    for at in [0x0c, 0x18, 0x1a, 0x50, 0x52] {
        let mut mismatch = io;
        mismatch[at] ^= 1;
        assert_eq!(f.overlay(&mismatch, None).extension(0, 0), None);
    }
    assert_eq!(f.probe().unwrap().extension(0, 0), None);
    f.ram[START + CAMERA + 0x35] = 1;
    assert_eq!(f.terrain().extension(0, 0), None);
}

#[test]
fn short_sight_keeps_the_veil_without_expanding_actor_visibility() {
    let mut f = Fixture::new(23, 12);
    for x in 20..=27 {
        write16(&mut f.ram, tile(x, 12), 1);
    }
    let near = 24 * 24;
    let far = 25 * 24;
    let row = 12 * 24;
    for range in [1, 2] {
        f.ram[START + CAMERA + 0x21] = range;
        let view = f.terrain();
        assert_eq!(view.light_tile(near, row), Some(false));
        assert_eq!(view.light_tile(far, row), Some(false));
        assert_eq!(view.sight().unwrap().level(far + 23, row), 0);
        assert!(view.scene.in_sight(12 * 56 + 24));
        assert_eq!(view.scene.in_sight(12 * 56 + 25), range == 2);
        let (x, y) = view.camera();
        assert!(!view.extension(x + 128, y + 96).unwrap().1);
        assert!(view.extension(x + 176, y + 96).unwrap().1);
        assert!(!view.full_skylight());
    }
    f.ram[START + CAMERA + 0x21] = 1;
    f.ram[START + 0xeee4] = 1;
    f.ram[tile(23, 12) + 7] = 0;
    write32(&mut f.ram, START + 0xeee8 + 2, packed(21, 10));
    write32(&mut f.ram, START + 0xeee8 + 6, packed(26, 15));
    let view = f.terrain();
    assert_eq!(view.light_tile(far, row), Some(false));
    assert_eq!(view.sight().unwrap().level(27 * 24, row), 0);
}

#[test]
fn the_veil_clips_pixels_without_dropping_the_whole_light_site() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x21] = 1;
    let view = f.terrain();
    let sight = view.sight().unwrap();
    let (x, y) = view.camera();
    let mut last = 255;
    for i in 128..192 {
        let level = sight.level(x + i, y + 96);
        assert!(level <= last);
        assert!(last - level < 36);
        if view.extension(x + i, y + 96).unwrap().1 {
            assert_eq!(level, 0);
        }
        last = level;
    }
    assert_eq!(last, 0);
}

#[test]
fn only_discovered_lit_floor_water_and_lava_can_emit() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x24] = 1;
    let at = tile(24, 12);
    let at_pixel = |f: &Fixture| f.terrain().light_tile(24 * 24, 12 * 24);
    assert!(f.terrain().full_skylight());
    for (class, expected) in [(0, None), (1, Some(false)), (2, Some(true)), (3, None)] {
        write16(&mut f.ram, at, class);
        assert_eq!(at_pixel(&f), expected);
    }
    write16(&mut f.ram, at, 2);
    for (material, expected) in [(0, Some(true)), (1, Some(true)), (2, None), (3, None)] {
        f.ram[super::relief::SECONDARY] = material;
        assert_eq!(at_pixel(&f), expected);
    }
    write16(&mut f.ram, at, 1);
    for hidden in [0, 1, 2] {
        write16(&mut f.ram, at + 2, hidden);
        assert_eq!(at_pixel(&f), None);
    }
    assert_eq!(f.terrain().light_tile(-24, 0), None);
}

#[test]
fn full_visibility_overrides_only_the_three_qualified_ranges() {
    let mut f = Fixture::new(23, 12);
    let at = tile(28, 12);
    write16(&mut f.ram, at, 1);
    for flag in [0x23, 0x24] {
        f.ram[START + CAMERA + flag] = 1;
        for range in 0..=4 {
            f.ram[START + CAMERA + 0x21] = range;
            let v = f.terrain();
            assert_eq!(v.full_skylight(), range <= 2);
            assert_eq!(
                v.light_tile(28 * 24, 12 * 24),
                (range <= 2).then_some(false)
            );
        }
        f.ram[START + CAMERA + flag] = 0;
    }
}

#[test]
fn no_light_is_inferred_from_unsupported_range_or_broken_room() {
    let mut f = Fixture::new(23, 12);
    for range in [0, 3, 4] {
        f.ram[START + CAMERA + 0x21] = range;
        assert_eq!(f.terrain().extension(0, 0), None);
    }
    f.ram[START + CAMERA + 0x21] = 2;
    f.ram[tile(23, 12) + 7] = 0;
    assert_eq!(f.terrain().extension(0, 0), None);
    f.ram[START + 0xeee4] = 1;
    write32(&mut f.ram, START + 0xeee8 + 2, packed(5, 5));
    write32(&mut f.ram, START + 0xeee8 + 6, packed(13, 9));
    assert_eq!(f.terrain().extension(0, 0), None);
    write32(&mut f.ram, START + 0xeee8 + 6, packed(57, 18));
    assert_eq!(f.terrain().extension(0, 0), None);
}

const ACTOR: usize = START + ENTITIES;
const CTRL: usize = ACTOR + 0x2c;
const INFO: usize = START + 0x7f4;
const FRAME: usize = 0x92000;

fn with_actor() -> Fixture {
    let mut f = Fixture::new(23, 12);
    let r = &mut f.ram;
    write32(r, START + 0x12b28, BASE + ENTITIES as u32);
    write32(r, START + 0x12b28 + 0x50, BASE + ENTITIES as u32);
    write32(r, ACTOR + 0xb4, BASE + 0x7f4);
    write32(r, ACTOR + 12, (23 * 24 + 12) << 8);
    write32(r, ACTOR + 16, (12 * 24 + 16) << 8);
    r[ACTOR + 32] = 1;
    write16(r, ACTOR + 0x26, 34);
    write16(r, INFO + 4, 121);
    write16(r, INFO + 16, 23);
    write16(r, CTRL + 2, 0x0231);
    write16(r, CTRL + 0x10, 0xf3ff);
    write16(r, CTRL + 0x12, 0xffff);
    write16(r, CTRL + 0x14, 0xf3ff);
    write16(r, CTRL + 0x1a, 0x800);
    write32(r, CTRL + 0x1c, packed(128, 108));
    write16(r, CTRL + 0x32, 7);
    r[CTRL + 0x41] = 0x12;
    write32(r, CTRL + 0x54, RAM_BASE + 0x91000);
    write16(r, CTRL + 0x3a, 3);
    write32(r, 0x91000 + 4 * 3, RAM_BASE + FRAME as u32);
    write16(r, FRAME + 4, 0xe0); // -32 from the feet.
    write16(r, FRAME + 6, 0x88f0); // Last part, -16 horizontal, 32x32.
    f
}

fn team_fixture() -> Fixture {
    let mut f = with_actor();
    let r = &mut f.ram;
    r[START + 0x749] = 4;
    for (i, v) in [4, 8, 23, 36].into_iter().enumerate() {
        write16(r, START + CAMERA + 0x3c + 2 * i, v);
    }
    r[INFO + 7] = 1;
    r[INFO + 10] = 8;
    write16(r, INFO + 0x12, 32);
    write16(r, INFO + 0x16, 4);
    for slot in 1..=2 {
        let entity = ACTOR + slot * ENTITY_SIZE;
        let info = INFO + slot * 0x240;
        let ptr = RAM_BASE + entity as u32;
        write32(r, START + 0x12b28 + slot * 4, ptr);
        write32(r, START + 0x12b28 + 0x50 + slot * 4, ptr);
        write32(r, entity, 1);
        write32(r, entity + 4, packed(23 + slot, 12));
        write32(r, entity + 0xb4, RAM_BASE + info as u32);
        write32(r, tile(23 + slot, 12) + 12, ptr);
        write16(r, info + 2, 900);
        write16(r, info + 4, 120 + slot as u16);
        r[info + 6] = u8::from(slot == 2);
        r[info + 10] = 11;
        write16(r, info + 12, slot as u16);
        write16(r, info + 0x10, 43);
        write16(r, info + 0x12, 48);
    }
    f
}

#[test]
fn party_uses_live_health_bonus_and_apparent_identity_only() {
    let f = team_fixture();
    let party = f.probe().unwrap().party().unwrap();
    assert_eq!(party.floor, 4);
    let chief = party.members[0].unwrap();
    let other = party.members[1].unwrap();
    assert!(chief.leader && !other.leader);
    assert_eq!((chief.level, chief.hp, chief.max_hp), (8, 23, 36));
    assert_eq!(
        (other.kind, other.level, other.hp, other.max_hp),
        (121, 11, 43, 48)
    );
    assert!(party.members[2..].iter().all(Option::is_none));
}

#[test]
fn masked_mismatched_or_missing_numbers_hide_the_whole_party() {
    let mut f = team_fixture();
    for at in [0x3c, 0x3e, 0x40, 0x42] {
        let n = START + CAMERA + at;
        let old = half(&f.ram, n);
        for bad in [0, old + 1, u16::MAX] {
            write16(&mut f.ram, n, bad);
            assert!(f.probe().unwrap().party().is_none());
        }
        write16(&mut f.ram, n, old);
    }
    f.ram[START + CAMERA + 0x31] = 1;
    assert!(f.probe().unwrap().party().is_none());
}

#[test]
fn stale_team_indices_and_unverified_actors_cannot_supply_stats() {
    let mut f = team_fixture();
    let peer = INFO + 0x240;
    for at in [
        peer + 7,
        peer + 12,
        INFO + 7,
        ACTOR + ENTITY_SIZE + 0xb4,
        START + 0x12b28 + 0x54,
        tile(24, 12) + 12,
    ] {
        f.ram[at] ^= 1;
        assert!(f.probe().unwrap().party().is_none(), "{at:x}");
        f.ram[at] ^= 1;
    }
    for hp in [0, 49, u16::MAX] {
        write16(&mut f.ram, peer + 0x10, hp);
        assert!(f.probe().unwrap().party().is_none());
    }
}

const MINI: usize = START + 0x1a264;
const MINI_MAP: usize = 0xd800;

fn mini_tile(x: usize, y: usize) -> usize {
    MINI + 64 * ((y / 8) * 28 + x / 8) + 8 * (y % 8) + x % 8
}

fn minimap_fixture() -> (Fixture, [u8; 0x18]) {
    let mut f = team_fixture();
    f.ram[MINI + 0xe444] = 1;
    f.ram[MINI + 0xe447] = 1;
    f.ram[mini_tile(0, 0)] = 7;
    f.ram[mini_tile(15, 9)] = 8;
    f.ram[mini_tile(223, 119)] = 9;
    let mut io = [0; 0x18];
    write32(&mut io, 0, 0x4021_1f18);
    write16(&mut io, 0xa, 0x1b80);
    (f, io)
}

fn mini_read(f: &Fixture, at: usize) -> u16 {
    if at < MINI_MAP {
        assert!((64..449 * 64).contains(&at));
        half(&f.ram, MINI + at - 64)
    } else {
        let n = (at - MINI_MAP) / 2;
        let x = n % 32;
        let y = n / 32;
        assert!((1..=28).contains(&x) && (1..=16).contains(&y));
        0x1000 | ((y - 1) * 28 + x) as u16
    }
}

#[test]
fn minimap_uses_exact_tiled_indices_and_keeps_transparency() {
    let (f, io) = minimap_fixture();
    let view = f.probe().unwrap();
    let m = view.minimap(&io, |at| mini_read(&f, at)).unwrap();
    assert_eq!(m.index(0, 0), Some(7));
    assert_eq!(m.index(15, 9), Some(8));
    assert_eq!(m.index(223, 119), Some(9));
    for (x, y) in [
        (1, 0),
        (223, 127),
        (224, 0),
        (0, 128),
        (usize::MAX, usize::MAX),
    ] {
        assert_eq!(m.index(x, y), None);
    }
}

#[test]
fn minimap_rejects_stale_ui_unseen_cells_and_disagreements_even_on_blank_tiles() {
    let (mut f, mut io) = minimap_fixture();
    for at in [
        MINI + 0xe447,
        MINI + 0xe445,
        tile(0, 2) + 2,
        tile(55, 31) + 2,
        mini_tile(0, 120),
    ] {
        f.ram[at] ^= 1;
        let view = f.probe().unwrap();
        assert!(
            view.minimap(&io, |at| mini_read(&f, at)).is_none(),
            "{at:x}"
        );
        f.ram[at] ^= 1;
    }
    let view = f.probe().unwrap();
    for (at, bit) in [(0x14, 1), (0x16, 1), (10, 0x80), (3, 0x40), (1, 2)] {
        io[at] ^= bit;
        assert!(view.minimap(&io, |_| unreachable!()).is_none());
        io[at] ^= bit;
    }
    for (bad, bit) in [
        (64, 1),
        (64 * 448 + 62, 1),
        (MINI_MAP + 66, 0x400),
        (MINI_MAP + 68, 0x1000),
    ] {
        assert!(
            view.minimap(&io, |at| mini_read(&f, at)
                ^ if at == bad { bit } else { 0 })
                .is_none()
        );
    }
    assert!(view.minimap(&io[..23], |_| unreachable!()).is_none());
}

#[test]
fn map_and_team_suppression_are_independent() {
    let (mut f, io) = minimap_fixture();
    f.ram[MINI + 0xe447] = 0;
    let view = f.probe().unwrap();
    assert!(view.party().is_some());
    assert!(view.minimap(&io, |_| unreachable!()).is_none());
    f.ram[MINI + 0xe447] = 1;
    f.ram[MINI..MINI + 0x7000].fill(0);
    assert!(
        f.probe()
            .unwrap()
            .minimap(&io, |at| mini_read(&f, at))
            .is_none()
    );
}

#[test]
fn only_the_native_blinking_object_can_supply_a_leader_center() {
    let (f, io) = minimap_fixture();
    let view = f.probe().unwrap();
    let m = view.minimap(&io, |at| mini_read(&f, at)).unwrap();
    let mut objects = [0u8; 1024];
    assert!(m.leader(&objects).is_none());
    write16(&mut objects, 0, 0x2000 | 48);
    write16(&mut objects, 2, 100);
    write16(&mut objects, 4, 71);
    assert_eq!(m.leader(&objects), Some((94, 42)));
    assert!(m.leader(&objects[..8]).is_none());
    for (at, bit) in [(0, 1), (1, 2), (1, 32), (2, 1), (3, 128), (5, 4)] {
        objects[at] ^= bit;
        assert!(m.leader(&objects).is_none());
        objects[at] ^= bit;
    }
    objects.copy_within(0..8, 8);
    assert!(m.leader(&objects).is_none());
    objects[0..8].fill(0);
    assert!(m.leader(&objects).is_none());
}

#[test]
fn match_controls_before_proposing_a_native_object() {
    let mut f = with_actor();
    let view = f.probe().unwrap();
    let actor = view.actors().next().unwrap();
    assert_eq!((actor.id, actor.kind), (34, 121));
    assert_eq!((actor.x, actor.y), (564, 304));
    let fragment = view.fragments().next().unwrap();
    assert_eq!((fragment.x, fragment.y), (112, 76));
    assert_eq!(fragment.attributes, [0x204c, 0x8070, 0x2807]);
    f.ram[CTRL + 0x41] = 2;
    let narrow = f.probe().unwrap().fragments().next().unwrap();
    assert_eq!(narrow.attributes, [0x004c, 0x8070, 0x2807]);
    assert_ne!(narrow.identity, fragment.identity);
    f.ram[CTRL + 0x41] = 0x12;
    f.ram[ACTOR + 0x26] += 1;
    assert_ne!(
        f.probe().unwrap().fragments().next().unwrap().identity,
        fragment.identity
    );
}

#[test]
fn signed_fragment_position_precedes_adjustments_and_native_wrap() {
    let mut f = with_actor();
    write16(&mut f.ram, CTRL + 0x20, (-119_i16) as u16);
    write16(&mut f.ram, CTRL + 0x22, (-81_i16) as u16);
    write16(&mut f.ram, CTRL + 0x1a, 0xc00);
    let fragment = f.probe().unwrap().fragments().next().unwrap();
    assert_eq!((fragment.x, fragment.y), (-7, -5));
    assert_eq!(fragment.attributes, [0x20fb, 0x81f9, 0x2c07]);
    for dx in [-144_i16, 144_i16, 512_i16] {
        write16(&mut f.ram, CTRL + 0x20, dx as u16);
        assert!(f.probe().unwrap().fragments().next().is_none());
    }
}

#[test]
fn invalid_or_unsupported_frames_cannot_override_the_native_object_list() {
    let mut f = with_actor();
    for (at, bit) in [
        (FRAME + 7, 8),
        (FRAME + 8, 1),
        (CTRL + 0x41, 32),
        (CTRL + 0x60, 1),
        (CTRL + 0x33, 4),
        (CTRL + 0x54, 2),
        (0x91000 + 12, 1),
        (FRAME + 5, 0xc0),
    ] {
        f.ram[at] ^= bit;
        assert!(f.probe().unwrap().fragments().next().is_none(), "{at:x}");
        f.ram[at] ^= bit;
    }
    f.io[0] ^= 0x10;
    assert!(f.probe().unwrap().fragments().next().is_none());
    f.io[0] ^= 0x10;
    write32(&mut f.ram, CTRL + 0x54, 0xffff_fffc);
    assert!(f.probe().unwrap().fragments().next().is_none());
}

#[test]
fn invisible_unlisted_inactive_or_stale_actors_are_excluded() {
    let mut f = with_actor();
    for (at, bit) in [
        (ACTOR + 32, 1),
        (ACTOR + 0x22, 2),
        (ACTOR + 0xb4, 4),
        (INFO + 0xef, 1),
        (INFO + 0x170, 1),
        (INFO + 16, 23),
        (CTRL + 0x1c, 1),
        (CTRL + 0x78, 4),
        (START + 0x12b28, 4),
        (START + 0x12b28 + 0x50, 4),
    ] {
        f.ram[at] ^= bit;
        let view = f.probe().unwrap();
        assert_eq!(view.actors().count(), 0, "{at:x}");
        assert_eq!(view.fragments().count(), 0);
        f.ram[at] ^= bit;
    }
    f.ram[INFO + 0x172] = 1;
    f.ram[INFO + 0x174] = 1;
    assert!(f.probe().unwrap().actors().next().is_none());
}

#[test]
fn signed_origin_native_edges_and_non_wrapping_world() {
    for (x, y) in [(0, 0), (1, 2), (23, 12), (31, 24), (55, 31)] {
        let f = Fixture::new(x, y);
        let view = f.probe().unwrap();
        assert_eq!(view.camera(), (x as i32 * 24 - 116, y as i32 * 24 - 92));
        assert_eq!(view.bounds(), (1344, 768));
        assert_eq!(view.entry(0, 0), Some(0xac10));
        assert_eq!(view.entry(1343, 767), Some(0xac18));
        for (u, v) in [
            (-1, 0),
            (0, -1),
            (1344, 767),
            (0, 768),
            (i32::MAX, i32::MIN),
        ] {
            assert_eq!(view.entry(u, v), None);
            assert!(!view.known(u, v));
        }
    }
}

#[test]
fn offscreen_is_read_from_the_resolved_pattern_and_keeps_flips_and_palette() {
    let mut f = Fixture::new(23, 12);
    write16(&mut f.ram, tile(31, 12) + 4, 399);
    let view = f.probe().unwrap();
    let at = 31 * 24;
    assert!(at > view.camera().0 + 256);
    for y in 0..24 {
        for x in 0..24 {
            assert_eq!(
                view.entry(at + x, 12 * 24 + y),
                Some(0xb840 + (y / 8 * 3 + x / 8) as u16)
            );
        }
    }
    write16(&mut f.ram, tile(31, 12) + 4, 400);
    assert!(f.probe().is_none());
}

#[test]
fn any_mismatch_at_a_partial_edge_or_screen_block_boundary_refuses_the_frame() {
    let mut f = Fixture::new(23, 12);
    let (x, y) = f.probe().unwrap().camera();
    for (u, v) in [(x, y), (x + 255, y + 191), (511, 255), (512, 256)] {
        let i = Fixture::index(u, v);
        f.map[i] ^= 0x400;
        assert!(f.probe().is_none());
        f.map[i] ^= 0x400;
    }
    f.map.fill(0);
    f.pattern(1, 0);
    f.ram[START + PATTERNS..START + SPECIAL].fill(0);
    assert!(f.probe().is_none());
}

#[test]
fn discovery_never_follows_terrain_or_light_alone() {
    let mut f = Fixture::new(23, 12);
    let unknown = tile(45, 28);
    let (x, y) = (45 * 24, 28 * 24);
    f.ram[START + CAMERA + 0x24] = 1;
    for flags in 0..=2 {
        write16(&mut f.ram, unknown + 2, flags);
        let view = f.probe().unwrap();
        assert!(!view.known(x, y));
        assert_eq!(view.entry(x, y), None);
    }
    write16(&mut f.ram, unknown + 2, 1);
    f.ram[START + CAMERA + 0x23] = 1;
    assert!(f.probe().unwrap().known(x, y));
    write16(&mut f.ram, tile(0, 0) + 2, 0);
    assert!(!f.probe().unwrap().known(x, y));
    write16(&mut f.ram, unknown + 2, 3);
    assert!(f.probe().unwrap().known(x, y));
}

#[test]
fn hidden_objects_are_never_promoted_by_a_known_floor() {
    let mut f = Fixture::new(23, 12);
    let entity = f.trap(31, 12);
    let trap = |f: &Fixture| f.probe().unwrap().entry(31 * 24, 12 * 24);
    assert_eq!(trap(&f), Some(0xac10)); // Dark and beyond sight.
    f.ram[tile(31, 12) + 7] = 4;
    f.ram[tile(23, 12) + 7] = 4;
    assert_eq!(trap(&f), Some(0x3c80)); // Same lit room.
    f.ram[entity + 32] = 0;
    assert_eq!(trap(&f), Some(0xac10));
    f.ram[entity + 32] = 1;
    f.ram[START + 0x3fc4] = 0xfe;
    assert_eq!(trap(&f), Some(0xac10));
    write32(&mut f.ram, entity + 0xb4, u32::MAX);
    assert!(f.probe().is_none());
}

#[test]
fn stair_flag_needs_the_main_stairs_position_and_a_qualified_graphic() {
    let mut f = Fixture::new(23, 12);
    let stairs = |f: &Fixture| f.probe().unwrap().entry(31 * 24, 12 * 24);
    f.ram[START + CAMERA + 0x24] = 1;
    write16(&mut f.ram, tile(31, 12), 0x200);
    write16(&mut f.ram, START + GEN + 20, 27);
    assert_eq!(stairs(&f), Some(0xac10));
    write32(&mut f.ram, START + GEN + 0x8c20, packed(31, 12));
    assert_eq!(stairs(&f), Some(0x9c60));
    write16(&mut f.ram, tile(31, 12) + 2, 0);
    assert_eq!(stairs(&f), None);
}

#[test]
fn reject_torn_views_bad_pointers_and_unsupported_visual_states() {
    let mut f = Fixture::new(23, 12);
    for n in [0, OVERLAY_GROUP, DUNGEON_PTR + 7] {
        assert!(Dungeon::probe(&f.ram[..n], &f.io, |_| unreachable!()).is_none());
    }
    assert!(Dungeon::probe(&f.ram, &f.io[..31], |_| unreachable!()).is_none());
    for at in [
        OVERLAY_GROUP,
        DUNGEON_PTR + 4,
        START + POINTERS + 4 * 1791,
        START + CAMERA + 16,
        START + CAMERA + 0x22,
        START + CAMERA + 0x29,
        START + CAMERA + 0x2f,
        START + CAMERA + 0x34,
        tile(23, 12) + 12,
        tile(0, 0) + 16,
    ] {
        f.ram[at] ^= 1;
        assert!(f.probe().is_none(), "{at:x}");
        f.ram[at] ^= 1;
    }
    for (at, bit) in [(0, 0x80), (1, 8), (14, 0x80), (15, 0x40), (28, 1), (30, 1)] {
        f.io[at] ^= bit;
        assert!(f.probe().is_none());
        f.io[at] ^= bit;
    }
    for bad in [0, 0x0209_0003, 0x022d_cb7c, 0x02c0_0000, u32::MAX] {
        write32(&mut f.ram, DUNGEON_PTR, bad);
        write32(&mut f.ram, DUNGEON_PTR + 4, bad);
        assert!(f.probe().is_none());
    }
}

#[test]
fn identity_follows_floor_and_layout_but_not_camera_or_discovery() {
    let mut f = Fixture::new(23, 12);
    let view = f.probe().unwrap();
    let id = view.identity();
    let (x, y) = view.camera();
    f.pan(x - 9, y + 12);
    write16(&mut f.ram, tile(0, 0) + 2, 0);
    assert_eq!(f.probe().unwrap().identity(), id);
    for at in [0x748, 0x749, GEN + 16, GEN + 22, GEN + 0x8c1c, GEN + 0x8c20] {
        f.ram[START + at] ^= 1;
        assert_ne!(f.probe().unwrap().identity(), id);
        f.ram[START + at] ^= 1;
    }
}
