use std::sync::mpsc::{self, Receiver, Sender};

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt as _;

use crate::atlas::{Atlas, MaskTexture};
use crate::color::Color;
use crate::image::Image;
use crate::mask::FastMap;
use crate::ramps::RAMP_WIDTH;
use crate::scene::{Prim, Scene, Source};

const KEEP_FRAMES: u32 = 120;
const UPLOAD_SIZE: u64 = 1 << 16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    origin: [f32; 2],
    size: [f32; 2],
}

/// Draws scenes with a device of `wgpu`.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    globals_layout: wgpu::BindGroupLayout,
    image_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    globals: wgpu::Buffer,
    globals_stride: u32,
    instances: wgpu::Buffer,
    uploads: Uploads,
    atlas: Atlas,
    masks: Masks,
    ramps: wgpu::Texture,
    known_ramps: Vec<u64>,
    bind_group: Option<wgpu::BindGroup>,
    no_image: wgpu::BindGroup,
    images: FastMap<u64, (wgpu::BindGroup, u32)>,
    layers: Vec<LayerTexture>,
    frame: u32,
}

struct Masks {
    device: wgpu::Device,
    queue: wgpu::Queue,
    texture: Option<wgpu::Texture>,
}

struct LayerTexture {
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    size: (u32, u32),
    used: u32,
}

impl Renderer {
    /// Creates a renderer for targets of this format.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture_entry(1),
                texture_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let image_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("image"),
            entries: &[texture_entry(0)],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&globals_layout), Some(&image_layout)],
            immediate_size: 0,
        });
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
            5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Uint32x2, 9 => Float32,
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Prim>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let ramps = ramp_texture(device, 32);
        let no_image = {
            let white = Image::from_rgba8(1, 1, vec![255; 4]).expect("one pixel");
            upload_image(device, queue, &image_layout, &white)
        };
        let mut masks = Masks { device: device.clone(), queue: queue.clone(), texture: None };
        let atlas = Atlas::new(device.limits().max_texture_dimension_2d, &mut masks);
        let globals_stride =
            device.limits().min_uniform_buffer_offset_alignment.max(size_of::<Globals>() as u32);
        Self {
            device: device.clone(),
            queue: queue.clone(),
            format,
            pipeline,
            globals_layout,
            image_layout,
            sampler,
            globals: buffer(device, wgpu::BufferUsages::UNIFORM, globals_stride as u64 * 4),
            globals_stride,
            instances: buffer(device, wgpu::BufferUsages::VERTEX, 1024 * size_of::<Prim>() as u64),
            uploads: Uploads::new(),
            atlas,
            masks,
            ramps,
            known_ramps: Vec::new(),
            bind_group: None,
            no_image,
            images: FastMap::default(),
            layers: Vec::new(),
            frame: 0,
        }
    }

    /// Returns the format of the targets.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Draws `scene` on `background` into `target`. Call [`Scene::finish`] before.
    pub fn render(&mut self, scene: &mut Scene, target: &wgpu::TextureView, background: Color) {
        self.frame += 1;
        let known = self.masks.texture.clone();
        self.atlas.place(scene, &mut self.masks);
        if self.masks.texture != known {
            self.bind_group = None;
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let upload = self.upload(scene, &mut encoder);

        let mut assigned = vec![usize::MAX; scene.layers.len()];
        for &index in &scene.order {
            if index != 0 {
                let [_, _, w, h] = scene.layers[index as usize].bounds;
                assigned[index as usize] = self.layer_texture(w, h);
            }
        }

        let bind_group = self.bind_group.take().unwrap_or_else(|| self.create_bind_group());
        for &index in &scene.order {
            let layer = &scene.layers[index as usize];
            let (view, clear) = if index == 0 {
                (target, background)
            } else {
                (&self.layers[assigned[index as usize]].view, Color::TRANSPARENT)
            };
            let a = clear.a as f64;
            let clear = wgpu::Color {
                r: clear.r as f64 * a,
                g: clear.g as f64 * a,
                b: clear.b as f64 * a,
                a,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if layer.draws.is_empty() {
                continue;
            }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[index * self.globals_stride]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            if index != 0 {
                let [_, _, w, h] = layer.bounds;
                pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
            }
            for draw in &layer.draws {
                let source = match &draw.source {
                    Source::None => &self.no_image,
                    Source::Image(image) => &self.images[&image.id()].0,
                    Source::Layer(layer) => &self.layers[assigned[*layer as usize]].bind_group,
                };
                pass.set_bind_group(1, source, &[]);
                pass.draw(0..4, draw.start..draw.end);
            }
        }
        self.bind_group = Some(bind_group);
        self.queue.submit([encoder.finish()]);
        self.uploads.recall(upload);

        let horizon = self.frame.saturating_sub(KEEP_FRAMES);
        self.images.retain(|_, (_, used)| *used >= horizon);
        self.layers.retain(|layer| layer.used >= horizon);
    }

    fn upload(&mut self, scene: &Scene, encoder: &mut wgpu::CommandEncoder) -> wgpu::Buffer {
        let instances: &[u8] = bytemuck::cast_slice(&scene.prims);
        if instances.len() as u64 > self.instances.size() {
            let size = (instances.len() as u64).next_power_of_two();
            self.instances = buffer(&self.device, wgpu::BufferUsages::VERTEX, size);
        }

        let stride = self.globals_stride as usize;
        let mut globals = vec![0; stride * scene.layers.len()];
        for (layer, out) in scene.layers.iter().zip(globals.chunks_exact_mut(stride)) {
            let [x, y, w, h] = layer.bounds.map(|v| v as f32);
            let value = Globals { origin: [x, y], size: [w, h] };
            out[..size_of::<Globals>()].copy_from_slice(bytemuck::bytes_of(&value));
        }
        if globals.len() as u64 > self.globals.size() {
            let size = (globals.len() as u64).next_power_of_two();
            self.globals = buffer(&self.device, wgpu::BufferUsages::UNIFORM, size);
            self.bind_group = None;
        }

        let upload = self.uploads.take(&self.device, (globals.len() + instances.len()) as u64);
        let mut offset = 0;
        for (data, target) in [(&globals[..], &self.globals), (instances, &self.instances)] {
            let size = data.len() as u64;
            if size == 0 {
                continue;
            }
            if let Ok(mut view) = upload.get_mapped_range_mut(offset..offset + size) {
                view.copy_from_slice(data);
            }
            encoder.copy_buffer_to_buffer(&upload, offset, target, 0, size);
            offset += size;
        }
        upload.unmap();

        if scene.ramps.len() > self.ramps.height() as usize {
            self.ramps = ramp_texture(&self.device, scene.ramps.len().next_power_of_two());
            self.known_ramps.clear();
            self.bind_group = None;
        }
        for rows in scene.ramps.changes(&mut self.known_ramps) {
            let (from, size) = ((0, rows.start as u32), (RAMP_WIDTH as u32, rows.len() as u32));
            write_texture(&self.queue, &self.ramps, 0, from, size, 4, scene.ramps.pixels(rows));
        }

        for draw in scene.layers.iter().flat_map(|layer| &layer.draws) {
            if let Source::Image(image) = &draw.source {
                let entry = self.images.entry(image.id()).or_insert_with(|| {
                    (upload_image(&self.device, &self.queue, &self.image_layout, image), 0)
                });
                entry.1 = self.frame;
            }
        }
        upload
    }

    fn layer_texture(&mut self, w: u32, h: u32) -> usize {
        let fits = |layer: &LayerTexture| {
            let (lw, lh) = layer.size;
            layer.used != self.frame && lw >= w && lh >= h && lw * lh <= (w * h * 4).max(256 * 256)
        };
        if let Some(i) = self.layers.iter().position(fits) {
            self.layers[i].used = self.frame;
            return i;
        }
        let max = self.device.limits().max_texture_dimension_2d;
        let size = (w.next_multiple_of(128).min(max), h.next_multiple_of(128).min(max));
        let texture = self.device.create_texture(&texture(
            "layer",
            size,
            self.format,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
        ));
        let view = texture.create_view(&Default::default());
        let bind_group = image_bind_group(&self.device, &self.image_layout, &view);
        self.layers.push(LayerTexture { view, bind_group, size, used: self.frame });
        self.layers.len() - 1
    }

    fn create_bind_group(&self) -> wgpu::BindGroup {
        let masks = self.masks.texture.as_ref().expect("the atlas has made one");
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &self.globals_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.globals,
                        offset: 0,
                        size: std::num::NonZeroU64::new(size_of::<Globals>() as u64),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(
                        &masks.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(
                        &self.ramps.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }
}

fn ramp_texture(device: &wgpu::Device, rows: usize) -> wgpu::Texture {
    device.create_texture(&texture(
        "gradient ramps",
        (RAMP_WIDTH as u32, rows as u32),
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    ))
}

impl MaskTexture for Masks {
    fn resize(&mut self, size: u32) {
        self.texture = Some(self.device.create_texture(&texture(
            "mask atlas",
            (size, size),
            wgpu::TextureFormat::R8Unorm,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        )));
    }

    fn write(&mut self, [x, y, w, h]: [u32; 4], pixels: &[u8]) {
        if let Some(texture) = &self.texture {
            write_texture(&self.queue, texture, 0, (x, y), (w, h), 1, pixels);
        }
    }
}

struct Uploads {
    ready: Vec<wgpu::Buffer>,
    returned: Receiver<wgpu::Buffer>,
    sender: Sender<wgpu::Buffer>,
}

impl Uploads {
    fn new() -> Self {
        let (sender, returned) = mpsc::channel();
        Self { ready: Vec::new(), returned, sender }
    }

    fn take(&mut self, device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        self.ready.extend(self.returned.try_iter());
        self.ready.retain(|buffer| buffer.size() >= size);
        self.ready.pop().unwrap_or_else(|| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("upload"),
                size: size.next_power_of_two().max(UPLOAD_SIZE),
                usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: true,
            })
        })
    }

    fn recall(&self, buffer: wgpu::Buffer) {
        let (sender, again) = (self.sender.clone(), buffer.clone());
        buffer.map_async(wgpu::MapMode::Write, .., move |result| {
            if result.is_ok() {
                _ = sender.send(again);
            }
        });
    }
}

fn extent(width: u32, height: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width, height, depth_or_array_layers: 1 }
}

fn texture<'a>(
    label: &'a str,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureDescriptor<'a> {
    wgpu::TextureDescriptor {
        label: Some(label),
        size: extent(width, height),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}

fn buffer(device: &wgpu::Device, usage: wgpu::BufferUsages, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn write_texture(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    mip_level: u32,
    (x, y): (u32, u32),
    (w, h): (u32, u32),
    bytes_per_pixel: u32,
    data: &[u8],
) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level,
            origin: wgpu::Origin3d { x, y, z: 0 },
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w * bytes_per_pixel),
            rows_per_image: None,
        },
        extent(w, h),
    );
}

fn image_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(view),
        }],
    })
}

fn upload_image(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    image: &Image,
) -> wgpu::BindGroup {
    let max = device.limits().max_texture_dimension_2d;
    let fits = |level: &u32| {
        let (width, height) = image.dimensions(*level);
        width <= max && height <= max
    };
    let first = (0..image.levels()).find(fits).expect("a single pixel fits");
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            mip_level_count: image.levels() - first,
            ..texture(
                "image",
                image.dimensions(first),
                wgpu::TextureFormat::Rgba8Unorm,
                wgpu::TextureUsages::TEXTURE_BINDING,
            )
        },
        wgpu::util::TextureDataOrder::MipMajor,
        image.pixels_from(first),
    );
    image_bind_group(device, layout, &texture.create_view(&Default::default()))
}
