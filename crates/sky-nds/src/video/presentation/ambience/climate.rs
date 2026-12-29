//! Select the light study for the *loaded* C2SP layout and its place on the
//! journey. Index zero leaves an unsupported room on the ordinary renderer.
use crate::world::dungeon::Dungeon;
use sky_relief::batch::{HEIGHT, LEFT, STRIDE, TINT, TOP, WIDTH};

const FIRST: usize = TINT * STRIDE + 11;
const CENTERS: usize = TINT * STRIDE + 16;
const COLS: usize = 20;
const ROWS: usize = 16;
const PAIRS: usize = COLS * ROWS / 2;
const _: () = assert!(16 + PAIRS <= 256 && (COLS - 2) * 24 >= WIDTH && (ROWS - 2) * 24 >= HEIGHT);

pub(in super::super) fn write(map: &Dungeon<'_>, atlas: &mut [u32]) -> bool {
    let key = map.identity();
    if !publish(key, map.weather(), atlas) {
        return false;
    }
    // Painted rooms have their own fixed origin. Batch::begin clears the
    // entire header, including the grid, before the next scene is prepared.
    if ((key >> 32) as u16) < 170 {
        let Some(grid) = atlas.get_mut(CENTERS..CENTERS + PAIRS) else {
            atlas[FIRST..FIRST + 4].fill(0);
            return false;
        };
        centers(map.camera(), grid, map.room_centers());
    }
    true
}

// Each pair covers two adjacent cell centers. The one-sample apron
// keeps bilinear lookup stable even when the camera straddles the map edge.
fn centers(camera: (i32, i32), grid: &mut [u32], mut at: impl FnMut(i32, i32) -> [u8; 2]) {
    let left = (camera.0 - LEFT as i32 - 12).div_euclid(24);
    let top = (camera.1 - TOP as i32 - 12).div_euclid(24);
    let (rows, _) = grid.as_chunks_mut::<{ COLS / 2 }>();
    for (j, row) in rows.iter_mut().enumerate() {
        let y = top + j as i32;
        for (i, dst) in row.iter_mut().enumerate() {
            let x = left + 2 * i as i32;
            let [ax, ay] = at(x, y);
            let [bx, by] = at(x + 1, y);
            *dst = u32::from_le_bytes([ax, ay, bx, by]);
        }
    }
}

fn publish(key: u64, weather: u8, atlas: &mut [u32]) -> bool {
    let Some(header) = atlas.get_mut(FIRST..FIRST + 4) else {
        return false;
    };
    let Some(cue) = select(
        (key >> 48) as u8,
        (key >> 56) as u8,
        (key >> 32) as u16,
        (key >> 24) as u8,
    ) else {
        header.fill(0);
        return false;
    };
    header.copy_from_slice(&[
        u32::from(cue.index),
        cue.depth.to_bits(),
        cue.stage.to_bits(),
        u32::from(weather),
    ]);
    true
}

#[derive(Debug, PartialEq)]
struct Cue {
    index: u8,
    depth: f32,
    stage: f32,
}

fn progress(at: u8, first: u8, last: u8) -> f32 {
    if first == last {
        0.
    } else {
        f32::from(at - first) / f32::from(last - first)
    }
}

fn select(section: u8, floor: u8, theme: u16, room: u8) -> Option<Cue> {
    // The live floor belongs to this section; its group offset is already
    // accounted for in the other (group, floor) pair in the dungeon state.
    let span = journey(section, floor)?;
    if floor == 0 || floor > span.length {
        return None;
    }
    // A mission or second visit can substitute a whole room after generation.
    // These are single compositions, independent of the hosting floor.
    let special = match (section, theme, room) {
        (_, 60, 111) => 224,
        (_, 196, 112) => 225,
        (_, 197, 112) => 226,
        (_, 198, 149) => 227,
        (43, 183, 74) => 228,
        _ => 0,
    };
    if special != 0 {
        return Some(Cue {
            index: special,
            depth: 0.5,
            stage: 0.,
        });
    }
    if theme != u16::from(span.theme) {
        return None;
    }
    Some(Cue {
        index: span.index,
        depth: progress(floor, 1, span.length),
        stage: progress(floor, span.start, span.end),
    })
}

struct Span {
    index: u8,
    theme: u8,
    length: u8,
    start: u8,
    end: u8,
}

// Art direction sheet. A single section binds a study, a theme and a duration.
// For changes within a section, each (theme, first, last) has its own study.
// Later bands override earlier ones: a recurring background resumes its
// progress at the current depth, notably in the island core and final maze.
#[rustfmt::skip]
fn journey(section: u8, floor: u8) -> Option<Span> {
    let one = |index, theme, length| Some(Span { index, theme, length, start: 1, end: length });
    let many = |base: u8, length, bands: &[(u8, u8, u8)]| {
        let i = bands.iter().rposition(|&(_, start, end)| (start..=end).contains(&floor))?;
        let (theme, start, end) = bands[i];
        Some(Span { index: base + i as u8, theme, length, start, end })
    };
    match section {
        // The coast, expedition and northern desert.
        1 => one(1, 1, 4),
        2 => one(2, 170, 1),
        3 => one(3, 2, 6),
        4 => one(4, 3, 9),
        5 => one(5, 171, 1),
        6 => one(6, 4, 8),
        7 => one(7, 5, 12),
        8 => one(8, 6, 9),
        9 => one(9, 7, 5),
        10 => one(10, 8, 14),
        11 => one(11, 9, 5),
        12 => one(12, 10, 11),
        13 => one(13, 11, 5),
        14 => one(14, 12, 8),
        15 => one(15, 12, 7),
        16 => one(16, 172, 1),
        17 => one(17, 14, 10),
        18 => one(18, 15, 9),
        19 => one(19, 173, 1),
        20 => many(20, 15, &[(17,1,7), (18,8,15)]),
        21 => one(22, 19, 10),
        22 => one(23, 20, 10),
        23 => one(24, 174, 1),
        // The crystals, the stopped world and the temporal tower.
        24 => many(25, 11, &[(22,1,5), (23,6,11)]),
        25 => one(27, 24, 13),
        26 => one(28, 175, 1),
        27 => many(29, 8, &[(26,1,4), (27,5,8)]),
        28 => many(31, 15, &[(28,1,6), (29,7,15)]),
        29 => one(33, 30, 8),
        30 => one(34, 31, 6),
        31 => one(35, 176, 1),
        32 => many(36, 8, &[(33,1,4), (34,5,8)]),
        33 => many(38, 12, &[(35,1,6), (36,7,12)]),
        34 => many(40, 20, &[(37,1,8), (38,9,20)]),
        35 => one(42, 39, 9),
        36 => one(43, 40, 5),
        37 => one(44, 177, 1),
        38 => one(45, 42, 15),
        39 => one(46, 43, 8),
        40 => one(47, 178, 1),
        41 => one(48, 45, 13),
        42 => one(49, 46, 10),
        43 => one(50, 179, 1),
        // The graduation, seals, rift and crater.
        44 => one(51, 48, 13),
        45 => one(52, 180, 1),
        46 => one(53, 88, 20),
        47 => one(54, 82, 10),
        48 => one(55, 82, 4),
        49 => one(56, 82, 1),
        50 => one(57, 51, 20),
        51 => one(58, 52, 18),
        52 => one(59, 52, 4),
        53 => one(60, 52, 1),
        54 => one(61, 126, 3),
        55 => one(62, 126, 1),
        56 => one(63, 49, 3),
        57 => one(64, 49, 1),
        58 => one(65, 127, 4),
        59 => one(66, 127, 1),
        60 => one(67, 49, 5),
        61 => one(68, 181, 1),
        62 => one(69, 53, 19),
        63 => one(70, 54, 17),
        64 => many(71, 15, &[(55,1,14), (56,15,15)]),
        65 => one(73, 56, 9),
        66 => one(74, 56, 1),
        67 => one(75, 57, 15),
        68 => one(76, 58, 14),
        69 => one(77, 182, 1),
        // Optional explorations.
        70 => one(78, 50, 30),
        72 => one(79, 117, 19),
        73 => one(80, 118, 49),
        74 => one(81, 118, 1),
        75 => one(82, 85, 9),
        76 => one(83, 85, 1),
        77 => one(84, 111, 19),
        78 => one(85, 111, 1),
        79 => one(86, 123, 19),
        80 => one(87, 123, 1),
        81 => many(88, 29, &[(125,1,15), (59,16,29)]),
        82 => one(90, 59, 1),
        83 => one(91, 99, 49),
        84 => one(92, 99, 1),
        85 => many(93, 29, &[(62,1,15), (61,16,29)]),
        86 => one(95, 61, 1),
        87 => one(96, 96, 8),
        88 => one(97, 103, 13),
        89 => one(98, 90, 6),
        90 => one(99, 65, 5),
        91 => one(100, 102, 10),
        92 => one(101, 105, 5),
        93 => one(102, 113, 25),
        94 => one(103, 91, 20),
        95 => one(104, 119, 20),
        96 => one(105, 106, 18),
        97 => one(106, 108, 18),
        98 => one(107, 34, 25),
        // The four winds, island core and tower. Similar tiles are intentional.
        99 => many(108, 75, &[(117,1,16), (124,17,34), (126,35,59), (127,60,75)]),
        100 => many(112, 40, &[(7,1,7), (3,8,14), (63,15,25), (64,26,40)]),
        101 => many(116, 40, &[(24,1,9), (5,10,19), (8,20,29), (31,30,40)]),
        102 => many(120, 99, &[
            (25,1,3), (16,4,7), (6,8,12), (1,13,20), (2,21,29),
            (4,30,43), (36,44,60), (8,61,79), (7,80,99),
        ]),
        103 => many(129, 50, &[
            (109,1,7), (114,8,50), (83,14,16), (115,19,25), (112,28,30),
            (116,33,35), (97,38,40), (76,43,45),
        ]),
        104 => many(137, 99, &[
            (25,1,3), (16,4,7), (6,8,12), (1,13,20), (2,21,29),
            (4,30,43), (36,44,60), (8,61,79), (7,80,96), (67,97,99),
        ]),
        // The climb and special episodes.
        107 => one(147, 84, 15),
        108 => many(148, 20, &[(109,1,15), (51,16,20)]),
        109 => one(150, 75, 25),
        110 => one(151, 110, 30),
        111 => one(152, 11, 3),
        112 => one(153, 105, 3),
        113 => one(154, 66, 3),
        114 => one(155, 142, 3),
        115 => one(156, 142, 4),
        116 => one(157, 106, 4),
        117 => one(158, 143, 4),
        118 => one(159, 143, 4),
        119 => one(160, 94, 5),
        120 => one(161, 32, 5),
        121 => one(162, 142, 1),
        122 => one(163, 195, 1),
        123 => one(164, 24, 7),
        124 => one(165, 80, 4),
        125 => one(166, 184, 1),
        126 => one(167, 80, 4),
        127 => one(168, 198, 1),
        128 => one(169, 128, 7),
        129 => one(170, 103, 10),
        130 => one(171, 104, 8),
        131 => one(172, 126, 6),
        132 => one(173, 185, 1),
        133 => one(174, 132, 5),
        134 => one(175, 32, 5),
        135 => one(176, 186, 1),
        136 => one(177, 133, 4),
        137 => one(178, 134, 10),
        138 => one(179, 135, 10),
        139 => one(180, 34, 7),
        140 => one(181, 187, 1),
        141 => one(182, 136, 10),
        142 => many(183, 10, &[(137,1,6), (138,7,10)]),
        143 => one(185, 138, 4),
        144 => one(186, 188, 1),
        145 => one(187, 139, 10),
        146 => one(188, 140, 9),
        147 => one(189, 141, 8),
        148 => one(190, 189, 1),
        149 => one(191, 44, 10),
        150 => one(192, 102, 5),
        151 => one(193, 129, 5),
        152 => one(194, 190, 1),
        153 => one(195, 109, 5),
        154 => one(196, 122, 5),
        155 => one(197, 130, 5),
        156 => one(198, 131, 5),
        157 => one(199, 191, 1),
        158 => one(200, 4, 4),
        159 => one(201, 192, 1),
        160 => one(202, 7, 4),
        161 => one(203, 193, 1),
        162 => one(204, 8, 4),
        163 => one(205, 12, 4),
        164 => one(206, 194, 1),
        174 => many(207, 16, &[(24,1,7), (80,8,16)]),
        // The dojo uses local floor numbers, even though its rooms share a group.
        180 => one(209, 69, 5),
        181 => one(210, 123, 5),
        182 => one(211, 109, 5),
        183 => one(212, 74, 5),
        184 => one(213, 101, 5),
        185 => one(214, 88, 5),
        186 => one(215, 81, 5),
        187 => one(216, 85, 5),
        188 => one(217, 104, 5),
        189 => one(218, 68, 5),
        190 => one(219, 87, 1),
        191 => many(220, 48, &[(79,1,48), (84,23,23), (88,29,29), (112,40,40)]),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
