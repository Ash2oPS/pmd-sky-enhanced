//! Full readbacks of both phases and rotating scanlines for all later samples.
use super::Output;
use super::scene::{self, Case, HEIGHT, TILE, WIDTHS};
use gpu_probe::wgpu;

#[derive(Default)]
pub struct Golden([[Vec<u8>; 2]; 2]);

#[derive(Default)]
pub struct Counts {
    pub pixels: usize,
    pub rounded: usize,
    pub max_error: u8,
}

struct Region {
    index: usize,
    y: u32,
    lines: u32,
    pitch: u32,
    offset: u64,
}

pub struct Layout {
    regions: [Region; 4],
    pub bytes: u64,
    sample: usize,
}

impl Layout {
    pub fn new(sample: usize) -> Self {
        let n = sample as u32;
        let mut bytes = 256; // Four 64-bit timestamps, then alignment padding.
        let regions = std::array::from_fn(|i| {
            let index = i / 2;
            let (start, height, step) = if i % 2 == 0 {
                (0, TILE, 1)
            } else {
                (TILE, HEIGHT - TILE, 137)
            };
            let (y, lines) = if sample < 2 {
                (start, height)
            } else {
                (start + (step * n) % height, 1)
            };
            let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
            let pitch = (WIDTHS[index] * 4).next_multiple_of(align);
            let offset = bytes;
            bytes += u64::from(pitch * lines);
            Region {
                index,
                y,
                lines,
                pitch,
                offset,
            }
        });
        Self {
            regions,
            bytes,
            sample,
        }
    }

    pub fn copy(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        targets: &[Output; 2],
        buffer: &wgpu::Buffer,
    ) {
        for r in &self.regions {
            let mut src = targets[r.index].target.as_image_copy();
            src.origin.y = r.y;
            encoder.copy_texture_to_buffer(
                src,
                wgpu::TexelCopyBufferInfo {
                    buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: r.offset,
                        bytes_per_row: Some(r.pitch),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: WIDTHS[r.index],
                    height: r.lines,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    pub fn verify(
        &self,
        case: Case,
        data: &[u8],
        golden: &mut Golden,
        counts: &mut Counts,
    ) -> Result<(), String> {
        let phase = self.sample % 2;
        for r in &self.regions {
            let width = WIDTHS[r.index];
            let line_bytes = width as usize * 4;
            let nominal = &mut golden.0[phase][r.index];
            for dy in 0..r.lines {
                let y = r.y + dy;
                let start = r.offset as usize + (dy * r.pitch) as usize;
                let line = &data[start..start + line_bytes];
                if case.same_image() {
                    let pos = y as usize * line_bytes;
                    if self.sample < 2 && nominal.len() == pos {
                        nominal.extend_from_slice(line);
                    } else if nominal.get(pos..pos + line_bytes) != Some(line) {
                        return Err(format!(
                            "{case:?} sample={} width={width} row={y} differs from first equivalent GPU output",
                            self.sample
                        ));
                    }
                }
                for (x, pixel) in line.as_chunks::<4>().0.iter().enumerate() {
                    let expected = scene::reference(case, width, x as u32, y, phase as u32);
                    let Some(error) = expected.difference(pixel) else {
                        return Err(format!(
                            "{case:?} sample={} width={width} x={x} y={y} actual={pixel:?} expected={expected:?}",
                            self.sample
                        ));
                    };
                    counts.pixels += 1;
                    counts.rounded += usize::from(error > 0);
                    counts.max_error = counts.max_error.max(error);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readback_covers_both_outputs_and_excludes_padding() {
        for n in 0..super::super::WARMUP + super::super::SAMPLES {
            let layout = Layout::new(n);
            let mut next = 256;
            let mut pixels = 0;
            for r in layout.regions {
                assert_eq!(r.offset, next);
                assert!(r.y + r.lines <= HEIGHT);
                assert!(r.pitch >= WIDTHS[r.index] * 4);
                assert_eq!(r.pitch % 256, 0);
                next += u64::from(r.pitch * r.lines);
                pixels += WIDTHS[r.index] * r.lines;
            }
            assert_eq!(layout.bytes, next);
            assert_eq!(pixels, if n < 2 { 3_412_800 } else { 6_320 });
        }
    }

    #[test]
    fn equivalent_gpu_outputs_must_match_even_within_the_cpu_rounding_bound() {
        let layout = Layout::new(2);
        let mut data = vec![0; layout.bytes as usize];
        let mut golden = Golden::default();
        let mut change = None;
        for r in &layout.regions {
            let width = WIDTHS[r.index];
            let image = &mut golden.0[0][r.index];
            image.resize((4 * width * r.y) as usize, 0);
            for x in 0..width {
                let expected = scene::reference(Case::Packed, width, x, r.y, 0);
                let pos = r.offset as usize + (4 * x) as usize;
                data[pos..pos + 4].copy_from_slice(&expected.rgba);
                image.extend_from_slice(&expected.rgba);
                if expected.tolerance > 0 {
                    change = Some(pos);
                }
            }
        }
        let mut counts = Counts::default();
        layout
            .verify(Case::Switch, &data, &mut golden, &mut counts)
            .unwrap();
        assert_eq!(counts.pixels, 6320);
        data[change.unwrap()] ^= 1;
        let error = layout
            .verify(Case::Switch, &data, &mut golden, &mut counts)
            .unwrap_err();
        assert!(error.contains("differs from first equivalent GPU output"));
    }
}
