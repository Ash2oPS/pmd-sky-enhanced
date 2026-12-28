//! Test-only menu projection. Start at the latched geometry commands, never
//! the production raster. Use exact integer barycentrics even for rectangles.
use super::{Video, gx::Vertex};

const DOTS: usize = 256 * 192;

impl Video {
    pub(crate) fn watch_layers(&mut self) {
        self.owners = Some(vec![0; DOTS].into_boxed_slice());
        self.record = true;
    }

    pub(crate) fn take_layer_owners(&mut self) -> Box<[u8]> {
        self.record = false;
        self.owners.take().unwrap()
    }

    pub(crate) fn first_geometry_difference(&self, expected: &[Option<usize>]) -> Option<usize> {
        assert_eq!(expected.len(), DOTS);
        expected.iter().enumerate().position(|(i, want)| {
            let (rgb, alpha) = self.raster.pixel(i % 256, i / 256);
            match *want {
                Some(color) => alpha != 31 || usize::from(rgb & 0x7fff) != color,
                None => alpha != 0,
            }
        })
    }

    pub(crate) fn predict_menu_geometry(
        &self,
        regs: &[u8],
    ) -> Result<Vec<Option<usize>>, &'static str> {
        let (banks, _, _) = self.scanout_storage();
        let mut pixels = vec![None; DOTS];
        let mut depths = vec![0xffffff; DOTS];
        if regs[0x243] != 0x83
            || regs[0x245] != 0x83
            || regs[0x60] & 1 == 0
            || regs[0x61] & 0x40 != 0
            || regs[0x352] & 31 != 0
            || regs[0x354..0x356] != [255, 127]
            || (regs[0x60] & 4 != 0 && regs[0x340] & 31 == 31)
        {
            return Err("unsupported clear or texture banks");
        }
        for polygon in self.raster.commands() {
            let attr = polygon.attr;
            let tex = polygon.tex as usize;
            let format = tex >> 26 & 7;
            if attr >> 16 & 31 != 31
                || attr & 0x4030 != 0
                || tex & 0xf0000 != 0
                || !matches!((polygon.count, format), (3, 0) | (4, 3))
            {
                return Err("unsupported polygon format");
            }
            let [a, b, c, d] = polygon.vertices;
            if polygon.count == 4
                && [
                    |v: Vertex| v.x,
                    |v: Vertex| v.y,
                    |v: Vertex| v.s,
                    |v: Vertex| v.t,
                    |v: Vertex| v.z,
                ]
                .iter()
                .any(|field| {
                    i64::from(field(a)) + i64::from(field(c))
                        != i64::from(field(b)) + i64::from(field(d))
                })
            {
                return Err("non-affine quad");
            }
            let vertices = &polygon.vertices[..polygon.count];
            if vertices.iter().any(|v| {
                v.w != a.w
                    || v.w <= 0
                    || !(0..=4096).contains(&v.x)
                    || !(0..=3072).contains(&v.y)
                    || v.x % 16 != 0
                    || v.y % 16 != 0
            }) {
                return Err("unsupported perspective or position");
            }
            if format == 3 && (tex & (1 << 29) == 0 || vertices.iter().any(|v| v.color != 0x7fff)) {
                return Err("unsupported texture modulation");
            }
            let width = 8 << (tex >> 20 & 7);
            let height = 8 << (tex >> 23 & 7);
            let triangles = if polygon.count == 3 {
                [[a, b, c], [a, a, a]]
            } else {
                [[a, b, d], [b, c, d]]
            };
            for tri in triangles {
                for (pos, weights) in covered(tri) {
                    let area = weights.iter().sum::<i64>();
                    let sum = |values: [i32; 3]| -> i64 {
                        values
                            .iter()
                            .zip(weights)
                            .map(|(&v, w)| i64::from(v) * w)
                            .sum()
                    };
                    let depth = (sum(tri.map(|v| v.z)) + area / 2) / area;
                    if depth >= depths[pos] {
                        continue;
                    }
                    let color = if format == 0 {
                        let component = |shift: usize| {
                            let values = tri.map(|v| i32::from((v.color >> shift) & 31));
                            ((sum(values) + area / 2) / area) as usize
                        };
                        component(0) + 32 * component(5) + 1024 * component(10)
                    } else {
                        let axis = |values: [i32; 3], n: usize| {
                            sum(values).div_euclid(area * 16).clamp(0, n as i64 - 1) as usize
                        };
                        let index =
                            axis(tri.map(|v| v.s), width) + width * axis(tri.map(|v| v.t), height);
                        let offset = 8 * (tex & 65535) + index / 2;
                        if offset >= 131072 {
                            return Err("texture outside bank D");
                        }
                        let packed = banks[0x60000 + offset];
                        let ink = if index.is_multiple_of(2) {
                            packed % 16
                        } else {
                            packed / 16
                        };
                        if ink == 0 {
                            continue;
                        }
                        let at = 16 * (polygon.palette as usize & 8191) + 2 * usize::from(ink);
                        if at >= 16384 {
                            return Err("palette outside bank F");
                        }
                        let data = &banks[0x90000 + at..];
                        usize::from(u16::from_le_bytes([data[0], data[1]]) & 0x7fff)
                    };
                    pixels[pos] = Some(color);
                    depths[pos] = depth;
                }
            }
        }
        Ok(pixels)
    }
}

fn covered(tri: [Vertex; 3]) -> impl Iterator<Item = (usize, [i64; 3])> {
    let points = tri.map(|v| (v.x / 8, v.y / 8));
    let edge = |(x, y): (i32, i32), (u, v): (i32, i32), (a, b): (i32, i32)| {
        (u - x) * (b - y) - (v - y) * (a - x)
    };
    let sign = edge(points[0], points[1], points[2]).signum();
    let xs = tri.map(|v| v.x / 16);
    let ys = tri.map(|v| v.y / 16);
    let left = *xs.iter().min().unwrap();
    let right = *xs.iter().max().unwrap();
    (*ys.iter().min().unwrap()..*ys.iter().max().unwrap()).flat_map(move |y| {
        (left..right).filter_map(move |x| {
            let mut weights = [0; 3];
            for (i, w) in weights.iter_mut().enumerate() {
                let a = points[(i + 1) % 3];
                let b = points[(i + 2) % 3];
                let value = edge(a, b, (2 * x + 1, 2 * y + 1)) * sign;
                let forward = (b.1 - a.1) * sign < 0 || (a.1 == b.1 && (b.0 - a.0) * sign > 0);
                if value < 0 || (value == 0 && !forward) {
                    return None;
                }
                *w = i64::from(value);
            }
            Some(((256 * y + x) as usize, weights))
        })
    })
}
