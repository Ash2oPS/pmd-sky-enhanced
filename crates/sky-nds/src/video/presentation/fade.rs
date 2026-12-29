//! A full-screen GX fade is independent of master brightness. The original
//! panel is already composited. Apply the same 5-bit mix to extended ink only.
use super::{DisplayList, HEIGHT, Kind, Video, WIDTH, layers};
use crate::video::{compositor, geometry};

impl DisplayList {
    pub(super) fn extend_ground_fade(&mut self, video: &Video, owners: &[u8]) {
        if self.stats.kind != Kind::Ground || self.brightness & 31 != 0 || owners[0] != 1 {
            return;
        }
        let (color, alpha) = video.raster.pixel(0, 0);
        if !matches!(color, 0x8000 | 0xffff)
            || alpha == 0
            || !owners.iter().all(|&p| p == 1)
            || !(0..HEIGHT).all(|y| (0..WIDTH).all(|x| video.raster.pixel(x, y) == (color, alpha)))
        {
            return;
        }
        let rows = self.view.source_height();
        let (world, rest) = self.pixels[..self.width * self.height].split_at_mut(self.width * rows);
        // Native pixels, including the actual in-panel fade, occupy the
        // skipped interface rows. Keep transparent sprite texels transparent.
        for p in world.iter_mut().chain(&mut rest[self.width * HEIGHT..]) {
            if *p >> 24 != 0 {
                let mix = geometry::mix(color, layers::native_color(*p), alpha);
                *p = (*p & 0xff00_0000) | (compositor::output(mix, 0) & 0xffffff);
            }
        }
    }
}
