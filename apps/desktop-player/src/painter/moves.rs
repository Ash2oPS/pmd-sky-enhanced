//! Compose the same straight-alpha layer on the DS touch viewport, including
//! when it lives in the first window. Hit tests use the exact blit rectangle.
use super::{HEIGHT, Painter, WIDTH};
use sky_core::input::{Layout, Role, Viewport};
use sky_nds::{
    machine::shortcuts::{Layer, Layout as Guide},
    video::diamond::{self, Mode},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Open,
    Dismiss,
    Slot(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    Lower,
    AboveLog,
    OtherPanel,
}

impl Anchor {
    pub fn role(self) -> Role {
        if self == Self::OtherPanel {
            Role::Main
        } else {
            Role::Info
        }
    }
}

struct Bounds {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Bounds {
    fn new(v: Viewport, anchor: Anchor, alpha: u8) -> Self {
        // At the normal 2x client size, four source pixels make one pixel:
        // every stroke of the original glyph survives. Keep a larger minimum
        // footprint when the entire DS viewport is just 256 pixels wide.
        let scale = usize::from(v.scale);
        let k = (scale * 2).max(if anchor == Anchor::OtherPanel { 4 } else { 3 });
        let width = (diamond::WIDTH * k + 8) / 16;
        let height = (diamond::HEIGHT * k + 8) / 16;
        let slide = (14 * k * usize::from(255 - alpha) + 2040) / 4080;
        let (right, bottom) = (WIDTH * scale - width, HEIGHT * scale - height);
        let (x, y) = match anchor {
            Anchor::Lower => (right, bottom),
            Anchor::AboveLog => (right, 10 * scale),
            Anchor::OtherPanel => (right / 2, bottom / 2),
        };
        Self {
            x: usize::from(v.left) + x,
            y: usize::from(v.top) + y + slide,
            width,
            height,
        }
    }

    // Break exact centre ties toward the earlier texel. At 1:4 this keeps
    // both crossbars in the small PP caption instead of skipping its middle.
    fn u(&self, x: usize) -> usize {
        ((2 * x + 1) * diamond::WIDTH - 1) / (2 * self.width)
    }

    fn v(&self, y: usize) -> usize {
        ((2 * y + 1) * diamond::HEIGHT - 1) / (2 * self.height)
    }
}

pub fn hit(
    layout: Layout,
    pt: (i32, i32),
    mode: Mode,
    guide: Guide,
    anchor: Anchor,
    alpha: u8,
) -> Option<Target> {
    if alpha == 0 || layout.hit(pt)?.0 != anchor.role() || matches!(mode, Mode::Selected(_)) {
        return None;
    }
    let b = Bounds::new(layout.viewport(anchor.role())?, anchor, alpha);
    let local = (pt.0 - b.x as i32, pt.1 - b.y as i32);
    if (0..b.width as i32).contains(&local.0) && (0..b.height as i32).contains(&local.1) {
        let (u, v) = (b.u(local.0 as usize), b.v(local.1 as usize));
        if mode == Mode::Hint {
            return ((450..882).contains(&u) && (382..498).contains(&v)).then_some(Target::Open);
        }
        for (i, (x, y)) in diamond::POSITIONS.into_iter().enumerate() {
            if (x..x + diamond::SLOT_WIDTH).contains(&u)
                && (y..y + diamond::SLOT_HEIGHT).contains(&v)
            {
                let slot = if guide == Guide::Xbox { i ^ 1 } else { i };
                return Some(Target::Slot(slot as u8));
            }
        }
    }
    (mode != Mode::Hint).then_some(Target::Dismiss)
}

pub(super) fn blend(dst: &mut u32, src: u32, alpha: u8) {
    let a = ((src >> 24) * u32::from(alpha) + 127) / 255;
    if a == 255 {
        *dst = src;
    } else if a != 0 {
        let channel = |shift: u32| {
            let fg = (src >> shift) & 255;
            let bg = (*dst >> shift) & 255;
            ((fg * a + bg * (255 - a) + 127) / 255) << shift
        };
        *dst = 0xff00_0000 | channel(16) | channel(8) | channel(0);
    }
}

impl Painter {
    /// Only overlay the last successfully composed viewport. Do not retain
    /// game pixels or stamp on a gutter, another panel or the footer.
    pub fn moves(&mut self, layer: &Layer, anchor: Anchor, alpha: u8) {
        let Some(layout) = self.last else {
            return;
        };
        if alpha == 0 {
            return;
        }
        let Some(v) = layout.viewport(anchor.role()) else {
            return;
        };
        let b = Bounds::new(v, anchor, alpha);
        let bottom = usize::from(v.top) + HEIGHT * usize::from(v.scale);
        for y in 0..b.height.min(bottom - b.y) {
            let start = (b.y + y) * self.stride + b.x;
            let row = &layer.pixels()[b.v(y) * diamond::WIDTH..];
            for (x, dst) in self.pixels[start..start + b.width].iter_mut().enumerate() {
                blend(dst, row[b.u(x)], alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sky_core::input::Arrangement;

    #[test]
    fn clicks_follow_the_labelled_slot_and_the_active_viewport() {
        for (arrangement, w, h, first) in [
            (Arrangement::SideBySide, 1024, 384, Role::Main),
            (Arrangement::Stacked, 516, 777, Role::Info),
            (Arrangement::Single, 769, 576, Role::Info),
            (Arrangement::Single, 256, 192, Role::Main),
        ] {
            let layout = Layout::fit(w, h, arrangement, first).unwrap();
            for anchor in [Anchor::Lower, Anchor::AboveLog, Anchor::OtherPanel] {
                let Some(v) = layout.viewport(anchor.role()) else {
                    continue;
                };
                for alpha in [1, 128, 255] {
                    let b = Bounds::new(v, anchor, alpha);
                    for (i, (x, y)) in diamond::POSITIONS.into_iter().enumerate() {
                        let point = (
                            (b.x + (x + 190) * b.width / diamond::WIDTH) as i32,
                            (b.y + (y + 71) * b.height / diamond::HEIGHT) as i32,
                        );
                        for (guide, expected) in [(Guide::Keyboard, i), (Guide::Xbox, i ^ 1)] {
                            assert_eq!(
                                hit(layout, point, Mode::Open, guide, anchor, alpha),
                                Some(Target::Slot(expected as u8))
                            );
                            assert_eq!(hit(layout, point, Mode::Open, guide, anchor, 0), None);
                            assert_eq!(
                                hit(layout, point, Mode::Selected(0), guide, anchor, alpha),
                                None
                            );
                            assert_eq!(
                                hit(layout, (0, i32::from(h)), Mode::Open, guide, anchor, alpha),
                                None
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn straight_alpha_layer_keeps_the_native_background() {
        let mut p = 0xff00_0000;
        blend(&mut p, 0x80ff_ffff, 128);
        assert_eq!(p, 0xff40_4040);
        blend(&mut p, 0x00ff_0000, 255);
        assert_eq!(p, 0xff40_4040);
        blend(&mut p, 0xffff_ffff, 0);
        assert_eq!(p, 0xff40_4040);
    }
}
