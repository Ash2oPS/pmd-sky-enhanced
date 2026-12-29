//! Same menu, two actual sleep frames. Checks cover every playable starter
//! and the pre-boot artwork for late forms independently of roster parsing.
use super::*;
use crate::{
    selection::{SLEEP_HEIGHT, SLEEP_Y},
    summary::Rest,
};

const AREA: usize = BOTTOM_WIDTH * SLEEP_HEIGHT;
fn band(panel: &[u32], single: bool) -> Vec<u32> {
    let stride = if single { TOP_WIDTH } else { BOTTOM_WIDTH };
    let x = (stride - BOTTOM_WIDTH) / 2;
    (SLEEP_Y..SLEEP_Y + SLEEP_HEIGHT)
        .flat_map(|y| &panel[y * stride + x..y * stride + x + BOTTOM_WIDTH])
        .copied()
        .collect()
}

fn stages() -> [(Rest, u16); 44] {
    use Rest::*;
    [
        (Beach, 12),
        (Beach, 11),
        (Guild, 211),
        (Guild, 212),
        (Expedition, 23),
        (ExpeditionMountain, 24),
        (ExpeditionCamp, 25),
        (ExpeditionCamp, 26),
        (ExpeditionCamp, 27),
        (Guild, 30),
        (Guild, 35),
        (Guild, 56),
        (Guild, 74),
        (Future, 45),
        (FutureFalls, 46),
        (FutureRuins, 47),
        (FutureRuins, 48),
        (FutureForest, 50),
        (FutureForest, 51),
        (SharpedoRefuge, 223),
        (HiddenLand, 59),
        (HiddenLand, 60),
        (TemporalTower, 67),
        (TemporalTower, 68),
        (Sharpedo, 222),
        (Sharpedo, 223),
        (Sharpedo, 90),
        (Sharpedo, 177),
        (SharpedoNursery, 222),
        (SharpedoNursery, 223),
        (SkyPeak, 156),
        (SkyPeak, 157),
        (SkyPeak, 158),
        (SkyPeak, 159),
        (SkyPeak, 160),
        (SkyPeak, 161),
        (SkyPeak, 162),
        (SkyPeak, 163),
        (SkyPeak, 164),
        (SkyPeak, 165),
        (SpacialRift, 97),
        (SpacialRift, 98),
        (DarkCrater, 101),
        (DarkCrater, 102),
    ]
}

#[test]
#[ignore = "verified EU cartridge and a fresh private output directory"]
fn private_sleep() {
    let root = tempfile::tempdir().unwrap();
    let mut m = lab();
    let mut menu = Menu::new(root.path(), &m);
    let mut proof = Proof::new();
    assert_eq!(menu.sleep_revision(), 0);
    assert!(menu.sleep_ms().is_none());
    let mut sequence = [vec![0; AREA], vec![0; AREA]];
    let mut revision = 0;
    for (rest, map) in stages() {
        let mut row = examples().remove(0);
        let s = row.head.as_mut().unwrap().summary.as_mut().unwrap();
        s.rest = Some(rest);
        s.map = Some(map);
        menu.active = vec![row];
        let name = format!("{rest:?}-{map}");
        proof.capture(&mut menu, &m, &name, false);
        menu.art
            .sleeping
            .as_ref()
            .unwrap()
            .verify_beds(&m, Some(rest), Some(map));
        assert_eq!(menu.sleep_ms(), Some([501, 585]), "timing for {name}");
        assert_ne!(menu.sleep_revision(), revision);
        revision = menu.sleep_revision();
        for (frame, data) in sequence.iter_mut().enumerate() {
            assert!(menu.draw_sleep(frame, data));
            dump(&proof.dir, &format!("{name}-{frame}"), data);
        }
        assert!(!menu.draw_sleep(2, &mut sequence[0]));
        assert!(!menu.draw_sleep(1, &mut sequence[0][1..]));
        assert!(band(&proof.bottom, false) == sequence[0]);
        let changes: Vec<_> = sequence[0]
            .iter()
            .zip(&sequence[1])
            .enumerate()
            .filter_map(|(i, (l, r))| (l != r).then_some(i))
            .collect();
        assert!(
            !changes.is_empty() && changes.len() < AREA / 4,
            "motion for {name}"
        );
        let y = changes[0] / BOTTOM_WIDTH;
        let last = changes.last().unwrap() / BOTTOM_WIDTH;
        assert!(
            y > 0 && last < SLEEP_HEIGHT - 1,
            "clipped {name} rows {y}..{last}"
        );
        assert!(menu.draw(&m, true, 0, &mut proof.top, &mut []));
        assert_eq!(menu.sleep_revision(), 0);
        assert!(menu.sleep_ms().is_none());
        menu.handle(Input::Details, &mut m);
        assert!(menu.draw(&m, true, 0, &mut proof.top, &mut []));
        assert_eq!(menu.sleep_revision(), revision);
        assert!(band(&proof.top, true) == sequence[0]);
        menu.handle(Input::Back, &mut m);
    }
    let unknown = menu.active[0]
        .head
        .as_mut()
        .unwrap()
        .summary
        .as_mut()
        .unwrap();
    unknown.rest = None;
    unknown.map = None;
    assert!(menu.draw(&m, false, 0, &mut proof.top, &mut proof.bottom));
    menu.art
        .sleeping
        .as_ref()
        .unwrap()
        .verify_beds(&m, None, None);
    assert_eq!(menu.sleep_ms(), Some([501, 585]));
    let empty = menu.active[0]
        .head
        .as_mut()
        .unwrap()
        .summary
        .as_mut()
        .unwrap();
    empty.members = [None, None];
    assert!(menu.draw(&m, false, 0, &mut proof.top, &mut proof.bottom));
    menu.art
        .sleeping
        .as_ref()
        .unwrap()
        .verify_beds(&m, None, None);
    assert_eq!(menu.sleep_revision(), 0);
    // Two entries can share a location and still require completely
    // different animation images. Retain the native samples for review.
    let pairs = proof.dir.join("pairs");
    fs::create_dir(&pairs).unwrap();
    let mut previous = 0;
    for (n, kinds) in [
        [155, 25],
        [37, 489],
        [4, 133],
        [286, 152],
        [1, 425],
        [280, 328],
        [283, 422],
    ]
    .into_iter()
    .enumerate()
    {
        let label = if n == 3 { 5 } else { 1 };
        let row = sample(
            label,
            "Test",
            kinds,
            [20, 21],
            if n == 3 { 222 } else { 211 },
            50,
            day(1, 8, 22),
        );
        menu.active = vec![row];
        assert!(menu.draw(&m, false, 0, &mut proof.top, &mut proof.bottom));
        assert_ne!(previous, menu.sleep_revision());
        previous = menu.sleep_revision();
        let scene = menu.art.sleeping.as_ref().unwrap();
        let [first, next] = &scene.frames;
        for side in 0..2 {
            assert!(first.pixels.iter().zip(&next.pixels).enumerate().any(
                |(i, (a, b))| a != b && usize::from(i % first.width >= first.width / 2) == side
            ));
        }
        for (phase, image) in scene.frames.iter().enumerate() {
            let name = format!("{n}-{phase}-{}-{}", image.width, scene.scale);
            dump(&pairs, &name, &image.pixels);
        }
        assert!(menu.draw(&m, false, 0, &mut proof.top, &mut proof.bottom));
        assert_eq!(previous, menu.sleep_revision());
    }
    assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
    assert_eq!(root.path().read_dir().unwrap().count(), 0);
}

#[test]
#[ignore = "verified EU cartridge"]
fn private_sleep_forms() {
    let m = lab();
    let starters = [
        1, 4, 7, 25, 37, 52, 54, 66, 104, 133, 152, 155, 158, 174, 231, 252, 255, 258, 300, 387,
        390, 393, 403, 446, 447,
    ];
    let evolved = [
        2, 3, 5, 6, 8, 9, 26, 38, 39, 40, 53, 55, 67, 68, 105, 134, 135, 136, 143, 153, 154, 156,
        157, 159, 160, 196, 197, 232, 253, 254, 256, 257, 259, 260, 301, 388, 389, 391, 392, 394,
        395, 404, 405, 448, 470, 471,
    ];
    let mut total = 0;
    let mut art = super::super::super::art::Art::load(&m);
    for national in starters.into_iter().chain(evolved) {
        let kind = (1..600)
            .find(|&k| m.art_identity(k).is_some_and(|id| id.national == national))
            .unwrap();
        for variant in [kind, kind + 600] {
            if m.art_identity(variant).is_none() {
                continue;
            }
            let members = [0, 1].map(|_| {
                Some(Member {
                    kind: variant,
                    level: 50,
                    name: None,
                })
            });
            let mut s = Summary {
                members,
                ..Default::default()
            };
            // Use each form on both beds, even at stops where evolution
            // is not available in play. Exercise the neutral fallback too.
            let sites = stages().map(|(rest, map)| (Some(rest), Some(map)));
            for (rest, map) in sites.into_iter().chain([(None, None)]) {
                s.rest = rest;
                s.map = map;
                art.select(&m, Some(&s));
                let poses = art.sleeping.as_ref().unwrap_or_else(|| {
                    panic!("no scene for {national} record {variant} on {map:?}")
                });
                poses.verify_beds(&m, rest, map);
                assert!(poses.frames[0].pixels != poses.frames[1].pixels);
            }
            total += 1;
        }
    }
    assert_eq!(total, 142);
    println!("Sleeping records including aliases: {total}, each on 44 sites and neutral ground");
}
