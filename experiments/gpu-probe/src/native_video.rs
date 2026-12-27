//! Native-sized video test. One scalar specification, three independently checked paths.
mod reference;
mod scene;
mod vulkan;

use super::print_stats;
use gpu_probe::{Gpu, wgpu};
use scene::Scene;
use sky_nds::{HEIGHT, WIDTH};
use std::error::Error;
use std::time::Instant;
use vulkan::Vulkan;

// Both the shader and the fixture require the original hardware dimensions.
const _: () = assert!(WIDTH == 256 && HEIGHT == 192);
const SCREEN_PIXELS: usize = WIDTH * HEIGHT;
const PAIR_PIXELS: usize = 2 * SCREEN_PIXELS;
const PAIR_BYTES: usize = 4 * PAIR_PIXELS;
const PHASES: usize = 16;
const CONFIGS: usize = PHASES * 4;
const WARMUP: usize = PHASES;
const SAMPLES: usize = CONFIGS * 3;

#[derive(Clone, Copy, Debug)]
struct Config(u32);
impl Config {
    fn new(index: usize, reverse: bool) -> Self {
        let n = index % CONFIGS;
        Self(if reverse { CONFIGS - 1 - n } else { n } as u32)
    }
    fn phase(self) -> u32 {
        self.0 & 15
    }
    fn inverted(self) -> bool {
        self.0 & 16 != 0
    }
    fn swap(self) -> bool {
        self.0 & 32 != 0
    }
}

struct Stats {
    times: [Vec<f64>; 9],
    edges: [usize; 4],
    measured: [usize; CONFIGS],
}

impl Stats {
    fn new() -> Self {
        Self {
            times: std::array::from_fn(|_| Vec::with_capacity(SAMPLES)),
            edges: [0; 4],
            measured: [0; CONFIGS],
        }
    }

    fn finish(self) -> Result<(), String> {
        if self.measured.iter().any(|&count| count != 3) || self.edges.contains(&0) {
            return Err("native-video: missing configuration or edge coverage".into());
        }
        let labels = [
            "cpu_prepare",
            "cpu_video_pair",
            "cpu_copy_pair",
            "cpu_write_texture",
            "cpu_encode",
            "cpu_upload_through_submit",
            "sync_upload_through_readback",
            "gpu_copied_pair",
            "gpu_composed_pair",
        ];
        for (label, values) in labels.into_iter().zip(self.times) {
            print_stats(label, values);
        }
        let checked = PAIR_PIXELS * (SAMPLES + WARMUP);
        let [left, right, top, bottom] = self.edges;
        println!("native_edges left={left} right={right} top={top} bottom={bottom}");
        println!(
            "native_complete configs={CONFIGS} phases={PHASES} checked_each={checked} checked_total={} pixels=ok",
            checked * 3
        );
        Ok(())
    }
}

pub fn run(reverse: bool) -> Result<(), Box<dyn Error>> {
    let gpu = Gpu::open(true)?;
    let adapter = gpu.adapter.get_info();
    let vk = Vulkan::new(&gpu)?;
    let mut scene = Scene::new();
    let mut upload = vec![[0u8; 4]; PAIR_PIXELS];
    let mut expected = vec![0u32; PAIR_PIXELS];
    let mut stats = Stats::new();
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    println!(
        "probe=native_video targets={WIDTH}x{HEIGHT}+{WIDTH}x{HEIGHT} adapter={} backend={:?} driver={} warmup={WARMUP} samples={SAMPLES} reverse={reverse}",
        adapter.name, adapter.backend, adapter.driver_info
    );
    println!(
        "native_bytes pair={PAIR_BYTES} host_upload={} host_reference={} gpu_textures={} gpu_readback={} gpu_resolve={} scene_inline={}",
        size_of_val(upload.as_slice()),
        size_of_val(expected.as_slice()),
        vulkan::TEXTURES,
        vulkan::READBACK,
        vulkan::RESOLVE,
        size_of::<Scene>()
    );

    for index in 0..WARMUP + SAMPLES {
        let config = Config::new(index, reverse);
        let start = Instant::now();
        scene.prepare(config);
        let prepared = Instant::now();
        scene.draw();
        let drawn = Instant::now();
        scene.copy(&mut upload);
        let copied = Instant::now();
        vk.upload(&gpu, upload.as_flattened());
        let uploaded = Instant::now();
        let commands = vk.encode(&gpu, config, reverse);
        let encoded = Instant::now();
        gpu.queue.submit([commands]);
        let submitted = Instant::now();
        let slice = vk.readback.slice(..);
        let callback = tx.clone();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = callback.send(r);
        });
        gpu.wait()?;
        rx.try_recv()??;
        {
            let buffer = slice.get_mapped_range()?;
            let ready = Instant::now();
            let edges = reference::fill(config, &mut expected)?;
            scene.check(&expected, config)?;
            reference::verify_rgba(config, &buffer[..PAIR_BYTES], &expected, "Vulkan copied")?;
            reference::verify_rgba(
                config,
                &buffer[PAIR_BYTES..2 * PAIR_BYTES],
                &expected,
                "Vulkan composed",
            )?;
            if index >= WARMUP {
                stats.measured[config.0 as usize] += 1;
                for (sum, n) in stats.edges.iter_mut().zip(edges) {
                    *sum += n;
                }
                let intervals = [
                    prepared - start,
                    drawn - prepared,
                    copied - drawn,
                    uploaded - copied,
                    encoded - uploaded,
                    submitted - copied,
                    ready - copied,
                ];
                for (dest, dt) in stats.times.iter_mut().zip(intervals) {
                    dest.push(dt.as_secs_f64() * 1e6);
                }
                if let Some([a, b]) = vk.times(&gpu, &buffer)? {
                    stats.times[7].push(a);
                    stats.times[8].push(b);
                }
            }
        }
        vk.readback.unmap();
    }
    stats.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_video_matches_all_reference_pixels_in_both_panel_orders() {
        let mut scene = Scene::new();
        let mut expected = vec![0u32; PAIR_PIXELS];
        let mut prior = vec![0u32; PAIR_PIXELS];
        let mut bytes = vec![[0u8; 4]; PAIR_PIXELS];
        for i in 0..CONFIGS {
            let c = Config::new(i, false);
            let edges = reference::fill(c, &mut expected).unwrap();
            assert!(edges.into_iter().all(|n| n > 0));
            scene.prepare(c);
            scene.draw();
            scene.check(&expected, c).unwrap();
            scene.copy(&mut bytes);
            for (p, packed) in expected.iter().zip(&bytes) {
                assert_eq!(*p, u32::from_le_bytes(*packed));
            }
            assert_ne!(&expected[..SCREEN_PIXELS], &expected[SCREEN_PIXELS..]);
            assert_ne!(expected, prior);
            std::mem::swap(&mut prior, &mut expected);
        }
    }

    #[test]
    fn swapping_is_independent_of_priority_and_hits_every_boundary() {
        let mut first = vec![0; PAIR_PIXELS];
        let mut other = vec![0; PAIR_PIXELS];
        for p in 0..PHASES {
            reference::fill(Config(p as u32), &mut first).unwrap();
            reference::fill(Config(p as u32 + 32), &mut other).unwrap();
            assert_eq!(first[..SCREEN_PIXELS], other[SCREEN_PIXELS..]);
            assert_eq!(first[SCREEN_PIXELS..], other[..SCREEN_PIXELS]);
            reference::fill(Config(p as u32 + 16), &mut other).unwrap();
            for screen in 0..2 {
                let different = |x: usize, y: usize| {
                    let i = screen * SCREEN_PIXELS + y * WIDTH + x;
                    first[i] != other[i]
                };
                for x in [0, WIDTH - 1] {
                    assert!((0..HEIGHT).any(|y| different(x, y)));
                }
                for y in [0, HEIGHT - 1] {
                    assert!((0..WIDTH).any(|x| different(x, y)));
                }
            }
        }
    }

    #[test]
    fn malformed_length_stale_screen_and_single_channel_changes_are_rejected() {
        let mut bytes = vec![0u8; PAIR_BYTES];
        let mut expected = vec![0u32; PAIR_PIXELS];
        let c = Config(51);
        reference::fill(c, &mut expected).unwrap();
        for (pixel, &argb) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(&expected) {
            let [a, r, g, b] = argb.to_be_bytes();
            *pixel = [r, g, b, a];
        }
        let verify = |data: &[u8]| reference::verify_rgba(c, data, &expected, "control");
        verify(&bytes).unwrap();
        assert!(verify(&bytes[4..]).is_err());
        for i in [
            0,
            1,
            2,
            3,
            PAIR_BYTES / 2 - 1,
            PAIR_BYTES / 2,
            PAIR_BYTES - 1,
        ] {
            bytes[i] ^= 1;
            assert!(verify(&bytes).is_err());
            bytes[i] ^= 1;
        }
        bytes.rotate_left(PAIR_BYTES / 2);
        assert!(verify(&bytes).is_err());
    }
}
