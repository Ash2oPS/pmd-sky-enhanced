//! Narrow independent reference for the initial two-panel fade. No logical
//! VRAM helpers, layer composer, native pixels or external graphics API.
use super::*;
use std::time::Instant;

const PIXELS: usize = 256 * 192;

#[derive(Debug, PartialEq, Eq)]
enum Unsupported {
    Banks,
    Display,
    Objects,
    Effects,
}

pub(super) fn half(bytes: &[u8], offset: usize) -> usize {
    usize::from(bytes[offset]) + 256 * usize::from(bytes[offset + 1])
}

pub(super) struct Text<'a> {
    pub(super) io: &'a [u8],
    pub(super) tiles: &'a [u8],
    pub(super) extended: &'a [u8],
    pub(super) standard: &'a [u8],
}

impl Text<'_> {
    // Work per dot, front to back. Each 32x32 screen block contains 1024
    // little-endian map entries; wide and narrow tiles share that map format.
    pub(super) fn dot(&self, layer: usize, x: usize, y: usize) -> Option<usize> {
        let control = half(self.io, 8 + layer * 2);
        let width = if control & 0x4000 == 0 { 256 } else { 512 };
        let height = if control & 0x8000 == 0 { 256 } else { 512 };
        let sx = (x + half(self.io, 16 + layer * 4)) % width;
        let sy = (y + half(self.io, 18 + layer * 4)) % height;
        let block = sy / 256 * (width / 256) + sx / 256;
        let cell = (sy / 8 % 32) * 32 + (sx / 8 % 32);
        let offset = 2048 * ((control / 256) % 32 + block) + 2 * cell;
        let tile = half(self.tiles, offset % self.tiles.len());
        let col = if tile & 0x400 == 0 {
            sx % 8
        } else {
            7 - sx % 8
        };
        let row = if tile & 0x800 == 0 {
            sy % 8
        } else {
            7 - sy % 8
        };
        let at = 64 * (tile % 1024) + 8 * row + col;
        let base = 16384 * ((control / 4) % 16);
        let bank = tile / 4096;
        if control & 128 == 0 {
            let packed = usize::from(self.tiles[(base + at / 2) % self.tiles.len()]);
            let ink = if col.is_multiple_of(2) {
                packed % 16
            } else {
                packed / 16
            };
            (ink != 0).then(|| half(self.standard, 32 * bank + 2 * ink))
        } else {
            let ink = usize::from(self.tiles[(base + at) % self.tiles.len()]);
            let slot = if layer < 2 && control & 0x2000 != 0 {
                layer + 2
            } else {
                layer
            };
            (ink != 0).then(|| half(self.extended, 8192 * slot + 512 * bank + 2 * ink))
        }
    }
}

pub(super) fn output(color: usize, weight: usize) -> u32 {
    let mut result = 255;
    for divisor in [1, 32, 1024] {
        let value = color / divisor % 32;
        let byte = if weight == 0 {
            value * 8 + value / 4
        } else {
            let input = value * 2 + value / 16;
            let lit = (input * (16 - weight) + 63 * weight) / 16;
            lit * 4 + lit / 16
        };
        result = result * 256 + byte as u32;
    }
    result
}

struct Prediction {
    panels: [Vec<u32>; 2],
    owners: [usize; 5],
    transparent: usize,
    overlaps: usize,
}

fn predict(m: &Machine) -> Result<Prediction, Unsupported> {
    let regs = &m.hw.io[0];
    let io = &regs[0x1000..];
    let power = half(regs, 0x304);
    let display = half(io, 0);
    let light = half(io, 0x6c);
    // The main engine is driven to full white by master brightness. B has
    // four text layers with extended palettes, no windows or active objects.
    if power & 0x203 != 0x203
        || half(regs, 2) & 3 != 1
        || half(io, 2) & 0x4001 != 0x4001
        || display & 0xe087 != 0
        || half(regs, 0x6c) != 0x4010
    {
        return Err(Unsupported::Display);
    }
    if regs[0x242] != 0x84 || regs[0x248] != 0x82 || regs[0x249] & 0x83 == 0x81 {
        return Err(Unsupported::Banks);
    }
    if (light != 0 && light >> 14 != 1)
        || half(io, 0x50) & 63 != 0
        || (0..4).any(|i| io[8 + i * 2] & 64 != 0)
    {
        return Err(Unsupported::Effects);
    }
    let (physical, palettes, oam) = m.hw.video.scanout_storage();
    if display & 0x1000 != 0
        && oam[1024..]
            .as_chunks::<8>()
            .0
            .iter()
            .any(|entry| entry[1] & 3 != 2)
    {
        return Err(Unsupported::Objects);
    }
    let text = Text {
        io,
        tiles: &physical[0x40000..0x60000],
        extended: &physical[0x98000..0xa0000],
        standard: &palettes[1024..1536],
    };
    let mut order = [0, 1, 2, 3];
    order.sort_unstable_by_key(|&layer| (io[8 + layer * 2] % 4, layer));
    let mut out = Prediction {
        panels: std::array::from_fn(|_| vec![u32::MAX; PIXELS]),
        owners: [0; 5],
        transparent: 0,
        overlaps: 0,
    };
    let screen = power >> 15;
    for pos in 0..PIXELS {
        let mut winner = None;
        let mut opaque = 0;
        for layer in order {
            if display & (256 << layer) == 0 {
                continue;
            }
            if let Some(color) = text.dot(layer, pos % 256, pos / 256) {
                winner.get_or_insert((layer, color));
                opaque += 1;
            } else {
                out.transparent += 1;
            }
        }
        let (owner, color) = winner.unwrap_or((4, half(text.standard, 0)));
        out.owners[owner] += 1;
        out.overlaps += usize::from(opaque > 1);
        out.panels[screen][pos] = output(color, (light % 32).min(16));
    }
    Ok(out)
}

fn mismatch(reference: &Prediction, m: &Machine) -> Option<(usize, usize, usize)> {
    let (top, bottom) = m.screens();
    for (p, actual) in [top, bottom].into_iter().enumerate() {
        assert_eq!(actual.len(), PIXELS);
        if let Some(at) = actual
            .iter()
            .zip(&reference.panels[p])
            .position(|(a, b)| a != b)
        {
            return Some((p, at % 256, at / 256));
        }
    }
    None
}

fn two_layers() -> Machine {
    let mut m = system(&[HALT], &[HALT], true);
    let h = &mut m.hw;
    h.write::<true, 4>(0x0400_0000, 1 << 16, false);
    h.write::<true, 2>(0x0400_006c, 0x4010, false);
    h.write::<true, 4>(0x0400_1000, 0x4001_0300, false);
    h.write::<true, 1>(0x0400_0242, 0x84, false);
    h.write::<true, 1>(0x0400_0248, 0x80, false);
    h.write::<true, 2>(0x0689_8002, 31, false); // red in extended palette H
    h.write::<true, 1>(0x0400_0248, 0x82, false);
    h.write::<true, 2>(0x0500_0400, 31 << 10, false); // blue backdrop
    h.write::<true, 2>(0x0500_0404, 31 << 5, false); // green
    h.write::<true, 2>(0x0400_1008, 0x0181, false); // BG0 lower priority
    h.write::<true, 2>(0x0400_100a, 0x0200, false);
    h.write::<true, 2>(0x0620_0800, 1, false);
    h.write::<true, 2>(0x0620_1000, 0x403, false); // mirror horizontally
    h.write::<true, 2>(0x0620_0040, 0x0101, false); // two opaque pixels
    h.write::<true, 2>(0x0620_0062, 0x2000, false); // only first opaque after flip
    m
}

#[test]
fn busproof_scanout_resolves_priority_transparency_and_screen_swap() {
    let mut m = two_layers();
    for (panel, priority, first) in [(0, 1, 0xff00_ff00), (1, 0, 0xffff_0000)] {
        m.hw.write::<true, 2>(0x0400_0304, 0x203 | (panel << 15), false);
        m.hw.write::<true, 2>(0x0400_1008, 0x180 | priority, false);
        let expected = predict(&m).unwrap();
        assert_eq!(expected.overlaps, 1);
        assert_eq!(
            &expected.panels[panel as usize][..3],
            &[first, 0xffff_0000, 0xff00_00ff]
        );
        m.frame(0, None, true).unwrap();
        assert_eq!(mismatch(&expected, &m), None);
    }
}

#[test]
fn busproof_scanout_refuses_unmodeled_inputs_before_comparison() {
    for (offset, value, reason) in [
        (0x1000, 0x0301, Unsupported::Display),
        (0x1000, 0x1300, Unsupported::Objects),
        (0x0248, 0x80, Unsupported::Banks),
        (0x1050, 0x41, Unsupported::Effects),
    ] {
        let mut m = two_layers();
        m.hw.write::<true, 2>(0x0400_0000 + offset, value, false);
        assert_eq!(predict(&m).err(), Some(reason));
    }
}

#[test]
#[ignore = "explicit private EU image and expected SHA-256"]
fn private_eu_scanout() {
    let path = std::env::var_os("SKY_SCAN_IMAGE").unwrap();
    let sha = std::env::var("SKY_SCAN_SHA").unwrap();
    let cart = Cartridge::open(std::path::Path::new(&path), &sha).unwrap();
    let mut m = Machine::new(cart);
    let mut previous = None;
    let mut changes = 0;
    for frame in 1..=66 {
        if !matches!(frame, 38..=41 | 50 | 66) {
            m.frame(0, None, true).unwrap();
            continue;
        }
        let start = Instant::now();
        let mut expected = predict(&m).unwrap();
        let elapsed = start.elapsed();
        m.frame(0, None, true).unwrap();
        assert_eq!(mismatch(&expected, &m), None, "frame {frame}");
        let top = &expected.panels[0];
        assert!(top.iter().any(|v| *v != top[0]));
        assert_eq!(expected.transparent, 3 * PIXELS);
        assert_eq!(expected.owners, [0, 0, 0, PIXELS, 0]);
        let changed = previous.as_ref().is_some_and(|last| last != top);
        assert_eq!(changed, matches!(frame, 39 | 41 | 50 | 66), "frame {frame}");
        changes += usize::from(changed);
        previous = Some(top.clone());
        println!(
            "scanout frame={frame} active={:?} transparent={} overlaps={} changed={changed} reference_us={}",
            expected.owners,
            expected.transparent,
            expected.overlaps,
            elapsed.as_micros()
        );
        for p in 0..2 {
            let at = [17, PIXELS - 1][p];
            expected.panels[p][at] ^= 1;
            assert_eq!(mismatch(&expected, &m), Some((p, at % 256, at / 256)));
            expected.panels[p][at] ^= 1;
        }
    }
    assert_eq!(changes, 4);
}
