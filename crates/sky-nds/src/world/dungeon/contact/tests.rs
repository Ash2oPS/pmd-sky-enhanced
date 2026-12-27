//! Artificial terrain only.
use super::super::{CAMERA, CELL_COUNT, HIDDEN, PATTERNS, Scene, TERRAIN_ONLY, terrain::Terrain};
use super::*;
use std::collections::BTreeMap;

const FULL: u32 = 0xff_ffff;
const WALL: usize = 13 * WIDTH + 20;
const GROUND: usize = WALL + WIDTH;
const CLIP: [i32; 4] = [-512, -384, 512, 384];
type Points = BTreeMap<(i32, i32), u8>;

fn put(bytes: &mut [u8], at: usize, n: u16) {
    bytes[at..at + 2].copy_from_slice(&n.to_le_bytes());
}

#[test]
fn palette_round_trip_checks_every_rgb5_color_and_all_low_bits() {
    let channel = |v: usize| (((v & 31) << 3) | ((v & 31) >> 2)) as u32;
    let mut colors = [0; 512];
    for rgb in 0..32768 {
        let argb =
            0xff00_0000 | (channel(rgb) << 16) | (channel(rgb >> 5) << 8) | channel(rgb >> 10);
        assert!(!Dungeon::on_floor(&colors, argb));
        colors[rgb / 64] = 1 << (rgb % 64);
        assert!(Dungeon::on_floor(&colors, argb));
        for change in [1, 0x100, 0x1_0000, 0x100_0000] {
            assert!(!Dungeon::on_floor(&colors, argb ^ change));
        }
        colors[rgb / 64] = 0;
    }
}

#[test]
fn jagged_edges_rotate_and_stop_at_the_first_hole() {
    for (side, origin, tangent, normal) in [
        (Side::South, (0, 0), (1, 0), (0, 1)),
        (Side::East, (0, 0), (0, 1), (1, 0)),
        (Side::North, (0, 23), (1, 0), (0, -1)),
        (Side::West, (23, 0), (0, 1), (-1, 0)),
    ] {
        let xy = |u: i32, v: i32| {
            (
                origin.0 + tangent.0 * u + normal.0 * v,
                origin.1 + tangent.1 * u + normal.1 * v,
            )
        };
        let mut wall = [0; 24];
        let mut ground = [FULL; 24];
        let mut expected = Points::new();
        for u in 0..24 {
            let length = u % 9;
            for v in 24 - length..24 {
                let (x, y) = xy(u, v);
                wall[y as usize] |= 1 << x;
            }
            if (1..=7).contains(&length) {
                for depth in 0..7 {
                    let v = 24 - length + depth;
                    if u == 2 && v == 25 {
                        let (x, y) = xy(u, 1);
                        ground[y as usize] &= !(1 << x);
                        break;
                    }
                    expected.insert(xy(u, v), depth as u8);
                }
            }
        }
        let mut actual = Points::new();
        side.trace(&wall, &ground, |x, y, d| {
            assert!(actual.insert((x, y), d).is_none());
        });
        assert_eq!(actual, expected);
    }
}

#[test]
fn reject_uniform_or_ambiguous_pairs_on_contrast_and_width() {
    let size = |wall: &Mask, ground: &Mask| {
        let mut count = 0;
        Side::South.trace(wall, ground, |_, _, _| count += 1);
        count
    };
    let mut floor = [FULL; 24];
    let mut wall = [0; 24];
    assert_eq!(size(&floor, &floor), 0);
    assert_eq!(size(&wall, &wall), 0);
    wall[23] = (1 << 11) - 1;
    assert_eq!(size(&wall, &floor), 0);
    wall[23] = (1 << 12) - 1;
    wall[8..10].fill(FULL);
    assert_eq!(size(&wall, &floor), 84);
    wall[10] = 1 << 4;
    assert_eq!(size(&wall, &floor), 0);
    wall[10] = 0;
    floor[4..8].fill(0);
    assert_eq!(size(&wall, &floor), 0);
    floor[4] = FULL;
    floor[14..16].fill(0);
    assert_eq!(size(&wall, &floor), 72);
    floor[13] &= !(1 << 4);
    assert_eq!(size(&wall, &floor), 0);
}

#[test]
fn ambiguous_corner_does_not_invent_a_diagonal_contact() {
    let mut wall = [3 << 22; 24];
    wall[21..].fill(FULL);
    let mut points = Points::new();
    let mut requests = Vec::new();
    for side in [Side::South, Side::East] {
        side.trace(&wall, &[FULL; 24], |x, y, d| {
            if (x, y) == (22, 21) {
                requests.push(d);
            }
            let weight = points.entry((x, y)).or_insert(7);
            *weight = (*weight).min(d);
        });
    }
    // A continuous strip all the way through the wall is ambiguous.
    assert!(requests.is_empty());
    assert!(points.contains_key(&(21, 21)));
    assert!(points.contains_key(&(22, 20)));
    assert!(!points.contains_key(&(23, 23)));
}

struct Fixture {
    data: Vec<u8>,
    io: [u8; 0x70],
    slots: [u16; CELL_COUNT],
    rows: [[u32; 8]; 5],
    palette: [u16; 256],
    camera: (i32, i32),
}

impl Fixture {
    fn new() -> Self {
        let mut data = vec![0; CAMERA + 72];
        let mut io = [0; 0x70];
        io[..4].copy_from_slice(&0x0001_0f08_u32.to_le_bytes());
        put(&mut io, 0xc, 0x4002);
        put(&mut io, 0xe, 0x4003);
        put(&mut io, 0x50, 0x3e41);
        put(&mut io, 0x52, 0x0808);
        let mut slots = [HIDDEN; CELL_COUNT];
        for (index, kind, id) in [(WALL, 0, 1), (GROUND, 1, 2)] {
            let at = CELLS + 20 * index;
            slots[index] = id;
            put(&mut data, at, kind);
            put(&mut data, at + 2, 3);
            put(&mut data, at + 4, id);
        }
        data[NEUTRAL..NEUTRAL + 3].copy_from_slice(&[3; 3]);
        for n in 0..9 {
            put(
                &mut data,
                PATTERNS + 18 + 2 * n,
                if n < 6 { 0x1004 } else { 0x1001 },
            );
            put(&mut data, PATTERNS + 36 + 2 * n, 0x1002);
            put(&mut data, PATTERNS + 54 + 2 * n, 0x2003);
        }
        // The same material occupies different nibbles in two palette banks.
        let mut palette = [0; 256];
        palette[17] = 0x801f;
        palette[18] = 0x83e0;
        palette[35] = 0x801f;
        palette[36] = 0xfc00;
        let mut rows = [[0; 8]; 5];
        rows[1] = [0x2222_2222; 8];
        rows[1][6] = 0x2222_1111;
        rows[1][7] = 0x1111_1111;
        rows[2] = [0x1111_1111; 8];
        rows[3] = [0x3434_3434; 8];
        rows[4] = [0x2222_2222; 8];
        Self {
            data,
            io,
            slots,
            rows,
            palette,
            camera: (480, 312),
        }
    }

    fn sample(&self, clip: [i32; 4], colors: &mut Colors) -> Points {
        let scene = Scene {
            data: &self.data,
            address: 0,
            focus: (20, 14),
            room: 0xff,
            range: 2,
            lit: self.data[CAMERA + 0x21] == 0,
            revealed: false,
            resetting: false,
        };
        let grid = self.data[CAMERA + 0x35] == 1;
        let terrain = Terrain::read(&scene, &self.io, &mut |at| {
            if grid && at < 4096 { 0xf2f1 } else { 0 }
        });
        let dungeon = Dungeon {
            scene,
            ram: &[],
            awaiting_start: false,
            linear_objects: false,
            terrain,
            origin: self.camera,
            slots: self.slots,
        };
        let mut out = Points::new();
        dungeon.contacts(
            &self.io,
            clip,
            |at| {
                assert_eq!(at % 4, 0);
                self.rows[at / 32][at / 4 % 8]
            },
            |i| self.palette[i],
            colors,
            |x, y, d| {
                let best = out.entry((x, y)).or_insert(7);
                *best = (*best).min(d);
            },
        );
        out
    }

    fn points(&self) -> Points {
        self.sample(CLIP, &mut [0; 512])
    }
}

#[test]
fn the_closest_contact_wins_where_two_directions_meet() {
    let mut above = [0; 24];
    above[22..].fill(FULL);
    let left = [1 << 23; 24];
    let mut points = Points::new();
    let mut corner = Vec::new();
    for (side, wall, x0, y0) in [(Side::South, above, 0, -24), (Side::East, left, -24, 0)] {
        side.trace(&wall, &[FULL; 24], |x, y, d| {
            let at = (x + x0, y + y0);
            if at == (0, 0) {
                corner.push(d);
            }
            let best = points.entry(at).or_insert(7);
            *best = (*best).min(d);
        });
    }
    assert_eq!(corner, [2, 1]);
    assert_eq!(points[&(0, 0)], 1);
    assert_eq!(points.len(), 306);
    assert!(!points.contains_key(&(-1, -1)));
}

#[test]
fn descriptors_flip_per_tile_and_palette_matches_by_color() {
    let mut fixture = Fixture::new();
    let normal = fixture.points();
    assert_eq!(normal.len(), 24 * 7);
    for x in 0..24 {
        let start = if x % 8 < 4 { 22 } else { 23 };
        for d in 0..7 {
            assert_eq!(normal[&(x, start + d)], d as u8);
        }
    }
    put(&mut fixture.data, PATTERNS + 30, 0x1401);
    put(&mut fixture.data, PATTERNS + 32, 0x1801);
    let flipped = fixture.points();
    assert_eq!(flipped.len(), 16 * 7);
    assert_eq!(flipped[&(0, 23)], 0);
    assert_eq!(flipped[&(7, 22)], 0);
    assert!(flipped.keys().all(|(x, _)| !(8..16).contains(x)));
    assert_eq!(flipped[&(16, 22)], 0);
    fixture.palette[17] = 0x83e0;
    assert!(fixture.points().is_empty());
}

#[test]
fn crop_includes_partial_cells_and_preserves_world_positions() {
    let mut fixture = Fixture::new();
    let expected = fixture.points();
    let clip = [3, 21, 17, 26];
    let clipped = fixture.sample(clip, &mut [0; 512]);
    let wanted = expected
        .iter()
        .filter(|((x, y), _)| (3..17).contains(x) && (21..26).contains(y))
        .map(|(xy, d)| (*xy, *d))
        .collect::<Points>();
    assert_eq!(clipped, wanted);
    assert!(!clipped.is_empty());
    assert!(fixture.sample([0, 0, 24, 24], &mut [0; 512]).is_empty());
    for (dx, dy) in [(-307, 7), (15, -230), (100, 92), (-300, -202)] {
        fixture.camera = (480 + dx, 312 + dy);
        let shifted = fixture.points();
        let recovered = shifted
            .into_iter()
            .map(|((x, y), d)| ((x + dx, y + dy), d))
            .collect::<Points>();
        assert_eq!(recovered, expected);
    }
    assert_eq!(
        fixture.sample([i32::MIN, i32::MIN, i32::MAX, i32::MAX], &mut [0; 512]),
        fixture.points()
    );
}

#[test]
fn hidden_secondary_special_or_unrelated_cells_cannot_supply_an_edge() {
    let mut fixture = Fixture::new();
    let expected = fixture.points();
    for flags in [2, 3, 0x11, 0x201, 0x8001] {
        put(&mut fixture.data, CELLS + 20 * GROUND, flags);
        assert!(fixture.points().is_empty());
    }
    put(&mut fixture.data, CELLS + 20 * GROUND, 1);
    for visibility in 0..=2 {
        put(&mut fixture.data, CELLS + 20 * GROUND + 2, visibility);
        assert!(fixture.points().is_empty());
    }
    put(&mut fixture.data, CELLS + 20 * GROUND + 2, 3);
    for slot in [2 | HIDDEN, 2 | TERRAIN_ONLY, ORDINARY as u16, 3, 0] {
        fixture.slots[GROUND] = slot;
        assert!(fixture.points().is_empty());
    }
    fixture.slots[GROUND] = 2;
    fixture.slots[WALL - 1] = HIDDEN | 27;
    put(&mut fixture.data, CELLS + 20 * (WALL - 1), 1);
    assert_eq!(fixture.points(), expected);
    fixture.rows[1][0] &= !15;
    assert!(fixture.points().is_empty());
}

#[test]
fn a_verified_grid_keeps_wall_contacts_and_darkness_suppresses_them() {
    let mut fixture = Fixture::new();
    let mut colors = [0; 512];
    let normal = fixture.points();
    assert_eq!(normal.len(), 24 * 7);
    fixture.data[CAMERA + 0x35] = 1;
    assert_eq!(fixture.sample(CLIP, &mut colors), normal);
    assert!(Dungeon::on_floor(&colors, 0xffff_0000));
    assert!(Dungeon::on_floor(&colors, 0xff00_00ff));
    assert!(!Dungeon::on_floor(&colors, 0xff00_ff00));
    fixture.data[CAMERA + 0x35] = 0;
    fixture.data[CAMERA + 0x21] = 2;
    assert!(fixture.points().is_empty());
    fixture.camera = (364, 240);
    assert_eq!(fixture.points().len(), 24 * 7);
}

#[test]
fn invalid_reference_or_transition_clears_previous_colors() {
    let mut fixture = Fixture::new();
    let mut colors = [u64::MAX; 512];
    let mut rejects = |f: &Fixture| {
        colors.fill(u64::MAX);
        assert!(f.sample(CLIP, &mut colors).is_empty());
        assert_eq!(colors, [0; 512]);
    };
    fixture.data[NEUTRAL + 2] = 0;
    rejects(&fixture);
    fixture.data[NEUTRAL + 2] = 3;
    fixture.rows[3][2] &= !0xf0;
    rejects(&fixture);
    fixture.rows[3][2] |= 0x30;
    fixture.palette[36] = fixture.palette[35];
    rejects(&fixture);
    fixture.palette[36] = 0xfc00;
    put(&mut fixture.io, 0x6c, 0x4005);
    rejects(&fixture);
    put(&mut fixture.io, 0x6c, 0);
    put(&mut fixture.io, 0x0e, 0x4083);
    rejects(&fixture);
    put(&mut fixture.io, 0x0e, 0x4003);
    put(&mut fixture.io, 0x50, 0);
    rejects(&fixture);
}

#[test]
fn floor_requires_opaque_canonical_rgb5() {
    let colors = [u64::MAX; 512];
    assert!(Dungeon::on_floor(&colors, 0xff00_ffff));
    assert!(!Dungeon::on_floor(&colors, 0xff00_ffff ^ 1));
    assert!(!Dungeon::on_floor(&colors, 0x4000_ffff));
}
