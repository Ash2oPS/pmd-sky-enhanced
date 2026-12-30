use crate::families::tests::{advance_to, in_dungeon, write};
use crate::machine::Machine;
use crate::summary::{self, Interruption};
use std::cell::Cell;

pub(super) mod synthetic;

#[derive(Default, Clone, Copy)]
struct Receipt {
    restored: bool,
    aimed: u32,
    attacks: u32,
    deflections: u32,
    would_hit: u32,
    bonuses: u32,
    before: u32,
    after: u32,
}

thread_local! {
    static RECEIPT: Cell<Receipt> = Cell::default();
}

pub(super) fn restored(present: bool) {
    let mut r = RECEIPT.get();
    r.restored = present;
    RECEIPT.set(r);
}
pub(super) fn targeted() {
    let mut r = RECEIPT.get();
    r.aimed += 1;
    RECEIPT.set(r);
}
pub(super) fn revealed() {
    let mut r = RECEIPT.get();
    r.attacks += 1;
    RECEIPT.set(r);
}
pub(super) fn deflect(would_hit: bool) {
    let mut r = RECEIPT.get();
    r.deflections += 1;
    r.would_hit += u32::from(would_hit);
    RECEIPT.set(r);
}

pub(super) fn boost(before: u32, after: u32) {
    let mut r = RECEIPT.get();
    r.bonuses += 1;
    r.before = before;
    r.after = after;
    RECEIPT.set(r);
}

fn pos(m: &Machine, at: u32) -> u32 {
    m.peek::<true>(at, 4).unwrap()
}
fn info(m: &Machine, ptr: u32, w: u8) -> u32 {
    m.peek::<true>(ptr, w).unwrap()
}
fn place(m: &mut Machine, base: u32) -> u32 {
    let hero = base + 0x12dcc;
    let slot = (4..20).find(|n| pos(m, hero + n * 184) == 1).unwrap();
    let foe = hero + slot * 184;
    let unit = base + 0x7f4;
    let x = info(m, hero + 4, 2) as i32;
    let y = info(m, hero + 6, 2) as i32;
    let cell = |x: i32, y: i32| base + 0x40e0 + (y * 56 + x) as u32 * 20;
    let old = pos(m, foe + 4);
    let from = cell((old & 65535) as i32, (old >> 16) as i32);
    let dx = [0, 1, 1, 1, 0, -1, -1, -1];
    let dy = [1, 1, 0, -1, -1, -1, 0, 1];
    let tile = |i: usize| cell(x + dx[i], y + dy[i]);
    let i = [2, 0, 4, 6]
        .into_iter()
        .find(|&n| {
            let t = tile(n);
            let ptr = pos(m, t + 12);
            (ptr == 0 || ptr == foe) && info(m, t, 2) & 3 == 1 && pos(m, t + 16) == 0
        })
        .unwrap();
    let to = tile(i);
    assert!(pos(m, from + 12) == foe && old != pos(m, hero + 4));
    if from != to {
        write(m, from + 12, &0u32.to_le_bytes());
        write(m, to + 12, &foe.to_le_bytes());
        let x = (x + dx[i]) as u32;
        let y = (y + dy[i]) as u32;
        for at in [4, 8] {
            write(m, foe + at, &(x | (y << 16)).to_le_bytes());
        }
        for at in [12, 20] {
            write(m, foe + at, &((24 * x + 12) << 8).to_le_bytes());
            write(m, foe + at + 4, &((24 * y + 16) << 8).to_le_bytes());
        }
        write(m, foe + 0x25, &[info(m, to + 7, 1) as u8]);
    }
    write(m, unit + 0x4c, &[i as u8]);
    for a in [0, slot] {
        let record = unit + 0x240 * a;
        if a == 0 {
            write(m, record + 2, &550u16.to_le_bytes());
            write(m, record + 0x60, &[super::ILLUSION, 0]);
        } else {
            for j in 0..4 {
                write(m, record + 0x124 + j * 8, &[5, 0, 0, 0, 154, 0, 30, 0]);
            }
        }
        for off in [16, 18] {
            write(m, record + off, &250u16.to_le_bytes());
        }
    }
    write(m, base + 0x1a21c + 0x40, &250u16.to_le_bytes());
    unit + slot * 0x240
}

#[test]
#[ignore = "private first floor"]
fn private_native_passive_contacts() {
    let mut m = in_dungeon();
    advance_to(&mut m, 27574);
    for _ in 0..128 {
        m.frame(0, None, false).unwrap();
    }
    let b = pos(&m, 0x2354138);
    let h = b + 0x7f4;
    let f = place(&mut m, b);
    RECEIPT.set(Receipt::default());
    let remaining = |m: &Machine| (0..4).map(|i| info(m, f + 0x12a + 8 * i, 1)).sum::<u32>();
    let original = remaining(&m);
    let mut hurt = false;
    for n in 0..840 {
        m.frame(if n % 210 < 4 { 3 } else { 0 }, None, false)
            .unwrap();
        if n < 210 {
            assert_eq!(info(&m, h + 16, 2), 250);
        } else {
            hurt |= info(&m, h + 16, 2) < 250;
        }
        if n == 209 {
            assert_eq!(remaining(&m) + 1, original);
            assert_eq!(RECEIPT.get().would_hit, 1);
        }
    }
    assert_eq!(RECEIPT.get().deflections, 1);
    assert!(hurt);
    write(&mut m, h + 2, &549u16.to_le_bytes());
    write(&mut m, h + 0x60, &[super::CLAWS, 0]);
    for id in [63u16, 62, 522] {
        write(
            &mut m,
            h + 0x124,
            &[13, 0, 0, 0, id as u8, (id >> 8) as u8, 10, 0],
        );
        RECEIPT.set(Receipt::default());
        let mut debit = None;
        for attempt in 1..=4 {
            for n in 0..240 {
                let before = info(&m, f + 16, 2);
                m.frame(if n < 4 { 513 } else { 0 }, None, false).unwrap();
                let after = info(&m, f + 16, 2);
                if debit.is_none() && before > after && RECEIPT.get().bonuses > 0 {
                    debit = Some(before - after);
                }
            }
            assert_eq!(info(&m, h + 0x12a, 1), 10 - attempt);
            if RECEIPT.get().bonuses > 0 {
                break;
            }
        }
        let receipt = RECEIPT.get();
        println!(
            "move {id} base={} final={} observed={debit:?} pp={}",
            receipt.before,
            receipt.after,
            info(&m, h + 0x12a, 1)
        );
        assert_eq!(receipt.bonuses, 1);
        assert_eq!(debit, Some(receipt.after));
        assert_eq!(
            receipt.after,
            receipt.before + (receipt.before * 3 + 10) / 20
        );
    }
    assert_eq!(m.revision(), 0);
}

#[test]
#[ignore = "verified C2SP and private French route"]
fn private_native_interruption_keeps_the_decoy_spent() {
    let mut m = in_dungeon();
    // Let the recorded player close the introductory floor prompts.
    advance_to(&mut m, 29558);
    for _ in 0..180 {
        m.frame(0, None, false).unwrap();
    }
    let b = pos(&m, 0x2354138);
    assert_eq!(info(&m, b + 0x748, 2), 0x201);
    let h = b + 0x7f4;
    let f = place(&mut m, b);
    write(&mut m, h + 4, &550u16.to_le_bytes());
    // Razor Leaf follows the line path, which skips the target-list call.
    write(&mut m, h + 0x124, &[13, 0, 0, 0, 251, 0, 12, 0]);
    RECEIPT.set(Receipt::default());
    for n in 0..360 {
        m.frame(if n < 4 { 513 } else { 0 }, None, false).unwrap();
    }
    assert_eq!(info(&m, h + 0x12a, 1), 11);
    assert_eq!(RECEIPT.get().attacks, 1);
    assert_eq!(RECEIPT.get().deflections, 0);
    let prior_hp = info(&m, h + 16, 2);
    let prior_foe = info(&m, f + 16, 2);
    // Native quicksave through the pause and confirmation prompts. Only
    // the in-memory battery crosses to a new machine.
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
    assert_eq!(summary::read(m.save()).interruption, Interruption::Active);
    let raw = m.save().to_vec();
    RECEIPT.set(Receipt::default());
    let mut resumed = Machine::new(m.into_cartridge());
    assert!(resumed.load_save(&raw));
    resumed.request_resume();
    for _ in 0..2800 {
        resumed.frame(0, None, false).unwrap();
    }
    assert_eq!(
        summary::read(resumed.save()).interruption,
        Interruption::Consumed
    );
    assert_eq!(pos(&resumed, 0x020a_fad4), 14);
    let restored = pos(&resumed, 0x0235_4138);
    let hero = restored + 0x7f4;
    let foe = restored + (f - b);
    assert_eq!(info(&resumed, restored + 0x748, 2), 0x201);
    assert_eq!(info(&resumed, hero + 2, 2), 550);
    assert_eq!(info(&resumed, hero + 0x60, 1), u32::from(super::ILLUSION));
    assert_eq!(info(&resumed, hero + 16, 2), prior_hp);
    assert_eq!(info(&resumed, foe + 16, 2), prior_foe);
    assert_eq!(info(&resumed, hero + 0x12a, 1), 11);
    let pp = |m: &Machine| (0..4).map(|i| info(m, foe + 0x12a + 8 * i, 1)).sum::<u32>();
    let before = pp(&resumed);
    let mut hurt = false;
    use crate::video::presentation::{DisplayList, Surface, WindowKind};
    let mut stage = DisplayList::new();
    stage.observe_windows(true);
    let size = Surface::new(1920, 1080).unwrap();
    let mut turn = 0;
    let mut close = 0;
    for n in 0..2400 {
        let hp = info(&resumed, hero + 16, 2);
        // A restored pause sheet can still own the buttons. Passing the
        // turn while it is open can select an attack instead of waiting.
        let dialog = stage.transcript().windows().iter().any(|w| {
            w.engine == 0
                && matches!(
                    w.kind,
                    WindowKind::ParentMenu
                        | WindowKind::SimpleMenu
                        | WindowKind::AdvancedMenu
                        | WindowKind::OptionsMenu
                        | WindowKind::TeamSelection
                        | WindowKind::InventoryMenu
                        | WindowKind::Dialogue
                )
        });
        let ready = pos(&resumed, restored + 0xc4) == restored + 0x12dcc
            && info(&resumed, hero + 0x4a, 2) == 0
            && info(&resumed, restored + 0x1a21c + 0x20, 1) == 3;
        let key = if dialog && n >= close {
            close = n + 30;
            2
        } else if !dialog && ready && n > close && n > 3 {
            turn += 1;
            if turn % 12 == 1 { 3 } else { 0 }
        } else {
            0
        };
        resumed.frame_present(key, None, &mut stage, size).unwrap();
        // A recovery between attacks must not conceal the damage tick.
        hurt |= info(&resumed, hero + 16, 2) < hp;
        if hurt && RECEIPT.get().aimed > 0 && pp(&resumed) < before {
            break;
        }
    }
    let receipt = RECEIPT.get();
    println!(
        "restored={} attacks={} targeted={} blocked={} hurt={hurt} cost={}",
        receipt.restored,
        receipt.attacks,
        receipt.aimed,
        receipt.deflections,
        before.saturating_sub(pp(&resumed))
    );
    assert!(receipt.restored && receipt.aimed > 0);
    assert_eq!(receipt.attacks, 0);
    assert_eq!(receipt.deflections, 0);
    assert!(pp(&resumed) < before);
    assert!(hurt);
}
