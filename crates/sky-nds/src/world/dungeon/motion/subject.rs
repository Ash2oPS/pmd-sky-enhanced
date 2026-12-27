//! Bind an accepted native body to *both* its default and active sprite
//! files. Attacks temporarily select a second file for the same species.
use super::{
    COUNT, Candidate, Dungeon, ENTITIES, ENTITY_SIZE, Fragment, MONSTER_SIZE, MONSTERS, Pose,
    SPECIES, SPECIES_BYTES, SPECIES_COUNT, WAN, half, heap, word,
};

pub(super) struct Subject<'a> {
    pub actor: Candidate<'a>,
    pub header: &'a [u8],
    pub animation: u8,
    pub direction: u8,
    pub pictures: u16,
    frames: usize,
    pub member: Option<u8>,
    pub leader: bool,
    pub size: u8,
}

impl<'a> Subject<'a> {
    pub(super) fn first_part<'r>(&self, ram: &'r [u8], index: usize) -> Option<Pose<'r>> {
        if index >= self.frames {
            return None;
        }
        self.actor.first_part(ram, index)
    }

    pub(super) fn read(map: &'a Dungeon<'_>, body: Fragment) -> Option<Self> {
        Self::at_priority(map, body, 0xc00, None)
    }

    pub(super) fn menu(map: &'a Dungeon<'_>, body: Fragment, camera: (i32, i32)) -> Option<Self> {
        Self::at_priority(map, body, 0x800, Some(camera))
    }

    fn at_priority(
        map: &'a Dungeon<'_>,
        body: Fragment,
        priority: u16,
        camera: Option<(i32, i32)>,
    ) -> Option<Self> {
        let data = map.scene.data;
        let generation = (body.identity >> 46) as u16;
        let mut slots = (0..COUNT).filter(|i| {
            let at = ENTITIES + i * ENTITY_SIZE;
            word(data, at) == 1 && half(data, at + 0x26) == generation
        });
        let i = slots.next()?;
        if slots.next().is_some() || body.identity >> 62 != 2 {
            return None;
        }
        let actor = match camera {
            Some(origin) => map.animation_at(i, origin)?,
            None => map.animation(i)?,
        };
        let c = actor.control;
        let m = MONSTERS + i * MONSTER_SIZE;
        let e = ENTITIES + i * ENTITY_SIZE;
        let raw = actor.actor.kind;
        let team = data[m + 6] == 0;
        let leader = data[m + 7] == 1;
        let member = team.then_some(i as u8);
        let animation = data[e + 0xae + usize::from(map.scene.held_actor(e))];
        let direction = actor.actor.direction;
        let attack = matches!(animation, 1 | 2 | 4);
        let size = data[m + 0x220];
        if !(1..SPECIES_COUNT).contains(&usize::from(raw))
            || raw == 600
            || half(data, m + 2) != raw
            || size > 1
            || data[m + 7] > 1
            || (team && (i >= 4 || usize::from(half(data, m + 12)) != i))
            || (!team && leader)
            || data[e + 0x28] != u8::from(attack)
            || (half(data, e + 0xa8) != half(c, 0x70)) != attack
            || data[e + 0xaf] != animation
            || data[e + 0xb1] != direction
            || u16::from(animation) != half(c, 0x76)
            || word(c, 0x68) != 0
            || half(c, 0x1a) != priority
        {
            return None;
        }

        let ram = map.ram;
        let md = heap(
            ram,
            word(ram, SPECIES).checked_sub(8)?,
            8 + SPECIES_BYTES * SPECIES_COUNT,
        )?;
        if !md.starts_with(b"MD\0\0") || word(md, 4) as usize != SPECIES_COUNT {
            return None;
        }
        let entry = &md[8 + usize::from(raw) * SPECIES_BYTES..];
        if entry[0x2e] != size {
            return None;
        }
        let sprites = heap(ram, word(ram, WAN), 56 * 96)?.as_chunks::<56>().0;
        let home = sprites.get(usize::from(half(data, e + 0xa8)))?;
        let active = sprites.get(usize::from(half(c, 0x70)))?;
        for (resource, group) in [(home, 0), (active, u16::from(attack))] {
            if resource[0x21] != 2
                || half(resource, 0x22) != group
                || half(resource, 0x24) != half(entry, 0x10)
                || half(resource, 0x2c) as i16 <= 0
            {
                return None;
            }
        }
        let asset = heap(ram, word(active, 0x30), 10)?;
        let header = heap(ram, word(asset, 0), 14)?;
        let image = heap(ram, word(asset, 4), 16)?;
        let pictures = half(image, 14);
        // In the supported layout the frame pointers end exactly at the
        // attachment table. Never follow a step index into that table.
        let table = word(c, 0x54);
        let span = word(c, 0x50).checked_sub(table)? as usize;
        if !(4..=4096).contains(&span) || !span.is_multiple_of(4) {
            return None;
        }
        heap(ram, table, span)?;
        if half(asset, 8) != 1
            || word(header, 0) != word(c, 0x54)
            || word(header, 4) != word(c, 0x50)
            || half(header, 12) != half(c, 0x30)
            || word(image, 0) != word(c, 0x58)
            || word(image, 4) != word(c, 0x5c)
            || half(image, 10) != 0
            || pictures == 0
        {
            return None;
        }
        Some(Self {
            actor,
            header,
            animation,
            direction,
            pictures,
            frames: span / 4,
            member,
            leader,
            size,
        })
    }
}
