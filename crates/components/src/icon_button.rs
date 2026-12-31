use std::rc::Rc;

use material3_tokens::{
    ShapeKey, filled_icon_button, filled_tonal_icon_button, icon_button_large, icon_button_medium,
    icon_button_small, icon_button_x_large, icon_button_x_small, outlined_icon_button,
    standard_icon_button,
};
use material3_ui::{Align, Color, Interaction, Modifier, Shape, Stack, Ui, Val};

use crate::button::{
    ButtonColors, ButtonShapes, ButtonSize, Toggling, button_outline, button_semantics,
    button_shape, toggling_click,
};
use crate::color::ColorScheme;
use crate::icon::{IconSource, ToIcon};
use crate::setters::setters;
use crate::surface::Surface;
use crate::theme::{Content, Material};
use crate::tooltip::Tooltip;

/// The look of an [`IconButton`], which shows how important its action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonStyle {
    /// Only the icon, without a container.
    Standard,
    /// A solid container in the primary color, for the most important action.
    Filled,
    /// A container in a softer color, between [`Filled`](Self::Filled) and
    /// [`Outlined`](Self::Outlined).
    Tonal,
    /// A border without a container.
    Outlined,
}

/// The width of an [`IconButton`] in relation to its height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconButtonWidth {
    /// Narrower than high.
    Narrow,
    /// As wide as high.
    #[default]
    Uniform,
    /// Wider than high.
    Wide,
}

struct Metrics {
    height: f32,
    icon_size: f32,
    space: [f32; 3],
    outline: f32,
    round: ShapeKey,
    square: ShapeKey,
    pressed: ShapeKey,
    round_checked: ShapeKey,
    square_checked: ShapeKey,
}

fn metrics(size: ButtonSize) -> Metrics {
    macro_rules! metrics {
        ($t:ident) => {
            Metrics {
                height: $t::CONTAINER_HEIGHT,
                icon_size: $t::ICON_SIZE,
                space: [
                    $t::NARROW_LEADING_SPACE + $t::NARROW_TRAILING_SPACE,
                    $t::DEFAULT_LEADING_SPACE + $t::DEFAULT_TRAILING_SPACE,
                    $t::WIDE_LEADING_SPACE + $t::WIDE_TRAILING_SPACE,
                ],
                outline: $t::OUTLINED_OUTLINE_WIDTH,
                round: $t::CONTAINER_SHAPE_ROUND,
                square: $t::CONTAINER_SHAPE_SQUARE,
                pressed: $t::PRESSED_CONTAINER_SHAPE,
                round_checked: $t::SELECTED_CONTAINER_SHAPE_ROUND,
                square_checked: $t::SELECTED_CONTAINER_SHAPE_SQUARE,
            }
        };
    }
    match size {
        ButtonSize::ExtraSmall => metrics!(icon_button_x_small),
        ButtonSize::Small => metrics!(icon_button_small),
        ButtonSize::Medium => metrics!(icon_button_medium),
        ButtonSize::Large => metrics!(icon_button_large),
        ButtonSize::ExtraLarge => metrics!(icon_button_x_large),
    }
}

impl IconButtonStyle {
    /// Returns the colors of this style in the color scheme `c`.
    ///
    /// `content` is the color of the icon if the style has no container. `toggle` selects the
    /// colors of buttons that can be switched on and off.
    pub fn colors(self, c: &ColorScheme, content: Val<Color>, toggle: bool) -> ButtonColors {
        macro_rules! filled {
            ($t:ident) => {{
                let (container, content) = if toggle {
                    ($t::UNSELECTED_CONTAINER_COLOR, $t::UNSELECTED_COLOR)
                } else {
                    ($t::CONTAINER_COLOR, $t::COLOR)
                };
                ButtonColors {
                    container: c.get(container).into(),
                    content: c.get(content).into(),
                    disabled_container: c
                        .get($t::DISABLED_CONTAINER_COLOR)
                        .with_alpha($t::DISABLED_CONTAINER_OPACITY)
                        .into(),
                    disabled_content: c
                        .get($t::DISABLED_COLOR)
                        .with_alpha($t::DISABLED_OPACITY)
                        .into(),
                    checked_container: c.get($t::SELECTED_CONTAINER_COLOR).into(),
                    checked_content: c.get($t::SELECTED_COLOR).into(),
                }
            }};
        }
        macro_rules! clear {
            ($t:ident, $checked:expr) => {{
                let disabled = content.clone().map(|c| c.with_alpha($t::DISABLED_OPACITY));
                ButtonColors {
                    container: Color::TRANSPARENT.into(),
                    content,
                    disabled_container: Color::TRANSPARENT.into(),
                    disabled_content: disabled,
                    checked_container: $checked.into(),
                    checked_content: c.get($t::SELECTED_COLOR).into(),
                }
            }};
        }
        match self {
            Self::Filled => filled!(filled_icon_button),
            Self::Tonal => filled!(filled_tonal_icon_button),
            Self::Standard => clear!(standard_icon_button, Color::TRANSPARENT),
            Self::Outlined => {
                clear!(outlined_icon_button, c.get(outlined_icon_button::SELECTED_CONTAINER_COLOR))
            }
        }
    }
}

/// A button with an icon instead of a label.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_favorite = ui.remember(|| false);
/// IconButton::standard(icons::FAVORITE, "Favorite")
///     .checked_icon(icons::FAVORITE.filled())
///     .toggle(is_favorite.get(), move |on| is_favorite.set(on))
///     .tooltip()
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the button"]
pub struct IconButton {
    pub(crate) icon: Option<IconSource>,
    checked_icon: Option<IconSource>,
    pub(crate) label: Rc<str>,
    pub(crate) style: IconButtonStyle,
    pub(crate) size: ButtonSize,
    width: IconButtonWidth,
    square: bool,
    pub(crate) modifier: Modifier,
    pub(crate) enabled: bool,
    pub(crate) on_click: Option<Rc<dyn Fn()>>,
    on_long_click: Option<Rc<dyn Fn()>>,
    long_click_label: Option<Rc<str>>,
    pub(crate) interaction: Option<Interaction>,
    pub(crate) toggle: Option<Toggling>,
    pub(crate) selected: Option<bool>,
    colors: Option<ButtonColors>,
    pub(crate) shapes: Option<ButtonShapes>,
    pub(crate) shape: Option<Shape>,
    has_tooltip: bool,
}

impl IconButton {
    /// Creates a button with the given style and icon. Screen readers announce `label`.
    pub fn new(style: IconButtonStyle, icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self {
            icon: icon.to_icon(),
            checked_icon: None,
            label: label.into(),
            style,
            size: ButtonSize::Small,
            width: IconButtonWidth::Uniform,
            square: false,
            modifier: Modifier::new(),
            enabled: true,
            on_click: None,
            on_long_click: None,
            long_click_label: None,
            interaction: None,
            toggle: None,
            selected: None,
            colors: None,
            shapes: None,
            shape: None,
            has_tooltip: false,
        }
    }

    /// Creates a button without a container. See [`IconButtonStyle::Standard`].
    pub fn standard(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self::new(IconButtonStyle::Standard, icon, label)
    }

    /// Creates a button with a solid container. See [`IconButtonStyle::Filled`].
    #[doc(alias = "FilledIconButton")]
    pub fn filled(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self::new(IconButtonStyle::Filled, icon, label)
    }

    /// Creates a button with a container in a softer color. See [`IconButtonStyle::Tonal`].
    #[doc(alias = "FilledTonalIconButton")]
    pub fn tonal(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self::new(IconButtonStyle::Tonal, icon, label)
    }

    /// Creates a button with a border. See [`IconButtonStyle::Outlined`].
    #[doc(alias = "OutlinedIconButton")]
    pub fn outlined(icon: impl ToIcon, label: impl Into<Rc<str>>) -> Self {
        Self::new(IconButtonStyle::Outlined, icon, label)
    }

    setters!(modifier enabled interaction on_click on_long_click);

    /// Sets the size. The default is [`ButtonSize::Small`].
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the width in relation to the height. The default is [`IconButtonWidth::Uniform`].
    pub fn width(mut self, width: IconButtonWidth) -> Self {
        self.width = width;
        self
    }

    /// Gives the container slightly rounded corners instead of round ends.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// Makes the button switch between on and off.
    ///
    /// `checked` is the current state. `on_change` receives the new state when the button is
    /// clicked, before the function of [`on_click`](Self::on_click) runs.
    #[doc(alias = "IconToggleButton")]
    #[doc(alias = "FilledIconToggleButton")]
    #[doc(alias = "FilledTonalIconToggleButton")]
    #[doc(alias = "OutlinedIconToggleButton")]
    pub fn toggle(mut self, checked: bool, on_change: impl Fn(bool) + 'static) -> Self {
        self.toggle = Some((checked, Rc::new(on_change)));
        self
    }

    /// Marks the button as one choice out of several, and says whether it is the selected one.
    ///
    /// Screen readers announce it like a radio button. [`toggle`](Self::toggle) takes precedence.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Sets the icon that a button shows while it is on. By default the icon stays the same.
    pub fn checked_icon(mut self, icon: impl ToIcon) -> Self {
        self.checked_icon = icon.to_icon();
        self
    }

    /// Sets the colors. By default they follow from the theme and the style.
    pub fn colors(mut self, colors: ButtonColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shapes of the states. By default they follow from the theme and the size.
    pub fn shapes(mut self, shapes: ButtonShapes) -> Self {
        self.shapes = Some(shapes);
        self
    }

    /// Sets one shape for all states. It takes precedence over [`shapes`](Self::shapes).
    pub fn shape(mut self, shape: impl Into<Shape>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Shows the label in a [`Tooltip`], for example while the mouse is over the button.
    pub fn tooltip(mut self) -> Self {
        self.has_tooltip = true;
        self
    }

    pub(crate) fn padding(&self) -> f32 {
        metrics(self.size).space[self.width as usize] / 2.0
    }

    pub(crate) fn is_on(&self) -> Option<bool> {
        self.toggle.as_ref().map(|t| t.0).or(self.selected)
    }

    /// Adds the button to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let checked = self.checked_icon.clone().filter(|_| self.is_on() == Some(true));
        let icon = checked.or(self.icon.clone());
        self.show_with(ui, |ui| ui.icon(icon));
    }

    /// Adds the button with your own content instead of the icon.
    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        if self.has_tooltip {
            let tooltip = Tooltip::new(self.label.clone());
            tooltip.show(ui, |ui| ui.component(|ui| self.build(ui, content)));
        } else {
            ui.component(|ui| self.build(ui, content));
        }
    }

    fn build(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let theme = ui.theme();
        let m = metrics(self.size);
        let enabled = self.enabled;
        let on = self.is_on();
        let checked = on == Some(true);
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());

        let ambient = ui.content_color();
        let colors =
            self.colors.unwrap_or_else(|| self.style.colors(&theme.colors, ambient, on.is_some()));
        let (container, color) = colors.pick(enabled, checked);
        let shape = match self.shape {
            Some(shape) => shape.into(),
            None => {
                let shapes = self.shapes.unwrap_or_else(|| {
                    let (rest, checked) = if self.square {
                        (m.square, m.square_checked)
                    } else {
                        (m.round, m.round_checked)
                    };
                    ButtonShapes {
                        rest: theme.corners(rest),
                        pressed: theme.corners(m.pressed),
                        checked: theme.corners(checked),
                    }
                });
                button_shape(ui, shapes, theme.motion.default_effects, interaction, checked)
            }
        };
        let semantics = button_semantics(&self.toggle, self.selected);
        let mut surface = Surface::new()
            .modifier(self.modifier)
            .color(container)
            .content_color(color)
            .shape(shape)
            .enabled(enabled)
            .interaction(interaction)
            .semantics(semantics.label(self.label))
            .click(toggling_click(self.toggle, self.on_click))
            .long_click(self.on_long_click, self.long_click_label);
        if self.style == IconButtonStyle::Outlined {
            let color = theme.color(outlined_icon_button::OUTLINE_COLOR);
            let faded = color.with_alpha(outlined_icon_button::DISABLED_OPACITY);
            let width = button_outline(ui, &theme, m.outline, checked);
            surface = surface.border(width, if enabled { color } else { faded });
        }
        let (modifier, color) = surface.decorate(ui);
        let width = m.icon_size + m.space[self.width as usize];
        let modifier = modifier.size(width, m.height);
        Stack::new().modifier(modifier).align(Align::CENTER).show(ui, |ui| {
            let ambient = Content { color, style: ui.text_style(), icon_size: m.icon_size };
            ui.provide(ambient, content);
        });
    }
}
