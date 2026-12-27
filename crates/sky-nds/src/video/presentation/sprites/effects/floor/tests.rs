use super::*;

fn item() -> Fragment {
    Fragment {
        identity: 1 << 62,
        attributes: [0x2048, 0x41d0, 0x0d12],
        x: -48,
        y: 72,
    }
}

#[test]
fn the_complete_allocation_palette_and_item_record_are_bound() {
    let mut memory = Memory::new();
    memory.assign(1, 0x82);
    memory.assign(6, 0x85);
    let graphics = 0x0640_0000 + 0x112 * 128;
    let c = item().attributes[2];
    let record = [1, 0, 2, 0, 3, 0];
    let original = signature(&memory, c, record);
    for address in [graphics, graphics + 255] {
        memory.store(true, address, 1);
        assert_ne!(original, signature(&memory, c, record));
        memory.store(true, address, 0);
    }
    // Even an unused changed color cancels a prior binding.
    memory.assign(6, 0x80);
    memory.store(true, 0x0689_4000 + 511, 1);
    memory.assign(6, 0x85);
    assert_ne!(original, signature(&memory, c, record));
    memory.assign(6, 0x80);
    memory.store(true, 0x0689_4000 + 511, 0);
    memory.assign(6, 0x85);
    assert_eq!(original, signature(&memory, c, record));
    for n in 0..6 {
        let mut changed = record;
        changed[n] ^= 1;
        assert_ne!(original, signature(&memory, c, changed));
    }
}

#[test]
fn a_new_floor_or_rewind_needs_a_new_real_submission() {
    let key = Some((41, 0x020a_0000));
    for (next, step) in [
        (None, 21),
        (Some((42, 0x020a_0000)), 21),
        (Some((41, 0x020b_0000)), 21),
        (key, 20),
        (key, 19),
    ] {
        let mut history = ItemWitnesses::default();
        history.advance(key, 10);
        history.slots[0] = Some(Witness {
            id: 1,
            signature: [0; 32],
            placed: None,
        });
        // A missing sample does not move the item. Current evidence must
        // still validate before any use of this static resource binding.
        history.advance(key, 20);
        assert!(!history.empty());
        history.advance(next, step);
        assert!(history.empty());
    }
}

#[test]
fn command_aliases_include_wrapped_positions_and_overlapping_tile_spans() {
    let p = item();
    assert!(clear_of_commands(&[[20, 18, 0x0c02]], p));
    assert!(!clear_of_commands(&[p.attributes], p));
    assert!(!clear_of_commands(&[[0x2048, 0x41d1, 0x0c08]], p));
    assert!(!clear_of_commands(&[[0x2000, 0x4000, 0x0d11]], p));
    assert!(clear_of_commands(&[[0x2000, 0x4000, 0x0d10]], p));
    assert!(!clear_of_commands(&[[0xc000, 0, 0]], p));
    assert!(!clear_of_commands(&[[0x0c00, 0, 0]], p));
}

#[test]
fn grid_must_be_transparent_across_the_whole_item_including_a_wrap() {
    let mut memory = Memory::new();
    memory.assign(0, 0x81);
    let p = item();
    let mut io = [0; 0x54];
    io[12..14].copy_from_slice(&0x4802u16.to_le_bytes());
    io[24..26].copy_from_slice(&45u16.to_le_bytes());
    io[26..28].copy_from_slice(&180u16.to_le_bytes());
    assert!(blank_grid(&memory, &io, p));
    let map = 0x0600_0000 + 8 * 2048;
    for offset in [0, 2048 + 31 * 64 + 62, 2 + 64] {
        memory.store(true, map + offset, 1);
        assert!(!blank_grid(&memory, &io, p));
        memory.store(true, map + offset, 0);
    }
    memory.store(true, 0x0600_001f, 1);
    assert!(!blank_grid(&memory, &io, p));
}
