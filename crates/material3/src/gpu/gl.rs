use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use material3_render::gl::{Card, Display, Surface, Window as Native};
use material3_render::{Color, Scene};
use winit::dpi::PhysicalSize;
use winit::event_loop::OwnedDisplayHandle;
use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use winit::window::Window;

use super::{Frame, LONG_PAUSE, PAUSE};
use crate::worker::Worker;

pub type Search = Worker<Option<Card>>;

pub fn search(display: OwnedDisplayHandle) -> Search {
    let native = native_display(&display);
    Worker::start("graphics", move || {
        let _display = display;
        let card = Card::new(native?).ok()?;
        card.leave();
        Some(card)
    })
}

fn native_display(display: &OwnedDisplayHandle) -> Option<Display> {
    match display.display_handle().ok()?.as_raw() {
        RawDisplayHandle::Android(_) => Some(Display::Android),
        RawDisplayHandle::Wayland(handle) => Some(Display::Wayland(handle.display.as_ptr())),
        RawDisplayHandle::Xlib(handle) => Some(Display::X11(handle.display?.as_ptr())),
        _ => None,
    }
}

fn native_window(window: &Window) -> Result<Native, Box<dyn Error>> {
    match window.window_handle()?.as_raw() {
        RawWindowHandle::AndroidNdk(handle) => Ok(Native::Android(handle.a_native_window.as_ptr())),
        RawWindowHandle::Wayland(handle) => Ok(Native::Wayland(handle.surface.as_ptr())),
        RawWindowHandle::Xlib(handle) => {
            Ok(Native::X11 { window: handle.window, visual: handle.visual_id })
        }
        _ => Err("OpenGL cannot draw into this kind of window".into()),
    }
}

pub struct Gpu {
    surface: Option<Surface>,
    card: Card,
    window: Arc<Window>,
    display: OwnedDisplayHandle,
    is_suspended: bool,
    size: (u32, u32),
    start: Instant,
}

impl Gpu {
    pub fn new(
        window: Arc<Window>,
        display: OwnedDisplayHandle,
        search: Option<Search>,
    ) -> Result<Self, Box<dyn Error>> {
        let card = match search.and_then(|search| search.finish()?) {
            Some(card) => card,
            None => Card::new(native_display(&display).ok_or("OpenGL does not know this system")?)?,
        };
        let size = fit(window.inner_size(), &card);
        let surface = Self::surface(&card, &window, size)?;
        let (surface, start) = (Some(surface), Instant::now());
        Ok(Self { surface, card, window, display, is_suspended: false, size, start })
    }

    fn surface(card: &Card, window: &Window, size: (u32, u32)) -> Result<Surface, Box<dyn Error>> {
        Ok(unsafe { card.surface(native_window(window)?, size) }?)
    }

    pub fn suspend(&mut self) {
        self.card.rest();
        (self.surface, self.is_suspended) = (None, true);
    }

    pub fn is_suspended(&self) -> bool {
        self.is_suspended
    }

    pub fn resume(&mut self) -> Result<(), Box<dyn Error>> {
        self.is_suspended = false;
        self.size = fit(self.window.inner_size(), &self.card);
        self.surface = Some(Self::surface(&self.card, &self.window, self.size)?);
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
                Frame::Retry(Duration::ZERO)
            }
            Err(_) => {
                self.start = Instant::now();
                Frame::Retry(LONG_PAUSE)
            }
        }
    }

    pub fn covers(&self, size: PhysicalSize<u32>) -> bool {
        fit(size, &self.card) == self.size
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) -> bool {
        if self.covers(size) {
            return false;
        }
        self.size = fit(size, &self.card);
        if let Some(surface) = &self.surface {
            surface.resize(self.size);
        }
        true
    }

    pub fn invalidate(&mut self) {
        self.surface.iter_mut().for_each(Surface::invalidate);
    }

    pub fn draw(&mut self, scene: &mut Scene, background: Color) -> Frame {
        if self.is_suspended {
            return Frame::Hidden;
        }
        let Some(surface) = &mut self.surface else {
            return self.start_over();
        };
        let result = self.card.draw(scene, surface, background).and_then(|is_new| {
            if is_new {
                self.window.pre_present_notify();
                surface.show()?;
            }
            Ok(is_new)
        });
        match result {
            Ok(false) => Frame::Same,
            Ok(true) if !self.card.is_lost() => Frame::Shown,
            _ => {
                if let Err(error) = result {
                    eprintln!("graphics: {error}");
                }
                self.surface = None;
                Frame::Retry(PAUSE)
            }
        }
    }
}

fn fit(size: PhysicalSize<u32>, card: &Card) -> (u32, u32) {
    let most = card.max_size();
    (size.width.clamp(1, most), size.height.clamp(1, most))
}
