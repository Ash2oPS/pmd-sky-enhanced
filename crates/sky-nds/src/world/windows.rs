//! C2SP window metadata at one frame boundary (EXP-0038).
//! No addresses, strings, graphics, or guest references leave the reader.
#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "windows/tests.rs"]
mod tests;

const TABLE: usize = 0x002a_921c;
const STRIDE: usize = 0xe0;
const LIMIT: usize = 20;
const GROUP: usize = 0x000a_fad4;
const BG1_MAP: usize = 0xd800;
const BG0_MAP: usize = 0xd000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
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

impl Kind {
    fn identify(update: u32, group: u32, content: [i32; 4]) -> Option<Self> {
        Some(match update {
            0x0202_aef0 => Self::ParentMenu,
            0x0202_b8bc => Self::SimpleMenu,
            0x0202_c058 => Self::AdvancedMenu,
            0x0202_d90c => Self::OptionsMenu,
            0x0202_e9fc => Self::ScrollBox,
            0x0202_f77c => Self::Dialogue,
            0x0202_fa00 => Self::Portrait,
            0x0202_fd50 => Self::Text,
            0x0203_0080 => Self::AreaName,
            0x0203_0204 => Self::Controls,
            0x0203_0568 => Self::Alert,
            0x0203_0ddc => Self::AdvancedText,
            0x0203_1530 => Self::TeamSelection,
            // Overlay addresses may have unrelated meanings outside this scene.
            0x022b_d7b4 if group == 13 && content == [16, 16, 144, 136] => Self::InventoryMenu,
            0x022f_f944 if group == 13 && content == [16, 136, 224, 40] => Self::Rank,
            _ => return None,
        })
    }

    fn is_menu(self) -> bool {
        matches!(
            self,
            Self::ParentMenu
                | Self::SimpleMenu
                | Self::AdvancedMenu
                | Self::OptionsMenu
                | Self::InventoryMenu
                | Self::TeamSelection
        )
    }
}

/// Indices are zero-based. The first row is relative to the content top.
/// The selected row is page-local. Vertical stride has eight fractional bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Menu {
    pub first_y: u16,
    pub step_q8: u16,
    pub selected: u16,
    pub visible: u16,
    pub capacity: u16,
    pub page: u16,
    pub total: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Focus {
    /// The list owns the observed selection marker, independent of input latches.
    Active,
    /// A background list keeps its selection while a foreground list is active.
    Parent,
}

/// Rectangles are [left, top, width, height] in guest pixels. The cursor is
/// an anchor, independent of the sprite's current blink phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Window {
    pub id: u8,
    pub engine: u8,
    pub top: bool,
    pub layer: u8,
    pub kind: Kind,
    pub box_type: i8,
    pub frame: [i32; 4],
    pub content: [i32; 4],
    pub backdrop: [i32; 4],
    pub tile: u16,
    pub flipped: bool,
    /// Owning slot for an embedded text panel. Distinct from menu focus.
    pub parent: Option<u8>,
    pub cursor: Option<(i32, i32)>,
    pub focus: Option<Focus>,
    /// Also absent for the moves panel: its context counts pages, not rows.
    pub menu: Option<Menu>,
    depth: u16,
}

pub(crate) struct Windows {
    records: [Window; LIMIT],
    len: usize,
    complete: [bool; 2],
}

impl Windows {
    /// Each callback reads an aligned little-endian halfword at a BG byte offset.
    /// All inputs must refer to the same instant, before either CPU runs again.
    pub fn read(
        ram: &[u8],
        io: &[u8],
        mut a: impl FnMut(usize) -> u16,
        mut b: impl FnMut(usize) -> u16,
    ) -> Self {
        let mut out = Self {
            records: [Window::EMPTY; LIMIT],
            len: 0,
            complete: [false; 2],
        };
        let Some(table) = ram.get(TABLE..TABLE + STRIDE * LIMIT) else {
            return out;
        };
        if io.len() < 0x1018 {
            return out;
        }
        out.complete = [true; 2];
        let power = half(io, 0x304);
        for (id, slot) in table.as_chunks::<STRIDE>().0.iter().enumerate() {
            // Destroyed slots retain most of their fields.
            if slot[0xb6] == 0 {
                continue;
            }
            let engine = usize::from(slot[8]);
            if engine > 1 {
                out.complete = [false; 2];
                out.len = 0;
                return out;
            }
            if !out.complete[engine] {
                continue;
            }
            if slot[0xb6] != 2
                || !ready(io, engine, power)
                || (slot[9] as i8 == -9 && word(io, 0) & (1 << 30) == 0)
            {
                out.complete[engine] = false;
                continue;
            }
            if let Some(record) = Window::parse(id as u8, slot, ram, power) {
                out.records[out.len] = record;
                out.len += 1;
            } else {
                out.complete[engine] = false;
            }
        }
        let records = &mut out.records[..out.len];
        records.sort_unstable_by_key(|w| (w.engine, std::cmp::Reverse(w.depth)));
        let split = records.partition_point(|w| w.engine == 0);
        out.complete[0] = out.complete[0] && validate(&mut records[..split], &mut a);
        out.complete[1] = out.complete[1] && validate(&mut records[split..], &mut b);
        out
    }

    /// Back to front within each engine. An incomplete engine contributes nothing.
    pub fn iter(&self) -> impl Iterator<Item = &Window> {
        self.records[..self.len]
            .iter()
            .filter(|w| self.complete(w.engine))
    }

    /// Empty and consistent differs from unknown, transitioning, or stale.
    pub fn complete(&self, engine: u8) -> bool {
        self.complete
            .get(usize::from(engine))
            .copied()
            .unwrap_or(false)
    }
}

// Offset readers are only used on checked, fixed-size regions.
fn half(buf: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([buf[at], buf[at + 1]])
}
fn word(buf: &[u8], at: usize) -> u32 {
    u32::from(half(buf, at)) | u32::from(half(buf, at + 2)) << 16
}
fn rect(buf: &[u8], at: usize) -> [i32; 4] {
    std::array::from_fn(|i| i32::from(half(buf, at + 2 * i) as i16))
}

// Only the observed heap ranges. Never follow code, the window table, or RAM mirrors.
fn heap(ram: &[u8], ptr: u32, bytes: usize, group: u32) -> Option<&[u8]> {
    let start = ptr.checked_sub(0x0200_0000)? as usize;
    let end = start.checked_add(bytes)?;
    let low = start >= 0x9_0000 && end <= TABLE;
    let high = start >= 0x37_0000 && end <= 0x3f_0000;
    // The alternate ground layout allocates its window blocks just below
    // the previous high heap. Do not extend this allowance to other groups.
    let ground = group == 13 && start >= 0x36_9000 && end <= 0x37_0000;
    if start & 3 != 0 || !(low || high || ground) {
        return None;
    }
    ram.get(start..end)
}

fn ready(io: &[u8], engine: usize, power: u16) -> bool {
    let regs = &io[engine * 0x1000..];
    let display = word(regs, 0);
    let bg1 = if engine == 0 { 0x1b80 } else { 0x1b8d };
    if power & (2 << (8 * engine)) == 0
        || display & 0x0003_0387 != 0x0001_0300
        || half(regs, 0xa) != bg1
        || word(regs, 0x14) != 0
    {
        return false;
    }
    if engine == 0 {
        // GX frames beneath BG1. No screen or character base displacement.
        display & 0x3f00_0008 == 8 && power & 4 != 0
    } else {
        half(regs, 8) == 0x1a80 && word(regs, 0x10) == 0
    }
}

impl Window {
    const EMPTY: Self = Self {
        id: 0,
        engine: 0,
        top: false,
        layer: 0,
        kind: Kind::Text,
        box_type: 0,
        frame: [0; 4],
        content: [0; 4],
        backdrop: [0; 4],
        tile: 0,
        flipped: false,
        parent: None,
        cursor: None,
        focus: None,
        menu: None,
        depth: 0,
    };

    fn parse(id: u8, s: &[u8], ram: &[u8], power: u16) -> Option<Self> {
        let engine = s[8];
        let content = std::array::from_fn(|i| i32::from(s[4 + i]) * 8);
        let [x, y, w, h] = content;
        if x < 8 || y < 8 || w == 0 || h == 0 || x + w > 248 || y + h > 184 {
            return None;
        }
        let update = word(s, 0);
        let group = word(ram, GROUP);
        let kind = Kind::identify(update, group, content)?;
        let box_type = s[9] as i8;
        let moves = kind == Kind::AdvancedText && box_type == -2;
        let move_details = kind == Kind::Dialogue && box_type == -1;
        let style_ok = match kind {
            Kind::Portrait => box_type == -4 && [w, h] == [40, 40],
            Kind::Dialogue if move_details => {
                group == 14 && engine == 0 && content == [16, 128, 224, 32]
            }
            Kind::AdvancedText if moves => {
                group == 14 && engine == 0 && content == [16, 16, 144, 96]
            }
            Kind::Dialogue => matches!(box_type, -3 | -6),
            Kind::Alert => box_type == -3,
            Kind::Text if box_type == -9 => {
                group == 4 && engine == 0 && content == [24, 112, 16, 16]
            }
            Kind::Text => matches!(box_type, -2 | -3 | -6 | -8),
            Kind::Controls => engine == 1 && box_type == -1,
            _ => engine == 0 && box_type == -1,
        };
        let flags = match (kind, box_type) {
            (Kind::Rank, _) => 1,
            (_, -8 | -9) => 0,
            _ => 3,
        };
        if !style_ok || s[0xb4] != flags || half(s, 0x70) != 2 || half(s, 0xb0) != 6 {
            return None;
        }
        let tile = half(s, 0x12);
        let bytes = (w * h) as usize;
        let end = usize::from(tile) * 64 + bytes;
        let first_map = if engine == 0 { BG1_MAP } else { BG0_MAP };
        let vram = 0x0600_0000 + u32::from(engine) * 0x20_0000;
        if tile == 0
            || tile | palette_bits(box_type) != half(s, 0x30)
            || end > first_map
            || word(s, 0x18) != vram + u32::from(tile) * 64
            || word(s, 0x1c) != bytes as u32
        {
            return None;
        }
        heap(ram, word(s, 0x14), bytes, group)?;
        let context_bytes = if moves {
            0x1c8
        } else if kind.is_menu() {
            0xd8
        } else {
            4
        };
        let ctx = heap(ram, word(s, 0xc), context_bytes, group)?;
        if move_details && (word(ctx, 0) != update || word(s, 0xbc) != 0) {
            return None;
        }
        let depth = half(s, 0x9e);
        let back_depth = half(s, 0x5e);
        let frame = [x - 8, y - 8, w + 16, h + 16];
        let mut backdrop = content;
        if engine == 0 {
            if kind != Kind::Portrait {
                backdrop = [x - 1, y - 2, w + 2, h + 6];
            }
            if depth == 0
                || depth > 25
                || back_depth != depth + 1
                || rect(s, 0x34) != backdrop
                || rect(s, 0x74) != frame
            {
                return None;
            }
        } else if depth != 10
            || back_depth != 9
            || rect(s, 0x34) != [0; 4]
            || rect(s, 0x74) != [0; 4]
        {
            return None;
        }
        let mut out = Self {
            id,
            engine,
            top: (power >> 15) ^ u16::from(engine) == 1,
            layer: 1 - engine,
            kind,
            box_type,
            content,
            frame: if matches!(box_type, -6 | -8 | -9) {
                content
            } else {
                frame
            },
            backdrop,
            tile,
            depth,
            ..Self::EMPTY
        };
        if kind.is_menu() || moves {
            let focus = match word(s, 0xbc) {
                1 => Focus::Active,
                2 => Focus::Parent,
                _ => return None,
            };
            let cy = word(s, 0xc8) as i32;
            if word(s, 0xc4) as i32 != x || !(y..y + h).contains(&cy) {
                return None;
            }
            out.cursor = Some((x, cy));
            out.focus = Some(focus);
            // A missing context must never be replaced by a guessed selection.
            if moves {
                if word(ctx, 0) != update || !move_anchor(ctx, id, cy, focus) {
                    return None;
                }
            } else if word(ctx, 0) == update {
                out.menu = Some(Menu::parse(ctx, (cy - y) as u16, h as u16)?);
            } else if word(ctx, 0) != 0 || ctx[0xb8..0xd8].iter().any(|&value| value != 0) {
                return None;
            }
        }
        Some(out)
    }

    fn end_tile(&self) -> u16 {
        self.tile + (self.content[2] * self.content[3] / 64) as u16
    }
}

// In this particular advanced text box, the input context always describes
// one item per page. Its Y origin and step do not track the move cursor.
// Validate the real marker in the window table independently (EXP-0056).
fn move_anchor(ctx: &[u8], id: u8, cy: i32, focus: Focus) -> bool {
    let pages = word(ctx, 0xd0);
    let state = match focus {
        Focus::Active => 3,
        Focus::Parent => 7,
    };
    matches!(cy, 36 | 52 | 68 | 84)
        && word(ctx, 0xb8) == 41
        && word(ctx, 0xbc) == 14 * 256
        && word(ctx, 0xc0) == 0
        && word(ctx, 0xc4) == 1
        && word(ctx, 0xc8) == 1
        && (1..=4).contains(&pages)
        && word(ctx, 0xcc) < pages
        && word(ctx, 0xd4) == pages
        && word(ctx, 0x104) == 0x0040_9823
        && ctx[0x1a0] == id
        && word(ctx, 0x1a4) == 0x0204_04a4
        && word(ctx, 0x1a8) == 0
        && word(ctx, 0x1bc) == state
        && ctx[0x1c3] == 0
}

// Neither the description nor the selector can stand alone on engine A.
// A retained cursor requires the current foreground action list as well.
fn move_group(records: &[Window]) -> bool {
    if !records.iter().any(|w| {
        matches!(
            (w.kind, w.box_type),
            (Kind::Dialogue, -1) | (Kind::AdvancedText, -2)
        )
    }) {
        return true;
    }
    let [details, moves, actions @ ..] = records else {
        return false;
    };
    if (details.kind, details.box_type, details.depth) != (Kind::Dialogue, -1, 25)
        || (moves.kind, moves.box_type, moves.depth) != (Kind::AdvancedText, -2, 23)
    {
        return false;
    }
    match (moves.focus, actions) {
        (Some(Focus::Active), []) => true,
        (Some(Focus::Parent), [list]) => {
            let (first, rows) = match list.content {
                [176, 16, 64, 72] => (1, 5),
                [176, 16, 64, 88] => (2, 6),
                _ => return false,
            };
            list.kind == Kind::ParentMenu
                && list.depth == 21
                && list.focus == Some(Focus::Active)
                && list.menu.is_some_and(|m| {
                    m.first_y == first
                        && m.step_q8 == 14 * 256
                        && m.visible == rows
                        && m.capacity == rows
                        && m.page == 0
                        && m.total == rows
                })
        }
        _ => false,
    }
}

impl Menu {
    fn parse(ctx: &[u8], cursor_y: u16, height: u16) -> Option<Self> {
        let field = |at| u16::try_from(word(ctx, at)).ok();
        let m = Self {
            first_y: field(0xb8)?,
            step_q8: field(0xbc)?,
            selected: field(0xc0)?,
            visible: field(0xc4)?,
            capacity: field(0xc8)?,
            page: field(0xcc)?,
            total: field(0xd4)?,
        };
        if m.step_q8 < 256
            || m.selected >= m.visible
            || m.visible > m.capacity
            || u32::from(m.page) * u32::from(m.capacity) + u32::from(m.visible) > u32::from(m.total)
        {
            return None;
        }
        let row = |i: u16| u32::from(m.first_y) + ((u32::from(i) * u32::from(m.step_q8)) >> 8);
        (row(m.selected) == u32::from(cursor_y) && row(m.capacity - 1) < u32::from(height))
            .then_some(m)
    }
}

fn inside([x, y, w, h]: [i32; 4], [a, b, c, d]: [i32; 4]) -> bool {
    x >= a && y >= b && x + w <= a + c && y + h <= b + d
}

// Only the embedded questionnaire tile group selects extended palette 1.
// The published tile index remains an unadorned character number.
fn palette_bits(box_type: i8) -> u16 {
    if box_type == -9 { 0x1000 } else { 0 }
}

fn validate(records: &mut [Window], bg: &mut impl FnMut(usize) -> u16) -> bool {
    if !move_group(records) {
        return false;
    }
    let mut active = false;
    for i in 0..records.len() {
        let (behind, front) = records.split_at_mut(i);
        let current = &mut front[0];
        if current.focus == Some(Focus::Active) {
            if active {
                return false;
            }
            active = true;
        }
        for previous in behind {
            if previous.depth == current.depth
                || (previous.tile < current.end_tile() && current.tile < previous.end_tile())
            {
                return false;
            }
            let owns_child = match current.box_type {
                -8 => {
                    previous.kind == Kind::Rank
                        && current.content == [24, 144, 32, 32]
                        && current.depth + 2 == previous.depth
                }
                -9 => {
                    previous.kind == Kind::Text
                        && previous.box_type == -2
                        && previous.content == [16, 16, 224, 112]
                        && current.depth + 6 == previous.depth
                }
                _ => false,
            };
            if owns_child {
                current.parent = Some(previous.id);
            }
        }
        if matches!(current.box_type, -8 | -9) && current.parent.is_none() {
            return false;
        }
    }
    for i in 0..records.len() {
        let (first, later) = records.split_at_mut(i + 1);
        let w = &mut first[i];
        if w.focus == Some(Focus::Parent)
            && !later.iter().any(|other| other.focus == Some(Focus::Active))
        {
            return false;
        }
        let child = later.iter().find(|other| other.parent == Some(w.id));
        if w.kind == Kind::Rank && child.is_none() {
            return false;
        }
        if !check_map(w, child, bg) {
            return false;
        }
    }
    true
}

fn check_map(w: &mut Window, child: Option<&Window>, bg: &mut impl FnMut(usize) -> u16) -> bool {
    let [x, y, width, height] = w.content.map(|n| n as usize / 8);
    let base = if w.engine == 0 { BG1_MAP } else { BG0_MAP };
    let address = |i: usize, j: usize| base + 2 * (i + 32 * j);
    if w.kind == Kind::Portrait {
        w.flipped = bg(address(x, y)) & 0x400 != 0;
    }
    for j in 0..height {
        for i in 0..width {
            // The child is checked independently. Never sample the hidden parent cells.
            if child.is_some_and(|c| {
                inside(
                    [((x + i) * 8) as i32, ((y + j) * 8) as i32, 8, 8],
                    c.content,
                )
            }) {
                continue;
            }
            let col = if w.flipped { width - 1 - i } else { i };
            let tile = w.tile + (j * width + col) as u16;
            let expected = tile | palette_bits(w.box_type) | if w.flipped { 0x400 } else { 0 };
            if bg(address(x + i, y + j)) != expected {
                return false;
            }
        }
    }
    if w.engine == 1 {
        // On B the frame is a separate tiled background. Its palette can vary.
        let first = BG1_MAP + 2 * ((x - 1) + 32 * (y - 1));
        let palette = bg(first) & 0xf000;
        for j in 0..height + 2 {
            for i in 0..width + 2 {
                let row = if j == 0 {
                    0
                } else if j == height + 1 {
                    2
                } else {
                    1
                };
                let col = if i == 0 {
                    0
                } else if i == width + 1 {
                    2
                } else {
                    1
                };
                let index = if w.box_type == -6 {
                    0
                } else {
                    palette | [[2, 3, 4], [5, 1, 6], [7, 8, 9]][row][col]
                };
                if bg(first + j * 64 + i * 2) != index {
                    return false;
                }
            }
        }
    }
    true
}
