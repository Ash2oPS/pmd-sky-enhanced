//! Live team values only when the native dungeon HUD publishes matching numbers.
use super::{CAMERA, CELLS, Dungeon, ENTITIES, ENTITY_SIZE, Scene, cell, half, point, word};

const TABLE: usize = 0x12b28;
const INFO: usize = 0x7f4;
const STRIDE: usize = 0x240;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Member {
    /// Apparent species. Do not follow this to hidden identities or private names.
    pub kind: u16,
    pub leader: bool,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Party {
    pub floor: u16,
    pub members: [Option<Member>; 4],
}

impl Dungeon<'_> {
    /// Require one live leader, a consistent team order and an active numeric HUD.
    /// No guest pointers, names, world positions or inactive slots leave this reader.
    pub(crate) fn party(&self) -> Option<Party> {
        self.scene.team(false)
    }

    /// Only usable after independent validation of the current B rows.
    /// The upload phase may follow a single point of passive healing.
    pub(crate) fn panel_party(&self) -> Option<Party> {
        self.scene.team(true)
    }

    /// During a page switch the numeric cache is temporarily empty.
    /// The display may still contain the previous live set of glyphs.
    pub(crate) fn changing_member(&self) -> bool {
        (self.scene.targeting() || self.scene.partner_dialogue()) && self.scene.team(true).is_some()
    }
}

impl Scene<'_> {
    // When viewing another member's moves, the onscreen numbers follow
    // that member. The leader flag and the team order remain independent.
    pub(super) fn team(&self, allow_switch: bool) -> Option<Party> {
        let data = self.data;
        let base = self.address;
        let switching = allow_switch
            && (self.targeting() || self.partner_dialogue())
            && data[CAMERA + 0x3c..CAMERA + 0x44] == [0xff; 8];
        let floor = if switching {
            u16::from(data[0x749])
        } else {
            half(data, CAMERA + 0x3c)
        };
        if floor == 0 || floor != u16::from(data[0x749]) || data[CAMERA + 0x31] != 0 {
            return None;
        }
        let mut members = [None; 4];
        let mut leader_seen = false;
        let mut focus_seen = false;
        for (slot, member) in members.iter_mut().enumerate() {
            let at = ENTITIES + slot * ENTITY_SIZE;
            match word(data, at) {
                0 => continue,
                1 => {}
                _ => return None,
            }
            let pointer = base + at as u32;
            let info = INFO + STRIDE * slot;
            if word(data, TABLE + 4 * slot) != pointer
                || word(data, at + 0xb4) != base + info as u32
            {
                return None;
            }
            match data[info + 6] {
                1 => continue,
                0 => {}
                _ => return None,
            }
            let n = cell(point(data, at + 4))?;
            if word(data, CELLS + 20 * n + 12) != pointer
                || !(0..20)
                    .map(|i| word(data, TABLE + 0x50 + 4 * i))
                    .take_while(|&p| p != 0)
                    .any(|p| p == pointer)
            {
                return None;
            }

            let index = usize::from(half(data, info + 0xc));
            let kind = half(data, info + 4);
            let level = data[info + 0xa];
            let hp = half(data, info + 0x10);
            let stat = half(data, info + 0x12) as i16;
            let boost = half(data, info + 0x16) as i16;
            let max_hp = u16::try_from(i32::from(stat) + i32::from(boost)).ok()?;
            if index != slot
                || data[info + 7] > 1
                || !(1..2048).contains(&kind)
                || !(1..=100).contains(&level)
                || !(1..=999).contains(&max_hp)
                || !(1..=max_hp).contains(&hp)
                || stat <= 0
            {
                return None;
            }
            let leader = data[info + 7] != 0;
            if leader && leader_seen {
                return None;
            }
            leader_seen |= leader;
            if word(data, CAMERA + 16) == pointer {
                if data[CAMERA + 0x2f] != u8::from(leader)
                    || (!switching
                        && (half(data, CAMERA + 0x3e) != u16::from(level)
                            || (half(data, CAMERA + 0x40) != hp
                                && !(allow_switch
                                    && leader
                                    && data[CAMERA + 0x20] == 3
                                    && data[CAMERA + 0x35] == 0
                                    && hp > 1
                                    && half(data, CAMERA + 0x40) == hp - 1))
                            || half(data, CAMERA + 0x42) != max_hp))
                {
                    return None;
                }
                focus_seen = true;
            }
            *member = Some(Member {
                kind,
                leader,
                level,
                hp,
                max_hp,
            });
        }
        (leader_seen && focus_seen).then_some(Party { floor, members })
    }
}
