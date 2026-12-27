//! Temporal Tower summit, in pixels of the 552 by 576 painting.
//! The fractured versions patch the masonry with rectangular pieces on
//! the front layer. Both layers must meet at exactly the same elevation.
use super::{bump, ramp, rise};

fn steps(d: f32, y: f32) -> f32 {
    // Concentric stone treads, with the narrowest landing nearest the dial.
    let mut steps = 0.0;
    for (width, edge) in [
        (68., 215.),
        (59., 202.),
        (50., 190.),
        (42., 180.),
        (30., 171.),
    ] {
        let inset = (width - d).min(edge - y);
        steps += 3.0 * ramp(0., 7., inset);
    }
    steps * ramp(68., 137., y)
}

fn portal(d: f32, y: f32) -> f32 {
    let base = 149. + 30. * ramp(22., 52., d);
    let crown = 47. + 0.94 * d;
    let taper = ramp(crown - 55., crown + 6., y) * ramp(87., 45., d);
    let finial = 7. * bump(d / 14., (y - 66.) / 30.);
    let dial = 9. * bump(d / 17., (y - 119.) / 16.);
    let mullion = (d - 18.).abs().min((d - 49.).abs());
    let ribs = 4. * bump(mullion / 6., (y - 124.) / 50.);
    steps(d, y) + taper * (0.91 * rise(base - y) + finial + dial + ribs)
}

fn pillar(dx: f32, dy: f32, broken: bool) -> f32 {
    // Local origin at the foot. The cylinder, collar and plinth all taper
    // before reaching the central fighting lane.
    let r = dx.abs();
    let top = if broken { -58. } else { -95. };
    let shaft = ramp(46., 10., r) * ramp(top - 34., top + 8., dy);
    let ring = 4. * bump(r / 19., (dy + 18.) / 7.);
    let cap = 7. * bump(r / 20., (dy - top) / 12.);
    let base = 7. * ramp(25., 17., r) * ramp(-40., -20., dy) * ramp(6., -4., dy);
    shaft * (0.80 * rise(-dy) + 4. * bump(dx / 14., (dy + 40.) / 50.)) + base + ring + cap
}

fn ruins(x: f32, y: f32, collapsed: bool) -> f32 {
    // The first collapse drops the south-east shaft. The next one leaves
    // a second drum below the north-west pedestal.
    let drum = |u: f32, v: f32| 13. * bump((u + v) / 32., (u - v) / 19.);
    let mut z = drum(x - 335., y - 335.);
    z -= 10. * bump((x - 172.) / 66., (y - 295.) / 23.);
    z -= 8. * bump((x - 349. + 0.69 * (y - 203.)) / 16., (y - 203.) / 63.);
    if collapsed {
        z += drum(x - 216., 240. - y);
        z -= 11. * bump((x - 375.) / 56., (y - 297.) / 20.);
        z -= 8. * bump((x - 333.) / 17., (y - 405.) / 96.);
    }
    z
}

use crate::{
    NORTH, SIDE, Sample, Surface,
    batch::{HEIGHT, LEFT, STRIDE, TOP, WIDTH},
};

/// Resolve the two authored layers before moving anything. The lower
/// painting has holes for pieces of masonry on the upper one. Keep the
/// complete source RGB in place, tagging *only* its otherwise unused alpha.
pub(crate) fn prepare(atlas: &mut [u32], id: u16, origin: (i32, i32), arena: Option<&[Sample]>) {
    let (main, secondary) = atlas.split_at_mut(HEIGHT * STRIDE);
    for y in 0..HEIGHT {
        let v = origin.1 + y as i32 - TOP as i32;
        let pos = y * STRIDE;
        let dst = &mut main[pos..pos + WIDTH];
        let fg = &secondary[pos..pos + WIDTH];
        let start = (y + NORTH) * (WIDTH + 2 * SIDE) + SIDE;
        for (x, color) in dst.iter_mut().enumerate() {
            let u = origin.0 + x as i32 - LEFT as i32;
            let sky = if let Some(samples) = arena {
                samples[start + x].surface == Surface::Void
            } else {
                if fg[x] != 0 {
                    *color = fg[x];
                }
                *color >> 24 == 254
            };
            let part = super::masks::part(id, u, v, sky);
            *color = (*color & 0x00ff_ffff) | (u32::from(part) << 24);
        }
    }
}

struct Mesh<'a> {
    out: &'a mut Vec<u32>,
    clip: [i32; 4],
    id: u16,
}

impl Mesh<'_> {
    fn grid(&mut self, rect: [i32; 4], step: i32, part: u8, center: [i32; 2]) {
        let [l, t, r, b] = rect;
        let [left, top, right, bottom] = self.clip;
        if r < left || b < top || l > right || t > bottom {
            return;
        }
        let mut y = t;
        while y < b {
            let y1 = b.min(y + step);
            let mut x = l;
            while x < r {
                let x1 = r.min(x + step);
                if x1 >= left && x < right && y1 >= top && y < bottom {
                    let points = [(x, y), (x1, y), (x1, y1), (x, y1)];
                    let depth = points.map(|(i, j)| surface(self.id, part, i as f32, j as f32));
                    self.out
                        .extend_from_slice(&[x, y, x1, y1].map(|v| (v as f32).to_bits()));
                    self.out.extend_from_slice(&depth.map(f32::to_bits));
                    self.out.extend_from_slice(
                        &[i32::from(part), center[0], center[1], i32::from(self.id)]
                            .map(|v| (v as f32).to_bits()),
                    );
                }
                x = x1;
            }
            y = y1;
        }
    }
}

// Separate pieces can lean, recede or rise without shearing the pixels
// behind them. The sky has no normal from the metalwork or the columns.
pub(crate) fn emit(out: &mut Vec<u32>, id: u16, origin: (i32, i32)) {
    let (u, v) = (origin.0 - LEFT as i32, origin.1 - TOP as i32);
    let mut mesh = Mesh {
        out,
        clip: [u, v, u + WIDTH as i32, v + HEIGHT as i32],
        id,
    };
    // An unbroken background plane reaches past every possible camera phase.
    mesh.grid(
        [
            u - 16,
            v - 16,
            u + WIDTH as i32 + 16,
            v + HEIGHT as i32 + 16,
        ],
        512,
        0,
        [0, 0],
    );
    mesh.grid([64, 136, 488, 584], 12, 2, [276, 300]);
    for (x, y) in [
        (508, 207),
        (104, 75),
        (444, 76),
        (328, 32),
        (166, 128),
        (55, 220),
    ] {
        mesh.grid([x - 21, y - 24, x + 21, y + 24], 10, 1, [x, y]);
    }
    for y in [242, 410] {
        for x in [168, 384] {
            mesh.grid([x - 20, y - 98, x + 20, y + 12], 5, 3, [x, y]);
        }
    }
    mesh.grid([216, 48, 336, 176], 4, 4, [276, 150]);
}

fn surface(id: u16, part: u8, x: f32, y: f32) -> f32 {
    let d = (x - 276.).abs();
    match part {
        0 => 0.,
        1 => -25.,
        2 => {
            let mut z = if y < 219. && d < 76. { steps(d, y) } else { 0. };
            if id <= 71 {
                z += ruins(x, y, id != 70);
            }
            if y > 455. {
                let column = (d.rem_euclid(72.) - 36.).abs();
                let lower = ramp(496., 516., y) * bump(column / 21., 0.);
                z += 12. * lower - 19. * ramp(455., 496., y) - 38. * ramp(496., 572., y);
            }
            z
        }
        3 => {
            let broken = if y < 264. {
                x >= 276. || matches!(id, 69 | 71)
            } else {
                x < 276. || id <= 71
            };
            pillar(d - 108., y - if y < 264. { 255. } else { 423. }, broken)
        }
        _ => portal(d, y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn columns_and_portal_cannot_bend_their_background() {
        for id in 69..=73 {
            assert_eq!(surface(id, 0, 276., 85.), 0.);
            assert_eq!(surface(id, 2, 168., 160.), 0.);
            assert!(surface(id, 4, 276., 85.) > surface(id, 4, 276., 150.));
            assert!(surface(id, 2, 276., 160.) > surface(id, 2, 276., 210.));
            assert_eq!(surface(id, 2, 276., 300.), 0.);
        }
        assert!(surface(72, 3, 384., 327.) > surface(70, 3, 384., 327.));
        assert!(surface(70, 3, 168., 159.) > surface(71, 3, 168., 159.));
        assert!(surface(71, 2, 216., 240.) > surface(70, 2, 216., 240.));
    }

    #[test]
    fn active_arena_fits_the_original_vertex_budget() {
        for origin in [(0, 0), (148, 37), (148, 204), (296, 384)] {
            let mut out = Vec::new();
            emit(&mut out, 72, origin);
            assert!(out.len() < 4096 * 12 && out.len().is_multiple_of(12));
            assert!(out.iter().copied().map(f32::from_bits).all(f32::is_finite));
            assert!(
                out.as_chunks::<12>()
                    .0
                    .iter()
                    .any(|q| q[8] == 2f32.to_bits())
            );
        }
    }
}
