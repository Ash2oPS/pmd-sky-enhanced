use super::*;
use std::time::Instant;

fn same(a: &Machine, b: &Machine) {
    let frame = a.frames();
    assert_eq!(frame, b.frames());
    assert_eq!(a.cycles(), b.cycles());
    assert_eq!(a.revision(), b.revision());
    assert!(a.screens() == b.screens(), "native panels at {frame}");
    assert!(a.samples() == b.samples(), "sound at {frame}");
    for (x, y) in a.cores().iter().zip(b.cores()) {
        assert!(
            x.regs == y.regs && x.cpsr == y.cpsr && x.instructions == y.instructions,
            "processors at {frame}"
        );
    }
    assert!(a.hw.mem.bytes == b.hw.mem.bytes, "live memory at {frame}");
}

fn sample(m: &mut Machine, c: &mut Shortcuts, buttons: u16, g: Gesture) -> u128 {
    let start = Instant::now();
    c.frame(m, buttons, None, g, |m, k, p| m.frame(k, p, true))
        .unwrap();
    start.elapsed().as_micros()
}

#[test]
#[ignore = "local C2SP cartridge and isolated native interruption"]
fn compare_before_deadline_then_live_engines() {
    let (mut a, mut b) = (resumed(), resumed());
    let (mut left, mut right) = (Shortcuts::new(&a), Shortcuts::new(&b));
    right.set_realtime(true);
    let mut times = [[0; 48]; 2];
    for i in 0..48 {
        if i % 2 == 0 {
            times[0][i] = sample(&mut a, &mut left, 0, BLANK);
            times[1][i] = sample(&mut b, &mut right, 0, BLANK);
        } else {
            times[1][i] = sample(&mut b, &mut right, 0, BLANK);
            times[0][i] = sample(&mut a, &mut left, 0, BLANK);
        }
        same(&a, &b);
    }
    for (name, mut row) in ["classic", "live"].into_iter().zip(times) {
        let first = row[0];
        row.sort_unstable();
        println!(
            "{name} frames=48 first={first}us median={}us p95={}us",
            row[23], row[45]
        );
    }
    right.set_realtime(false);
    sample(&mut a, &mut left, 0, BLANK);
    sample(&mut b, &mut right, 0, BLANK);
    same(&a, &b);
    b.set_translation(false);
    left.set_realtime(true);
    right.set_realtime(true);
    let rev = a.revision();
    for i in 0..680 {
        let keys = match i {
            103 => 128,
            175 | 260 => 1,
            340..=344 => 4,
            412..=416 => 4,
            540..=612 => 3,
            _ => 0,
        };
        let g = match i {
            105 => OPEN,
            106..=174 => HOLD,
            175 => Gesture {
                slot: Some(0),
                ..HOLD
            },
            _ => BLANK,
        };
        sample(&mut a, &mut left, keys, g);
        sample(&mut b, &mut right, keys, g);
        assert!(left.overlay() == right.overlay());
        assert_eq!(left.charge(), right.charge());
        same(&a, &b);
    }
    assert!(a.save() == b.save());
    assert_eq!(a.revision(), rev);
}
