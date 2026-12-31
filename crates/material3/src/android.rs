mod fonts;

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::Termination;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use jni::errors::Result;
use jni::objects::{JClass, JFloatArray, JIntArray, JObject, JString, JValue};
use jni::refs::Global;
use jni::strings::JNIStr;
use jni::sys::{jboolean, jfloat, jint, jlong, jobject};
use jni::{Env, JavaVM, NativeMethod, jni_sig, jni_str, native_method};
use material3_components::Locale;
use material3_ui::{
    BackEvent, Clipboard, Color, Editing, EnterKey, Event, Fonts, Hinge, Key, KeyEvent, Keyboard,
    Modifiers, Point, PointerButton, PointerType, Preferences, Rect, TextContent,
};
use winit::event_loop::EventLoopProxy;
pub use winit::platform::android::activity::{AndroidApp, OnCreateState};

use crate::window::Message;

static DEX: &[u8] = include_bytes!("../android/bridge.dex");

const NOTCH: f32 = 64.0;

thread_local! {
    static APP: RefCell<Option<AndroidApp>> = const { RefCell::new(None) };
}

static OBJECT: Mutex<Option<Global<JObject<'static>>>> = Mutex::new(None);

static NOTICES: Mutex<Notices> = Mutex::new(Notices { queue: Vec::new(), proxy: None });

struct Notices {
    queue: Vec<Notice>,
    proxy: Option<EventLoopProxy<Message>>,
}

pub(crate) enum Notice {
    Redraw,
    Insets([f32; 4]),
    Configured { dark: bool, font_scale: f32, locale: Option<&'static Locale> },
    Preferences(Preferences),
    Input(Event, Instant),
    Edited(i32, TextContent),
    Outline(Rect, f32, Color),
    LongClick(u64),
    Hinges(Vec<Hinge>),
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Connects to the activity. [`android_main!`](crate::android_main) calls this.
pub fn create(state: &OnCreateState<'_>) {
    let vm = unsafe { JavaVM::from_raw(state.vm_as_ptr().cast()) };
    let activity = state.activity_as_ptr() as jobject;
    let result = vm.attach_current_thread(|env| -> Result<()> {
        let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&activity)? };
        let object = load(env, &activity)?;
        *lock(&OBJECT) = Some(env.new_global_ref(object)?);
        Ok(())
    });
    if let Err(error) = result {
        eprintln!("cannot connect to Android: {error}");
    }
}

/// Runs `main` and ends the process. [`android_main!`](crate::android_main) calls this.
pub fn start<T: Termination>(app: AndroidApp, main: impl FnOnce() -> T) {
    unsafe extern "C" {
        fn _exit(status: i32) -> !;
    }
    APP.set(Some(app));
    fonts::start();
    Fonts::split_with(words);
    if catch_unwind(AssertUnwindSafe(|| main().report())).is_err() {
        std::process::abort();
    }
    unsafe { _exit(0) }
}

pub(crate) fn app() -> AndroidApp {
    APP.with_borrow(Clone::clone).expect("programs for Android start with `android_main!`")
}

fn load<'a>(env: &mut Env<'a>, activity: &JObject<'_>) -> Result<JObject<'a>> {
    let dex = unsafe { env.new_direct_byte_buffer(DEX.as_ptr().cast_mut(), DEX.len())? };
    let signature = jni_sig!("()Ljava/lang/ClassLoader;");
    let parent = env.call_method(activity, jni_str!("getClassLoader"), signature, &[])?.l()?;
    let loader = env.new_object(
        jni_str!("dalvik/system/InMemoryDexClassLoader"),
        jni_sig!("(Ljava/nio/ByteBuffer;Ljava/lang/ClassLoader;)V"),
        &[JValue::Object(&dex), JValue::Object(&parent)],
    )?;
    let name = JString::new(env, "material3.Bridge")?;
    let signature = jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;");
    let load = jni_str!("loadClass");
    let class = env.call_method(&loader, load, signature, &[JValue::Object(&name)])?.l()?;
    let class = env.cast_local::<JClass>(class)?;
    unsafe { env.register_native_methods(&class, METHODS)? };
    let signature = jni_sig!("(Landroid/app/Activity;)V");
    env.new_object(&class, signature, &[JValue::Object(activity)])
}

fn with_object<T>(f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> Result<T>) -> Option<T> {
    let object = lock(&OBJECT);
    let object = object.as_ref()?;
    let result = JavaVM::singleton()
        .and_then(|vm| vm.attach_current_thread(|env| -> Result<T> { f(env, object) }));
    result.inspect_err(|error| eprintln!("cannot talk to Android: {error}")).ok()
}

pub(crate) fn colors(names: &[String]) -> Vec<u32> {
    let result = with_object(|env, object| {
        let names: Vec<&str> = names.iter().map(|n| if n.is_empty() { "-" } else { n }).collect();
        let names = JString::new(env, names.join(" "))?;
        let signature = jni_sig!("(Ljava/lang/String;)[I");
        let colors = jni_str!("colors");
        let colors = env.call_method(object, colors, signature, &[JValue::Object(&names)])?.l()?;
        let colors = env.cast_local::<JIntArray>(colors)?;
        let mut values = vec![0; colors.len(env)?];
        colors.get_region(env, 0, &mut values)?;
        Ok(values.into_iter().map(|argb| argb as u32).collect())
    });
    result.unwrap_or_else(|| vec![0; names.len()])
}

fn words(text: &str) -> Vec<usize> {
    let units = with_object(|env, object| {
        let text = JString::new(env, text)?;
        let class = env.get_object_class(object)?;
        let signature = jni_sig!("(Ljava/lang/String;)[I");
        let arguments = [JValue::Object(&text)];
        let places =
            env.call_static_method(&class, jni_str!("words"), signature, &arguments)?.l()?;
        let places = env.cast_local::<JIntArray>(places)?;
        let mut units = vec![0; places.len(env)?];
        places.get_region(env, 0, &mut units)?;
        Ok(units)
    });
    let mut units = units.unwrap_or_default().into_iter().peekable();
    let (mut bytes, mut unit) = (Vec::with_capacity(units.len()), 0);
    for (byte, letter) in
        text.char_indices().map(|(i, c)| (i, c.len_utf16())).chain([(text.len(), 1)])
    {
        if units.next_if_eq(&unit).is_some() {
            bytes.push(byte);
        }
        unit += letter as i32;
    }
    bytes
}

pub(crate) fn open(url: &str) -> bool {
    with_object(|env, object| {
        let url = JString::new(env, url)?;
        let signature = jni_sig!("(Ljava/lang/String;)Z");
        env.call_method(object, jni_str!("open"), signature, &[JValue::Object(&url)])?.z()
    })
    .unwrap_or(false)
}

#[derive(Clone)]
pub(crate) struct Bridge {
    app: AndroidApp,
}

impl Bridge {
    pub fn new(app: AndroidApp, proxy: EventLoopProxy<Message>) -> Self {
        let mut notices = lock(&NOTICES);
        if !notices.queue.is_empty() {
            _ = proxy.send_event(Message::Wake);
        }
        notices.proxy = Some(proxy);
        Self { app }
    }

    pub fn notices(&self) -> Vec<Notice> {
        std::mem::take(&mut lock(&NOTICES).queue)
    }

    fn call(&self, f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> Result<()> + Send + 'static) {
        self.app.run_on_java_main_thread(Box::new(move || {
            with_object(f);
        }));
    }

    fn send(&self, method: &'static JNIStr) {
        self.call(move |env, object| {
            env.call_method(object, method, jni_sig!("()V"), &[]).map(drop)
        });
    }

    fn set(&self, method: &'static JNIStr, value: bool) {
        self.call(move |env, object| {
            env.call_method(object, method, jni_sig!("(Z)V"), &[JValue::Bool(value)]).map(drop)
        });
    }

    pub fn is_closed(&self) -> bool {
        let activity = self.app.activity_as_ptr() as jobject;
        let result = JavaVM::singleton().and_then(|vm| {
            vm.attach_current_thread(|env| -> Result<bool> {
                let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&activity)? };
                env.call_method(&*activity, jni_str!("isDestroyed"), jni_sig!("()Z"), &[])?.z()
            })
        });
        result.unwrap_or(false)
    }

    pub fn drawn(&self) {
        self.send(jni_str!("drawn"));
    }

    pub fn set_dark(&self, dark: [bool; 2]) {
        self.call(move |env, object| {
            let dark = dark.map(JValue::Bool);
            env.call_method(object, jni_str!("setDark"), jni_sig!("(ZZ)V"), &dark).map(drop)
        });
    }

    pub fn set_back(&self, wanted: bool) {
        self.set(jni_str!("setBack"), wanted);
    }

    pub fn show_keyboard(&self) {
        self.send(jni_str!("show"));
    }

    pub fn hide_keyboard(&self) {
        self.send(jni_str!("done"));
    }

    pub fn edit(&self, edits: i32, editing: Editing) {
        self.call(move |env, object| {
            let content = &editing.content;
            let units = |bytes: usize| content.text[..bytes].encode_utf16().count() as i32;
            let (from, to) = (units(content.selection.0), units(content.selection.1));
            let (input, options) = input_type(&editing);
            let text = JString::new(env, &content.text)?;
            let arguments = [
                JValue::Int(edits),
                JValue::Object(&text),
                JValue::Int(from.min(to)),
                JValue::Int(from.max(to)),
                JValue::Int(input),
                JValue::Int(options),
            ];
            let signature = jni_sig!("(ILjava/lang/String;IIII)V");
            env.call_method(object, jni_str!("edit"), signature, &arguments).map(drop)
        });
    }

    #[cfg(feature = "accessibility")]
    pub fn accessibility(
        &self,
        activation: impl accesskit::ActivationHandler + Send + 'static,
        action: impl accesskit::ActionHandler + Send + 'static,
    ) -> Option<accesskit_android::InjectingAdapter> {
        with_object(|env, object| {
            Ok(accesskit_android::InjectingAdapter::new(env, object, activation, action))
        })
    }
}

impl Clipboard for Bridge {
    fn get(&mut self) -> Option<String> {
        with_object(|env, object| {
            let signature = jni_sig!("()Ljava/lang/String;");
            let text = env.call_method(object, jni_str!("paste"), signature, &[])?.l()?;
            if text.is_null() {
                return Ok(None);
            }
            env.cast_local::<JString>(text).map(|text| Some(text.to_string()))
        })?
    }

    fn has_text(&mut self) -> bool {
        with_object(|env, object| {
            env.call_method(object, jni_str!("canPaste"), jni_sig!("()Z"), &[])?.z()
        })
        .unwrap_or(false)
    }

    fn set(&mut self, text: &str) {
        with_object(|env, object| {
            let text = JString::new(env, text)?;
            let signature = jni_sig!("(Ljava/lang/String;)V");
            env.call_method(object, jni_str!("copy"), signature, &[JValue::Object(&text)]).map(drop)
        });
    }
}

fn input_type(editing: &Editing) -> (i32, i32) {
    const TEXT: i32 = 1;
    const AUTO_CORRECT: i32 = 0x8000;
    const MULTI_LINE: i32 = 0x2_0000;
    const NO_SUGGESTIONS: i32 = 0x8_0000;
    let input = match editing.keyboard {
        Keyboard::Number if editing.secret => 0x12,
        Keyboard::Number => 0x02,
        Keyboard::Decimal => 0x2002,
        Keyboard::Phone => 0x03,
        _ if editing.secret => TEXT | 0x80 | NO_SUGGESTIONS,
        Keyboard::Email => TEXT | 0x20,
        Keyboard::Url => TEXT | 0x10,
        Keyboard::Text if editing.single_line => TEXT | AUTO_CORRECT,
        Keyboard::Text => TEXT | AUTO_CORRECT | MULTI_LINE,
    };
    let enter_key = match editing.enter_key {
        EnterKey::Go => 2,
        EnterKey::Search => 3,
        EnterKey::Send => 4,
        EnterKey::Next => 5,
        EnterKey::Done => 6,
    };
    let options = if editing.single_line { enter_key } else { 0x4000_0000 };
    (input, options)
}

const METHODS: &[NativeMethod<'static>] = &[
    native_method! { static fn redraw() },
    native_method! { static fn insets(left: jfloat, top: jfloat, right: jfloat, bottom: jfloat) },
    native_method! { static fn configured(dark: jboolean, font_scale: jfloat, locale: JString) },
    native_method! {
        static fn preferences(
            motion: jfloat, reveals_typing: jboolean, reading_time: jfloat, reaction_time: jfloat,
            precise_pointer: jboolean,
        )
    },
    native_method! {
        static fn pointer(
            action: jint, id: jint, tool: jint, buttons: jint, x: jfloat, y: jfloat, age: jfloat,
        )
    },
    native_method! { static fn wheel(x: jfloat, y: jfloat, dx: jfloat, dy: jfloat) },
    native_method! {
        static fn key(pressed: jboolean, code: jint, meta: jint, plain: jint, typed: jint)
    },
    native_method! { static fn edited(edits: jint, text: JString, spans: jint[]) },
    native_method! { static fn back(phase: jint, progress: jfloat, left: jboolean, y: jfloat) },
    native_method! { static fn long_click(element: jlong) },
    native_method! { static fn hinges(values: jfloat[]) },
    native_method! {
        static fn outline(
            left: jfloat, top: jfloat, right: jfloat, bottom: jfloat, width: jfloat, color: jint,
        )
    },
];

fn notify(notice: Notice) -> Result<()> {
    let mut notices = lock(&NOTICES);
    notices.queue.push(notice);
    if let (1, Some(proxy)) = (notices.queue.len(), &notices.proxy) {
        _ = proxy.send_event(Message::Wake);
    }
    Ok(())
}

fn input(event: Event) -> Result<()> {
    notify(Notice::Input(event, Instant::now()))
}

fn redraw<'a>(_: &mut Env<'a>, _: JClass<'a>) -> Result<()> {
    notify(Notice::Redraw)
}

fn insets<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    left: jfloat,
    top: jfloat,
    right: jfloat,
    bottom: jfloat,
) -> Result<()> {
    notify(Notice::Insets([left, top, right, bottom]))
}

fn configured<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    dark: jboolean,
    font_scale: jfloat,
    locale: JString<'a>,
) -> Result<()> {
    let tag = locale.to_string();
    fonts::set_language(&tag);
    let locale = if cfg!(feature = "system-locale") { Locale::find(&tag) } else { None };
    notify(Notice::Configured { dark, font_scale, locale })
}

fn preferences<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    motion: jfloat,
    reveals_typing: jboolean,
    reading_time: jfloat,
    reaction_time: jfloat,
    precise_pointer: jboolean,
) -> Result<()> {
    let [reading_time, reaction_time] = [reading_time, reaction_time].map(f64::from);
    let preferences =
        Preferences { motion, reveals_typing, reading_time, reaction_time, precise_pointer };
    notify(Notice::Preferences(preferences))
}

#[expect(clippy::too_many_arguments, reason = "Java passes them like this")]
fn pointer<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    action: jint,
    id: jint,
    tool: jint,
    buttons: jint,
    x: jfloat,
    y: jfloat,
    age: jfloat,
) -> Result<()> {
    let (position, id) = (Point::new(x, y), id as u64);
    let pointer = match tool {
        2 | 4 => PointerType::Pen,
        3 => PointerType::Mouse,
        _ => PointerType::Touch,
    };
    let button = match buttons {
        2 | 0x40 => PointerButton::Secondary,
        4 => PointerButton::Middle,
        _ => PointerButton::Primary,
    };
    let event = match action {
        0 => Event::Down { position, pointer, id, button },
        1 => Event::Move { position, pointer, id },
        2 => Event::Up { position, pointer, id, button },
        3 => Event::Cancel { id },
        _ => Event::Leave,
    };
    let age = Duration::try_from_secs_f32(age).unwrap_or_default();
    notify(Notice::Input(event, Instant::now() - age))
}

fn wheel<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    x: jfloat,
    y: jfloat,
    dx: jfloat,
    dy: jfloat,
) -> Result<()> {
    let (position, delta) = (Point::new(x, y), Point::new(-dx, dy) * NOTCH);
    input(Event::Wheel { position, delta, precise: false })
}

fn key<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    pressed: jboolean,
    code: jint,
    meta: jint,
    plain: jint,
    typed: jint,
) -> Result<()> {
    let character = |code: jint| {
        let character = u32::try_from(code).ok().and_then(char::from_u32);
        character.filter(|c| !c.is_control())
    };
    let key = match code {
        66 | 160 => Key::Enter,
        61 => Key::Tab,
        62 => Key::Space,
        111 => Key::Escape,
        67 => Key::Backspace,
        112 => Key::Delete,
        21 => Key::Left,
        22 => Key::Right,
        19 => Key::Up,
        20 => Key::Down,
        122 => Key::Home,
        123 => Key::End,
        92 => Key::PageUp,
        93 => Key::PageDown,
        131..=142 => Key::Function((code - 130) as u8),
        _ => character(plain).map_or(Key::Other, |c| Key::Char(c.to_ascii_lowercase())),
    };
    let modifiers = Modifiers {
        shift: meta & 0x1 != 0,
        alt: meta & 0x2 != 0,
        ctrl: meta & 0x1000 != 0,
        meta: meta & 0x1_0000 != 0,
    };
    let repeat = meta & 0x4 != 0;
    let text = character(typed).filter(|_| !modifiers.ctrl && !modifiers.meta);
    let text = text.map(|c| c.to_string().into());
    input(Event::Key(KeyEvent { key, pressed, repeat, modifiers, text }))
}

fn edited<'a>(
    env: &mut Env<'a>,
    _: JClass<'a>,
    edits: jint,
    text: JString<'a>,
    spans: JIntArray<'a>,
) -> Result<()> {
    let text = text.to_string();
    let mut units = [0; 4];
    spans.get_region(env, 0, &mut units)?;
    let bytes = |units: i32| byte_offset(&text, units);
    let [from, to, start, end] = units;
    let compose = (start >= 0 && end > start).then(|| (bytes(start), bytes(end)));
    let selection = (bytes(from), bytes(to));
    notify(Notice::Edited(edits, TextContent { selection, compose, text }))
}

fn back<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    phase: jint,
    progress: jfloat,
    from_left: jboolean,
    y: jfloat,
) -> Result<()> {
    input(Event::Back(match phase {
        0 => BackEvent::Drag { progress, from_left, y },
        1 => BackEvent::Cancel,
        _ => BackEvent::Commit,
    }))
}

fn hinges<'a>(env: &mut Env<'a>, _: JClass<'a>, hinges: JFloatArray<'a>) -> Result<()> {
    let mut values = vec![0.0; hinges.len(env)?];
    hinges.get_region(env, 0, &mut values)?;
    let hinge = |&[left, top, right, bottom, is_hinge, is_half_open]: &[f32; 6]| Hinge {
        bounds: Rect::new(left, top, right, bottom),
        is_flat: is_half_open == 0.0,
        is_separating: is_hinge + is_half_open > 0.0,
    };
    notify(Notice::Hinges(values.as_chunks().0.iter().map(hinge).collect()))
}

fn long_click<'a>(_: &mut Env<'a>, _: JClass<'a>, element: jlong) -> Result<()> {
    notify(Notice::LongClick(element as u64))
}

#[expect(clippy::too_many_arguments, reason = "Java passes them like this")]
fn outline<'a>(
    _: &mut Env<'a>,
    _: JClass<'a>,
    left: jfloat,
    top: jfloat,
    right: jfloat,
    bottom: jfloat,
    width: jfloat,
    color: jint,
) -> Result<()> {
    let bounds = Rect::new(left, top, right, bottom);
    notify(Notice::Outline(bounds, width, Color::argb(color as u32)))
}

fn byte_offset(text: &str, units: i32) -> usize {
    let mut left = usize::try_from(units).unwrap_or(0);
    let end = text.char_indices().find(|(_, c)| {
        let done = left == 0;
        left = left.saturating_sub(c.len_utf16());
        done
    });
    end.map_or(text.len(), |(at, _)| at)
}
