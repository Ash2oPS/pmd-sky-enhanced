use super::*;

#[path = "scroll/walk.rs"]
mod walk;

#[test]
fn sprint_uses_the_latched_cell_even_at_a_ring_boundary() {
    for (x, y) in [(0, 1), (12, 8), (26, 14), (41, 21), (55, 31)] {
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
            (-1, -1),
        ] {
            if cell((x - dx, y - dy)).is_none() {
                continue;
            }
            let mut f = Fixture::new(x as usize, y as usize);
            let cam = START + CAMERA;
            let now = (x * 24 - 116, y * 24 - 92);
            let old = (now.0 - dx * 24, now.1 - dy * 24);
            f.pan(old.0, old.1);
            write16(&mut f.ram, cam + 8, now.0 as u16);
            write16(&mut f.ram, cam + 10, now.1 as u16);
            write16(&mut f.ram, cam + 12, old.0 as u16);
            write16(&mut f.ram, cam + 14, old.1 as u16);
            write32(
                &mut f.ram,
                cam + 4,
                packed((x - dx) as usize, (y - dy) as usize),
            );
            assert!(f.probe().is_none());
            f.ram[cam + 0x2c] = 1;
            let scene = f.probe().unwrap();
            assert!(scene.pending_scroll());
            assert_eq!(scene.camera(), old);
            for offset in [4, 6, 8, 10, 12, 14, 0x2c] {
                f.ram[cam + offset] ^= 1;
                assert!(f.probe().is_none(), "changed offset {offset}");
                f.ram[cam + offset] ^= 1;
            }
            f.map[Fixture::index(old.0 + 128, old.1 + 96)] ^= 0x40;
            assert!(f.probe().is_none());
            f.pan(now.0, now.1);
            assert!(!f.probe().unwrap().pending_scroll());
        }
    }
}

#[test]
fn targeting_checks_all_scrolled_entries_including_partial_edges() {
    let mut f = Fixture::new(23, 12);
    f.ram[START + CAMERA + 0x24] = 1;
    f.ram[START + CAMERA + 0x35] = 1;
    let mut io = f.terrain_io();
    io.copy_within(28..32, 24);
    let (x, y) = f.probe().unwrap().camera();
    let last = OVERLAY_MAP + 2 * Fixture::index(x + 255, y + 191);
    let accepts = |io: &[u8], blank, edge| {
        let d = Dungeon::probe(&f.ram, io, |at| {
            if (MAP..MAP + 4096).contains(&at) {
                return f.map[(at - MAP) / 2];
            }
            if at == last {
                return edge;
            }
            if at == 32 * 0x2f0 + 30 {
                return blank;
            }
            if (OVERLAY_MAP..OVERLAY_MAP + 4096).contains(&at) {
                0xf2f0
            } else {
                0
            }
        })
        .unwrap();
        d.extension(x + 128, y + 96).is_some()
    };
    assert!(accepts(&io, 0, 0xf302));
    assert!(accepts(&io, 0, 0xf2f1));
    for v in [0xf2f0, 0xf303, 0x02fa, 0] {
        assert!(!accepts(&io, 0, v));
    }
    assert!(!accepts(&io, 1, 0xf2fa));
    io[24] ^= 1;
    assert!(!accepts(&io, 0, 0xf2fa));
}

#[test]
fn the_last_two_pixels_of_a_walk_can_overlap_the_first_running_step() {
    let mut f = Fixture::new(6, 23);
    let at = START + CAMERA;
    f.pan(28, 486);
    write16(&mut f.ram, at + 10, 460);
    write32(&mut f.ram, at + 4, packed(6, 24));
    write32(&mut f.ram, at + 12, packed(28, 486));
    f.ram[at + 0x2c] = 1;
    assert_eq!(f.probe().unwrap().camera(), (28, 486));
    for y in [485, 487, 488] {
        write16(&mut f.ram, at + 14, y);
        write16(&mut f.io, 30, y & 255);
        assert!(f.probe().is_none());
    }
}

#[test]
fn the_moves_panel_can_focus_a_validated_partner_without_changing_leader() {
    let mut f = team_fixture();
    let at = START + CAMERA;
    f.pan(24 * 24 - 116, 12 * 24 - 92);
    write32(&mut f.ram, at, packed(24, 12));
    write32(&mut f.ram, at + 16, BASE + (ENTITIES + ENTITY_SIZE) as u32);
    for (n, v) in [11, 43, 48].into_iter().enumerate() {
        write16(&mut f.ram, at + 0x3e + 2 * n, v);
    }
    f.ram[at + 0x2f] = 0;
    f.ram[at + 0x35] = 1;
    f.ram[at + 0x20] = 2;
    let team = f.probe().unwrap().party().unwrap();
    assert!(team.members[0].unwrap().leader);
    assert!(!team.members[1].unwrap().leader);
    for a in [
        at + 0x20,
        at + 0x35,
        at + 0x40,
        INFO + 7,
        INFO + 0x240 + 6,
        INFO + 0x240 + 7,
    ] {
        f.ram[a] ^= 1;
        assert!(f.probe().is_none());
        f.ram[a] ^= 1;
    }
}

#[test]
fn the_numeric_cache_can_clear_before_the_camera_latches_a_team_page() {
    let mut f = team_fixture();
    let at = START + CAMERA;
    let old = f.probe().unwrap().camera();
    write32(&mut f.ram, at, packed(24, 12));
    write32(&mut f.ram, at + 16, BASE + (ENTITIES + ENTITY_SIZE) as u32);
    write32(&mut f.ram, at + 8, packed(24 * 24 - 116, 12 * 24 - 92));
    f.ram[at + 0x2f] = 0;
    f.ram[at + 0x35] = 1;
    f.ram[at + 0x20] = 2;
    f.ram[at + 0x3c..at + 0x44].fill(0xff);
    let shown = f.probe().unwrap();
    assert_eq!(shown.camera(), old);
    assert!(!shown.pending_scroll());
    assert!(shown.party().is_none());
    f.ram[at + 0x40] = 43;
    assert!(f.probe().is_none());
    f.ram[at + 0x40] = 0xff;
    f.io[28] ^= 1;
    assert!(f.probe().is_none());
}

#[test]
fn partner_dialogue_requires_current_numbers_and_a_stationary_camera() {
    let mut f = team_fixture();
    let at = START + CAMERA;
    f.pan(24 * 24 - 116, 12 * 24 - 92);
    write32(&mut f.ram, at, packed(24, 12));
    write32(&mut f.ram, at + 16, BASE + (ENTITIES + ENTITY_SIZE) as u32);
    for (n, v) in [11, 43, 48].into_iter().enumerate() {
        write16(&mut f.ram, at + 0x3e + 2 * n, v);
    }
    f.ram[at + 0x2f] = 0;
    f.ram[at + 0x20] = 3;
    let team = f.probe().unwrap().party().unwrap();
    assert!(team.members[0].unwrap().leader);
    assert!(!team.members[1].unwrap().leader);
    for offset in [8, 0x20, 0x2c, 0x31, 0x35, 0x3c, 0x3e, 0x40, 0x42] {
        f.ram[at + offset] ^= 1;
        assert!(f.probe().is_none(), "changed {offset}");
        f.ram[at + offset] ^= 1;
    }
    f.ram[at + 0x3c..at + 0x44].fill(0xff);
    assert!(f.probe().is_none());
}
