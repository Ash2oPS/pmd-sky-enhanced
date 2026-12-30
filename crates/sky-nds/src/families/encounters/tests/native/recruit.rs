use super::*;
use crate::families::roster;
use crate::video::presentation::{DisplayList, Focus, Surface, WindowKind};

const ENTITIES: u32 = 0x12dcc;
const MONSTERS: u32 = 0x7f4;
const CAMERA: u32 = 0x1a21c;
const KEYS: [u16; 8] = [128, 144, 16, 80, 64, 96, 32, 160];
const DIR: [(i32, i32); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

fn place(m: &mut Machine, d: u32, target: u32) -> u8 {
    let xy = |m: &Machine, ent: u32| (get(m, ent + 4, 2) as i32, get(m, ent + 6, 2) as i32);
    let cell = |(x, y): (i32, i32)| {
        assert!((0..56).contains(&x) && (0..32).contains(&y));
        d + 0x40e0 + (y * 56 + x) as u32 * 20
    };
    let (x, y) = xy(m, d + ENTITIES);
    let old = cell(xy(m, target));
    assert_eq!(get(m, old + 12, 4), target);
    let face = get(m, d + MONSTERS + 0x4c, 1) as usize;
    for i in [face, 0, 2, 4, 6] {
        let (dx, dy) = DIR[i];
        let to = cell((x + dx, y + dy));
        if get(m, to, 2) & 3 != 1
            || get(m, to + 12, 4) != 0
            || get(m, to + 16, 4) != 0
            || i % 2 != 0
        {
            continue;
        }
        write(m, old + 12, &[0; 4]);
        write(m, to + 12, &target.to_le_bytes());
        let point = (x + dx) as u32 + (((y + dy) as u32) << 16);
        for at in [4, 8] {
            write(m, target + at, &point.to_le_bytes());
        }
        for at in [12, 20] {
            write(m, target + at, &(((x + dx) * 24 + 12) << 8).to_le_bytes());
            write(
                m,
                target + at + 4,
                &(((y + dy) * 24 + 16) << 8).to_le_bytes(),
            );
        }
        let room = get(m, to + 7, 1) as u8;
        write(m, target + 0x25, &[room]);
        return i as u8;
    }
    panic!("no adjacent free tile")
}

fn choice(view: &DisplayList) -> Option<u16> {
    let mut result = None;
    let mut dialogue = false;
    for w in view.transcript().windows().iter().filter(|w| w.engine == 0) {
        dialogue |= w.kind == WindowKind::Dialogue;
        if w.focus == Some(Focus::Active)
            && let Some(menu) = w.menu
            && menu.total == 2
            && menu.visible == 2
        {
            assert!(result.replace(menu.selected).is_none());
        }
    }
    dialogue.then_some(result).flatten()
}

// Check raw level gains and the four natural moves before and after the
// join, independently from the guest's interpretation of the packed data.
fn attributes(m: &Machine, at: u32) {
    let forms = roster().unwrap();
    let base = &forms[0];
    assert_eq!(get(m, at + 4, 2), u32::from(base.primary) + 600);
    assert_eq!(get(m, at + 10, 1), 11);
    let mut stats = base.stats.map(u32::from);
    for level in &base.growth[..11] {
        stats[0] += u32::from(half(level, 4));
        for (total, &gain) in stats[1..].iter_mut().zip(&level[6..10]) {
            *total += u32::from(gain);
        }
    }
    assert_eq!(get(m, at + 18, 2), stats[0]);
    for (i, &value) in stats[1..].iter().enumerate() {
        assert_eq!(get(m, at + 26 + i as u32, 1), value);
    }
    assert_eq!(
        get(m, at + 0x5e, 2),
        u32::from(u16::from_le_bytes(base.types))
    );
    assert_eq!(get(m, at + 0x60, 2), u32::from(base.ability));
    let wanted = base
        .moves
        .iter()
        .filter(|(lv, _)| *lv <= 11)
        .map(|&(_, id)| u32::from(id));
    assert!((0..4).map(|i| get(m, at + 0x124 + 8 * i + 4, 2)).eq(wanted));
}

fn setup(m: &mut Machine, view: &mut DisplayList, target: Surface) -> (u32, u32) {
    let d = scene(m);
    let hero = d + ENTITIES;
    let leader = d + MONSTERS;
    for i in 0..300u32 {
        let input = if i > 5 && i % 33 == 0 { 1 } else { 0 };
        m.frame_present(input, None, view, target).unwrap();
        if i >= 4
            && get(m, leader + 0x4a, 2) == 0
            && get(m, d + CAMERA + 0x20, 1) == 3
            && get(m, d + 0xc4, 4) == hero
            && !view.transcript().windows().iter().any(|w| {
                matches!(
                    w.kind,
                    WindowKind::Dialogue | WindowKind::SimpleMenu | WindowKind::AdvancedMenu
                )
            })
        {
            break;
        }
    }
    assert_eq!(get(m, d + 0xc4, 4), hero);
    let slot = (4..20)
        .find(|i| {
            get(m, d + ENTITIES + 184 * i, 4) == 1
                && get(m, d + MONSTERS + 0x240 * i + 4, 2) % 600 == 537
        })
        .expect("native target");
    let enemy = d + ENTITIES + 184 * slot;
    let foe = d + MONSTERS + 0x240 * slot;
    let id = get(m, foe + 4, 2);
    assert_eq!(get(m, enemy + 0xb4, 4), foe);
    assert_eq!(get(m, foe + 2, 2), id);
    attributes(m, foe);
    assert_eq!(get(m, foe + 6, 1), 1);
    assert_eq!(get(m, d + ENTITIES + 2 * 184, 4), 0);
    assert_eq!(call(m, 0x0205_54c4, &[id, 0]), 0);
    // Keep the generated foe and all of its attributes except position
    // and current HP. Set up a high-level leader for a single finishing hit.
    let direction = place(m, d, enemy);
    write(m, foe + 0x10, &1u16.to_le_bytes());
    write(m, leader + 10, &[100]);
    write(m, leader + 0x1a, &[132]);
    for i in 0..100u32 {
        let facing = get(m, leader + 0x4c, 1) as u8 == direction;
        let key = if !facing && i % 12 < 4 {
            2048 | KEYS[direction as usize]
        } else {
            0
        };
        m.frame_present(key, None, view, target).unwrap();
        if facing && i > 10 {
            break;
        }
    }
    assert_eq!(get(m, leader + 0x4c, 1), u32::from(direction));
    assert_eq!(call(m, 0x022e_308c, &[enemy, hero]), 1);
    assert_eq!(get(m, leader + 0x4a, 2), 0);
    assert_eq!(get(m, foe + 0x10, 2), 1);
    assert_eq!(get(m, 0x0235_4170, 1), 0);
    // Fixed primary random seed in this disposable fixture. After this
    // point only button presses can affect combat or the join decision.
    write(m, 0x0235_417c, &650420u32.to_le_bytes());
    (enemy, foe)
}

fn recruit(accept: bool) {
    let mut m = enter(44, 2, 6);
    let d = scene(&m);
    let mut view = DisplayList::new();
    view.observe_windows(true);
    let target = Surface::new(1920, 1080).unwrap();
    let (enemy, foe) = setup(&mut m, &mut view, target);
    let id = get(&m, foe + 4, 2);
    let ally = d + ENTITIES + 184 * 2;
    let member = d + MONSTERS + 0x240 * 2;
    let mut menus = 0;
    let mut open = false;
    let mut due = 0;
    let mut defeated = false;
    let mut joined = false;
    for i in 0..1200u32 {
        let menu = choice(&view);
        if menu.is_some() && !open {
            assert!(defeated);
            menus += 1;
            due = i + 15;
        }
        open = menu.is_some();
        let mut key = if i < 5 { 1 } else { 0 };
        if let Some(selected) = menu {
            if i >= due {
                // In the recorded French route the first binary prompt
                // offers recruitment. Always decline a subsequent nickname.
                let want = u16::from(menus != 1 || !accept);
                key = if selected == want { 1 } else { 128 };
                due = i + 24;
            }
        } else if defeated
            && i % 36 == 0
            && view
                .transcript()
                .windows()
                .iter()
                .any(|w| w.kind == WindowKind::Dialogue)
        {
            key = 1;
        }
        m.frame_present(key, None, &mut view, target).unwrap();
        let exists = get(&m, enemy, 4) == 1;
        defeated |= exists && get(&m, foe + 16, 2) == 0;
        joined |= get(&m, ally, 4) == 1 && get(&m, member + 4, 2) == id;
        if menus > 0 && !open && i > due + 200 && joined == accept && !exists {
            break;
        }
    }
    assert_eq!(menus, if accept { 2 } else { 1 });
    assert!(defeated && joined == accept);
    assert_eq!(get(&m, enemy, 4), 0);
    assert_eq!(get(&m, ally, 4), u32::from(accept));
    let active = call(&mut m, 0x0205_6708, &[2]);
    assert_eq!(call(&mut m, 0x0205_54c4, &[id, 0]), u32::from(accept));
    assert_eq!(get(&m, active, 1) & 1, u32::from(accept));
    let seen = view.readout().party().and_then(|p| p.members[2]);
    assert_eq!(seen.is_some(), accept);
    if accept {
        assert_eq!(get(&m, d + 0x12b28 + 8, 4), ally);
        assert_eq!(get(&m, ally + 0xb4, 4), member);
        assert_eq!(get(&m, member + 2, 2), id);
        assert_eq!(get(&m, member + 6, 1), 0);
        assert_eq!(get(&m, member + 12, 2), 2);
        assert!(get(&m, member + 16, 2) > 0);
        attributes(&m, member);
        assert_eq!(get(&m, active + 12, 2), id);
        assert_eq!(get(&m, active + 2, 1), 11);
        assert_eq!(get(&m, active + 3, 1), 44);
        assert_eq!(get(&m, active + 4, 1), 2);
        let ally = seen.unwrap();
        assert_eq!(u32::from(ally.kind), id);
        assert_eq!(ally.level, 11);
        assert!(!ally.leader && ally.hp > 0);
    }
    println!("recruitment menus={menus} KO={defeated} joined={joined}");
    assert_eq!(m.revision(), 0);
    if accept {
        resume_after_join(m, id);
    }
}

// Exercise the normal in-dungeon Rest confirmation after recruitment.
// Only the native interruption crosses to a new machine.
fn resume_after_join(mut m: Machine, id: u32) {
    use crate::summary::{Interruption, read};
    for (key, touch, held, rest) in [
        (1024, None, 5, 45),
        (0, Some((45, 91)), 5, 45),
        (1, None, 4, 152),
        (64, None, 5, 22),
        (1, None, 5, 703),
    ] {
        for n in 0..held + rest {
            let (keys, point) = if n < held { (key, touch) } else { (0, None) };
            m.frame(keys, point, false).unwrap();
        }
    }
    assert!(m.save_idle() && m.revision() > 0);
    assert_eq!(read(m.save()).interruption, Interruption::Active);
    let bytes = m.save().to_vec();
    let mut m = Machine::new(m.into_cartridge());
    assert!(m.load_save(&bytes));
    m.request_resume();
    for _ in 0..2900 {
        m.frame(0, None, false).unwrap();
    }
    assert_eq!(read(m.save()).interruption, Interruption::Consumed);
    let d = scene(&m);
    assert_eq!(get(&m, d + 0x748, 2), 44 + 2 * 256);
    let member = d + MONSTERS + 0x240 * 2;
    assert_eq!(get(&m, d + ENTITIES + 184 * 2, 4), 1);
    assert_eq!(get(&m, member + 2, 2), id);
    attributes(&m, member);
    let active = call(&mut m, 0x0205_6708, &[2]);
    assert_eq!(get(&m, active + 12, 2), id);
    assert_eq!(call(&mut m, 0x0205_54c4, &[id, 0]), 1);
    println!("recruited member retained after native forest interruption");
}

#[test]
#[ignore = "requires verified private C2SP cartridge and first staircase inputs"]
fn private_accept() {
    recruit(true);
}

#[test]
#[ignore = "requires verified private C2SP cartridge and first staircase inputs"]
fn private_decline() {
    recruit(false);
}
