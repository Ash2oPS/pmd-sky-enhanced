//! An invented actor and two object lists. Never store scene data in tests.
use super::super::super::super::super::{HIDDEN, terrain::Terrain};
use super::super::super::GRAPHICS;
use super::*;

const GFX: usize = ASSET + 0x1000;
const LIST: usize = GFX + 0x100;
type Commands = [[u16; 3]; 128];

#[path = "resident/special.rs"]
mod special;

fn prepare(r: &mut [u8], rows: &[[u16; 3]]) {
    write(r, GFX + 0x40, rows.len() as u32);
    for i in 0..112 {
        let row = rows.get(i).copied().unwrap_or([0x200, 0, 0]);
        for (j, a) in row.into_iter().enumerate() {
            short(r, LIST + 8 * i + 2 * j, a);
        }
    }
}

fn base(target: bool, enemy: bool) -> (Vec<u8>, Commands) {
    let mut r = fixture();
    write(&mut r, GRAPHICS, RAM_BASE + GFX as u32);
    write(&mut r, GFX + 0x20, 112);
    write(&mut r, GFX + 0x38, 0x0700_0000);
    write(&mut r, GFX + 0x3c, RAM_BASE + LIST as u32);
    write(&mut r, GFX + 0x64, 0x0640_0000);
    r[M + 0x160] = 1;
    if enemy {
        short(&mut r, M + 6, 1);
        r[C + 0x41] = 0;
    }
    if target {
        short(&mut r, C + 0x1a, 0x800);
        r[D + CAMERA + 0x35] = 1;
        r[D + CAMERA + 0x20] = 2;
    }
    let mut attrs = [[0x200, 0, 0]; 128];
    let room = map(&r);
    let source = room.animation(0).unwrap();
    let b = source.pose(&r).unwrap().body;
    attrs[0] = b.attributes;
    attrs[1] = shadow(&source, b, 0, !enemy).attributes;
    prepare(&mut r, &attrs[..2]);
    (r, attrs)
}

fn next_step(r: &mut [u8], same_image: bool) {
    short(r, C, 0x8800);
    short(r, C + 6, 4);
    short(r, C + 12, 7);
    write(r, C + 0x4c, RAM_BASE + CLOCK as u32 + 24);
    let next = u16::from(!same_image);
    short(r, C + 0x3a, next);
    short(r, CLOCK + 14, next);
    short(r, CLOCK + 18, 1);
    short(r, C + 0x22, 1);
}

fn panel(r: &[u8]) -> Dungeon<'_> {
    let mut io = [0; 0x54];
    write(&mut io, 0, 0x0f08);
    short(&mut io, 12, 0x4002);
    short(&mut io, 0x50, 0x3e41);
    short(&mut io, 0x52, 0x0808);
    let mut d = map(r);
    let grid = d.scene.targeting();
    d.terrain = Terrain::read(&d.scene, &io, &mut |addr| match addr {
        _ if !grid => 0,
        0 => 0xf2f1,
        1..1536 => 0xf2f0,
        _ => 0,
    });
    assert!(d.terrain.is_some());
    d
}
fn sample(
    r: &[u8],
    attrs: &Commands,
    hidden: bool,
    bad_pixel: bool,
) -> Vec<(Footing, Option<Motion>)> {
    let mut d = panel(r);
    if hidden {
        d.slots[cell((10, 9)).unwrap()] |= HIDDEN;
    }
    let team = r[M + 6] == 0;
    let byte = |addr: usize| {
        let at = if team { 468 * 128 } else { 464 * 128 };
        if (at..at + 64).contains(&addr) {
            if team && addr < at + 36 {
                (addr % 3 + 1) as u8
            } else if !team && addr < at + 28 {
                1
            } else {
                0
            }
        } else if addr == 0x50 * 128 && bad_pixel {
            0
        } else if r[C + 0x41] & 16 != 0 {
            3
        } else {
            0x33
        }
    };
    let mut rows = Vec::new();
    d.edge_pairs(
        attrs,
        byte,
        |_, _| 0,
        |b, g, extra| {
            assert_eq!((b.attributes, g.attributes), (attrs[0], attrs[1]));
            let m = d.motion(b, g, extra, byte);
            if let Some(foot) = m
                .map(Motion::footing)
                .or_else(|| d.footing(b, g, extra, byte))
            {
                rows.push((foot, m));
            }
        },
    );
    d.menu_pairs(attrs, byte, |b, g, foot| {
        assert_eq!((b.attributes, g.attributes), (attrs[0], attrs[1]));
        rows.push((foot, None));
    });
    rows
}

fn horizontal_partner(flip: u16) -> (Vec<u8>, Commands) {
    let (mut r, mut attrs) = base(true, false);
    // Keep the 512 displayed texels but use a single landscape WAN cell
    // centred on the feet. Only the second party slot is on screen.
    for frame in [FIRST, SECOND] {
        short(&mut r, frame + 4, 0x41f0);
        short(&mut r, frame + 6, 0x88f0 | flip);
    }
    let partner = E + ENTITY_SIZE;
    let info = M + MONSTER_SIZE;
    r.copy_within(E..E + ENTITY_SIZE, partner);
    r.copy_within(M..M + MONSTER_SIZE, info);
    write(&mut r, E, 0);
    write(&mut r, D + TABLE, 0);
    for at in [
        D + TABLE + 4,
        D + TABLE + 0x50,
        D + CELLS + 20 * cell((10, 9)).unwrap() + 12,
    ] {
        write(&mut r, at, RAM_BASE + partner as u32);
    }
    write(&mut r, partner + 0xb4, RAM_BASE + info as u32);
    r[info + 7] = 0;
    short(&mut r, info + 12, 1);
    attrs[0] = [0x605c, 0x8070 | flip, 0x850];
    prepare(&mut r, &attrs[..2]);
    (r, attrs)
}

#[test]
fn horizontal_partner_keeps_the_native_grid_anchor_across_a_page_switch() {
    for flip in [0, 0x1000] {
        let (mut r, attrs) = horizontal_partner(flip);
        let check = |r: &[u8]| {
            let got = sample(r, &attrs, false, false);
            assert_eq!(got.len(), 1);
            let (foot, motion) = got[0];
            assert_eq!((foot.x, foot.y, foot.member), (128, 108, Some(1)));
            assert!(!foot.leader && motion.is_none());
            assert!(sample(r, &attrs, true, false).is_empty());
            assert!(sample(r, &attrs, false, true).is_empty());
        };
        check(&r);
        let c = C + ENTITY_SIZE;
        short(&mut r, D + CAMERA + 8, 100);
        short(&mut r, c + 12, 2);
        short(&mut r, c + 6, 5);
        short(&mut r, c, 0x8800);
        short(&mut r, c + 0x3c, u16::MAX);
        prepare(&mut r, &[]);
        check(&r);

        // The next page has moved 24 px but the displayed commands have not.
        short(&mut r, c, 0x8000);
        short(&mut r, c + 0x3c, 0);
        short(&mut r, c + 0x1c, 152);
        let mut next = [attrs[0], attrs[1]];
        for row in &mut next {
            row[1] += 24;
        }
        prepare(&mut r, &next);
        check(&r);
        for i in 0..2 {
            let mut missing = attrs;
            missing[i] = [1, 2, 3];
            assert!(sample(&r, &missing, false, false).is_empty());
            let mut stale = next;
            stale[i] = [1, 2, 3];
            prepare(&mut r, &stale);
            assert!(sample(&r, &attrs, false, false).is_empty());
            prepare(&mut r, &next);
        }
    }
}

#[test]
fn horizontal_exception_requires_a_single_priority_two_idle_ally_on_the_grid() {
    use super::super::super::Live;

    let (r, attrs) = horizontal_partner(0);
    let room = panel(&r);
    let pose = room.animation(1).unwrap().pose(&r).unwrap();
    let mut source = Subject::menu(&room, pose.body, room.origin).unwrap();
    let pair = Group {
        body: pose.body,
        ground: shadow(&source.actor, pose.body, source.size, true),
        strip: None,
    };
    let size = (pose.width, pose.height);
    assert_eq!(size, (32, 16));
    let live = Live::read(&r, &attrs, false).unwrap();
    assert!(room.native_pair(&source, pair, size, &live));
    for wrong in [(16, 16), (32, 8), (64, 16), (32, 17)] {
        assert!(!room.native_pair(&source, pair, wrong, &live));
    }
    let split = Group {
        strip: Some(pair.body),
        ..pair
    };
    assert!(!room.native_pair(&source, split, size, &live));
    // Keep hardware and queued commands in agreement. This isolates the
    // shape and priority tests from a simple command lookup failure.
    let mut alternate = r.clone();
    for (field, bit) in [
        (0, 0x4000),
        (0, 0x2000),
        (1, 0x2000),
        (1, 0x4000),
        (2, 0x400),
        (2, 0x800),
        (2, 0xc00),
    ] {
        let mut changed = pair;
        changed.body.attributes[field] ^= bit;
        let mut rows = attrs;
        rows[0] = changed.body.attributes;
        prepare(&mut alternate, &rows[..2]);
        let altered = Live::read(&alternate, &rows, false).unwrap();
        assert!(!room.native_pair(&source, changed, size, &altered));
    }
    source.member = None;
    assert!(!room.native_pair(&source, pair, size, &live));
    source.member = Some(1);
    source.animation = 0;
    assert!(!room.native_pair(&source, pair, size, &live));
    source.animation = 7;
    prepare(&mut alternate, &attrs[..2]);
    alternate[D + CAMERA + 0x35] = 0;
    assert!(!panel(&alternate).native_pair(&source, pair, size, &live));
}

#[test]
fn tutorial_before_the_numeric_hud_requires_an_idle_ally_and_a_live_disk() {
    let (mut r, mut attrs) = base(false, false);
    r[D + CAMERA + 0x20] = 3;
    r[D + CAMERA + 0x2f] = 1;
    r[D + CAMERA + 0x31] = 1;
    write(&mut r, E + 8, 0xfffe_fffe);
    for cleared in [false, true] {
        if cleared {
            prepare(&mut r, &[]);
        }
        let visible = sample(&r, &attrs, false, false);
        assert_eq!(visible.len(), 1);
        assert!(visible[0].0.leader);
        assert!(sample(&r, &attrs, true, false).is_empty());
        assert!(sample(&r, &attrs, false, true).is_empty());
        for at in [E + 8, M + 6, D + CAMERA + 0x20, D + CAMERA + 0x2c] {
            r[at] ^= 1;
            assert!(sample(&r, &attrs, false, false).is_empty());
            r[at] ^= 1;
        }
        attrs[1][1] -= 1;
        assert!(sample(&r, &attrs, false, false).is_empty());
        attrs[1][1] += 1;
    }
}

#[test]
fn a_hovering_partner_keeps_a_horizontal_pose_while_the_next_pose_uploads() {
    for (animation, flip) in [(0, 0), (7, 0x1000)] {
        let (mut r, mut attrs) = horizontal_partner(flip);
        let e = E + ENTITY_SIZE;
        let c = e + 0x2c;
        r[D + CAMERA + 0x35] = 0;
        r[D + CAMERA + 0x20] = 0;
        short(&mut r, c + 0x1a, 0xc00);
        short(&mut r, e + 0xae, animation * 0x101);
        short(&mut r, c + 0x76, animation);
        r.copy_within(GROUPS + 56..GROUPS + 64, GROUPS);
        // The airborne pixels and the 8x8 disk have independent offsets.
        short(&mut r, FIRST + 4, 0x41ec);
        attrs[0] = [0x6058, 0x8070 | flip, 0xc50];
        prepare(&mut r, &attrs[..2]);
        short(&mut r, c, 0x8800);
        short(&mut r, c + 6, 4);
        short(&mut r, c + 12, 7);
        write(&mut r, c + 0x4c, RAM_BASE + CLOCK as u32 + 24);
        short(&mut r, c + 0x3a, 1);
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        let (foot, motion) = got[0];
        assert_eq!((foot.x, foot.y, foot.member), (128, 108, Some(1)));
        assert_eq!(motion.unwrap().frame, 0);
        assert!(sample(&r, &attrs, true, false).is_empty());
        assert!(sample(&r, &attrs, false, true).is_empty());
        attrs[1][0] -= 1;
        prepare(&mut r, &attrs[..2]);
        assert!(sample(&r, &attrs, false, false).is_empty());
    }
}

#[test]
fn old_body_can_share_its_picture_with_a_new_step() {
    for repeat in [true, false] {
        let (mut r, attrs) = base(false, false);
        next_step(&mut r, repeat);
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        let (foot, m) = got[0];
        assert_eq!((foot.x, foot.y, foot.member), (128, 108, Some(0)));
        assert_eq!(m.unwrap().frame, 0);
        assert!(sample(&r, &attrs, false, true).is_empty());
        assert!(sample(&r, &attrs, true, false).is_empty());
        for at in [
            E + 0x20,
            M + 0xef,
            M + 0x170,
            M + 0x165,
            C + 12,
            C + 0x3c,
            FILES + 0x24,
        ] {
            r[at] ^= 1;
            assert!(
                sample(&r, &attrs, false, false).is_empty(),
                "unexpected pair after changing {at:x}"
            );
            r[at] ^= 1;
        }
    }
}

#[test]
fn physical_pair_requires_panel_bounds_order_and_unique_ownership() {
    let (mut r, mut attrs) = base(false, false);
    next_step(&mut r, true);
    attrs.swap(0, 1);
    prepare(&mut r, &attrs[..2]);
    assert!(sample(&r, &attrs, false, false).is_empty());
    attrs.swap(0, 1);
    for i in 0..2 {
        attrs[2] = attrs[i];
        prepare(&mut r, &attrs[..3]);
        assert!(sample(&r, &attrs, false, false).is_empty());
    }
    attrs[2] = [0x200, 0, 0];
    // Move the previous WAN body beyond the edge. Identical wrapped X
    // and identical texture do not justify adding any off-panel pixels.
    short(&mut r, CLOCK + 4, (-121i16) as u16);
    attrs[0][1] = (attrs[0][1] & !511) | 511;
    prepare(&mut r, &attrs[..2]);
    assert!(sample(&r, &attrs, false, false).is_empty());
}

#[test]
fn verified_reset_needs_every_disabled_row_and_both_physical_parts() {
    let (mut r, attrs) = base(false, false);
    prepare(&mut r, &[]);
    for n in [0, 2] {
        write(&mut r, GFX + 0x40, n);
        assert_eq!(sample(&r, &attrs, false, false).len(), 1);
        assert!(sample(&r, &attrs, false, true).is_empty());
        assert!(sample(&r, &attrs, true, false).is_empty());
        let last = LIST + 111 * 8 + 4;
        r[last] = 1;
        assert!(sample(&r, &attrs, false, false).is_empty());
        r[last] = 0;
        let mut missing = attrs;
        missing[1][1] += 1;
        assert!(sample(&r, &missing, false, false).is_empty());
    }
}

#[test]
fn targeting_allows_a_proved_enemy_or_a_dirty_partner_without_promoting_either() {
    for enemy in [false, true] {
        let (mut r, attrs) = base(true, enemy);
        if !enemy {
            next_step(&mut r, false);
        }
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        let (foot, m) = got[0];
        assert!(m.is_none());
        assert_eq!((foot.member, foot.leader), ((!enemy).then_some(0), !enemy));
        assert!(sample(&r, &attrs, false, true).is_empty());
        assert!(sample(&r, &attrs, true, false).is_empty());
        r[C + 0x41] ^= 16;
        assert!(sample(&r, &attrs, false, false).is_empty());
    }
}

#[test]
fn an_unrelated_queue_change_cannot_authorize_a_changed_disk() {
    for target in [false, true] {
        let (mut r, mut attrs) = base(target, false);
        attrs[2] = [1, 2, 3];
        prepare(&mut r, &attrs[..2]);
        assert_eq!(sample(&r, &attrs, false, false).len(), 1);
        prepare(&mut r, &attrs[..3]);
        short(&mut r, LIST + 16, 4);
        assert_eq!(sample(&r, &attrs, false, false).len(), 1);
        short(&mut r, LIST + 8, 7);
        assert!(sample(&r, &attrs, false, false).is_empty());
        prepare(&mut r, &[attrs[1], attrs[0], attrs[2]]);
        assert!(sample(&r, &attrs, false, false).is_empty());
    }
}

#[test]
fn a_new_idle_picture_in_the_queue_does_not_replace_the_old_physical_anchor() {
    let (mut r, attrs) = base(false, false);
    next_step(&mut r, false);
    short(&mut r, C, 0x8000);
    short(&mut r, C + 0x3c, 1);
    let mut next = attrs;
    next[0][0] += 1;
    prepare(&mut r, &next[..2]);
    let got = sample(&r, &attrs, false, false);
    assert_eq!(got.len(), 1);
    assert!(got[0].1.is_none());
    assert!(sample(&r, &attrs, false, true).is_empty());
    short(&mut r, C + 6, 2);
    short(&mut r, C + 12, 9);
    assert!(sample(&r, &attrs, false, false).is_empty());
}

#[test]
fn closing_a_floor_tip_preserves_the_submitted_idle_body_during_the_two_pixel_rise() {
    let (mut r, attrs) = base(false, false);
    next_step(&mut r, false);
    write(&mut r, E + 8, 0xfffe_fffe);
    short(&mut r, C, 0x8000);
    short(&mut r, C + 0x3c, 1);
    short(&mut r, C + 0x22, (-2i16) as u16);
    short(&mut r, CLOCK + 18, (-2i16) as u16);
    let mut rising = attrs[0];
    rising[0] -= 2;
    for insertion in 0..=2 {
        let mut queued = vec![rising, attrs[1]];
        queued.insert(insertion, [0x2010, 0, 0x10]);
        prepare(&mut r, &queued);
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        assert!(got[0].0.leader && got[0].1.is_none());
        assert!(sample(&r, &attrs, false, true).is_empty());
        for at in [E + 8, CLOCK + 18, C + 6] {
            r[at] ^= 1;
            assert!(sample(&r, &attrs, false, false).is_empty());
            r[at] ^= 1;
        }
    }
    for invalid in [
        [rising, attrs[1], attrs[1]],
        [rising, rising, attrs[1]],
        [attrs[1], rising, [0x2010, 0, 0x10]],
    ] {
        prepare(&mut r, &invalid);
        assert!(sample(&r, &attrs, false, false).is_empty());
    }
}

#[test]
fn grid_switch_uses_the_displayed_camera_during_reset_and_repopulation() {
    for enemy in [false, true] {
        let (mut r, attrs) = base(true, enemy);
        short(&mut r, D + CAMERA + 8, 100);
        short(&mut r, C + 12, 2);
        short(&mut r, C + 6, 5);
        short(&mut r, C, 0x8800);
        short(&mut r, C + 0x3c, u16::MAX);
        prepare(&mut r, &[]);
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].0.x, got[0].0.y), (128, 108));
        assert!(sample(&r, &attrs, true, false).is_empty());
        short(&mut r, C + 0x3c, 0);
        assert!(sample(&r, &attrs, false, false).is_empty());
        short(&mut r, C, 0x8000);
        short(&mut r, C + 0x1c, 152);
        let mut next = attrs;
        next[0][1] += 24;
        next[1][1] += 24;
        prepare(&mut r, &next[..2]);
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].0.x, got[0].0.y), (128, 108));
        assert!(got[0].1.is_none());
        assert!(sample(&r, &attrs, false, true).is_empty());
        short(&mut r, D + CAMERA + 8, 101);
        short(&mut r, C + 0x1c, 151);
        assert!(sample(&r, &attrs, false, false).is_empty());
    }
}

fn attack(group: u16) -> (Vec<u8>, Commands) {
    let (mut r, mut attrs) = base(false, false);
    r.copy_within(FILES..FILES + 56, FILES + 56);
    short(&mut r, FILES + 56 + 0x22, 1);
    short(&mut r, C + 0x70, 1);
    short(&mut r, E + 0xae, group * 0x0101);
    r[E + 0x28] = 1;
    short(&mut r, C + 0x76, group);
    r.copy_within(GROUPS + 56..GROUPS + 64, GROUPS + usize::from(group) * 8);
    r[C + 0x41] = 0;
    attrs[0][0] &= !0x2000;
    prepare(&mut r, &attrs[..2]);
    next_step(&mut r, false);
    (r, attrs)
}

#[test]
fn a_secondary_attack_asset_needs_the_species_and_a_real_old_step() {
    let (mut r, attrs) = attack(1);
    let got = sample(&r, &attrs, false, false);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].1.unwrap().animation, 1);
    short(&mut r, FILES + 56 + 0x24, 4);
    assert!(sample(&r, &attrs, false, false).is_empty());
}

#[test]
fn a_hovering_attack_follows_the_submitted_disk_only_with_the_matching_asset() {
    for action in [2, 3] {
        let (mut r, mut attrs) = attack(action);
        // Both the body and its shadow move two pixels during the wind-up.
        short(&mut r, CLOCK + 4, 2);
        short(&mut r, CLOCK + 8, 2);
        attrs[0][1] += 2;
        attrs[1][1] += 2;
        prepare(&mut r, &attrs[..2]);
        let got = sample(&r, &attrs, false, false);
        assert_eq!(got.len(), 1);
        let (foot, motion) = got[0];
        assert!(motion.is_none());
        assert_eq!((foot.x, foot.y, foot.member), (130, 108, Some(0)));
        assert!(sample(&r, &attrs, false, true).is_empty());
        for at in [E + 0x28, FILES + 56 + 0x24, CLOCK + 8] {
            r[at] ^= 1;
            assert!(sample(&r, &attrs, false, false).is_empty());
            r[at] ^= 1;
        }
    }
}

#[test]
fn a_three_piece_spell_requires_the_last_half_tile_and_end_marker() {
    let (mut r, mut attrs) = attack(4);
    r[M + 0x220] = 1;
    for (i, (a, b, offset)) in [
        (0x01dc, 0x80ed, 0),
        (0x81dc, 0x410d, 4),
        (0x41fc, 0x08ed, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let part = FIRST + 10 * i;
        short(&mut r, part, i as u16);
        short(&mut r, part + 4, a);
        short(&mut r, part + 6, b);
        short(&mut r, part + 8, 0xc00 + offset);
    }
    let end = B + 32;
    write(&mut r, RUNS + 8, RAM_BASE + end as u32);
    write(&mut r, A + 4, 512);
    write(&mut r, B, RAM_BASE + DATA as u32 + 512);
    write(&mut r, B + 4, 128);
    write(&mut r, end, RAM_BASE + DATA as u32 + 640);
    write(&mut r, end + 4, 64);
    r[DATA..DATA + 704].fill(0x33);
    attrs[0] = [72, 0x8000 | 109, 0xc50];
    attrs[1] = [0x8000 | 72, 0x4000 | 141, 0xc54];
    attrs[2] = [0x4000 | 104, 109, 0xc55];
    attrs[3] = [0x6000 | 104, 120, 0xc00 | 469];
    prepare(&mut r, &attrs[..4]);
    let read = |r: &[u8]| {
        panel(r).strike(0, &attrs, |at| {
            if (469 * 128..469 * 128 + 96).contains(&at) {
                return (at % 3 + 1) as u8;
            }
            if (0x50 * 128..0x50 * 128 + 704).contains(&at) {
                0x33
            } else {
                0
            }
        })
    };
    let spell = read(&r).unwrap();
    assert_eq!((spell.count, spell.disk), (3, 3));
    for at in [FIRST + 27, FIRST + 28, DATA + 703, LIST + 16] {
        r[at] ^= 8;
        assert!(read(&r).is_none());
        r[at] ^= 8;
    }
}

#[test]
fn a_two_piece_spell_needs_one_common_foot_and_both_uploaded_tiles() {
    let (mut r, mut attrs) = attack(3);
    r[M + 0x220] = 1;
    for (offset, value) in [
        (4, 0x01ea),
        (6, 0x80f7),
        (10, 1),
        (14, 0x81ed),
        (16, 0x88f7),
        (18, 0xc04),
    ] {
        short(&mut r, FIRST + offset, value);
    }
    write(&mut r, A + 4, 512);
    write(&mut r, B, RAM_BASE + DATA as u32 + 512);
    r[DATA..DATA + 512].fill(0x33);
    r[DATA + 512..DATA + 768].fill(0x77);
    attrs[0] = [86, 0x8000 | 119, 0xc50];
    attrs[1] = [0x8000 | 89, 0x8000 | 119, 0xc54];
    attrs[2] = [0x6000 | 104, 120, 0xc00 | 469];
    prepare(&mut r, &attrs[..3]);
    let read = |r: &[u8], attrs: &Commands, bad: usize| {
        panel(r).strike(0, attrs, |at| {
            if at == bad {
                return 0;
            }
            if (469 * 128..469 * 128 + 96).contains(&at) {
                return (at % 3 + 1) as u8;
            }
            match at.checked_sub(0x50 * 128) {
                Some(0..512) => 0x33,
                Some(512..768) => 0x77,
                _ => 0,
            }
        })
    };
    let entry = read(&r, &attrs, 0).unwrap();
    assert_eq!((entry.count, entry.body, entry.disk), (2, 0, 2));
    assert_eq!((entry.foot.x, entry.foot.y), (128, 108));
    for at in [0x50 * 128, 0x50 * 128 + 767] {
        assert!(read(&r, &attrs, at).is_none());
    }
    for field in [M + 6, E + 0x20, FIRST + 14, FIRST + 18, LIST + 8] {
        r[field] ^= 1;
        assert!(read(&r, &attrs, 0).is_none());
        r[field] ^= 1;
    }
    attrs[2][1] += 1;
    prepare(&mut r, &attrs[..3]);
    assert!(read(&r, &attrs, 0).is_none());
}

#[test]
fn overlapping_four_bit_attack_exports_only_the_native_attachment() {
    let (mut r, mut attrs) = attack(2);
    r[M + 0x220] = 1;
    r[MD + 8 + 37 * SPECIES_BYTES + 0x2e] = 1;
    short(&mut r, FIRST + 6, 0x9100);
    short(&mut r, FIRST + 10, 1);
    short(&mut r, FIRST + 14, 0x01f0);
    short(&mut r, FIRST + 16, 0x98ee);
    short(&mut r, FIRST + 18, 0xc02);
    write(&mut r, B + 4, 512);
    r[DATA + 256..DATA + 768].fill(0x77);
    write(&mut r, DATA + 0x400, RAM_BASE + DATA as u32 + 0x500);
    write(&mut r, DATA + 0x404, 0x0010_0000);
    write(&mut r, DATA + 0x408, 0x00ff_0000);
    attrs[0] = [0x8000 | 92, 0x9000 | 128, 0xc50];
    attrs[1] = [92, 0x9000 | 110, 0xc52];
    attrs[2] = [0x6000 | 104, 120, 0xc00 | 469];
    prepare(&mut r, &attrs[..3]);
    let qualify = |r: &[u8], attrs: &Commands, corrupt: usize| {
        let d = panel(r);
        let byte = |at: usize| {
            if at == corrupt {
                return 0;
            }
            if (469 * 128..469 * 128 + 96).contains(&at) {
                return (at % 3 + 1) as u8;
            }
            match at.checked_sub(0x50 * 128) {
                Some(0..256) => 0x33,
                Some(256..768) => 0x77,
                _ => 0,
            }
        };
        let mut count = 0;
        d.edge_pairs(
            attrs,
            byte,
            |_, _| 0,
            |b, g, extra| {
                assert_eq!(b.attributes, attrs[0]);
                assert_eq!(extra.unwrap().attributes, attrs[1]);
                assert_eq!(g.attributes, attrs[2]);
                assert!(d.motion(b, g, extra, byte).is_none());
                assert!(d.footing(b, g, None, byte).is_none());
                let foot = d.footing(b, g, extra, byte).unwrap();
                assert_eq!((foot.x, foot.y, foot.member), (128, 108, Some(0)));
                count += 1;
            },
        );
        count
    };
    assert_eq!(qualify(&r, &attrs, 0), 1);
    for at in [0x50 * 128, 0x50 * 128 + 767] {
        assert_eq!(qualify(&r, &attrs, at), 0);
    }
    for field in [
        FIRST + 10,
        FIRST + 16,
        FIRST + 18,
        LIST + 8,
        LIST + 16,
        E + 0x20,
        FILES + 56 + 0x24,
    ] {
        r[field] ^= 1;
        assert_eq!(qualify(&r, &attrs, 0), 0);
        r[field] ^= 1;
    }
    attrs.swap(1, 2);
    prepare(&mut r, &attrs[..3]);
    assert_eq!(qualify(&r, &attrs, 0), 0);
}
