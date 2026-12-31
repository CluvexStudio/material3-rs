use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use material3_shapes::{CornerRounding, Morph, RoundedPolygon, Rounding};
use material3_tokens::{
    circular_progress_indicator as circular, linear_progress_indicator as linear, motion,
    progress_indicator,
};
use material3_ui::{
    Affine, Canvas, Cap, Color, Easing, Modifier, Motion, Path, Point, Preferences, Radii, Rect,
    Role, Semantics, Size, Stroke, Ui, Val,
};

use crate::theme::Material;

const LINEAR_WIDTH: f32 = 240.0;
const MAX_STOP_SPACE: f32 = 6.0;

const LINEAR_CYCLE: f32 = 1.75;
const FIRST_HEAD: [f32; 2] = [0.0, 1.0];
const FIRST_TAIL: [f32; 2] = [0.25, 1.0];
const SECOND_HEAD: [f32; 2] = [0.65, 0.85];
const SECOND_TAIL: [f32; 2] = [0.9, 0.85];
const LEAVING_SPEED: f32 = 2.5;
const LEAVING_RAMP: f32 = 0.15;
const GROWTH_DURATION: f32 = motion::DURATION_LONG2 / 1000.0;

const CIRCULAR_CYCLE: f32 = 6.0;
const CIRCULAR_TURNS: f32 = 3.0;
const LEAP_INTERVAL: f32 = 1.5;
const LEAP_DURATION: f32 = 0.3;
const MIN_SWEEP: f32 = 0.1;
const MAX_SWEEP: f32 = 0.87;
const RETURN_DURATION: [f32; 2] =
    [motion::DURATION_MEDIUM2 / 1000.0, motion::DURATION_LONG4 / 1000.0];

const SWELL_DURATION: f32 = motion::DURATION_LONG2 / 1000.0;
const MIN_WAVES: f32 = 5.0;
const TROUGH_RADIUS: f32 = 0.75;
const WAVE_ROUNDING: Rounding<'_> = Rounding::Alternating {
    outer: CornerRounding::new(0.35, 0.4),
    inner: CornerRounding::new(0.5, 0.0),
};

const STANDARD: Easing = Easing::Cubic(motion::EASING_STANDARD_CUBIC_BEZIER);
const ACCELERATE: Easing = Easing::Cubic(motion::EASING_EMPHASIZED_ACCELERATE_CUBIC_BEZIER);
const DECELERATE: Easing = Easing::Cubic(motion::EASING_EMPHASIZED_DECELERATE_CUBIC_BEZIER);

#[derive(Clone)]
struct Look {
    value: Val<f32>,
    modifier: Modifier,
    label: Option<Rc<str>>,
    color: Option<Val<Color>>,
    track_color: Option<Val<Color>>,
    stroke: Stroke,
    track_stroke: Stroke,
    gap: f32,
    stop_size: f32,
    wave: Option<Wave>,
}

#[derive(Clone)]
struct Wave {
    amplitude: Rc<dyn Fn(f32) -> f32>,
    length: Option<f32>,
    speed: Option<f32>,
}

impl Default for Wave {
    fn default() -> Self {
        let amplitude = |value: f32| if value <= 0.1 || value >= 0.95 { 0.0 } else { 1.0 };
        Self { amplitude: Rc::new(amplitude), length: None, speed: None }
    }
}

macro_rules! look {
    () => {
        /// Adds a modifier, for example for the size or the position. Several calls add up.
        pub fn modifier(mut self, modifier: Modifier) -> Self {
            self.look.modifier = self.look.modifier.then(modifier);
            self
        }

        /// Sets the name that screen readers announce.
        pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
            self.look.label = Some(label.into());
            self
        }

        /// Sets the color of the indicator. By default it follows from the theme.
        pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
            self.look.color = Some(color.into());
            self
        }

        /// Sets the color of the track. By default it follows from the theme.
        pub fn track_color(mut self, color: impl Into<Val<Color>>) -> Self {
            self.look.track_color = Some(color.into());
            self
        }

        /// Sets the line of the indicator and of the track. By default it is 4 dp wide with round
        /// ends.
        pub fn stroke(mut self, stroke: Stroke) -> Self {
            (self.look.stroke, self.look.track_stroke) = (stroke, stroke);
            self
        }

        /// Sets the line of the track only. Call it after [`stroke`](Self::stroke), which sets
        /// both.
        pub fn track_stroke(mut self, stroke: Stroke) -> Self {
            self.look.track_stroke = stroke;
            self
        }

        /// Sets the space between the indicator and the track in dp. The default is 4.
        pub fn gap(mut self, gap: f32) -> Self {
            self.look.gap = gap;
            self
        }

        /// Draws the indicator as a moving wave.
        pub fn wavy(mut self) -> Self {
            self.look.wave.get_or_insert_default();
            self
        }

        /// Sets the height of the wave depending on the progress, and turns on
        /// [`wavy`](Self::wavy).
        ///
        /// It returns a value from 0.0 for a straight line to 1.0 for the full height. The progress
        /// is NaN while it is unknown. By default the wave is flat up to 0.1 and from 0.95.
        pub fn amplitude(mut self, amplitude: impl Fn(f32) -> f32 + 'static) -> Self {
            self.look.wave.get_or_insert_default().amplitude = Rc::new(amplitude);
            self
        }

        /// Sets the length of a wave in dp, and turns on [`wavy`](Self::wavy).
        ///
        /// The default is 40 for lines with a known progress, 20 for other lines and 15 for
        /// circles.
        pub fn wavelength(mut self, wavelength: f32) -> Self {
            self.look.wave.get_or_insert_default().length = Some(wavelength);
            self
        }

        /// Sets the speed of the wave in dp per second, and turns on [`wavy`](Self::wavy).
        ///
        /// By default it moves by its own length every second.
        pub fn wave_speed(mut self, speed: f32) -> Self {
            self.look.wave.get_or_insert_default().speed = Some(speed);
            self
        }

        /// Adds the indicator to the interface.
        #[track_caller]
        pub fn show(self, ui: &mut Ui<'_>) {
            ui.component(|ui| self.build(ui));
        }
    };
}

/// A line that shows the progress of a process.
///
/// It is 240 dp wide by default.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let downloaded = ui.remember(|| 0.4);
/// let progress = ui.animate(downloaded.get(), LinearProgress::MOTION);
/// LinearProgress::new(progress)
///     .label("Download")
///     .modifier(Modifier::new().fill_width())
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the indicator"]
#[doc(alias = "LinearProgressIndicator", alias = "LinearWavyProgressIndicator")]
pub struct LinearProgress {
    look: Look,
}

impl LinearProgress {
    /// A slow spring that suits animations of the progress.
    pub const MOTION: Motion = Motion::spring(1.0, 50.0);

    /// Creates an indicator for a progress from 0.0 to 1.0. Other values are clamped, and NaN means
    /// unknown.
    pub fn new(progress: impl Into<Val<f32>>) -> Self {
        Self { look: Look::new(progress.into()) }
    }

    /// Creates an indicator for a process whose progress is unknown.
    pub fn indeterminate() -> Self {
        Self::new(f32::NAN)
    }

    look!();

    /// Sets the size of the dot at the end of the track in dp. The default is 4. With 0 there is no
    /// dot.
    pub fn stop_size(mut self, size: f32) -> Self {
        self.look.stop_size = size;
        self
    }

    fn build(self, ui: &mut Ui<'_>) {
        let mut height = self.look.thickness();
        if self.look.wave.is_some() {
            height += linear::LARGE_HEIGHT - linear::ACTIVE_THICKNESS;
        }
        self.look.show::<Line>(ui, Size::new(LINEAR_WIDTH, height));
    }
}

/// A circle that shows the progress of a process.
///
/// Its diameter is 40 dp by default, and 48 dp with a wave.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// CircularProgress::indeterminate().label("Loading").show(ui);
/// CircularProgress::new(0.75).wavy().label("Upload").show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the indicator"]
#[doc(alias = "CircularProgressIndicator", alias = "CircularWavyProgressIndicator")]
pub struct CircularProgress {
    look: Look,
}

impl CircularProgress {
    /// A slow spring that suits animations of the progress.
    pub const MOTION: Motion = LinearProgress::MOTION;

    /// Creates an indicator for a progress from 0.0 to 1.0. Other values are clamped, and NaN means
    /// unknown.
    pub fn new(progress: impl Into<Val<f32>>) -> Self {
        Self { look: Look::new(progress.into()) }
    }

    /// Creates an indicator for a process whose progress is unknown.
    pub fn indeterminate() -> Self {
        Self::new(f32::NAN)
    }

    look!();

    fn build(self, ui: &mut Ui<'_>) {
        let side = if self.look.wave.is_some() { circular::LARGE_SIZE } else { circular::SIZE };
        let side = side + self.look.thickness() - circular::ACTIVE_THICKNESS;
        self.look.show::<Circle>(ui, Size::square(side));
    }
}

trait Drawing: Default + 'static {
    fn draw(&mut self, c: &mut Canvas<'_>, look: &Look, color: Color, track_color: Color);
}

impl Look {
    fn new(value: Val<f32>) -> Self {
        Self {
            value,
            modifier: Modifier::new(),
            label: None,
            color: None,
            track_color: None,
            stroke: Stroke::round(linear::ACTIVE_THICKNESS),
            track_stroke: Stroke::round(linear::TRACK_THICKNESS),
            gap: linear::TRACK_ACTIVE_SPACE,
            stop_size: linear::STOP_SIZE,
            wave: None,
        }
    }

    fn thickness(&self) -> f32 {
        self.stroke.width.max(self.track_stroke.width)
    }

    fn reach(&self) -> f32 {
        let blunt = [self.stroke, self.track_stroke].iter().all(|s| s.cap == Cap::Butt);
        if blunt { 0.0 } else { self.thickness() / 2.0 }
    }

    fn show<D: Drawing>(self, ui: &mut Ui<'_>, size: Size) {
        let theme = ui.theme();
        let or_token = |color: &Option<Val<Color>>, token| {
            color.clone().unwrap_or_else(|| theme.color(token).into())
        };
        let color = or_token(&self.color, progress_indicator::ACTIVE_INDICATOR_COLOR);
        let track_color = or_token(&self.track_color, progress_indicator::TRACK_COLOR);

        let semantics = semantics(self.value.clone(), self.label.clone());
        let modifier = self.modifier.clone().semantics(semantics).size(size.width, size.height);
        let drawing = ui.memo((), |_| RefCell::new(D::default()));
        ui.canvas(modifier, move |c| {
            if c.size().min_side() > 0.0 && !c.is_clipped_out(&c.rect()) {
                drawing.borrow_mut().draw(c, &self, color.get(), track_color.get());
            }
        });
    }
}

pub(crate) fn known(progress: f32) -> Option<f32> {
    progress.is_finite().then(|| progress.clamp(0.0, 1.0))
}

pub(crate) fn semantics(progress: Val<f32>, label: Option<Rc<str>>) -> Val<Semantics> {
    Val::new(move || {
        let mut semantics = Semantics::role(Role::ProgressIndicator);
        semantics.label = label.clone();
        match known(progress.get()) {
            Some(progress) => semantics.range(progress, 0.0, 1.0),
            None => semantics,
        }
    })
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn now(c: &Canvas<'_>) -> Option<f64> {
    let people = Preferences::current();
    people.is_animated().then(|| c.now() / f64::from(people.motion))
}

pub(crate) fn time(c: &Canvas<'_>) -> Option<f64> {
    now(c).inspect(|_| _ = c.time())
}

#[derive(Default)]
struct Swell {
    start: Option<f64>,
    change: Option<(f32, f32, f64)>,
}

impl Swell {
    fn advance(
        &mut self,
        c: &Canvas<'_>,
        look: &Look,
        progress: Option<f32>,
        length: f32,
    ) -> (f32, f64) {
        let Some(wave) = &look.wave else { return (0.0, 0.0) };
        let target = (wave.amplitude)(progress.unwrap_or(f32::NAN)).clamp(0.0, 1.0);
        let Some(now) = now(c) else {
            *self = Self::default();
            return (target, 0.0);
        };
        let (from, to, since) = *self.change.get_or_insert((target, target, now));
        let easing = if to > from { STANDARD } else { ACCELERATE };
        let height = Motion::tween(SWELL_DURATION, easing).sample(now - since, from, to, 0.0, 0.0);
        let height = height.value;
        if to != target {
            self.change = Some((height, target, now));
        }
        let speed = wave.speed.unwrap_or(length);
        if height != target || height > 0.0 && speed != 0.0 {
            c.time();
        }
        (height, (now - *self.start.get_or_insert(now)) * speed as f64)
    }
}

#[derive(Clone, Copy)]
enum LinePhase {
    Known { since: f64 },
    Unknown { since: f64, second: bool },
    Leaving { since: f64, from: f32, second: bool },
}

#[derive(Default)]
struct Line {
    phase: Option<LinePhase>,
    swell: Swell,
}

impl Line {
    fn advance(&mut self, known: bool, now: f64) -> LinePhase {
        use LinePhase::*;
        let mut phase = self.phase.unwrap_or(Known { since: f64::NEG_INFINITY });
        match phase {
            Known { .. } if !known => phase = Unknown { since: now, second: true },
            Unknown { since, second } if known => {
                let from = ((now - since) % LINEAR_CYCLE as f64) as f32;
                let second = (second || now - since > LINEAR_CYCLE as f64) && from > SECOND_HEAD[0];
                phase = Leaving { since: now, from, second };
            }
            Leaving { since, from, second } => {
                let time = from + leaving_distance((now - since) as f32);
                let end = if second { LINEAR_CYCLE } else { FIRST_TAIL[0] + FIRST_TAIL[1] };
                if !known {
                    phase = Unknown { since: now - time as f64, second };
                } else if time >= end {
                    phase = Known { since: now };
                    self.swell.change = None;
                }
            }
            _ => {}
        }
        self.phase = Some(phase);
        phase
    }
}

fn leaving_distance(time: f32) -> f32 {
    let ramp = time.min(LEAVING_RAMP);
    let gained = (LEAVING_SPEED - 1.0) / LEAVING_RAMP * ramp * ramp / 2.0;
    ramp + gained + (time - ramp) * LEAVING_SPEED
}

fn crossing_lines(time: f32, second: bool) -> [[f32; 2]; 2] {
    let at = |[start, duration]: [f32; 2]| ACCELERATE.apply((time - start) / duration);
    let first = [at(FIRST_TAIL), at(FIRST_HEAD)];
    [first, if second { [at(SECOND_TAIL), at(SECOND_HEAD)] } else { [0.0; 2] }]
}

impl Drawing for Line {
    fn draw(&mut self, c: &mut Canvas<'_>, look: &Look, color: Color, track_color: Color) {
        let time = now(c);
        let progress = known(look.value.get());
        if time.is_none() {
            let since = -(LINEAR_CYCLE as f64) * 0.4;
            let still = LinePhase::Unknown { since, second: false };
            self.phase = progress.is_none().then_some(still);
        }
        let now = time.unwrap_or(0.0);
        let phase = self.advance(progress.is_some(), now);
        let (lines, growth) = match phase {
            LinePhase::Known { since } => {
                let growth = ((now - since) as f32 / GROWTH_DURATION).min(1.0);
                ([[0.0, progress.unwrap_or(0.0) * growth], [0.0; 2]], growth)
            }
            LinePhase::Unknown { since, second } => {
                let (time, cycle) = (now - since, LINEAR_CYCLE as f64);
                (crossing_lines((time % cycle) as f32, second || time > cycle), 0.0)
            }
            LinePhase::Leaving { since, from, second } => {
                (crossing_lines(from + leaving_distance((now - since) as f32), second), 0.0)
            }
        };
        if growth < 1.0 && time.is_some() {
            c.time();
        }
        let progress = progress.filter(|_| matches!(phase, LinePhase::Known { .. }));
        let length = look.wave.as_ref().and_then(|wave| wave.length).unwrap_or(match progress {
            Some(_) => linear::ACTIVE_WAVE_WAVELENGTH,
            None => linear::INDETERMINATE_ACTIVE_WAVE_WAVELENGTH,
        });
        let (swell, distance) = self.swell.advance(c, look, progress, length);

        let Size { width, height } = c.size();
        if c.is_rtl() {
            let center = c.center();
            c.transform(Affine::rotate(PI).around(center));
        }
        let amplitude = (height - look.stroke.width).max(0.0) / 2.0 * swell;
        let shift = (distance % length as f64) as f32;
        let inset = if height > width { 0.0 } else { look.reach() };
        let place = |part: f32| (part * width).min(width - inset).max(inset);
        let mut free = width - inset;
        for [tail, head] in lines {
            if head <= tail {
                continue;
            }
            let space = (head * width - inset).min(look.gap) + 2.0 * inset;
            straight(c, place(head) + space, free, &look.track_stroke, track_color);
            if amplitude > 0.0 && length > 0.0 {
                let path = wave(place(tail), place(head), height / 2.0, amplitude, length, shift);
                c.stroke_path(&path, &look.stroke, &color.into());
            } else {
                straight(c, place(tail), place(head), &look.stroke, color);
            }
            free = place(tail) - space;
        }
        if free > inset {
            straight(c, inset, free, &look.track_stroke, track_color);
        }

        let track = look.track_stroke;
        let size = look.stop_size.min(track.width) * growth;
        let end = width - ((track.width - size) / 2.0).min(MAX_STOP_SPACE);
        let start = (end - size).max(lines[0][1] * width + inset);
        if start < end {
            let center = Point::new((start + end) / 2.0, height / 2.0);
            let radii = if track.cap == Cap::Round { Radii::FULL } else { Radii::ZERO };
            let dot = Rect::from_center_size(center, Size::square(end - start));
            c.fill_rrect(dot, radii, &color.into());
        }
    }
}

fn straight(c: &mut Canvas<'_>, from: f32, to: f32, stroke: &Stroke, color: Color) {
    if to < from {
        return;
    }
    let half = stroke.width / 2.0;
    let reach = if stroke.cap == Cap::Butt { 0.0 } else { half };
    let radii = if stroke.cap == Cap::Round { Radii::FULL } else { Radii::ZERO };
    let middle = c.size().height / 2.0;
    let rect = Rect::new(from - reach, middle - half, to + reach, middle + half);
    c.fill_rrect(rect, radii, &color.into());
}

fn wave(from: f32, to: f32, middle: f32, amplitude: f32, length: f32, shift: f32) -> Path {
    let half = length / 2.0;
    Path::build(|path| {
        let mut index = ((from + shift) / half).floor();
        let mut x = from;
        loop {
            let start = index * half - shift;
            let end = (start + half).min(to);
            let (a, b) = ((x - start) / half, (end - start) / half);
            let bend = if index % 2.0 == 0.0 { 2.0 * amplitude } else { -2.0 * amplitude };
            let y = |s: f32, t: f32| middle + bend * (s * (1.0 - t) + t * (1.0 - s));
            if x == from {
                path.move_to((x, y(a, a)));
            }
            path.quad_to(((x + end) / 2.0, y(a, b)), (end, y(b, b)));
            if end >= to {
                break;
            }
            (x, index) = (end, index + 1.0);
        }
    })
}

#[derive(Clone, Copy)]
enum CirclePhase {
    Known { since: f64, duration: f32, sweep: f32, rotation: f32 },
    Unknown { since: f64 },
}

type Arc = Option<([f32; 3], Path)>;

#[derive(Default)]
struct Circle {
    phase: Option<CirclePhase>,
    swell: Swell,
    waves: Option<Waves>,
    track: Arc,
    indicator: Arc,
}

impl Circle {
    fn advance(&mut self, known: bool, now: f64) -> CirclePhase {
        use CirclePhase::*;
        let settled = Known { since: f64::NEG_INFINITY, duration: 1.0, sweep: 0.0, rotation: 0.0 };
        let mut phase = self.phase.unwrap_or(settled);
        match phase {
            Known { .. } if !known => phase = Unknown { since: now },
            Unknown { since } if known => {
                let (sweep, rotation) = spinning((now - since) as f32);
                let rotation = rotation % 1.0;
                let duration = mix(RETURN_DURATION[0], RETURN_DURATION[1], 1.0 - rotation);
                phase = Known { since: now, duration, sweep, rotation };
            }
            _ => {}
        }
        self.phase = Some(phase);
        phase
    }
}

fn spinning(time: f32) -> (f32, f32) {
    let time = time % CIRCULAR_CYCLE;
    let half = CIRCULAR_CYCLE / 2.0;
    let sweep = if time < half {
        mix(MIN_SWEEP, MAX_SWEEP, time / half)
    } else {
        mix(MAX_SWEEP, MIN_SWEEP, STANDARD.apply(time / half - 1.0))
    };
    let leaps = (time / LEAP_INTERVAL).floor() + (time % LEAP_INTERVAL / LEAP_DURATION).min(1.0);
    (sweep, 0.25 + CIRCULAR_TURNS * time / CIRCULAR_CYCLE + 0.25 * leaps)
}

impl Drawing for Circle {
    fn draw(&mut self, c: &mut Canvas<'_>, look: &Look, color: Color, track_color: Color) {
        let time = now(c);
        let progress = known(look.value.get());
        if time.is_none() {
            let still = CirclePhase::Unknown { since: -(CIRCULAR_CYCLE as f64) * 0.4 };
            self.phase = progress.is_none().then_some(still);
        }
        let now = time.unwrap_or(0.0);
        let (sweep, rotation, arrival) = match self.advance(progress.is_some(), now) {
            CirclePhase::Known { since, duration, sweep, rotation } => {
                let arrival = DECELERATE.apply((now - since) as f32 / duration);
                let sweep = mix(sweep, progress.unwrap_or(0.0), arrival);
                (sweep, mix(rotation, 1.0, arrival), arrival)
            }
            CirclePhase::Unknown { since } => {
                let (sweep, rotation) = spinning((now - since) as f32);
                (sweep, rotation, 0.0)
            }
        };
        if arrival < 1.0 && time.is_some() {
            c.time();
        }

        let side = c.size().min_side();
        let outer = (side - look.stroke.width).max(0.0) / 2.0;
        let (mut radius, mut whole) = (outer, PI * side);
        let length = look.wave.as_ref().and_then(|wave| wave.length);
        let length = length.unwrap_or(circular::ACTIVE_WAVE_WAVELENGTH).max(1.0);
        let (swell, distance) = self.swell.advance(c, look, progress, length);
        if look.wave.is_some() {
            let count = (TAU * outer / length).round().max(MIN_WAVES);
            if self.waves.as_ref().is_none_or(|waves| waves.count != count) {
                self.waves = Some(Waves::new(count));
            }
            radius *= self.waves.as_ref().map_or(1.0, |waves| waves.radius);
            whole = TAU * radius;
        }

        let center = c.center();
        let turned =
            |c: &mut Canvas<'_>, turns: f32, path: &Path, stroke: &Stroke, color: Color| {
                c.save();
                c.transform(
                    Affine::translate(center.x, center.y) * Affine::rotate((turns - 0.25) * TAU),
                );
                c.stroke_path(path, stroke, &color.into());
                c.restore();
            };

        let space = sweep.min(look.gap / whole) + 2.0 * sweep.min(look.reach() / whole);
        let (from, to) = (sweep + space, 1.0 - space);
        let hidden = look.wave.is_none() && look.track_color.is_none();
        let track_color = track_color.fade(if hidden { arrival } else { 1.0 });
        if from < to && track_color.a > 0.0 {
            let path = arc(&mut self.track, radius, from, to);
            turned(c, rotation, &path, &look.track_stroke, track_color);
        }
        if sweep <= 0.0 {
            return;
        }
        if let Some(waves) = self.waves.as_ref().filter(|_| swell > 0.0) {
            let shift = (distance / length as f64 % 1.0) as f32 / waves.count;
            let path = waves.path(swell, outer, shift, shift + sweep);
            turned(c, rotation - shift, &path, &look.stroke, color);
        } else {
            let path = arc(&mut self.indicator, radius, 0.0, sweep);
            turned(c, rotation, &path, &look.stroke, color);
        }
    }
}

fn arc(last: &mut Arc, radius: f32, from: f32, to: f32) -> Path {
    let key = [radius, from, to];
    if last.as_ref().is_none_or(|last| last.0 != key) {
        let path = Path::build(|path| {
            path.arc(Point::ZERO, radius, from * TAU, (to - from) * TAU);
        });
        *last = Some((key, path));
    }
    last.as_ref().expect("has just been set").1.clone()
}

struct Waves {
    count: f32,
    radius: f32,
    outline: Morph,
}

impl Waves {
    fn new(count: f32) -> Self {
        let origin = material3_shapes::Point::ZERO;
        let circle = RoundedPolygon::circle(count as usize, 1.0, origin);
        let star = RoundedPolygon::star(count as usize, 1.0, TROUGH_RADIUS, origin, WAVE_ROUNDING);
        let [circle, star] = [circle, star].map(|polygon| {
            let [left, top, right, bottom] = polygon.calculate_bounds(true);
            let scale = 2.0 / (right - left).max(bottom - top);
            polygon.transformed(|x, y| (x * scale, y * scale))
        });
        let radius = circle.cubics()[0].anchor0().x;
        Self { count, radius, outline: Morph::new(&circle, &star) }
    }

    fn path(&self, swell: f32, scale: f32, from: f32, to: f32) -> Path {
        let angle = |p: material3_shapes::Point| p.y.atan2(p.x) / TAU;
        Path::build(|path| {
            let mut end = 0.0;
            for _ in 0..2 {
                self.outline.for_each_cubic(swell, |cubic| {
                    let start = end;
                    end += (angle(cubic.anchor1()) - end + 0.5).rem_euclid(1.0) - 0.5;
                    if end <= from || start >= to {
                        return;
                    }
                    let mut cubic = *cubic;
                    if end > to {
                        cubic = cubic.split((to - start) / (end - start)).0;
                    }
                    if start < from {
                        cubic = cubic.split((from - start) / (end.min(to) - start)).1;
                    }
                    let [x0, y0, x1, y1, x2, y2, x3, y3] = cubic.0.map(|v| v * scale);
                    if start <= from {
                        path.move_to((x0, y0));
                    }
                    path.cubic_to((x1, y1), (x2, y2), (x3, y3));
                });
            }
        })
    }
}
