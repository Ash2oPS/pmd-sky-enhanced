//! Use one transform for the nearest-neighbour blit and its input inverse.
use super::{BOTTOM_WIDTH, HEIGHT, TOP_WIDTH};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arrangement {
    #[default]
    Pair,
    Stacked,
    Single,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Box2 {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Layout {
    pub first: Box2,
    pub second: Option<Box2>,
}
impl Arrangement {
    pub fn next(self) -> Self {
        match self {
            Self::Pair => Self::Stacked,
            Self::Stacked => Self::Single,
            Self::Single => Self::Pair,
        }
    }
    pub fn size(self) -> (u16, u16) {
        match self {
            Self::Pair => (796, 270),
            Self::Stacked => (480, 546),
            Self::Single => (480, 270),
        }
    }

    pub fn fit(self, w: usize, h: usize, swap: bool) -> Layout {
        let (x, y) = self.size();
        let base_w = usize::from(x) * 4;
        let base_h = usize::from(y) * 4;
        let (num, den) = if w * base_h <= h * base_w {
            (w, base_w)
        } else {
            (h, base_h)
        };
        let scaled = |n: usize| (n * num + den / 2) / den;
        let left = (w - scaled(base_w)) / 2;
        let top = (h - scaled(base_h)) / 2;
        let panel = |x: usize, y: usize, width: usize| Box2 {
            left: left + scaled(x),
            top: top + scaled(y),
            width: scaled(x + width) - scaled(x),
            height: scaled(y + HEIGHT) - scaled(y),
        };
        match self {
            Self::Pair => Layout {
                first: panel(if swap { BOTTOM_WIDTH + 24 } else { 0 }, 0, TOP_WIDTH),
                second: Some(panel(
                    if swap { 0 } else { TOP_WIDTH + 24 },
                    0,
                    BOTTOM_WIDTH,
                )),
            },
            Self::Stacked => Layout {
                first: panel(0, if swap { HEIGHT + 24 } else { 0 }, TOP_WIDTH),
                second: Some(panel(
                    (TOP_WIDTH - BOTTOM_WIDTH) / 2,
                    if swap { 0 } else { HEIGHT + 24 },
                    BOTTOM_WIDTH,
                )),
            },
            Self::Single => Layout {
                first: panel(0, 0, TOP_WIDTH),
                second: None,
            },
        }
    }
}

impl Box2 {
    pub fn pixel(self, (x, y): (i32, i32)) -> Option<(u32, u32)> {
        let dx = usize::try_from(x).ok()?.checked_sub(self.left)?;
        let dy = usize::try_from(y).ok()?.checked_sub(self.top)?;
        if dx >= self.width || dy >= self.height {
            return None;
        }
        Some((
            source(dx, self.width, TOP_WIDTH) as u32,
            source(dy, self.height, HEIGHT) as u32,
        ))
    }
    pub fn draw(self, src: &[u32], width: usize, dst: &mut [u32], stride: usize) {
        for y in 0..self.height {
            let row = source(y, self.height, HEIGHT) * width;
            let at = self.left + (self.top + y) * stride;
            for (x, p) in dst[at..at + self.width].iter_mut().enumerate() {
                *p = src[row + source(x, self.width, width)]
            }
        }
    }
}

fn source(position: usize, span: usize, full: usize) -> usize {
    (position * 2 + 1) * full / (span * 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_and_art_always_use_the_same_source_pixel() {
        let src: Vec<u32> = (0..(TOP_WIDTH * HEIGHT) as u32).collect();
        for (w, h) in [
            (1592, 540),
            (1920, 1080),
            (983, 551),
            (480, 546),
            (711, 663),
        ] {
            for mode in [Arrangement::Pair, Arrangement::Stacked, Arrangement::Single] {
                for swap in [false, true] {
                    let layout = mode.fit(w, h, swap);
                    let mut pixels = vec![u32::MAX; w * h];
                    layout.first.draw(&src, TOP_WIDTH, &mut pixels, w);
                    if let Some(bottom) = layout.second {
                        assert!(bottom.left + bottom.width <= w && bottom.top + bottom.height <= h);
                        assert!(
                            layout
                                .first
                                .pixel((bottom.left as i32, bottom.top as i32))
                                .is_none()
                        );
                    }
                    for row in (0..h).step_by(7) {
                        for x in 0..w {
                            let expected = layout
                                .first
                                .pixel((x as i32, row as i32))
                                .map_or(u32::MAX, |(a, b)| b * TOP_WIDTH as u32 + a);
                            assert_eq!(pixels[x + row * w], expected)
                        }
                    }
                    assert!(layout.first.pixel((-1, 0)).is_none());
                    assert!(layout.first.pixel((w as i32, h as i32)).is_none());
                }
            }
        }
    }
}
