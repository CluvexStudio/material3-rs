use std::ops::RangeInclusive;
use std::rc::Rc;

use material3_locale::Label;
use material3_tokens::slider as t;
use material3_ui::{
    Align, Axis, Brush, Canvas, Color, Constraints, CursorIcon, Drag, Interaction, Layer,
    MeasureCx, Modifier, Point, Popup, Radii, Rect, Role, Semantics, Shape, Size, Stack, State, Ui,
    Val, untracked,
};

use crate::color::ColorScheme;
use crate::icon::ToIcon;
use crate::ripple::focus_ring;
use crate::setters::Slot;
use crate::slider_track::{Direction, Paints, Rail, SliderTrack, TrackLook};
use crate::text::Text;
use crate::theme::Material;
use crate::tooltip::TooltipPosition;

const RING_SPACE: f32 = 4.0;

const LABEL_SIZE: Size = Size::new(48.0, 44.0);
const LABEL_PADDING: f32 = 12.0;
const LABEL_CLOSED_SCALE: f32 = 0.8;

const CLOSE: f32 = 8.0;
const CLEAR: f32 = 3.0;

/// The colors of a [`Slider`] or a [`RangeSlider`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderColors {
    /// The color of the thumb.
    pub thumb: Color,
    /// The color of the active part of the track, and of the dot at the end of the track.
    pub active_track: Color,
    /// The color of the ticks and the icons on the active part of the track.
    pub active_tick: Color,
    /// The color of the inactive part of the track.
    pub inactive_track: Color,
    /// The color of the ticks and the icons on the inactive part of the track.
    pub inactive_tick: Color,
    /// The color of the thumb if the slider is disabled.
    pub disabled_thumb: Color,
    /// The color of the active part of the track if the slider is disabled.
    pub disabled_active_track: Color,
    /// The color of the ticks and the icons on the active part if the slider is disabled.
    pub disabled_active_tick: Color,
    /// The color of the inactive part of the track if the slider is disabled.
    pub disabled_inactive_track: Color,
    /// The color of the ticks and the icons on the inactive part if the slider is disabled.
    pub disabled_inactive_tick: Color,
}

impl SliderColors {
    /// Returns the default colors in the color scheme `c`.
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

    fn pick(&self, enabled: bool) -> (Color, Paints) {
        if enabled {
            let active = [self.active_track, self.active_tick];
            let inactive = [self.inactive_track, self.inactive_tick];
            (self.thumb, Paints { active, inactive })
        } else {
            let active = [self.disabled_active_track, self.disabled_active_tick];
            let inactive = [self.disabled_inactive_track, self.disabled_inactive_tick];
            (self.disabled_thumb, Paints { active, inactive })
        }
    }
}

#[derive(Clone)]
struct Look {
    modifier: Modifier,
    label: Option<Rc<str>>,
    enabled: bool,
    on_change_end: Option<Rc<dyn Fn()>>,
    value_label: Option<Rc<dyn Fn(f32) -> String>>,
    persistent_label: bool,
    colors: Option<SliderColors>,
    direction: Option<Direction>,
    centered: bool,
    track_size: f32,
    track_corner: Option<f32>,
    thumb_size: [f32; 2],
    track: TrackLook,
    draw_track: Option<Rc<dyn Fn(&mut Canvas<'_>, SliderTrack<'_>)>>,
}

impl Look {
    fn new() -> Self {
        Self {
            modifier: Modifier::new(),
            label: None,
            enabled: true,
            on_change_end: None,
            value_label: None,
            persistent_label: false,
            colors: None,
            direction: None,
            centered: false,
            track_size: t::INACTIVE_TRACK_HEIGHT,
            track_corner: None,
            thumb_size: [t::HANDLE_WIDTH, t::HANDLE_HEIGHT],
            track: TrackLook::new(),
            draw_track: None,
        }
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

        /// Sets whether the component reacts to input. The default is `true`.
        pub fn enabled(mut self, enabled: bool) -> Self {
            self.look.enabled = enabled;
            self
        }

        /// Sets the smallest and the largest value. The default is `0.0..=1.0`.
        #[doc(alias = "valueRange")]
        #[doc(alias = "trackRange")]
        pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
            (self.look.track.scale.min, self.look.track.scale.max) = range.into_inner();
            self
        }

        /// Sets the number of values between the smallest and the largest one that can be chosen.
        ///
        /// They are evenly spaced and marked with ticks. The default is 0, which allows every
        /// value.
        pub fn steps(mut self, steps: usize) -> Self {
            self.look.track.scale.steps = steps;
            self
        }

        /// Calls `f` when a change is complete, for example when the thumb is released.
        #[doc(alias = "onValueChangeFinished")]
        pub fn on_change_end(mut self, f: impl Fn() + 'static) -> Self {
            self.look.on_change_end = Some(Rc::new(f));
            self
        }

        /// Shows the value in a bubble next to the thumb while it is hovered, focused or dragged.
        ///
        /// `text` turns the value into the text, which screen readers also announce.
        pub fn value_label(mut self, text: impl Fn(f32) -> String + 'static) -> Self {
            self.look.value_label = Some(Rc::new(text));
            self
        }

        /// Keeps the bubble of [`value_label`](Self::value_label) visible at all times.
        #[doc(alias = "isPersistent")]
        pub fn persistent_label(mut self) -> Self {
            self.look.persistent_label = true;
            self
        }

        /// Makes the slider vertical, with the smallest value at the bottom.
        #[doc(alias = "VerticalSlider")]
        pub fn vertical(mut self) -> Self {
            self.look.direction = Some(Direction::Up);
            self
        }

        /// Makes the slider vertical, with the smallest value at the top.
        #[doc(alias = "topToBottom")]
        pub fn vertical_down(mut self) -> Self {
            self.look.direction = Some(Direction::Down);
            self
        }

        /// Sets the colors. By default they follow from the theme.
        pub fn colors(mut self, colors: SliderColors) -> Self {
            self.look.colors = Some(colors);
            self
        }

        /// Sets the thickness of the track in dp. The default is 16.
        pub fn track_size(mut self, size: f32) -> Self {
            self.look.track_size = size;
            self
        }

        /// Sets the radius of the corners at the ends of the track in dp. By default the ends are
        /// round.
        #[doc(alias = "trackCornerSize")]
        pub fn track_corner(mut self, radius: f32) -> Self {
            self.look.track_corner = Some(radius);
            self
        }

        /// Sets the radius of the corners next to the thumb in dp. The default is 2.
        #[doc(alias = "trackInsideCornerSize")]
        pub fn inside_corner(mut self, radius: f32) -> Self {
            self.look.track.inside_corner = radius;
            self
        }

        /// Sets the space between the thumb and the track in dp. The default is 6.
        #[doc(alias = "thumbTrackGapSize")]
        pub fn gap(mut self, gap: f32) -> Self {
            self.look.track.gap = gap;
            self
        }

        /// Sets the size of the thumb along the track and across it, in dp. The default is 4 by 44.
        pub fn thumb_size(mut self, along: f32, across: f32) -> Self {
            self.look.thumb_size = [along, across];
            self
        }

        /// Sets the diameter of the ticks in dp. The default is 4. With 0 there are no ticks.
        #[doc(alias = "drawTick")]
        pub fn tick_size(mut self, size: f32) -> Self {
            self.look.track.tick_size = size;
            self
        }

        /// Sets whether a dot marks the end of the inactive track. The default is `true`.
        #[doc(alias = "drawStopIndicator")]
        pub fn stop_indicator(mut self, visible: bool) -> Self {
            self.look.track.stop_indicator = visible;
            self
        }

        /// Draws the track with `draw` instead of the usual one. See [`SliderTrack`].
        #[doc(alias = "SliderState")]
        #[doc(alias = "RangeSliderState")]
        pub fn track(mut self, draw: impl Fn(&mut Canvas<'_>, SliderTrack<'_>) + 'static) -> Self {
            self.look.draw_track = Some(Rc::new(draw));
            self
        }
    };
}

/// A slider for choosing a value from a range.
///
/// The arrow keys move the value by one step, or by a hundredth of the range if there are no steps.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let volume = ui.remember(|| 30.0);
/// Slider::new(volume)
///     .label("Volume")
///     .range(0.0..=100.0)
///     .value_label(|volume| format!("{volume:.0} %"))
///     .on_change(move |value| volume.set(value))
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the slider"]
pub struct Slider {
    value: Val<f32>,
    on_change: Option<Rc<dyn Fn(f32)>>,
    interaction: Option<Interaction>,
    look: Look,
}

impl Slider {
    /// Creates a slider with the current value. A value outside the range is shown at its nearest
    /// end.
    pub fn new(value: impl Into<Val<f32>>) -> Self {
        Self { value: value.into(), on_change: None, interaction: None, look: Look::new() }
    }

    look!();

    /// Calls `f` with the new value when the user changes it.
    pub fn on_change(mut self, f: impl Fn(f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Reports presses, hovering, dragging and focus to `interaction`, so that others can follow
    /// them.
    pub fn interaction(mut self, interaction: Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }

    /// Starts the active part of the track in the middle instead of at the smallest value.
    #[doc(alias = "CenteredTrack")]
    pub fn centered(mut self) -> Self {
        self.look.centered = true;
        self
    }

    /// Sets the icons at the start and the end of the active part of the track.
    ///
    /// They are hidden while the part is too short for them.
    pub fn active_icons(mut self, start: impl ToIcon, end: impl ToIcon) -> Self {
        self.look.track.icons[1] = [start.to_icon(), end.to_icon()];
        self
    }

    /// Sets the icons at the start and the end of the inactive part of the track.
    ///
    /// They are hidden while the part is too short for them.
    pub fn inactive_icons(mut self, start: impl ToIcon, end: impl ToIcon) -> Self {
        self.look.track.icons[0] = [start.to_icon(), end.to_icon()];
        self
    }

    /// Sets the size of the icons on the track in dp. The default is 20.
    pub fn icon_size(mut self, size: f32) -> Self {
        self.look.track.icon_size = size;
        self
    }

    /// Adds the slider to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui, None));
    }

    /// Adds the slider with your own content instead of the thumb.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, thumb: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, Some(Box::new(thumb))));
    }

    fn build(self, ui: &mut Ui<'_>, thumb: Option<Slot<'_>>) {
        let Self { value, on_change, interaction, look } = self;
        let interaction = interaction.unwrap_or_else(|| ui.interaction());
        let slider = Base::new(ui, look);
        let (scale, rail) = (slider.look.track.scale, slider.rail);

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
            let at = rail.place(&scale, value);
            let thumb = this.gap(c, rail, at, interaction);
            if !this.look.centered {
                return this.draw_track(c, rail, [0.0, at], None, thumb);
            }
            let middle = c.round(rail.start + rail.length / 2.0) - rail.start;
            let gap = c.round(this.look.track.gap);
            let fraction = scale.fraction(value);
            let (low, high) = if fraction < 0.5 {
                (thumb, [middle, middle + gap])
            } else if fraction > 0.5 {
                ([middle - gap, middle], thumb)
            } else {
                (thumb, thumb)
            };
            let half = rail.length / 2.0;
            this.draw_track(c, rail, [at.min(half), at.max(half)], Some(low), high);
        });
        let this = slider.clone();
        ui.layout(
            modifier,
            move |cx: &mut MeasureCx<'_>, c| this.arrange(cx, c),
            |ui| slider.thumb(ui, Modifier::new(), interaction, value, thumb),
        );
    }
}

/// A slider with two thumbs for choosing the start and the end of a range.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let (low, high) = (ui.remember(|| 20.0), ui.remember(|| 65.0));
/// RangeSlider::new(low, high)
///     .label("Price")
///     .range(0.0..=100.0)
///     .on_change(move |start, end| {
///         low.set(start);
///         high.set(end);
///     })
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the slider"]
pub struct RangeSlider {
    values: [Val<f32>; 2],
    on_change: Option<Rc<dyn Fn(f32, f32)>>,
    interactions: Option<[Interaction; 2]>,
    look: Look,
}

impl RangeSlider {
    /// Creates a slider with the current values. They are swapped if `start` is larger than `end`.
    pub fn new(start: impl Into<Val<f32>>, end: impl Into<Val<f32>>) -> Self {
        let values = [start.into(), end.into()];
        Self { values, on_change: None, interactions: None, look: Look::new() }
    }

    look!();

    /// Calls `f` with the new start and end when the user changes one of them.
    pub fn on_change(mut self, f: impl Fn(f32, f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Reports presses, hovering, dragging and focus of the two thumbs, so that others can follow
    /// them.
    #[doc(alias = "startThumbInteractionSource")]
    #[doc(alias = "endThumbInteractionSource")]
    pub fn interactions(mut self, start: Interaction, end: Interaction) -> Self {
        self.interactions = Some([start, end]);
        self
    }

    /// Adds the slider to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui, [None, None]));
    }

    /// Adds the slider with your own content instead of the two thumbs.
    #[track_caller]
    pub fn show_with(
        self,
        ui: &mut Ui<'_>,
        start: impl FnOnce(&mut Ui<'_>),
        end: impl FnOnce(&mut Ui<'_>),
    ) {
        ui.component(|ui| self.build(ui, [Some(Box::new(start)), Some(Box::new(end))]));
    }

    fn build(self, ui: &mut Ui<'_>, contents: [Option<Slot<'_>>; 2]) {
        let Self { values: [start, end], on_change, interactions, look } = self;
        let thumbs = interactions.unwrap_or_else(|| [ui.interaction(), ui.interaction()]);
        let slider = Base::new(ui, look);
        let (scale, rail) = (slider.look.track.scale, slider.rail);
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

        let (drag, active) = (ui.interaction(), ui.remember(|| 0));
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

        ui.watch(move || {
            for (i, thumb) in thumbs.into_iter().enumerate() {
                thumb.follow(drag, active.get() == i);
            }
        });
        let (this, shown) = (slider.clone(), values.clone());
        let modifier = modifier.draw_behind(move |c| {
            let rail = rail.get();
            let active = shown().map(|value| rail.place(&scale, value));
            let [low, high] = [0, 1].map(|i| this.gap(c, rail, active[i], thumbs[i]));
            this.draw_track(c, rail, active, Some(low), high);
        });
        let this = slider.clone();
        ui.layout(
            modifier,
            move |cx: &mut MeasureCx<'_>, c| this.arrange(cx, c),
            |ui| {
                let names = [Label::RangeStart, Label::RangeEnd];
                for (i, (name, content)) in names.into_iter().zip(contents).enumerate() {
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
                        slider.operable(Modifier::new(), Some(label), thumbs[i], read, choose);
                    let values = values.clone();
                    let value = Val::new(move || values()[i]);
                    slider.thumb(ui, modifier, thumbs[i], value, content);
                }
            },
        );
    }
}

#[derive(Clone)]
struct Base {
    look: Rc<Look>,
    direction: Direction,
    thumb: Color,
    has_ring: bool,
    rail: State<Rail>,
    end: Rc<dyn Fn()>,
}

impl Base {
    #[track_caller]
    fn new(ui: &mut Ui<'_>, mut look: Look) -> Self {
        let theme = ui.theme();
        let natural = if ui.is_rtl() { Direction::Left } else { Direction::Right };
        let colors = look.colors.unwrap_or_else(|| SliderColors::new(&theme.colors));
        let (thumb, paints) = colors.pick(look.enabled);
        let is_oldest = look.track_corner.is_none() && look.direction.is_none() && !look.centered;
        look.track.paints = paints;
        look.track.is_strict = is_oldest || look.track.scale.steps > 0;
        Self {
            direction: look.direction.unwrap_or(natural),
            thumb,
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
        let (scale, direction) = (self.look.track.scale, self.direction);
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

    fn gap(&self, c: &Canvas<'_>, rail: Rail, at: f32, focus: Interaction) -> [f32; 2] {
        let has_ring = self.has_ring && focus.is_focus_visible();
        let gap = self.look.track.gap + if has_ring { RING_SPACE } else { 0.0 };
        let half = rail.thumb / 2.0;
        let middle = c.round(at) + half - rail.start;
        let reach = if gap > 0.0 { half + c.round(gap) } else { 0.0 };
        [middle - reach, middle + reach]
    }

    fn draw_track(
        &self,
        c: &mut Canvas<'_>,
        rail: Rail,
        active: [f32; 2],
        low: Option<[f32; 2]>,
        high: [f32; 2],
    ) {
        let track = SliderTrack { look: &self.look.track, rail, active, low, high };
        match &self.look.draw_track {
            Some(draw) => draw(c, track),
            None => track.draw(c),
        }
    }

    fn thumb(
        &self,
        ui: &mut Ui<'_>,
        modifier: Modifier,
        interaction: Interaction,
        value: Val<f32>,
        content: Option<Slot<'_>>,
    ) {
        let is_held = move || {
            let i = interaction;
            i.is_pressed() || i.is_dragged() || i.is_focus_visible()
        };
        let (rail, scale, shown) = (self.rail, self.look.track.scale, value.clone());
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
            let (axis, brush) = (self.direction.axis(), Brush::Solid(self.thumb));
            modifier = modifier.draw_behind(move |c| {
                let size = c.size();
                let along = axis.main(size);
                let width = if is_held() { c.round(along / 2.0) } else { along };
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
                let visible = move || stays || is_held() || interaction.is_hovered();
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
