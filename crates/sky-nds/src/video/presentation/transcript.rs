//! Frame-local, host-side window data. No guest addresses or tile identifiers
//! are exposed, and no UI, storage or guest behavior is changed here.
#![forbid(unsafe_code)]

use crate::video::{
    compositor,
    memory::{BG, BG_EXT, Memory},
};
use crate::world::{letters, windows};
use std::ops::Range;

#[cfg(test)]
#[path = "transcript/tests.rs"]
mod tests;

const MAX_WINDOWS: usize = 20;
const WINDOW_GLYPHS: usize = 512;
const GLYPHS: usize = 2048;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    ParentMenu,
    SimpleMenu,
    AdvancedMenu,
    OptionsMenu,
    InventoryMenu,
    TeamSelection,
    ScrollBox,
    Dialogue,
    Portrait,
    Text,
    AreaName,
    Controls,
    Alert,
    AdvancedText,
    Rank,
}

impl From<windows::Kind> for Kind {
    fn from(value: windows::Kind) -> Self {
        use windows::Kind as Source;
        match value {
            Source::ParentMenu => Self::ParentMenu,
            Source::SimpleMenu => Self::SimpleMenu,
            Source::AdvancedMenu => Self::AdvancedMenu,
            Source::OptionsMenu => Self::OptionsMenu,
            Source::InventoryMenu => Self::InventoryMenu,
            Source::TeamSelection => Self::TeamSelection,
            Source::ScrollBox => Self::ScrollBox,
            Source::Dialogue => Self::Dialogue,
            Source::Portrait => Self::Portrait,
            Source::Text => Self::Text,
            Source::AreaName => Self::AreaName,
            Source::Controls => Self::Controls,
            Source::Alert => Self::Alert,
            Source::AdvancedText => Self::AdvancedText,
            Source::Rank => Self::Rank,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Focus {
    Active,
    Parent,
}

/// Row and page positions are zero-based. The first row is relative to the
/// content rectangle. The row spacing has eight fractional bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Menu {
    pub first_y: u16,
    pub step_q8: u16,
    pub selected: u16,
    pub visible: u16,
    pub capacity: u16,
    pub page: u16,
    pub total: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// Exact match to the qualified text plane before scanline composition.
    Exact,
    /// Keep the native content. No partial glyph sequence is available.
    Rejected,
    /// An explicitly non-text window, such as a portrait.
    NonText,
}

/// Do not log, serialize or persist these values. They can contain user text.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Glyph {
    pub unicode: char,
    pub color: u8,
    /// Opaque palette ARGB before blending and output brightness. Absent
    /// when a zero extended palette entry cannot be distinguished from an
    /// unassigned VRAM page.
    pub argb: Option<u32>,
    pub run: u16,
    pub advance: u8,
    pub x: i32,
    pub y: i32,
}

/// Rectangles use [x, y, width, height] in native pixels. The cursor is an
/// anchor independent of the blink phase. The three counts apply to Exact only.
pub struct Window {
    pub id: u8,
    pub engine: u8,
    pub top: bool,
    pub layer: u8,
    pub kind: Kind,
    pub box_type: i8,
    pub frame: [i32; 4],
    pub content: [i32; 4],
    pub backdrop: [i32; 4],
    pub flipped: bool,
    /// Separate the requested expression from the image selected by the guest.
    pub portrait: Option<super::PortraitRequest>,
    /// Suppress optional portrait artwork under masks or changing brightness.
    pub replaceable: bool,
    pub parent: Option<u8>,
    pub cursor: Option<(i32, i32)>,
    pub focus: Option<Focus>,
    pub menu: Option<Menu>,
    pub status: Status,
    pub lines: usize,
    pub ink: usize,
    pub decorations: usize,
    glyphs: Range<usize>,
}

fn non_text(src: &windows::Window) -> bool {
    // The small confirmation badge is a graphic in palette 1 despite the
    // generic text callback. It must not be interpreted as palette-0 text.
    src.kind == windows::Kind::Portrait || (src.kind == windows::Kind::Text && src.box_type == -9)
}

fn rank_badge(src: &windows::Window, memory: &Memory) -> bool {
    if src.parent.is_none() || src.content != [24, 144, 32, 32] || src.engine != 0 {
        return false;
    }
    let start = usize::from(src.tile) * 64;
    let mut visible = false;
    for offset in (0..32 * 32).step_by(8) {
        for index in memory.tile_row(BG[0], start + offset, true).to_le_bytes() {
            if index != 0 {
                if !(49..=63).contains(&index) {
                    return false;
                }
                visible = true;
            }
        }
    }
    visible
}

impl From<&windows::Window> for Window {
    fn from(src: &windows::Window) -> Self {
        Self {
            id: src.id,
            engine: src.engine,
            top: src.top,
            layer: src.layer,
            kind: src.kind.into(),
            box_type: src.box_type,
            frame: src.frame,
            content: src.content,
            backdrop: src.backdrop,
            flipped: src.flipped,
            portrait: None,
            replaceable: false,
            parent: src.parent,
            cursor: src.cursor,
            focus: src.focus.map(|focus| match focus {
                windows::Focus::Active => Focus::Active,
                windows::Focus::Parent => Focus::Parent,
            }),
            menu: src.menu.map(|m| Menu {
                first_y: m.first_y,
                step_q8: m.step_q8,
                selected: m.selected,
                visible: m.visible,
                capacity: m.capacity,
                page: m.page,
                total: m.total,
            }),
            status: if non_text(src) {
                Status::NonText
            } else {
                Status::Rejected
            },
            lines: 0,
            ink: 0,
            decorations: 0,
            glyphs: 0..0,
        }
    }
}

pub struct Transcript {
    records: Vec<Window>,
    glyphs: Vec<Glyph>,
    scratch: Box<[letters::Glyph]>,
    complete: [bool; 2],
    face: Box<[u16; 224 * 13]>,
    valid_face: bool,
}

impl Default for Transcript {
    fn default() -> Self {
        Self::new()
    }
}

impl Transcript {
    /// Allocate bounded buffers once when enabling the data reader.
    pub fn new() -> Self {
        Self {
            records: Vec::with_capacity(MAX_WINDOWS),
            glyphs: Vec::with_capacity(GLYPHS),
            scratch: vec![letters::Glyph::default(); WINDOW_GLYPHS].into_boxed_slice(),
            complete: [false; 2],
            face: Box::new([0; 224 * 13]),
            valid_face: false,
        }
    }

    pub fn clear(&mut self) {
        self.records.clear();
        self.glyphs.fill(Glyph::default());
        self.glyphs.clear();
        self.complete = [false; 2];
        if self.valid_face {
            self.face.fill(0);
        }
        self.valid_face = false;
    }

    /// Live French face, codes 32 to 255. One advance and twelve rows.
    /// Do not persist these pixels. The borrow expires at the next scan.
    pub fn face(&self) -> Option<&[u16]> {
        self.valid_face.then_some(self.face.as_slice())
    }

    /// Structural completeness of an engine's window list. Each window has
    /// its own independent text status, even on a complete engine.
    pub fn complete(&self, engine: u8) -> bool {
        self.complete
            .get(usize::from(engine))
            .copied()
            .unwrap_or(false)
    }

    /// Back to front within each engine. Engine 0 is A, engine 1 is B.
    pub fn windows(&self) -> &[Window] {
        &self.records
    }

    /// Accept only a live record borrowed from this reader.
    pub fn glyphs(&self, window: &Window) -> &[Glyph] {
        if window.status == Status::Exact && self.records.iter().any(|w| std::ptr::eq(w, window)) {
            &self.glyphs[window.glyphs.clone()]
        } else {
            &[]
        }
    }

    pub(super) fn sample(&mut self, ram: &[u8], io: &[u8], memory: &Memory) {
        self.collect(ram, io, memory, false);
    }

    /// The DS host only needs the guest's choice of portrait. Do not copy
    /// the font, decode text, or claim a complete transcript for this pass.
    pub(super) fn sample_portraits(&mut self, ram: &[u8], io: &[u8], memory: &Memory) {
        self.collect(ram, io, memory, true);
    }

    fn collect(&mut self, ram: &[u8], io: &[u8], memory: &Memory, portraits_only: bool) {
        self.clear();
        let data = windows::Windows::read(
            ram,
            io,
            |p| memory.half(BG[0], p),
            |p| memory.half(BG[1], p),
        );
        if data.iter().count() > MAX_WINDOWS {
            return;
        }
        let font = if portraits_only {
            None
        } else {
            self.complete = [data.complete(0), data.complete(1)];
            letters::Letters::read(ram)
        };
        if let Some(font) = &font {
            font.rows(&mut self.face);
            self.valid_face = true;
        }
        for source in data.iter() {
            if portraits_only && source.kind != windows::Kind::Portrait {
                continue;
            }
            let mut record = Window::from(source);
            if source.kind == windows::Kind::Portrait {
                record.portrait = crate::world::dialogue_faces::request(ram, source);
                let regs = &io[usize::from(source.engine) * 0x1000..];
                record.replaceable = regs.len() >= 0x6e
                    && record.portrait.is_some()
                    && io[0x304] & 1 != 0
                    && regs[1] & 0xe0 == 0
                    && (regs[0x6d] & 0xc0 == 0 || regs[0x6c] & 31 == 0)
                    && (regs[0x50] & (1 << source.layer) == 0
                        || regs[0x50] >> 6 == 0
                        || (regs[0x50] >> 6 >= 2 && regs[0x54] & 31 == 0));
            }
            if source.kind == windows::Kind::Text && source.box_type == -8 {
                if rank_badge(source, memory) {
                    record.status = Status::NonText;
                }
            } else if let Some(font) = &font
                && record.status != Status::NonText
                && eligible(source, io)
            {
                let mut children = data.iter().filter(|other| other.parent == Some(source.id));
                let child = children.next();
                if children.next().is_none() {
                    self.decode(source, child, &mut record, font, io, memory);
                }
            }
            self.records.push(record);
        }
    }

    fn decode(
        &mut self,
        src: &windows::Window,
        child: Option<&windows::Window>,
        record: &mut Window,
        font: &letters::Letters<'_>,
        io: &[u8],
        memory: &Memory,
    ) {
        let engine = usize::from(src.engine);
        let [left, top, width, _] = src.content;
        let mut cached = usize::MAX;
        let mut pixels = 0u64;
        // Windows already attested every owned 8-bpp text cell, including
        // palette zero, frame separation on B and ownership of embedded panels.
        // Never consult the old contents underneath a child.
        let pixel = |x: i32, y: i32| {
            let dx = (x - left) as usize;
            let dy = (y - top) as usize;
            let offset = usize::from(src.tile) * 64
                + (dy & !7) * width as usize
                + (dx / 8) * 64
                + (dy & 7) * 8;
            if offset != cached {
                cached = offset;
                let hidden = child.is_some_and(|c| {
                    let [a, b, w, h] = c.content;
                    (a..a + w).contains(&x) && (b..b + h).contains(&y)
                });
                pixels = if hidden {
                    0
                } else {
                    memory.tile_row(BG[engine], offset, true)
                };
            }
            (pixels >> ((dx & 7) * 8)) as u8
        };
        let Some(report) = font.decode(src.content, pixel, &mut self.scratch) else {
            return;
        };
        let decoded = &mut self.scratch[..report.count];
        let first = self.glyphs.len();
        if report.count <= GLYPHS - first {
            let extended = io[engine * 0x1000 + 3] & 0x40 != 0;
            for g in decoded.iter() {
                let Some(unicode) = g.character() else {
                    self.glyphs[first..].fill(Glyph::default());
                    self.glyphs.truncate(first);
                    decoded.fill(letters::Glyph::default());
                    return;
                };
                self.glyphs.push(Glyph {
                    unicode,
                    color: g.color,
                    argb: palette(memory, engine, src.layer, extended, g.color),
                    run: g.run,
                    advance: g.advance,
                    x: g.x,
                    y: g.y,
                });
            }
            record.status = Status::Exact;
            record.ink = report.ink;
            record.lines = report.lines;
            record.decorations = report.decorations;
            record.glyphs = first..self.glyphs.len();
        }
        decoded.fill(letters::Glyph::default());
    }
}

fn eligible(src: &windows::Window, io: &[u8]) -> bool {
    let engine = usize::from(src.engine);
    let at = engine * 0x1000;
    let Some(regs) = io.get(at..at + 0x6e) else {
        return false;
    };
    let master = u16::from_le_bytes([regs[0x6c], regs[0x6d]]);
    if io[0x304] & 1 == 0
        || src.flipped
        || src.layer != 1 - src.engine
        || regs[1] & 0xe0 != 0
        || (matches!(master >> 14, 1 | 2) && master & 31 >= 16)
    {
        return false;
    }
    // A fully obscuring blend must not expose still-resident contents.
    if regs[0x50] & (1 << src.layer) == 0 {
        return true;
    }
    match regs[0x50] >> 6 {
        1 => regs[0x52] & 31 != 0,
        2 | 3 => regs[0x54] & 31 < 16,
        _ => true,
    }
}

fn palette(memory: &Memory, engine: usize, layer: u8, extended: bool, color: u8) -> Option<u32> {
    let index = usize::from(color);
    let value = if extended {
        // A1 and B0 both have the alternative slot bit clear. A nonzero
        // neighbor in this same 16 KiB page can attest a black entry.
        let base = usize::from(layer) * 8192;
        let read = |n: usize| memory.half(BG_EXT[engine], base + n * 2);
        let value = read(index);
        if value == 0 && read(19) == 0 && read(23) == 0 {
            return None;
        }
        value
    } else {
        memory.color(engine, false, index)
    };
    Some(compositor::output(value, 0))
}
