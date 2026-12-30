//! A floor is saved by the EU dungeon writer. Its private work area is
//! discarded after serialization. The live adventure never enters Rest.
#![forbid(unsafe_code)]

use super::Serializer;
use crate::{
    boot::{MAIN, half, word},
    machine::{Machine, shortcuts},
    summary::{Member, SaveDetails, live_party},
};
use sky_saves::SaveImage;

#[cfg(test)]
pub(in crate::machine) mod tests;

const SCENE: usize = 0x354138;
const PLACE: usize = 0x748;
const CAMERA: usize = 0x1a21c;
const TABLE: usize = 0x12b28;
const ENTITY: usize = 0x12dcc;
const INFO: usize = 0x7f4;
const BUFFER: u32 = 0x0237_dc00;
const LENGTH: u32 = 0x5800;
const WRITER: u32 = 0x0238_3420;
const PACK_FLOOR: u32 = 0x0238_3868;
const SET_LOCATION: u32 = 0x0204_fd74;
const STAGE_QUICKSAVE: u32 = 0x0238_35cc;
const WRITE_CONTROL: u32 = 0x0204_90e0;
const WRITE_QUICKSAVE: u32 = 0x0204_9564;
const WRITE_BASE: u32 = 0x0204_92a0;

struct Scene<'a> {
    address: u32,
    data: &'a [u8],
}

impl<'a> Scene<'a> {
    fn read(machine: &'a Machine) -> Option<Self> {
        let ram = &machine.hw.mem.bytes;
        if machine.failed.is_some() || word(ram, 0xafad4) != 14 {
            return None;
        }
        let address = word(ram, SCENE);
        if address < 0x0209_0000 || !address.is_multiple_of(4) || word(ram, SCENE + 4) != address {
            return None;
        }
        let start = (address - MAIN) as usize;
        let data = ram.get(..0x2dcb80)?.get(start..)?.get(..0x2ca0c)?;
        if !(1..=228).contains(&data[PLACE])
            || !(1..=99).contains(&data[PLACE + 1])
            || half(data, 0x780) >= 24
        {
            return None;
        }
        Some(Self { address, data })
    }

    fn member(&self, slot: usize) -> Option<Member> {
        let d = self.data;
        let entity = ENTITY + slot * 184;
        let info = INFO + slot * 0x240;
        let ptr = self.address + entity as u32;
        let x = usize::from(half(d, entity + 4));
        let y = usize::from(half(d, entity + 6));
        let kind = half(d, info + 4);
        let level = d[info + 10];
        if word(d, entity) != 1
            || half(d, entity + 0x26) == 0
            || word(d, TABLE + 4 * slot) != ptr
            || word(d, entity + 0xb4) != self.address + info as u32
            || x >= 56
            || y >= 32
            || word(d, 0x40e0 + (y * 56 + x) * 20 + 12) != ptr
            || d[info + 6] != 0
            || d[info + 7] > 1
            || usize::from(half(d, info + 12)) != slot
            || !(1..=999).contains(&half(d, info + 16))
            || !(1..=100).contains(&level)
            || !matches!(kind, 1..=599 | 601..=1154)
        {
            return None;
        }
        Some(Member {
            kind,
            level,
            name: None,
        })
    }

    fn leader(&self) -> Option<usize> {
        let mut leaders = (0..4).filter(|&n| {
            self.data[INFO + 0x240 * n + 7] == 1 && word(self.data, ENTITY + n * 184) == 1
        });
        let index = leaders.next()?;
        (leaders.next().is_none() && self.member(index).is_some()).then_some(index)
    }
}

/// Keep the floor identity during a prompt, a menu and an enemy's action.
pub(super) fn floor(machine: &Machine) -> Option<(u8, u8)> {
    let scene = Scene::read(machine)?;
    Some((scene.data[PLACE], scene.data[PLACE + 1]))
}

/// Interruption closes the floor before it writes the first cartridge page.
/// Preserve the displayed team while the confirmed request still owns it.
pub(super) fn interrupting(machine: &Machine) -> bool {
    Scene::read(machine)
        .is_some_and(|s| s.data[7] == 1 && (matches!(s.data[6], 1 | 2) || s.data[8] == 1))
}

/// Both turn modes share the native input opportunity. Do not wait for
/// digits in the HUD or an animation in the host presentation layer.
pub(in crate::machine) fn ready(machine: &Machine) -> bool {
    let Some(scene) = Scene::read(machine) else {
        return false;
    };
    let Some(index) = scene.leader() else {
        return false;
    };
    let ptr = scene.address + (ENTITY + 184 * index) as u32;
    let d = scene.data;
    d[6..9] == [0; 3]
        && word(d, 0xc4) == ptr
        && word(d, CAMERA + 16) == ptr
        && d[CAMERA + 0x20] == 3
        && d[CAMERA + 0x2d] == 0
        && d[CAMERA + 0x35] == 0
        && half(d, INFO + 0x240 * index + 0x4a) == 0
        && machine.save_idle()
        && shortcuts::foreground(&machine.hw.mem.bytes).is_some()
}

pub(super) fn details(machine: &Machine) -> Option<SaveDetails> {
    let scene = Scene::read(machine)?;
    scene.leader()?;
    let dungeon = scene.data[PLACE];
    let number = i16::from(scene.data[PLACE + 1]);
    // The EU restriction table contains each dungeon's floor-label direction.
    let cart = &machine.hw.cart;
    let arm9 = cart.bytes.get(cart.arm9.source.clone())?;
    let up = arm9.get(0xa11e8 + 12 * usize::from(dungeon))? & 1 != 0;
    // The persistent roster can predate a level-up or include a member
    // who is no longer present. Only borrow a name for a matching identity.
    let mut party = [1, 0, 2, 3].map(|n| scene.member(n));
    for (present, registered) in party.iter_mut().zip(live_party(machine)) {
        if let (Some(member), Some(record)) = (present, registered)
            && member.kind == record.kind
        {
            member.name = record.name;
        }
    }
    Some(SaveDetails {
        party,
        dungeon: Some(dungeon),
        floor: Some(if up { number } else { -number }),
        effects: machine
            .hw
            .families
            .as_ref()
            .and_then(|game| game.effects(&machine.hw.mem)),
        ..Default::default()
    })
}

/// Resolve the exact floor and private inputs while the player owns the scene.
pub(super) fn prepare(machine: &Machine) -> Option<(Serializer, SaveDetails)> {
    if !ready(machine) {
        return None;
    }
    let details = details(machine)?;
    let cart = &machine.hw.cart;
    let overlay = cart.overlays.get(30)?;
    if overlay.id != 30
        || overlay.target != (WRITER..WRITER + 0x38a0)
        || overlay.bss_end != overlay.target.end
    {
        return None;
    }
    let mut writer = Serializer::new(machine);
    // The transfer overlay normally replaces a graphics workspace after
    // leaving the floor. Bind the verified module only on the private bus.
    writer.write(WRITER, cart.bytes.get(overlay.source.clone())?)?;
    writer.write(BUFFER, &[0; LENGTH as usize])?;
    Some((writer, details))
}

/// The slow preparation of the native file needs no live machine or inputs.
pub(super) fn serialize(mut writer: Serializer, details: &SaveDetails) -> Option<SaveImage> {
    let place = [
        details.dungeon?,
        u8::try_from(details.floor?.unsigned_abs()).ok()?,
    ];
    let address = writer.word(MAIN + SCENE as u32)?;
    let location = address.checked_add(PLACE as u32)?;
    if writer.word(location)? as u16 != u16::from_le_bytes(place) {
        return None;
    }
    writer.call(PACK_FLOOR, &[BUFFER, LENGTH])?;
    writer.call(SET_LOCATION, &[location])?;
    writer.call(STAGE_QUICKSAVE, &[BUFFER, LENGTH, 0])?;
    // The cartridge supplies all fields, both normal records, the final
    // control page and each checksum. Every write ends in a private image.
    for (pc, args) in [
        (WRITE_CONTROL, &[0x000f_1209][..]),
        (WRITE_QUICKSAVE, &[BUFFER, LENGTH]),
        (WRITE_BASE, &[2]),
        (WRITE_CONTROL, &[0x000f_1207]),
    ] {
        if writer.call(pc, args)? != 0 {
            return None;
        }
    }
    let image = writer.finish()?;
    let bytes = image.raw();
    if word(bytes, 0x2c) != 2
        || word(bytes, 0x1ea28) != 0x000f_1207
        || bytes[0x1ea2c..0x1ea2e] != place
        || bytes[0x1900c..0x1900e] != place
        || word(bytes, 0x1e7fc) != 0x2106_1522
    {
        return None;
    }
    Some(image)
}

#[cfg(test)]
pub(super) fn capture(machine: &Machine) -> Option<(SaveImage, SaveDetails)> {
    let (writer, details) = prepare(machine)?;
    Some((serialize(writer, &details)?, details))
}
