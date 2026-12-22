use std::ops::RangeInclusive;
use std::rc::Rc;

use material3_icons::IconData;
use material3_locale::Label;
use material3_tokens::slider as t;
use material3_ui::{
    Align, Axis, Brush, Canvas, Color, Constraints, CursorIcon, Drag, Interaction, Key, Layer,
    MeasureCx, Modifier, Point, Popup, Radii, Rect, Role, Semantics, Shape, Size, Stack, State, Ui,
    Val, untracked,
};

use crate::color::ColorScheme;
use crate::icon::draw_icon;
use crate::ripple::{fill_circle, focus_ring};
use crate::setters::Slot;
use crate::text::Text;
use crate::theme::Material;
use crate::tooltip::TooltipPosition;

const INSIDE_CORNER: f32 = 2.0;
const RING_SPACE: f32 = 4.0;

const ICON_SIZE: f32 = 20.0;
const ICON_PADDING: f32 = 10.0;

const LABEL_SIZE: Size = Size::new(48.0, 44.0);
const LABEL_PADDING: f32 = 12.0;
const LABEL_CLOSED_SCALE: f32 = 0.8;

const KEY_INTERVALS: usize = 100;

const CLOSE: f32 = 8.0;
const CLEAR: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderColors {
    pub thumb: Color,
    pub active_track: Color,
    pub active_tick: Color,
    pub inactive_track: Color,
    pub inactive_tick: Color,
    pub disabled_thumb: Color,
    pub disabled_active_track: Color,
    pub disabled_active_tick: Color,
    pub disabled_inactive_track: Color,
    pub disabled_inactive_tick: Color,
}

impl SliderColors {
    pub fn new(c: &ColorScheme) -> Self {
        let faded = |key, opacity| c.get(key).with_alpha(opacity);
        let disabled_active =
            faded(t::DISABLED_ACTIVE_TRACK_COLOR, t::DISABLED_ACTIVE_TRACK_OPACITY);
        let disabled_inactive =
            faded(t::DISABLED_INACTIVE_TRACK_COLOR, t::DISABLED_INACTIVE_TRACK_OPACITY);
        let disabled_thumb = faded(t::DISABLED_HANDLE_COLOR, t::DISABLED_HANDLE_OPACITY);
        Self {
            thumb: c.get(t::HANDLE_COLOR),
            active_track: c.get(t::ACTIVE_TRACK_COLOR),
            active_tick: c.get(t::INACTIVE_TRACK_COLOR),
            inactive_track: c.get(t::INACTIVE_TRACK_COLOR),
            inactive_tick: c.get(t::ACTIVE_TRACK_COLOR),
            disabled_thumb: disabled_thumb.over(c.surface),
            disabled_active_track: disabled_active,
            disabled_active_tick: disabled_inactive,
            disabled_inactive_track: disabled_inactive,
            disabled_inactive_tick: disabled_active,
        }
    }

    fn pick(&self, enabled: bool) -> Paints {
        if enabled {
            Paints {
                thumb: self.thumb,
                active: [self.active_track, self.active_tick],
                inactive: [self.inactive_track, self.inactive_tick],
            }
        } else {
            Paints {
                thumb: self.disabled_thumb,
                active: [self.disabled_active_track, self.disabled_active_tick],
                inactive: [self.disabled_inactive_track, self.disabled_inactive_tick],
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Paints {
    thumb: Color,
    active: [Color; 2],
    inactive: [Color; 2],
}

#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    steps: usize,
}

impl Scale {
    fn intervals(&self) -> usize {
        if self.steps > 0 { self.steps + 1 } else { KEY_INTERVALS }
    }

    fn interval(&self) -> f32 {
        (self.max - self.min) / self.intervals() as f32
    }

    fn fraction(&self, value: f32) -> f32 {
        ((value - self.min) / (self.max - self.min)).max(0.0).min(1.0)
    }

    fn closest(&self, value: f32) -> f32 {
        if self.steps == 0 {
            return value.max(self.min).min(self.max);
        }
        let intervals = self.intervals() as f32;
        let tick = (self.fraction(value) * intervals).round();
        if tick == intervals {
            self.max
        } else {
            self.min + (self.max - self.min) * tick / intervals
        }
    }

    fn after_key(&self, key: Key, value: f32, direction: Direction) -> Option<f32> {
        use Direction::{Down, Left, Right, Up};
        let page = (self.intervals() / 10).clamp(1, 10) as f32;
        let intervals = match (key, direction) {
            (Key::Home, _) => return Some(self.min),
            (Key::End, _) => return Some(self.max),
            (Key::Right, Right) | (Key::Left, Left) | (Key::Down, Down) | (Key::Up, Up) => 1.0,
            (Key::Left, Right) | (Key::Right, Left) | (Key::Up, Down) | (Key::Down, Up) => -1.0,
            (Key::PageUp, Down) | (Key::PageDown, Right | Left | Up) => -page,
            (Key::PageUp, _) | (Key::PageDown, _) => page,
            _ => return None,
        };
        Some(value + intervals * self.interval())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Direction {
    #[default]
    Right,
    Left,
    Down,
    Up,
}

impl Direction {
    fn axis(self) -> Axis {
        match self {
            Self::Right | Self::Left => Axis::Horizontal,
            Self::Down | Self::Up => Axis::Vertical,
        }
    }

    fn is_reversed(self) -> bool {
        matches!(self, Self::Left | Self::Up)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rail {
    direction: Direction,
    size: Size,
    thumb: f32,
    start: f32,
    length: f32,
    side: f32,
    thickness: f32,
    corner: f32,
}

impl Rail {
    fn place(&self, scale: &Scale, value: f32) -> f32 {
        let fraction = scale.fraction(value);
        if scale.steps == 0 {
            return fraction * self.length;
        }
        let last = scale.intervals() as f32;
        let tick = |i: f32| match i {
            _ if i <= 0.0 => 0.0,
            _ if i >= last => self.length,
            _ => self.corner + (self.length - 2.0 * self.corner) * i / last,
        };
        let at = fraction * last;
        let before = at.floor();
        tick(before) + (tick(before + 1.0) - tick(before)) * (at - before)
    }

    fn value_at(&self, scale: &Scale, position: Point) -> f32 {
        let at = (self.along(position) - self.thumb / 2.0) / self.length;
        let fraction = at.max(0.0).min(1.0);
        scale.closest(scale.min * (1.0 - fraction) + scale.max * fraction)
    }

    fn along(&self, position: Point) -> f32 {
        let axis = self.direction.axis();
        let at = axis.of(position);
        if self.direction.is_reversed() { axis.main(self.size) - at } else { at }
    }

    fn part(&self, from: f32, to: f32) -> Rect {
        let axis = self.direction.axis();
        let near = if self.direction.is_reversed() { axis.main(self.size) - to } else { from };
        let size = axis.size(to - from, self.thickness);
        Rect::from_origin_size(axis.point(near, self.side), size)
    }

    fn radii(&self, [low, high]: [f32; 2]) -> Radii {
        Radii(match self.direction {
            Direction::Right => [low, high, high, low],
            Direction::Left => [high, low, low, high],
            Direction::Down => [low, low, high, high],
            Direction::Up => [high, high, low, low],
        })
    }
}

#[derive(Clone)]
struct Look {
    modifier: Modifier,
    label: Option<Rc<str>>,
    enabled: bool,
    scale: Scale,
    on_change_end: Option<Rc<dyn Fn()>>,
    value_label: Option<Rc<dyn Fn(f32) -> String>>,
    persistent_label: bool,
    colors: Option<SliderColors>,
    direction: Option<Direction>,
    centered: bool,
    track_size: f32,
    track_corner: Option<f32>,
    inside_corner: f32,
    gap: f32,
    thumb_size: [f32; 2],
    tick_size: f32,
    stop_indicator: bool,
    icons: [[Option<IconData>; 2]; 2],
    icon_size: f32,
}

impl Look {
    fn new() -> Self {
        Self {
            modifier: Modifier::new(),
            label: None,
            enabled: true,
            scale: Scale { min: 0.0, max: 1.0, steps: 0 },
            on_change_end: None,
            value_label: None,
            persistent_label: false,
            colors: None,
            direction: None,
            centered: false,
            track_size: t::INACTIVE_TRACK_HEIGHT,
            track_corner: None,
            inside_corner: INSIDE_CORNER,
            gap: t::ACTIVE_HANDLE_LEADING_SPACE,
            thumb_size: [t::HANDLE_WIDTH, t::HANDLE_HEIGHT],
            tick_size: t::STOP_INDICATOR_SIZE,
            stop_indicator: true,
            icons: [[None; 2]; 2],
            icon_size: ICON_SIZE,
        }
    }
}

macro_rules! look {
    () => {
        pub fn modifier(mut self, modifier: Modifier) -> Self {
            self.look.modifier = self.look.modifier.then(modifier);
            self
        }

        pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
            self.look.label = Some(label.into());
            self
        }

        pub fn enabled(mut self, enabled: bool) -> Self {
            self.look.enabled = enabled;
            self
        }

        #[doc(alias = "valueRange")]
        #[doc(alias = "trackRange")]
        pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
            (self.look.scale.min, self.look.scale.max) = range.into_inner();
            self
        }

        pub fn steps(mut self, steps: usize) -> Self {
            self.look.scale.steps = steps;
            self
        }

        #[doc(alias = "onValueChangeFinished")]
        pub fn on_change_end(mut self, f: impl Fn() + 'static) -> Self {
            self.look.on_change_end = Some(Rc::new(f));
            self
        }

        pub fn value_label(mut self, text: impl Fn(f32) -> String + 'static) -> Self {
            self.look.value_label = Some(Rc::new(text));
            self
        }

        #[doc(alias = "isPersistent")]
        pub fn persistent_label(mut self) -> Self {
            self.look.persistent_label = true;
            self
        }

        #[doc(alias = "VerticalSlider")]
        pub fn vertical(mut self) -> Self {
            self.look.direction = Some(Direction::Up);
            self
        }

        #[doc(alias = "topToBottom")]
        pub fn vertical_down(mut self) -> Self {
            self.look.direction = Some(Direction::Down);
            self
        }

        pub fn colors(mut self, colors: SliderColors) -> Self {
            self.look.colors = Some(colors);
            self
        }

        pub fn track_size(mut self, size: f32) -> Self {
            self.look.track_size = size;
            self
        }

        #[doc(alias = "trackCornerSize")]
        pub fn track_corner(mut self, radius: f32) -> Self {
            self.look.track_corner = Some(radius);
            self
        }

        #[doc(alias = "trackInsideCornerSize")]
        pub fn inside_corner(mut self, radius: f32) -> Self {
            self.look.inside_corner = radius;
            self
        }

        #[doc(alias = "thumbTrackGapSize")]
        pub fn gap(mut self, gap: f32) -> Self {
            self.look.gap = gap;
            self
        }

        pub fn thumb_size(mut self, along: f32, across: f32) -> Self {
            self.look.thumb_size = [along, across];
            self
        }

        #[doc(alias = "drawTick")]
        pub fn tick_size(mut self, size: f32) -> Self {
            self.look.tick_size = size;
            self
        }

        #[doc(alias = "drawStopIndicator")]
        pub fn stop_indicator(mut self, visible: bool) -> Self {
            self.look.stop_indicator = visible;
            self
        }
    };
}

#[derive(Clone)]
#[must_use = "call `show` to add the slider"]
pub struct Slider {
    value: Val<f32>,
    on_change: Option<Rc<dyn Fn(f32)>>,
    interaction: Option<Interaction>,
    look: Look,
}

impl Slider {
    pub fn new(value: impl Into<Val<f32>>) -> Self {
        Self { value: value.into(), on_change: None, interaction: None, look: Look::new() }
    }

    look!();

    pub fn on_change(mut self, f: impl Fn(f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn interaction(mut self, interaction: Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }

    #[doc(alias = "CenteredTrack")]
    pub fn centered(mut self) -> Self {
        self.look.centered = true;
        self
    }

    pub fn active_icons(
        mut self,
        start: impl Into<Option<IconData>>,
        end: impl Into<Option<IconData>>,
    ) -> Self {
        self.look.icons[1] = [start.into(), end.into()];
        self
    }

    pub fn inactive_icons(
        mut self,
        start: impl Into<Option<IconData>>,
        end: impl Into<Option<IconData>>,
    ) -> Self {
        self.look.icons[0] = [start.into(), end.into()];
        self
    }

    pub fn icon_size(mut self, size: f32) -> Self {
        self.look.icon_size = size;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui, None));
    }

    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, thumb: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, Some(Box::new(thumb))));
    }

    fn build(self, ui: &mut Ui<'_>, thumb: Option<Slot<'_>>) {
        let Self { value, on_change, interaction, look } = self;
        let interaction = interaction.unwrap_or_else(|| ui.interaction());
        let slider = Base::new(ui, look);
        let (scale, rail) = (slider.look.scale, slider.rail);

        let choose = on_change.map(|f| -> Rc<dyn Fn(f32)> {
            let value = value.clone();
            Rc::new(move |new| {
                let new = scale.closest(new);
                if new != untracked(|| value.get()) {
                    f(new);
                }
            })
        });
        let shown = value.clone();
        let read = move || [shown.get(), scale.min, scale.max];
        let modifier = slider.look.modifier.clone().touch_target();
        let label = slider.look.label.clone();
        let mut modifier = slider.operable(modifier, label, interaction, read, choose.clone());
        if let Some(choose) = choose.filter(|_| slider.look.enabled) {
            let (start, end) = (choose.clone(), slider.end.clone());
            let drag = Drag::new(slider.direction.axis(), move |event| {
                choose(rail.peek().value_at(&scale, event.position));
            });
            let drag = drag
                .starts_on_press()
                .interaction(interaction)
                .on_start(move |at| start(rail.peek().value_at(&scale, at)))
                .on_end(move |_| end());
            modifier = modifier.draggable(drag);
        }

        let (this, shown) = (slider.clone(), value.clone());
        let modifier = modifier.draw_behind(move |c| {
            let (rail, value) = (rail.get(), shown.get());
            let thumb = this.gap(c, rail, value, interaction);
            if !this.look.centered {
                return this.paint_track(c, rail, None, thumb);
            }
            let middle = c.round(rail.start + rail.length / 2.0);
            let gap = c.round(this.look.gap);
            let fraction = scale.fraction(value);
            if fraction < 0.5 {
                this.paint_track(c, rail, Some(thumb), [middle, middle + gap]);
            } else if fraction > 0.5 {
                this.paint_track(c, rail, Some([middle - gap, middle]), thumb);
            } else {
                this.paint_track(c, rail, Some(thumb), thumb);
            }
        });
        let this = slider.clone();
        ui.layout(
            modifier,
            move |cx: &mut MeasureCx<'_>, c| this.arrange(cx, c),
            |ui| {
                let held = move || {
                    let i = interaction;
                    i.is_pressed() || i.is_dragged() || i.is_focus_visible()
                };
                slider.thumb(ui, Modifier::new(), interaction, value, held, thumb);
            },
        );
    }
}

#[derive(Clone)]
#[must_use = "call `show` to add the slider"]
pub struct RangeSlider {
    values: [Val<f32>; 2],
    on_change: Option<Rc<dyn Fn(f32, f32)>>,
    look: Look,
}

impl RangeSlider {
    pub fn new(start: impl Into<Val<f32>>, end: impl Into<Val<f32>>) -> Self {
        Self { values: [start.into(), end.into()], on_change: None, look: Look::new() }
    }

    look!();

    pub fn on_change(mut self, f: impl Fn(f32, f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui, [None, None]));
    }

    #[track_caller]
    pub fn show_with(
        self,
        ui: &mut Ui<'_>,
        start: impl FnOnce(&mut Ui<'_>),
        end: impl FnOnce(&mut Ui<'_>),
    ) {
        ui.component(|ui| self.build(ui, [Some(Box::new(start)), Some(Box::new(end))]));
    }

    fn build(self, ui: &mut Ui<'_>, thumbs: [Option<Slot<'_>>; 2]) {
        let Self { values: [start, end], on_change, look } = self;
        let slider = Base::new(ui, look);
        let (scale, rail) = (slider.look.scale, slider.rail);
        let values = move || {
            let (start, end) = (start.get(), end.get());
            [start.min(end), start.max(end)]
        };
        let choose = on_change.map(|f| -> Rc<dyn Fn(usize, f32)> {
            let values = values.clone();
            Rc::new(move |i, value| {
                let old = untracked(&values);
                let mut new = old;
                new[i] = scale.closest(value);
                new[i] = if i == 0 { new[0].min(old[1]) } else { new[1].max(old[0]) };
                if new != old {
                    f(new[0], new[1]);
                }
            })
        });

        let drag = ui.interaction();
        let active = ui.remember(|| 0);
        let mut modifier = slider.look.modifier.clone().touch_target();
        if let Some(choose) = choose.clone().filter(|_| slider.look.enabled) {
            let distances = {
                let values = values.clone();
                move |at: Point| {
                    let rail = rail.peek();
                    let at = rail.along(at) - rail.thumb / 2.0;
                    untracked(&values).map(|value| at - rail.place(&scale, value))
                }
            };
            let nearest = |[to_start, to_end]: [f32; 2]| {
                if to_start.abs() == to_end.abs() {
                    (to_start >= 0.0) as usize
                } else {
                    (to_end.abs() < to_start.abs()) as usize
                }
            };
            let from = distances.clone();
            ui.watch(move || {
                if drag.is_pressed()
                    && let Some(at) = drag.with_presses(|presses| Some(presses.last()?.position))
                {
                    active.set(nearest(from(at)));
                }
            });

            let open = ui.remember(|| None::<Point>);
            let (start, stop) = (choose.clone(), choose.clone());
            let end = slider.end.clone();
            let input = Drag::new(slider.direction.axis(), move |event| {
                let rail = rail.peek();
                if let Some(at) = open.peek() {
                    let way = rail.along(event.position) - rail.along(at);
                    if way.abs() < CLEAR {
                        return;
                    }
                    active.set((way > 0.0) as usize);
                    open.set(None);
                }
                choose(active.peek(), rail.value_at(&scale, event.position));
            });
            let input = input
                .starts_on_press()
                .interaction(drag)
                .on_start(move |at| {
                    let distances = distances(at);
                    active.set(nearest(distances));
                    let is_open = distances.iter().all(|distance| distance.abs() < CLOSE);
                    open.set(is_open.then_some(at));
                    if !is_open {
                        start(active.peek(), rail.peek().value_at(&scale, at));
                    }
                })
                .on_end(move |_| {
                    if let Some(at) = open.peek() {
                        stop(active.peek(), rail.peek().value_at(&scale, at));
                        open.set(None);
                    }
                    end();
                });
            modifier = modifier.draggable(input);
        }

        let focus = [ui.interaction(), ui.interaction()];
        let (this, shown) = (slider.clone(), values.clone());
        let modifier = modifier.draw_behind(move |c| {
            let (rail, [start, end]) = (rail.get(), shown());
            let low = this.gap(c, rail, start, focus[0]);
            let high = this.gap(c, rail, end, focus[1]);
            this.paint_track(c, rail, Some(low), high);
        });
        let this = slider.clone();
        ui.layout(
            modifier,
            move |cx: &mut MeasureCx<'_>, c| this.arrange(cx, c),
            |ui| {
                let names = [Label::RangeStart, Label::RangeEnd];
                for (i, (name, thumb)) in names.into_iter().zip(thumbs).enumerate() {
                    let name = ui.label(name);
                    let label = match &slider.look.label {
                        Some(label) => format!("{label}, {name}").into(),
                        None => name.into(),
                    };
                    let choose =
                        choose.clone().map(|f| -> Rc<dyn Fn(f32)> { Rc::new(move |v| f(i, v)) });
                    let shown = values.clone();
                    let read = move || {
                        let values = shown();
                        if i == 0 {
                            [values[0], scale.min, values[1]]
                        } else {
                            [values[1], values[0], scale.max]
                        }
                    };
                    let modifier =
                        slider.operable(Modifier::new(), Some(label), focus[i], read, choose);
                    let held = move || {
                        let pressed = drag.is_pressed() || drag.is_dragged();
                        pressed && active.get() == i || focus[i].is_focus_visible()
                    };
                    let values = values.clone();
                    let value = Val::new(move || values()[i]);
                    slider.thumb(ui, modifier, focus[i], value, held, thumb);
                }
            },
        );
    }
}

#[derive(Clone)]
struct Base {
    look: Rc<Look>,
    direction: Direction,
    paints: Paints,
    has_ring: bool,
    rail: State<Rail>,
    end: Rc<dyn Fn()>,
}

impl Base {
    #[track_caller]
    fn new(ui: &mut Ui<'_>, look: Look) -> Self {
        let theme = ui.theme();
        let natural = if ui.is_rtl() { Direction::Left } else { Direction::Right };
        let colors = look.colors.unwrap_or_else(|| SliderColors::new(&theme.colors));
        Self {
            direction: look.direction.unwrap_or(natural),
            paints: colors.pick(look.enabled),
            has_ring: theme.feedback.ring.is_some(),
            rail: ui.remember(Rail::default),
            end: look.on_change_end.clone().unwrap_or_else(|| Rc::new(|| {})),
            look: Rc::new(look),
        }
    }

    fn operable(
        &self,
        modifier: Modifier,
        label: Option<Rc<str>>,
        interaction: Interaction,
        read: impl Fn() -> [f32; 3] + Clone + 'static,
        choose: Option<Rc<dyn Fn(f32)>>,
    ) -> Modifier {
        let (scale, direction) = (self.look.scale, self.direction);
        let choose = choose.filter(|_| self.look.enabled);
        let (this, value, set) = (self.clone(), read.clone(), choose.clone());
        let modifier = modifier.semantics(Val::new(move || {
            let [value, min, max] = value();
            let mut semantics = Semantics::role(Role::Slider)
                .range(value.max(min).min(max), min, max)
                .step(if scale.steps > 0 { scale.interval() } else { 0.0 })
                .disabled(!this.look.enabled);
            semantics.label = label.clone();
            semantics.value = match &this.look.value_label {
                Some(text) => Some(text(value).into()),
                None if scale.min < 0.0 => {
                    Some(((value * 100.0).round() / 100.0).to_string().into())
                }
                None => None,
            };
            let Some(set) = set.clone() else { return semantics };
            let end = this.end.clone();
            semantics.on_set(move |new| {
                set(new);
                end();
            })
        }));
        let Some(choose) = choose else { return modifier };
        let end = self.end.clone();
        modifier.focusable(interaction).on_key(move |event| {
            let [value, ..] = read();
            let Some(new) = scale.after_key(event.key, value, direction) else { return false };
            if event.pressed {
                choose(new);
            } else {
                end();
            }
            true
        })
    }

    fn arrange(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let (look, axis) = (&self.look, self.direction.axis());
        let [along, across] = look.thumb_size.map(|v| cx.round(v));
        let thickness = cx.round(look.track_size);
        let (least, most, ..) = c.along(axis);
        let length = if most.is_finite() { most } else { least.max(along) };
        let size = c.constrain(axis.size(length, across.max(thickness)));
        let (length, breadth) = (axis.main(size), axis.cross(size));

        let space = cx.round(RING_SPACE);
        let low = if self.direction.is_reversed() { length - along } else { 0.0 };
        let at = axis.point(low - space, (breadth - across) / 2.0 - space);
        let thumb = axis.size(along + 2.0 * space, across + 2.0 * space);
        for i in 0..cx.len() {
            cx.measure(i, Constraints::fixed(thumb));
            cx.place(i, at.x, at.y);
        }
        if !cx.is_intrinsic() {
            let length = (length - along).max(0.0);
            let corner = look.track_corner.unwrap_or(f32::INFINITY);
            self.rail.set(Rail {
                direction: self.direction,
                size,
                thumb: along,
                start: cx.round(along / 2.0),
                length,
                side: cx.round((breadth - thickness) / 2.0),
                thickness,
                corner: corner.min(thickness / 2.0).min(length / 2.0),
            });
        }
        size
    }

    fn gap(&self, c: &Canvas<'_>, rail: Rail, value: f32, focus: Interaction) -> [f32; 2] {
        let has_ring = self.has_ring && focus.is_focus_visible();
        let gap = self.look.gap + if has_ring { RING_SPACE } else { 0.0 };
        let half = rail.thumb / 2.0;
        let middle = c.round(rail.place(&self.look.scale, value)) + half;
        let reach = if gap > 0.0 { half + c.round(gap) } else { 0.0 };
        [middle - reach, middle + reach]
    }

    fn paint_track(&self, c: &mut Canvas<'_>, rail: Rail, low: Option<[f32; 2]>, high: [f32; 2]) {
        let look = &*self.look;
        let (outside, inside) = (rail.corner, look.inside_corner);
        let [first, last] = [rail.start, rail.start + rail.length];
        let ends = [first + rail.corner, last - rail.corner];
        let is_oldest = look.track_corner.is_none() && look.direction.is_none() && !look.centered;
        let is_strict = is_oldest || look.scale.steps > 0;

        let mut part = |from: f32, to: f32, corners: [f32; 2], filled: bool, end: Option<f32>| {
            if to - from <= if is_strict { corners[0].max(corners[1]) } else { 0.0 } {
                return;
            }
            let [track, top] = if filled { self.paints.active } else { self.paints.inactive };
            c.fill_rrect(rail.part(from, to), rail.radii(corners), &Brush::Solid(track));

            let icons = &look.icons[filled as usize];
            let count = icons.iter().flatten().count() as f32;
            let has_space = to - from >= count * look.icon_size + 2.0 * ICON_PADDING;
            let inset = ICON_PADDING + look.icon_size / 2.0;
            let icons = icons.iter().zip([from + inset, to - inset]);
            let icons = icons.filter_map(|(icon, at)| Some((icon.as_ref()?, at)));
            let icons = icons.filter(|_| has_space);

            let mut dot = |at: f32, size: f32, color: Color| {
                let is_covered =
                    |(_, icon): (&IconData, f32)| (icon - at).abs() < (look.icon_size + size) / 2.0;
                let is_inside = at - size / 4.0 > from && at + size / 4.0 < to;
                if is_inside && !icons.clone().any(is_covered) {
                    let center = rail.part(at, at).center();
                    fill_circle(c, center, size / 2.0, &Brush::Solid(color));
                }
            };
            if look.scale.steps > 0 && look.tick_size > 0.0 {
                let skipped = look.stop_indicator as usize;
                let intervals = look.scale.intervals();
                for i in skipped * low.is_some() as usize..=intervals - skipped {
                    let way = i as f32 / intervals as f32;
                    dot(ends[0] + (ends[1] - ends[0]) * way, look.tick_size, top);
                }
            }
            if let Some(end) = end.filter(|_| look.stop_indicator) {
                dot(end, t::STOP_INDICATOR_SIZE, self.paints.active[0]);
            }

            for (icon, at) in icons {
                let center = rail.part(at, at).center();
                let bounds = Rect::from_center_size(center, Size::square(look.icon_size));
                c.within(bounds, |c| draw_icon(c, icon, top));
            }
        };
        match low {
            None => part(first, high[0], [outside, inside], true, None),
            Some(low) => {
                part(first, low[0], [outside, inside], false, Some(ends[0]));
                part(low[1], high[0], [inside, inside], true, None);
            }
        }
        part(high[1], last, [inside, outside], false, Some(ends[1]));
    }

    fn thumb(
        &self,
        ui: &mut Ui<'_>,
        modifier: Modifier,
        interaction: Interaction,
        value: Val<f32>,
        held: impl Fn() -> bool + Clone + 'static,
        content: Option<Slot<'_>>,
    ) {
        let (rail, scale, shown) = (self.rail, self.look.scale, value.clone());
        let offset = Val::new(move || {
            let rail = rail.get();
            let way = rail.place(&scale, shown.get());
            match rail.direction {
                Direction::Right | Direction::Left => Point::new(way, 0.0),
                Direction::Down => Point::new(0.0, way),
                Direction::Up => Point::new(0.0, -way),
            }
        });
        let mut modifier = Modifier::new().offset(offset).then(modifier);
        if self.look.enabled {
            modifier = modifier.hoverable(interaction).cursor(CursorIcon::Pointer);
        }
        let theme = ui.theme();
        modifier = focus_ring(modifier, ui, &theme, interaction, &Shape::PILL.into());
        modifier = modifier.padding_all(RING_SPACE);
        if content.is_none() {
            let (axis, brush) = (self.direction.axis(), Brush::Solid(self.paints.thumb));
            let is_narrow = held.clone();
            modifier = modifier.draw_behind(move |c| {
                let size = c.size();
                let along = axis.main(size);
                let width = if is_narrow() { c.round(along / 2.0) } else { along };
                let origin = axis.point(c.round((along - width) / 2.0), 0.0);
                let bar = Rect::from_origin_size(origin, axis.size(width, axis.cross(size)));
                c.fill_rrect(bar, Radii::FULL, &brush);
            });
        }
        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, |ui| {
            if let Some(content) = content {
                content(ui);
            }
            if let Some(text) = self.look.value_label.clone() {
                let stays = self.look.persistent_label;
                let visible = move || stays || held() || interaction.is_hovered();
                value_label(ui, self.direction.axis(), visible, move || text(value.get()).into());
            }
        });
    }
}

fn value_label(
    ui: &mut Ui<'_>,
    axis: Axis,
    visible: impl Fn() -> bool + 'static,
    text: impl Fn() -> Rc<str> + Clone + 'static,
) {
    let visible = ui.derive(visible);
    ui.scope(move |ui| {
        let theme = ui.theme();
        let (enter, exit) = (theme.motion.fast_spatial, theme.motion.fast_effects);
        let text = text.clone();
        ui.presence(visible.get(), enter, exit, |ui, progress| {
            let layer = Val::new(move || {
                let t = progress.get();
                let scale = LABEL_CLOSED_SCALE + (1.0 - LABEL_CLOSED_SCALE) * t;
                Layer { alpha: t.min(1.0), ..Layer::scale(scale) }
            });
            let container = theme.color(t::VALUE_INDICATOR_CONTAINER_COLOR);
            let modifier = Modifier::new()
                .layer(layer)
                .background(container, Shape::PILL)
                .min_size(LABEL_SIZE.width, LABEL_SIZE.height)
                .padding_xy(LABEL_PADDING, 0.0)
                .wrap(Align::CENTER);
            let text = ui.derive(text);
            let popup = Popup::new(move |p| {
                let position = match axis {
                    Axis::Horizontal => TooltipPosition::Above,
                    Axis::Vertical if p.rtl => TooltipPosition::End,
                    Axis::Vertical => TooltipPosition::Start,
                };
                position.place(p, t::VALUE_INDICATOR_ACTIVE_BOTTOM_SPACE)
            });
            let popup = popup.inert(true);
            popup.show(ui, modifier, |ui| {
                ui.scope(move |ui| {
                    Text::new(text.get())
                        .style(t::VALUE_INDICATOR_LABEL_LABEL_TEXT_FONT)
                        .color(ui.theme().color(t::VALUE_INDICATOR_LABEL_LABEL_TEXT_COLOR))
                        .no_wrap()
                        .show(ui);
                });
            });
        });
    });
}
