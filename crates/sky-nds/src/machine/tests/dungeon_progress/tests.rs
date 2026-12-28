use super::{
    checks::{Drift, difference},
    *,
};

fn sample() -> State {
    State {
        assets: Assets {
            bag: [[0; 6]; 50],
            money: [0; 2],
            capacity: 0,
        },
        client: [0; 68],
        progress: Story {
            scenario: [0; 2],
            species: [0; 2],
            names: [[0; 10]; 2],
            voices: [0; 2],
            main: [0; 16],
            talk: [0; 32],
            open: [0; 32],
            enter: [0; 32],
            arrive: [0; 32],
            target: [0; 3],
        },
        floor: Some(Floor {
            place: [1, 1],
            mission: [0; 30],
            turns: [0, 1],
            floor: [[0; 6]; 64],
            held: [[0; 6]; 2],
            action: [0; 2],
        }),
    }
}

#[test]
fn progression_checks_transient_changes_before_matching_final_state() {
    let mut original = History {
        idle: vec![],
        rows: vec![(2, sample()), (3, sample()), (4, sample())],
        terrain: vec![(6, [1; 32])],
        writes: vec![(8, 1, None), (9, 2, None)],
    };
    original.rows[1].1.assets.capacity = 1;
    assert_eq!(difference(&original, &original), None);
    type Mutation = (Drift, fn(&mut State));
    let edits: [Mutation; 11] = [
        (Drift::Story, |s| s.progress.arrive[31] ^= 1),
        (Drift::Client, |s| s.client[67] ^= 1),
        (Drift::Bag, |s| s.assets.bag[49][5] ^= 1),
        (Drift::Capacity, |s| s.assets.capacity ^= 1),
        (Drift::Funds, |s| s.assets.money[1] ^= 1),
        (Drift::Place, |s| s.floor.as_mut().unwrap().place[1] += 1),
        (Drift::Mission, |s| {
            s.floor.as_mut().unwrap().mission[29] ^= 1
        }),
        (Drift::FloorItems, |s| {
            s.floor.as_mut().unwrap().floor[63][5] ^= 1
        }),
        (Drift::Held, |s| s.floor.as_mut().unwrap().held[1][0] ^= 1),
        (Drift::Turn, |s| s.floor.as_mut().unwrap().turns[0] ^= 1),
        (Drift::Action, |s| s.floor.as_mut().unwrap().action[0] ^= 1),
    ];
    for (category, edit) in edits {
        let mut bad = original.clone();
        edit(&mut bad.rows[1].1);
        bad.writes.pop();
        assert_eq!(difference(&original, &bad), Some((3, category)));
    }
    let mut bad = original.clone();
    bad.writes.pop();
    assert_eq!(difference(&original, &bad), Some((9, Drift::Write)));
    bad.terrain[0].1[1] ^= 1;
    assert_eq!(difference(&original, &bad), Some((6, Drift::Terrain)));
    bad.rows.remove(0);
    assert_eq!(difference(&original, &bad), Some((2, Drift::Missing)));
}

#[test]
fn progression_pickup_and_use_require_matching_item_and_turn_evidence() {
    let mut origin = sample();
    let item = [1, 0, 0, 0, 9, 0];
    origin.floor.as_mut().unwrap().floor[2] = item;
    let mut carried = sample();
    carried.assets.bag[0] = item;
    assert!(checks::pickup(&origin, &carried));
    let mut wrong = carried.clone();
    wrong.assets.bag[0][4] += 1;
    assert!(!checks::pickup(&origin, &wrong));
    let mut action = carried.clone();
    action.floor.as_mut().unwrap().action[0] = 13;
    let mut after = sample();
    after.floor.as_mut().unwrap().turns[0] = 4;
    let mut log = History {
        rows: vec![(2, carried), (3, action), (4, after)],
        ..Default::default()
    };
    assert!(checks::consumption(&log, 1));
    log.rows[2].1.floor.as_mut().unwrap().floor[0] = item;
    assert!(!checks::consumption(&log, 1));
    log.rows[2].1 = sample();
    assert!(!checks::consumption(&log, 1));
    log.rows[2].1.floor.as_mut().unwrap().turns[0] = 4;
    log.rows[2].0 = 124;
    assert!(!checks::consumption(&log, 1));
}
