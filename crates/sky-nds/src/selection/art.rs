//! Borrow only the same verified cartridge as the session. Keep the menu
//! backgrounds and two small sleeping poses, never a game frame.
mod map;
mod rest;
mod room;

use crate::summary::{Rest, Summary};
use crate::{machine::Machine, world::letters::Letters};

pub(super) type Font = [u16; 224 * 13];

pub(super) fn font(machine: &Machine) -> Option<Box<Font>> {
    let letters = Letters::from_file(machine.menu_file(b"FONT", b"kanji_rd.dat")?)?;
    let mut font = Box::new([0; 224 * 13]);
    letters.rows(&mut font);
    Some(font)
}

pub(super) struct Image {
    pub width: usize,
    pub pixels: Vec<u32>,
}

impl Image {
    fn put(&mut self, x: i32, y: i32, pixel: u32) {
        if x >= 0
            && y >= 0
            && (x as usize) < self.width
            && let Some(p) = self.pixels.get_mut(y as usize * self.width + x as usize)
        {
            *p = pixel;
        }
    }
}

fn half(data: &[u8], at: usize) -> Option<usize> {
    Some(usize::from(u16::from_le_bytes(
        *data.get(at..)?.first_chunk()?,
    )))
}

fn word(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(*data.get(at..)?.first_chunk()?) as usize)
}

fn color(data: &[u8]) -> u32 {
    let channel = |x: u8| (x & 248) | (x >> 5);
    u32::from_be_bytes([255, channel(data[0]), channel(data[1]), channel(data[2])])
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scene {
    map: Option<u16>,
    rest: Option<Rest>,
    team: [Option<u16>; 2],
}

pub(super) struct Art {
    pub font: Option<Box<Font>>,
    pub extra: Option<Box<dyn super::PartyArt>>,
    pub day: Option<Image>,
    pub night: Option<Image>,
    pub beach: Option<Image>,
    scene: Option<Scene>,
    pub sleeping: Option<rest::Sleep>,
    pub revision: u64,
}

impl Art {
    pub fn load(machine: &Machine) -> Self {
        Self {
            font: font(machine),
            extra: None,
            day: map::read(machine, 4),
            night: map::read(machine, 200),
            beach: map::read(machine, 11),
            scene: None,
            sleeping: None,
            revision: 0,
        }
    }

    pub fn refresh(&mut self) -> bool {
        if self.extra.as_mut().is_some_and(|p| p.refresh()) {
            self.scene = None;
            self.sleeping = None;
            return true;
        }
        false
    }

    pub fn select(&mut self, machine: &Machine, summary: Option<&Summary>) {
        let next = summary.map(|s| Scene {
            map: s.map,
            rest: s.rest,
            team: crate::summary::members(machine, s).map(|m| m.map(|v| v.kind)),
        });
        if self.scene == next {
            return;
        }
        self.scene = next;
        self.revision = self.revision.wrapping_add(1).max(1);
        self.sleeping = None;
        let Some(scene) = next else { return };
        self.sleeping = rest::Sleep::new(
            machine,
            scene.rest,
            scene.map,
            scene.team,
            self.extra.as_deref(),
        );
    }
}
