use super::*;

#[test]
fn disk_does_not_need_a_clock_but_does_need_its_own_body() {
    let mut r = fixture();
    let (b, g) = parts(&r);
    let known = read(&r, b, g).unwrap().footing();
    write(&mut r, C + 0x4c, 0);
    short(&mut r, C + 12, 0xffff);
    let d = map(&r);
    assert!(d.motion(b, g, None, |_| 3).is_none());
    assert!(d.footing(b, g, None, |_| 3) == Some(known));
    // Both frames of the same creature have the same valid anchor.
    assert!(d.footing(b, g, None, |_| 7) == Some(known));
    assert!(d.footing(b, g, None, |_| 9).is_none());
    assert!(d.footing(b, shifted(g, 1, 0), None, |_| 3).is_none());
    assert!(
        d.footing(shifted(b, 24, 0), shifted(g, 24, 0), None, |_| 3)
            .is_none()
    );
    let mut other = g;
    other.identity ^= 1 << 46;
    assert!(d.footing(b, other, None, |_| 3).is_none());
    r[M + 12] = 1;
    assert!(map(&r).footing(b, g, None, |_| 3).is_none());
}

#[test]
fn sprint_without_a_prior_motion_permits_only_one_possible_disk() {
    let mut r = fixture();
    let (b, g) = parts(&r);
    let known = read(&r, b, g).unwrap().footing();
    r[D + CAMERA + 0x2c] = 1;
    short(&mut r, D + CAMERA + 8, 148);
    short(&mut r, C + 0x1c, 104);
    r.copy_within(GROUPS + 56..GROUPS + 64, GROUPS);
    for i in 0..8 {
        write(&mut r, DIR + 4 * i, RAM_BASE + CLOCK as u32);
    }
    let d = map(&r);
    assert!(d.motion(b, g, None, |_| 3).is_none());
    assert!(d.footing(b, g, None, |_| 3) == Some(known));
    assert!(
        d.footing(shifted(b, 1, 0), shifted(g, 1, 0), None, |_| 3)
            .is_none()
    );
    // Another direction shares this exact body but places the shadow
    // elsewhere. Neither proposed disk is safe, even with no clock.
    let other = CLOCK + 72;
    r.copy_within(CLOCK..CLOCK + 24, other);
    write(&mut r, DIR + 28, RAM_BASE + other as u32);
    short(&mut r, other + 8, 1);
    let d = map(&r);
    assert!(d.footing(b, g, None, |_| 3).is_none());
    assert!(d.footing(b, shifted(g, 1, 0), None, |_| 3).is_none());
}

#[test]
fn targeting_grid_keeps_the_two_priorities_and_requires_both_native_commands() {
    use super::super::super::super::super::terrain::Terrain;
    use super::super::super::GRAPHICS;
    const GFX: usize = ASSET + 0x1000;
    const LIST: usize = GFX + 0x100;

    let mut r = fixture();
    r[D + CAMERA + 0x35] = 1;
    r[D + CAMERA + 0x20] = 2;
    r[M + 0x160] = 1;
    short(&mut r, C + 0x1a, 0x800);
    let (b, g) = parts(&r);
    let mut attrs = [[0x200, 0, 0]; 128];
    attrs[0] = b.attributes;
    attrs[1] = g.attributes;
    write(&mut r, GRAPHICS, RAM_BASE + GFX as u32);
    write(&mut r, GFX + 0x20, 112);
    write(&mut r, GFX + 0x38, 0x0700_0000);
    write(&mut r, GFX + 0x3c, RAM_BASE + LIST as u32);
    write(&mut r, GFX + 0x40, 2);
    write(&mut r, GFX + 0x64, 0x0640_0000);
    for (i, a) in attrs[..2].iter().enumerate() {
        for (j, &v) in a.iter().enumerate() {
            short(&mut r, LIST + 8 * i + 2 * j, v);
        }
    }
    let mut io = [0; 0x54];
    write(&mut io, 0, 0x0f08);
    short(&mut io, 12, 0x4002);
    short(&mut io, 0x50, 0x3e41);
    short(&mut io, 0x52, 0x0808);
    let evaluate = |ram: &[u8], attrs: &[[u16; 3]; 128], valid_shadow: bool| {
        let mut d = map(ram);
        d.terrain = Terrain::read(&d.scene, &io, &mut |addr| match addr {
            0 => 0xf2f1,
            1..1536 => 0xf2f0,
            _ => 0,
        });
        let mut hits = 0;
        let byte = |addr| {
            let at = usize::from(g.attributes[2] & 1023) * 128;
            if (at..at + 64).contains(&addr) {
                if valid_shadow && addr - at < 36 {
                    (addr % 3 + 1) as u8
                } else {
                    0
                }
            } else {
                3
            }
        };
        d.menu_pairs(attrs, byte, |body, ground, foot| {
            assert!(body == b && ground == g);
            assert_eq!(body.attributes[2] & 0xc00, 0x800);
            assert_eq!(ground.attributes[2] & 0xc00, 0xc00);
            assert_eq!((foot.member, foot.leader), (Some(0), true));
            hits += 1;
        });
        assert!(d.motion(b, g, None, byte).is_none());
        hits
    };
    assert_eq!(evaluate(&r, &attrs, true), 1);
    assert_eq!(evaluate(&r, &attrs, false), 0);
    for at in [
        LIST,
        LIST + 8,
        M + 0x160,
        M + 0x10b,
        D + CAMERA + 0x2c,
        E + 0x20,
        C + 0x1b,
    ] {
        r[at] ^= 1;
        assert_eq!(evaluate(&r, &attrs, true), 0);
        r[at] ^= 1;
    }
    attrs[1] = [0x200, 0, 0];
    assert_eq!(evaluate(&r, &attrs, true), 0);
}
