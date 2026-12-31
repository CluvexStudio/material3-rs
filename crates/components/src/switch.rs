use std::rc::Rc;

use material3_tokens::switch as t;
use material3_ui::{
    Align, Axis, Color, Interaction, Modifier, Point, Role, Semantics, Shape, Size, Stack, Ui, Val,
    untracked,
};

use crate::checkbox::control;
use crate::color::ColorScheme;
use crate::dragged::Wishes;
use crate::icon::{IconSource, ToIcon};
use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::setters;
use crate::theme::{Content, Material};

const TRAVEL: f32 = t::TRACK_WIDTH - t::TRACK_HEIGHT;

/// The colors of a [`Switch`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchColors {
    /// The color of the thumb if the switch is on.
    pub checked_thumb: Color,
    /// The color of the track if the switch is on.
    pub checked_track: Color,
    /// The color of the border of the track if the switch is on.
    pub checked_border: Color,
    /// The color of the icon in the thumb if the switch is on.
    pub checked_icon: Color,
    /// The color of the thumb if the switch is off.
    pub unchecked_thumb: Color,
    /// The color of the track if the switch is off.
    pub unchecked_track: Color,
    /// The color of the border of the track if the switch is off.
    pub unchecked_border: Color,
    /// The color of the icon in the thumb if the switch is off.
    pub unchecked_icon: Color,
    /// The color of the thumb if the switch is disabled and on.
    pub disabled_checked_thumb: Color,
    /// The color of the track if the switch is disabled and on.
    pub disabled_checked_track: Color,
    /// The color of the border of the track if the switch is disabled and on.
    pub disabled_checked_border: Color,
    /// The color of the icon in the thumb if the switch is disabled and on.
    pub disabled_checked_icon: Color,
    /// The color of the thumb if the switch is disabled and off.
    pub disabled_unchecked_thumb: Color,
    /// The color of the track if the switch is disabled and off.
    pub disabled_unchecked_track: Color,
    /// The color of the border of the track if the switch is disabled and off.
    pub disabled_unchecked_border: Color,
    /// The color of the icon in the thumb if the switch is disabled and off.
    pub disabled_unchecked_icon: Color,
}

impl SwitchColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        let faded = |key, opacity| c.get(key).with_alpha(opacity).over(c.surface);
        Self {
            checked_thumb: c.get(t::SELECTED_HANDLE_COLOR),
            checked_track: c.get(t::SELECTED_TRACK_COLOR),
            checked_border: Color::TRANSPARENT,
            checked_icon: c.get(t::SELECTED_ICON_COLOR),
            unchecked_thumb: c.get(t::UNSELECTED_HANDLE_COLOR),
            unchecked_track: c.get(t::UNSELECTED_TRACK_COLOR),
            unchecked_border: c.get(t::UNSELECTED_TRACK_OUTLINE_COLOR),
            unchecked_icon: c.get(t::UNSELECTED_ICON_COLOR),
            disabled_checked_thumb: faded(
                t::DISABLED_SELECTED_HANDLE_COLOR,
                t::DISABLED_SELECTED_HANDLE_OPACITY,
            ),
            disabled_checked_track: faded(
                t::DISABLED_SELECTED_TRACK_COLOR,
                t::DISABLED_TRACK_OPACITY,
            ),
            disabled_checked_border: Color::TRANSPARENT,
            disabled_checked_icon: faded(
                t::DISABLED_SELECTED_ICON_COLOR,
                t::DISABLED_SELECTED_ICON_OPACITY,
            ),
            disabled_unchecked_thumb: faded(
                t::DISABLED_UNSELECTED_HANDLE_COLOR,
                t::DISABLED_UNSELECTED_HANDLE_OPACITY,
            ),
            disabled_unchecked_track: faded(
                t::DISABLED_UNSELECTED_TRACK_COLOR,
                t::DISABLED_TRACK_OPACITY,
            ),
            disabled_unchecked_border: faded(
                t::DISABLED_UNSELECTED_TRACK_OUTLINE_COLOR,
                t::DISABLED_TRACK_OPACITY,
            ),
            disabled_unchecked_icon: faded(
                t::DISABLED_UNSELECTED_ICON_COLOR,
                t::DISABLED_UNSELECTED_ICON_OPACITY,
            ),
        }
    }

    fn pick(&self, enabled: bool, on: bool) -> [Color; 4] {
        match (enabled, on) {
            (true, true) => {
                [self.checked_thumb, self.checked_track, self.checked_border, self.checked_icon]
            }
            (true, false) => [
                self.unchecked_thumb,
                self.unchecked_track,
                self.unchecked_border,
                self.unchecked_icon,
            ],
            (false, true) => [
                self.disabled_checked_thumb,
                self.disabled_checked_track,
                self.disabled_checked_border,
                self.disabled_checked_icon,
            ],
            (false, false) => [
                self.disabled_unchecked_thumb,
                self.disabled_unchecked_track,
                self.disabled_unchecked_border,
                self.disabled_unchecked_icon,
            ],
        }
    }
}

/// A switch for a setting that takes effect at once.
///
/// It can be clicked and dragged.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_on = ui.remember(|| true);
/// Switch::new(is_on.get())
///     .label("Wi-Fi")
///     .on_change(move |on| is_on.set(on))
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the switch"]
pub struct Switch {
    on: bool,
    icon: Option<IconSource>,
    modifier: Modifier,
    label: Option<Rc<str>>,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(bool)>>,
    interaction: Option<Interaction>,
    colors: Option<SwitchColors>,
}

impl Switch {
    /// Creates a switch that is on or off.
    pub fn new(on: bool) -> Self {
        Self {
            on,
            icon: None,
            modifier: Modifier::new(),
            label: None,
            enabled: true,
            on_change: None,
            interaction: None,
            colors: None,
        }
    }

    setters!(modifier label enabled interaction on_change);

    /// Sets the icon in the thumb.
    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: SwitchColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds the switch to the interface.
    #[track_caller]
    pub fn show(mut self, ui: &mut Ui<'_>) {
        let icon = self.icon.take();
        ui.component(|ui| {
            self.build(ui, icon.is_some(), |ui| ui.icon(icon));
        });
    }

    /// Adds the switch with your own content in the thumb.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, thumb: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, true, thumb));
    }

    fn build(self, ui: &mut Ui<'_>, has_content: bool, content: impl FnOnce(&mut Ui<'_>)) {
        let theme = ui.theme();
        let motion = theme.motion.fast_spatial;
        let Self { on, enabled, .. } = self;
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
        let colors = self.colors.unwrap_or_else(|| SwitchColors::new(&theme.colors));
        let [thumb, track, border, icon] = colors.pick(enabled, on);

        let position = ui.anchored(on);
        position.set_anchors([(false, 0.0), (true, TRAVEL)]);
        let wishes = Wishes::new(ui, position, on, motion);
        let diameter = move || {
            if interaction.is_pressed() || interaction.is_dragged() {
                t::PRESSED_HANDLE_WIDTH
            } else if on || has_content {
                t::SELECTED_HANDLE_WIDTH
            } else {
                t::UNSELECTED_HANDLE_WIDTH
            }
        };
        let size = ui.anim(untracked(diameter));
        ui.watch(move || size.animate_to(diameter(), motion));

        let mut semantics = Semantics::role(Role::Switch).toggled(on);
        semantics.label = self.label;
        let on_click = self.on_change.clone().map(|f| -> Rc<dyn Fn()> { Rc::new(move || f(!on)) });
        let mut modifier = control(self.modifier, semantics, interaction, enabled, on_click);
        if let Some(on_change) = self.on_change {
            let direction = if ui.is_rtl() { -1.0 } else { 1.0 };
            let drag = position
                .draggable(Axis::Horizontal, ui.is_rtl(), motion)
                .enabled(enabled)
                .interaction(interaction)
                .on_end(move |velocity| {
                    let target = position.release(velocity.x * direction, motion);
                    if target != on {
                        wishes.add();
                        on_change(target);
                    }
                });
            modifier = modifier.draggable(drag);
        }
        let modifier = modifier
            .wrap(Align::CENTER)
            .required_size(t::TRACK_WIDTH, t::TRACK_HEIGHT)
            .border(t::TRACK_OUTLINE_WIDTH, border, Shape::PILL)
            .background(track, Shape::PILL);
        let modifier = focus_ring(modifier, ui, &theme, interaction, &Shape::PILL.into());

        let start = move || t::TRACK_HEIGHT / 2.0 + position.offset() - size.get() / 2.0;
        let halo = Area::Circle(Some(t::STATE_LAYER_SIZE / 2.0));
        let handle = Modifier::new()
            .size_of(Val::new(move || Size::square(size.get())))
            .offset(Val::new(move || Point::new(start(), 0.0)));
        let handle = feedback(handle, &theme, interaction, ui.content_color(), halo)
            .background(thumb, Shape::PILL);
        Stack::new().modifier(modifier).align(Align::CENTER_START).show(ui, |ui| {
            Stack::new().modifier(handle).align(Align::CENTER).show(ui, |ui| {
                let style = ui.text_style();
                let ambient =
                    Content { color: icon.into(), style, icon_size: t::SELECTED_ICON_SIZE };
                ui.provide(ambient, content);
            });
        });
    }
}
