use gpu_probe::{Gpu, TILES, draw, wgpu};
use std::error::Error;
use std::time::Instant;

mod atlas;
#[cfg(feature = "native-video")]
mod native_video;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const WARMUP: usize = 30;
const SAMPLES: usize = 1200;

fn texture(gpu: &Gpu, width: u32, height: u32) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        texture_binding_view_dimension: None,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn print_stats(label: &str, mut values: Vec<f64>) {
    if values.is_empty() {
        println!("{label}=unavailable");
        return;
    }
    values.sort_unstable_by(f64::total_cmp);
    let at = |permille: usize| values[(permille * values.len()).div_ceil(1000) - 1];
    println!(
        "{label}_us n={} mean={:.2} p50={:.2} p95={:.2} p99={:.2} p999={:.2} max={:.2}",
        values.len(),
        values.iter().sum::<f64>() / values.len() as f64,
        at(500),
        at(950),
        at(990),
        at(999),
        at(1000)
    );
}

fn run(gpu: &Gpu, pipeline: &wgpu::RenderPipeline, batch: u32) -> Result<(), Box<dyn Error>> {
    let targets = [texture(gpu, 1920, 1080), texture(gpu, 1240, 1080)];
    let views = targets
        .each_ref()
        .map(|t| t.create_view(&Default::default()));
    let queries = gpu
        .device
        .features()
        .contains(wgpu::Features::TIMESTAMP_QUERY)
        .then(|| {
            gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
                label: None,
                ty: wgpu::QueryType::Timestamp,
                count: 4,
            })
        });
    let results = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 32,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 48,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut time_gpu = Vec::with_capacity(SAMPLES);
    let mut wall = Vec::with_capacity(SAMPLES);
    let mut encode = Vec::with_capacity(SAMPLES);
    let mut submitted = Vec::with_capacity(SAMPLES);
    for sample in 0..SAMPLES + WARMUP {
        let start = Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        for (index, view) in views.iter().enumerate() {
            draw(
                &mut encoder,
                view,
                pipeline,
                queries.as_ref().map(|q| (q, index as u32 * 2)),
                batch,
            );
        }
        let encoded = start.elapsed().as_secs_f64() * 1e6;
        if let Some(q) = &queries {
            encoder.resolve_query_set(q, 0..4, &results, 0);
            encoder.copy_buffer_to_buffer(&results, 0, &readback, 0, 32);
        }
        // Verify two different cells on both surfaces in every measured sample.
        for (i, t) in targets.iter().enumerate() {
            for j in 0..2 {
                let mut src = t.as_image_copy();
                src.origin.x = if j == 0 { 1 } else { t.width() / 64 + 2 };
                src.origin.y = 1;
                encoder.copy_texture_to_buffer(
                    src,
                    wgpu::TexelCopyBufferInfo {
                        buffer: &readback,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 32 + i as u64 * 8 + j * 4,
                            ..Default::default()
                        },
                    },
                    wgpu::Extent3d {
                        width: 1,
                        height: 1,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        gpu.queue.submit([encoder.finish()]);
        let submit = start.elapsed().as_secs_f64() * 1e6;
        let (send, recv) = std::sync::mpsc::sync_channel(1);
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = send.send(r);
        });
        gpu.wait()?;
        recv.try_recv()??;
        let elapsed = start.elapsed().as_secs_f64() * 1e6;
        {
            let buffer = slice.get_mapped_range()?;
            for pixel_pair in buffer[32..].as_chunks::<8>().0 {
                if pixel_pair != &[64, 128, 32, 255, 32, 64, 128, 255] {
                    return Err(format!("unexpected readback {pixel_pair:?}").into());
                }
            }
            if sample >= WARMUP {
                wall.push(elapsed);
                encode.push(encoded);
                submitted.push(submit);
                if queries.is_some() {
                    let ts = |n: usize| u64::from_le_bytes(buffer[0..32].as_chunks::<8>().0[n]);
                    let ticks = ts(1).checked_sub(ts(0)).ok_or("reversed timestamps")?
                        + ts(3).checked_sub(ts(2)).ok_or("reversed timestamps")?;
                    time_gpu
                        .push(ticks as f64 * f64::from(gpu.queue.get_timestamp_period()) / 1000.);
                }
            }
        }
        readback.unmap();
    }
    println!(
        "targets=1920x1080+1240x1080 tiles_each={TILES} batch={batch} draws={} pixels=ok",
        2 * TILES / batch
    );
    print_stats("cpu_encode", encode);
    print_stats("cpu_through_submit", submitted);
    print_stats("gpu_both_passes", time_gpu);
    print_stats("sync_readback", wall);
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let usage = "usage: gpu-probe [--atlas|--native-video] [--reverse]";
    let mut args = std::env::args().skip(1).peekable();
    let atlas = args.next_if(|s| s == "--atlas").is_some();
    let native = !atlas && args.next_if(|s| s == "--native-video").is_some();
    let reverse = args.next_if(|s| s == "--reverse").is_some();
    if args.next().is_some() {
        return Err(usage.into());
    }
    if atlas {
        return atlas::run(reverse);
    }
    if native {
        #[cfg(feature = "native-video")]
        return native_video::run(reverse);
        #[cfg(not(feature = "native-video"))]
        return Err("rebuild gpu-probe with --features native-video".into());
    }
    let start = Instant::now();
    let gpu = Gpu::open(true)?;
    let adapter = gpu.adapter.get_info();
    let init = start.elapsed().as_millis();
    let start = Instant::now();
    let pipeline = gpu.pipeline(FORMAT);
    println!(
        "adapter={} backend={:?} driver={} device_ms={init} pipeline_us={} warmup={WARMUP}",
        adapter.name,
        adapter.backend,
        adapter.driver_info,
        start.elapsed().as_micros()
    );
    let mut cases = [TILES, 32, 1];
    if reverse {
        cases.reverse();
    }
    for batch in cases {
        run(&gpu, &pipeline, batch)?;
    }
    Ok(())
}
