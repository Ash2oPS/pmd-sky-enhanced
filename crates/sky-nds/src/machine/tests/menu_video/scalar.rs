use super::super::scanout_checks::{Text, half, output};
use super::{Machine, PIXELS};

pub(super) struct Prediction {
    pub pixels: Vec<u32>,
    pub geometry: Vec<Option<usize>>,
    pub owners: Vec<u8>,
    pub overlaps: [usize; 2],
    pub transparent: [usize; 2],
    pub objects: usize,
}

type ObjectDot = (usize, usize, u8);

// Only the observed square, untransformed indexed cursor is supported.
fn objects(oam: &[u8], banks: &[u8]) -> Result<Vec<Option<ObjectDot>>, &'static str> {
    let mut dots = vec![None; PIXELS];
    for (id, record) in oam.as_chunks::<8>().0.iter().enumerate() {
        let attr = half(record, 0);
        if attr & 0x300 == 0x200 {
            continue;
        }
        let position = half(record, 2);
        let tile = half(record, 4);
        if id >= 128 || attr >> 8 != 0x20 || position >> 14 != 1 {
            return Err("unsupported menu sprite");
        }
        let priority = (tile >> 10) % 4;
        for i in 0..256 {
            let x = (position % 512 + i % 16) % 512;
            let y = (attr % 256 + i / 16) % 256;
            if x >= 256 || y >= 192 {
                continue;
            }
            let u = if position & 4096 != 0 {
                15 - i % 16
            } else {
                i % 16
            };
            let v = if position & 8192 != 0 {
                15 - i / 16
            } else {
                i / 16
            };
            let at = 128 * (tile % 1024) + 64 * (u / 8 + 2 * (v / 8)) + 8 * (v % 8) + u % 8;
            if at >= 131072 {
                return Err("cursor outside bank B");
            }
            let ink = usize::from(banks[0x20000 + at]);
            if ink == 0 {
                continue;
            }
            let dot = &mut dots[256 * y + x];
            if dot.as_ref().is_none_or(|(p, _, _)| priority < *p) {
                let color = half(banks, 0x94000 + 512 * (tile >> 12) + 2 * ink);
                *dot = Some((priority, color, 128 + id as u8));
            }
        }
    }
    Ok(dots)
}

pub(super) fn predict(m: &Machine) -> Result<Prediction, &'static str> {
    let r = &m.hw.io[0];
    if r[0x240..0x247] != [0x81, 0x82, 0x84, 0x83, 0x84, 0x83, 0x85]
        || r[0x248..0x24a] != [0x82, 0x82]
    {
        return Err("unsupported VRAM mapping");
    }
    if half(r, 0x304) & 0x207 != 0x207 || half(r, 0x10) != 0 {
        return Err("unsupported routing or GX scroll");
    }
    let gx = m.hw.video.predict_menu_geometry(r)?;
    let (physical, palettes, oam) = m.hw.video.scanout_storage();
    let sprites = objects(oam, physical)?;
    let mut result = Prediction {
        geometry: gx,
        pixels: vec![0; 2 * PIXELS],
        owners: vec![0; PIXELS],
        objects: 0,
        overlaps: [0; 2],
        transparent: [0; 2],
    };
    for engine in 0..2 {
        let regs = &r[4096 * engine..];
        // Mode 0, four backgrounds, one-dimensional objects and no window.
        // Alpha selection is restricted to the fully opaque GX foreground.
        if half(regs, 0) != [0x1f18, 0x1f10][engine]
            || half(regs, 2) != [0xc021, 0x40a1][engine]
            || half(regs, 0x6c) != 0
            || half(regs, 0x50) & 255 != [0x41, 0x40][engine]
            || (0..4).any(|l| regs[8 + 2 * l] & 64 != 0)
        {
            return Err("unsupported menu composition");
        }
        for layer in 1..4 {
            let control = r[8 + layer * 2];
            let first = (control >> 2) & 15;
            let blocks = if control & 128 == 0 { 2 } else { 4 };
            if first + blocks > 8 {
                return Err("character data beyond bank A");
            }
        }
        let base = engine * 0x40000;
        let ext = [0x80000, 0x98000][engine];
        let text = Text {
            io: regs,
            tiles: &physical[base..base + 0x20000],
            extended: &physical[ext..ext + 0x8000],
            standard: &palettes[1024 * engine..1024 * engine + 512],
        };
        let panel = if half(r, 0x304) & 0x8000 != 0 {
            engine
        } else {
            1 - engine
        };
        for pos in 0..PIXELS {
            // A smaller rank wins. At equal priority the cursor precedes BG0,
            // then BG1, BG2, BG3. Backdrop wins only if all are transparent.
            let mut best = (20, half(text.standard, 0), 32);
            let mut candidates = 0;
            for layer in 0..4 {
                let dot = if engine == 0 && layer == 0 {
                    result.geometry[pos]
                } else {
                    text.dot(layer, pos % 256, pos / 256)
                };
                if let Some(color) = dot {
                    let rank = 5 * usize::from(regs[8 + layer * 2] & 3) + 1 + layer;
                    best = best.min((rank, color, 1 << layer));
                    candidates += 1;
                } else {
                    result.transparent[engine] += 1;
                }
            }
            if engine == 0 {
                if let Some((priority, color, id)) = sprites[pos] {
                    best = best.min((priority * 5, color, id));
                    candidates += 1;
                }
                result.owners[pos] = best.2;
                result.objects += usize::from(best.2 >= 128);
            }
            result.overlaps[engine] += usize::from(candidates > 1);
            result.pixels[panel * PIXELS + pos] = output(best.1, 0);
        }
    }
    Ok(result)
}
