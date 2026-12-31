use std::cell::{Cell, RefCell};
use std::rc::Rc;

use material3_render::{Color, Point, Radii, Rect, Size};

use crate::preferences::Preferences;
use crate::state::{State, Val, untracked};

/// The course of a [`Motion::Tween`] over its duration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Easing {
    /// The same speed from the beginning to the end.
    #[default]
    Linear,
    /// A Bézier curve from `(0, 0)` to `(1, 1)` with the control points `(x1, y1)` and `(x2, y2)`.
    Cubic([f32; 4]),
}

impl Easing {
    /// Speeds up quickly and slows down gently, for things that move within the screen.
    pub const FAST_OUT_SLOW_IN: Self = Self::Cubic([0.4, 0.0, 0.2, 1.0]);
    /// Begins at full speed and slows down, for things that enter the screen.
    pub const LINEAR_OUT_SLOW_IN: Self = Self::Cubic([0.0, 0.0, 0.2, 1.0]);
    /// Speeds up and ends at full speed, for things that leave the screen.
    pub const FAST_OUT_LINEAR_IN: Self = Self::Cubic([0.4, 0.0, 1.0, 1.0]);

    /// Returns the progress at the part `x` of the duration. Values outside of `0.0..=1.0` are
    /// limited to it.
    pub fn apply(self, x: f32) -> f32 {
        let Self::Cubic([x1, y1, x2, y2]) = self else { return x };
        if x <= 0.0 || x >= 1.0 {
            return x.clamp(0.0, 1.0);
        }
        let bezier = |a: f32, b: f32, t: f32| {
            let s = 1.0 - t;
            3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t
        };
        let (mut low, mut high, mut t) = (0.0, 1.0, x);
        for _ in 0..16 {
            let error = bezier(x1, x2, t) - x;
            if error.abs() < 1e-6 {
                break;
            }
            if error > 0.0 {
                high = t;
            } else {
                low = t;
            }
            let s = 1.0 - t;
            let slope = 3.0 * s * s * x1 + 6.0 * s * t * (x2 - x1) + 3.0 * t * t * (1.0 - x2);
            let next = t - error / slope;
            t = if slope > 1e-6 && next > low && next < high { next } else { (low + high) * 0.5 };
        }
        bezier(y1, y2, t)
    }
}

pub(crate) const SLOWING: Easing = Easing::Cubic([0.175, 0.5, 0.35, 1.0]);

pub(crate) fn slowing_time(velocity: f32, distance: f32) -> f32 {
    distance / (0.35 * velocity)
}

/// Returns how far in dp scrolling content moves on if it is released with a velocity in dp per
/// second.
#[doc(alias = "splineBasedDecay")]
pub fn momentum(velocity: f32) -> f32 {
    const RESISTANCE: f32 = 0.015 * 9.80665 * 39.37 * 160.0 * 0.84;
    let rate = 0.78f32.ln() / 0.9f32.ln();
    let start = 0.35 * velocity;
    start * (start.abs() / RESISTANCE).powf(1.0 / (rate - 1.0))
}

/// The way in which a value moves to its target.
///
/// Durations are multiplied by [`Preferences::motion`], which is how the settings of the system
/// slow down or turn off animations.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_wide = ui.remember(|| false);
/// let bouncy = Motion::spring(0.6, 400.0);
/// let width = ui.animate(if is_wide.get() { 240.0 } else { 120.0 }, bouncy);
/// let size = Val::new(move || Size::new(width.get(), 48.0));
/// ui.space(Modifier::new().size_of(size).background(Color::rgb(0x6750a4), 16.0));
/// # }
/// ```
#[doc(alias = "AnimationSpec")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// A spring, which takes over the current velocity when the target changes on the way.
    ///
    /// With a `damping` of `1.0` the value does not overshoot, and with less it swings. A higher
    /// `stiffness` is faster. `delay` is in seconds.
    Spring {
        /// The damping. With `1.0` or more, the value does not overshoot.
        damping: f32,
        /// The stiffness. A higher one is faster.
        stiffness: f32,
        /// The time before the start, in seconds.
        delay: f32,
    },
    /// A fixed `duration` in seconds with an [`Easing`], after a `delay` in seconds.
    Tween {
        /// The time from the start to the target, in seconds.
        duration: f32,
        /// The time before the start, in seconds.
        delay: f32,
        /// The course over the duration.
        easing: Easing,
    },
    /// The target is reached at once.
    Snap,
}

impl Motion {
    /// A quick spring that does not overshoot.
    pub const DEFAULT: Self = Self::spring(1.0, 1500.0);

    /// Creates a spring without a delay.
    pub const fn spring(damping: f32, stiffness: f32) -> Self {
        Self::Spring { damping, stiffness, delay: 0.0 }
    }

    /// Creates a motion with a fixed duration in seconds and without a delay.
    pub const fn tween(duration: f32, easing: Easing) -> Self {
        Self::Tween { duration, delay: 0.0, easing }
    }

    /// Sets the delay in seconds. [`Snap`](Self::Snap) stays without one.
    pub const fn delayed(self, delay: f32) -> Self {
        match self {
            Self::Tween { duration, easing, .. } => Self::Tween { duration, delay, easing },
            Self::Spring { damping, stiffness, .. } => Self::Spring { damping, stiffness, delay },
            Self::Snap => Self::Snap,
        }
    }

    /// Returns where a value is `t` seconds after its start.
    ///
    /// It moves from `from` to `to`. A spring begins with `velocity` and is finished when it stays
    /// within `threshold` of the target.
    pub fn sample(self, t: f64, from: f32, to: f32, velocity: f32, threshold: f32) -> Sample {
        let done = Sample { value: to, velocity: 0.0, finished: true };
        match self {
            Self::Snap => done,
            Self::Tween { duration, delay, easing } => {
                let t = t as f32 - delay;
                if t >= duration {
                    return done;
                }
                let at = |t: f32| from + (to - from) * easing.apply((t / duration).max(0.0));
                let velocity = (at(t) - at(t - 0.001)) / 0.001;
                Sample { value: at(t), velocity, finished: false }
            }
            Self::Spring { delay, .. } if t < delay as f64 => {
                Sample { value: from, velocity, finished: false }
            }
            Self::Spring { damping, stiffness, delay } => {
                let (damping, stiffness) = (damping as f64, stiffness as f64);
                spring(damping, stiffness, t - delay as f64, from, to, velocity, threshold)
            }
        }
    }
}

/// The state of a [`Motion`] at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// The value.
    pub value: f32,
    /// The change of the value per second.
    pub velocity: f32,
    /// Whether the target is reached.
    pub finished: bool,
}

fn spring(
    damping: f64,
    stiffness: f64,
    t: f64,
    from: f32,
    to: f32,
    velocity: f32,
    threshold: f32,
) -> Sample {
    let x0 = from as f64 - to as f64;
    let v0 = velocity as f64;
    let w = stiffness.sqrt();
    let (x, v, envelope);
    if damping > 1.0 {
        let s = w * (damping * damping - 1.0).sqrt();
        let (r1, r2) = (-damping * w + s, -damping * w - s);
        let b = (r1 * x0 - v0) / (r1 - r2);
        let a = x0 - b;
        let (ea, eb) = ((r1 * t).exp(), (r2 * t).exp());
        x = a * ea + b * eb;
        v = a * r1 * ea + b * r2 * eb;
        envelope = (a * ea).abs() + (b * eb).abs();
    } else if damping == 1.0 {
        let b = v0 + w * x0;
        let e = (-w * t).exp();
        x = (x0 + b * t) * e;
        v = (b - w * (x0 + b * t)) * e;
        envelope = x.abs().max((b / w).abs() * e);
    } else {
        let d = w * (1.0 - damping * damping).sqrt();
        let b = (damping * w * x0 + v0) / d;
        let e = (-damping * w * t).exp();
        let (sin, cos) = (d * t).sin_cos();
        x = e * (x0 * cos + b * sin);
        v = -damping * w * x + e * d * (b * cos - x0 * sin);
        envelope = x0.hypot(b) * e;
    }
    if envelope <= threshold as f64 {
        return Sample { value: to, velocity: 0.0, finished: true };
    }
    Sample { value: (x + to as f64) as f32, velocity: v as f32, finished: false }
}

/// A type whose values can be animated, by converting them to numbers and back.
pub trait Animate: Clone + PartialEq + 'static {
    /// The distance from the target at which a spring counts as finished.
    const THRESHOLD: f32;
    /// Converts the value to numbers that are animated separately. Unused ones are `0.0`.
    fn to_lanes(&self) -> Lanes;
    /// Converts the numbers back to a value.
    fn from_lanes(lanes: Lanes) -> Self;
}

const LANES: usize = 8;
/// The numbers that make up an animated value, see [`Animate`].
pub type Lanes = [f32; LANES];

fn lanes<const N: usize>(values: [f32; N]) -> Lanes {
    let mut out = [0.0; LANES];
    out[..N].copy_from_slice(&values);
    out
}

impl Animate for f32 {
    const THRESHOLD: f32 = 0.001;
    fn to_lanes(&self) -> Lanes {
        lanes([*self])
    }
    fn from_lanes(l: Lanes) -> Self {
        l[0]
    }
}

impl Animate for Point {
    const THRESHOLD: f32 = 0.1;
    fn to_lanes(&self) -> Lanes {
        lanes([self.x, self.y])
    }
    fn from_lanes(l: Lanes) -> Self {
        Self::new(l[0], l[1])
    }
}

impl Animate for Size {
    const THRESHOLD: f32 = 0.1;
    fn to_lanes(&self) -> Lanes {
        lanes([self.width, self.height])
    }
    fn from_lanes(l: Lanes) -> Self {
        Self::new(l[0], l[1])
    }
}

impl Animate for Rect {
    const THRESHOLD: f32 = 0.1;
    fn to_lanes(&self) -> Lanes {
        lanes([self.x0, self.y0, self.x1, self.y1])
    }
    fn from_lanes(l: Lanes) -> Self {
        Self::new(l[0], l[1], l[2], l[3])
    }
}

impl Animate for Color {
    const THRESHOLD: f32 = 0.002;
    fn to_lanes(&self) -> Lanes {
        lanes(self.to_oklab())
    }
    fn from_lanes(l: Lanes) -> Self {
        Self::from_oklab([l[0], l[1], l[2], l[3]])
    }
}

/// The radii of the corners of a rectangle.
///
/// The order is top start, top end, bottom end, bottom start. In right-to-left layouts, the start
/// is on the right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corners {
    /// The fixed part of the radii, in dp.
    pub dp: [f32; 4],
    /// The part of the largest possible radius that is added, in `0.0..=1.0`. With `1.0` the corner
    /// is fully round.
    pub full: [f32; 4],
}

impl Corners {
    /// Sharp corners.
    pub const NONE: Self = Self::all(0.0);
    /// Fully round corners, which turn a square into a circle.
    pub const FULL: Self = Self { dp: [0.0; 4], full: [1.0; 4] };

    /// Creates four corners with the same radius in dp.
    pub const fn all(radius: f32) -> Self {
        Self { dp: [radius; 4], full: [0.0; 4] }
    }

    /// Creates corners from four radii in dp. [`f32::INFINITY`] makes a corner fully round.
    pub const fn new(radii: [f32; 4]) -> Self {
        let mut corners = Self::NONE;
        let mut i = 0;
        while i < 4 {
            if radii[i] == f32::INFINITY {
                corners.full[i] = 1.0;
            } else {
                corners.dp[i] = radii[i];
            }
            i += 1;
        }
        corners
    }

    /// Combines the upper corners of `top` with the lower corners of `bottom`.
    pub fn ends(top: Self, bottom: Self) -> Self {
        let mix = |a: [f32; 4], b: [f32; 4]| [a[0], a[1], b[2], b[3]];
        Self { dp: mix(top.dp, bottom.dp), full: mix(top.full, bottom.full) }
    }

    /// Combines the start corners of `start` with the end corners of `end`.
    pub fn sides(start: Self, end: Self) -> Self {
        let mix = |a: [f32; 4], b: [f32; 4]| [a[0], b[1], b[2], a[3]];
        Self { dp: mix(start.dp, end.dp), full: mix(start.full, end.full) }
    }

    /// Returns the corners between these at `t = 0.0` and `other` at `t = 1.0`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let mix = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        Self { dp: mix(self.dp, other.dp), full: mix(self.full, other.full) }
    }

    /// Returns the radii in dp for a rectangle of the given size.
    ///
    /// A radius is at most half of the shorter side.
    pub fn resolve(&self, size: Size, rtl: bool) -> Radii {
        let half = size.min_side() * 0.5;
        let radii = std::array::from_fn(|i| (self.dp[i] + self.full[i] * half).min(half).max(0.0));
        if rtl { Radii(radii).mirrored() } else { Radii(radii) }
    }
}

impl From<f32> for Corners {
    fn from(radius: f32) -> Self {
        Self::all(radius)
    }
}

impl Animate for Corners {
    const THRESHOLD: f32 = 0.01;
    fn to_lanes(&self) -> Lanes {
        let ([a, b, c, d], [e, f, g, h]) = (self.dp, self.full);
        [a, b, c, d, e, f, g, h]
    }
    fn from_lanes([a, b, c, d, e, f, g, h]: Lanes) -> Self {
        Self { dp: [a, b, c, d], full: [e, f, g, h] }
    }
}

enum Drive {
    Motion(Motion),
    Landing(Motion),
    Decay,
}

struct Running {
    drive: Drive,
    from: Lanes,
    to: Lanes,
    velocity: Lanes,
    start: Option<f64>,
    on_end: Option<Box<dyn FnOnce()>>,
}

struct Track {
    bounds: Cell<(f32, f32)>,
    lanes: Cell<Lanes>,
    velocity: Cell<Lanes>,
    running: RefCell<Option<Running>>,
    is_scrolling: bool,
    threshold: f32,
    publish: Box<dyn Fn(Lanes)>,
}

thread_local! {
    static ACTIVE: RefCell<Vec<Rc<Track>>> = const { RefCell::new(Vec::new()) };
    static FRAME: Cell<(f64, f64)> = const { Cell::new((0.0, 0.0)) };
}

pub(crate) fn tick(now: f64) -> bool {
    let previous = FRAME.replace((now, FRAME.get().0)).0;
    let preferred = f64::from(untracked(Preferences::current).motion).max(0.0);
    let tracks = ACTIVE.with(|active| std::mem::take(&mut *active.borrow_mut()));
    let mut ended = Vec::new();
    let mut still = Vec::new();
    for track in tracks {
        let finished = {
            let mut running = track.running.borrow_mut();
            let Some(run) = running.as_mut() else { continue };
            let start = *run.start.get_or_insert(now - (now - previous).clamp(0.0, 1.0 / 60.0));
            let pace = if track.is_scrolling { 1.0 } else { preferred };
            let is_instant = pace == 0.0;
            let t = (now - start).max(0.0) / if is_instant { 1.0 } else { pace };
            let mut finished = true;
            let (mut values, mut velocities) = ([0.0; LANES], [0.0; LANES]);
            for i in 0..LANES {
                let sample = match run.drive {
                    Drive::Motion(_) | Drive::Landing(_) if is_instant => {
                        Sample { value: run.to[i], velocity: 0.0, finished: true }
                    }
                    Drive::Motion(motion) => {
                        motion.sample(t, run.from[i], run.to[i], run.velocity[i], track.threshold)
                    }
                    Drive::Landing(motion) => {
                        let (from, to) = (run.from[i], run.to[i]);
                        let next = motion.sample(t, from, to, run.velocity[i], track.threshold);
                        if (next.value - to) * (from - to) <= 0.0 {
                            Sample { value: to, velocity: 0.0, finished: true }
                        } else {
                            next
                        }
                    }
                    Drive::Decay => {
                        let (from, way) = (run.from[i], momentum(run.velocity[i]));
                        let time = slowing_time(run.velocity[i], way).max(0.0);
                        let free = Motion::tween(time, SLOWING);
                        let free = free.sample(t, from, from + way, 0.0, 0.0);
                        let (min, max) = track.bounds.get();
                        let value = free.value.max(min).min(max);
                        Sample { value, finished: free.finished || value != free.value, ..free }
                    }
                };
                (values[i], velocities[i]) = (sample.value, sample.velocity);
                finished &= sample.finished;
            }
            track.lanes.set(values);
            track.velocity.set(velocities);
            finished
        };
        (track.publish)(track.lanes.get());
        if finished {
            ended.extend(track.running.take().and_then(|run| run.on_end));
        } else {
            still.push(track);
        }
    }
    ended.into_iter().for_each(|f| f());
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        active.extend(still);
        !active.is_empty()
    })
}

pub(crate) fn is_animating() -> bool {
    ACTIVE.with(|active| !active.borrow().is_empty())
}

pub(crate) fn frame_time() -> f64 {
    FRAME.get().0
}

/// An animated value.
///
/// It is read like a [`State`]. The handle is `Copy`, and it converts into a [`Val`] for modifiers.
/// It usually comes from [`Ui::animate`](crate::Ui::animate) or [`Ui::anim`](crate::Ui::anim).
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let shift = ui.anim(Point::ZERO);
/// let interaction = ui.interaction();
/// let push = Point::new(900.0, 0.0);
/// let shake = move || shift.fling_to(Point::ZERO, push, Motion::spring(0.3, 800.0));
/// let button = Modifier::new().offset(shift).size(120.0, 40.0);
/// ui.space(button.background(Color::rgb(0x6750a4), 20.0).on_click(interaction, shake));
/// # }
/// ```
#[doc(alias = "Animatable")]
pub struct Anim<T: 'static> {
    value: State<T>,
    track: State<Rc<Track>>,
}

impl<T> Clone for Anim<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Anim<T> {}

impl<T> PartialEq for Anim<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> std::fmt::Debug for Anim<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.value.fmt(f)
    }
}

impl<T: Animate> Anim<T> {
    /// Creates an animated value that lives as long as the thread.
    ///
    /// Inside the interface, use [`Ui::anim`](crate::Ui::anim) instead.
    pub fn new(initial: T) -> Self {
        Self::with_pace(initial, false)
    }

    pub(crate) fn scrolling(initial: T) -> Self {
        Self::with_pace(initial, true)
    }

    fn with_pace(initial: T, is_scrolling: bool) -> Self {
        let lanes = initial.to_lanes();
        let value = State::new(initial);
        let track = Track {
            bounds: Cell::new((f32::NEG_INFINITY, f32::INFINITY)),
            lanes: Cell::new(lanes),
            velocity: Cell::new([0.0; LANES]),
            running: RefCell::new(None),
            is_scrolling,
            threshold: T::THRESHOLD,
            publish: Box::new(move |lanes| value.set(T::from_lanes(lanes))),
        };
        Self { value, track: State::new(Rc::new(track)) }
    }

    pub(crate) fn dispose(self) {
        if self.track.is_alive() {
            self.track.peek().running.take();
        }
        self.track.dispose();
        self.value.dispose();
    }

    /// Returns the current value and subscribes the reader to changes.
    ///
    /// # Panics
    ///
    /// Panics if the place that remembered the value has left the interface.
    pub fn get(self) -> T {
        self.value.get()
    }

    /// Returns the current value without subscribing to changes.
    ///
    /// # Panics
    ///
    /// Panics if the place that remembered the value has left the interface.
    pub fn peek(self) -> T {
        self.value.peek()
    }

    /// Returns the state that holds the current value.
    pub fn state(self) -> State<T> {
        self.value
    }

    /// Returns the change of the value per second. It is zero while the value rests.
    pub fn velocity(self) -> T {
        T::from_lanes(self.track.peek().velocity.get())
    }

    /// Returns whether the value is moving. The caller is not updated when this changes.
    pub fn is_running(self) -> bool {
        self.track.peek().running.borrow().is_some()
    }

    /// Returns the value at the end of the running animation, or the current value.
    pub fn target(self) -> T {
        let track = self.track.peek();
        let running = track.running.borrow();
        T::from_lanes(running.as_ref().map_or_else(|| track.lanes.get(), |running| running.to))
    }

    /// Moves the value to `target`, beginning with its current velocity.
    ///
    /// A running animation is replaced.
    pub fn animate_to(self, target: T, motion: Motion) {
        self.start(target.to_lanes(), Drive::Motion(motion), None, None);
    }

    /// Moves the value like [`animate_to`](Self::animate_to) and calls `on_end` when the target is
    /// reached.
    ///
    /// `on_end` is not called if the animation is stopped or replaced before.
    pub fn animate_to_then(self, target: T, motion: Motion, on_end: impl FnOnce() + 'static) {
        self.start(target.to_lanes(), Drive::Motion(motion), None, Some(Box::new(on_end)));
    }

    /// Moves the value to `target`, beginning with the given velocity per second.
    pub fn fling_to(self, target: T, velocity: T, motion: Motion) {
        self.start(target.to_lanes(), Drive::Motion(motion), Some(velocity.to_lanes()), None);
    }

    /// Moves the value like [`fling_to`](Self::fling_to) and calls `on_end` when the target is
    /// reached.
    ///
    /// `on_end` is not called if the animation is stopped or replaced before.
    pub fn fling_to_then(
        self,
        target: T,
        velocity: T,
        motion: Motion,
        on_end: impl FnOnce() + 'static,
    ) {
        let (target, velocity) = (target.to_lanes(), velocity.to_lanes());
        self.start(target, Drive::Motion(motion), Some(velocity), Some(Box::new(on_end)));
    }

    pub(crate) fn land_at(
        self,
        target: T,
        velocity: T,
        motion: Motion,
        on_end: impl FnOnce() + 'static,
    ) {
        let (target, velocity) = (target.to_lanes(), velocity.to_lanes());
        self.start(target, Drive::Landing(motion), Some(velocity), Some(Box::new(on_end)));
    }

    /// Limits where [`decay`](Self::decay) can move the value. By default there is no limit.
    ///
    /// For values of several numbers, the limits apply to each of them.
    pub fn set_bounds(self, min: f32, max: f32) {
        self.track.peek().bounds.set((min, max));
    }

    /// Lets the value move on with a velocity per second and slow down like scrolling content.
    #[doc(alias = "animateDecay")]
    pub fn decay(self, velocity: T) {
        let (track, velocity) = (self.track.peek(), velocity.to_lanes());
        let (from, (min, max)) = (track.lanes.get(), track.bounds.get());
        let to = std::array::from_fn(|i| (from[i] + momentum(velocity[i])).max(min).min(max));
        self.start(to, Drive::Decay, Some(velocity), None);
    }

    fn start(
        self,
        to: Lanes,
        drive: Drive,
        velocity: Option<Lanes>,
        on_end: Option<Box<dyn FnOnce()>>,
    ) {
        if !self.track.is_alive() {
            return;
        }
        let track = self.track.peek();
        let from = track.lanes.get();
        let velocity = velocity.unwrap_or_else(|| track.velocity.get());
        let at_rest = from == to && velocity == [0.0; LANES];
        if at_rest || matches!(drive, Drive::Motion(Motion::Snap) | Drive::Landing(Motion::Snap)) {
            self.settle(to);
            if let Some(on_end) = on_end {
                on_end();
            }
            return;
        }
        track.velocity.set(velocity);
        let run = Running { drive, from, to, velocity, start: None, on_end };
        let was_running = track.running.replace(Some(run)).is_some();
        if !was_running {
            ACTIVE.with(|active| active.borrow_mut().push(track));
        }
    }

    /// Sets the value without an animation and stops a running one.
    pub fn snap_to(self, value: T) {
        if self.track.is_alive() {
            self.settle(value.to_lanes());
        }
    }

    /// Stops a running animation at the current value.
    pub fn stop(self) {
        if self.track.is_alive() {
            self.settle(self.track.peek().lanes.get());
        }
    }

    fn settle(self, lanes: Lanes) {
        let track = self.track.peek();
        track.running.take();
        track.lanes.set(lanes);
        track.velocity.set([0.0; LANES]);
        (track.publish)(lanes);
    }
}

impl<T: Animate> From<Anim<T>> for Val<T> {
    fn from(anim: Anim<T>) -> Self {
        Self::State(anim.value)
    }
}
