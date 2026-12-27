//! Opt-in, single-turn C2SP experiment. No production API, slot or save writer.
use super::*;
use crate::boot::{half, word};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

mod opponent;

const INPUT: usize = 6078;
const LEADER: usize = 0x7f4;
const FOE: usize = LEADER + 4 * 0x240;
const SLOT: usize = LEADER + 0x124;
const ENTITY: usize = 0x12dcc;

fn path(k: &str) -> PathBuf {
    env::var_os(k).expect("missing explicit lab input").into()
}
fn row(csv: &str, cols: usize, accept: impl Fn(&[&str]) -> bool) -> Vec<&str> {
    let mut matching = csv
        .lines()
        .skip(1)
        .map(|l| l.split(';').collect::<Vec<_>>())
        .filter(|r| {
            assert_eq!(r.len(), cols);
            accept(r)
        });
    let item = matching.next().expect("missing profile row");
    assert!(matching.next().is_none(), "ambiguous profile");
    item
}
struct Case {
    name: String,
    level: u8,
    hp: u16,
    stats: [u8; 4],
    types: [u8; 2],
    ability: u8,
    id: u16,
    pp: u8,
}
impl Case {
    fn read(root: &Path, spec: &str) -> Self {
        let [name, level, id]: [&str; 3] = spec.split(';').collect::<Vec<_>>().try_into().unwrap();
        let forms = fs::read_to_string(root.join("Formes.csv")).unwrap();
        let progression = fs::read_to_string(root.join("Progression.csv")).unwrap();
        let moves = fs::read_to_string(root.join("Apprentissage.csv")).unwrap();
        let form = row(&forms, 9, |r| r[0] == name);
        let p = row(&progression, 21, |r| r[0] == name && r[2] == level);
        let a = row(&moves, 10, |r| r[0] == name && r[2] == id);
        let level = level.parse::<u8>().unwrap();
        let id = id.parse::<u16>().expect("a native move is required");
        assert_eq!(form[1], p[1]);
        assert!(
            (1..=100).contains(&level)
                && level >= form[6].parse().unwrap()
                && level >= a[1].parse().unwrap()
        );
        // Only audited direct attacks. Never dispatch local keys as native move IDs.
        assert!(matches!(
            id,
            16 | 28
                | 30
                | 53
                | 62
                | 63
                | 154
                | 167
                | 174
                | 190
                | 250
                | 251
                | 260
                | 262
                | 310
                | 336
                | 432
                | 436
                | 451
                | 491
        ));
        let mut types = [0; 2];
        for (i, t) in form[2].split('/').enumerate() {
            types[i] = match t {
                "Feu" => 2,
                "Eau" => 3,
                "Plante" => 4,
                "Vol" => 10,
                "Psy" => 11,
                "Roche" => 13,
                "Spectre" => 14,
                "Ténèbres" => 16,
                _ => panic!("unsupported type"),
            };
        }
        let ability = match form[8] {
            "Adaptation" => 0,
            s => s.strip_prefix("Natif ").unwrap().parse().unwrap(),
        };
        assert!(matches!(ability, 0 | 16 | 26 | 30 | 70 | 73));
        let hp = p[16].parse().unwrap();
        let stats = std::array::from_fn(|i| p[17 + i].parse().unwrap());
        assert!((1..=999).contains(&hp) && !stats.contains(&0));
        Self {
            name: name.to_owned(),
            level,
            hp,
            stats,
            types,
            ability,
            id,
            pp: a[7].parse().unwrap(),
        }
    }
    fn install(&self, m: &mut Machine, base: usize) {
        let mem = &mut m.hw.mem;
        let addr = word(&mem.bytes, 0xaffb0);
        assert!((MAIN..MAIN + 0x400000 - 559 * 26).contains(&addr));
        let at = (addr - MAIN) as usize + 26 * usize::from(self.id);
        assert_eq!(half(&mem.bytes, at + 22), self.id);
        assert_eq!(mem.bytes[at + 8], self.pp);
        assert!(self.pp > 0);
        let start = base + LEADER;
        mem.store::<1>(start + 10, self.level.into());
        for off in [16, 18] {
            mem.store::<2>(start + off, self.hp.into())
        }
        for (off, bytes) in [
            (0x1a, &self.stats[..]),
            (0x5e, &self.types[..]),
            (0x60, &[self.ability, 0][..]),
        ] {
            for (i, &v) in bytes.iter().enumerate() {
                mem.store::<1>(start + off + i, v.into());
            }
        }
        mem.store::<2>(base + SLOT + 4, self.id.into());
        mem.store::<1>(base + SLOT + 6, self.pp.into());
    }
}

fn encounter(r: &[u8]) -> usize {
    let addr = word(r, 0x354138);
    assert_eq!(word(r, 0xafad4), 14);
    assert!((0x2090000..0x22dcb80).contains(&addr) && word(r, 0x35413c) == addr);
    let base = (addr - MAIN) as usize;
    let d = &r[base..];
    for (slot, x, kind, hp) in [(0, 12, 258, 58), (4, 13, 74, 35)] {
        let e = ENTITY + slot * 184;
        let info = LEADER + slot * 0x240;
        assert_eq!(word(d, e), 1);
        assert_eq!(word(d, e + 0xb4), addr + info as u32);
        assert_eq!((half(d, e + 4), half(d, e + 6)), (x, 20));
        assert_eq!((half(d, info + 4), half(d, info + 16)), (kind, hp));
    }
    assert_eq!(
        (d[LEADER + 7], d[LEADER + 10], half(d, LEADER + 22)),
        (1, 13, 0)
    );
    assert_eq!(&d[SLOT..SLOT + 8], &[13, 0, 0, 0, 154, 0, 30, 0]);
    base
}

fn replay(text: &str) -> Vec<u16> {
    let mut keys = vec![0u16; INPUT + 1];
    for l in text.split_whitespace() {
        let [first, last, key]: [usize; 3] = l
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert!(first > 0 && first <= last && key <= 4095);
        if first <= INPUT {
            for k in &mut keys[first..=last.min(INPUT)] {
                *k |= key as u16;
            }
        }
    }
    keys
}

fn prompt(m: &Machine) -> Option<u16> {
    use crate::world::windows::{Focus, Kind, Windows};
    let read = |a| u16::from_le_bytes([m.peek_video(a).unwrap(), m.peek_video(a + 1).unwrap()]);
    let windows = Windows::read(
        &m.hw.mem.bytes,
        &m.hw.io[0],
        |p| read(0x06000000 + p as u32),
        |p| read(0x06200000 + p as u32),
    );
    let mut dialogue = false;
    let mut choice = None;
    for w in windows.iter().filter(|w| w.engine == 0) {
        dialogue |= w.kind == Kind::Dialogue;
        if w.focus == Some(Focus::Active)
            && let Some(menu) = w.menu.filter(|x| x.total == 2 && x.visible == 2)
            && choice.replace(menu.selected).is_some()
        {
            return None;
        }
    }
    dialogue.then_some(choice).flatten()
}

fn decline(step: usize, hp: u16, selected: Option<u16>) -> u16 {
    // Only this fixture's post-KO yes/no prompt, after the original timeout.
    if hp != 0 || step <= 600 || !(step - 601).is_multiple_of(24) {
        return 0;
    }
    match selected {
        Some(0) => 128,
        Some(1) => 1,
        _ => 0,
    }
}

#[test]
fn decline_only_after_ko() {
    assert_eq!(decline(601, 1, Some(0)), 0);
    assert_eq!(decline(601, 0, None), 0);
    assert_eq!(decline(600, 0, Some(0)), 0);
    assert_eq!(decline(601, 0, Some(0)), 128);
    assert_eq!(decline(602, 0, Some(1)), 0);
    assert_eq!(decline(625, 0, Some(1)), 1);
}
#[test]
#[ignore = "explicit local C2SP cartridge, isolated battery, inputs and design tables"]
fn battle_turn() {
    let run = path("SKY_BALANCE_RUN");
    let case = env::var("SKY_BALANCE_CASE")
        .ok()
        .map(|s| Case::read(&path("SKY_BALANCE_DIR"), &s));
    let mut m = Machine::new(
        Cartridge::open(
            &path("SKY_BALANCE_ROM"),
            &env::var("SKY_BALANCE_SHA").unwrap(),
        )
        .unwrap(),
    );
    let save = fs::read(run.join("native-probe.sav")).unwrap();
    assert_eq!(save.len(), 131072);
    assert!(m.load_save(&save));
    let inputs = replay(&fs::read_to_string(run.join("loaded.replay")).unwrap());
    for &k in &inputs[1..] {
        m.frame(k, None, false).unwrap();
    }
    let base = encounter(&m.hw.mem.bytes);
    if let Some(c) = &case {
        c.install(&mut m, base);
    }
    let (name, id, pp) = case
        .as_ref()
        .map_or(("control", 154, 30), |c| (c.name.as_str(), c.id, c.pp));
    let mut used = false;
    let opponent = env::var("SKY_BALANCE_FOE").ok();
    let mut natural = 35;
    if let Some(spec) = opponent.as_deref() {
        assert!(case.is_some(), "use the original target for the control");
        natural = opponent::configure(&mut m, base, spec, &path("SKY_BALANCE_DATA"));
    }
    let initial = match env::var("SKY_BALANCE_TARGET").as_deref() {
        Ok("999") => {
            for off in [16, 18] {
                m.hw.mem.store::<2>(base + FOE + off, 999);
            }
            999
        }
        Err(env::VarError::NotPresent) | Ok("native") => natural,
        Ok("35") if opponent.is_none() => 35,
        _ => panic!("unsupported target HP"),
    };
    let mut left = initial;
    let mut impact = None;
    let mut declined = false;
    for step in 1..=900 {
        let key = if step > 600 && left == 0 && !declined {
            decline(step, left, prompt(&m))
        } else {
            0
        };
        declined |= key == 1;
        m.frame(if step <= 7 { 513 } else { key }, None, false)
            .unwrap();
        let r = &m.hw.mem.bytes;
        assert_eq!(word(r, 0x354138), MAIN + base as u32);
        let d = &r[base..];
        assert_eq!(half(d, SLOT + 4), id);
        if step == 1 && half(d, LEADER + 0x4a) != 20 {
            continue;
        }
        assert_eq!(half(d, LEADER + 0x4a), 20, "leader did not use a move");
        assert_eq!(d[LEADER + 0x54], 0);
        if word(d, ENTITY + 4 * 184) == 1 {
            assert_eq!(half(d, FOE + 4), 74);
            let hp = half(d, FOE + 16);
            if hp < left {
                impact.get_or_insert(INPUT + step);
            }
            left = left.min(hp);
        } else {
            assert_eq!(left, 0, "target lost before observed knockout");
        }
        if d[SLOT + 6] == pp - 1 {
            println!(
                "BALANCE {name} move={id} pp={pp}->{} hp={initial}->{left} impact={impact:?} declined={declined} frame={} foe={opponent:?} natural={natural}",
                pp - 1,
                INPUT + step
            );
            for _ in 0..3 {
                m.frame(0, None, false).unwrap();
                assert_eq!(m.hw.mem.bytes[base + SLOT + 6], pp - 1, "unstable PP debit");
            }
            used = true;
            break;
        }
    }
    assert!(
        used,
        "no PP spent for move {id}, impact={impact:?}, hp={left}"
    );
    if case.is_none() {
        assert_eq!(initial - left, 22)
    }
    assert_eq!(fs::read(run.join("native-probe.sav")).unwrap(), save);
}

#[test]
fn bounds() {
    assert_eq!(replay("1,2,1 2,3,512 6079,6090,1")[1..4], [1, 513, 512]);
    assert!(std::panic::catch_unwind(|| replay("1,5,4096")).is_err());
    assert!(std::panic::catch_unwind(|| encounter(&vec![0; 0x400000])).is_err());
    assert!(std::panic::catch_unwind(|| row("k;v\na;b\na;c", 2, |r| r[0] == "a")).is_err());
}
