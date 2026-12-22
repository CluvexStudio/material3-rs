use material3_tokens::{floating_toolbar as t, standard_toolbar};
use material3_ui::{Color, Insets, Modifier, Role, Row, Semantics, Shape, Ui, Val};

use crate::navigation_item::{FLOATING_MIN_SIZE, IconPosition, Kind, NavigationLabels, Place};
use crate::setters::setters;
use crate::surface::Surface;
use crate::theme::Material;

const VERTICAL_SPACE: f32 = (t::HORIZONTAL_CONTAINER_HEIGHT - FLOATING_MIN_SIZE.height) / 2.0;

#[must_use = "call `show` to add the bar"]
pub struct FloatingNavigationBar {
    icon_position: IconPosition,
    labels: NavigationLabels,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    elevation: Val<f32>,
    modifier: Modifier,
}

impl Default for FloatingNavigationBar {
    fn default() -> Self {
        Self::new()
    }
}

impl FloatingNavigationBar {
    pub fn new() -> Self {
        Self {
            icon_position: IconPosition::Top,
            labels: NavigationLabels::Always,
            color: None,
            content_color: None,
            elevation: t::CONTAINER_ELEVATION.into(),
            modifier: Modifier::new(),
        }
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    pub fn labels(mut self, labels: NavigationLabels) -> Self {
        self.labels = labels;
        self
    }

    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    pub fn elevation(mut self, elevation: impl Into<Val<f32>>) -> Self {
        self.elevation = elevation.into();
        self
    }

    setters!(modifier);

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, items: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| {
            let color = ui.theme().color(standard_toolbar::CONTAINER_COLOR);
            let mut surface = Surface::new()
                .modifier(self.modifier)
                .color(self.color.unwrap_or_else(|| color.into()))
                .shape(Shape::PILL)
                .elevation(self.elevation)
                .semantics(Semantics::role(Role::TabList));
            if let Some(color) = self.content_color {
                surface = surface.content_color(color);
            }
            let (modifier, color) = surface.decorate(ui);
            let padding = Insets::new(
                t::CONTAINER_LEADING_SPACE,
                VERTICAL_SPACE,
                t::CONTAINER_TRAILING_SPACE,
                VERTICAL_SPACE,
            );
            let place = Place { kind: Kind::FloatingBar(self.icon_position), labels: self.labels };
            Row::new()
                .modifier(modifier.padding(padding))
                .spaced(t::CONTAINER_BETWEEN_SPACE)
                .show(ui, |ui| ui.with_color(color, |ui| ui.provide(place, items)));
        });
    }
}
