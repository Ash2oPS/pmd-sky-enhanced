use super::*;
use crate::video::{
    Video,
    presentation::{DisplayList, Kind, ONE, Plane, Surface},
};

#[path = "edge/field.rs"]
mod field;

const NPC: usize = PEOPLE + 2 * ACTOR_BYTES;
const C: usize = NPC + 0x198;
const GRAPHICS: usize = 0x130000;
const GROUP: usize = 0x131000;
const SPECIES: usize = 0x140000;
const SPRITES: usize = 0x160000;
const SOURCE: usize = 0x170000;
const ANIM: usize = SOURCE + 0x20;
const IMAGE: usize = SOURCE + 0x40;
const PALETTE: usize = SOURCE + 0x60;
const COLORS: usize = SOURCE + 0x80;
const SLOT: usize = SOURCE + 0x100;
const RUNS: usize = SOURCE + 0x120;
const DATA: usize = SOURCE + 0x200;
const PHASE: usize = SOURCE + 0x500;

struct Lab {
    fixture: Fixture,
    attrs: [[u16; 3]; 128],
}

impl Lab {
    fn new(shadow: bool) -> Self {
        let mut fixture = with_fragment();
        let data = &mut fixture.ram;
        for (n, x) in [76_i16, 112, -61].into_iter().enumerate() {
            let at = PEOPLE + n * ACTOR_BYTES;
            if n > 0 {
                data.copy_within(PEOPLE..PEOPLE + ACTOR_BYTES, at)
            }
            let ctrl = at + 0x198;
            for (off, value) in [
                (0, n as u16),
                (0x42, n as u16),
                (0x198 + 0x1c, x as u16),
                (0x198 + 0x1e, 60),
            ] {
                write16(data, at + off, value)
            }
            for (off, value) in [
                (0x38, 0x0232_23ac),
                (0x3c, ptr(at)),
                (0x128, [0x0300_0743, 0x0300_0002, 0x0300_2358][n]),
                (0x15c, (117 + x as i32 - 8) as u32 * 256),
                (0x164, (117 + x as i32 + 8) as u32 * 256),
                (0x160, 110 * 256),
                (0x168, 126 * 256),
            ] {
                write32(data, at + off, value)
            }
            write32(data, ctrl + 0x20, 0);
        }
        let duration = if shadow { 40 } else { 16 };
        let size = if shadow { 512 } else { 256 };
        let f = FRAGMENTS + 10;
        for (at, value) in [
            (0xb0508, ptr(GRAPHICS)),
            (GRAPHICS + 0x20, 112),
            (GRAPHICS + 0x38, 0x07000000),
            (GRAPHICS + 0x3c, ptr(GROUP)),
            (GRAPHICS + 0x40, 2 + u32::from(shadow)),
            (GRAPHICS + 0x64, 0x06400000),
            (0xb12d0, ptr(SPECIES + 8)),
            (SPECIES, 0x444d),
            (SPECIES + 4, 1155),
            (0xb0524, ptr(SPRITES)),
            (SPRITES + 0x30, ptr(SOURCE)),
            (SOURCE, ptr(ANIM)),
            (SOURCE + 4, ptr(IMAGE)),
            (ANIM, ptr(FRAMES)),
            (IMAGE, ptr(SLOT)),
            (IMAGE + 4, ptr(PALETTE)),
            (PALETTE, ptr(COLORS)),
            (PALETTE + 4, 16 << 16),
            (PALETTE + 8, 0x00ff0000),
            (SLOT, ptr(RUNS)),
            (RUNS + 4, 4),
            (RUNS + 12, ptr(DATA)),
            (RUNS + 16, size - 4),
            (NPC + 0x12c, 9),
            (NPC + 0x150, 0x1ffff),
            (NPC + 0x154, 0x1ffff),
            (NPC + 0x180, 0xffff0807),
            (C + 0x48, ptr(PHASE)),
            (C + 0x4c, ptr(PHASE + 12)),
            (C + 0x58, ptr(SLOT)),
            (C + 0x5c, ptr(PALETTE)),
        ] {
            write32(data, at, value);
        }
        for (at, value) in [
            (SPECIES + 8 + 0x2e, 1),
            (SPRITES + 0x20, 0x200),
            (SPRITES + 0x22, 2),
            (SPRITES + 0x2c, 1),
            (SOURCE + 8, 1),
            (IMAGE + 14, 1),
            (PHASE, duration),
            (PHASE + 2, 1),
            (C, 0x9000),
            (C + 4, 1),
            (C + 6, duration - 1),
            (C + 12, 1),
            (C + 0x32, 2),
            (C + 0x3a, 1),
            (C + 0x3c, 1),
            (C + 0x70, 0),
            (f + 4, if shadow { 0x01e8 } else { 0x41f4 }),
            (f + 6, if shadow { 0x98f0 } else { 0x88f0 }),
            (f + 8, 0xc00),
        ] {
            write16(data, at, value);
        }
        data[DATA..DATA + size as usize - 4].fill(0x32);
        for n in 1..16 {
            data[COLORS + 4 * n] = n as u8 * 8;
        }
        let mut attrs = [[0x200, 0, 0]; 128];
        attrs[0] = [0x4028, 0x903e, 0x5827];
        attrs[1] = [0x4028, 0x9062, 0x5827];
        if shadow {
            attrs[2] = [0x6038, 443, 0xbc1];
        }
        for (n, row) in attrs.iter().take(3).enumerate() {
            for (i, &word) in row.iter().enumerate() {
                write16(data, GROUP + 8 * n + 2 * i, word);
            }
        }
        Self { fixture, attrs }
    }

    fn edge(&self) -> Option<super::super::edges::Edge> {
        self.fixture.probe()?.left_edge(
            &self.attrs,
            |at| if at < 260 { 0 } else { 0x32 },
            |index| index as u16 - 80,
        )
    }
}

#[test]
fn shadow_evidence_ends_before_the_native_center() {
    let lab = Lab::new(true);
    let edge = lab.edge().unwrap();
    assert_eq!((edge.body.x, edge.body.y), (-77, 36));
    assert_eq!(edge.shadow.unwrap().x, -69);
    assert_eq!(lab.fixture.probe().unwrap().fragments().count(), 2);
}

const GROUPS: usize = SOURCE + 0x580;

fn walking_actor() -> Lab {
    const DIRECTIONS: usize = SOURCE + 0x600;
    let mut lab = Lab::new(true);
    let data = &mut lab.fixture.ram;
    for (at, value) in [
        (NPC + 0x0a, 39),
        (NPC + 0x15a, 3),
        (C + 0x1c, 143),
        (SPECIES + 8 + 39 * 68 + 0x2e, 1),
        (C + 0x30, 8),
        (C + 0x76, 7),
        (ANIM + 12, 8),
        (GROUP + 18, 135),
        (GROUP + 24, 36),
        (GROUP + 26, 0x907f),
        (GROUP + 28, 0x5802),
        (PHASE + 12, 16),
        (PHASE + 14, 1),
        (C + 6, 13),
        (C + 12, 99),
    ] {
        write16(data, at, value);
    }
    for (at, value) in [
        (NPC + 0x15c, 252 * 256),
        (NPC + 0x164, 268 * 256),
        (GRAPHICS + 0x40, 4),
        (C + 0x50, ptr(FRAMES + 8)),
        (ANIM + 4, ptr(FRAMES + 8)),
        (C + 0x4c, ptr(PHASE + 24)),
        (ANIM + 8, ptr(GROUPS)),
        (GROUPS + 56, ptr(DIRECTIONS)),
        (GROUPS + 60, 8),
        (DIRECTIONS + 12, ptr(PHASE)),
    ] {
        write32(data, at, value);
    }
    lab.attrs[2][1] = 135;
    lab.attrs[3] = [36, 0x907f, 0x5802];
    lab
}

#[test]
fn ground_costume_needs_the_submitted_species_facing_art_and_loop_phase() {
    use crate::world::dungeon::motion::Motion;
    let mut lab = walking_actor();
    let observe = |f: &Fixture| -> Option<Motion> {
        let mut current = None;
        f.probe()?.motions(
            |i| if i < 260 { 0 } else { 0x32 },
            |index| index as u16 - 80,
            |m, _, side| {
                assert!(side.is_none());
                assert!(current.replace(m).is_none());
            },
        );
        current
    };
    let m = observe(&lab.fixture).unwrap();
    assert_eq!(
        (m.kind, m.animation, m.direction, m.member),
        (39, 7, 3, None)
    );
    assert_eq!((m.x, m.y), (143, 60));
    assert_eq!((m.frame, m.frames, m.elapsed, m.duration), (1, 2, 43, 56));
    for (at, value) in [
        (C + 0x76, 6),
        (NPC + 0x15a, 2),
        (C + 0x3c, 0),
        (C + 0x48, 0),
        (C + 6, 0),
        (C + 12, 98),
        (C + 0x68, 1),
        (GROUP + 18, 144),
        (GROUP + 24, 17),
        (GROUPS + 60, 1),
        (PHASE + 14, 2),
        (COLORS + 60, 0),
        (DATA + 100, 0),
        (SPRITES + 0x24, 1),
        (ANIM + 12, 2),
    ] {
        let old = half(&lab.fixture.ram, at);
        write16(&mut lab.fixture.ram, at, value);
        assert!(observe(&lab.fixture).is_none(), "change at {at:x}");
        write16(&mut lab.fixture.ram, at, old);
    }
}

#[test]
fn stale_animation_script_modes_palette_changes_and_partial_fragments_fail_closed() {
    let mut lab = Lab::new(true);
    assert!(lab.edge().is_some());
    for (offset, change) in [
        (NPC + 4, 0),
        (NPC + 0x12a, 0x380),
        (NPC + 0x154, 1),
        (NPC + 0x184, 1),
        (NPC + 0x16c, 1),
        (PEOPLE + 0x128, 0),
        (CTRL + 0x32, 3),
        (C + 0x1c, 0),
        (C + 0x3c, 0),
        (C + 0x4c, 0),
        (C + 0x6c, 1),
        (C + 12, 0),
        (C + 6, 0),
        (C + 0x5c, 0),
        (C + 0x32, 1023),
        (GROUP, 0),
        (GRAPHICS + 0x40, 2),
        (SPRITES + 0x2c, 0),
        (IMAGE + 14, 0),
        (IMAGE + 10, 1),
        (FRAGMENTS + 16, 0x90f0),
        (FRAGMENTS + 16, 0x9823),
        (FRAGMENTS + 14, 0x0105),
        (RUNS + 16, 507),
        (RUNS + 28, 1),
        (DATA + 506, 0),
        (COLORS + 60, 0),
        (PHASE + 2, 3),
        (PHASE + 8, 1),
        (PHASE, 1),
    ] {
        let old = half(&lab.fixture.ram, offset);
        write16(&mut lab.fixture.ram, offset, change);
        assert!(lab.edge().is_none(), "change at {offset:x}");
        write16(&mut lab.fixture.ram, offset, old);
    }
    lab.attrs[2][0] ^= 1;
    assert!(lab.edge().is_none());
    lab.attrs[2][0] ^= 1;
    lab.attrs[7] = lab.attrs[1];
    assert!(lab.edge().is_none());
}

#[test]
fn shadowless_pose_requires_the_same_actor_and_a_continuous_animation_clock() {
    let mut lab = Lab::new(false);
    let edge = lab.edge().unwrap();
    assert!(edge.shadow.is_none());
    let a: Pulse = edge.pulse;
    assert!(!a.follows(a));
    write16(&mut lab.fixture.ram, C + 12, 2);
    assert!(lab.edge().is_none());
    write16(&mut lab.fixture.ram, C + 6, 14);
    let b = lab.edge().unwrap().pulse;
    assert!(b.follows(a));
    assert!(!a.follows(b));
    write16(&mut lab.fixture.ram, NPC + 2, 756);
    assert!(!lab.edge().unwrap().pulse.follows(a));
}

fn register(video: &mut Video, at: u32, word: u16) {
    let [a, b] = word.to_le_bytes();
    video.write8(true, at, a);
    video.write8(true, at + 1, b);
}

impl Lab {
    fn video(&self) -> Video {
        let mut v = Video::new();
        v.set_bank(0, 0x81);
        v.set_bank(1, 0x82);
        for at in (0xf000..0x10000).step_by(2) {
            register(&mut v, 0x0600_0000 + at as u32, self.fixture.vram(at));
        }
        for j in 1..16 {
            register(&mut v, 0x0500_0200 + (80 + j) * 2, j as u16);
        }
        for at in 260..768 {
            v.write8(true, 0x0640_0000 + at, 0x32);
        }
        for at in 0..512 {
            v.write8(true, 0x0640_0000 + 39 * 128 + at, 0x11);
        }
        for at in 0..128 {
            v.write8(true, 0x0640_0000 + 961 * 128 + at, 1);
        }
        v
    }

    fn render(&self, list: &mut DisplayList, v: &mut Video, step: u64, target: Surface) {
        let mut io = [0; 8192];
        io[..32].copy_from_slice(&self.fixture.io);
        write32(&mut io, 0, 0x0021_1810);
        write16(&mut io, 0x304, 0x203);
        for (n, row) in self.attrs.iter().enumerate() {
            for (i, &value) in row.iter().enumerate() {
                register(v, 0x0700_0000 + (n * 8 + i * 2) as u32, value);
            }
        }
        list.prepare(v, &self.fixture.ram, &io, step, target);
        for line in 0..192 {
            v.render_line(line, &io);
        }
        list.finish(v);
    }

    fn sample(&self, list: &mut DisplayList, v: &mut Video, step: u64) {
        let target = Surface::new(768, 432).unwrap();
        self.render(list, v, step, target);
        assert_eq!(list.stats().kind, Kind::Ground);
        let mut pixels = vec![0; target.pixel_count()];
        assert!(list.draw(target, ONE, &mut pixels));
        let [left, top, w, h] = list.original_rect();
        assert_eq!((w, h), (512, 384));
        for y in 0..h {
            for x in 0..w {
                assert_eq!(
                    pixels[((top + y) * 768 + left + x) as usize],
                    v.screens().1[((y / 2) * 256 + x / 2) as usize]
                );
            }
        }
    }
}

#[test]
fn native_ground_replaces_only_the_verified_body_and_preserves_every_other_pixel() {
    use crate::video::presentation::{Action, Drawing, DungeonArt};
    struct Mark;
    impl DungeonArt for Mark {
        fn drawing(&self, a: Action) -> Option<Drawing<'_>> {
            assert_eq!(
                (a.kind, a.animation, a.direction, a.frame, a.elapsed),
                (39, 7, 3, 1, 43)
            );
            Some(Drawing {
                width: 1,
                height: 1,
                anchor_x: 0,
                anchor_y: 5,
                pixels: &[0xeb, 0x1d, 0x12, 255],
            })
        }
    }
    let mut lab = walking_actor();
    let mut list = DisplayList::new();
    let mut video = lab.video();
    let target = Surface::native_art();
    let mut pixels = vec![0; target.pixel_count()];
    list.dungeon_lighting(true, Some(Box::new(Mark)));
    lab.render(&mut list, &mut video, 0, target);
    assert_eq!(list.stats().costumes, 1);
    assert!(list.draw(target, ONE, &mut pixels));
    assert_eq!(pixels[55 * 256 + 143], 0xff12_1deb);
    for (i, p) in pixels.iter().enumerate() {
        if !(127..159).contains(&(i % 256)) || !(36..68).contains(&(i / 256)) {
            assert_eq!(*p, video.screens().1[i]);
        }
    }
    write16(&mut lab.fixture.ram, NPC + 0x15a, 2);
    lab.render(&mut list, &mut video, 1, target);
    assert_eq!(list.stats().costumes, 0);
    assert!(list.draw(target, ONE, &mut pixels));
    assert!(pixels == video.screens().1);
    list.dungeon_lighting(true, None);
    lab.render(&mut list, &mut video, 2, target);
    assert!(list.quads().is_empty());
}

#[test]
fn rendered_clock_stops_on_staleness_discontinuity_or_an_unknown_object() {
    let mut lab = Lab::new(false);
    let mut list = DisplayList::new();
    let mut v = lab.video();
    for (step, (ticks, expected)) in [
        (1, 0),
        (2, 1),
        (2, 0),
        (3, 0),
        (4, 1),
        (5, 0),
        (6, 0),
        (7, 0),
    ]
    .into_iter()
    .enumerate()
    {
        write16(&mut lab.fixture.ram, C + 12, ticks);
        write16(&mut lab.fixture.ram, C + 6, 16 - ticks);
        match step {
            3 => list.discontinuity(),
            5 => register(&mut v, 0x0500_0200 + 82 * 2, 31),
            6 => register(&mut v, 0x0500_0200 + 82 * 2, 2),
            7 => lab.attrs[80] = [0, 0, 0],
            _ => {}
        }
        lab.sample(&mut list, &mut v, step as u64);
        assert_eq!(list.stats().extra_objects, expected, "step {step}");
    }
}

#[test]
fn shadow_and_body_never_claim_the_center_and_rejoin_the_native_order() {
    let mut lab = Lab::new(true);
    let mut list = DisplayList::new();
    let mut video = lab.video();
    lab.sample(&mut list, &mut video, 0);
    assert_eq!(list.stats().extra_objects, 2);
    for (step, x) in [(1, -49i16), (2, -48)] {
        let data = &mut lab.fixture.ram;
        write16(data, C + 0x1c, x as u16);
        write32(data, NPC + 0x15c, (117 + x as i32 - 8) as u32 * 256);
        write32(data, NPC + 0x164, (117 + x as i32 + 8) as u32 * 256);
        lab.attrs[2][1] = (x - 8) as u16 & 511;
        write16(data, GROUP + 18, lab.attrs[2][1]);
        if step == 2 {
            let body = lab.fixture.probe().unwrap().fragments().nth(2).unwrap();
            assert_eq!(body.x, -64);
            lab.attrs[3] = body.attributes;
        }
        lab.sample(&mut list, &mut video, step);
        assert_eq!(list.stats().extra_objects, 2);
    }
    let pose = list
        .quads()
        .iter()
        .find(|q| q.plane == Plane::Actor && q.data[3] == 32)
        .unwrap();
    assert_eq!(pose.position(ONE).0 - pose.position(0).0, 2);
}

#[test]
fn transparent_shadow_gives_no_render_permission() {
    let lab = Lab::new(true);
    let mut list = DisplayList::new();
    let mut video = lab.video();
    for at in 0..128 {
        video.write8(true, 0x0640_0000 + 961 * 128 + at, 0);
    }
    lab.sample(&mut list, &mut video, 0);
    assert_eq!(list.stats().extra_objects, 0);
}

#[test]
fn clock_uses_the_entire_loop_and_rejects_an_unterminated_or_shifted_sequence() {
    let mut lab = Lab::new(true);
    // A long pose plus two brief poses. Elapsed 49 is one cycle of 45
    // followed by four ticks of the first pose. It is not a multiple of 40.
    for (at, value) in [
        (PHASE + 12, 3),
        (PHASE + 14, 2),
        (PHASE + 24, 2),
        (PHASE + 26, 3),
        (C + 12, 49),
        (C + 6, 36),
    ] {
        write16(&mut lab.fixture.ram, at, value);
    }
    assert!(lab.edge().is_some());
    for (offset, value) in [
        (PHASE + 12, 4),
        (PHASE + 12, 0x103),
        (PHASE + 14, 1024),
        (C + 12, 44),
        (C + 6, 35),
    ] {
        let old = half(&lab.fixture.ram, offset);
        write16(&mut lab.fixture.ram, offset, value);
        assert!(lab.edge().is_none(), "offset {offset:x}");
        write16(&mut lab.fixture.ram, offset, old);
    }
    write16(&mut lab.fixture.ram, C + 12, 4);
    for i in 3..=8 {
        write16(&mut lab.fixture.ram, PHASE + i * 12, 1);
    }
    assert!(lab.edge().is_none());
}

#[test]
fn an_unsubmitted_lower_tile_can_still_cover_the_verified_allocation() {
    let mut lab = Lab::new(true);
    assert!(lab.edge().is_some());
    let data = &mut lab.fixture.ram;
    let other = NPC + ACTOR_BYTES;
    data.copy_within(NPC..other, other);
    write16(data, other, 3);
    write16(data, other + 0x42, 3);
    write32(data, other + 0x3c, ptr(other));
    write32(data, other + 0x15c, 10 * 256);
    write32(data, other + 0x164, 26 * 256);
    write16(data, other + 0x198 + 0x32, 1);
    assert!(lab.edge().is_none());
    write16(&mut lab.fixture.ram, other + 0x198 + 0x32, 6);
    assert!(lab.edge().is_some());
}

impl Lab {
    // Keep the NPC at world X=53. The party walks right with the camera.
    // After X=-64, the engine stops updating both the screen X and clock.
    fn walk(&mut self, x: i16, tick: u16, shadow: bool) {
        let camera = (53 - i32::from(x)) as u32;
        self.fixture.pan(camera, 58);
        let scroll = 16 + (camera & 7);
        write16(&mut self.fixture.io, 0x1c, scroll as u16);
        let data = &mut self.fixture.ram;
        write32(data, START + 0x25c, scroll);
        for (i, wx) in [camera + 76, camera + 112, 53].into_iter().enumerate() {
            let actor = PEOPLE + i * ACTOR_BYTES;
            write32(data, actor + 0x15c, (wx - 8) * 256);
            write32(data, actor + 0x164, (wx + 8) * 256);
        }
        write16(data, C + 0x1c, x.max(-64) as u16);
        write16(data, C + 12, tick);
        write16(data, C + 6, (if shadow { 40 } else { 16 }) - tick);
        self.attrs[2..].fill([0x200, 0, 0]);
        let mut count = 2;
        if shadow {
            // A second live actor uses this shadow tile even when the NPC
            // has just crossed the submission boundary.
            write16(data, CTRL + 0x70, 0);
            self.attrs[count] = [0x6038, 68, 0xbc1];
            count += 1;
            if x >= -64 {
                self.attrs[count] = [0x6038, (x - 8) as u16 & 511, 0xbc1];
                count += 1;
            }
        }
        if x >= -48 {
            self.attrs[count] = [0x4030, 0x8000 | ((x - 16) as u16 & 511), 0x5802];
            count += 1;
        }
        write32(data, GRAPHICS + 0x40, count as u32);
        for (i, entry) in self.attrs[..count].iter().enumerate() {
            for (j, v) in entry.iter().enumerate() {
                write16(data, GROUP + i * 8 + j * 2, *v);
            }
        }
    }

    fn show(&self, list: &mut DisplayList, step: u64) -> usize {
        self.sample(list, &mut self.video(), step);
        list.stats().extra_objects
    }
}

#[test]
fn last_real_submission_authorizes_the_first_missing_pose_but_never_a_duplicate() {
    let mut lab = Lab::new(false);
    let mut list = DisplayList::new();
    for (step, x) in [-48, -49, -50, -49, -48].into_iter().enumerate() {
        lab.walk(x, step as u16 + 1, false);
        assert_eq!(lab.show(&mut list, step as u64), 1, "x={x}");
        let [left, ..] = list.original_rect();
        let actors = list
            .quads()
            .iter()
            .filter(|q| q.plane == Plane::Actor && q.data[6] < left);
        assert_eq!(actors.count(), 1);
    }
    lab.walk(-49, 2, false);
    assert_eq!(lab.show(&mut DisplayList::new(), 1), 0);
}

#[test]
fn held_body_uses_the_current_texture_and_resumes_at_the_boundary() {
    let mut lab = Lab::new(false);
    let mut list = DisplayList::new();
    for (step, (x, tick, count)) in [
        (-63, 1, 0),
        (-64, 2, 1),
        (-65, 2, 1),
        (-66, 2, 1),
        (-66, 2, 1),
        (-65, 2, 1),
        (-64, 3, 1),
        (-63, 4, 1),
    ]
    .into_iter()
    .enumerate()
    {
        lab.walk(x, tick, false);
        assert_eq!(lab.show(&mut list, step as u64), count, "step={step}");
        if count > 0 {
            let [left, ..] = list.original_rect();
            let body = list
                .quads()
                .iter()
                .find(|q| q.plane == Plane::Actor && q.data[6] < left)
                .unwrap();
            assert_eq!(body.data[6], left + (i32::from(x) - 16) * list.scale());
        }
    }
}

#[test]
fn held_pair_is_atomic_and_uses_a_live_shadow_tile_below_the_body() {
    let mut lab = Lab::new(true);
    let mut list = DisplayList::new();
    lab.walk(-64, 8, true);
    assert_eq!(lab.show(&mut list, 4), 2);
    lab.walk(-65, 8, true);
    let ram_before = lab.fixture.ram.clone();
    assert_eq!(lab.show(&mut list, 5), 2);
    assert_eq!(lab.fixture.ram, ram_before);
    let [left, ..] = list.original_rect();
    let widths = list
        .quads()
        .iter()
        .filter(|q| q.plane == Plane::Actor && q.data[6] < left)
        .map(|q| q.data[2])
        .collect::<Vec<_>>();
    assert_eq!(widths, [16, 32]);
    // A live but completely transparent shared shadow is not enough.
    let mut v = lab.video();
    for at in 0..128 {
        v.write8(true, 0x0640_0000 + 961 * 128 + at, 0);
    }
    lab.sample(&mut list, &mut v, 6);
    assert_eq!(list.stats().extra_objects, 0);
    assert_eq!(lab.show(&mut list, 7), 0);
}

#[test]
fn stopped_clocks_cannot_bootstrap_or_survive_a_gap_or_invalidated_state() {
    for scenario in 0..17 {
        let mut lab = Lab::new(true);
        let mut list = DisplayList::new();
        if scenario != 0 {
            lab.walk(-64, 9, true);
            assert_eq!(lab.show(&mut list, 0), 2);
        }
        lab.walk(-65, 9, true);
        let mut v = lab.video();
        let data = &mut lab.fixture.ram;
        match scenario {
            0 | 1 => {}
            2 => list.discontinuity(),
            3 => write16(data, C + 0x1c, (-63_i16) as u16),
            4 => write16(data, NPC + 0x12a, 0x380),
            5 => write16(data, NPC + 2, 12),
            6 => write16(data, NPC + 0x15a, 1),
            7 => {
                write16(data, C + 12, 10);
                write16(data, C + 6, 30);
            }
            8 => {
                lab.attrs[2] = [0x200, 0, 0];
                write32(data, GRAPHICS + 0x40, 2);
            }
            9 => lab.attrs[112] = [0, 0, 0],
            10 => v.write8(true, 0x0640_0000 + 623, 0),
            11 => register(&mut v, 0x0500_0200 + 82 * 2, 31),
            12 => write16(data, NPC + 0x184, 1),
            13 => write32(data, NPC + 0x15c, 47 * 256),
            14 => write32(data, NPC + 0x15c, 45 * 256 + 1),
            15 => write16(data, C + 0x28, 1),
            16 => write16(data, C + 0x2c, 1),
            _ => unreachable!(),
        }
        lab.sample(&mut list, &mut v, if scenario == 1 { 2 } else { 1 });
        assert_eq!(list.stats().extra_objects, 0, "scenario {scenario}");
    }
}
