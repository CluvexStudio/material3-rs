use std::sync::Arc;
use std::time::{Duration, Instant};

use material3_ui::{
    BackEvent, Color, CursorIcon, Event, Fonts, Image, ImeEvent, Modifiers, Point, PointerType,
    Root, Size, Ui,
};
#[cfg(target_os = "android")]
use material3_ui::{Editing, Element, Rect};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{
    ElementState, Ime, MouseButton, MouseScrollDelta, StartCause, TouchPhase, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::{Icon, Theme, Window, WindowId};

#[cfg(feature = "accessibility")]
use crate::access::{self, Access};
#[cfg(target_os = "android")]
use crate::android::{Bridge, Notice};
use crate::app::{App, Error, System, ThemeMode, system_locale};
#[cfg(not(target_os = "android"))]
use crate::desktop::Desktop;
use crate::gpu::{Frame, Gpu, Search};
use crate::worker::Worker;
use crate::{input, memory};

const NOTCH: f32 = 72.0;

const PAUSE: Duration = Duration::from_millis(8);

const SETTLED: Duration = Duration::from_secs(1);

pub enum Message {
    Wake,
    #[cfg(feature = "accessibility")]
    Access(access::Request),
}

#[cfg(target_os = "android")]
struct Android {
    bridge: Bridge,
    editing: (i32, Option<Editing>),
    back: bool,
    dark: Option<[bool; 2]>,
    suspended: bool,
    awaited: u32,
}

pub struct Shell {
    app: App,
    root: Root,
    system: System,
    #[cfg(not(target_os = "android"))]
    desktop: Desktop,
    start: Instant,
    #[cfg(feature = "accessibility")]
    proxy: EventLoopProxy<Message>,
    #[cfg(target_os = "android")]
    android: Android,
    #[cfg(feature = "accessibility")]
    access: Option<Access>,
    window: Option<Arc<Window>>,
    search: Option<Search>,
    _fonts: Option<Worker<()>>,
    gpu: Option<Gpu>,
    pointer: Point,
    modifiers: Modifiers,
    frame: Option<Theme>,
    cursor: CursorIcon,
    caret: Option<material3_ui::Rect>,
    hidden: bool,
    stale: bool,
    requested: bool,
    retry: Option<Instant>,
    tidy: Option<Instant>,
    failure: Option<Error>,
}

impl Shell {
    pub fn new(
        app: App,
        proxy: EventLoopProxy<Message>,
        search: Search,
        content: impl Fn(&mut Ui<'_>) + 'static,
    ) -> Self {
        let system = System::new(system_locale());
        let mut root = app.root(system, content);
        let covers = root.fonts().covers(system.locale.peek().months[0]);
        let fonts = (!covers).then(|| Worker::start("fonts", Fonts::prepare));
        root.on_wake({
            let proxy = proxy.clone();
            move || drop(proxy.send_event(Message::Wake))
        });
        #[cfg(not(target_os = "android"))]
        if let Ok(clipboard) = arboard::Clipboard::new() {
            material3_ui::set_clipboard(SystemClipboard(clipboard));
        }
        #[cfg(target_os = "android")]
        let bridge = Bridge::new(crate::android::app(), proxy.clone());
        #[cfg(target_os = "android")]
        material3_ui::set_clipboard(bridge.clone());
        crate::open_url::start();
        #[cfg(not(target_os = "android"))]
        let desktop = Desktop::new(system, {
            let proxy = proxy.clone();
            move || drop(proxy.send_event(Message::Wake))
        });
        Self {
            app,
            root,
            system,
            #[cfg(not(target_os = "android"))]
            desktop,
            start: Instant::now(),
            #[cfg(feature = "accessibility")]
            proxy,
            #[cfg(target_os = "android")]
            android: Android {
                bridge,
                editing: (0, None),
                back: false,
                dark: None,
                suspended: false,
                awaited: 0,
            },
            #[cfg(feature = "accessibility")]
            access: None,
            window: None,
            search: Some(search),
            _fonts: fonts,
            gpu: None,
            pointer: Point::ZERO,
            modifiers: Modifiers::default(),
            frame: None,
            cursor: CursorIcon::Default,
            caret: None,
            hidden: false,
            stale: true,
            requested: false,
            retry: None,
            tidy: None,
            failure: None,
        }
    }

    pub fn result(self) -> Result<(), Error> {
        self.failure.map_or(Ok(()), Err)
    }

    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Error> {
        let window = match &self.window {
            Some(window) => window.clone(),
            None => {
                let logical = |size: Size| LogicalSize::new(size.width, size.height);
                let mut attributes = Window::default_attributes()
                    .with_title(&self.app.title)
                    .with_window_icon(self.app.icon.take().as_ref().and_then(icon))
                    .with_inner_size(logical(self.app.size))
                    .with_visible(false);
                attributes.min_inner_size = self.app.min_size.map(|size| logical(size).into());
                #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
                if let Some(id) = &self.app.id {
                    use winit::platform::wayland::WindowAttributesExtWayland;
                    attributes = attributes.with_name(id, "");
                }
                let window = event_loop.create_window(attributes);
                let window = window.map_err(|e| Error::Window(e.into()))?;
                #[cfg(all(feature = "accessibility", not(target_os = "android")))]
                {
                    let adapter = access::platform::adapter(event_loop, &window, &self.proxy);
                    self.access = Some(Access::new(adapter, self.app.title.clone()));
                }
                Arc::new(window)
            }
        };
        self.window = Some(window.clone());
        if let Some(theme) = window.theme() {
            self.system.dark.set(theme == Theme::Dark);
        }
        #[cfg(not(target_os = "android"))]
        self.desktop.wait();
        self.resize();
        self.root.frame(self.now());
        let display = event_loop.owned_display_handle();
        let gpu = Gpu::new(window.clone(), display, self.search.take());
        self.gpu = Some(gpu.map_err(Error::Graphics)?);
        self.stale = true;
        self.resize();
        self.draw();
        window.set_visible(true);
        self.tidy = Some(Instant::now() + SETTLED);
        #[cfg(all(feature = "accessibility", target_os = "android"))]
        if self.access.is_none() {
            let adapter = access::platform::adapter(&self.android.bridge, &self.proxy);
            self.access = adapter.map(|adapter| Access::new(adapter, self.app.title.clone()));
        }
        Ok(())
    }

    fn resize(&mut self) {
        let Some(window) = &self.window else { return };
        let (size, scale) = (window.inner_size(), window.scale_factor() as f32);
        self.hidden = size.width == 0 || size.height == 0;
        if self.hidden {
            return;
        }
        if let Some(gpu) = &mut self.gpu {
            self.stale |= gpu.resize(size);
        }
        self.root.resize(Size::new(size.width as f32 / scale, size.height as f32 / scale), scale);
    }

    fn draw(&mut self) {
        self.requested = false;
        let changed = self.root.frame(self.now());
        self.stale |= changed;
        #[cfg(feature = "accessibility")]
        if let (Some(access), Some(window)) = (&mut self.access, &self.window) {
            access.update(&self.root, window.scale_factor(), changed);
        }
        let (mut shown, mut pause) = (false, PAUSE);
        if self.stale
            && let Some(gpu) = &mut self.gpu
        {
            self.stale = false;
            match gpu.draw(self.root.scene(), Color::BLACK) {
                Frame::Shown => {
                    shown = true;
                    self.hidden = false;
                }
                Frame::Same => {}
                Frame::Hidden => (self.hidden, self.stale) = (true, true),
                Frame::Retry(after) => (pause, self.stale) = (after, true),
            }
        }
        #[cfg(target_os = "android")]
        {
            self.tell_android();
            if !self.stale {
                self.tell_drawn();
            }
        }
        self.tell_window();
        let again = self.wants_redraw();
        self.retry = (again && !shown).then(|| Instant::now() + pause);
        if again && shown {
            self.redraw();
        }
    }

    fn tell_window(&mut self) {
        let Some(window) = &self.window else { return };
        let mode = self.app.mode.get();
        let follows = mode == ThemeMode::System && cfg!(any(windows, target_vendor = "apple"));
        let theme = if mode.is_dark(self.system.dark) { Theme::Dark } else { Theme::Light };
        let frame = (!follows).then_some(theme);
        if self.frame != frame {
            self.frame = frame;
            window.set_theme(frame);
            if let Some(theme) = window.theme().filter(|_| follows) {
                self.system.dark.set(theme == Theme::Dark);
            }
        }
        if self.cursor != self.root.cursor() {
            self.cursor = self.root.cursor();
            window.set_cursor(input::cursor(self.cursor));
        }
        let caret = self.root.text_input_area().filter(|_| !cfg!(target_os = "android"));
        if caret != self.caret {
            if caret.is_some() != self.caret.is_some() {
                window.set_ime_allowed(caret.is_some());
            }
            if let Some(rect) = caret {
                window.set_ime_cursor_area(
                    LogicalPosition::new(rect.x0, rect.y0),
                    LogicalSize::new(rect.width().max(1.0), rect.height()),
                );
            }
            self.caret = caret;
        }
    }

    fn deadline(&self) -> Option<Instant> {
        if self.requested || !self.can_draw() {
            return None;
        }
        self.retry
            .or_else(|| Some(self.start + Duration::from_secs_f64(self.root.deadline()?.max(0.0))))
    }

    fn send(&mut self, event: Event) {
        self.send_from(event, Instant::now());
    }

    fn send_from(&mut self, event: Event, time: Instant) {
        self.root.handle(event, time.saturating_duration_since(self.start).as_secs_f64());
        self.redraw_if_needed();
    }

    fn can_draw(&self) -> bool {
        !self.hidden && self.gpu.as_ref().is_some_and(|gpu| !gpu.is_suspended())
    }

    fn wants_redraw(&self) -> bool {
        self.can_draw() && (self.stale || self.root.needs_frame())
    }

    fn redraw_if_needed(&mut self) {
        if self.wants_redraw() {
            self.redraw();
        }
    }

    fn redraw(&mut self) {
        if let Some(window) = &self.window {
            self.requested = true;
            window.request_redraw();
        }
    }

    fn to_dp(&self, x: f64, y: f64) -> Point {
        let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
        Point::new((x / scale) as f32, (y / scale) as f32)
    }
}

#[cfg(target_os = "android")]
impl Shell {
    fn listen_to_android(&mut self) {
        for notice in self.android.bridge.notices() {
            match notice {
                Notice::Redraw => self.android.awaited += 1,
                Notice::Insets([left, top, right, bottom]) => {
                    self.root.set_safe_area(left, top, right, bottom);
                }
                Notice::Configured { dark, font_scale, locale } => {
                    self.system.dark.set(dark);
                    self.system.font_scale.set(font_scale);
                    if let Some(locale) = locale {
                        self.system.locale.set(locale);
                    }
                }
                Notice::Preferences(preferences) => preferences.apply(),
                Notice::Hinges(hinges) => self.root.set_hinges(hinges),
                Notice::Input(event, time) => {
                    let tap = match event {
                        Event::Up { position, .. } => Some(position),
                        _ => None,
                    };
                    self.send_from(event, time);
                    if tap.is_some_and(|position| self.is_in_text_field(position)) {
                        self.android.bridge.show_keyboard();
                    }
                }
                Notice::Edited(edits, content) => {
                    self.send(Event::Ime(ImeEvent::Edit(content.clone())));
                    self.android.editing.0 = edits;
                    if let Some(editing) = &mut self.android.editing.1 {
                        editing.content = content;
                    }
                }
                Notice::LongClick(id) => {
                    let elements = self.root.elements();
                    if let Some(element) = elements.iter().find(|e| e.id == id && !e.behind) {
                        self.root.long_click(element);
                    }
                }
                Notice::Outline(bounds, width, color) => {
                    let elements = self.root.elements();
                    let covers = |a: Rect, b: Rect| a.expand(1.5).contains_rect(&b);
                    let is_target = |e: &&Element| {
                        let is_same = covers(bounds, e.visible) && covers(e.visible, bounds);
                        !bounds.is_empty() && is_same && !e.behind
                    };
                    let target = elements.iter().rfind(is_target);
                    self.root.outline(target, width, color);
                }
            }
        }
        self.tell_android();
        if !self.stale && !self.root.needs_frame() {
            self.tell_drawn();
        }
    }

    fn tell_drawn(&mut self) {
        let (Some(window), Some(gpu)) = (&self.window, &self.gpu) else { return };
        if !gpu.is_suspended() && gpu.covers(window.inner_size()) {
            let awaited = std::mem::take(&mut self.android.awaited);
            (0..awaited).for_each(|_| self.android.bridge.drawn());
        }
    }

    fn is_in_text_field(&self, position: Point) -> bool {
        let is_target = |e: &Element| e.focused && e.bounds.contains(position);
        self.android.editing.1.is_some() && self.root.elements().iter().any(is_target)
    }

    fn tell_android(&mut self) {
        let Android { bridge, editing: (edits, known), back, dark, .. } = &mut self.android;
        let editing = self.root.editing();
        if editing != *known {
            match &editing {
                Some(editing) => bridge.edit(*edits, editing.clone()),
                None => bridge.hide_keyboard(),
            }
            *known = editing;
        }
        let wants_back = self.root.can_go_back();
        if std::mem::replace(back, wants_back) != wants_back {
            bridge.set_back(wants_back);
        }
        let is_dark = self.app.mode.get().is_dark(self.system.dark);
        let bars = [self.root.status_bar().unwrap_or(is_dark), is_dark];
        if dark.replace(bars) != Some(bars) {
            bridge.set_dark(bars);
        }
    }
}

impl ApplicationHandler<Message> for Shell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let result = match &mut self.gpu {
            Some(gpu) if gpu.is_suspended() => gpu.resume().map_err(Error::Graphics).map(|()| {
                self.stale = true;
                self.resize();
                self.draw();
            }),
            Some(_) => Ok(()),
            None => self.open(event_loop),
        };
        if let Err(error) = result {
            self.failure = Some(error);
            event_loop.exit();
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.gpu.iter_mut().for_each(Gpu::suspend);
        memory::tidy();
        #[cfg(target_os = "android")]
        {
            self.android.suspended = true;
        }
    }

    fn memory_warning(&mut self, _: &ActiveEventLoop) {
        self.gpu.take_if(|gpu| gpu.is_suspended());
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "android")]
        if self.android.suspended && self.android.bridge.is_closed() {
            event_loop.exit();
        }
        let next = [self.deadline(), self.tidy].into_iter().flatten().min();
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn user_event(&mut self, _: &ActiveEventLoop, message: Message) {
        match message {
            Message::Wake => {
                #[cfg(target_os = "android")]
                self.listen_to_android();
                #[cfg(not(target_os = "android"))]
                self.desktop.follow();
            }
            #[cfg(feature = "accessibility")]
            Message::Access(event) => {
                if let (Some(access), Some(window)) = (&mut self.access, &self.window) {
                    access.handle(event, &mut self.root, window.scale_factor());
                }
            }
        }
        self.redraw_if_needed();
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::ResumeTimeReached { .. } = cause {
            let now = Instant::now();
            if self.tidy.take_if(|at| *at <= now).is_some() {
                memory::tidy();
            }
            if self.deadline().is_some_and(|at| at <= now) {
                self.redraw();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        #[cfg(all(feature = "accessibility", not(target_os = "android")))]
        if let (Some(access), Some(window)) = (&mut self.access, &self.window) {
            access.window_event(window, &event);
        }
        let mouse = PointerType::Mouse;
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if !std::mem::take(&mut self.requested) {
                    self.stale = true;
                    self.gpu.iter_mut().for_each(Gpu::invalidate);
                }
                self.draw();
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.resize();
                self.redraw_if_needed();
            }
            WindowEvent::Focused(focused) => self.send(Event::Focus(focused)),
            WindowEvent::Occluded(hidden) => {
                self.hidden = hidden;
                if !hidden {
                    self.redraw_if_needed();
                }
            }
            WindowEvent::ThemeChanged(theme) => {
                self.system.dark.set(theme == Theme::Dark);
                self.redraw_if_needed();
            }
            WindowEvent::ModifiersChanged(state) => {
                self.modifiers = input::modifiers(state.state());
                self.send(Event::Modifiers(self.modifiers));
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.hidden = false;
                self.pointer = self.to_dp(position.x, position.y);
                self.send(Event::Move { position: self.pointer, pointer: mouse, id: 0 });
            }
            WindowEvent::CursorLeft { .. } => self.send(Event::Leave),
            WindowEvent::MouseInput { state, button: MouseButton::Back, .. } => {
                if state == ElementState::Pressed {
                    self.send(Event::Back(BackEvent::Commit));
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let Some(button) = input::button(button) else { return };
                let (position, pointer, id) = (self.pointer, mouse, 0);
                self.send(match state {
                    ElementState::Pressed => Event::Down { position, pointer, id, button },
                    ElementState::Released => Event::Up { position, pointer, id, button },
                });
            }
            WindowEvent::MouseWheel { delta, phase, .. } => {
                let (delta, precise) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (Point::new(x, y) * NOTCH, false),
                    MouseScrollDelta::PixelDelta(delta) => (self.to_dp(delta.x, delta.y), true),
                };
                if delta != Point::ZERO {
                    self.send(Event::Wheel { position: self.pointer, delta, precise });
                }
                if precise && phase == TouchPhase::Ended {
                    self.send(Event::WheelEnd { momentum: !cfg!(target_vendor = "apple") });
                }
            }
            WindowEvent::Touch(touch) => {
                let position = self.to_dp(touch.location.x, touch.location.y);
                let (pointer, id) = (PointerType::Touch, touch.id + 1);
                let button = material3_ui::PointerButton::Primary;
                self.send(match touch.phase {
                    TouchPhase::Started => Event::Down { position, pointer, id, button },
                    TouchPhase::Moved => Event::Move { position, pointer, id },
                    TouchPhase::Ended => Event::Up { position, pointer, id, button },
                    TouchPhase::Cancelled => Event::Cancel { id },
                });
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.send(Event::Key(input::key(&event, self.modifiers)));
            }
            WindowEvent::Ime(Ime::Preedit(text, selection)) => {
                self.send(Event::Ime(ImeEvent::Preedit(text, selection)));
            }
            WindowEvent::Ime(Ime::Commit(text)) => self.send(Event::Ime(ImeEvent::Commit(text))),
            _ => {}
        }
    }
}

fn icon(image: &Image) -> Option<Icon> {
    let image = image.shrink(256);
    let Size { width, height } = image.size();
    Icon::from_rgba(image.to_rgba8(), width as u32, height as u32).ok()
}

#[cfg(not(target_os = "android"))]
struct SystemClipboard(arboard::Clipboard);

#[cfg(not(target_os = "android"))]
impl material3_ui::Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.0.get_text().ok()
    }

    fn set(&mut self, text: &str) {
        let _ = self.0.set_text(text);
    }
}
