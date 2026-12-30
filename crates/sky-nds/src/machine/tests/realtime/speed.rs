use super::*;
fn observe(speed: u32, leader: u32) -> Vec<u64> {
    let mut m = resumed();
    let mut c = Shortcuts::new(&m);
    c.set_realtime(true);
    let base = base(&m);
    for (actor, stage) in [(MON, leader), (FOE, speed)] {
        let at = base + actor;
        m.hw.mem.store::<4>(at + 0x110, stage);
        for i in 0..5 {
            m.hw.mem
                .store::<1>(at + 0x114 + i, if i + 1 < stage as usize { 230 } else { 0 });
            m.hw.mem
                .store::<1>(at + 0x119 + i, if stage == 0 && i == 0 { 230 } else { 0 });
        }
    }
    let mut times = Vec::new();
    let mut old = actors(floor(&m))[4].0;
    let mut stages = Vec::new();
    for i in 0..242 {
        step(&mut m, &mut c, 0, BLANK);
        let d = floor(&m);
        let k = (word(d, MON + 0x110), word(d, FOE + 0x110));
        if stages.last() != Some(&k) {
            stages.push(k);
        }
        let now = actors(d)[4].0;
        if now != old {
            times.push(i);
            old = now;
        }
    }
    println!("speed={speed} leader={leader} stages={stages:?} move_steps={times:?}");
    assert_eq!(stages, [(leader, speed)]);
    times
}
#[test]
#[ignore = "local C2SP cartridge, isolated native interruption with transient speed effects"]
fn relative_movement_speed() {
    let normal = observe(1, 1);
    let slow = observe(0, 1);
    let fast = observe(2, 1);
    let faster = observe(3, 1);
    let fastest = observe(4, 1);
    let special = observe(0, 4);
    assert!(fastest.len() > faster.len() && faster.len() > fast.len() && !special.is_empty());
    assert!(slow.len() < normal.len() && normal.len() < fast.len());
}
