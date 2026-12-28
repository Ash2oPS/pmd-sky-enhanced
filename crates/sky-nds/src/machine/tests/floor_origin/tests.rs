use super::*;

// Original observations only. Never patch the running machine to force drift.
#[test]
fn floor_observer_tracks_hidden_tiles_and_terminal_slots_independently() {
    let data = vec![0u8; 0x1a21c];
    let expected = layout(&data);
    // Both endpoints are undiscovered in the fixture. A terrain change outside
    // the viewport must still be detected, independently of discovery state.
    for cell in [0, COUNT - 1] {
        let tile = CELLS + 20 * cell;
        let mut changed = data.clone();
        changed[tile] ^= 1;
        let altered = layout(&changed);
        assert!(expected.terrain != altered.terrain && expected.visibility == altered.visibility);
        assert!(expected.undiscovered != altered.undiscovered);
        changed[tile] ^= 1;
        changed[tile + 2] ^= 1;
        let altered = layout(&changed);
        assert!(expected.visibility != altered.visibility && expected.terrain == altered.terrain);
    }

    let mut changed = data.clone();
    changed[ITEMS + 6 * 64 - 1] ^= 1;
    let altered = layout(&changed);
    assert!(expected.items != altered.items && expected.placements == altered.placements);
    changed[ITEMS + 6 * 64 - 1] ^= 1;
    changed[ENTITY + 184 * 148 + 4] ^= 1;
    let altered = layout(&changed);
    assert!(expected.placements != altered.placements && expected.items == altered.items);
    changed[ENTITY + 184 * 148 + 4] ^= 1;
    changed[ENTITY + 184 * 19] = 1;
    let actor = layout(&changed);
    changed[0x7f4 + 0x240 * 19 + 4] ^= 1;
    let altered = layout(&changed);
    assert!(actor.actors != altered.actors && actor.placements == altered.placements);
    assert!(scene(&vec![0; RAM]).is_none());
}

#[test]
fn floor_observer_localizes_rng_drift_before_reconvergence() {
    let reference = [
        (1, 21, 3, 10),
        (1, 22, 3, 11),
        (1, 22, 4, 12),
        (1, 23, 3, 13),
    ];
    let mut reordered = reference;
    reordered.swap(1, 2);
    assert_eq!(first(&reference, &reordered), Some(1));
    let mut changed = reference;
    changed[2].3 ^= 1;
    assert_eq!(first(&reference, &changed), Some(2));
    assert_eq!(first(&reference, &reference[..3]), Some(3));
    assert_eq!(first(&reference, &reference), None);
}
