use std::borrow::Cow;
use std::rc::Rc;

use material3_components::{Locale, Material, Snackbars, Surface, Theme};
use material3_ui::testing::Tester;
use material3_ui::{Image, Modifier, Root, Size, State, Ui, Val};
use winit::event_loop::EventLoop;

use crate::gpu::{self, Search};
use crate::window::Shell;

/// Whether an application is light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// As the system is set. A change of the setting takes effect immediately.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl ThemeMode {
    pub(crate) fn is_dark(self, system: State<bool>) -> bool {
        match self {
            Self::System => system.get(),
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct System {
    pub dark: State<bool>,
    pub font_scale: State<f32>,
    pub locale: State<&'static Locale>,
}

impl System {
    pub fn new(locale: &'static Locale) -> Self {
        Self { dark: State::new(false), font_scale: State::new(1.0), locale: State::new(locale) }
    }
}

/// The reason why [`App::run`] has failed.
#[derive(Debug)]
pub enum Error {
    /// The system cannot open a window.
    Window(Box<dyn std::error::Error>),
    /// The graphics card cannot be used.
    Graphics(Box<dyn std::error::Error>),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Window(error) => write!(f, "cannot open a window: {error}"),
            Self::Graphics(error) => write!(f, "cannot use the graphics card: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        let (Self::Window(error) | Self::Graphics(error)) = self;
        Some(&**error)
    }
}

/// An application with a window.
///
/// # Examples
///
/// ```no_run
/// use material3::prelude::*;
///
/// fn main() -> Result<(), Error> {
///     App::new("Notes")
///         .id("org.example.notes")
///         .min_size(360.0, 480.0)
///         .theme(|is_dark| Theme::new(ColorScheme::from_seed(Color::rgb(0x00695c), is_dark)))
///         .run(|ui| Text::new("There are no notes yet").show(ui))
/// }
/// ```
#[doc(alias = "setContent")]
#[must_use = "call `run` to start the application"]
pub struct App {
    pub(crate) title: String,
    pub(crate) id: Option<String>,
    pub(crate) icon: Option<Image>,
    pub(crate) size: Size,
    pub(crate) min_size: Option<Size>,
    theme: Rc<dyn Fn(bool) -> Theme>,
    pub(crate) mode: Val<ThemeMode>,
    locale: Option<Val<&'static Locale>>,
    rtl: Option<Val<bool>>,
    fonts: Vec<Cow<'static, [u8]>>,
}

impl App {
    /// Creates an application. The title is that of the window, and the name for screen readers.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            id: None,
            icon: None,
            size: Size::new(480.0, 800.0),
            min_size: None,
            theme: Rc::new(|dark| if dark { Theme::dark() } else { Theme::light() }),
            mode: ThemeMode::System.into(),
            locale: None,
            rtl: None,
            fonts: Vec::new(),
        }
    }

    /// Sets the name by which Wayland finds the icon and the `.desktop` file of the application.
    ///
    /// Android takes the name from `Cargo.toml`.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the icon of the window, which Windows and X11 show.
    pub fn icon(mut self, icon: impl Into<Option<Image>>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Sets the size in dp in which the window opens. The default is 480 by 800.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    /// Sets the smallest size of the window in dp.
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.min_size = Some(Size::new(width, height));
        self
    }

    /// Sets the theme. `theme` receives whether it has to be a dark one.
    ///
    /// It runs again when the mode changes, or a state that it has read. The default is
    /// [`Theme::light`] and [`Theme::dark`].
    pub fn theme(mut self, theme: impl Fn(bool) -> Theme + 'static) -> Self {
        self.theme = Rc::new(theme);
        self
    }

    /// Adds a font from the bytes of its file. Text styles use it by the name of its family.
    pub fn font(mut self, data: impl Into<Cow<'static, [u8]>>) -> Self {
        self.fonts.push(data.into());
        self
    }

    /// Sets whether the application is light or dark. The default is [`ThemeMode::System`].
    pub fn mode(mut self, mode: impl Into<Val<ThemeMode>>) -> Self {
        self.mode = mode.into();
        self
    }

    /// Sets the language. By default it is that of the system.
    pub fn locale(mut self, locale: impl Into<Val<&'static Locale>>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets whether the interface is laid out from right to left. By default it follows from the
    /// language.
    pub fn rtl(mut self, rtl: impl Into<Val<bool>>) -> Self {
        self.rtl = Some(rtl.into());
        self
    }

    /// Opens the window, and shows the interface that `content` builds until the window is closed.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no window or no graphics card to draw with.
    pub fn run(self, content: impl Fn(&mut Ui<'_>) + 'static) -> Result<(), Error> {
        let mut event_loop = EventLoop::with_user_event();
        #[cfg(target_os = "android")]
        {
            use winit::platform::android::EventLoopBuilderExtAndroid;
            event_loop.with_android_app(crate::android::app());
        }
        let event_loop = event_loop.build().map_err(|e| Error::Window(e.into()))?;
        let search = gpu::search(event_loop.owned_display_handle());
        self.run_on(event_loop, search, content)
    }

    /// Runs the application in memory instead of a window, for tests.
    ///
    /// The language is English, and the window has the size of [`size`](Self::size).
    pub fn test(self, content: impl Fn(&mut Ui<'_>) + 'static) -> Tester {
        let root = self.root(System::new(&material3_components::locale::EN), content);
        Tester::of(root, self.size, 1.0)
    }

    pub(crate) fn root(&self, system: System, content: impl Fn(&mut Ui<'_>) + 'static) -> Root {
        let theme = self.theme.clone();
        let (mode, locale, rtl) = (self.mode.clone(), self.locale.clone(), self.rtl.clone());
        let mut root = Root::new(move |ui| {
            let mut theme = theme(mode.get().is_dark(system.dark));
            let font_scale = system.font_scale.get();
            if font_scale != 1.0 {
                theme.typography = Rc::new((*theme.typography).clone().scaled(font_scale));
            }
            let locale = locale.as_ref().map_or_else(|| system.locale.get(), Val::get);
            ui.with_locale(locale, |ui| {
                let rtl = rtl.as_ref().map_or(ui.is_rtl(), material3_ui::Val::get);
                ui.direction(rtl, |ui| {
                    theme.show(ui, |ui| {
                        let window = Surface::new().modifier(Modifier::new().fill());
                        window.show(ui, |ui| Snackbars::around(ui, &content));
                    });
                });
            });
        });
        for font in &self.fonts {
            root.fonts().register(font.clone());
        }
        root
    }

    fn run_on(
        self,
        event_loop: EventLoop<crate::window::Message>,
        search: Search,
        content: impl Fn(&mut Ui<'_>) + 'static,
    ) -> Result<(), Error> {
        let mut shell = Shell::new(self, event_loop.create_proxy(), search, content);
        event_loop.run_app(&mut shell).map_err(|e| Error::Window(e.into()))?;
        shell.result()
    }
}

pub(crate) fn system_locale() -> &'static Locale {
    #[cfg(feature = "system-locale")]
    return Locale::system();
    #[cfg(not(feature = "system-locale"))]
    return &material3_components::locale::EN;
}
