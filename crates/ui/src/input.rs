use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

use material3_render::{Affine, Point, Rect, Size};

use crate::back::BackEvent;
use crate::layout::Axis;
use crate::modifier::{Mod, Outline, TOUCH_TARGET};
use crate::scroll::{Chain, Glide, Link, ScrollSource, Scroller, Stretches};
use crate::state::{State, untracked};
use crate::text_input::{Command, TextContent, TextInput, TextState};
use crate::tree::{Core, NodeId};

const TOUCH_SLOP: f32 = 8.0;
const MOUSE_SLOP: f32 = 3.0;
const LONG_PRESS: f64 = 0.5;
const TAP_DELAY: f64 = 0.1;
const DOUBLE_CLICK: f64 = 0.4;
const DOUBLE_TAP: f64 = 0.3;
const UNMASKED: f64 = 1.5;

/// The kind of device behind a pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerType {
    /// A mouse or a touchpad.
    #[default]
    Mouse,
    /// A finger on a touchscreen.
    Touch,
    /// A pen on a touchscreen or a tablet.
    Pen,
}

/// A button of a mouse. Fingers and pens use [`Primary`](Self::Primary).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerButton {
    /// The main button, usually on the left.
    #[default]
    Primary,
    /// The button for context menus, usually on the right.
    Secondary,
    /// The middle button, usually the wheel.
    Middle,
}

/// The look of the mouse cursor, see [`Modifier::cursor`](crate::Modifier::cursor).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorIcon {
    /// The usual arrow.
    #[default]
    Default,
    /// A hand, for links and other things to click.
    Pointer,
    /// A vertical bar, for text that can be selected.
    Text,
    /// An open hand, for things that can be dragged.
    Grab,
    /// A closed hand, for things that are being dragged.
    Grabbing,
    /// Arrows to the left and the right, for moving a vertical edge.
    ResizeHorizontal,
    /// Arrows up and down, for moving a horizontal edge.
    ResizeVertical,
    /// A sign that the action is not possible here.
    NotAllowed,
}

/// The modifier keys that are held down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// The Shift key.
    pub shift: bool,
    /// The Control key.
    pub ctrl: bool,
    /// The Alt key, or Option on Apple systems.
    pub alt: bool,
    /// The Windows, Super or Command key.
    pub meta: bool,
}

impl Modifiers {
    /// Returns whether the key for shortcuts is held: Command on Apple systems and Control
    /// elsewhere.
    pub fn command(self) -> bool {
        if cfg!(target_vendor = "apple") { self.meta } else { self.ctrl }
    }

    pub(crate) fn word(self) -> bool {
        if cfg!(target_vendor = "apple") { self.alt } else { self.ctrl }
    }
}

/// A key of a keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A key that types a character.
    Char(char),
    /// The Enter key.
    Enter,
    /// The Tab key, which moves the focus.
    Tab,
    /// The space bar.
    Space,
    /// The Escape key, which goes back or closes a popup.
    Escape,
    /// The key that deletes the character before the cursor.
    Backspace,
    /// The key that deletes the character after the cursor.
    Delete,
    /// The left arrow key.
    Left,
    /// The right arrow key.
    Right,
    /// The up arrow key.
    Up,
    /// The down arrow key.
    Down,
    /// The Home key.
    Home,
    /// The End key.
    End,
    /// The Page Up key.
    PageUp,
    /// The Page Down key.
    PageDown,
    /// A function key by its number, for example `1` for F1.
    Function(u8),
    /// Any other key.
    Other,
}

/// A key that has been pressed or released.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyEvent {
    /// The key.
    pub key: Key,
    /// `true` if the key was pressed, `false` if it was released.
    pub pressed: bool,
    /// Whether the event comes from holding the key down.
    pub repeat: bool,
    /// The modifier keys that are held.
    pub modifiers: Modifiers,
    /// The text that the key types, if there is any.
    pub text: Option<Arc<str>>,
}

impl KeyEvent {
    /// Creates the event for pressing `key` without modifiers, including the text that it types.
    pub fn press(key: Key) -> Self {
        let text = match key {
            Key::Char(c) => Some(c.to_string().into()),
            Key::Space => Some(" ".into()),
            _ => None,
        };
        Self { key, pressed: true, repeat: false, modifiers: Modifiers::default(), text }
    }
}

/// Input from an input method or an on-screen keyboard.
#[derive(Clone, Debug, PartialEq)]
pub enum ImeEvent {
    /// Text that is still being composed, and the cursor or selection in it in bytes.
    ///
    /// An empty text ends the composition. `None` hides the cursor.
    Preedit(String, Option<(usize, usize)>),
    /// Text that is finished. It replaces the text that was being composed.
    Commit(String),
    /// The complete new content of the text field.
    Edit(TextContent),
}

/// Input for a [`Root`](crate::Root). Positions are in the window, in dp.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A pointer touches the screen or a mouse button is pressed. `id` tells several pointers
    /// apart.
    Down {
        /// The position in the window, in dp.
        position: Point,
        /// The kind of device.
        pointer: PointerType,
        /// A number that tells several pointers apart.
        id: u64,
        /// The button. Fingers and pens use the primary one.
        button: PointerButton,
    },
    /// A pointer moves, with a button pressed or without.
    Move {
        /// The position in the window, in dp.
        position: Point,
        /// The kind of device.
        pointer: PointerType,
        /// A number that tells several pointers apart.
        id: u64,
    },
    /// A pointer is lifted or a mouse button is released.
    Up {
        /// The position in the window, in dp.
        position: Point,
        /// The kind of device.
        pointer: PointerType,
        /// A number that tells several pointers apart.
        id: u64,
        /// The button. Fingers and pens use the primary one.
        button: PointerButton,
    },
    /// The system has taken over the pointer, so its gesture ends without an effect.
    Cancel {
        /// A number that tells several pointers apart.
        id: u64,
    },
    /// The mouse has left the window.
    Leave,
    /// A mouse wheel turns or two fingers move on a touchpad.
    ///
    /// `delta` is in dp, and a positive `y` moves the content down. If `precise` is `true`, as with
    /// a touchpad, the content follows at once. Otherwise it glides to the new place.
    Wheel {
        /// The position of the mouse in the window, in dp.
        position: Point,
        /// The distance by which the content moves, in dp.
        delta: Point,
        /// Whether the content follows at once instead of gliding.
        precise: bool,
    },
    /// The fingers have left the touchpad. With `momentum`, the content keeps moving at its last
    /// speed.
    WheelEnd {
        /// Whether the content keeps moving at its last speed.
        momentum: bool,
    },
    /// Other modifier keys are held than before.
    Modifiers(Modifiers),
    /// A key is pressed or released.
    Key(KeyEvent),
    /// An input method or an on-screen keyboard sends text.
    Ime(ImeEvent),
    /// A gesture or a button of the system goes back.
    Back(BackEvent),
    /// The window has got the focus of the system, or has lost it if `false`.
    Focus(bool),
}

/// What a pointer has done in a [`PointerEvent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerKind {
    /// It has been pressed.
    Down,
    /// It has moved while it is pressed.
    Move,
    /// It has been released.
    Up,
    /// The system has taken over the pointer.
    Cancel,
}

/// A press or a movement of a pointer for [`Modifier::on_pointer`](crate::Modifier::on_pointer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerEvent {
    /// What the pointer has done.
    pub kind: PointerKind,
    /// The position in the element, in dp.
    pub position: Point,
    /// The size of the element, in dp.
    pub size: Size,
    /// The kind of device.
    pub pointer: PointerType,
    /// A number that tells several pointers apart.
    pub id: u64,
    /// The button that was pressed.
    pub button: PointerButton,
}

/// A press of an element, for example to draw a ripple.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    /// A number that tells the presses of one element apart.
    pub id: u32,
    /// The position of the press in the element, in dp. With a keyboard, it is the center.
    pub position: Point,
    /// The time of the press, in seconds on the clock of [`Canvas::now`](crate::Canvas::now).
    pub started: f64,
    /// The time of the release, or `None` while the element is pressed.
    pub ended: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Flags {
    hovered: bool,
    focused: bool,
    focus_visible: bool,
    pressed: bool,
    dragged: bool,
}

/// Tells whether an element is pressed, hovered, dragged or focused, and moves the focus to it.
///
/// The handle is `Copy`. Give it to a modifier such as
/// [`Modifier::on_click`](crate::Modifier::on_click), which reports to it, and read it wherever the
/// look depends on it. Its methods return `false` once the place that remembered it has left the
/// interface.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let interaction = ui.interaction();
/// let color = Val::new(move || match interaction.is_pressed() {
///     true => Color::rgb(0x4f378b),
///     false => Color::rgb(0x6750a4),
/// });
/// let button = Modifier::new().size(120.0, 40.0).background(color, Shape::PILL);
/// ui.space(button.on_click(interaction, || println!("clicked")));
/// # }
/// ```
#[doc(alias = "InteractionSource")]
#[doc(alias = "FocusRequester")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interaction {
    flags: State<Flags>,
    presses: State<Vec<Press>>,
}

thread_local! {
    static REQUESTS: RefCell<Vec<Request>> = const { RefCell::new(Vec::new()) };
}

enum Request {
    Focus(Interaction),
    MoveFocus(FocusMove),
    ClearFocus,
    Edit(Rc<TextInput>, Command),
}

impl Request {
    fn send(self) {
        REQUESTS.with(|requests| requests.borrow_mut().push(self));
    }
}

impl Default for Interaction {
    fn default() -> Self {
        Self::new()
    }
}

impl Interaction {
    /// Creates an interaction that lives as long as the thread.
    ///
    /// Inside the interface, use [`Ui::interaction`](crate::Ui::interaction) instead.
    pub fn new() -> Self {
        Self { flags: State::new(Flags::default()), presses: State::new(Vec::new()) }
    }

    pub(crate) fn dispose(self) {
        self.flags.dispose();
        self.presses.dispose();
    }

    pub(crate) fn is_alive(self) -> bool {
        self.flags.is_alive()
    }

    fn flags(self) -> Flags {
        if self.is_alive() { self.flags.get() } else { Flags::default() }
    }

    /// Returns whether the mouse is over the element.
    pub fn is_hovered(self) -> bool {
        self.flags().hovered
    }

    /// Returns whether the element has the focus.
    pub fn is_focused(self) -> bool {
        self.flags().focused
    }

    /// Returns whether the element has the focus and should show it.
    ///
    /// This is the case after the keyboard was used, and not after a click.
    pub fn is_focus_visible(self) -> bool {
        self.flags().focus_visible
    }

    /// Returns whether the element is pressed, also with the keyboard.
    pub fn is_pressed(self) -> bool {
        self.flags().pressed
    }

    /// Returns whether the element is being dragged.
    pub fn is_dragged(self) -> bool {
        self.flags().dragged
    }

    /// Calls `f` with the current presses and those that have ended a short time ago.
    pub fn with_presses<R>(self, f: impl FnOnce(&[Press]) -> R) -> R {
        if self.presses.is_alive() { self.presses.with(|presses| f(presses)) } else { f(&[]) }
    }

    /// Moves the focus to the element and scrolls it into view.
    ///
    /// This happens with the next frame. If the element cannot take the focus, nothing has the
    /// focus afterwards.
    pub fn request_focus(self) {
        Request::Focus(self).send();
    }

    /// Copies whether `other` is pressed and dragged, or clears both if `on` is `false`.
    #[doc(alias = "emit")]
    pub fn follow(self, other: Self, on: bool) {
        let Flags { pressed, dragged, .. } = if on { other.flags() } else { Flags::default() };
        self.change(|f| (f.pressed, f.dragged) = (pressed, dragged));
    }

    fn change(self, f: impl FnOnce(&mut Flags)) {
        if self.flags.is_alive() {
            let mut flags = self.flags.peek();
            f(&mut flags);
            self.flags.set(flags);
        }
    }

    fn press(self, position: Point, now: f64) -> u32 {
        let id = self.presses.change(|presses| {
            presses.retain(|p| p.ended.is_none_or(|t| now - t < 1.0));
            let id = presses.last().map_or(0, |p| p.id.wrapping_add(1));
            presses.push(Press { id, position, started: now, ended: None });
            id
        });
        self.change(|f| f.pressed = true);
        id.unwrap_or(0)
    }

    fn release(self, id: u32, now: f64) {
        self.presses.update(|presses| {
            if let Some(press) = presses.iter_mut().find(|p| p.id == id) {
                press.ended = Some(now);
            }
        });
        self.change(|f| f.pressed = false);
    }
}

/// Takes the focus away from the element that has it, which also closes an on-screen keyboard.
#[doc(alias = "FocusManager")]
pub fn clear_focus() {
    Request::ClearFocus.send();
}

pub(crate) fn edit_text(input: &Rc<TextInput>, command: Command) {
    Request::Edit(input.clone(), command).send();
}

/// A direction for [`move_focus`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusMove {
    /// The next element, as with the Tab key. The first one follows the last one.
    Next,
    /// The previous element, as with Shift and Tab. The last one comes before the first one.
    Previous,
    /// The first element.
    First,
    /// The last element.
    Last,
    /// The next element whose name begins with this letter, in upper or lower case.
    Letter(char),
}

/// Moves the focus to another element and scrolls it into view.
#[doc(alias = "FocusManager")]
pub fn move_focus(to: FocusMove) {
    Request::MoveFocus(to).send();
}

/// The reaction of an element to clicks, for [`Modifier::click`](crate::Modifier::click).
///
/// For a plain click, [`Modifier::on_click`](crate::Modifier::on_click) is shorter.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let click = Click::new(ui.interaction(), || println!("open"))
///     .on_long_click(|| println!("select"))
///     .long_click_label("Select");
/// let text = TextSpec::new("Holiday.jpg", TextStyle::default());
/// ui.text_node(Modifier::new().touch_target().click(click), text, Color::BLACK);
/// # }
/// ```
pub struct Click {
    pub(crate) interaction: Interaction,
    pub(crate) on_click: Rc<dyn Fn()>,
    pub(crate) on_long_click: Option<Rc<dyn Fn()>>,
    pub(crate) long_click_label: Option<Rc<str>>,
    pub(crate) enabled: bool,
    pub(crate) focusable: bool,
}

impl Click {
    /// Creates a reaction that calls `on_click` and reports presses, hovering and focus to
    /// `interaction`.
    pub fn new(interaction: Interaction, on_click: impl Fn() + 'static) -> Self {
        Self::shared(interaction, Rc::new(on_click))
    }

    /// Creates a reaction like [`new`](Self::new) from a function that is already shared.
    pub fn shared(interaction: Interaction, on_click: Rc<dyn Fn()>) -> Self {
        Self {
            interaction,
            on_click,
            on_long_click: None,
            long_click_label: None,
            enabled: true,
            focusable: true,
        }
    }

    /// Sets whether the element reacts to input. The default is `true`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Calls `f` after a long press or a click with the secondary mouse button.
    pub fn on_long_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_long_click = Some(Rc::new(f));
        self
    }

    /// Sets what screen readers announce as the effect of a long press.
    #[doc(alias = "onLongClickLabel")]
    pub fn long_click_label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.long_click_label = Some(label.into());
        self
    }

    /// Sets whether the element can take the keyboard focus. The default is `true`.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }
}

/// A movement during a drag. All values are in dp, in the coordinates of the element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragEvent {
    /// The position of the pointer.
    pub position: Point,
    /// The movement since the last event.
    pub delta: Point,
    /// The movement since the press.
    pub total: Point,
}

/// The reaction of an element to dragging, for [`Modifier::draggable`](crate::Modifier::draggable).
///
/// A drag begins when the pointer has moved 8 dp, or 3 dp with a mouse.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let place = ui.remember(|| Point::ZERO);
/// let drag = Drag::new(None, move |event| place.update(|place| *place += event.delta));
/// let handle = Modifier::new().offset(place).draggable(drag);
/// ui.space(handle.square(48.0).background(Color::rgb(0x6750a4), Shape::PILL));
/// # }
/// ```
pub struct Drag {
    axis: Option<Axis>,
    enabled: bool,
    tap: bool,
    interaction: Option<Interaction>,
    on_start: Option<Rc<dyn Fn(Point)>>,
    on_drag: Rc<dyn Fn(&DragEvent)>,
    on_end: Option<Rc<dyn Fn(Point)>>,
}

impl Drag {
    /// Creates a reaction that calls `on_drag` for every movement.
    ///
    /// With an `axis`, only movements along it begin a drag. `None` allows every direction.
    pub fn new(axis: impl Into<Option<Axis>>, on_drag: impl Fn(&DragEvent) + 'static) -> Self {
        Self {
            axis: axis.into(),
            enabled: true,
            tap: false,
            interaction: None,
            on_start: None,
            on_drag: Rc::new(on_drag),
            on_end: None,
        }
    }

    /// Sets whether the element can be dragged. The default is `true`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Begins with the press instead of the first movement, as the track of a slider does.
    ///
    /// With a finger or a pen, a tap starts and ends the drag at once, and a movement begins it as
    /// usual.
    pub fn starts_on_press(mut self) -> Self {
        self.tap = true;
        self
    }

    /// Reports to `interaction` whether the element is being dragged.
    pub fn interaction(mut self, interaction: Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }

    /// Calls `f` with the position of the press in dp when a drag begins.
    pub fn on_start(mut self, f: impl Fn(Point) + 'static) -> Self {
        self.on_start = Some(Rc::new(f));
        self
    }

    /// Calls `f` with the velocity in dp per second when a drag ends.
    ///
    /// The velocity is zero if the drag was canceled.
    pub fn on_end(mut self, f: impl Fn(Point) + 'static) -> Self {
        self.on_end = Some(Rc::new(f));
        self
    }

    fn start(&self, position: Point) {
        if let Some(interaction) = self.interaction {
            interaction.change(|f| f.dragged = true);
        }
        if let Some(on_start) = &self.on_start {
            on_start(position);
        }
    }

    fn end(&self, velocity: Point) {
        self.let_go();
        if let Some(on_end) = &self.on_end {
            on_end(velocity);
        }
    }

    fn let_go(&self) {
        if let Some(interaction) = self.interaction {
            interaction.change(|f| f.dragged = false);
        }
    }

    fn tap(self: Rc<Self>, position: Point) -> Option<Rc<Click>> {
        let interaction = self.interaction?;
        let tap = move || {
            self.start(position);
            self.end(Point::ZERO);
        };
        Some(Rc::new(Click::new(interaction, tap)))
    }
}

struct Target {
    node: NodeId,
    level: usize,
    local: Affine,
    size: Size,
    around: Option<(Affine, Rect)>,
}

impl Target {
    fn covers(&self, p: Point, slack: f32) -> bool {
        let (local, bounds) = self.around.unwrap_or((self.local, self.size.to_rect()));
        bounds.expand(slack).contains(local.apply(p))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Hit {
    Miss,
    Near,
    Direct,
}

enum Mode {
    Undecided,
    Raw(usize),
    Drag(Rc<Drag>, usize),
    Scroll(Rc<Chain>),
    SelectText(Rc<TextInput>, usize),
    Over,
}

struct Pressed {
    click: Rc<Click>,
    target: usize,
    id: Option<u32>,
}

struct Gesture {
    id: u64,
    pointer: PointerType,
    button: PointerButton,
    start: Point,
    last: Point,
    started: f64,
    path: Vec<Target>,
    pressed: Option<Pressed>,
    text: Option<usize>,
    taps: u32,
    stops: bool,
    long_press: Option<(State<bool>, usize)>,
    held: bool,
    mode: Mode,
    track: Track,
}

#[derive(Default)]
struct Track(VecDeque<(f64, Point)>);

impl Track {
    const LENGTH: usize = 20;
    const HORIZON: f64 = 100.0;
    const PAUSE: f64 = 40.0;
    const FASTEST: f32 = 8000.0;

    fn add(&mut self, time: f64, position: Point) {
        if self.0.len() == Self::LENGTH {
            self.0.pop_front();
        }
        self.0.push_back((time, position));
    }

    fn velocity(&self, time: f64) -> Point {
        let millis = |from: f64, to: f64| ((to - from) * 1000.0).round();
        let Some(&(end, _)) = self.0.back() else { return Point::ZERO };
        let mut next = time;
        let recent = self.0.iter().rev().take_while(|&&(t, _)| {
            let pause = millis(t, next);
            next = t;
            pause <= Self::PAUSE && millis(t, end) <= Self::HORIZON
        });
        let recent: Vec<_> = recent.map(|&(t, position)| (t - end, position)).collect();
        let along = |axis: fn(Point) -> f32| {
            let speed = slope(recent.iter().map(|&(t, position)| (t, f64::from(axis(position)))));
            (speed as f32).max(-Self::FASTEST).min(Self::FASTEST)
        };
        Point::new(along(|p| p.x), along(|p| p.y))
    }
}

fn slope(points: impl Iterator<Item = (f64, f64)> + Clone) -> f64 {
    let mean = |f: fn(f64, f64) -> f64| {
        let (sum, count) = points.clone().fold((0.0, 0.0), |(s, n), (t, x)| (s + f(t, x), n + 1.0));
        sum / count
    };
    let (t, tt, x) = (mean(|t, _| t), mean(|t, _| t * t), mean(|_, x| x));
    let covariance = |f: fn(f64, f64) -> f64, a: f64, b: f64| mean(f) - a * b;
    let (t_t, t_tt) = (covariance(|t, _| t * t, t, t), covariance(|t, _| t * t * t, t, tt));
    let (t_x, tt_x) = (covariance(|t, x| t * x, t, x), covariance(|t, x| t * t * x, tt, x));
    let tt_tt = covariance(|t, _| t * t * t * t, tt, tt);
    let determinant = t_t * tt_tt - t_tt * t_tt;
    if determinant > 1e-6 * t_t * tt_tt {
        (t_x * tt_tt - tt_x * t_tt) / determinant
    } else if t_t > 1e-9 {
        t_x / t_t
    } else {
        0.0
    }
}

type HoverHandler = (NodeId, usize, Rc<dyn Fn(Option<Point>)>);

struct Touchpad {
    chain: Rc<Chain>,
    at: f32,
    track: Track,
}

impl Gesture {
    fn slop(&self) -> f32 {
        if self.pointer == PointerType::Mouse { MOUSE_SLOP } else { TOUCH_SLOP }
    }

    fn let_go(&mut self) -> bool {
        let held = std::mem::take(&mut self.held);
        if let Some((state, _)) = self.long_press.take()
            && held
        {
            state.set(false);
        }
        held
    }
}

#[derive(Default)]
pub(crate) struct Input {
    gestures: Vec<Gesture>,
    mouse: Option<Point>,
    hovered: Vec<Interaction>,
    hover_handlers: Vec<HoverHandler>,
    pub cursor: CursorIcon,
    focus: Option<Focus>,
    focus_within: Vec<State<bool>>,
    outer_focus: Vec<(NodeId, Option<Focus>)>,
    pub squeezed: bool,
    keyboard: bool,
    key_press: Option<(Rc<Click>, u32)>,
    glides: Vec<Glide>,
    pub stretches: Stretches,
    touchpad: Option<Touchpad>,
    pub time: f64,
    clicks: (Point, f64, u32),
    pub unmasked: Option<(TextState, f64)>,
    modifiers: Modifiers,
    pub is_away: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Focus {
    node: NodeId,
    interaction: Interaction,
}

enum Focusable {
    Click(Rc<Click>),
    Text(Rc<TextInput>),
    Plain,
}

fn focusable(m: &Mod) -> Option<(Interaction, Focusable)> {
    match m {
        Mod::Click(click) if click.enabled && click.focusable => {
            Some((click.interaction, Focusable::Click(click.clone())))
        }
        Mod::Focus(interaction) => Some((*interaction, Focusable::Plain)),
        Mod::TextInput(input) if input.enabled => {
            Some((input.interaction, Focusable::Text(input.clone())))
        }
        _ => None,
    }
}

impl Core {
    pub fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::Down { position, pointer, id, button } => {
                self.pointer_down(position, pointer, id, button)
            }
            Event::Move { position, pointer, id } => {
                if pointer != PointerType::Touch {
                    self.input.mouse = Some(position);
                    self.update_hover();
                }
                self.pointer_move(position, id)
            }
            Event::Up { position, id, .. } => self.pointer_up(position, id),
            Event::Cancel { id } => {
                let Some(at) = self.input.gestures.iter().position(|g| g.id == id) else {
                    return false;
                };
                let gesture = self.input.gestures.remove(at);
                self.cancel(gesture);
                true
            }
            Event::Leave => {
                self.input.mouse = None;
                self.update_hover();
                true
            }
            Event::Wheel { position, delta, precise } => self.wheel(position, delta, precise),
            Event::WheelEnd { momentum } => {
                let Some(pad) = self.input.touchpad.take() else { return false };
                let velocity = if momentum { pad.track.velocity(self.input.time).x } else { 0.0 };
                self.let_go(&pad.chain, velocity);
                true
            }
            Event::Modifiers(modifiers) => {
                self.input.modifiers = modifiers;
                false
            }
            Event::Key(event) => self.key(&event),
            Event::Ime(event) => {
                let Some((_, Focusable::Text(input))) = self.focused() else { return false };
                input.ime(&mut self.fonts, event);
                let hide = (input.state, self.now + UNMASKED);
                self.input.unmasked = input.state.is_unmasked().then_some(hide);
                true
            }
            Event::Back(event) => self.back(event),
            Event::Focus(focused) => {
                self.input.is_away = !focused;
                self.input.modifiers = Modifiers::default();
                self.release_key();
                if let Some((_, input)) = self.text_input() {
                    input.show_caret();
                    self.needs_draw = true;
                }
                false
            }
        }
    }

    fn hit_path(&self, point: Point, pointer: PointerType) -> Vec<Target> {
        let mut path = Vec::new();
        for (id, popup) in self.active_popups().rev() {
            if self.hit(id, Affine::IDENTITY, point, pointer, &mut path) != Hit::Miss || popup.modal
            {
                return path;
            }
        }
        self.hit(self.root, Affine::IDENTITY, point, pointer, &mut path);
        path
    }

    fn hit(
        &self,
        id: NodeId,
        outer: Affine,
        point: Point,
        pointer: PointerType,
        path: &mut Vec<Target>,
    ) -> Hit {
        let node = self.node(id);
        if !node.is_laid_out() || node.is_inert() {
            return Hit::Miss;
        }
        let at = node.position;
        let local = Affine::translate(-at.x, -at.y) * outer;
        self.hit_level(id, 0, local, point - at, pointer, None, path)
    }

    #[allow(clippy::too_many_arguments)]
    fn hit_level(
        &self,
        id: NodeId,
        i: usize,
        local: Affine,
        p: Point,
        pointer: PointerType,
        mut around: Option<(Affine, Rect)>,
        path: &mut Vec<Target>,
    ) -> Hit {
        let node = self.node(id);
        let size = node.levels[i].size;
        let Some(m) = node.mods.get(i) else {
            let before = path.len();
            let mut near = None;
            for &child in self.stacked(id).iter().rev() {
                match self.hit(child, local, p, pointer, path) {
                    Hit::Direct => return Hit::Direct,
                    Hit::Near => near = near.or(Some(path.split_off(before))),
                    Hit::Miss => {}
                }
                path.truncate(before);
            }
            return near.map_or(Hit::Miss, |near| {
                path.extend(near);
                Hit::Near
            });
        };
        let forced = around.is_some();
        let inside = forced || size.to_rect().contains(p);
        match m {
            Mod::Clip(shape) if !forced => {
                let inside_shape = inside
                    && match untracked(|| shape.get()).outline(size, node.rtl) {
                        Outline::Rounded(radii) => radii.contains(size, p),
                        Outline::Path(shape) => shape.contains(p),
                    };
                if !inside_shape {
                    return Hit::Miss;
                }
            }
            Mod::Scroll { .. } if !inside => return Hit::Miss,
            Mod::Layer(layer) if untracked(|| layer.get()).alpha <= 0.0 => return Hit::Miss,
            _ => {}
        }
        let Some(step) = self.step(node, i).inverse() else { return Hit::Miss };
        let mut inner = step.apply(p);
        let mut best = Hit::Direct;
        if matches!(m, Mod::TouchTarget(_)) && !forced && pointer == PointerType::Touch {
            let least = Size::new(size.width.max(TOUCH_TARGET), size.height.max(TOUCH_TARGET));
            let target = Rect::from_center_size(size.to_rect().center(), least);
            if target.contains(p) {
                let bounds = node.level_size(i + 1);
                inner = clamp(inner, bounds);
                around = Some((local, target));
                best = if inside { Hit::Direct } else { Hit::Near };
            }
        }
        let before = path.len();
        let hit = self.hit_level(id, i + 1, step * local, inner, pointer, around, path).min(best);
        if hit == Hit::Miss {
            path.truncate(before);
        }
        if matches!(m, Mod::TextField)
            && inside
            && !path[before..].iter().any(|target| self.takes_presses(target))
        {
            self.aim_at_text(id, path);
        }
        let takes_input = match m {
            Mod::Click(_)
            | Mod::Hover(_)
            | Mod::HoverMove(_)
            | Mod::Drag(_)
            | Mod::Scroller(_)
            | Mod::Pointer(_)
            | Mod::LongPress(_)
            | Mod::TextField
            | Mod::TextInput(_)
            | Mod::Block => true,
            Mod::Cursor(_) | Mod::NestedScroll(_) => false,
            _ => return hit,
        };
        if inside {
            path.push(Target { node: id, level: i, local, size, around });
        }
        if inside && takes_input { Hit::Direct } else { hit }
    }

    fn mod_of(&self, target: &Target) -> Option<&Mod> {
        self.get(target.node)?.mods.get(target.level)
    }

    fn takes_presses(&self, target: &Target) -> bool {
        match self.mod_of(target) {
            Some(Mod::Drag(drag)) => drag.tap,
            Some(Mod::Click(_) | Mod::TextInput(_) | Mod::Pointer(_) | Mod::Block) => true,
            _ => false,
        }
    }

    pub fn text_input_in(&self, id: NodeId) -> Option<(NodeId, Rc<TextInput>)> {
        let node = self.node(id);
        let own = node.mods.iter().find_map(|m| match m {
            Mod::TextInput(input) => Some((id, input.clone())),
            _ => None,
        });
        own.or_else(|| node.flat.iter().find_map(|&child| self.text_input_in(child)))
    }

    fn aim_at_text(&self, id: NodeId, path: &mut Vec<Target>) {
        let Some((id, _)) = self.text_input_in(id) else { return };
        let node = self.node(id);
        for (level, m) in node.mods.iter().enumerate().rev() {
            if matches!(m, Mod::TextInput(_) | Mod::Scroller(_))
                && let Some(local) = self.to_window(id, level).inverse()
            {
                let size = node.level_size(level);
                path.push(Target { node: id, level, local, size, around: None });
            }
        }
    }

    fn share_text_field(&self, a: NodeId, b: NodeId) -> bool {
        let around = |id| {
            std::iter::successors(Some(id), |&id| {
                Some(self.node(id).parent).filter(|&parent| parent != NodeId::NONE)
            })
        };
        let is_field = |id: &NodeId| {
            self.node(*id).mods.iter().any(|m| matches!(m, Mod::TextField | Mod::TextInput(_)))
        };
        around(a).filter(is_field).any(|field| around(b).any(|id| id == field))
    }

    pub fn update_hover(&mut self) {
        let path = |mouse| self.hit_path(mouse, PointerType::Mouse);
        let path = self.input.mouse.map_or_else(Vec::new, path);
        let mut hovered: Vec<Interaction> = Vec::new();
        let mut handlers = Vec::new();
        let mut cursor = None;
        for target in &path {
            match self.mod_of(target) {
                Some(Mod::Click(click)) if click.enabled => hovered.push(click.interaction),
                Some(Mod::Hover(interaction)) => hovered.push(*interaction),
                Some(Mod::HoverMove(f)) => {
                    let position = self.input.mouse.map(|mouse| target.local.apply(mouse));
                    handlers.push(((target.node, target.level, f.clone()), position));
                }
                Some(Mod::TextInput(input)) if input.enabled => {
                    hovered.push(input.interaction);
                    cursor = cursor.or(Some(CursorIcon::Text));
                }
                Some(Mod::Cursor(icon)) => cursor = cursor.or(Some(*icon)),
                _ => {}
            }
        }
        for old in &self.input.hovered {
            if !hovered.contains(old) {
                old.change(|f| f.hovered = false);
            }
        }
        for new in &hovered {
            new.change(|f| f.hovered = true);
        }
        self.input.hovered = hovered;
        self.input.cursor = cursor.unwrap_or_default();
        for (node, level, f) in &self.input.hover_handlers {
            if !handlers.iter().any(|((n, l, _), _)| (n, l) == (node, level)) {
                f(None);
            }
        }
        handlers.iter().for_each(|((.., f), position)| f(*position));
        self.input.hover_handlers = handlers.into_iter().map(|(handler, _)| handler).collect();
    }

    fn pointer_down(
        &mut self,
        position: Point,
        pointer: PointerType,
        id: u64,
        button: PointerButton,
    ) -> bool {
        self.input.keyboard = false;
        if self.dismiss_outside(position, pointer) {
            return true;
        }
        let path = self.hit_path(position, pointer);
        let touched: Vec<_> = path
            .iter()
            .filter_map(|target| match self.mod_of(target) {
                Some(Mod::Scroller(scroller)) => Some((target.node, scroller.axis)),
                _ => None,
            })
            .collect();
        let mut stopped = false;
        self.input.glides.retain(|glide| {
            let hit = touched.contains(&(glide.chain.node, glide.chain.scroller.axis));
            stopped |= hit && glide.is_fast();
            !hit
        });

        let observer = path.iter().enumerate().find_map(|(i, target)| match self.mod_of(target) {
            Some(Mod::LongPress(held)) => Some((*held, i)),
            _ => None,
        });
        let mut gesture = Gesture {
            id,
            pointer,
            button,
            start: position,
            last: position,
            started: self.now,
            path,
            pressed: None,
            text: None,
            taps: 0,
            stops: stopped,
            long_press: observer.filter(|_| pointer != PointerType::Mouse && !stopped),
            held: false,
            mode: Mode::Undecided,
            track: Track([(self.input.time, position)].into()),
        };
        for (i, target) in gesture.path.iter().enumerate() {
            let Some(Mod::Pointer(f)) = self.mod_of(target).cloned() else { continue };
            let (kind, position) = (PointerKind::Down, target.local.apply(position));
            if f(&PointerEvent { kind, position, size: target.size, pointer, id, button }) {
                gesture.mode = Mode::Raw(i);
                break;
            }
        }
        let mut claimed = false;
        for (i, target) in gesture.path.iter().enumerate() {
            if matches!(gesture.mode, Mode::Raw(_)) {
                break;
            }
            let local = target.local.apply(position);
            let Some(m) = self.mod_of(target).cloned() else { continue };
            match m {
                Mod::Scroller(scroller) if scroller.enabled && pointer != PointerType::Mouse => {
                    scroller.target.stop();
                }
                _ if stopped || button == PointerButton::Middle => {}
                Mod::Click(click) if click.enabled && !claimed => {
                    claimed = true;
                    if button == PointerButton::Secondary {
                        if let Some(f) = &click.on_long_click {
                            f();
                        }
                        gesture.mode = Mode::Over;
                        break;
                    }
                    gesture.pressed = Some(Pressed { click, target: i, id: None });
                }
                Mod::TextInput(input) if input.enabled && !claimed => {
                    claimed = !input.is_label;
                    gesture.text = Some(i);
                    if button == PointerButton::Secondary {
                        input.open_menu(&mut self.fonts, local);
                        gesture.mode = Mode::Over;
                        break;
                    }
                    let mouse = pointer == PointerType::Mouse;
                    let (last, time, count) = self.input.clicks;
                    let (timeout, slop) = if mouse {
                        (DOUBLE_CLICK, TOUCH_SLOP)
                    } else {
                        (DOUBLE_TAP, 2.0 * TOUCH_SLOP)
                    };
                    let again = self.now - time < timeout && last.distance(position) < slop;
                    let count = if again { count % 3 + 1 } else { 1 };
                    if mouse {
                        self.input.clicks = (position, self.now, count);
                        let extend = self.input.modifiers.shift;
                        input.mouse_down(&mut self.fonts, local, count, extend);
                        gesture.mode = Mode::SelectText(input, i);
                        break;
                    }
                    gesture.taps = count;
                }
                Mod::Drag(drag) if drag.enabled && drag.tap && !claimed => {
                    claimed = true;
                    if pointer == PointerType::Mouse {
                        drag.start(local);
                        gesture.mode = Mode::Drag(drag, i);
                        break;
                    }
                    if let Some(click) = drag.tap(local) {
                        gesture.pressed = Some(Pressed { click, target: i, id: None });
                    }
                }
                Mod::Block => claimed = true,
                _ => {}
            }
        }
        let interested = !gesture.path.is_empty();
        self.show_focus(false);
        if pointer == PointerType::Mouse {
            self.focus_pressed(&gesture);
        } else if let Some(i) = gesture.text.filter(|_| gesture.taps > 1) {
            self.select_word(&mut gesture, i);
        }
        self.input.gestures.retain(|g| g.id != id);
        self.input.gestures.push(gesture);
        self.advance_gestures();
        interested
    }

    fn focus_pressed(&mut self, gesture: &Gesture) {
        let text = gesture.text.and_then(|i| match self.mod_of(&gesture.path[i]) {
            Some(Mod::TextInput(input)) => Some(input),
            _ => None,
        });
        let is_tap =
            gesture.pointer != PointerType::Mouse && matches!(gesture.mode, Mode::Undecided);
        if let Some(input) = text.filter(|input| !(input.is_label && is_tap)) {
            self.focus_on(input.interaction);
        } else if let Some((focused, input)) = self.text_input() {
            let goes_on = match gesture.path.first().map(|target| target.node) {
                Some(node) if node == focused => !input.is_label,
                Some(node) => self.get(node).is_none() || self.share_text_field(focused, node),
                None => false,
            };
            if !goes_on {
                self.set_focus(None);
            }
        }
    }

    fn select_word(&mut self, gesture: &mut Gesture, i: usize) {
        let Some(Mod::TextInput(input)) = self.mod_of(&gesture.path[i]).cloned() else { return };
        release(gesture.pressed.take(), self.now);
        gesture.mode = Mode::SelectText(input.clone(), i);
        self.focus_pressed(gesture);
        let at = gesture.path[i].local.apply(gesture.start);
        input.touch(&mut self.fonts, at, gesture.taps.max(2));
        input.hold();
    }

    pub fn advance_gestures(&mut self) {
        let now = self.now;
        let mut gestures = std::mem::take(&mut self.input.gestures);
        for gesture in &mut gestures {
            let delay = self.press_delay(gesture);
            if !matches!(gesture.mode, Mode::Undecided) {
                continue;
            }
            let is_long = now >= gesture.started + LONG_PRESS;
            if let Some(i) = gesture.text
                && is_long
            {
                self.select_word(gesture, i);
            }
            if let Some((state, _)) = gesture.long_press
                && is_long
                && !gesture.held
            {
                gesture.held = true;
                state.set(true);
            }
            let Some(pressed) = &mut gesture.pressed else { continue };
            if pressed.id.is_none() && now >= gesture.started + delay {
                let target = &gesture.path[pressed.target];
                let position = clamp(target.local.apply(gesture.start), target.size);
                pressed.id = Some(pressed.click.interaction.press(position, now));
            }
            if let Some(on_long_click) = &pressed.click.on_long_click
                && is_long
            {
                on_long_click();
                gesture.mode = Mode::Over;
                release(gesture.pressed.take(), now);
            }
        }
        gestures.append(&mut self.input.gestures);
        self.input.gestures = gestures;
    }

    fn press_delay(&self, gesture: &Gesture) -> f64 {
        let scrolls = |t: &Target| matches!(self.mod_of(t), Some(Mod::Scroller(s)) if s.enabled);
        let may_scroll = gesture.pointer != PointerType::Mouse && gesture.path.iter().any(scrolls);
        if may_scroll { TAP_DELAY } else { 0.0 }
    }

    pub fn mask_passwords(&mut self) {
        let now = self.now;
        if let Some((state, _)) = self.input.unmasked.take_if(|(_, until)| *until <= now) {
            state.mask_all();
        }
    }

    pub fn gesture_deadline(&self) -> Option<f64> {
        let deadline = |gesture: &Gesture| {
            if !matches!(gesture.mode, Mode::Undecided) {
                return None;
            }
            let waits = match &gesture.pressed {
                Some(pressed) if pressed.id.is_none() => {
                    return Some(gesture.started + self.press_delay(gesture));
                }
                Some(pressed) => pressed.click.on_long_click.is_some() || gesture.text.is_some(),
                None => gesture.text.is_some(),
            };
            let waits = waits || gesture.long_press.is_some() && !gesture.held;
            waits.then_some(gesture.started + LONG_PRESS)
        };
        self.input.gestures.iter().filter_map(deadline).min_by(f64::total_cmp)
    }

    fn pointer_move(&mut self, position: Point, id: u64) -> bool {
        let time = self.input.time;
        if let Some(gesture) = self.input.gestures.iter_mut().find(|g| g.id == id) {
            gesture.track.add(time, position);
        }
        self.follow(position, id)
    }

    fn follow(&mut self, position: Point, id: u64) -> bool {
        let Some(at) = self.input.gestures.iter().position(|g| g.id == id) else {
            return false;
        };
        let mut gesture = self.input.gestures.remove(at);
        let delta = position - gesture.last;
        gesture.last = position;

        if matches!(gesture.mode, Mode::Undecided) {
            self.decide(&mut gesture);
            let slack = if gesture.pointer == PointerType::Mouse { 0.0 } else { TOUCH_SLOP };
            let left = |target: usize| !gesture.path[target].covers(position, slack);
            if gesture.pressed.as_ref().is_some_and(|pressed| left(pressed.target)) {
                release(gesture.pressed.take(), self.now);
            }
            if gesture.long_press.is_some_and(|(_, target)| left(target)) {
                gesture.let_go();
            }
        } else {
            self.drag(&gesture, position, delta);
        }
        self.input.gestures.push(gesture);
        true
    }

    fn decide(&mut self, gesture: &mut Gesture) {
        let total = gesture.last - gesture.start;
        let slop = gesture.slop();
        let along = |axis: Axis| {
            let (main, cross) = match axis {
                Axis::Horizontal => (total.x.abs(), total.y.abs()),
                Axis::Vertical => (total.y.abs(), total.x.abs()),
            };
            main > slop && main >= cross
        };
        for (i, target) in gesture.path.iter().enumerate() {
            match self.mod_of(target) {
                Some(Mod::Drag(drag)) if drag.enabled => {
                    if !drag.axis.map_or(total.length() > slop, along) {
                        continue;
                    }
                    let drag = drag.clone();
                    drag.start(target.local.apply(gesture.start));
                    gesture.mode = Mode::Drag(drag, i);
                }
                Some(Mod::Scroller(scroller))
                    if scroller.enabled
                        && gesture.pointer != PointerType::Mouse
                        && along(scroller.axis) =>
                {
                    gesture.mode = Mode::Scroll(self.chain(target.node, scroller));
                }
                _ => continue,
            }
            release(gesture.pressed.take(), self.now);
            gesture.let_go();
            let excess = (total.length() - slop) / total.length();
            self.drag(gesture, gesture.last, total * excess);
            return;
        }
    }

    fn drag(&mut self, gesture: &Gesture, position: Point, delta: Point) {
        match &gesture.mode {
            Mode::Raw(i) => self.raw(gesture, *i, PointerKind::Move, position),
            Mode::Drag(drag, i) => {
                let local = |p: Point| gesture.path[*i].local.apply(p);
                (drag.on_drag)(&DragEvent {
                    position: local(position),
                    delta: local(position) - local(position - delta),
                    total: local(position) - local(gesture.start),
                });
            }
            Mode::Scroll(chain) => {
                let distance = chain.scroller.axis.of(delta) * self.scroll_sign(chain);
                if distance != 0.0 {
                    chain.scroll(distance, ScrollSource::User, &mut self.input.stretches);
                }
            }
            Mode::SelectText(input, i) => {
                let local = gesture.path[*i].local.apply(position);
                input.pointer_drag(&mut self.fonts, local);
            }
            Mode::Undecided | Mode::Over => {}
        }
    }

    fn scroll_sign(&self, chain: &Chain) -> f32 {
        chain.scroller.sign(self.get(chain.node).is_some_and(|node| node.rtl))
    }

    fn raw(&self, gesture: &Gesture, i: usize, kind: PointerKind, position: Point) {
        let target = &gesture.path[i];
        if let Some(Mod::Pointer(f)) = self.mod_of(target) {
            f(&PointerEvent {
                kind,
                position: target.local.apply(position),
                size: target.size,
                pointer: gesture.pointer,
                id: gesture.id,
                button: gesture.button,
            });
        }
    }

    fn pointer_up(&mut self, position: Point, id: u64) -> bool {
        self.follow(position, id);
        let Some(at) = self.input.gestures.iter().position(|g| g.id == id) else {
            return false;
        };
        let mut gesture = self.input.gestures.remove(at);
        let velocity = gesture.track.velocity(self.input.time);
        let was_held = gesture.let_go();
        let moved = (position - gesture.start).length() > gesture.slop();
        let meant_nothing = gesture.stops || (moved && gesture.pressed.is_none());
        match &gesture.mode {
            Mode::Undecided if meant_nothing => {}
            Mode::Undecided if was_held => release(gesture.pressed.take(), self.now),
            Mode::Undecided => {
                if gesture.pointer != PointerType::Mouse {
                    self.focus_pressed(&gesture);
                }
                if let Some(mut pressed) = gesture.pressed.take() {
                    let target = &gesture.path[pressed.target];
                    let local = clamp(target.local.apply(gesture.start), target.size);
                    let interaction = pressed.click.interaction;
                    pressed.id.get_or_insert_with(|| interaction.press(local, self.now));
                    let click = pressed.click.clone();
                    release(Some(pressed), self.now);
                    (click.on_click)();
                } else {
                    self.tap(&gesture, position);
                }
            }
            Mode::Raw(i) => self.raw(&gesture, *i, PointerKind::Up, position),
            Mode::Drag(drag, i) => {
                let linear = gesture.path[*i].local.linear();
                drag.end(linear.apply(velocity));
            }
            Mode::Scroll(chain) => {
                let speed = chain.scroller.axis.of(velocity) * self.scroll_sign(chain);
                self.let_go(chain, speed);
            }
            Mode::SelectText(input, _) => {
                if gesture.pointer != PointerType::Mouse {
                    self.input.clicks = (gesture.start, self.now, gesture.taps);
                    input.release();
                } else if !moved && self.input.clicks.2 == 1 {
                    self.click_field(&gesture);
                }
            }
            Mode::Over => {}
        }
        self.settle_stopped(&gesture);
        true
    }

    fn settle_stopped(&mut self, gesture: &Gesture) {
        for target in &gesture.path {
            let Some(Mod::Scroller(scroller)) = self.mod_of(target) else { continue };
            let glides = |glide: &Glide| glide.chain.node == target.node;
            if !scroller.enabled
                || self.input.glides.iter().any(glides)
                || scroller.target.settle(0.0, 0.0).is_none_or(|rest| rest.abs() < 0.5)
            {
                continue;
            }
            let chain = self.chain(target.node, scroller);
            self.let_go(&chain, 0.0);
        }
    }

    fn click_field(&self, gesture: &Gesture) {
        let mut field = None;
        for target in &gesture.path {
            match self.mod_of(target) {
                Some(Mod::TextField) => field = Some(target.node),
                Some(Mod::Click(click)) if click.enabled && field == Some(target.node) => {
                    return (click.on_click)();
                }
                _ => {}
            }
        }
    }

    fn tap(&mut self, gesture: &Gesture, position: Point) {
        for target in &gesture.path {
            let local = target.local.apply(position);
            match self.mod_of(target).cloned() {
                Some(Mod::TextInput(input)) if input.enabled => {
                    self.input.clicks = (gesture.start, self.now, 1);
                    if input.is_label {
                        continue;
                    }
                    input.touch(&mut self.fonts, local, 1);
                    self.click_field(gesture);
                    return;
                }
                Some(Mod::Drag(drag)) if drag.enabled && drag.tap => {
                    drag.start(local);
                    drag.end(Point::ZERO);
                    return;
                }
                Some(Mod::Block) => return,
                _ => {}
            }
        }
    }

    fn cancel(&mut self, mut gesture: Gesture) {
        gesture.let_go();
        match &gesture.mode {
            Mode::Raw(i) => self.raw(&gesture, *i, PointerKind::Cancel, gesture.last),
            Mode::Drag(drag, _) => drag.end(Point::ZERO),
            Mode::Scroll(chain) => self.let_go(chain, 0.0),
            Mode::SelectText(input, _) if gesture.pointer != PointerType::Mouse => input.release(),
            _ => {}
        }
        self.settle_stopped(&gesture);
        release(gesture.pressed, self.now);
    }

    fn chain(&self, container: NodeId, scroller: &Rc<Scroller>) -> Rc<Chain> {
        let axis = scroller.axis;
        let (mut links, mut extent) = (Vec::new(), 0.0);
        let is_own = |m: &Mod| matches!(m, Mod::Scroller(other) if Rc::ptr_eq(other, scroller));
        let mut at = container;
        while let Some(node) = self.get(at) {
            let around = node.mods.iter().position(|m| at == container && is_own(m));
            if at == container {
                extent = axis.main(node.level_size(around.unwrap_or(0)));
            }
            for (i, m) in node.mods[..around.unwrap_or(node.mods.len())].iter().enumerate().rev() {
                match m {
                    Mod::NestedScroll(f) => links.push(Link::Connection(f.clone())),
                    Mod::Scroller(outer) if outer.enabled && outer.axis == axis => {
                        let extent = axis.main(node.level_size(i));
                        links.push(Link::Outer(at, outer.clone(), extent));
                    }
                    _ => {}
                }
            }
            if node.popup.is_some() {
                break;
            }
            at = node.parent;
        }
        Rc::new(Chain { node: container, scroller: scroller.clone(), extent, links })
    }

    pub fn renew_input(&mut self) {
        let mut input = std::mem::take(&mut self.input);
        input.glides.retain_mut(|glide| self.renew_chain(&mut glide.chain));
        if !input.touchpad.as_mut().is_some_and(|pad| self.renew_chain(&mut pad.chain)) {
            input.touchpad = None;
        }
        input.stretches.retain(|node, axis| {
            let is_it = |m: &Mod| matches!(m, Mod::Scroller(scroller) if scroller.axis == axis);
            self.get(node).is_some_and(|node| node.mods.iter().any(is_it))
        });
        for gesture in &mut input.gestures {
            self.renew_gesture(gesture);
        }
        input.hover_handlers.retain_mut(|(node, level, f)| {
            let Some(node) = self.get(*node) else { return false };
            if let Some(Mod::HoverMove(latest)) = node.mods.get(*level) {
                f.clone_from(latest);
            }
            true
        });
        self.input = input;
    }

    fn renew_gesture(&self, gesture: &mut Gesture) {
        let path = &gesture.path;
        let is_there = match &mut gesture.mode {
            Mode::Undecided | Mode::Over => true,
            Mode::Scroll(chain) => self.renew_chain(chain),
            Mode::Raw(i) => self.get(path[*i].node).is_some(),
            Mode::Drag(drag, i) => {
                let latest = self.latest(&path[*i], |m| match m {
                    Mod::Drag(drag) => Some(drag),
                    _ => None,
                });
                let is_there = latest.is_some();
                match latest {
                    Some(latest) => *drag = latest,
                    None => drag.let_go(),
                }
                is_there
            }
            Mode::SelectText(input, i) => {
                let latest = self.latest(&path[*i], |m| match m {
                    Mod::TextInput(input) => Some(input),
                    _ => None,
                });
                latest.map(|latest| *input = latest).is_some()
            }
        };
        if !is_there {
            gesture.mode = Mode::Over;
        }
        let Some(pressed) = &mut gesture.pressed else { return };
        let target = &path[pressed.target];
        let latest = self.latest(target, |m| match m {
            Mod::Click(click) if click.enabled => Some(click),
            _ => None,
        });
        let drag = || {
            let latest = self.latest(target, |m| match m {
                Mod::Drag(drag) if drag.enabled && drag.tap => Some(drag),
                _ => None,
            });
            latest?.tap(target.local.apply(gesture.start))
        };
        match latest.or_else(drag) {
            Some(latest) if latest.interaction == pressed.click.interaction => {
                pressed.click = latest;
            }
            _ => release(gesture.pressed.take(), self.now),
        }
    }

    fn latest<T>(&self, target: &Target, kind: impl Fn(&Mod) -> Option<&Rc<T>>) -> Option<Rc<T>> {
        let mods = &self.get(target.node)?.mods;
        let same = mods.get(target.level).and_then(&kind);
        same.or_else(|| mods.iter().find_map(&kind)).cloned()
    }

    fn renew_chain(&self, chain: &mut Rc<Chain>) -> bool {
        let axis = chain.scroller.axis;
        let latest = self.get(chain.node).and_then(|node| {
            node.mods.iter().find_map(|m| match m {
                Mod::Scroller(scroller) if scroller.axis == axis => Some(scroller),
                _ => None,
            })
        });
        latest.map(|scroller| *chain = self.chain(chain.node, scroller)).is_some()
    }

    fn wheel(&mut self, position: Point, delta: Point, precise: bool) -> bool {
        let path = self.hit_path(position, PointerType::Mouse);
        let axis = if delta.x.abs() > delta.y.abs() { Axis::Horizontal } else { Axis::Vertical };
        for (i, target) in path.iter().enumerate() {
            let Some(Mod::Scroller(scroller)) = self.mod_of(target) else { continue };
            let only_way = delta.x == 0.0
                && !path[i + 1..]
                    .iter()
                    .any(|t| matches!(self.mod_of(t), Some(Mod::Scroller(s)) if s.axis == axis));
            if !scroller.enabled || (scroller.axis != axis && !only_way) {
                continue;
            }
            let chain = self.chain(target.node, scroller);
            let turned = scroller.axis != axis;
            let rtl = self.node(target.node).rtl;
            let sign = if turned { -scroller.forward() } else { scroller.sign(rtl) };
            let distance = axis.of(delta) * sign;
            let glides = &mut self.input.glides;
            let same = |g: &Glide| g.chain.node == target.node;
            if precise {
                glides.retain(|g| !same(g));
                chain.scroll(distance, ScrollSource::Wheel, &mut self.input.stretches);
                let pad = self.input.touchpad.take().filter(|pad| pad.chain.node == target.node);
                let new = Touchpad { chain, at: 0.0, track: Track::default() };
                let mut pad = pad.unwrap_or(new);
                pad.at += distance;
                pad.track.add(self.input.time, Point::new(pad.at, 0.0));
                self.input.touchpad = Some(pad);
                return true;
            }
            glides.retain(|g| !same(g) || g.source == ScrollSource::Wheel);
            if chain.scroller.notch(distance) {
                return true;
            }
            match glides.iter().find(|g| same(g)) {
                Some(glide) => glide.push(distance),
                None => {
                    let glide = Glide::wheel(chain);
                    glide.push(distance);
                    glides.push(glide);
                }
            }
            return true;
        }
        false
    }

    pub fn advance_glides(&mut self) {
        let mut glides = std::mem::take(&mut self.input.glides);
        glides.retain_mut(|glide| glide.advance(&mut self.input.stretches));
        glides.append(&mut self.input.glides);
        self.input.glides = glides;
        self.input.stretches.advance();
        if std::mem::take(&mut self.input.stretches.is_new) {
            let nodes: Vec<_> = self.input.stretches.nodes().collect();
            nodes.into_iter().for_each(|node| self.forget_drawing(node));
            self.needs_draw = true;
        }
    }

    fn let_go(&mut self, chain: &Rc<Chain>, velocity: f32) {
        self.input.glides.extend(chain.release(velocity, &mut self.input.stretches));
    }

    pub fn has_glides(&self) -> bool {
        !self.input.glides.is_empty() || self.input.stretches.is_new
    }

    fn dismiss_outside(&self, position: Point, pointer: PointerType) -> bool {
        for (id, popup) in self.active_popups().rev() {
            if self.window_rect(id).contains(position) {
                return false;
            }
            let anchor = self.layout_ancestor(self.node(id).parent);
            let is_on_anchor = || self.hit_path(position, pointer).iter().any(|t| t.node == anchor);
            let spared = popup.spares_anchor && is_on_anchor();
            if let Some(on_dismiss) = popup.on_dismiss.as_ref().filter(|_| !spared) {
                on_dismiss();
            }
            if popup.modal {
                return true;
            }
        }
        false
    }

    fn focused(&self) -> Option<(NodeId, Focusable)> {
        let focus = self.input.focus?;
        let node = self.get(focus.node)?;
        let (_, kind) =
            node.mods.iter().filter_map(focusable).find(|f| f.0 == focus.interaction)?;
        self.is_in_play(focus.node).then_some((focus.node, kind))
    }

    fn is_in_play(&self, mut at: NodeId) -> bool {
        while at != NodeId::NONE {
            let node = self.node(at);
            if !node.is_group() && !node.is_laid_out() || node.is_inert() {
                return false;
            }
            if node.popup.is_some() {
                return self.active_popups().any(|(id, _)| id == at);
            }
            at = node.parent;
        }
        true
    }

    pub fn text_input(&self) -> Option<(NodeId, Rc<TextInput>)> {
        match self.focused()? {
            (node, Focusable::Text(input)) => Some((node, input)),
            _ => None,
        }
    }

    pub fn focused_interaction(&self) -> Option<Interaction> {
        self.input.focus.map(|focus| focus.interaction)
    }

    fn set_focus(&mut self, focus: Option<Focus>) {
        if let Some((_, input)) = self.text_input().filter(|_| self.input.focus != focus) {
            input.lose_focus();
        }
        let old = std::mem::replace(&mut self.input.focus, focus);
        if old != focus {
            self.release_key();
            if let Some(old) = old {
                old.interaction.change(|f| (f.focused, f.focus_visible) = (false, false));
            }
            if let Some(new) = focus {
                new.interaction.change(|f| f.focused = true);
            }
            if let Some((_, input)) = self.text_input() {
                input.follow_caret();
            }
        }
        self.show_focus(self.input.keyboard);
    }

    fn release_key(&mut self) {
        if let Some((pressed, id)) = self.input.key_press.take() {
            pressed.interaction.release(id, self.now);
        }
    }

    fn show_focus(&mut self, visible: bool) {
        let mut around = Vec::new();
        if let Some(focus) = self.input.focus {
            focus.interaction.change(|f| f.focus_visible = visible);
            let mut at = focus.node;
            while visible && let Some(node) = self.get(at) {
                around.extend(node.mods.iter().filter_map(|m| match m {
                    Mod::FocusWithin(focused) => Some(*focused),
                    _ => None,
                }));
                at = node.parent;
            }
        }
        for old in &self.input.focus_within {
            if !around.contains(old) {
                old.set(false);
            }
        }
        around.iter().for_each(|focused| focused.set(true));
        self.input.focus_within = around;
    }

    fn focus_on(&mut self, interaction: Interaction) {
        let found = self.focusables().into_iter().find(|f| f.interaction == interaction);
        let entry = found.is_none().then(|| self.focus_entry(self.root, interaction)).flatten();
        let Some(entry) = entry else { return self.set_focus(found) };
        let mut inside = Vec::new();
        self.collect_stops(entry, &mut inside);
        let is_there = self.input.focus.is_some_and(|focus| inside.contains(&focus));
        if let Some(&first) = inside.first().filter(|_| !is_there) {
            self.set_focus(Some(first));
        }
    }

    fn focus_entry(&self, id: NodeId, entry: Interaction) -> Option<NodeId> {
        let node = self.node(id);
        if !node.is_laid_out() || node.is_inert() {
            return None;
        }
        let is_entry = |m: &Mod| matches!(m, Mod::FocusEntry(other) if *other == entry);
        if node.mods.iter().any(is_entry) {
            return Some(id);
        }
        node.flat.iter().find_map(|&child| self.focus_entry(child, entry))
    }

    fn follow_popups(&mut self) {
        let mut i = 0;
        while let Some(&(popup, before)) = self.input.outer_focus.get(i) {
            if self.is_modal(popup) {
                i += 1;
                continue;
            }
            self.input.outer_focus.remove(i);
            match self.input.outer_focus.get_mut(i) {
                Some(above) => above.1 = before,
                None => self.set_focus(before),
            }
        }
        for popup in self.popups.clone() {
            let known = self.input.outer_focus.iter().any(|(known, _)| *known == popup);
            if known || !self.is_modal(popup) {
                continue;
            }
            let before = self.input.focus;
            self.input.outer_focus.push((popup, before));
            let mut inside = Vec::new();
            self.collect_stops(popup, &mut inside);
            if !before.is_some_and(|focus| inside.contains(&focus)) {
                let first = inside.first().copied().filter(|_| self.input.keyboard);
                self.set_focus(first);
            }
        }
    }

    pub fn take_requests(&mut self) {
        self.follow_popups();
        self.drop_lost_focus();
        let requests = REQUESTS.with(|requests| std::mem::take(&mut *requests.borrow_mut()));
        for request in requests {
            match request {
                Request::Focus(interaction) => {
                    self.focus_on(interaction);
                    if let Some(focus) = self.input.focus {
                        self.reveal(focus.node);
                    }
                }
                Request::MoveFocus(to) => {
                    self.move_focus(to);
                }
                Request::ClearFocus => self.set_focus(None),
                Request::Edit(input, command) if input.is_alive() => {
                    input.run(&mut self.fonts, command);
                }
                Request::Edit(..) => {}
            }
        }
        self.drop_lost_focus();
    }

    fn drop_lost_focus(&mut self) {
        if self.input.focus.is_some() && self.focused().is_none() {
            self.set_focus(None);
        }
    }

    pub fn has_requests(&self) -> bool {
        REQUESTS.with(|requests| !requests.borrow().is_empty())
    }

    fn is_modal(&self, id: NodeId) -> bool {
        self.active_popups().any(|(other, popup)| other == id && popup.modal)
    }

    fn modal_popup(&self) -> Option<NodeId> {
        self.active_popups().rev().find(|(_, popup)| popup.modal).map(|(id, _)| id)
    }

    fn collect_focusables(&self, id: NodeId, out: &mut Vec<Focus>) {
        let node = self.node(id);
        if !node.is_laid_out() || node.is_inert() {
            return;
        }
        if let Some((interaction, _)) = node.mods.iter().find_map(focusable) {
            out.push(Focus { node: id, interaction });
        }
        node.flat.iter().for_each(|&child| self.collect_focusables(child, out));
    }

    fn collect_stops(&self, id: NodeId, out: &mut Vec<Focus>) {
        self.collect_focusables(id, out);
        out.retain(|focus| !self.is_label(focus.node));
    }

    fn is_label(&self, id: NodeId) -> bool {
        self.node(id).mods.iter().any(|m| matches!(m, Mod::TextInput(input) if input.is_label))
    }

    fn focusables(&self) -> Vec<Focus> {
        let mut out = Vec::new();
        match self.modal_popup() {
            Some(popup) => self.collect_focusables(popup, &mut out),
            None => {
                self.collect_focusables(self.root, &mut out);
                for (popup, _) in self.active_popups() {
                    self.collect_focusables(popup, &mut out);
                }
            }
        }
        out
    }

    fn key(&mut self, event: &KeyEvent) -> bool {
        let focused = self.focused();
        if event.pressed {
            self.input.keyboard = true;
        }
        if let Some((_, Focusable::Text(input))) = &focused
            && event.pressed
            && input.key(&mut self.fonts, event)
        {
            return true;
        }
        let modal = self.modal_popup();
        let mut at = match (&focused, modal) {
            (Some((node, _)), _) => *node,
            (None, Some(popup)) => self.node(popup).flat.first().copied().unwrap_or(popup),
            (None, None) => self.root,
        };
        while at != NodeId::NONE && Some(at) != modal {
            let node = self.node(at);
            let (mods, parent) = (node.mods.clone(), node.parent);
            for m in mods.iter().rev() {
                if let Mod::Key(f) = m
                    && f(event)
                {
                    return true;
                }
            }
            at = parent;
        }

        if let Some((_, Focusable::Click(click))) = &focused
            && matches!(event.key, Key::Enter | Key::Space)
        {
            self.key_click(click.clone(), event);
            return true;
        }
        if !event.pressed {
            return false;
        }
        match event.key {
            Key::Tab if event.modifiers.shift => self.move_focus(FocusMove::Previous),
            Key::Tab => self.move_focus(FocusMove::Next),
            Key::Escape => self.back(BackEvent::Commit),
            Key::Left | Key::Right | Key::Up | Key::Down
                if focused.as_ref().is_some_and(|(id, _)| !self.is_label(*id)) =>
            {
                self.move_focus_towards(event.key)
            }
            Key::PageUp | Key::PageDown | Key::Up | Key::Down | Key::Home | Key::End => {
                self.scroll_by_key(event.key)
            }
            _ => false,
        }
    }

    fn key_click(&mut self, click: Rc<Click>, event: &KeyEvent) {
        if event.pressed {
            if self.input.key_press.is_none() {
                self.show_focus(true);
                let focus = self.input.focus.expect("checked by the caller");
                let node = self.node(focus.node);
                let level = node
                    .mods
                    .iter()
                    .position(|m| matches!(m, Mod::Click(c) if c.interaction == click.interaction));
                let center = node.level_size(level.unwrap_or(0)).center();
                let id = click.interaction.press(center, self.now);
                self.input.key_press = Some((click, id));
            }
        } else if let Some((pressed, id)) = self.input.key_press.take() {
            pressed.interaction.release(id, self.now);
            if pressed.interaction == click.interaction {
                (click.on_click)();
            }
        }
    }

    fn stops(&self) -> Vec<Focus> {
        let mut stops = self.focusables();
        stops.retain(|focus| !self.is_label(focus.node) || self.input.focus == Some(*focus));
        stops
    }

    fn tab_stops(&self) -> Vec<Focus> {
        let mut stops: Vec<(Focus, Option<NodeId>, u8)> = Vec::new();
        for focus in self.stops() {
            let group = self.focus_group(focus.node);
            let selected = |m: &Mod| matches!(m, Mod::Semantics(s) if untracked(|| s.get()).selected == Some(true));
            let rank = if Some(focus) == self.input.focus {
                4
            } else if group.is_some() {
                let selected = self.node(focus.node).mods.iter().any(selected);
                2 * self.is_in_view(focus.node) as u8 + selected as u8
            } else {
                0
            };
            match stops.last_mut() {
                Some(stop) if group.is_some() && stop.1 == group => {
                    if rank > stop.2 {
                        *stop = (focus, group, rank);
                    }
                }
                _ => stops.push((focus, group, rank)),
            }
        }
        stops.into_iter().map(|(focus, ..)| focus).collect()
    }

    fn focus_group(&self, mut at: NodeId) -> Option<NodeId> {
        while at != NodeId::NONE {
            let node = self.node(at);
            if node.mods.iter().any(|m| matches!(m, Mod::FocusGroup)) {
                return Some(at);
            }
            at = node.parent;
        }
        None
    }

    fn move_focus(&mut self, to: FocusMove) -> bool {
        let all = match to {
            FocusMove::Next | FocusMove::Previous => self.tab_stops(),
            _ => self.stops(),
        };
        if all.is_empty() {
            return false;
        }
        let last = all.len() - 1;
        let next = match (to, all.iter().position(|f| Some(*f) == self.input.focus)) {
            (FocusMove::Next, Some(at)) if at < last => at + 1,
            (FocusMove::Previous, Some(at)) if at > 0 => at - 1,
            (FocusMove::Next | FocusMove::First, _) => 0,
            (FocusMove::Previous | FocusMove::Last, _) => last,
            (FocusMove::Letter(letter), at) => {
                let elements = self.elements();
                let matches = |focus: &Focus| {
                    let element =
                        elements.iter().find(|e| e.interaction == Some(focus.interaction));
                    let first = element.and_then(|e| e.label().chars().next());
                    first.is_some_and(|c| c.to_lowercase().eq(letter.to_lowercase()))
                };
                let after = at.map_or(0, |at| at + 1);
                let Some(found) = (after..=last).chain(0..after).find(|&i| matches(&all[i])) else {
                    return false;
                };
                found
            }
        };
        self.focus_and_reveal(all[next]);
        true
    }

    fn move_focus_towards(&mut self, key: Key) -> bool {
        let Some(focus) = self.input.focus else { return false };
        let bounds = |focus: &Focus| {
            let is_text = self.text_input_in(focus.node).is_some();
            self.window_rect(if is_text { self.text_field_of(focus.node) } else { focus.node })
        };
        let from = bounds(&focus);
        let beside = |to: Rect| (to.y0 - from.y1).max(from.y0 - to.y1);
        let above = |to: Rect| (to.x0 - from.x1).max(from.x0 - to.x1);
        let score = |to: &Focus| {
            let to = bounds(to);
            let shift = from.center() - to.center();
            let (gap, aside, shift) = match key {
                Key::Left => (from.x0 - to.x1, beside(to), shift.y),
                Key::Right => (to.x0 - from.x1, beside(to), shift.y),
                Key::Up => (from.y0 - to.y1, above(to), shift.x),
                _ => (to.y0 - from.y1, above(to), shift.x),
            };
            (gap >= -1.0).then_some((gap.max(0.0) + aside.max(0.0) * 2.0, shift.abs()))
        };
        let all = self.stops();
        let candidates = all.iter().filter(|f| **f != focus);
        let best = candidates
            .filter_map(|f| Some((score(f)?, *f)))
            .min_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let Some((_, next)) = best else { return false };
        self.focus_and_reveal(next);
        true
    }

    fn focus_and_reveal(&mut self, focus: Focus) {
        self.input.keyboard = true;
        self.set_focus(Some(focus));
        self.reveal(focus.node);
    }

    pub fn follow_caret(&mut self) {
        let squeezed = std::mem::take(&mut self.input.squeezed);
        let Some((id, input)) = self.text_input() else { return };
        if squeezed {
            input.follow_caret();
        }
        let Some(caret) = input.catch_up_with_caret() else { return };
        let field = self.window_rect(self.text_field_of(id));
        let [_, top, _, bottom] = self.covered.peek();
        if squeezed && field.height() < (self.window.peek().height - top - bottom) * 0.8 {
            self.reveal_rect(id, field);
        } else {
            let to_window = self.to_window(id, self.node(id).mods.len());
            self.reveal_rect(id, to_window.map_rect(&caret));
        }
    }

    fn text_field_of(&self, id: NodeId) -> NodeId {
        let is_field = |id: NodeId| self.node(id).mods.iter().any(|m| matches!(m, Mod::TextField));
        let mut at = id;
        while at != NodeId::NONE {
            if is_field(at) {
                return at;
            }
            at = self.layout_parent(at);
        }
        id
    }

    pub fn reveal(&mut self, id: NodeId) {
        let id = self.text_field_of(id);
        self.reveal_rect(id, self.window_rect(id));
    }

    fn reveal_rect(&mut self, id: NodeId, rect: Rect) {
        const MARGIN: f32 = 16.0;
        self.each_scroller(id, rect, |scroller, rtl, [from, to], size| {
            let past = if from < MARGIN {
                from - MARGIN
            } else if to > size - MARGIN {
                (to - size + MARGIN).min(from - MARGIN)
            } else {
                return;
            };
            scroller.target.glide_by(-past * scroller.sign(rtl));
        });
    }

    fn is_in_view(&self, id: NodeId) -> bool {
        let mut in_view = true;
        let rect = self.window_rect(id);
        self.each_scroller(id, rect, |_, _, [from, to], size| {
            in_view &= from < size && to > 0.0;
        });
        in_view
    }

    fn each_scroller(
        &self,
        id: NodeId,
        place: Rect,
        mut f: impl FnMut(&Scroller, bool, [f32; 2], f32),
    ) {
        let mut at = self.layout_parent(id);
        while at != NodeId::NONE {
            let node = self.node(at);
            for (i, m) in node.mods.iter().enumerate() {
                let Mod::Scroller(scroller) = m else { continue };
                let Some(local) = self.to_window(at, i).inverse() else { continue };
                let rect = local.map_rect(&place);
                let span = match scroller.axis {
                    Axis::Horizontal => [rect.x0, rect.x1],
                    Axis::Vertical => [rect.y0, rect.y1],
                };
                f(scroller, node.rtl, span, scroller.axis.main(node.level_size(i)));
            }
            at = self.layout_parent(at);
        }
    }

    fn scroll_by_key(&mut self, key: Key) -> bool {
        let window = self.window.peek();
        let page = window.height * 0.8;
        let (delta, jumps) = match key {
            Key::PageDown => (-page, false),
            Key::PageUp => (page, false),
            Key::Down => (-48.0, false),
            Key::Up => (48.0, false),
            Key::Home => (1e9, true),
            _ => (-1e9, true),
        };
        let at = self.input.mouse.unwrap_or(window.center());
        let is_used = self.wheel(at, Point::new(0.0, delta), jumps);
        if let Some(pad) = self.input.touchpad.take_if(|_| jumps) {
            self.let_go(&pad.chain, 0.0);
        }
        is_used
    }
}

fn clamp(p: Point, size: Size) -> Point {
    Point::new(p.x.min(size.width).max(0.0), p.y.min(size.height).max(0.0))
}

fn release(pressed: Option<Pressed>, now: f64) {
    if let Some(Pressed { click, id: Some(id), .. }) = pressed {
        click.interaction.release(id, now);
    }
}
