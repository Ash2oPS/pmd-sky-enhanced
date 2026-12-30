use super::*;

fn contact(m: &Machine, c: &Shortcuts) -> (i32, i32) {
    c.center(0, half(floor(m), ENTITY + 0x26))
        .expect("live leader")
}

#[test]
#[ignore = "local C2SP, isolated interruption and inputs"]
fn partial_turn_dash_and_immediate_stop() {
    let mut m = resumed();
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    step(&mut m, &mut c, 0, BLANK);
    let start = hero(floor(&m));
    let (x, y) = contact(&m, &c);
    for (dx, dy) in [(32, 64), (-32, 64)] {
        for _ in 0..4 {
            c.set_motion(dx, dy, false);
            step(&mut m, &mut c, 128, BLANK);
        }
        assert_eq!(
            contact(&m, &c),
            if dx > 0 { (x + 2, y + 4) } else { (x, y + 8) }
        );
    }
    advance(&mut m, &mut c, 6, 0, BLANK);
    assert_eq!(contact(&m, &c), (x, y + 8));
    assert_eq!(hero(floor(&m)), start);
    for i in 1..=8 {
        c.set_motion(0, 127, true);
        step(&mut m, &mut c, 128, BLANK);
        assert_eq!(contact(&m, &c), (x, y + 8 + 5 * i));
    }
    advance(&mut m, &mut c, 26, 0, BLANK);
    assert_eq!(contact(&m, &c), (x, y + 48));
    assert_eq!(hero(floor(&m))[0], start[0] + (2 << 16));
    c.set_motion(0, -127, true);
    step(&mut m, &mut c, 64, BLANK);
    assert_eq!(contact(&m, &c), (x, y + 46), "recovery still active");
    c.set_realtime(false);
    step(&mut m, &mut c, 0, BLANK);
    assert!(c.center(0, half(floor(&m), ENTITY + 0x26)).is_none());
}

#[test]
#[ignore = "local C2SP, isolated interruption and prepared front attack"]
fn moving_melee_turns_towards_a_visible_enemy() {
    let mut m = resumed();
    lane(&mut m);
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    step(&mut m, &mut c, 0, BLANK);
    // Turn the prepared leader away from the adjacent enemy without
    // consuming a command or moving either participant to another cell.
    let at = base(&m) + MON + 0x4c;
    m.hw.mem.store::<1>(at, 0);
    assert_eq!(
        word(floor(&m), ENTITY + 4) - 1,
        word(floor(&m), ENTITY + 4 * 184 + 4)
    );
    let start = contact(&m, &c);
    let before = half(floor(&m), FOE + 16);
    assert_ne!(floor(&m)[MON + 0x4c], 6);
    let mut stride = 0;
    for i in 0..46 {
        if i < 9 {
            c.set_motion(0, 96, false);
        }
        step(&mut m, &mut c, u16::from(i == 0), BLANK);
        let d = floor(&m);
        if half(d, MON + 0x4a) == 50 {
            assert_eq!(d[MON + 0x4c], 6, "swing towards the enemy on the left");
            stride = stride.max(contact(&m, &c).1 - start.1);
        }
    }
    println!(
        "swing travel={stride} damage={}",
        before - half(floor(&m), FOE + 16)
    );
    assert!(stride >= 6);
    assert!(half(floor(&m), FOE + 16) < before);
}

#[test]
#[ignore = "local C2SP and native interruption with both output paths"]
fn moving_scanout() {
    use crate::video::presentation::{DisplayList, ONE, Surface};
    let mut m = resumed();
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    let mut list = DisplayList::new();
    list.dungeon_lighting(true, None);
    list.observe_windows(true);
    list.observe_relief(true);
    let target = Surface::new(640, 360).unwrap();
    let mut pixels = vec![0; target.pixel_count()];
    let mut samples = Vec::new();
    let mut drawn = 0;
    let mut previous = [Vec::new(), Vec::new()];
    for i in 0..90 {
        let dir = match i {
            5..=28 => 128,
            29..=51 => 64,
            _ => 0,
        };
        let now = std::time::Instant::now();
        c.frame(&mut m, dir | u16::from(i == 22), None, BLANK, |m, k, p| {
            m.frame_present(k, p, &mut list, target)
        })
        .unwrap();
        if list.draw(target, ONE, &mut pixels) {
            drawn += 1;
        }
        samples.push(now.elapsed().as_micros());
        // The first five running frames travel ten pixels without changing
        // the native cell. Match the body in each actual output independently.
        if matches!(i, 4 | 9) {
            for (j, (width, data)) in [(256, m.screens().1), (640, pixels.as_slice())]
                .into_iter()
                .enumerate()
            {
                if i == 4 {
                    previous[j].extend_from_slice(data);
                    continue;
                }
                let center = data.len() / 2 + width / 2;
                let score = |dy: usize| {
                    (0..16)
                        .map(|row| {
                            let at = center - 10 * width - 9 + row * width;
                            (at..at + 19)
                                .filter(|&p| previous[j][p] == data[p + dy * width])
                                .count()
                        })
                        .sum::<usize>()
                };
                println!(
                    "surface width={width} match at rest={} shifted={}",
                    score(0),
                    score(10)
                );
                assert!(score(10) > 180 && score(10) > score(0) + 50);
            }
        }
    }
    samples.sort_unstable();
    println!(
        "live projection draws={drawn} median={}us p95={}us",
        samples[44], samples[85]
    );
    assert!(drawn >= 60);
}
