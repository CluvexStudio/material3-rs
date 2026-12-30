use std::rc::Rc;

use material3_tokens::{
    ColorKey, ShapeKey, TypeKey, button_large, button_medium, button_small, button_x_large,
    button_x_small, connected_button_group_small as connected, elevated_button, filled_button,
    filled_tonal_button, outlined_button, text_button,
};
use material3_ui::{
    Arrange, Color, Corners, Insets, Interaction, Modifier, Role, Row, Semantics, Shape, Ui, Val,
};

use crate::color::ColorScheme;
use crate::icon::{IconSource, ToIcon};
use crate::setters::setters;
use crate::surface::{Elevation, Surface};
use crate::text::Text;
use crate::theme::{Content, Material, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    Filled,
    Tonal,
    Elevated,
    Outlined,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ButtonSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ButtonColors {
    pub container: Val<Color>,
    pub content: Val<Color>,
    pub disabled_container: Val<Color>,
    pub disabled_content: Val<Color>,
    pub checked_container: Val<Color>,
    pub checked_content: Val<Color>,
}

impl ButtonColors {
    pub(crate) fn pick(self, enabled: bool, checked: bool) -> (Val<Color>, Val<Color>) {
        match (enabled, checked) {
            (false, _) => (self.disabled_container, self.disabled_content),
            (true, true) => (self.checked_container, self.checked_content),
            (true, false) => (self.container, self.content),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonShapes {
    pub rest: Corners,
    pub pressed: Corners,
    pub checked: Corners,
}

impl ButtonShapes {
    pub fn connected(theme: &Theme, index: usize, count: usize) -> Self {
        let outer = theme.corners(connected::CONTAINER_SHAPE);
        let shape = |inner: f32| {
            let side = |is_end| if is_end { outer } else { Corners::all(inner) };
            Corners::sides(side(index == 0), side(index >= count.saturating_sub(1)))
        };
        Self {
            rest: shape(connected::INNER_CORNER_CORNER_SIZE),
            pressed: shape(connected::PRESSED_INNER_CORNER_CORNER_SIZE),
            checked: outer,
        }
    }

    pub(crate) fn pick(&self, pressed: bool, checked: bool) -> Corners {
        match (pressed, checked) {
            (true, _) => self.pressed,
            (_, true) => self.checked,
            _ => self.rest,
        }
    }
}

pub(crate) struct ButtonMetrics {
    pub height: f32,
    pub icon_size: f32,
    pub icon_space: f32,
    pub leading: f32,
    pub trailing: f32,
    pub vertical: f32,
    pub outline: f32,
    pub label: TypeKey,
    round: ShapeKey,
    square: ShapeKey,
    pressed: ShapeKey,
    round_checked: ShapeKey,
    square_checked: ShapeKey,
}

macro_rules! button_metrics {
    ($t:ident, $vertical:literal) => {
        ButtonMetrics {
            height: $t::CONTAINER_HEIGHT,
            icon_size: $t::ICON_SIZE,
            icon_space: $t::ICON_LABEL_SPACE,
            leading: $t::LEADING_SPACE,
            trailing: $t::TRAILING_SPACE,
            vertical: $vertical,
            outline: $t::OUTLINED_OUTLINE_WIDTH,
            label: $t::LABEL_TEXT,
            round: $t::CONTAINER_SHAPE_ROUND,
            square: $t::CONTAINER_SHAPE_SQUARE,
            pressed: $t::PRESSED_CONTAINER_SHAPE,
            round_checked: $t::SELECTED_CONTAINER_SHAPE_ROUND,
            square_checked: $t::SELECTED_CONTAINER_SHAPE_SQUARE,
        }
    };
}

impl ButtonSize {
    pub(crate) fn metrics(self) -> ButtonMetrics {
        match self {
            Self::ExtraSmall => button_metrics!(button_x_small, 6.0),
            Self::Small => button_metrics!(button_small, 10.0),
            Self::Medium => button_metrics!(button_medium, 16.0),
            Self::Large => button_metrics!(button_large, 32.0),
            Self::ExtraLarge => button_metrics!(button_x_large, 48.0),
        }
    }

    pub fn height(self) -> f32 {
        self.metrics().height
    }
}

impl ButtonMetrics {
    pub fn shapes(&self, theme: &Theme, square: bool) -> ButtonShapes {
        let (rest, checked) = if square {
            (self.square, self.square_checked)
        } else {
            (self.round, self.round_checked)
        };
        ButtonShapes {
            rest: theme.corners(rest),
            pressed: theme.corners(self.pressed),
            checked: theme.corners(checked),
        }
    }
}

macro_rules! button_colors {
    ($c:ident, $t:ident, $container:expr, $disabled:expr, $on:expr, $toggle:ident) => {{
        let get = |key: ColorKey| $c.get(key);
        let label = if $toggle { $t::UNSELECTED_LABEL_TEXT_COLOR } else { $t::LABEL_TEXT_COLOR };
        ButtonColors {
            container: $container.into(),
            content: get(label).into(),
            disabled_container: $disabled.into(),
            disabled_content: get($t::DISABLED_LABEL_TEXT_COLOR)
                .with_alpha($t::DISABLED_LABEL_TEXT_OPACITY)
                .into(),
            checked_container: $on.into(),
            checked_content: get($t::SELECTED_LABEL_TEXT_COLOR).into(),
        }
    }};
}

impl ButtonStyle {
    pub fn colors(self, c: &ColorScheme, toggle: bool) -> ButtonColors {
        macro_rules! filled {
            ($t:ident, $disabled:expr) => {
                button_colors!(
                    c,
                    $t,
                    c.get(if toggle {
                        $t::UNSELECTED_CONTAINER_COLOR
                    } else {
                        $t::CONTAINER_COLOR
                    }),
                    c.get($t::DISABLED_CONTAINER_COLOR).with_alpha($disabled),
                    c.get($t::SELECTED_CONTAINER_COLOR),
                    toggle
                )
            };
        }
        match self {
            Self::Filled => filled!(filled_button, filled_button::DISABLED_CONTAINER_OPACITY),
            Self::Elevated => filled!(elevated_button, elevated_button::DISABLED_CONTAINER_OPACITY),
            Self::Tonal if !toggle => filled!(filled_tonal_button, 0.12),
            Self::Tonal => {
                filled!(filled_tonal_button, filled_tonal_button::DISABLED_CONTAINER_OPACITY)
            }
            Self::Outlined => button_colors!(
                c,
                outlined_button,
                Color::TRANSPARENT,
                if toggle {
                    c.get(outlined_button::DISABLED_OUTLINE_COLOR)
                        .with_alpha(outlined_button::DISABLED_CONTAINER_OPACITY)
                } else {
                    Color::TRANSPARENT
                },
                c.get(outlined_button::SELECTED_CONTAINER_COLOR),
                toggle
            ),
            Self::Text => {
                let content = c.get(text_button::LABEL_TEXT_COLOR);
                let disabled = c
                    .get(text_button::DISABLED_LABEL_TEXT_COLOR)
                    .with_alpha(text_button::DISABLED_LABEL_TEXT_OPACITY);
                ButtonColors {
                    container: Color::TRANSPARENT.into(),
                    content: content.into(),
                    disabled_container: Color::TRANSPARENT.into(),
                    disabled_content: disabled.into(),
                    checked_container: Color::TRANSPARENT.into(),
                    checked_content: content.into(),
                }
            }
        }
    }

    fn elevation(self) -> Elevation {
        macro_rules! elevation {
            ($t:ident) => {
                Elevation {
                    rest: $t::CONTAINER_ELEVATION,
                    pressed: $t::PRESSED_CONTAINER_ELEVATION,
                    focused: $t::FOCUSED_CONTAINER_ELEVATION,
                    hovered: $t::HOVERED_CONTAINER_ELEVATION,
                    dragged: $t::CONTAINER_ELEVATION,
                    disabled: $t::DISABLED_CONTAINER_ELEVATION,
                }
            };
        }
        match self {
            Self::Filled => elevation!(filled_button),
            Self::Tonal => elevation!(filled_tonal_button),
            Self::Elevated => elevation!(elevated_button),
            Self::Outlined | Self::Text => Elevation::NONE,
        }
    }
}

pub(crate) type Toggling = (bool, Rc<dyn Fn(bool)>);

#[derive(Clone)]
#[must_use = "call `show` to add the button"]
pub struct Button {
    pub(crate) label: Rc<str>,
    pub(crate) style: ButtonStyle,
    pub(crate) size: ButtonSize,
    square: bool,
    pub(crate) icon: Option<IconSource>,
    trailing_icon: Option<IconSource>,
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
    pub(crate) shape: Option<Val<Shape>>,
    elevation: Option<Elevation>,
    pub(crate) padding: Option<Insets>,
    pub(crate) one_line: bool,
    pub(crate) is_part: bool,
}

impl Button {
    pub fn new(style: ButtonStyle, label: impl Into<Rc<str>>) -> Self {
        Self {
            label: label.into(),
            style,
            size: ButtonSize::Small,
            square: false,
            icon: None,
            trailing_icon: None,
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
            elevation: None,
            padding: None,
            one_line: false,
            is_part: false,
        }
    }

    pub fn filled(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Filled, label)
    }

    #[doc(alias = "FilledTonalButton")]
    pub fn tonal(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Tonal, label)
    }

    #[doc(alias = "ElevatedButton")]
    pub fn elevated(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Elevated, label)
    }

    #[doc(alias = "OutlinedButton")]
    pub fn outlined(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Outlined, label)
    }

    #[doc(alias = "TextButton")]
    pub fn text(label: impl Into<Rc<str>>) -> Self {
        Self::new(ButtonStyle::Text, label)
    }

    setters!(modifier enabled interaction on_click on_long_click);

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    pub fn icon(mut self, icon: impl ToIcon) -> Self {
        self.icon = icon.to_icon();
        self
    }

    pub fn trailing_icon(mut self, icon: impl ToIcon) -> Self {
        self.trailing_icon = icon.to_icon();
        self
    }

    #[doc(alias = "ToggleButton")]
    #[doc(alias = "ElevatedToggleButton")]
    #[doc(alias = "TonalToggleButton")]
    #[doc(alias = "FilledTonalToggleButton")]
    #[doc(alias = "OutlinedToggleButton")]
    pub fn toggle(mut self, checked: bool, on_change: impl Fn(bool) + 'static) -> Self {
        self.toggle = Some((checked, Rc::new(on_change)));
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn colors(mut self, colors: ButtonColors) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn shapes(mut self, shapes: ButtonShapes) -> Self {
        self.shapes = Some(shapes);
        self
    }

    pub fn shape(mut self, shape: impl Into<Shape>) -> Self {
        self.shape = Some(shape.into().into());
        self
    }

    pub fn elevation(mut self, elevation: impl Into<Elevation>) -> Self {
        self.elevation = Some(elevation.into());
        self
    }

    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    pub(crate) fn is_on(&self) -> Option<bool> {
        self.toggle.as_ref().map(|t| t.0).or(self.selected)
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let (icon, trailing) = (self.icon.clone(), self.trailing_icon.clone());
        let label = self.label.clone();
        let one_line = self.one_line;
        ui.component(|ui| {
            self.build(ui, None, |ui| {
                ui.icon(icon);
                if !label.is_empty() {
                    let text = Text::new(label);
                    if one_line { text.no_wrap() } else { text }.show(ui);
                }
                ui.icon(trailing);
            });
        });
    }

    #[track_caller]
    pub fn show_with(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let label = (!self.label.is_empty()).then(|| self.label.clone());
        ui.component(|ui| self.build(ui, label, content));
    }

    fn is_compact(&self, theme: &Theme) -> bool {
        theme.precise_pointer && self.size == ButtonSize::Small && !self.is_part
    }

    pub(crate) fn insets(&self, theme: &Theme) -> Insets {
        let ButtonMetrics { leading, trailing, vertical, .. } = self.size.metrics();
        let is_compact = self.is_compact(theme);
        let beside = |icon: &Option<IconSource>, space: f32| {
            if is_compact && icon.is_some() { COMPACT_ICON_MARGIN } else { space }
        };
        self.padding.unwrap_or_else(|| {
            let vertical = if is_compact { COMPACT_MARGIN } else { vertical };
            let start = beside(&self.icon, leading);
            Insets::new(start, vertical, beside(&self.trailing_icon, trailing), vertical)
        })
    }

    fn build(self, ui: &mut Ui<'_>, name: Option<Rc<str>>, content: impl FnOnce(&mut Ui<'_>)) {
        let theme = ui.theme();
        let m = self.size.metrics();
        let padding = self.insets(&theme);
        let is_low = self.is_compact(&theme) && self.is_on().is_none();
        let height = if is_low { COMPACT_HEIGHT } else { m.height };
        let enabled = self.enabled;
        let on = self.is_on();
        let checked = on == Some(true);
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());

        let colors = self.colors.unwrap_or_else(|| self.style.colors(&theme.colors, on.is_some()));
        let (container, color) = colors.pick(enabled, checked);
        let shape = match self.shape {
            Some(shape) => shape,
            None => {
                let shapes = self.shapes.unwrap_or_else(|| m.shapes(&theme, self.square));
                let motion = match on {
                    Some(_) => theme.motion.fast_spatial,
                    None => theme.motion.default_effects,
                };
                button_shape(ui, shapes, motion, interaction, checked)
            }
        };
        let elevation = self.elevation.unwrap_or_else(|| self.style.elevation());
        let elevation = elevation.animate(ui, enabled, interaction);

        let mut semantics = button_semantics(&self.toggle, self.selected);
        semantics.label = name;
        let mut surface = Surface::new()
            .modifier(self.modifier)
            .color(container)
            .content_color(color)
            .shape(shape)
            .elevation(elevation)
            .enabled(enabled)
            .interaction(interaction)
            .semantics(semantics)
            .click(toggling_click(self.toggle, self.on_click))
            .long_click(self.on_long_click, self.long_click_label);
        if self.style == ButtonStyle::Outlined {
            let color = theme.color(outlined_button::OUTLINE_COLOR);
            let width = button_outline(ui, &theme, m.outline, checked);
            let faded = color.with_alpha(outlined_button::DISABLED_CONTAINER_OPACITY);
            surface = surface.border(width, if enabled { color } else { faded });
        }
        let (modifier, color) = surface.decorate(ui);
        let modifier = modifier.default_min_size(MIN_WIDTH, height).padding(padding);
        Row::new().modifier(modifier).arrange(Arrange::Spaced(m.icon_space, 0.0)).show(ui, |ui| {
            let ambient = Content { color, style: theme.style(m.label), icon_size: m.icon_size };
            ui.provide(ambient, content);
        });
    }
}

const MIN_WIDTH: f32 = 58.0;

const COMPACT_HEIGHT: f32 = 36.0;
const COMPACT_MARGIN: f32 = 8.0;
const COMPACT_ICON_MARGIN: f32 = 12.0;

pub(crate) fn button_semantics(toggle: &Option<Toggling>, selected: Option<bool>) -> Semantics {
    match (toggle, selected) {
        (Some((checked, _)), _) => Semantics::role(Role::Checkbox).toggled(*checked),
        (None, Some(selected)) => Semantics::role(Role::RadioButton).selected(selected),
        (None, None) => Semantics::role(Role::Button),
    }
}

pub(crate) fn toggling_click(
    toggle: Option<Toggling>,
    on_click: Option<Rc<dyn Fn()>>,
) -> Option<Rc<dyn Fn()>> {
    let Some((checked, on_change)) = toggle else { return on_click };
    Some(Rc::new(move || {
        on_change(!checked);
        on_click.iter().for_each(|f| f());
    }))
}

pub(crate) fn button_shape(
    ui: &mut Ui<'_>,
    shapes: ButtonShapes,
    motion: material3_ui::Motion,
    interaction: Interaction,
    checked: bool,
) -> Val<Shape> {
    if shapes.rest == shapes.pressed && shapes.rest == shapes.checked {
        return shapes.rest.into();
    }
    crate::ripple::morph(ui, motion, move || shapes.pick(interaction.is_pressed(), checked)).into()
}

pub(crate) fn button_outline(
    ui: &mut Ui<'_>,
    theme: &Theme,
    width: f32,
    checked: bool,
) -> Val<f32> {
    ui.animate(if checked { 0.0 } else { width }, theme.motion.fast_spatial).into()
}
