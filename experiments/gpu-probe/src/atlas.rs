//! Independent, opt-in textured workload. The original tile probe is unchanged.
mod check;
mod scene;

use check::{Counts, Golden, Layout};
use gpu_probe::{Gpu, wgpu};
use scene::{Case, HEIGHT, ROWS, STRIDE, TILE, WIDTHS};
use std::error::Error;
use std::time::Instant;

use super::{FORMAT, print_stats, texture};

const WARMUP: usize = 20;
const SAMPLES: usize = 240;

fn pipeline(gpu: &Gpu, blend: bool) -> wgpu::RenderPipeline {
    let shader = gpu
        .device
        .create_shader_module(wgpu::include_wgsl!("atlas.wgsl"));
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("atlas"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: u64::from(STRIDE),
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Uint32x4],
                })],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: blend.then_some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn bind(gpu: &Gpu, pipeline: &wgpu::RenderPipeline, page: Option<u32>) -> wgpu::BindGroup {
    let size = wgpu::Extent3d {
        width: scene::TEX_WIDTH,
        height: scene::TEX_HEIGHT,
        depth_or_array_layers: 1,
    };
    let atlas = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("arithmetic atlas"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        texture_binding_view_dimension: None,
        format: FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        atlas.as_image_copy(),
        &scene::atlas(page),
        wgpu::TexelCopyBufferLayout {
            bytes_per_row: Some(size.width * 4),
            ..Default::default()
        },
        size,
    );
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(&atlas.create_view(&Default::default())),
        }],
    })
}

struct Output {
    target: wgpu::Texture,
    view: wgpu::TextureView,
    instances: [Vec<u8>; 2],
    buffer: wgpu::Buffer,
}

impl Output {
    fn new(gpu: &Gpu, width: u32) -> Self {
        let target = texture(gpu, width, HEIGHT);
        let view = target.create_view(&Default::default());
        let instances = [0, 1].map(|phase| scene::instances(width, phase));
        let buffer = Self::allocate(gpu, width);
        Self {
            target,
            view,
            instances,
            buffer,
        }
    }

    fn allocate(gpu: &Gpu, width: u32) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tile instances"),
            size: Case::Packed.bytes(width).len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn update(&mut self, gpu: &Gpu, case: Case, sample: usize) {
        let width = self.target.width();
        if case == Case::Fresh {
            self.buffer = Self::allocate(gpu, width);
        }
        let range = if sample == 0 { Case::Packed } else { case }.bytes(width);
        gpu.queue.write_buffer(
            &self.buffer,
            range.start as u64,
            &self.instances[sample % 2][range],
        );
    }

    fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        mode: &Mode,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            timestamp_writes: timestamps,
            ..Default::default()
        });
        pass.set_pipeline(mode.pipeline);
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        let cols = self.target.width() / TILE;
        if mode.case != Case::Switch {
            pass.set_bind_group(0, &mode.groups[0], &[]);
        }
        if mode.case.split() {
            for row in 0..2 * ROWS {
                if mode.case == Case::Switch {
                    pass.set_bind_group(0, &mode.groups[row as usize % 2], &[]);
                }
                pass.draw(0..6, row * cols..(row + 1) * cols);
            }
        } else {
            let start = if mode.case == Case::Single {
                ROWS * cols
            } else {
                0
            };
            pass.draw(0..6, start..2 * ROWS * cols);
        }
    }
}

struct Mode<'a> {
    case: Case,
    pipeline: &'a wgpu::RenderPipeline,
    groups: &'a [wgpu::BindGroup],
}

fn measure(gpu: &Gpu, mode: Mode<'_>, golden: &mut Golden) -> Result<(), Box<dyn Error>> {
    let case = mode.case;
    let mut outputs = WIDTHS.map(|width| Output::new(gpu, width));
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
        size: Layout::new(0).bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut counts = Counts::default();
    let mut upload = Vec::with_capacity(SAMPLES);
    let mut encode = Vec::with_capacity(SAMPLES);
    let mut submitted = Vec::with_capacity(SAMPLES);
    let mut times = Vec::with_capacity(SAMPLES);
    let mut wall = Vec::with_capacity(SAMPLES);

    for sample in 0..WARMUP + SAMPLES {
        let layout = Layout::new(sample);
        let start = Instant::now();
        for output in &mut outputs {
            output.update(gpu, case, sample);
        }
        let ready = Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        for (i, output) in outputs.iter().enumerate() {
            let timestamps = queries
                .as_ref()
                .map(|query_set| wgpu::RenderPassTimestampWrites {
                    query_set,
                    beginning_of_pass_write_index: Some(i as u32 * 2),
                    end_of_pass_write_index: Some(i as u32 * 2 + 1),
                });
            output.draw(&mut encoder, &mode, timestamps);
        }
        let encoded = ready.elapsed().as_secs_f64() * 1e6;
        if let Some(q) = &queries {
            encoder.resolve_query_set(q, 0..4, &results, 0);
            encoder.copy_buffer_to_buffer(&results, 0, &readback, 0, 32);
        }
        layout.copy(&mut encoder, &outputs, &readback);
        gpu.queue.submit([encoder.finish()]);
        let submit = start.elapsed().as_secs_f64() * 1e6;
        let (send, recv) = std::sync::mpsc::sync_channel(1);
        let slice = readback.slice(..layout.bytes);
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = send.send(r);
        });
        gpu.wait()?;
        recv.try_recv()??;
        let elapsed = start.elapsed().as_secs_f64() * 1e6;
        {
            let data = slice.get_mapped_range()?;
            layout.verify(case, &data, golden, &mut counts)?;
            if sample >= WARMUP {
                wall.push(elapsed);
                upload.push(ready.duration_since(start).as_secs_f64() * 1e6);
                encode.push(encoded);
                submitted.push(submit);
                if queries.is_some() {
                    let ts = |n: usize| u64::from_le_bytes(data[..32].as_chunks::<8>().0[n]);
                    let ticks = ts(1).checked_sub(ts(0)).ok_or("reversed timestamps")?
                        + ts(3).checked_sub(ts(2)).ok_or("reversed timestamps")?;
                    times.push(ticks as f64 * f64::from(gpu.queue.get_timestamp_period()) / 1000.);
                }
            }
        }
        readback.unmap();
    }
    let bytes: usize = WIDTHS.iter().map(|&w| case.bytes(w).len()).sum();
    let layers = if case == Case::Single { 1 } else { 2 };
    let draws = if case.split() { 4 * ROWS } else { 2 };
    let binds = if case == Case::Switch { draws } else { 2 };
    println!(
        "atlas={case:?} layers={layers} draws={draws} binds={binds} upload_bytes={bytes} pixels=ok checked={} rounded={} max_rgb_error={}",
        counts.pixels, counts.rounded, counts.max_error
    );
    print_stats("cpu_update", upload);
    print_stats("cpu_draw_encode", encode);
    print_stats("cpu_through_submit", submitted);
    print_stats("gpu_both_passes", times);
    print_stats("sync_readback", wall);
    Ok(())
}

pub fn run(reverse: bool) -> Result<(), Box<dyn Error>> {
    use Case::*;
    let gpu = Gpu::open(true)?;
    let adapter = gpu.adapter.get_info();
    println!(
        "probe=atlas targets=1920x1080+1240x1080 adapter={} backend={:?} driver={} warmup={WARMUP} samples={SAMPLES} reverse={reverse}",
        adapter.name, adapter.backend, adapter.driver_info
    );
    let blend = pipeline(&gpu, true);
    let replace = pipeline(&gpu, false);
    let full = [bind(&gpu, &blend, None)];
    let pages = [0, 1].map(|p| bind(&gpu, &blend, Some(p)));
    let opaque = [bind(&gpu, &replace, None)];
    let mut golden = Golden::default();
    let mut cases = [Packed, Rows, Switch, Single, Replace, Patch, Fresh];
    if reverse {
        cases.reverse();
    }
    for case in cases {
        let (pipeline, groups): (_, &[_]) = match case {
            Switch => (&blend, &pages),
            Replace => (&replace, &opaque),
            _ => (&blend, &full),
        };
        measure(
            &gpu,
            Mode {
                case,
                pipeline,
                groups,
            },
            &mut golden,
        )?;
    }
    println!("atlas_complete cases=7 equivalent=5 phases=2");
    Ok(())
}
