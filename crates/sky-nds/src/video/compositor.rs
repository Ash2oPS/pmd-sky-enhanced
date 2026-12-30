//! Window masks, deterministic layer ordering, special effects and LCD output.
use super::{WIDTH, background, geometry, half, memory::Memory, objects, word};

#[derive(Clone, Copy)]
struct Pixel {
    color: u16,
    layer: u8,
    alpha: u8,
}

#[inline]
fn inside(pos: usize, range: u16) -> bool {
    let start = usize::from(range >> 8);
    let end = usize::from(range & 255);
    if start <= end {
        start <= pos && pos < end
    } else {
        pos >= start || pos < end
    }
}

fn window_masks(display: u32, line: usize, io: &[u8], obj: &[bool; WIDTH]) -> [u8; WIDTH] {
    if display & 0xe000 == 0 {
        return [0x3f; WIDTH];
    }
    let active = |which: usize| {
        let limits = half(io, 0x44 + 2 * which);
        // The 8-bit comparator also sees line numbers 256..262 during VBlank.
        let first = usize::from(limits >> 8);
        let last = usize::from(limits & 255);
        let prior = first <= 6 && last > 6 && line < first;
        display & (0x2000 << which) != 0 && (inside(line, limits) || prior)
    };
    let w0 = active(0);
    let w1 = active(1);
    let x0 = half(io, 0x40);
    let x1 = half(io, 0x42);
    std::array::from_fn(|x| {
        if w0 && inside(x, x0) {
            io[0x48]
        } else if w1 && inside(x, x1) {
            io[0x49]
        } else if obj[x] {
            io[0x4b]
        } else {
            io[0x4a]
        }
    })
}

pub(super) fn blend(a: u16, b: u16, eva: u16, evb: u16) -> u16 {
    let channel = |shift: usize| {
        let ca = (a >> shift) & 31;
        let cb = (b >> shift) & 31;
        ((ca * eva + cb * evb) >> 4).min(31) << shift
    };
    0x8000 | channel(0) | channel(5) | channel(10)
}

#[inline]
fn effect(top: Pixel, under: Pixel, control: u16, a: u16, b: u16, y: u16) -> u16 {
    let mode = (control >> 6) & 3;
    let selected = control & u16::from(top.layer) != 0;
    let behind = control & (u16::from(under.layer) << 8) != 0;
    if behind && top.layer == 1 && top.alpha != 0 && (top.alpha < 31 || mode == 1) {
        return geometry::mix(top.color, under.color, top.alpha) | 0x8000;
    }
    if behind && top.layer == 16 && top.alpha != 0 && top.alpha != objects::SEMI {
        let factor = u16::from(top.alpha);
        return blend(top.color, under.color, factor, 16 - factor);
    }
    if behind && ((top.layer == 16 && top.alpha == objects::SEMI) || (selected && mode == 1)) {
        return blend(top.color, under.color, a, b);
    }
    if !selected || mode < 2 {
        return top.color;
    }
    let adjust = |shift: usize| {
        let value = (top.color >> shift) & 31;
        let changed = if mode == 2 {
            value + (((31 - value) * y) >> 4)
        } else {
            value - ((value * y) >> 4)
        };
        changed << shift
    };
    0x8000 | adjust(0) | adjust(5) | adjust(10)
}

pub(super) struct Sources<'a> {
    pub owners: Option<&'a mut [u8]>,
    pub warning: Option<super::warnings::Line<'a>>,
}

impl<'a> Sources<'a> {
    pub fn only(tags: &'a mut [u8]) -> Self {
        Self {
            owners: Some(tags),
            warning: None,
        }
    }
}

pub(super) fn compose<const MIN_PRIORITY: u8>(
    memory: &Memory,
    engine: usize,
    line: usize,
    io: &[u8],
    affine: &[background::Affine; 2],
    gx: Option<&geometry::Raster>,
    Sources { owners, warning }: Sources<'_>,
) -> [u16; WIDTH] {
    let display = word(io, 0);
    let backdrop = Pixel {
        color: memory.color(engine, false, 0),
        layer: 32,
        alpha: 0,
    };
    if display & 0x1f00 == 0 && io[0x50] & 0x20 == 0 {
        if let Some(tags) = owners {
            tags.fill(32);
        }
        return [backdrop.color; WIDTH];
    }
    let mut sprites = [objects::Object::default(); WIDTH];
    let mut object_window = [false; WIDTH];
    let priorities = if display & 4096 != 0 {
        objects::draw::<MIN_PRIORITY>(memory, engine, line, io, &mut sprites, &mut object_window)
    } else {
        0
    };
    let windows = window_masks(display, line, io, &object_window);
    let mut top = [backdrop; WIDTH];
    let mut under = [Pixel {
        layer: 0,
        ..backdrop
    }; WIDTH];
    // Back to front. For equal priority, OBJ covers BG0, BG0 covers BG1, etc.
    for priority in (MIN_PRIORITY..4).rev() {
        for bg in (0..4).rev() {
            if display & (256 << bg) == 0 || io[8 + 2 * bg] & 3 != priority {
                continue;
            }
            if bg == 0
                && let Some(surface) = gx
            {
                let scroll = usize::from(half(io, 0x10));
                for x in 0..WIDTH {
                    let sx = (x + scroll) & 511;
                    if sx >= WIDTH || windows[x] & 1 == 0 {
                        continue;
                    }
                    let (color, alpha) = surface.pixel(sx, line);
                    if alpha == 0 {
                        continue;
                    }
                    under[x] = top[x];
                    top[x] = Pixel {
                        color,
                        layer: 1,
                        alpha,
                    };
                }
                continue;
            }
            let mut row = [0; WIDTH];
            background::draw(memory, engine, line, io, affine, bg, &mut row);
            let layer = 1 << bg;
            for x in 0..WIDTH {
                if row[x] & 0x8000 == 0 || windows[x] & layer == 0 {
                    continue;
                }
                under[x] = top[x];
                top[x] = Pixel {
                    color: row[x],
                    layer,
                    alpha: 0,
                };
            }
        }
        if priorities & (1 << priority) != 0 {
            for x in 0..WIDTH {
                let obj = sprites[x];
                if obj.color == 0 || obj.priority != priority || windows[x] & 16 == 0 {
                    continue;
                }
                under[x] = top[x];
                top[x] = Pixel {
                    color: obj.color,
                    layer: 16,
                    alpha: obj.alpha,
                };
            }
        }
    }

    // Record provenance before effects for a separate, read-only presentation.
    // Backgrounds keep their mask. Each visible sprite owns its OAM index.
    if let Some(tags) = owners {
        for (x, tag) in tags.iter_mut().enumerate() {
            *tag = if top[x].layer == 16 {
                128 + sprites[x].index
            } else {
                top[x].layer
            };
        }
    }
    let control = half(io, 0x50);
    if let Some(mut row) = warning {
        for x in 0..WIDTH {
            // Only a known half-dark GX veil exposes an underlying object.
            // Other owners include opaque text, masks and minimap markers.
            if top[x].layer == 16 {
                row.mark(x, sprites[x].index, false);
            } else if top[x].layer == 1
                && top[x].alpha == 16
                && top[x].color & 0x7fff == 0
                && under[x].layer == 16
                && windows[x] & 32 != 0
                && control & 0x1000 != 0
            {
                row.mark(x, sprites[x].index, true);
            }
        }
    }
    let factor = |index: usize| u16::from(io[index] & 31).min(16);
    let a = factor(0x52);
    let b = factor(0x53);
    let y = factor(0x54);
    std::array::from_fn(|x| {
        if windows[x] & 32 == 0 {
            top[x].color
        } else {
            effect(top[x], under[x], control, a, b, y)
        }
    })
}

#[inline]
pub(super) fn output(color: u16, master: u16) -> u32 {
    let mode = master >> 14;
    let weight = u32::from(master & 31).min(16);
    let component = |shift: usize| {
        let v = u32::from((color >> shift) & 31);
        if weight == 0 || mode == 0 || mode == 3 {
            return (v << 3) | (v >> 2);
        }
        let wide = (v << 1) | (v >> 4);
        let result = if mode == 1 {
            wide + (((63 - wide) * weight) >> 4)
        } else {
            wide - ((wide * weight) >> 4)
        };
        (result << 2) | (result >> 4)
    };
    0xff00_0000 | (component(0) << 16) | (component(5) << 8) | component(10)
}
