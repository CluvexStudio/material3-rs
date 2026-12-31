use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::fmt;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use material3_locale::{Label, Locale};
use material3_tokens::{ColorKey, ShapeKey, TypeKey, time_input, time_picker as token};
use material3_ui::{
    Align, Anim, Axis, Brush, Canvas, Click, Color, Column, Constraints, Corners, Cross, Insets,
    Interaction, Key, KeyEvent, MeasureCx, Modifier, Path, Point, PointerEvent, PointerKind,
    PointerType, Radii, Rect, Role, Row, Semantics, Shape, Size, Stack, State, Stroke, TextLayout,
    TextSpec, TextStyle, Ui, Val, untracked,
};

use crate::button::{Button, ButtonColors, ButtonShapes};
use crate::color::ColorScheme;
use crate::ripple::{Area, feedback, fill_circle, focus_ring};
use crate::setters::setters;
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::Material;

const HOURS: u32 = 24;
const NOON: u32 = 12;
const MINUTES: u32 = 60;
const STEPS: u32 = 12;

const SELECTOR_WIDTH: [f32; 2] = [token::TIME_SELECTOR_CONTAINER_WIDTH, 100.0];
const SELECTOR_HEIGHT: [f32; 2] = [token::TIME_SELECTOR_CONTAINER_HEIGHT, 120.0];
const SEPARATOR_WIDTH: [f32; 2] = [24.0, 16.0];
pub(crate) const PERIODS_WIDTH: [f32; 2] = [token::PERIOD_SELECTOR_VERTICAL_CONTAINER_WIDTH, 56.0];
const PERIOD_GAP: [f32; 2] = [4.0, 8.0];
const PERIODS_START: [f32; 2] = [4.0, 16.0];
const WIDE_PERIODS_HEIGHT: [f32; 2] = [token::PERIOD_SELECTOR_HORIZONTAL_CONTAINER_HEIGHT, 40.0];
const WIDE_PERIOD_GAP: [f32; 2] = [4.0, 16.0];
const ABOVE_CLOCK: [f32; 2] = [36.0, 12.0];
const BESIDE_CLOCK: [f32; 2] = [36.0, 52.0];
const BELOW_CLOCK: [f32; 2] = [24.0, 0.0];

const WIDE_SELECTOR_WIDTH: f32 = 132.0;
const WIDE_PERIODS_TOP: f32 = 16.0;
const PERIOD_PADDING: f32 = 4.0;
const PERIOD_CORNER: f32 = 12.0;
const PERIOD_MIN_TEXT_SIZE: f32 = 6.0;
const BOLD: f32 = 700.0;
const SELECTED_BORDER: f32 = 2.0;
const SEPARATOR_RISE: f32 = 4.0;

const DIAL: f32 = token::CLOCK_DIAL_CONTAINER_SIZE;
const DIAL_SIZES: [[(f32, f32); 2]; 2] =
    [[(384.0, DIAL), (330.0, 238.0)], [(DIAL, DIAL), (238.0, 238.0)]];
const SMALLEST_DIAL: f32 = 200.0;
const OUTER_RING: f32 = 101.0 / DIAL;
const INNER_RING: f32 = 69.0 / DIAL;
const BETWEEN_RINGS: f32 = 74.0 / DIAL;
const HANDLE: f32 = token::CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_SIZE;
const CELL: f32 = 48.0;

/// A time of day in hours and minutes. As text it looks like `18:05`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Time {
    hour: u32,
    minute: u32,
}

impl Time {
    /// Creates a time from the hour, 0 to 23, and the minute, 0 to 59.
    ///
    /// # Panics
    ///
    /// Panics if there is no such time.
    pub const fn new(hour: u32, minute: u32) -> Self {
        assert!(hour < HOURS && minute < MINUTES, "there is no such time");
        Self { hour, minute }
    }

    /// Returns the hour, from 0 to 23.
    pub const fn hour(self) -> u32 {
        self.hour
    }

    /// Returns the minute, from 0 to 59.
    pub const fn minute(self) -> u32 {
        self.minute
    }

    /// Returns the current time in a time zone that is `utc_offset` hours ahead of UTC.
    pub fn now(utc_offset: f32) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64());
        let minutes = (now / 60.0 + f64::from(utc_offset) * f64::from(MINUTES)).floor() as i64;
        let minutes = minutes.rem_euclid(i64::from(HOURS * MINUTES)) as u32;
        Self::new(minutes / MINUTES, minutes % MINUTES)
    }

    /// Returns whether the time is noon or later.
    pub const fn is_pm(self) -> bool {
        self.hour >= NOON
    }

    fn with_period(self, pm: bool) -> Self {
        Self { hour: self.hour % NOON + if pm { NOON } else { 0 }, ..self }
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// The colors of a [`TimePicker`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimePickerColors {
    /// The color of the clock face.
    pub dial: Color,
    /// The color of the numbers on the clock face.
    pub dial_content: Color,
    /// The color of the number under the end of the hand.
    pub selected_dial_content: Color,
    /// The color of the hand of the clock.
    pub hand: Color,
    /// The color of the container of the hour or the minute that is not being set.
    pub time_container: Color,
    /// The color of the hour or the minute that is not being set.
    pub time_content: Color,
    /// The color of the container of the hour or the minute that is being set.
    pub selected_time_container: Color,
    /// The color of the hour or the minute that is being set.
    pub selected_time_content: Color,
    /// The color of the border around the hour or the minute that is being set, if it has a border.
    pub selected_time_border: Color,
    /// The color of the container of the unselected button of AM and PM.
    pub period_container: Color,
    /// The color of the text of the unselected button of AM and PM.
    pub period_content: Color,
    /// The color of the container of the selected button of AM and PM.
    pub selected_period_container: Color,
    /// The color of the text of the selected button of AM and PM.
    pub selected_period_content: Color,
}

impl TimePickerColors {
    /// Returns the default colors in the color scheme `colors`.
    pub fn new(colors: &ColorScheme) -> Self {
        let get = |key: ColorKey| colors.get(key);
        Self {
            dial: get(token::CLOCK_DIAL_COLOR),
            dial_content: get(token::CLOCK_DIAL_UNSELECTED_LABEL_TEXT_COLOR),
            selected_dial_content: get(token::CLOCK_DIAL_SELECTED_LABEL_TEXT_COLOR),
            hand: get(token::CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_COLOR),
            time_container: get(token::TIME_SELECTOR_UNSELECTED_CONTAINER_COLOR),
            time_content: get(token::TIME_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR),
            selected_time_container: get(token::TIME_SELECTOR_SELECTED_CONTAINER_COLOR),
            selected_time_content: get(token::TIME_SELECTOR_SELECTED_LABEL_TEXT_COLOR),
            selected_time_border: colors.outline,
            period_container: colors.surface_container_lowest,
            period_content: get(token::PERIOD_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR),
            selected_period_container: colors.primary_container,
            selected_period_content: colors.on_primary_container,
        }
    }

    /// Returns the colors for [`TimePicker::expressive`] in the color scheme `colors`.
    pub fn expressive(colors: &ColorScheme) -> Self {
        Self {
            dial: colors.surface_container_lowest,
            time_container: colors.surface_container_lowest,
            time_content: colors.on_surface,
            selected_time_container: colors.surface_container_lowest,
            selected_time_content: colors.primary,
            selected_time_border: colors.primary,
            ..Self::new(colors)
        }
    }
}

/// The way in which a time is chosen in a [`TimePicker`].
#[doc(alias = "TimePickerDisplayMode")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimePickerMode {
    /// By turning the hand of a clock.
    #[default]
    Clock,
    /// By typing the numbers into text fields.
    #[doc(alias = "TimeInput")]
    Input,
    /// By turning wheels with numbers.
    #[doc(alias = "TimeScroll")]
    Scroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Hour,
    Minute,
}

impl Unit {
    pub const BOTH: [Self; 2] = [Self::Hour, Self::Minute];
}

struct Source {
    time: Val<Time>,
    on_change: Option<Rc<dyn Fn(Time)>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Picker {
    source: State<Source>,
    pub unit: State<Unit>,
    pub wrong: [State<Option<u32>>; 2],
    pub hour_24: bool,
    pub expressive: bool,
    pub colors: TimePickerColors,
}

impl Picker {
    pub fn time(self) -> Time {
        self.source.with(|source| source.time.get())
    }

    fn change(self, time: Time) {
        let on_change = self.source.peek_with(|source| source.on_change.clone());
        if let Some(on_change) = on_change
            && untracked(|| self.time()) != time
        {
            on_change(time);
        }
    }

    pub fn enter(self, unit: Unit, number: u32) {
        let new = self.read(untracked(|| self.time()), unit, number);
        self.wrong[unit as usize].set(new.is_none().then_some(number));
        if let Some(new) = new {
            self.change(new);
        }
    }

    pub fn read(self, time: Time, unit: Unit, number: u32) -> Option<Time> {
        let hour = |hour| Time { hour, ..time };
        match unit {
            Unit::Hour if self.hour_24 => (number < HOURS).then(|| hour(number)),
            Unit::Hour => (number <= NOON).then(|| hour(number).with_period(time.is_pm())),
            Unit::Minute => (number < MINUTES).then_some(Time { minute: number, ..time }),
        }
    }

    pub fn pick<T>(self, [normal, expressive]: [T; 2]) -> T {
        if self.expressive { expressive } else { normal }
    }

    pub fn number(self, unit: Unit) -> u32 {
        let time = self.time();
        match unit {
            Unit::Hour if self.hour_24 => time.hour,
            Unit::Hour => (time.hour + NOON - 1) % NOON + 1,
            Unit::Minute => time.minute,
        }
    }

    pub fn describe(self, locale: &Locale, unit: Unit, number: u32) -> String {
        let label = match unit {
            Unit::Hour if self.hour_24 => Label::TimePickerHour24hSuffix,
            Unit::Hour => Label::TimePickerHourSuffix,
            Unit::Minute => Label::TimePickerMinuteSuffix,
        };
        locale.format(label, &[&locale.number(number)])
    }

    fn display(self, ui: &mut Ui<'_>, horizontal: bool, cells: &Rc<[Interaction]>) {
        let is_wide = self.expressive && self.hour_24 && !horizontal;
        let width = if is_wide { WIDE_SELECTOR_WIDTH } else { self.pick(SELECTOR_WIDTH) };
        let size = Size::new(width, self.pick(SELECTOR_HEIGHT));
        let numbers = Numbers::new(ui, token::TIME_SELECTOR_LABEL_TEXT_FONT, 2);
        ui.direction(false, |ui| {
            let group = Modifier::new().semantics(Semantics::role(Role::RadioGroup));
            Row::new().modifier(group).show(ui, |ui| {
                for unit in Unit::BOTH {
                    if unit == Unit::Minute {
                        self.separator(ui, size.height, numbers.style());
                    }
                    let interaction = ui.interaction();
                    let cells = cells.clone();
                    self.selector(ui, unit, size, &numbers, interaction, move || {
                        if untracked(|| interaction.is_focus_visible()) {
                            cells[self.marked()].request_focus();
                        }
                    });
                }
            });
        });
    }

    pub fn separator(self, ui: &mut Ui<'_>, height: f32, style: &TextStyle) {
        let modifier = Modifier::new()
            .size(self.pick(SEPARATOR_WIDTH), height)
            .semantics(Semantics::hidden())
            .padding(Insets::new(0.0, 0.0, 0.0, SEPARATOR_RISE * 2.0));
        let color = ui.theme().color(time_input::TIME_FIELD_SEPARATOR_COLOR);
        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, |ui| {
            Text::new(":").style(style.clone()).color(color).show(ui);
        });
    }

    pub fn selector(
        self,
        ui: &mut Ui<'_>,
        unit: Unit,
        size: Size,
        numbers: &Rc<Numbers>,
        interaction: Interaction,
        on_click: impl Fn() + 'static,
    ) {
        let (theme, locale, colors) = (ui.theme(), ui.locale(), self.colors);
        let wrong = self.wrong[unit as usize];
        let number = move || wrong.get().unwrap_or_else(|| self.number(unit));
        let pick = move |error: Color, selected: Color, other: Color| {
            Val::new(move || match wrong.get() {
                Some(_) => error,
                None if self.unit.get() == unit => selected,
                None => other,
            })
        };
        let error = [theme.colors.error_container, theme.colors.on_error_container];
        let name = locale.label(match unit {
            Unit::Hour => Label::TimePickerHourSelection,
            Unit::Minute => Label::TimePickerMinuteSelection,
        });
        let semantics = Val::new(move || {
            Semantics::role(Role::RadioButton)
                .label(name)
                .value(self.describe(locale, unit, number()))
                .selected(self.unit.get() == unit)
        });
        let shape = self.shape();
        let mut surface = Surface::new()
            .modifier(Modifier::new().size(size.width, size.height).semantics(semantics))
            .color(pick(error[0], colors.selected_time_container, colors.time_container))
            .content_color(pick(error[1], colors.selected_time_content, colors.time_content))
            .shape(theme.corners(shape))
            .interaction(interaction)
            .on_click(move || {
                self.unit.set(unit);
                on_click();
            });
        if self.expressive {
            let border = colors.selected_time_border;
            let none = border.with_alpha(0.0);
            surface = surface.border(SELECTED_BORDER, pick(none, border, none));
        }
        let (modifier, color) = surface.decorate(ui);
        let numbers = numbers.clone();
        ui.canvas(modifier, move |c| numbers.draw(c, number(), c.center(), color.get()));
    }

    pub fn shape(self) -> ShapeKey {
        if self.expressive { ShapeKey::CornerLarge } else { token::TIME_SELECTOR_CONTAINER_SHAPE }
    }

    pub fn periods(self, ui: &mut Ui<'_>, axis: Axis, size: Size, gap: f32) {
        let pm = ui.derive(move || self.time().is_pm());
        let name = ui.label(Label::TimePickerPeriodToggleDescription);
        let group = Modifier::new()
            .size(size.width, size.height)
            .semantics(Semantics::role(Role::RadioGroup).label(name));
        let width = match axis {
            Axis::Horizontal => (size.width - gap) / 2.0,
            Axis::Vertical => size.width,
        };
        let buttons = move |ui: &mut Ui<'_>| {
            for is_pm in [false, true] {
                self.period(ui, is_pm, pm.get() == is_pm, width);
            }
        };
        match axis {
            Axis::Horizontal => {
                Row::new().modifier(group).spaced(gap).show(ui, |ui| ui.scope(buttons));
            }
            Axis::Vertical => {
                Column::new().modifier(group).spaced(gap).show(ui, |ui| ui.scope(buttons));
            }
        }
    }

    fn period(self, ui: &mut Ui<'_>, pm: bool, selected: bool, width: f32) {
        let Word { text, mut style, width: needed } = Word::new(ui, pm, selected);
        let space = width - PERIOD_PADDING * 2.0;
        if needed > space {
            let size = (style.size * space / needed).floor().max(PERIOD_MIN_TEXT_SIZE);
            style = style.with_size(size);
        }
        self.period_button(text, pm, selected)
            .modifier(Modifier::new().weight(1.0).fill())
            .show_with(ui, |ui| Text::new(text).style(style).max_lines(1).show(ui));
    }

    fn period_button(self, label: &'static str, pm: bool, selected: bool) -> Button {
        let colors = self.colors;
        Button::text(label)
            .selected(selected)
            .colors(ButtonColors {
                container: colors.period_container.into(),
                content: colors.period_content.into(),
                disabled_container: colors.period_container.into(),
                disabled_content: colors.period_content.into(),
                checked_container: colors.selected_period_container.into(),
                checked_content: colors.selected_period_content.into(),
            })
            .shapes(ButtonShapes {
                rest: Corners::FULL,
                pressed: Corners::all(PERIOD_CORNER),
                checked: Corners::all(PERIOD_CORNER),
            })
            .padding(Insets::horizontal(PERIOD_PADDING))
            .on_click(move || self.change(untracked(|| self.time()).with_period(pm)))
    }

    fn hours_on_clock(self) -> u32 {
        if self.hour_24 { HOURS } else { NOON }
    }

    fn marks(self) -> impl Iterator<Item = Mark> + Clone {
        let hours = self.hours_on_clock();
        (0..hours + STEPS).map(move |i| {
            let step = i % STEPS;
            if i >= hours {
                return Mark { unit: Unit::Minute, number: step * MINUTES / STEPS, step, ring: 0 };
            }
            let number = if self.hour_24 || step > 0 { i } else { NOON };
            Mark { unit: Unit::Hour, number, step, ring: i / STEPS }
        })
    }

    fn marked(self) -> usize {
        let (time, hours) = (self.time(), self.hours_on_clock());
        let index = match self.unit.get() {
            Unit::Hour => time.hour % hours,
            Unit::Minute => hours + (time.minute + 2) / 5 % STEPS,
        };
        index as usize
    }

    fn angle(self) -> f32 {
        let time = self.time();
        TAU * match self.unit.get() {
            Unit::Hour => time.hour as f32 / NOON as f32,
            Unit::Minute => time.minute as f32 / MINUTES as f32,
        }
    }

    fn reach(self) -> f32 {
        let is_inner = self.hour_24 && self.unit.get() == Unit::Hour && self.time().is_pm();
        if is_inner { INNER_RING } else { OUTER_RING }
    }

    fn pointed_at(self, at: Point, side: f32, dragged: bool) -> Time {
        let (time, turn) = (untracked(|| self.time()), clockwise(at) / TAU);
        let round = |steps: u32| (turn * steps as f32).round() as u32 % steps;
        match self.unit.peek() {
            Unit::Hour => {
                let is_inner = at.length() < BETWEEN_RINGS * side;
                let pm = if self.hour_24 { is_inner } else { time.is_pm() };
                Time { hour: round(NOON), ..time }.with_period(pm)
            }
            Unit::Minute if dragged => Time { minute: round(MINUTES), ..time },
            Unit::Minute => Time { minute: round(STEPS) * MINUTES / STEPS, ..time },
        }
    }

    fn clock(self, ui: &mut Ui<'_>, cells: &Rc<[Interaction]>, shrinks: bool) {
        let (theme, locale, colors) = (ui.theme(), ui.locale(), self.colors);
        let (hold, start) = (ui.remember(|| Hold::Free), ui.remember(|| Point::ZERO));
        let hand = ui.anim(untracked(|| self.angle()));
        let reach = ui.anim(untracked(|| self.reach()));
        let face = ui.anim(self.unit.peek() as u8 as f32);
        let motion = theme.motion;
        ui.watch(move || {
            face.animate_to(self.unit.get() as u8 as f32, motion.default_effects);
            reach.animate_to(self.reach(), motion.fast_spatial);
            let to = closest_turn(hand.peek(), self.angle());
            match hold.get() {
                Hold::Free => hand.animate_to(to, motion.default_spatial),
                Hold::Dragged => {}
                Hold::Tapped => hand.animate_to_then(to, motion.default_spatial, move || {
                    hold.set(Hold::Free);
                    self.unit.set(Unit::Minute);
                }),
            }
        });

        let numbers = Numbers::new(ui, token::CLOCK_DIAL_LABEL_TEXT_FONT, 1);
        let draw = move |c: &mut Canvas<'_>| {
            let (bounds, center) = (c.rect(), c.center());
            let side = bounds.width();
            let marks = |c: &mut Canvas<'_>, color: Color| {
                let minutes = face.get();
                for mark in self.marks() {
                    let alpha = if mark.unit == Unit::Hour { 1.0 - minutes } else { minutes };
                    if alpha > 0.0 {
                        let corner = mark.corner(side);
                        let corner = Point::new(c.round(corner.x), c.round(corner.y));
                        let at = corner + Point::new(CELL, CELL) * 0.5;
                        numbers.draw(c, mark.number, at, color.fade(alpha));
                    }
                }
            };
            let (radius, brush) = (HANDLE / 2.0 * side / DIAL, Brush::Solid(colors.hand));
            let direction = Point::from_angle(hand.get() - FRAC_PI_2);
            let handle = center + direction * (reach.get() * side);

            c.fill_rrect(bounds, Radii::FULL, &colors.dial.into());
            marks(c, colors.dial_content);
            fill_circle(c, handle, radius, &brush);
            c.scoped(|c| {
                let side = radius * 2.0;
                c.clip_rrect(Rect::from_center_size(handle, Size::new(side, side)), Radii::FULL);
                marks(c, colors.selected_dial_content);
            });
            let line = Path::build(|b| {
                b.move_to(center).line_to(handle - direction * radius);
            });
            let stroke = Stroke::new(token::CLOCK_DIAL_SELECTOR_TRACK_CONTAINER_WIDTH);
            c.stroke_path(&line, &stroke, &brush);
            fill_circle(c, center, token::CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_SIZE / 2.0, &brush);
        };

        let marks: Rc<[Mark]> = self.marks().collect();
        let places = marks.clone();
        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let fits = |(height, _): &&(f32, f32)| !shrinks || c.max_height.round() >= *height;
            let sizes = self.pick(DIAL_SIZES);
            let side = sizes.iter().find(fits).map_or(SMALLEST_DIAL, |(_, side)| *side);
            for (i, mark) in places.iter().enumerate() {
                cx.measure(i, Constraints::fixed(Size::new(CELL, CELL)));
                let corner = mark.corner(side);
                cx.place(i, cx.round(corner.x), cx.round(corner.y));
            }
            let size = Size::new(side, side);
            cx.measure(places.len(), Constraints::fixed(size));
            cx.place(places.len(), 0.0, 0.0);
            size
        };

        let modifier = Modifier::new()
            .semantics(Semantics::role(Role::RadioGroup))
            .focus_group()
            .on_key(self.keys(cells.clone()))
            .draw_behind(draw);
        ui.layout(modifier, measure, |ui| {
            for (i, (mark, cell)) in marks.iter().zip(cells.iter()).enumerate() {
                let (Mark { unit, number, .. }, cell) = (*mark, *cell);
                let name = self.describe(locale, unit, number);
                let semantics = Semantics::role(Role::RadioButton).label(name);
                let modifier = Modifier::new()
                    .inert(Val::new(move || self.unit.get() != unit))
                    .semantics(Val::new(move || semantics.clone().selected(self.marked() == i)));
                let modifier = focus_ring(modifier, ui, &theme, cell, &Shape::PILL.into())
                    .click(Click::new(cell, move || self.enter(unit, number)));
                let color = colors.dial_content.into();
                let area = Area::Circle(Some(CELL / 2.0));
                ui.space(feedback(modifier, &theme, cell, color, area));
            }
            ui.space(Modifier::new().on_pointer(self.touch(hand, hold, start)));
        });
    }

    fn touch(
        self,
        hand: Anim<f32>,
        hold: State<Hold>,
        start: State<Point>,
    ) -> impl Fn(&PointerEvent) -> bool {
        move |event| {
            let at = event.position - event.size.center();
            match event.kind {
                PointerKind::Down => start.set(at),
                PointerKind::Move => {
                    let is_mouse = event.pointer == PointerType::Mouse;
                    let slack = if is_mouse { MOUSE_SLACK } else { FINGER_SLACK };
                    if hold.peek() != Hold::Dragged && at.distance(start.peek()) < slack {
                        return true;
                    }
                    hold.set(Hold::Dragged);
                    hand.snap_to(closest_turn(hand.peek(), clockwise(at)));
                    self.change(self.pointed_at(at, event.size.width, true));
                }
                PointerKind::Up if hold.peek() == Hold::Dragged => {
                    hold.set(Hold::Free);
                    self.unit.set(Unit::Minute);
                }
                PointerKind::Up => {
                    self.change(self.pointed_at(at, event.size.width, false));
                    if self.unit.peek() == Unit::Hour {
                        hold.set(Hold::Tapped);
                    }
                }
                PointerKind::Cancel => hold.set(Hold::Free),
            }
            true
        }
    }

    fn keys(self, cells: Rc<[Interaction]>) -> impl Fn(&KeyEvent) -> bool {
        move |event| {
            let forward = match event.key {
                Key::Right | Key::Down => true,
                Key::Left | Key::Up => false,
                _ => return false,
            };
            let hours = self.hours_on_clock() as usize;
            let ring = match self.unit.peek() {
                Unit::Hour => &cells[..hours],
                Unit::Minute => &cells[hours..],
            };
            let is_focused = |cell: &Interaction| untracked(|| cell.is_focused());
            let Some(at) = ring.iter().position(is_focused) else { return false };
            if event.pressed {
                let step = if forward { 1 } else { ring.len() - 1 };
                ring[(at + step) % ring.len()].request_focus();
            }
            true
        }
    }
}

pub(crate) struct Word {
    text: &'static str,
    style: TextStyle,
    width: f32,
}

impl Word {
    pub fn new(ui: &mut Ui<'_>, pm: bool, bold: bool) -> Self {
        let text = ui.label(if pm { Label::TimePickerPm } else { Label::TimePickerAm });
        let mut style = ui.theme().style(token::PERIOD_SELECTOR_LABEL_TEXT_FONT);
        if bold {
            style = style.with_weight(BOLD);
        }
        let (_, width) = ui.fonts().content_widths(&TextSpec::new(text, style.clone()));
        Self { text, style, width }
    }

    pub fn button_width(&self) -> f32 {
        self.width + PERIOD_PADDING * 2.0
    }
}

const MOUSE_SLACK: f32 = 3.0;
const FINGER_SLACK: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    Free,
    Dragged,
    Tapped,
}

#[derive(Clone, Copy)]
struct Mark {
    unit: Unit,
    number: u32,
    step: u32,
    ring: u32,
}

impl Mark {
    fn corner(self, side: f32) -> Point {
        let angle = TAU * self.step as f32 / STEPS as f32 - FRAC_PI_2;
        let radius = if self.ring == 0 { OUTER_RING } else { INNER_RING } * side;
        let edge = (side - CELL) / 2.0;
        Point::from_angle(angle) * radius + Point::new(edge, edge)
    }
}

fn clockwise(at: Point) -> f32 {
    at.x.atan2(-at.y).rem_euclid(TAU)
}

fn closest_turn(from: f32, to: f32) -> f32 {
    from + (to - from + PI).rem_euclid(TAU) - PI
}

pub(crate) struct Numbers {
    style: TextStyle,
    locale: &'static Locale,
    digits: usize,
    shaped: RefCell<BTreeMap<u32, Rc<TextLayout>>>,
}

impl Numbers {
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>, style: TypeKey, digits: usize) -> Rc<Self> {
        let (style, locale) = (ui.theme().style(style), ui.locale());
        ui.memo((style, locale.tag, digits), |(style, ..)| Self {
            style: style.clone(),
            locale,
            digits,
            shaped: RefCell::default(),
        })
    }

    pub fn style(&self) -> &TextStyle {
        &self.style
    }

    fn draw(&self, c: &mut Canvas<'_>, number: u32, center: Point, color: Color) {
        let mut shaped = self.shaped.borrow_mut();
        let text = shaped.entry(number).or_insert_with(|| {
            let text = self.locale.number(format_args!("{number:0width$}", width = self.digits));
            c.layout_text(&TextSpec::new(text, self.style.clone()), f32::INFINITY)
        });
        let size = text.size();
        let corner = center - Point::new(size.width, size.height) * 0.5;
        let corner = Point::new(c.round(corner.x), c.round(corner.y));
        text.paint(c, corner, &color.into());
    }
}

/// A clock, text fields or wheels to choose a time of day.
///
/// To show it in a dialog, use [`TimePickerDialog`](crate::TimePickerDialog).
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let time = ui.remember(|| Time::new(10, 30));
/// TimePicker::new(time).on_change(move |new| time.set(new)).show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the picker"]
pub struct TimePicker {
    pub(crate) time: Val<Time>,
    pub(crate) on_change: Option<Rc<dyn Fn(Time)>>,
    on_validity: Option<Rc<dyn Fn(bool)>>,
    modifier: Modifier,
    pub(crate) mode: TimePickerMode,
    hour_24: Option<bool>,
    pub(crate) horizontal: Option<bool>,
    pub(crate) expressive: bool,
    uncontained: bool,
    colors: Option<TimePickerColors>,
}

impl TimePicker {
    /// Creates a time picker with the chosen time.
    pub fn new(time: impl Into<Val<Time>>) -> Self {
        Self {
            time: time.into(),
            on_change: None,
            on_validity: None,
            modifier: Modifier::new(),
            mode: TimePickerMode::Clock,
            hour_24: None,
            horizontal: None,
            expressive: false,
            uncontained: false,
            colors: None,
        }
    }

    /// Calls `f` with the new time when it changes.
    pub fn on_change(mut self, f: impl Fn(Time) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Calls `f` with `false` when a typed number becomes invalid, and with `true` when all are
    /// valid again.
    #[doc(alias = "isInputValid")]
    pub fn on_validity(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_validity = Some(Rc::new(f));
        self
    }

    setters!(modifier);

    /// Sets the mode. The default is [`TimePickerMode::Clock`].
    ///
    /// [`TimePickerMode::Scroll`] also turns on [`expressive`](Self::expressive).
    pub fn mode(mut self, mode: TimePickerMode) -> Self {
        self.mode = mode;
        self.expressive |= mode == TimePickerMode::Scroll;
        self
    }

    /// Sets whether the hours go from 0 to 23 instead of having AM and PM. By default it follows
    /// from the language.
    pub fn hour_24(mut self, hour_24: bool) -> Self {
        self.hour_24 = Some(hour_24);
        self
    }

    /// Sets whether the clock is beside the time instead of below it.
    ///
    /// By default it is beside the time if the window is wider than high. The other modes ignore
    /// this.
    #[doc(alias = "TimePickerLayoutType")]
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = Some(horizontal);
        self
    }

    /// Uses the sizes, shapes and colors of Material 3 Expressive.
    #[doc(alias = "vibrantColors")]
    pub fn expressive(mut self) -> Self {
        self.expressive = true;
        self
    }

    /// Shows larger wheels with a button beside them that switches to typing and back.
    ///
    /// There is no clock in this form. It also turns on [`expressive`](Self::expressive).
    pub fn uncontained(mut self) -> Self {
        self.expressive = true;
        self.uncontained = true;
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: TimePickerColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds the time picker to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| ui.scope(move |ui| self.build(ui)));
    }

    fn build(&self, ui: &mut Ui<'_>) {
        let colors = self.colors.unwrap_or_else(|| {
            let colors =
                if self.expressive { TimePickerColors::expressive } else { TimePickerColors::new };
            colors(&ui.colors())
        });
        let source = || Source { time: self.time.clone(), on_change: self.on_change.clone() };
        let shared = ui.remember(source);
        shared.update(|old| *old = source());
        let unit = ui.remember(|| Unit::Hour);

        let valid = ui.remember(|| true);
        if let Some(f) = self.on_validity.clone() {
            ui.on_change(move || valid.get(), move |valid| f(valid));
        }
        let mode = ui.remember(|| match self.mode {
            TimePickerMode::Clock => TimePickerMode::Scroll,
            mode => mode,
        });
        let now = if self.uncontained { mode.get() } else { self.mode };
        ui.key(now, |ui| {
            let wrong = [(); 2].map(|()| ui.remember(|| None));
            ui.watch(move || valid.set(wrong.iter().all(|wrong| wrong.get().is_none())));
            let hour_24 = self.hour_24.unwrap_or(ui.locale().hour_24);
            let expressive = self.expressive;
            let picker = Picker { source: shared, unit, wrong, hour_24, expressive, colors };
            if now == TimePickerMode::Clock {
                self.with_clock(ui, picker);
            } else {
                let switch = self.uncontained.then_some(mode);
                picker.without_clock(ui, self.modifier.clone(), now, switch);
            }
        });
    }

    fn with_clock(&self, ui: &mut Ui<'_>, picker: Picker) {
        let window = ui.window_size();
        let count = picker.marks().count();
        let cells: Rc<[Interaction]> = (0..count).map(|_| ui.interaction()).collect();
        if self.horizontal.unwrap_or(window.height < window.width) {
            let row = Row::new().modifier(self.modifier.clone());
            row.spaced(picker.pick(BESIDE_CLOCK)).show(ui, |ui| {
                Column::new().spaced(WIDE_PERIODS_TOP).show(ui, |ui| {
                    picker.display(ui, true, &cells);
                    if !picker.hour_24 {
                        let size = Size::new(
                            token::PERIOD_SELECTOR_HORIZONTAL_CONTAINER_WIDTH,
                            picker.pick(WIDE_PERIODS_HEIGHT),
                        );
                        let gap = picker.pick(WIDE_PERIOD_GAP);
                        picker.periods(ui, Axis::Horizontal, size, gap);
                    }
                });
                picker.clock(ui, &cells, true);
            });
        } else {
            let column = Column::new()
                .modifier(self.modifier.clone())
                .padding(Insets::new(0.0, 0.0, 0.0, picker.pick(BELOW_CLOCK)))
                .align(Cross::CENTER);
            column.spaced(picker.pick(ABOVE_CLOCK)).show(ui, |ui| {
                Row::new().spaced(picker.pick(PERIODS_START)).show(ui, |ui| {
                    picker.display(ui, false, &cells);
                    if !picker.hour_24 {
                        let size =
                            Size::new(picker.pick(PERIODS_WIDTH), picker.pick(SELECTOR_HEIGHT));
                        picker.periods(ui, Axis::Vertical, size, picker.pick(PERIOD_GAP));
                    }
                });
                picker.clock(ui, &cells, false);
            });
        }
    }
}
