use std::ffi::{CStr, c_int, c_ulong};
use std::ptr::null_mut;

use super::api::{Egl, Gl, Pointer, WaylandEgl};
use crate::damage::{Area, Damage};

const EGL_SUCCESS: c_int = 0x3000;
const EGL_CONTEXT_LOST: c_int = 0x300E;
const EGL_ALPHA_SIZE: c_int = 0x3021;
const EGL_BLUE_SIZE: c_int = 0x3022;
const EGL_GREEN_SIZE: c_int = 0x3023;
const EGL_RED_SIZE: c_int = 0x3024;
const EGL_NATIVE_VISUAL_ID: c_int = 0x302E;
const EGL_SURFACE_TYPE: c_int = 0x3033;
const EGL_NONE: c_int = 0x3038;
const EGL_RENDERABLE_TYPE: c_int = 0x3040;
const EGL_EXTENSIONS: c_int = 0x3055;
const EGL_HEIGHT: c_int = 0x3056;
const EGL_WIDTH: c_int = 0x3057;
const EGL_CONTEXT_CLIENT_VERSION: c_int = 0x3098;
const EGL_BUFFER_AGE_EXT: c_int = 0x313D;
const EGL_OPENGL_ES_API: u32 = 0x30A0;
const EGL_CONTEXT_OPENGL_RESET_NOTIFICATION_STRATEGY_EXT: c_int = 0x3138;
const EGL_LOSE_CONTEXT_ON_RESET_EXT: c_int = 0x31BF;
const EGL_PBUFFER_BIT: c_int = 1;
const EGL_WINDOW_BIT: c_int = 4;
const EGL_OPENGL_ES3_BIT: c_int = 0x40;
const EGL_PLATFORM_X11: u32 = 0x31D5;
const EGL_PLATFORM_WAYLAND: u32 = 0x31D8;

/// The connection to the system that shows windows.
#[derive(Clone, Copy, Debug)]
pub enum Display {
    /// Android, which has only one.
    Android,
    /// A `wl_display`.
    Wayland(Pointer),
    /// A `Display` of Xlib.
    X11(Pointer),
}

unsafe impl Send for Display {}

/// A window of the system.
#[derive(Clone, Copy, Debug)]
pub enum Window {
    /// An `ANativeWindow`.
    Android(Pointer),
    /// A `wl_surface`.
    Wayland(Pointer),
    /// A window of X11.
    X11 {
        /// The number of the window.
        window: c_ulong,
        /// The number of its visual.
        visual: c_ulong,
    },
}

/// The reason why nothing can be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// There is no OpenGL ES 3.0.
    Missing,
    /// This function of EGL has failed with this error code.
    Failed(&'static str, i32),
    /// The graphics card has been reset. Create a new [`Card`](super::Card).
    Lost,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(f, "there is no OpenGL ES 3.0"),
            Self::Failed(what, code) => write!(f, "{what} failed with error {code:#x}"),
            Self::Lost => write!(f, "the graphics card has been reset"),
        }
    }
}

impl std::error::Error for Error {}

pub struct Context {
    egl: &'static Egl,
    pub gl: &'static Gl,
    display: Pointer,
    context: Pointer,
    config: Pointer,
    pbuffer: Pointer,
    is_wayland: bool,
    reset_status: Option<unsafe extern "C" fn() -> u32>,
    partial: Partial,
}

type Rectangles = unsafe extern "C" fn(Pointer, Pointer, *const c_int, c_int) -> u32;

#[derive(Clone, Copy)]
struct Partial {
    knows_age: bool,
    limit: Option<Rectangles>,
    show: Option<Rectangles>,
}

impl Partial {
    fn new(egl: &Egl, extensions: &str) -> Self {
        let find = |extension, name| {
            let address = egl.extension(name).filter(|_| has(extensions, extension))?;
            Some(unsafe { std::mem::transmute::<Pointer, Rectangles>(address) })
        };
        let limit = find("EGL_KHR_partial_update", c"eglSetDamageRegionKHR");
        let show = find("EGL_KHR_swap_buffers_with_damage", c"eglSwapBuffersWithDamageKHR");
        let older = || find("EGL_EXT_swap_buffers_with_damage", c"eglSwapBuffersWithDamageEXT");
        Self {
            knows_age: limit.is_some() || has(extensions, "EGL_EXT_buffer_age"),
            limit,
            show: show.or_else(older),
        }
    }
}

unsafe impl Send for Context {}

fn extensions(egl: &Egl, display: Pointer) -> &'static str {
    unsafe {
        let list = (egl.query_string)(display, EGL_EXTENSIONS);
        if list.is_null() { "" } else { CStr::from_ptr(list).to_str().unwrap_or("") }
    }
}

fn has(extensions: &str, name: &str) -> bool {
    extensions.split(' ').any(|extension| extension == name)
}

impl Context {
    pub fn new(display: Display) -> Result<Self, Error> {
        let egl = Egl::get().ok_or(Error::Missing)?;
        let gl = Gl::get(egl).ok_or(Error::Missing)?;
        let is_wayland = matches!(display, Display::Wayland(_));
        let display = connect(egl, display);
        let failed = |what| Error::Failed(what, error(egl));
        unsafe {
            if (egl.initialize)(display, null_mut(), null_mut()) == 0 {
                return Err(failed("eglInitialize"));
            }
            if (egl.bind_api)(EGL_OPENGL_ES_API) == 0 {
                return Err(failed("eglBindAPI"));
            }
            let extensions = extensions(egl, display);
            let is_surfaceless = has(extensions, "EGL_KHR_surfaceless_context");
            let surfaces = if is_surfaceless { 0 } else { EGL_PBUFFER_BIT };
            let config = choose(egl, display, surfaces, None).ok_or(failed("eglChooseConfig"))?;

            let reset =
                [EGL_CONTEXT_OPENGL_RESET_NOTIFICATION_STRATEGY_EXT, EGL_LOSE_CONTEXT_ON_RESET_EXT];
            let version = [EGL_CONTEXT_CLIENT_VERSION, 3];
            let is_robust = has(extensions, "EGL_EXT_create_context_robustness");
            let create = |attributes: &[c_int]| {
                (egl.create_context)(display, config, null_mut(), attributes.as_ptr())
            };
            let mut context = null_mut();
            if is_robust {
                context = create(&[version[0], version[1], reset[0], reset[1], EGL_NONE]);
            }
            if context.is_null() {
                context = create(&[version[0], version[1], EGL_NONE]);
            }
            if context.is_null() {
                return Err(failed("eglCreateContext"));
            }
            let pbuffer = if is_surfaceless {
                null_mut()
            } else {
                let size = [EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_NONE];
                (egl.create_pbuffer_surface)(display, config, size.as_ptr())
            };
            let reset_status = egl.extension(c"glGetGraphicsResetStatusEXT").filter(|_| is_robust);
            let reset_status = reset_status.map(|address| {
                std::mem::transmute::<Pointer, unsafe extern "C" fn() -> u32>(address)
            });
            let partial = Partial::new(egl, extensions);
            let new = Self {
                egl,
                gl,
                display,
                context,
                config,
                pbuffer,
                is_wayland,
                reset_status,
                partial,
            };
            new.enter(None)?;
            Ok(new)
        }
    }

    pub fn enter(&self, surface: Option<&Surface>) -> Result<(), Error> {
        let surface = surface.map_or(self.pbuffer, |surface| surface.surface);
        match unsafe { (self.egl.make_current)(self.display, surface, surface, self.context) } {
            0 => Err(self.failure("eglMakeCurrent")),
            _ => Ok(()),
        }
    }

    pub fn is_entered(&self) -> bool {
        unsafe { (self.egl.get_current_context)() == self.context }
    }

    pub fn leave(&self) {
        unsafe { (self.egl.make_current)(self.display, null_mut(), null_mut(), null_mut()) };
    }

    pub fn is_lost(&self) -> bool {
        self.reset_status.is_some_and(|status| unsafe { status() != 0 })
    }

    fn failure(&self, what: &'static str) -> Error {
        match error(self.egl) {
            EGL_CONTEXT_LOST => Error::Lost,
            code => Error::Failed(what, code),
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            if self.is_entered() {
                self.leave();
            }
            if !self.pbuffer.is_null() {
                (self.egl.destroy_surface)(self.display, self.pbuffer);
            }
            (self.egl.destroy_context)(self.display, self.context);
        }
    }
}

fn error(egl: &Egl) -> c_int {
    unsafe { (egl.get_error)() }
}

fn connect(egl: &Egl, display: Display) -> Pointer {
    let (platform, native) = match display {
        Display::Wayland(display) => (EGL_PLATFORM_WAYLAND, display),
        Display::X11(display) => (EGL_PLATFORM_X11, display),
        Display::Android => return unsafe { (egl.get_display)(null_mut()) },
    };
    type GetPlatformDisplay = unsafe extern "C" fn(u32, Pointer, *const c_int) -> Pointer;
    match egl.extension(c"eglGetPlatformDisplayEXT") {
        Some(address) => unsafe {
            std::mem::transmute::<Pointer, GetPlatformDisplay>(address)(platform, native, &EGL_NONE)
        },
        None => unsafe { (egl.get_display)(native) },
    }
}

fn choose(
    egl: &Egl,
    display: Pointer,
    surfaces: c_int,
    visual: Option<c_ulong>,
) -> Option<Pointer> {
    let wanted = [
        [EGL_SURFACE_TYPE, EGL_WINDOW_BIT | surfaces],
        [EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT],
        [EGL_RED_SIZE, 8],
        [EGL_GREEN_SIZE, 8],
        [EGL_BLUE_SIZE, 8],
        [EGL_NONE, EGL_NONE],
    ];
    let relaxed = [&[[EGL_SURFACE_TYPE, surfaces]], &wanted[1..]].concat();
    [&wanted[..], &relaxed].into_iter().find_map(|wanted| {
        let (mut configs, mut count) = ([null_mut(); 128], 0);
        let most = configs.len() as c_int;
        let list = wanted.as_flattened().as_ptr();
        unsafe { (egl.choose_config)(display, list, configs.as_mut_ptr(), most, &mut count) };
        let get = |config, attribute| {
            let mut value = 0;
            unsafe { (egl.get_config_attrib)(display, config, attribute, &mut value) };
            value
        };
        let alpha = if cfg!(target_os = "android") { 8 } else { 0 };
        configs[..count.max(0) as usize].iter().copied().min_by_key(|&config| {
            let is_visual =
                visual.is_none_or(|id| get(config, EGL_NATIVE_VISUAL_ID) as c_ulong == id);
            let bits = [EGL_RED_SIZE, EGL_GREEN_SIZE, EGL_BLUE_SIZE].map(|size| get(config, size));
            (!is_visual, bits != [8; 3], get(config, EGL_ALPHA_SIZE) != alpha)
        })
    })
}

/// The picture in a window.
pub struct Surface {
    egl: &'static Egl,
    display: Pointer,
    surface: Pointer,
    wayland: Option<(&'static WaylandEgl, Pointer)>,
    partial: Partial,
    pub(super) damage: Damage,
    changed: Option<[c_int; 4]>,
}

impl Surface {
    /// Creates the picture of a window. See [`Card::surface`](super::Card::surface).
    ///
    /// # Safety
    ///
    /// `window` has to be valid as long as the surface exists.
    ///
    /// # Errors
    ///
    /// Returns an error if EGL cannot draw into the window.
    pub unsafe fn new(
        context: &Context,
        window: Window,
        (width, height): (u32, u32),
    ) -> Result<Self, Error> {
        let (egl, display) = (context.egl, context.display);
        let (mut config, mut wayland) = (context.config, None);
        let window = match window {
            Window::Android(window) => window,
            Window::Wayland(surface) => {
                let library = WaylandEgl::get().ok_or(Error::Missing)?;
                let window = unsafe { (library.create)(surface, width as c_int, height as c_int) };
                wayland = Some((library, window));
                window
            }
            Window::X11 { window, visual } => {
                config = choose(egl, display, 0, Some(visual)).unwrap_or(config);
                window as Pointer
            }
        };
        let surface =
            unsafe { (egl.create_window_surface)(display, config, window, [EGL_NONE].as_ptr()) };
        let code = error(egl);
        let (partial, damage) = (context.partial, Damage::default());
        let new = Self { egl, display, surface, wayland, partial, damage, changed: None };
        if surface.is_null() {
            return Err(Error::Failed("eglCreateWindowSurface", code));
        }
        context.enter(Some(&new))?;
        unsafe { (egl.swap_interval)(display, if context.is_wayland { 0 } else { 1 }) };
        Ok(new)
    }

    /// Changes the size in pixels. Only Wayland needs this, other systems notice the size of the
    /// window.
    pub fn resize(&self, (width, height): (u32, u32)) {
        if let Some((library, window)) = self.wayland {
            unsafe { (library.resize)(window, width as c_int, height as c_int, 0, 0) };
        }
    }

    /// Returns the width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        let get = |attribute| {
            let mut value = 0;
            unsafe { (self.egl.query_surface)(self.display, self.surface, attribute, &mut value) };
            value.max(0) as u32
        };
        (get(EGL_WIDTH), get(EGL_HEIGHT))
    }

    /// Makes the next picture complete, instead of drawing only what has changed.
    pub fn invalidate(&mut self) {
        self.damage.forget();
    }

    pub(super) fn is_partial(&self, size: (u32, u32)) -> bool {
        self.partial.knows_age && self.size() == size
    }

    pub(super) fn start(&mut self, changed: Area, (width, height): (u32, u32)) -> Option<Area> {
        let whole = Area::new([0, 0, width, height]);
        let is_partial = self.is_partial((width, height));
        let (changed, age) = if is_partial { (changed, self.age()) } else { (whole, 0) };
        let rectangle = |area: Area| {
            let [left, top, width, rows] = area.parts();
            [left, height as c_int - top - rows, width, rows]
        };
        self.changed = (changed != whole).then(|| rectangle(changed));
        let area = self.damage.area(changed, whole, age);
        if area == whole {
            return None;
        }
        if let Some(limit) = self.partial.limit {
            unsafe { limit(self.display, self.surface, rectangle(area).as_ptr(), 1) };
        }
        Some(area)
    }

    fn age(&self) -> usize {
        let mut age = 0;
        unsafe {
            (self.egl.query_surface)(self.display, self.surface, EGL_BUFFER_AGE_EXT, &mut age)
        };
        age.max(0) as usize
    }

    /// Shows what was drawn.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Lost`] if the graphics card has been reset, or another error of EGL.
    pub fn show(&mut self) -> Result<(), Error> {
        let is_shown = unsafe {
            match (self.changed.take(), self.partial.show) {
                (Some(area), Some(show)) => show(self.display, self.surface, area.as_ptr(), 1),
                _ => (self.egl.swap_buffers)(self.display, self.surface),
            }
        };
        if is_shown != 0 {
            return Ok(());
        }
        match error(self.egl) {
            EGL_CONTEXT_LOST => Err(Error::Lost),
            EGL_SUCCESS => Ok(()),
            code => Err(Error::Failed("eglSwapBuffers", code)),
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            (self.egl.destroy_surface)(self.display, self.surface);
            if let Some((library, window)) = self.wayland {
                (library.destroy)(window);
            }
        }
    }
}
