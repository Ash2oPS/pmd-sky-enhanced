//! A frame of the native 3D layer, composited as BG0 or read by the capture unit.
use super::{
    HEIGHT, WIDTH,
    gx::{Polygon, Vertex},
    half,
    memory::{Memory, TEXTURE},
    word,
};
#[path = "geometry/coverage.rs"]
mod coverage;
#[cfg(test)]
#[path = "geometry/tests.rs"]
mod tests;
#[path = "geometry/texture.rs"]
mod texture;
use texture::Texture;

#[derive(Clone, Copy, Default)]
struct Fragment {
    color: u16,
    alpha: u8,
    depth: u32,
    translucent_id: u8,
}

pub(super) struct Raster {
    front: Vec<Polygon>,
    pixels: Box<[Fragment]>,
}

impl Default for Raster {
    fn default() -> Self {
        Self {
            front: Vec::with_capacity(2048),
            pixels: vec![Fragment::default(); WIDTH * HEIGHT].into_boxed_slice(),
        }
    }
}

fn depth24(raw: u16) -> u32 {
    let v = u32::from(raw & 0x7fff);
    if v == 0x7fff { 0xffffff } else { v << 9 }
}

impl Raster {
    pub fn latch(&mut self, list: &[Polygon]) {
        self.front.clear();
        self.front.extend_from_slice(&list[..list.len().min(2048)]);
    }

    /// Inspect before scanout. At VBlank this list can already be replaced
    /// while the pixels below still belong to the completed image.
    pub(super) fn commands(&self) -> &[Polygon] {
        &self.front
    }

    pub(super) fn provenance(&self, i: usize) -> (u32, u8) {
        let p = self.pixels[i];
        (p.depth, p.translucent_id)
    }

    pub fn render(&mut self, memory: &Memory, regs: &[u8]) {
        let control = half(regs, 0x60);
        let color = word(regs, 0x350);
        if control & (1 << 14) == 0 {
            self.pixels.fill(Fragment {
                color: color as u16 & 0x7fff,
                alpha: ((color >> 16) & 31) as u8,
                depth: depth24(half(regs, 0x354)),
                translucent_id: 0xff,
            });
        } else {
            let dx = usize::from(regs[0x356]);
            let dy = usize::from(regs[0x357]);
            for (i, pixel) in self.pixels.iter_mut().enumerate() {
                let at = (((i / WIDTH + dy) & 255) * WIDTH + ((i % WIDTH + dx) & 255)) * 2;
                let c = memory.half(TEXTURE, 0x40000 + at);
                *pixel = Fragment {
                    color: c & 0x7fff,
                    alpha: if c >> 15 != 0 { 31 } else { 0 },
                    depth: depth24(memory.half(TEXTURE, 0x60000 + at)),
                    translucent_id: 0xff,
                };
            }
        }
        let reference = if control & 4 != 0 {
            regs[0x340] & 31
        } else {
            0
        };
        // Translucent geometry sees the completed opaque depth buffer.
        for translucent in [false, true] {
            for poly in &self.front {
                let mode = (poly.attr >> 4) & 3;
                let alpha = ((poly.attr >> 16) & 31) as u8;
                let variable =
                    control & 1 != 0 && matches!((poly.tex >> 26) & 7, 1 | 6) && mode != 1;
                if mode == 3 || (variable || (1..31).contains(&alpha)) != translucent {
                    continue;
                }
                let shader = Shader {
                    memory,
                    regs,
                    control,
                    reference,
                    attr: poly.attr,
                    alpha: if alpha == 0 { 31 } else { alpha },
                    texture: Texture::new(poly.tex, poly.palette, control & 1 != 0),
                };
                coverage::draw(poly, &shader, &mut self.pixels);
            }
        }
    }

    #[inline]
    pub fn pixel(&self, x: usize, y: usize) -> (u16, u8) {
        let p = self.pixels[y * WIDTH + x];
        if p.alpha == 0 {
            (0, 0)
        } else {
            (p.color | 0x8000, p.alpha)
        }
    }
}

pub(super) fn mix(a: u16, b: u16, alpha: u8) -> u16 {
    let w = u16::from(alpha) + 1;
    let channel = |shift: usize| {
        let src = (a >> shift) & 31;
        let dst = (b >> shift) & 31;
        ((src * w + dst * (32 - w)) >> 5) << shift
    };
    channel(0) | channel(5) | channel(10)
}

struct Shader<'a> {
    memory: &'a Memory,
    regs: &'a [u8],
    texture: Texture,
    control: u16,
    attr: u32,
    alpha: u8,
    reference: u8,
}

#[inline]
fn product(a: u16, b: u16) -> u16 {
    (((a + 1) * (b + 1)) - 1) >> 5
}

#[inline]
fn modulate(a: u16, b: u16) -> u16 {
    let channel = |shift: usize| product((a >> shift) & 31, (b >> shift) & 31) << shift;
    channel(0) | channel(5) | channel(10)
}

impl Shader<'_> {
    #[inline]
    fn shade(&self, vertex: u16, s: i32, t: i32) -> (u16, u8) {
        let mode = (self.attr >> 4) & 3;
        if self.texture.format == 0 && mode != 2 {
            return (vertex, self.alpha);
        }
        let (rgb, opacity) = self.texture.sample(self.memory, s, t);
        if mode == 1 {
            return (
                if opacity == 0 {
                    vertex
                } else {
                    mix(rgb, vertex, opacity)
                },
                self.alpha,
            );
        }
        let alpha = product(u16::from(opacity), u16::from(self.alpha)) as u8;
        if mode == 2 {
            let red = usize::from(vertex & 31);
            let toon = half(self.regs, 0x380 + red * 2);
            if self.control & 2 == 0 {
                return (modulate(rgb, toon), alpha);
            }
            let channel = |shift: usize| {
                let value = product((rgb >> shift) & 31, red as u16) + ((toon >> shift) & 31);
                value.min(31) << shift
            };
            return (channel(0) | channel(5) | channel(10), alpha);
        }
        (
            if vertex == 0x7fff {
                rgb
            } else {
                modulate(rgb, vertex)
            },
            alpha,
        )
    }

    #[inline]
    fn write(&self, dst: &mut Fragment, depth: u32, color: u16, s: i32, t: i32) {
        let pass = if self.attr & (1 << 14) != 0 {
            depth.abs_diff(dst.depth) <= 0x200
        } else {
            depth < dst.depth
        };
        if !pass {
            return;
        }
        let (rgb, alpha) = self.shade(color, s, t);
        if alpha <= self.reference {
            return;
        }
        let id = ((self.attr >> 24) & 63) as u8;
        if alpha < 31 && dst.translucent_id == id {
            return;
        }
        if alpha < 31 && dst.alpha != 0 && self.control & 8 != 0 {
            dst.color = mix(rgb, dst.color, alpha);
            dst.alpha = dst.alpha.max(alpha);
        } else {
            dst.color = rgb;
            dst.alpha = alpha;
        }
        dst.translucent_id = if alpha == 31 { 0xff } else { id };
        if alpha == 31 || self.attr & (1 << 11) != 0 {
            dst.depth = depth;
        }
    }
}
