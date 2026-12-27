use super::*;
use crate::video::{
    Video,
    presentation::{DisplayList, Kind, ONE, Plane, Surface},
};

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

    fn sample(&self, list: &mut DisplayList, v: &mut Video, step: u64) {
        let mut io = [0; 8192];
        io[..32].copy_from_slice(&self.fixture.io);
        write32(&mut io, 0, 0x0021_1810);
        write16(&mut io, 0x304, 0x203);
        for (n, row) in self.attrs.iter().enumerate() {
            for (i, &value) in row.iter().enumerate() {
                register(v, 0x0700_0000 + (n * 8 + i * 2) as u32, value);
            }
        }
        let target = Surface::new(768, 432).unwrap();
        list.prepare(v, &self.fixture.ram, &io, step, target);
        for line in 0..192 {
            v.render_line(line, &io);
        }
        list.finish(v);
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
