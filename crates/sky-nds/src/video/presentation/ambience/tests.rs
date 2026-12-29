//! Synthetic scene checks. No ROM or personal input required.
use super::super::Surface;
use super::*;
use sky_relief::batch::{STRIDE, TINT};

const CROP: Crop = Crop {
    origin: Pt(0, 0),
    stride: WIDTH,
    height: HEIGHT,
};

fn open() -> Grid {
    Grid {
        tiles: [[16; COLS]; LINES],
        ..Grid::default()
    }
}
fn field() -> Atmosphere {
    let mut a = Atmosphere::new(true);
    a.grid = open();
    a.camera = Pt(LEFT as i32, TOP as i32);
    a
}
fn sample() -> Style {
    catalog::select(7, 5, 0).unwrap()
}

#[test]
fn each_live_section_has_its_own_palette_and_unknowns_fail_closed() {
    let mut colors = std::collections::BTreeSet::new();
    for section in 0..=255 {
        let s = catalog::select(section, 0, 0);
        let known = matches!(section,1..=70|72..=104|107..=170|174|180..=191);
        assert_eq!(s.is_some(), known, "{section}");
        if let Some(s) = s {
            assert!(s.cycle > 100 && s.cycle < 1000);
            assert!((1..=120).contains(&s.power) && s.sky != 0);
            assert_ne!(s.color[0], s.color[1]);
            assert!(colors.insert(s.color));
        }
    }
    assert_eq!(colors.len(), 180);
    assert_eq!(catalog::select(7, 199, 0), None);
    assert_ne!(catalog::select(27, 26, 0), catalog::select(27, 27, 0));
    // Revisit overrides require the actual fixed room.
    assert_ne!(catalog::select(43, 183, 74), catalog::select(43, 183, 0));
    assert_ne!(catalog::select(7, 196, 112), catalog::select(7, 197, 112));
    assert_eq!(catalog::select(7, 196, 112), catalog::select(1, 196, 112));
    assert_ne!(catalog::select(7, 60, 111), catalog::select(7, 60, 0));
    assert_ne!(catalog::select(174, 198, 149), catalog::select(174, 198, 0));
}

#[test]
fn palettes_and_motion_cycles_distinguish_every_authored_style() {
    // Repeated lookups may return a fallback. Distinct profiles should
    // differ in both their palette and their movement or its timing.
    let mut rhythms = std::collections::BTreeMap::new();
    let mut colors = std::collections::BTreeMap::new();
    let mut visit = |section, theme, room| {
        if let Some(s) = catalog::select(section, theme, room) {
            let key = (s.motif as u8, s.cycle);
            assert_eq!(*rhythms.entry(key).or_insert(s), s);
            assert_eq!(*colors.entry(s.color).or_insert(s), s);
        }
    };
    for section in 0..=191 {
        for theme in 0..199 {
            visit(section, theme, 0);
        }
    }
    for (section, theme, room) in [
        (7, 60, 111),
        (7, 196, 112),
        (1, 197, 112),
        (174, 198, 149),
        (43, 183, 74),
    ] {
        visit(section, theme, room);
    }
    assert_eq!(rhythms.len(), 234);
    assert_eq!(colors.len(), rhythms.len());
}

// Independent pixel-center traversal. A corner touches both edge neighbors.
fn ray(g: &Grid, s: Pt, p: Pt) -> bool {
    let Pt(dx, dy) = p.delta(s);
    let mut c = s.cell();
    let end = p.cell();
    if !g.free(c) {
        return false;
    }
    if c == end {
        return true;
    }
    let (a, b) = (dx.signum(), dy.signum());
    let mut x = (2 * ((c.0 + i32::from(a > 0)) * CELL - s.0) - 1).abs();
    let mut y = (2 * ((c.1 + i32::from(b > 0)) * CELL - s.1) - 1).abs();
    while c != end {
        let vx = x * dy.abs();
        let vy = y * dx.abs();
        if vx == vy && (!g.free(c.at(a, 0)) || !g.free(c.at(0, b))) {
            return false;
        }
        if vx <= vy {
            c.0 += a;
            x += 2 * CELL;
        }
        if vx >= vy {
            c.1 += b;
            y += 2 * CELL;
        }
        if !g.free(c) {
            return false;
        }
    }
    true
}

#[test]
fn every_emitter_offset_obeys_the_pixel_center_ray_oracle() {
    let t = Tables::new();
    let mut g = open();
    for Pt(x, y) in [Pt(4, 3), Pt(3, 5), Pt(5, 4), Pt(6, 5), Pt(2, 2)] {
        g.tiles[y as usize][x as usize] = 0;
    }
    for y in 0..CELL {
        for x in 0..CELL {
            let s = Pt(4 * CELL + x, 4 * CELL + y);
            let mask = occlusion::by_rows(&g, s, &t);
            let stride = if cfg!(debug_assertions) { 3 } else { 1 };
            for j in (-U..=U).step_by(stride) {
                for i in (-U..=U).step_by(stride) {
                    let d = Pt(i, j);
                    let visible =
                        d.len2() < occlusion::RAD * occlusion::RAD && ray(&g, s, s.at(i, j));
                    assert_eq!(occlusion::reaches(&mask, d), visible, "{s:?} + {d:?}");
                }
            }
        }
    }
    for s in [Pt(0, 0), Pt(1343, 767), Pt(1, 766), Pt(4 * CELL, 3 * CELL)] {
        let m = occlusion::by_rows(&g, s, &t);
        for i in -U..=U {
            assert_eq!(occlusion::reaches(&m, Pt(i, 0)), ray(&g, s, s.at(i, 0)));
            assert_eq!(occlusion::reaches(&m, Pt(0, i)), ray(&g, s, s.at(0, i)));
        }
        assert!(!occlusion::reaches(&m, Pt(U + 1, 0)));
    }
}

#[test]
fn irregular_rock_edges_match_pixel_rays_and_block_glints_and_bursts() {
    let mut a = field();
    a.crop = CROP;
    a.camera = Pt(0, 0);
    a.tables.focus(Motif::Bloom);
    let wall = 4 * COLS + 5;
    a.grid.tiles[4][5] = 0;
    // At y=107 the first eleven pixels belong to the floor, then a
    // single opaque pixel with a second recess on its far side.
    for (j, row) in a.grid.edges[wall].iter_mut().enumerate() {
        *row = (1 << (j.min(12))) - 1;
    }
    a.grid.edges[wall][11] |= 0xf000;
    for src in [Pt(116, 107), Pt(127, 107), Pt(140, 90), Pt(144, 120)] {
        let rows = occlusion::by_rows(&a.grid, src, &a.tables);
        for y in -U..=U {
            for x in -U..=U {
                let d = Pt(x, y);
                let expected =
                    d.len2() < occlusion::RAD.pow(2) && occlusion::clear(&a.grid, src, d);
                assert_eq!(occlusion::reaches(&rows, d), expected, "{src:?} {d:?}");
            }
        }
    }
    let src = Pt(130, 107);
    a.light(src, 160, 0);
    a.glint(src, 1, 700, 5);
    assert!(a.field[107 * WIDTH + 130].iter().all(|&x| x > 0));
    assert_eq!(a.field[107 * WIDTH + 131], [0, 0]);
    assert_eq!(a.field[107 * WIDTH + 132], [0, 0]);
    let light = sparkle().profile(None);
    a.radiate(0, src, light);
    assert!(a.bursts[48][48] > 0);
    assert_eq!(a.bursts[48][50], 0);
}

#[test]
fn a_condition_cannot_turn_a_shadow_beyond_its_own_radius() {
    let mut a = field();
    a.camera = Pt(0, 0);
    a.tables.focus(Motif::Bloom);
    let light = sparkle().profile(Some(bubble(
        7,
        crate::world::dungeon::emission::Phase::Condition,
    )));
    assert_eq!(light.radius, 23);
    a.radiate(0, Pt(100, 100), light);
    let base = Pt(63, 34);
    assert_eq!(a.cast(76, 100, base), base);
    assert_ne!(a.cast(96, 100, base), base);
}

#[test]
fn two_sites_in_a_corridor_stay_fixed_when_another_tile_is_discovered() {
    let mut a = Atmosphere::new(false);
    a.grid.tiles[2][0] = 16;
    a.grid.tiles[2][4] = 16;
    a.begin(sample(), CROP, 7, 82);
    let sites = |a: &Atmosphere| a.lamps.iter().map(|l| l.pos).collect::<Vec<_>>();
    let first = sites(&a);
    assert_eq!(first.len(), 2);
    a.grid.tiles[2][1..4].fill(16);
    a.begin(sample(), CROP, 7, 82);
    assert_eq!(sites(&a), first);
}

#[test]
fn corners_do_not_pass_glints_or_shadow_direction() {
    let mut a = field();
    a.crop = CROP;
    a.tables.focus(Motif::Bloom);
    a.camera = Pt(0, 0);
    a.grid.tiles[0][1] = 0;
    a.grid.tiles[1][0] = 0;
    a.glint(Pt(23, 23), 0, 255, 5);
    a.light(Pt(23, 23), 160, 1);
    assert_eq!(a.field[24 * WIDTH + 24], [0, 0]);
    assert_eq!(a.field[23 * WIDTH + 24], [0, 0]);
    assert!(a.field[23 * WIDTH + 23][1] > 0);
    assert_eq!(a.cast(24, 24, Pt(53, 29)), Pt(53, 29));
    for d in [Pt(-6, 0), Pt(0, -6), Pt(-4, -4)] {
        let v = a.cast(23 + d.0, 23 + d.1, Pt(53, 29));
        assert_eq!(v.0.signum(), d.0.signum());
        assert_eq!(v.1.signum(), d.1.signum());
    }
    for h in 0..=40 {
        for k in 0..=64 {
            assert_eq!(offset(-k, h), -offset(k, h));
        }
        assert_eq!(offset(53, h), (53 * h + 50) / 100);
    }
}

#[test]
fn saturated_lamps_mix_and_low_energy_reverts_to_the_contact_shadow() {
    let mut a = field();
    a.crop = CROP;
    a.camera = Pt(0, 0);
    a.tables.focus(Motif::Star);
    a.light(Pt(16, 30), 200, 0);
    let toward_positive = a.cast(24, 30, Pt(53, 29));
    assert!(toward_positive.0 > 0);
    a.light(Pt(32, 30), 200, 1);
    assert_eq!(a.cast(24, 30, Pt(53, 29)), Pt(0, 0));
    assert_eq!(a.cast(24, 100, Pt(53, 29)), Pt(53, 29));
    a.glint(Pt(24, 30), 0, 700, 1);
    a.glint(Pt(24, 30), 1, 700, 1);
    assert_eq!(a.field[30 * WIDTH + 24], [255, 255]);
}

#[test]
fn repeated_phase_pan_and_particle_toggle_preserve_world_sites() {
    let mut a = field();
    let s = sample();
    a.begin(s, CROP, 18, 42);
    let first = a.field[..WIDTH * HEIGHT].to_vec();
    let collect = |s: &Atmosphere| s.lamps.iter().map(|l| (l.pos, l.gain)).collect::<Vec<_>>();
    let lamps = collect(&a);
    assert!(!lamps.is_empty());
    a.begin(s, CROP, 18, 42);
    assert_eq!(first, a.field[..WIDTH * HEIGHT]);
    let dx = 35;
    let dy = 17;
    let pan = Crop {
        origin: Pt(dx as i32, dy as i32),
        ..CROP
    };
    a.begin(s, pan, 18, 42);
    for j in 0..HEIGHT - dy {
        let start = (j + dy) * WIDTH + dx;
        assert_eq!(
            first[start..start + WIDTH - dx],
            a.field[j * WIDTH..(j + 1) * WIDTH - dx]
        );
    }
    a.particles = false;
    a.begin(s, CROP, 18, 42);
    assert_ne!(first, a.field[..WIDTH * HEIGHT]);
    assert_eq!(lamps, collect(&a));
    a.begin(s, CROP, 18, 98);
    assert_ne!(lamps, collect(&a));
}

#[test]
fn discovery_never_teleports_a_visible_light() {
    let mut a = Atmosphere::new(false);
    let s = sample();
    a.grid.tiles[0][0] = 16;
    a.begin(s, CROP, 7, 82);
    let original = a.lamps[0].pos;
    assert_eq!(a.anchors[0][0], 1);
    a.grid = open();
    a.begin(s, CROP, 7, 82);
    assert_eq!(a.lamps[0].pos, original);
    a.grid.tiles[0][0] = 0;
    a.begin(s, CROP, 7, 82);
    assert_ne!(a.lamps[0].pos, original);
    assert_eq!(a.field[0], [0, 0]);
    a.grid = Grid::default();
    a.begin(s, CROP, 7, 82);
    assert!(a.lamps.is_empty());
    assert!(a.field.iter().all(|v| *v == [0, 0]));
}

#[test]
fn impulse_bridges_one_alternating_bank_then_dies_or_is_occluded() {
    let mut a = field();
    let mut list = DisplayList::new();
    let s = sample();
    a.crop = CROP;
    a.style = Some(s);
    a.tables.focus(s.motif);
    let flash = |power, color| spectrum::Ink {
        strip: None,
        center: Pt(50, 50),
        power,
        color,
        spread: (9, 9),
    };
    a.impacts(&list, Some(flash(82, 0xffd57a)));
    assert_eq!(a.lamps.len(), 1);
    assert_eq!(a.lamps[0].pos, Pt(LEFT as i32 + 50, TOP as i32 + 50));
    let previous = a.lamps[0].gain;
    a.lamps.clear();
    a.bounces[0].decay(Some(0));
    a.impacts(&list, None);
    assert_eq!(a.lamps[0].gain, previous);
    for step in 0..16 {
        a.lamps.clear();
        a.bounces[0].decay(Some(1));
        a.impacts(&list, None);
        if step == 0 {
            assert!((1..previous).contains(&a.lamps[0].gain));
        }
    }
    assert!(a.lamps.is_empty());
    a.impacts(&list, Some(flash(83, 0x71ddff)));
    a.lamps.clear();
    a.grid = Grid::default();
    a.impacts(&list, None);
    a.grid = open();
    a.impacts(&list, None);
    assert!(a.lamps.is_empty());
    list.dungeon_atmosphere(true, true);
    list.dungeon_atmosphere(false, false);
    assert!(list.ambience.is_none());
}

#[test]
fn daylight_replaces_ambient_lamps_but_keeps_attack_shadows() {
    use crate::world::dungeon::emission::Phase;
    let mut a = field();
    a.camera = Pt(0, 0);
    a.crop = CROP;
    assert!(!a.has_study());
    a.style = Some(sample());
    assert!(a.has_study());
    a.particles = false;
    assert!(!a.has_study());
    a.particles = true;
    a.tables.focus(Motif::Bloom);
    a.light(Pt(100, 100), 200, 1);
    let direction = Pt(60, 0);
    assert_ne!(a.cast(96, 100, direction), direction);
    assert_eq!(a.project_shadow(96, 100, direction, true), direction);
    let light = sparkle().profile(Some(bubble(7, Phase::Condition)));
    a.radiate(0, Pt(100, 100), light);
    assert_ne!(a.project_shadow(96, 100, direction, true), direction);
    assert_eq!(a.project_shadow(76, 100, direction, true), direction);
}

#[test]
fn the_light_field_leaves_the_hud_veil_and_attack_planes_in_place() {
    use crate::world::dungeon::terrain::Sight;
    let mut a = field();
    a.crop = CROP;
    a.style = Some(sample());
    a.field.fill([255, 255]);
    let mut atlas = vec![0; STRIDE * 672];
    let swatch = STRIDE * TINT;
    let hud = 640 * STRIDE + 12;
    let contact = HEIGHT * STRIDE + 24;
    atlas[contact] = 0x7d0001cc;
    atlas[contact + 1] = 0x7d8001cc;
    atlas[hud] = 0xff123456;
    atlas[swatch + 11] = 7;
    atlas[swatch + 16] = 0x15191519;
    assert!(!a.grid.has_veil());
    a.project_terrain(&mut atlas, true);
    // Lamp energies must not be interpreted as precomputed distances.
    assert_eq!(atlas[contact], 0x7d0001cc);
    a.grid.sight = Some(Sight::corridor((0, 0)));
    assert!(a.grid.has_veil());
    atlas[89 * STRIDE + 82] = 0xffd0d0d0;
    a.project_terrain(&mut atlas, true);
    assert_ne!(atlas[89 * STRIDE + 82], 0xffd0d0d0);
    reach::Reach::default().write(&mut atlas, (0, 0));
    sun::project(&mut atlas);
    assert_eq!(atlas[contact] & 0xff8007ff, 0x7d0001cc);
    assert_eq!(atlas[contact + 1], 0x7d8001cc);
    assert_eq!(atlas[hud], 0xff123456);
    assert_eq!(atlas[swatch + 11], 7);
    assert_eq!(atlas[swatch + 15], 47);
    assert_eq!(atlas[swatch + 16], 0x15191519);
}

#[test]
fn atlas_preserves_shadow_kind_veil_map_and_neighboring_slots() {
    let mut a = field();
    a.style = Some(sample());
    a.crop = CROP;
    let bits = 0x9b8005f1;
    let mut atlas = vec![bits; STRIDE * 672];
    for (n, f) in a.field[..WIDTH * HEIGHT].iter_mut().enumerate() {
        *f = [n as u8, (n / 256) as u8];
        if n % 2 == 0 {
            atlas[(HEIGHT + n / WIDTH) * STRIDE + n % WIDTH] &= !0x800000;
        }
    }
    a.project(&mut atlas);
    let swatch = TINT * STRIDE + 3;
    assert_eq!(atlas[swatch], 0xff000000 | sample().sky);
    assert_eq!(atlas[swatch + 1..swatch + 3], sample().color);
    let mask = 0x007ff800;
    for (i, p) in atlas.into_iter().enumerate() {
        let x = i % STRIDE;
        let y = i / STRIDE;
        if x < WIDTH && (HEIGHT..2 * HEIGHT).contains(&y) {
            let flux = a.field[(y - HEIGHT) * WIDTH + x];
            let quant = |v: u8| (u32::from(v) + 2).min(255) >> 2;
            if x % 2 == 1 {
                assert_eq!(p, bits);
                continue;
            }
            assert_eq!(p & !mask, bits & !0x800000);
            assert_eq!((p >> 11) & 63, quant(flux[0]));
            assert_eq!((p >> 17) & 63, quant(flux[1]));
        } else if !(swatch..swatch + 3).contains(&i) {
            assert_eq!(p, bits);
        }
    }
}

#[test]
fn backdrop_never_touches_interface_or_actor_tags_or_atlas_padding() {
    let mut list = DisplayList::new();
    let mut a = field();
    let f = Frame::place((400, 240), (1344, 768), Surface::new(1920, 1080).unwrap()).unwrap();
    list.width = 512;
    list.view = f;
    a.camera = Pt(400, 240);
    a.begin(sample(), Crop::fit(f, false), 7, 100);
    let color = 0xff849ec5;
    list.pixels.fill(color);
    for (i, tag) in list.occupied.iter_mut().enumerate() {
        *tag = (i % 5) as u8;
    }
    list.pixels[3] = 0x00849ec5;
    list.ambience = Some(Box::new(a));
    list.paint_atmosphere();
    let mut changed = 0;
    for (i, &p) in list.pixels.iter().enumerate() {
        if i == 3 {
            assert_eq!(p, 0x00849ec5);
        } else if i % list.width < f.source_width()
            && i / list.width < f.source_height()
            && i % 5 == 3
        {
            changed += usize::from(p != color);
            assert_eq!(p >> 24, 255);
        } else {
            assert_eq!(p, color);
        }
    }
    assert!(changed > 1000);
}

#[test]
fn lighting_uses_a_bounded_logical_field_even_on_ultrawide_displays() {
    let mut a = field();
    let capacity = a.lamps.capacity();
    let ptr = a.field.as_ptr();
    for (w, h) in [
        (260, 192),
        (1280, 720),
        (1920, 1080),
        (3840, 2160),
        (5120, 2160),
        (7680, 2160),
    ] {
        let mut f = Frame::place((540, 240), (1344, 768), Surface::new(w, h).unwrap()).unwrap();
        for margin in [f.margin, SPRINT_MARGIN] {
            f.margin = margin;
            for relief in [false, true] {
                let crop = Crop::fit(f, relief);
                assert!(crop.stride >= f.source_width() && crop.height >= f.source_height());
                if relief {
                    assert!(crop.stride >= WIDTH && crop.height >= HEIGHT);
                }
                assert!(crop.stride * crop.height <= BUFFER);
                a.begin(sample(), crop, 1234567, u64::MAX);
                assert!(a.lamps.len() <= MAX_EMITTERS - 2);
                assert_eq!(a.lamps.capacity(), capacity);
                assert_eq!(a.field.as_ptr(), ptr);
            }
        }
    }
}

#[test]
fn no_motif_leaks_at_edges_and_animated_sources_are_repeatable() {
    let mut a = field();
    let mut seen = Vec::new();
    for id in 1..=191 {
        let Some(s) = catalog::select(id, 0, 0) else {
            continue;
        };
        if seen.contains(&s.motif) {
            continue;
        }
        seen.push(s.motif);
        a.anchors = [[0; ACROSS]; DOWN];
        a.secondary = [[0; ACROSS]; DOWN];
        a.begin(s, CROP, 82, 3);
        let original = a.field[..WIDTH * HEIGHT].to_vec();
        a.begin(s, CROP, 82, 33);
        assert_ne!(a.field[..WIDTH * HEIGHT], original);
        a.begin(s, CROP, 82, 3);
        assert_eq!(a.field[..WIDTH * HEIGHT], original);
        let kernel = &a.tables.falloff;
        assert_eq!(kernel[U as usize][U as usize], 255);
        assert_eq!(kernel[0][0], 0);
        assert!(kernel[0].iter().all(|&p| p <= 1));
    }
    assert_eq!(seen.len(), 16);
}

// The source qualifies material and phase, never the right to draw.
fn bubble(uid: u32, phase: crate::world::dungeon::emission::Phase) -> Source {
    Source {
        strip: None,
        uid,
        phase,
        effect: 29,
        element: Some(3),
        ability: Some(16),
        x: 50,
        y: 50,
    }
}

fn sparkle() -> spectrum::Ink {
    spectrum::Ink {
        strip: None,
        center: Pt(50, 50),
        power: 86,
        spread: (13, 17),
        color: 0xffe6aa,
    }
}

#[test]
fn the_same_ink_responds_to_the_confirmed_material_and_phase() {
    use crate::world::dungeon::emission::Phase::*;
    use spectrum::Shape;
    let ink = sparkle();
    let release = bubble(2, Release);
    let resolve = |s| ink.profile(Some(s));
    let water = resolve(release);
    assert_eq!(water.shape, Shape::Spray);
    assert!((water.color & 255) > (water.color >> 16));
    let charge = resolve(bubble(1, Charge));
    assert!(water.power > charge.power && water.radius > charge.radius);
    let other = resolve(Source {
        ability: Some(310),
        ..release
    });
    assert_eq!(other.shape, Shape::Wave);
    assert_ne!(other.color, water.color);
    let poison = resolve(Source {
        ability: None,
        element: None,
        phase: Condition,
        ..release
    });
    assert_eq!(poison.shape, Shape::Haze);
    assert!(poison.power < water.power);
    assert_ne!(poison.color, water.color);
    let hot = resolve(Source {
        element: Some(2),
        ability: Some(157),
        ..release
    });
    assert_eq!(hot.shape, Shape::Plume);
    assert!((hot.color >> 16) > (hot.color & 255));
    for element in 0..=u8::MAX {
        let p = resolve(Source {
            element: Some(element),
            ability: None,
            ..release
        });
        assert!((16..48).contains(&p.radius) && p.power <= 108);
        if !(2..=17).contains(&element) {
            assert_eq!(p.color, ink.color);
        }
    }
    assert_eq!(
        ink.source(&[Some(release), Some(bubble(3, Hit)), None, None]),
        None
    );
    assert_eq!(
        ink.source(&[Some(Source { x: 80, ..release }), None, None, None]),
        None
    );
    assert_eq!(
        ink.source(&[None, Some(release), None, None]),
        Some(release)
    );
}

#[test]
fn a_moving_source_does_not_leave_replicas_and_a_hidden_one_emits_nothing() {
    use crate::world::dungeon::emission::Phase::*;
    let list = DisplayList::new();
    let mut a = field();
    a.style = Some(sample());
    a.crop = CROP;
    a.sources[0] = Some(bubble(7, Travel));
    a.impacts(&list, None);
    assert!(a.lamps.is_empty());
    a.impacts(&list, Some(sparkle()));
    assert_eq!(a.lamps.len(), 1);
    a.lamps.clear();
    a.bounces[0].decay(Some(1));
    a.sources[0] = Some(Source {
        x: 95,
        ..bubble(7, Travel)
    });
    a.impacts(
        &list,
        Some(spectrum::Ink {
            strip: None,
            center: Pt(95, 50),
            ..sparkle()
        }),
    );
    assert_eq!(a.lamps.len(), 1);
    assert_eq!(a.lamps[0].pos, a.camera.at(95, 50));
    a.lamps.clear();
    a.bounces[0].decay(None);
    a.impacts(&list, None);
    assert!(a.lamps.is_empty());
}

#[test]
fn bursts_are_packed_once_clipped_by_walls_and_separate_from_hud_and_shadows() {
    use crate::world::dungeon::emission::Phase::*;
    let list = DisplayList::new();
    let mut a = field();
    a.style = Some(sample());
    a.crop = CROP;
    a.sources[0] = Some(bubble(7, Release));
    // First pulse at (134,130), wall immediately to the east at 144.
    for row in &mut a.grid.tiles {
        row[6] = 0;
    }
    a.impacts(&list, Some(sparkle()));
    a.sources[0] = Some(Source {
        x: 95,
        phase: Condition,
        element: None,
        ability: None,
        ..bubble(9, Hit)
    });
    a.impacts(
        &list,
        Some(spectrum::Ink {
            strip: None,
            center: Pt(95, 50),
            ..sparkle()
        }),
    );
    let mut atlas = vec![0; 672 * STRIDE];
    let shadow = 650 * STRIDE + 304;
    atlas[shadow] = 0x1234;
    a.project(&mut atlas);
    let header = STRIDE * TINT;
    assert_eq!(atlas[header + 5] >> 24, 3);
    assert_ne!(atlas[header + 8], atlas[header + 9]);
    assert_eq!(atlas[shadow], 0x1234);
    for i in 0..2 {
        let word = atlas[header + 6 + i];
        let p = Pt(
            (word & 65535) as i32 - 128 + 48,
            (word >> 16) as i32 - 128 + 48,
        );
        assert_eq!(p, a.bounces[i].pos);
        let mut lit = 0;
        for y in 0..96 {
            for x in 0..96 {
                let v = atlas[(650 + 10 * i + y / 10) * STRIDE + 24 * (y % 10) + x / 4]
                    .to_le_bytes()[x % 4];
                assert_eq!(v, a.bursts[i * 96 + y][x]);
                if v > 0 {
                    lit += 1;
                    let world = p.at(x as i32 - 48, y as i32 - 48);
                    assert!(if i == 0 {
                        world.0 < 144
                    } else {
                        world.0 >= 168
                    });
                }
            }
        }
        assert!(lit > 220);
    }
    a.camera = Pt(90, 85);
    a.crop.origin = Pt(6, 5);
    a.project(&mut atlas);
    assert_eq!(atlas[header + 6] & 65535, 134 - 6 + 128 - 48);
    assert_eq!(atlas[header + 6] >> 16, 130 - 5 + 128 - 48);
}

#[test]
fn a_wrapped_strip_does_not_take_the_hue_of_a_nearer_source() {
    use crate::world::dungeon::emission::Phase::*;
    let strip = Some((104, -21));
    let cloud = Source {
        strip,
        x: 128,
        y: 196,
        ability: Some(302),
        element: Some(9),
        effect: 181,
        ..bubble(1, Release)
    };
    let ink = spectrum::Ink { strip, ..sparkle() };
    let later = Source {
        strip: Some((104, -5)),
        ..cloud
    };
    assert_eq!(
        ink.source(&[Some(bubble(8, Hit)), Some(cloud), None, None]),
        Some(cloud)
    );
    assert_eq!(
        ink.source(&[Some(bubble(8, Hit)), Some(later), None, None]),
        None
    );
    assert_eq!(ink.source(&[Some(cloud), Some(cloud), None, None]), None);
    assert_eq!(ink.profile(Some(cloud)).shape, spectrum::Shape::Dust);
}
