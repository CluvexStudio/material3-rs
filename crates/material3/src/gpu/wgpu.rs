use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use material3_render::gpu::Renderer;
use material3_render::{Color, Scene};
use wgpu::{CurrentSurfaceTexture as Current, TextureFormat};
use winit::dpi::PhysicalSize;
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use super::{Frame, LONG_PAUSE, PAUSE};
use crate::worker::Worker;

const USUAL: TextureFormat =
    if cfg!(target_os = "android") { TextureFormat::Rgba8Unorm } else { TextureFormat::Bgra8Unorm };

pub struct Card {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    is_broken: Arc<AtomicBool>,
}

impl Card {
    async fn new(
        instance: wgpu::Instance,
        surface: Option<&wgpu::Surface<'static>>,
    ) -> Result<Self, Box<dyn Error>> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: surface,
                ..Default::default()
            })
            .await?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await?;
        let is_broken = Arc::new(AtomicBool::new(false));
        device.set_device_lost_callback({
            let is_broken = is_broken.clone();
            move |_, _| is_broken.store(true, Ordering::Relaxed)
        });
        device.on_uncaptured_error(Arc::new({
            let is_broken = is_broken.clone();
            move |error: wgpu::Error| {
                eprintln!("graphics: {error}");
                is_broken.store(true, Ordering::Relaxed);
            }
        }));
        let renderer = Renderer::new(&device, &queue, USUAL);
        Ok(Self { instance, adapter, device, queue, renderer, is_broken })
    }

    fn is_broken(&self) -> bool {
        self.is_broken.load(Ordering::Relaxed)
    }
}

fn connect(backends: wgpu::Backends, display: Option<&OwnedDisplayHandle>) -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends,
        flags: wgpu::InstanceFlags::DISCARD_HAL_LABELS,
        display: display.map(|display| Box::new(display.clone()) as _),
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    })
}

pub type Search = Worker<Option<Card>>;

pub fn search(_: OwnedDisplayHandle) -> Search {
    Worker::start("graphics", || {
        let instance = connect(wgpu::Backends::PRIMARY, None);
        pollster::block_on(Card::new(instance, None)).ok()
    })
}

pub struct Gpu {
    card: Card,
    window: Arc<Window>,
    display: OwnedDisplayHandle,
    surface: Option<wgpu::Surface<'static>>,
    is_suspended: bool,
    config: wgpu::SurfaceConfiguration,
    start: Instant,
}

impl Gpu {
    pub fn new(
        window: Arc<Window>,
        display: OwnedDisplayHandle,
        search: Option<Search>,
    ) -> Result<Self, Box<dyn Error>> {
        let found = search.and_then(|search| {
            let card = search.finish()??;
            let surface = card.instance.create_surface(window.clone()).ok()?;
            card.adapter.is_surface_supported(&surface).then_some((card, surface))
        });
        let find = |backends| -> Result<(Card, wgpu::Surface<'static>), Box<dyn Error>> {
            let instance = connect(backends, Some(&display));
            let surface = instance.create_surface(window.clone())?;
            Ok((pollster::block_on(Card::new(instance, Some(&surface)))?, surface))
        };
        let (mut card, surface) = match found {
            Some(found) => found,
            None => find(wgpu::Backends::PRIMARY).or_else(|_| find(wgpu::Backends::SECONDARY))?,
        };

        let capabilities = surface.get_capabilities(&card.adapter);
        let is_plain =
            |f: &&TextureFormat| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm);
        let format = capabilities.formats.iter().find(is_plain).or(capabilities.formats.first());
        let format = *format.ok_or("the graphics card cannot draw into this window")?;
        if format != card.renderer.format() {
            card.renderer = Renderer::new(&card.device, &card.queue, format);
        }
        let modes = &capabilities.alpha_modes;
        let opaque = wgpu::CompositeAlphaMode::Opaque;
        let (width, height) = fit(window.inner_size(), &card.device);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 1,
            alpha_mode: if modes.contains(&opaque) { opaque } else { modes[0] },
            view_formats: Vec::new(),
        };
        surface.configure(&card.device, &config);
        Ok(Self {
            card,
            window,
            display,
            surface: Some(surface),
            is_suspended: false,
            config,
            start: Instant::now(),
        })
    }

    pub fn suspend(&mut self) {
        (self.surface, self.is_suspended) = (None, true);
    }

    pub fn is_suspended(&self) -> bool {
        self.is_suspended
    }

    pub fn resume(&mut self) -> Result<(), Box<dyn Error>> {
        self.is_suspended = false;
        let surface = self.card.instance.create_surface(self.window.clone())?;
        (self.config.width, self.config.height) = fit(self.window.inner_size(), &self.card.device);
        surface.configure(&self.card.device, &self.config);
        self.surface = Some(surface);
        Ok(())
    }

    fn start_over(&mut self) -> Frame {
        let pause = LONG_PAUSE.saturating_sub(self.start.elapsed());
        if !pause.is_zero() {
            return Frame::Retry(pause);
        }
        self.surface = None;
        match Self::new(self.window.clone(), self.display.clone(), None) {
            Ok(new) => {
                *self = new;
                Frame::Retry(std::time::Duration::ZERO)
            }
            Err(_) => {
                self.start = Instant::now();
                Frame::Retry(LONG_PAUSE)
            }
        }
    }

    pub fn covers(&self, size: PhysicalSize<u32>) -> bool {
        fit(size, &self.card.device) == (self.config.width, self.config.height)
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) -> bool {
        let (width, height) = fit(size, &self.card.device);
        if self.covers(size) {
            return false;
        }
        (self.config.width, self.config.height) = (width, height);
        if let Some(surface) = &self.surface {
            surface.configure(&self.card.device, &self.config);
        }
        true
    }

    pub fn invalidate(&mut self) {}

    pub fn draw(&mut self, scene: &mut Scene, background: Color) -> Frame {
        if self.is_suspended {
            return Frame::Hidden;
        }
        let Some(surface) = self.surface.as_ref().filter(|_| !self.card.is_broken()) else {
            return self.start_over();
        };
        let (texture, outdated) = match surface.get_current_texture() {
            Current::Success(texture) => (texture, false),
            Current::Suboptimal(texture) => (texture, true),
            Current::Timeout => return Frame::Retry(PAUSE),
            Current::Occluded => return Frame::Hidden,
            Current::Outdated => {
                surface.configure(&self.card.device, &self.config);
                return Frame::Retry(PAUSE);
            }
            Current::Lost => {
                if !self.card.is_broken() {
                    self.surface = None;
                    _ = self.resume();
                }
                return Frame::Retry(PAUSE);
            }
            Current::Validation => {
                self.card.is_broken.store(true, Ordering::Relaxed);
                return Frame::Retry(PAUSE);
            }
        };
        let view = texture.texture.create_view(&Default::default());
        self.card.renderer.render(scene, &view, background);
        self.window.pre_present_notify();
        self.card.queue.present(texture);
        if outdated {
            surface.configure(&self.card.device, &self.config);
        }
        if self.card.is_broken() { Frame::Retry(PAUSE) } else { Frame::Shown }
    }
}

fn fit(size: PhysicalSize<u32>, device: &wgpu::Device) -> (u32, u32) {
    let most = device.limits().max_texture_dimension_2d;
    (size.width.clamp(1, most), size.height.clamp(1, most))
}
