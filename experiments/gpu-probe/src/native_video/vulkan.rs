//! Reuse two targets. Copy each result before the next method can overwrite it.
use super::{Config, HEIGHT, PAIR_BYTES, SCREEN_PIXELS, WIDTH};
use gpu_probe::{Gpu, wgpu};

const SOURCE: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;
const DEST: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Uint;
const STAMPS: usize = 64;
pub(super) const READBACK: usize = 2 * PAIR_BYTES + STAMPS;
pub(super) const TEXTURES: usize = 2 * PAIR_BYTES;
pub(super) const RESOLVE: usize = STAMPS;

fn image(gpu: &Gpu, source: bool) -> Result<wgpu::Texture, String> {
    use wgpu::TextureUsages as Usage;
    let (format, usage, height) = if source {
        (SOURCE, Usage::COPY_DST | Usage::TEXTURE_BINDING, HEIGHT * 2)
    } else {
        (DEST, Usage::RENDER_ATTACHMENT | Usage::COPY_SRC, HEIGHT)
    };
    if !gpu
        .adapter
        .get_texture_format_features(format)
        .allowed_usages
        .contains(usage)
    {
        return Err(format!(
            "native-video: {format:?} does not support {usage:?}"
        ));
    }
    Ok(gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("native video probe"),
        size: wgpu::Extent3d {
            width: WIDTH as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        texture_binding_view_dimension: None,
        format,
        usage,
        view_formats: &[],
    }))
}

struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl Target {
    fn new(gpu: &Gpu) -> Result<Self, String> {
        let texture = image(gpu, false)?;
        let view = texture.create_view(&Default::default());
        Ok(Self { texture, view })
    }
}

pub(super) struct Vulkan {
    source: wgpu::Texture,
    target: [Target; 2],
    pipeline: [wgpu::RenderPipeline; 2],
    group: wgpu::BindGroup,
    queries: Option<wgpu::QuerySet>,
    resolve: wgpu::Buffer,
    pub readback: wgpu::Buffer,
}

impl Vulkan {
    pub fn new(gpu: &Gpu) -> Result<Self, String> {
        if gpu.adapter.get_info().backend != wgpu::Backend::Vulkan {
            return Err("native-video requires Vulkan".into());
        }
        let source = image(gpu, true)?;
        let target = [Target::new(gpu)?, Target::new(gpu)?];
        let shader = gpu
            .device
            .create_shader_module(wgpu::include_wgsl!("../native_video.wgsl"));
        let pipeline = ["copied", "composed"].map(|entry| {
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(entry),
                    layout: None,
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some(entry),
                        compilation_options: Default::default(),
                        targets: &[Some(DEST.into())],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        });
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("native ARGB pair"),
            layout: &pipeline[0].get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(
                    &source.create_view(&Default::default()),
                ),
            }],
        });
        let queries = gpu
            .device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
            .then(|| {
                gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: None,
                    ty: wgpu::QueryType::Timestamp,
                    count: 8,
                })
            });
        let buffer = |usage, size: usize| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size as u64,
                usage,
                mapped_at_creation: false,
            })
        };
        let resolve = buffer(
            wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            RESOLVE,
        );
        let readback = buffer(
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            READBACK,
        );
        Ok(Self {
            source,
            target,
            pipeline,
            group,
            queries,
            resolve,
            readback,
        })
    }

    pub fn upload(&self, gpu: &Gpu, bytes: &[u8]) {
        gpu.queue.write_texture(
            self.source.as_image_copy(),
            bytes,
            wgpu::TexelCopyBufferLayout {
                bytes_per_row: Some((WIDTH * 4) as u32),
                ..Default::default()
            },
            self.source.size(),
        );
    }

    pub fn encode(&self, gpu: &Gpu, config: Config, reverse: bool) -> wgpu::CommandBuffer {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        for method in if reverse { [1, 0] } else { [0, 1] } {
            for (panel, target) in self.target.iter().enumerate() {
                let slot = 2 * method + panel;
                let timestamps =
                    self.queries
                        .as_ref()
                        .map(|query_set| wgpu::RenderPassTimestampWrites {
                            query_set,
                            beginning_of_pass_write_index: Some((2 * slot) as u32),
                            end_of_pass_write_index: Some((2 * slot + 1) as u32),
                        });
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &target.view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        timestamp_writes: timestamps,
                        ..Default::default()
                    });
                    pass.set_pipeline(&self.pipeline[method]);
                    if method == 0 {
                        pass.set_bind_group(0, &self.group, &[]);
                    }
                    let settings = config.0 * 2 + panel as u32;
                    pass.draw(0..3, settings..settings + 1);
                }
                encoder.copy_texture_to_buffer(
                    target.texture.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &self.readback,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: (slot * SCREEN_PIXELS * 4) as u64,
                            bytes_per_row: Some((WIDTH * 4) as u32),
                            rows_per_image: None,
                        },
                    },
                    target.texture.size(),
                );
            }
        }
        if let Some(q) = &self.queries {
            encoder.resolve_query_set(q, 0..8, &self.resolve, 0);
            encoder.copy_buffer_to_buffer(
                &self.resolve,
                0,
                &self.readback,
                (PAIR_BYTES * 2) as u64,
                STAMPS as u64,
            );
        }
        encoder.finish()
    }

    pub fn times(&self, gpu: &Gpu, data: &[u8]) -> Result<Option<[f64; 2]>, String> {
        if self.queries.is_none() {
            return Ok(None);
        }
        let ticks = data[2 * PAIR_BYTES..].as_chunks::<8>().0;
        let mut times = [0.; 2];
        for (i, pair) in ticks.as_chunks::<2>().0.iter().enumerate() {
            let elapsed = u64::from_le_bytes(pair[1])
                .checked_sub(u64::from_le_bytes(pair[0]))
                .ok_or("reversed timestamps")?;
            times[i / 2] += elapsed as f64 * f64::from(gpu.queue.get_timestamp_period()) / 1000.;
        }
        Ok(Some(times))
    }
}
