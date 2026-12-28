use super::*;

// Keep failure reports useful without logging a name, item, amount or position.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Drift {
    Missing,
    Story,
    Client,
    Bag,
    Capacity,
    Funds,
    Place,
    Mission,
    FloorItems,
    Held,
    Turn,
    Action,
    Terrain,
    Write,
}

fn change(a: &State, b: &State) -> Option<Drift> {
    if a.progress != b.progress {
        return Some(Drift::Story);
    }
    if a.client != b.client {
        return Some(Drift::Client);
    }
    if a.assets.bag != b.assets.bag {
        return Some(Drift::Bag);
    }
    if a.assets.capacity != b.assets.capacity {
        return Some(Drift::Capacity);
    }
    if a.assets.money != b.assets.money {
        return Some(Drift::Funds);
    }
    match (&a.floor, &b.floor) {
        (None, None) => None,
        (Some(x), Some(y)) if x.place == y.place => {
            if x.mission != y.mission {
                return Some(Drift::Mission);
            }
            if x.floor != y.floor {
                return Some(Drift::FloorItems);
            }
            if x.held != y.held {
                return Some(Drift::Held);
            }
            if x.turns != y.turns {
                return Some(Drift::Turn);
            }
            (x.action != y.action).then_some(Drift::Action)
        }
        _ => Some(Drift::Place),
    }
}

fn first<T: PartialEq>(a: &[T], b: &[T], stamp: impl Fn(&T) -> usize) -> Option<usize> {
    let i = a
        .iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .unwrap_or(a.len().min(b.len()));
    a.get(i).into_iter().chain(b.get(i)).map(stamp).min()
}

pub(super) fn difference(a: &History, b: &History) -> Option<(usize, Drift)> {
    let state = first(&a.rows, &b.rows, |x| x.0).map(|i| {
        let category =
            if a.rows.first().is_none_or(|x| x.0 > i) || b.rows.first().is_none_or(|x| x.0 > i) {
                Drift::Missing
            } else {
                change(a.at(i), b.at(i)).unwrap_or(Drift::Missing)
            };
        (i, category)
    });
    [
        state,
        first(&a.terrain, &b.terrain, |x| x.0).map(|i| (i, Drift::Terrain)),
        first(&a.writes, &b.writes, |x| x.0).map(|i| (i, Drift::Write)),
    ]
    .into_iter()
    .flatten()
    .min_by_key(|x| x.0)
}

pub(super) fn save_history(root: &Path, slot: &str, last: u64) {
    let base = root
        .join("target/evidence/qa-slot/profiles/local/saves")
        .join(slot);
    let mut actual = Vec::new();
    for member in std::fs::read_dir(base).expect("missing history") {
        let entry = member.unwrap();
        if entry.file_name() == ".slot.lock" {
            continue;
        }
        assert!(entry.file_type().unwrap().is_dir());
        actual.push(entry.file_name());
    }
    actual.sort();
    let expected = (1..=last)
        .map(|n| std::ffi::OsString::from(format!("g{n:020}")))
        .collect::<Vec<_>>();
    assert!(actual == expected, "unexpected source history");
}

fn count(items: impl Iterator<Item = Item>, item: Item) -> usize {
    items
        .filter(|v| v[0] & 1 != 0 && v[4..] == item[4..])
        .count()
}

fn inventory<'a>(s: &'a State, f: &'a Floor) -> impl Iterator<Item = Item> + 'a {
    s.assets.bag.iter().chain(&f.held).copied()
}

pub(super) fn pickup(a: &State, b: &State) -> bool {
    let (Some(x), Some(y)) = (&a.floor, &b.floor) else {
        return false;
    };
    x.place == y.place
        && x.floor
            .iter()
            .copied()
            .filter(|v| v[0] & 1 != 0)
            .any(|item| {
                count(y.floor.iter().copied(), item) < count(x.floor.iter().copied(), item)
                    && count(inventory(b, y), item) > count(inventory(a, x), item)
            })
}

// An item can vanish from its old cell before or after the inventory
// transaction. Count only matching identities, within one observed floor.
pub(super) fn nearby_pickup(log: &History, i: usize) -> bool {
    let (frame, b) = &log.rows[i];
    let a = &log.rows[i - 1].1;
    let (Some(x), Some(y)) = (&a.floor, &b.floor) else {
        return false;
    };
    if x.place != y.place {
        return false;
    }
    inventory(b, y).filter(|v| v[0] & 1 != 0).any(|item| {
        if count(inventory(b, y), item) <= count(inventory(a, x), item) {
            return false;
        }
        log.rows.windows(2).any(|pair| {
            let [(_, old), (step, new)] = pair else {
                unreachable!()
            };
            if frame.abs_diff(*step) > 120 {
                return false;
            }
            let (Some(before), Some(after)) = (&old.floor, &new.floor) else {
                return false;
            };
            before.place == x.place
                && after.place == x.place
                && count(before.floor.iter().copied(), item)
                    > count(after.floor.iter().copied(), item)
        })
    })
}

pub(super) fn persistent(original: &State, reloaded: &State) {
    assert!(
        original.assets == reloaded.assets,
        "inventory or funds changed after reload"
    );
    assert!(
        original.client == reloaded.client,
        "pending client changed after reload"
    );
}

pub(super) fn script_groups(a: &Story, b: &Story) -> [bool; 8] {
    [
        a.scenario == b.scenario,
        a.names == b.names && a.species == b.species && a.voices == b.voices,
        a.main == b.main,
        a.talk == b.talk,
        a.open == b.open,
        a.enter == b.enter,
        a.arrive == b.arrive,
        a.target == b.target,
    ]
}

// Require a newly observed item action, one less item of the same kind
// (including dropped objects) and a turn transition on the same floor.
// The time window only establishes an association, not causality.
pub(super) fn consumption(log: &History, i: usize) -> bool {
    let (frame, now) = &log.rows[i];
    let before = &log.rows[i - 1].1;
    let (Some(x), Some(y)) = (&before.floor, &now.floor) else {
        return false;
    };
    if x.place != y.place
        || !x
            .action
            .into_iter()
            .zip(y.action)
            .any(|(old, new)| old != new && matches!(new, 13 | 14 | 16 | 18 | 35 | 44 | 49))
    {
        return false;
    }
    let mut turned = false;
    let mut removed = false;
    for pair in log.rows[i - 1..].windows(2) {
        let [(_, a), (step, b)] = pair else {
            unreachable!()
        };
        if step - frame > 120 {
            break;
        }
        let (Some(start), Some(end)) = (&a.floor, &b.floor) else {
            break;
        };
        if start.place != y.place || end.place != y.place {
            break;
        }
        turned |= start.turns != end.turns;
        removed |= inventory(a, start).filter(|v| v[0] & 1 != 0).any(|item| {
            count(inventory(b, end).chain(end.floor.iter().copied()), item)
                < count(inventory(a, start).chain(start.floor.iter().copied()), item)
        });
        if turned && removed {
            return true;
        }
    }
    false
}
