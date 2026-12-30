//! Town entry is identified by the playable ground, not the last painted
//! backdrop. Scripted sequences can visit several backgrounds without input.
use super::{Machine, Serializer};
use crate::boot::{MAIN, half, word};
use sky_saves::SaveImage;

fn block(bytes: &[u8], ptr: usize, size: usize) -> Option<&[u8]> {
    let address = word(bytes, ptr);
    if !address.is_multiple_of(4) || !(0x0209_0000..0x023f_c000).contains(&address) {
        return None;
    }
    bytes.get((address - MAIN) as usize..)?.get(..size)
}

fn idle(routine: &[u8]) -> bool {
    half(routine, 12) == u16::MAX && half(routine, 14) == 0 && half(routine, 124) == u16::MAX
}

pub(super) fn arrival(machine: &Machine) -> Option<(u16, u16)> {
    let ram = &machine.hw.mem.bytes;
    if word(ram, 0xafad4) != 13 || word(ram, 0x4b630) != 0x022a_b9ec {
        return None;
    }
    let script = &ram[0x2ab9ec..];
    let id = half(script, 48);
    let place = half(script, 54);
    if !(1..=470).contains(&id)
        || !(187..=309).contains(&place)
        || !matches!(half(script, 134), 1..=599 | 601..=1154)
    {
        return None;
    }
    let map = block(ram, 0x325800, 0x250)?;
    let main = block(ram, 0x325834, 236)?;
    let actors = block(ram, 0x32583c, 592)?;
    if half(map, 0) != 1
        || half(map, 0x1be) != id
        || !idle(main)
        || actors[4] != 1
        || half(actors, 0) != 0
        || half(actors, 2) == u16::MAX
        || !idle(&actors[0x38..])
    {
        return None;
    }
    Some((id, place))
}

pub(super) fn serialize(mut writer: Serializer) -> Option<SaveImage> {
    if writer.call(0x0204_92a0, &[1])? != 0 {
        return None;
    }
    writer.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_scripts_must_release_control_on_the_real_destination() {
        let mut m = crate::machine::tests::system(&[0xef06_0000], &[0xef06_0000], false);
        const SCENE: usize = 0x140000;
        const SCRIPT: usize = 0x2ab9ec;
        const MAIN_SCRIPT: usize = 0x141000;
        const ACTOR: usize = 0x142000;
        let mem = &mut m.hw.mem;
        mem.store::<4>(0xafad4, 13);
        mem.store::<4>(0x4b630, MAIN + SCRIPT as u32);
        mem.store::<4>(0x325800, MAIN + SCENE as u32);
        mem.store::<4>(0x325834, MAIN + MAIN_SCRIPT as u32);
        mem.store::<4>(0x32583c, MAIN + ACTOR as u32);
        mem.store::<2>(SCENE, 1);
        mem.store::<2>(SCENE + 0x1be, 203);
        mem.store::<2>(SCRIPT + 48, 203);
        // The last backdrop is stale for the first playable entry.
        mem.store::<2>(SCRIPT + 52, 204);
        mem.store::<2>(SCRIPT + 54, 280);
        mem.store::<2>(SCRIPT + 134, 20);
        mem.store::<2>(ACTOR + 2, 1);
        mem.store::<1>(ACTOR + 4, 1);
        for at in [MAIN_SCRIPT, ACTOR + 0x38] {
            for field in [12, 124] {
                mem.store::<2>(at + field, 0xffff)
            }
        }
        assert_eq!(arrival(&m), Some((203, 280)));
        for at in [
            MAIN_SCRIPT + 12,
            MAIN_SCRIPT + 124,
            ACTOR + 0x38 + 12,
            ACTOR + 0x38 + 124,
        ] {
            m.hw.mem.store::<2>(at, 1);
            assert!(arrival(&m).is_none());
            m.hw.mem.store::<2>(at, 0xffff);
        }
        for (addr, changed) in [
            (0xafad4, 14),
            (0x32583c, 0xdead_beef),
            (0x325834, 0),
            (0x325800, 0),
        ] {
            let old = word(&m.hw.mem.bytes, addr);
            m.hw.mem.store::<4>(addr, changed);
            assert!(arrival(&m).is_none());
            m.hw.mem.store::<4>(addr, old)
        }
        m.hw.mem.store::<2>(SCENE + 0x1be, 204);
        assert!(arrival(&m).is_none());
    }
}
