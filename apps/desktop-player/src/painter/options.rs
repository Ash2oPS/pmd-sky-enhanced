//! Overlay the non-touch panel so the paused dungeon remains visible. Both
//! input and presentation follow its current role, even in a detached window.
use super::{BACKGROUND, HEIGHT, Painter, WIDTH};
use sky_core::input::{Layout, Role, Viewport};
use sky_nds::selection::{BOTTOM_WIDTH as W, HEIGHT as H, options::Panel};

pub(super) const BUTTON_WIDTH: i32 = 72;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Options,
    Previous,
    Next,
    Apply,
    Cancel,
}

struct Bounds {
    left: usize,
    top: usize,
    w: usize,
    h: usize,
    inset: usize,
}

impl Bounds {
    fn new(v: Viewport) -> Self {
        let scale = usize::from(v.scale);
        let w = WIDTH * scale;
        let h = HEIGHT * scale;
        // The authored 5px strokes cover exactly one DS pixel at 1x.
        // Multiplying by the viewport scale keeps their thickness uniform.
        let panel_width = W / 5 * scale;
        Self {
            left: usize::from(v.left),
            top: usize::from(v.top),
            w,
            h,
            inset: (w - panel_width) / 2,
        }
    }

    fn u(&self, x: usize) -> usize {
        ((x - self.inset) * 2 + 1) * W / (2 * (self.w - 2 * self.inset))
    }

    fn v(&self, y: usize) -> usize {
        // The DS panel is shorter than the reference sheet. Compact only
        // whitespace and keep each text row centred on the same scanline.
        let scale = self.h / HEIGHT;
        for line in [204, 294, 384, 474, 564, 738, 808, 960] {
            let top = ((line + 25) * self.h + H / 2) / H - 5 * scale;
            if (top..top + 12 * scale).contains(&y) {
                return line + ((y - top) * 2 + 1) * 5 / (2 * scale);
            }
        }
        (y * 2 + 1) * H / (2 * self.h)
    }
}

// A uniform fade over the panel and native content. Sum the weights in Q8,
// which permits the red/blue pair to be mixed without cross-channel carry.
struct Mix {
    front: u32,
    back: u32,
    red_blue: u32,
    green: u32,
}
const RB: u32 = 0xff00ff;
const G: u32 = 0xff00;
impl Mix {
    fn new(alpha: u8) -> Self {
        let a = u32::from(alpha);
        let front = (a * 256 + 127) / 255;
        let dim = ((256 - front) * 4 * a * (255 - a) + 255 * 255 / 2) / (255 * 255);
        Self {
            front,
            back: 256 - front - dim,
            red_blue: (BACKGROUND & RB) * dim + 0x800080,
            green: (BACKGROUND & G) * dim + 0x8000,
        }
    }

    fn pixel(&self, dst: u32, src: u32) -> u32 {
        let rb = (dst & RB) * self.back + (src & RB) * self.front + self.red_blue;
        let g = (dst & G) * self.back + (src & G) * self.front + self.green;
        0xff00_0000 | ((rb >> 8) & RB) | ((g >> 8) & G)
    }
}

impl Painter {
    pub fn options_target(&self, layout: Layout, pt: (i32, i32), open: bool) -> Option<Target> {
        let (x, y) = (usize::try_from(pt.0).ok()?, usize::try_from(pt.1).ok()?);
        if pt.0 < BUTTON_WIDTH
            && (self.canvas / self.stride..self.pixels.len() / self.stride).contains(&y)
        {
            return Some(Target::Options);
        }
        if !open || layout.hit(pt)?.0 != Role::Main {
            return None;
        }
        let rect = Bounds::new(layout.viewport(Role::Main)?);
        let x = x - rect.left;
        if !(rect.inset..rect.w - rect.inset).contains(&x) {
            return None;
        }
        match (rect.u(x), rect.v(y - rect.top)) {
            (60..=839, 547..=636) => Some(Target::Previous),
            (840..=1179, 547..=636) => Some(Target::Next),
            (60..=619, 928..=1051) => Some(Target::Apply),
            (620..=1179, 928..=1051) => Some(Target::Cancel),
            _ => None,
        }
    }

    pub fn options(&mut self, panel: &Panel, alpha: u8) {
        let Some(viewport) = self.last.and_then(|layout| layout.viewport(Role::Main)) else {
            return;
        };
        if alpha == 0 || panel.pixels().len() != W * H {
            return;
        }
        let rect = Bounds::new(viewport);
        // The underlying panel often contains the native command list.
        // Fade through the gutter colour so text never stacks at mid-fade.
        let mix = Mix::new(alpha);
        let inside = rect.inset..rect.w - rect.inset;
        if self.pause_columns.len() != inside.len() {
            self.pause_columns.clear();
            self.pause_columns.extend(inside.clone().map(|x| rect.u(x)));
        }
        for y in 0..rect.h {
            let at = (rect.top + y) * self.stride + rect.left;
            let row = &panel.pixels()[rect.v(y) * W..];
            let (left, rest) = self.pixels[at..at + rect.w].split_at_mut(rect.inset);
            let (body, right) = rest.split_at_mut(inside.len());
            for dst in left.iter_mut().chain(right) {
                *dst = mix.pixel(*dst, BACKGROUND);
            }
            for (dst, &x) in body.iter_mut().zip(&self.pause_columns) {
                *dst = if alpha == 255 {
                    row[x]
                } else {
                    mix.pixel(*dst, row[x])
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sky_core::input::Arrangement;

    #[test]
    fn pause_fade_matches_the_opaque_three_colour_mix() {
        for alpha in 0..=255 {
            let mix = Mix::new(alpha);
            let t = f64::from(alpha) / 255.0;
            let dim = 4.0 * t * (1.0 - t);
            let colors = [0xff000000, 0xffffffff, 0xff00ff00, 0xffff00ff, 0xff246abc];
            for dst in colors {
                for src in colors {
                    let pixel = mix.pixel(dst, src);
                    assert_eq!(pixel >> 24, 255);
                    for shift in [0_u32, 8, 16] {
                        let get = |v: u32| f64::from((v >> shift) & 255);
                        let old = get(dst) * (1.0 - dim) + get(BACKGROUND) * dim;
                        let expected = (old * (1.0 - t) + get(src) * t).round();
                        assert!((get(pixel) - expected).abs() <= 1.0);
                    }
                    if alpha == 255 {
                        assert_eq!(pixel, src);
                    }
                    if alpha == 0 {
                        assert_eq!(pixel, dst);
                    }
                }
            }
        }
    }

    #[test]
    fn pause_scaling_preserves_the_full_text_grid_at_every_scale() {
        for scale in [1, 2, 3, 5, 6, 12] {
            let b = Bounds::new(Viewport {
                left: 0,
                top: 0,
                scale,
            });
            let s = usize::from(scale);
            for column in 0..W / 5 {
                for x in 0..s {
                    assert_eq!(b.u(b.inset + column * s + x) / 5, column);
                }
            }
            for top in [204, 294, 384, 474, 564, 738, 808, 960] {
                let mut coverage = [0; 12];
                for y in 0..b.h {
                    let v = b.v(y);
                    if (top..top + 60).contains(&v) {
                        coverage[(v - top) / 5] += 1;
                    }
                }
                assert_eq!(coverage, [s; 12]);
            }
            assert!((1..b.h).all(|y| b.v(y - 1) <= b.v(y) && b.v(y) < H));
        }
    }

    #[test]
    fn pause_hit_testing_excludes_gutters_read_only_rows_and_the_guest_screen() {
        for (arrangement, w, h, first) in [
            (Arrangement::SideBySide, 1024, 384, Role::Main),
            (Arrangement::SideBySide, 515, 197, Role::Info),
            (Arrangement::Stacked, 516, 777, Role::Info),
            (Arrangement::Single, 769, 576, Role::Main),
            (Arrangement::Single, 256, 192, Role::Info),
        ] {
            let layout = Layout::fit(w, h, arrangement, first).unwrap();
            let p = Painter::new(w, h + super::super::FOOTER_HEIGHT).unwrap();
            for open in [true, false] {
                let hit = |x, y| p.options_target(layout, (x, y), open);
                assert_eq!(hit(20, i32::from(h) + 5), Some(Target::Options));
                assert_eq!(hit(BUTTON_WIDTH, i32::from(h)), None);
                assert_eq!(hit(-1, 0), None);
                let mut found = [0; 4];
                for y in 0..h {
                    for x in 0..w {
                        let point = (i32::from(x), i32::from(y));
                        if let Some(target) = hit(point.0, point.1) {
                            let (role, (_, line)) = layout.hit(point).unwrap();
                            assert_eq!(role, Role::Main);
                            assert!(open && line >= 96);
                            let i = match target {
                                Target::Previous => 0,
                                Target::Next => 1,
                                Target::Apply => 2,
                                Target::Cancel => 3,
                                Target::Options => unreachable!(),
                            };
                            found[i] += 1;
                        }
                    }
                }
                let expected = open && layout.viewport(Role::Main).is_some();
                assert!(found.into_iter().all(|count| (count > 0) == expected));
            }
        }
    }
}
