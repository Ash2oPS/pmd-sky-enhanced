//! Top-down, opaque client pixels. GDI is used only for cached host text.
use sky_core::input::{Layout, Role, Viewport};
use std::io;

#[allow(unsafe_code)]
mod footer;
pub use footer::draw_options;
pub mod moves;
pub mod notice;
pub mod options;
#[cfg(test)]
mod tests;

pub const FOOTER_HEIGHT: u16 = 28;
const BACKGROUND: u32 = 0xff10_151d;
const WIDTH: usize = 256;
const HEIGHT: usize = 192;

pub struct Painter {
    stride: usize,
    canvas: usize,
    pixels: Vec<u32>,
    pause_columns: Vec<usize>,
    last: Option<Layout>,
}

impl Painter {
    pub fn new(width: u16, height: u16) -> io::Result<Self> {
        Self::create(width, height, true)
    }

    pub fn for_selection(width: u16, height: u16) -> io::Result<Self> {
        Self::create(width, height, false)
    }

    fn create(width: u16, height: u16, game: bool) -> io::Result<Self> {
        let stride = usize::from(width);
        let count = stride * usize::from(height);
        if width < 256 || height < 192 + FOOTER_HEIGHT || count > 32 * 1024 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported client size",
            ));
        }
        let canvas = count - stride * usize::from(FOOTER_HEIGHT);
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(count).map_err(io::Error::other)?;
        pixels.resize(count, BACKGROUND);
        footer::draw(width, &mut pixels[canvas..], game)?;
        Ok(Self {
            stride,
            canvas,
            pixels,
            pause_columns: Vec::new(),
            last: None,
        })
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// The pre-boot menu uses different source sizes and the same host footer.
    pub fn menu_canvas(&mut self) -> &mut [u32] {
        self.last = None;
        &mut self.pixels[..self.canvas]
    }

    /// Validate both views before replacing any part of the last good frame.
    pub fn draw(&mut self, layout: Layout, screens: (&[u32], &[u32])) -> io::Result<()> {
        let views = [
            (layout.viewport(Role::Main), screens.0),
            (layout.viewport(Role::Info), screens.1),
        ];
        for (view, source) in views {
            if let Some(v) = view {
                let scale = usize::from(v.scale);
                if source.len() != WIDTH * HEIGHT
                    || scale == 0
                    || usize::from(v.left) + WIDTH * scale > self.stride
                    || usize::from(v.top) + HEIGHT * scale > self.canvas / self.stride
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "incompatible screen layout",
                    ));
                }
            }
        }
        if self.last != Some(layout) {
            self.pixels[..self.canvas].fill(BACKGROUND);
            self.last = Some(layout);
        }
        for (view, source) in views {
            if let Some(view) = view {
                self.panel(view, source);
            }
        }
        Ok(())
    }

    fn panel(&mut self, view: Viewport, source: &[u32]) {
        let scale = usize::from(view.scale);
        let mut at = usize::from(view.top) * self.stride + usize::from(view.left);
        let row = WIDTH * scale;
        for scan in source.as_chunks::<WIDTH>().0 {
            let target = &mut self.pixels[at..at + row];
            if scale == 1 {
                target.copy_from_slice(scan);
            } else {
                for (run, &pixel) in target.chunks_exact_mut(scale).zip(scan) {
                    run.fill(pixel);
                }
                for y in 1..scale {
                    self.pixels.copy_within(at..at + row, at + y * self.stride);
                }
            }
            at += self.stride * scale;
        }
    }
}
