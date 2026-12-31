use std::rc::Rc;

use material3_tokens::{elevated_card, filled_card, outlined_card};
use material3_ui::{Color, Column, Interaction, Modifier, Shape, Ui, Val};

use crate::color::ColorScheme;
use crate::setters::setters;
use crate::surface::{Elevation, Surface};
use crate::theme::Material;

const DISABLED_CONTENT_OPACITY: f32 = 0.38;

macro_rules! elevation {
    ($t:ident) => {
        Elevation {
            rest: $t::CONTAINER_ELEVATION,
            pressed: $t::PRESSED_CONTAINER_ELEVATION,
            focused: $t::FOCUS_CONTAINER_ELEVATION,
            hovered: $t::HOVER_CONTAINER_ELEVATION,
            dragged: $t::DRAGGED_CONTAINER_ELEVATION,
            disabled: $t::DISABLED_CONTAINER_ELEVATION,
        }
    };
}

const FILLED: Elevation = elevation!(filled_card);
const ELEVATED: Elevation = elevation!(elevated_card);
const OUTLINED: Elevation = Elevation {
    dragged: outlined_card::DRAGGED_CONTAINER_ELEVATION,
    disabled: outlined_card::DISABLED_CONTAINER_ELEVATION,
    ..Elevation::flat(outlined_card::CONTAINER_ELEVATION)
};

/// The colors of a [`Card`] in its states.
#[derive(Clone, Debug, PartialEq)]
pub struct CardColors {
    /// The color of the container.
    pub container: Val<Color>,
    /// The color of the text and the icons.
    pub content: Val<Color>,
    /// The color of the container if the card is disabled.
    pub disabled_container: Val<Color>,
    /// The color of the text and the icons if the card is disabled.
    pub disabled_content: Val<Color>,
}

impl CardColors {
    /// Returns the colors of filled cards.
    pub fn filled(colors: &ColorScheme) -> Self {
        let container = colors.get(filled_card::CONTAINER_COLOR);
        let disabled = colors
            .get(filled_card::DISABLED_CONTAINER_COLOR)
            .with_alpha(filled_card::DISABLED_CONTAINER_OPACITY);
        Self::new(colors, container, disabled.over(container))
    }

    /// Returns the colors of elevated cards.
    pub fn elevated(colors: &ColorScheme) -> Self {
        let container = colors.get(elevated_card::CONTAINER_COLOR);
        Self::new(colors, container, colors.get(elevated_card::DISABLED_CONTAINER_COLOR))
    }

    /// Returns the colors of outlined cards.
    pub fn outlined(colors: &ColorScheme) -> Self {
        let container = colors.get(outlined_card::CONTAINER_COLOR);
        Self::new(colors, container, container)
    }

    fn new(colors: &ColorScheme, container: Color, disabled_container: Color) -> Self {
        let content = colors.content_for(container).unwrap_or(colors.on_surface);
        Self {
            container: container.into(),
            content: content.into(),
            disabled_container: disabled_container.into(),
            disabled_content: content.with_alpha(DISABLED_CONTENT_OPACITY).into(),
        }
    }
}

#[derive(Clone, Copy)]
enum Style {
    Filled,
    Elevated,
    Outlined,
}

/// A container for content and actions about one subject.
///
/// The content is placed from top to bottom, without padding.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Card::outlined().on_click(|| println!("open the trip")).show(ui, |ui| {
///     Column::new().padding(16.0).spaced(4.0).show(ui, |ui| {
///         Text::new("Trip to Lisbon").style(TypeKey::TitleLarge).show(ui);
///         ui.text("12 to 18 May");
///     });
/// });
/// # }
/// ```
#[doc(alias = "ElevatedCard")]
#[doc(alias = "OutlinedCard")]
#[derive(Clone)]
#[must_use = "call `show` to add the card"]
pub struct Card {
    style: Style,
    modifier: Modifier,
    colors: Option<CardColors>,
    shape: Option<Val<Shape>>,
    elevation: Option<Elevation>,
    border: Option<(f32, Val<Color>)>,
    enabled: bool,
    on_click: Option<Rc<dyn Fn()>>,
    on_long_click: Option<Rc<dyn Fn()>>,
    long_click_label: Option<Rc<str>>,
    interaction: Option<Interaction>,
}

impl Card {
    /// Creates a card with a container in a slightly different color than the background.
    pub fn filled() -> Self {
        Self::new(Style::Filled)
    }

    /// Creates a card with a shadow.
    pub fn elevated() -> Self {
        Self::new(Style::Elevated)
    }

    /// Creates a card with a border.
    pub fn outlined() -> Self {
        Self::new(Style::Outlined)
    }

    fn new(style: Style) -> Self {
        Self {
            style,
            modifier: Modifier::new(),
            colors: None,
            shape: None,
            elevation: None,
            border: None,
            enabled: true,
            on_click: None,
            on_long_click: None,
            long_click_label: None,
            interaction: None,
        }
    }

    setters!(modifier on_click on_long_click enabled interaction);

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: CardColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Sets the shape. By default it follows from the theme.
    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    /// Sets the height of the shadow in dp, or an [`Elevation`] with a height for every state.
    pub fn elevation(mut self, elevation: impl Into<Elevation>) -> Self {
        self.elevation = Some(elevation.into());
        self
    }

    /// Sets the width of the border in dp and its color. Only outlined cards have one by default.
    pub fn border(mut self, width: f32, color: impl Into<Val<Color>>) -> Self {
        self.border = Some((width, color.into()));
        self
    }

    /// Adds the card with `content` to the interface, and returns the result of `content`.
    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        ui.component(|ui| {
            let theme = ui.theme();
            let c = &theme.colors;
            let (colors, elevation, shape) = match self.style {
                Style::Filled => (CardColors::filled(c), FILLED, filled_card::CONTAINER_SHAPE),
                Style::Elevated => {
                    (CardColors::elevated(c), ELEVATED, elevated_card::CONTAINER_SHAPE)
                }
                Style::Outlined => {
                    (CardColors::outlined(c), OUTLINED, outlined_card::CONTAINER_SHAPE)
                }
            };
            let border = match self.style {
                Style::Outlined => {
                    Some((outlined_card::OUTLINE_WIDTH, outline(c, self.enabled).into()))
                }
                _ => None,
            };
            let colors = self.colors.unwrap_or(colors);
            let (container, content_color) = if self.enabled {
                (colors.container, colors.content)
            } else {
                (colors.disabled_container, colors.disabled_content)
            };
            let mut surface = Surface::new()
                .modifier(self.modifier)
                .color(container)
                .content_color(content_color)
                .shape(self.shape.unwrap_or_else(|| theme.corners(shape).into()))
                .enabled(self.enabled);
            if let Some((width, color)) = self.border.or(border) {
                surface = surface.border(width, color);
            }

            let elevation = self.elevation.unwrap_or(elevation);
            let clickable = self.on_click.is_some() || self.on_long_click.is_some();
            if clickable || self.interaction.is_some() {
                let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
                let elevation = elevation.animate(ui, self.enabled, interaction);
                surface = surface.elevation(elevation).interaction(interaction);
            } else {
                let elevation = if self.enabled { elevation.rest } else { elevation.disabled };
                surface = surface.elevation(elevation);
            }
            if clickable {
                surface = surface
                    .click(self.on_click)
                    .long_click(self.on_long_click, self.long_click_label);
            }
            let (modifier, color) = surface.decorate(ui);
            Column::new().modifier(modifier).show(ui, |ui| ui.with_color(color, content))
        })
    }
}

fn outline(colors: &ColorScheme, enabled: bool) -> Color {
    if enabled {
        return colors.get(outlined_card::OUTLINE_COLOR);
    }
    colors
        .get(outlined_card::DISABLED_OUTLINE_COLOR)
        .with_alpha(outlined_card::DISABLED_OUTLINE_OPACITY)
        .over(colors.get(elevated_card::CONTAINER_COLOR))
}
