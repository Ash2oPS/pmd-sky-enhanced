//! Native-layout hosts have no Java window compositor. A frame may borrow
//! one displayed panel from each source, or both original panels unchanged.
use super::{FACE, Portraits};
use sky_nds::{
    HEIGHT, WIDTH,
    machine::{Machine, Stop},
    video::presentation::{DisplayList, ONE, Surface},
};

const PANEL: usize = WIDTH * HEIGHT;
type Screens<'a> = (&'a [u32], &'a [u32]);

pub(super) struct Panels {
    pixels: [Box<[u32]>; 2],
    valid: [bool; 2],
    sprites: bool,
}

impl Panels {
    pub fn new(sprites: bool) -> Self {
        Self {
            pixels: std::array::from_fn(|_| vec![0; PANEL].into_boxed_slice()),
            valid: [false; 2],
            sprites,
        }
    }

    fn stamp(&mut self, original: Screens<'_>, top: bool, area: [i32; 4], face: &[u32]) {
        let [x, y, 40, 40] = area else { return };
        let index = usize::from(!top);
        let src = if top { original.0 } else { original.1 };
        if !(0..=WIDTH as i32 - 40).contains(&x)
            || !(0..=HEIGHT as i32 - 40).contains(&y)
            || face.len() != FACE
            || src.len() != PANEL
        {
            return;
        }
        let out = &mut self.pixels[index];
        if !self.valid[index] {
            out.copy_from_slice(src);
            self.valid[index] = true;
        }
        for (row, ink) in face.as_chunks::<40>().0.iter().enumerate() {
            let start = (y as usize + row) * WIDTH + x as usize;
            for (dst, &pixel) in out[start..start + 40].iter_mut().zip(ink) {
                if pixel >> 24 == 255 {
                    *dst = pixel;
                }
            }
        }
    }

    fn overlay<'a>(&'a self, (top, bottom): Screens<'a>) -> Screens<'a> {
        let panel = |i: usize, original: &'a [u32]| {
            if self.valid[i] && original.len() == PANEL {
                self.pixels[i].as_ref()
            } else {
                original
            }
        };
        (panel(0, top), panel(1, bottom))
    }
}

impl Portraits {
    /// Drop-in step for both the regular and real-time input paths. An
    /// adaptive host consumes its existing atlas and packet, never the DS copy.
    pub fn frame(
        &mut self,
        machine: &mut Machine,
        keys: u16,
        point: Option<(u8, u8)>,
        stage: &mut DisplayList,
        target: Option<Surface>,
    ) -> Result<(), Stop> {
        if let Some(native) = &mut self.native {
            native.valid.fill(false);
        }
        if let Some(target) = target {
            return machine.frame_present(keys, point, stage, target);
        }
        if self.native.is_none() {
            stage.discontinuity();
            return machine.frame(keys, point, true);
        }
        let surface = Surface::native_art();
        stage.observe_relief(false);
        stage.observe_windows(self.has_faces());
        machine.frame_present(keys, point, stage, surface)?;
        let Some(mut native) = self.native.take() else {
            return Ok(());
        };
        if native.sprites && stage.stats().costumes != 0 {
            native.valid[1] = stage.draw(surface, ONE, &mut native.pixels[1]);
        }
        for w in stage.transcript().windows() {
            if w.replaceable
                && let Some(request) = w.portrait
                && let Some(pixels) = self.replacement(machine, request)
            {
                native.stamp(machine.screens(), w.top, w.content, pixels);
            }
        }
        self.native = Some(native);
        Ok(())
    }

    /// Only call with the original screens of the step just processed.
    pub fn overlay<'a>(&'a self, original: Screens<'a>) -> Screens<'a> {
        self.native
            .as_ref()
            .map_or(original, |n| n.overlay(original))
    }

    pub fn screens<'a>(&'a self, machine: &'a Machine) -> Screens<'a> {
        self.overlay(machine.screens())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stamp_is_bounded_and_preserves_every_other_pixel_and_panel() {
        let mut pages = Panels::new(true);
        let top = vec![1; PANEL];
        let bottom = vec![2; PANEL];
        let src = (top.as_slice(), bottom.as_slice());
        let mut ink = [0; FACE];
        ink[FACE - 1] = 0xffab_cdef;
        for area in [
            [-1, 0, 40, 40],
            [217, 152, 40, 40],
            [0, 0, 39, 40],
            [0, i32::MAX, 40, 40],
        ] {
            pages.stamp(src, true, area, &ink);
            assert_eq!(pages.valid, [false, false]);
        }
        pages.stamp(src, true, [216, 152, 40, 40], &ink);
        pages.stamp(src, true, [0, 0, 40, 40], &ink);
        let (a, b) = pages.overlay(src);
        assert!(std::ptr::eq(b, src.1));
        assert_eq!(a[PANEL - 1], ink[FACE - 1]);
        assert_eq!(a[39 * WIDTH + 39], ink[FACE - 1]);
        assert_eq!(a.iter().filter(|&&p| p != 1).count(), 2);
        assert!(top.iter().all(|&p| p == 1));
        pages.valid.fill(false);
        assert!(std::ptr::eq(pages.overlay(src).0, src.0));
    }
}
