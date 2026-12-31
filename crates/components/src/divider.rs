use material3_tokens::divider;
use material3_ui::{Color, Modifier, Shape, Ui};

use crate::theme::Material;

/// A thin line that separates content.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Column::new().spaced(8.0).show(ui, |ui| {
///     ui.text("Today");
///     Divider::horizontal().show(ui);
///     ui.text("Yesterday");
/// });
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the divider"]
pub struct Divider {
    modifier: Modifier,
    thickness: f32,
    color: Option<Color>,
    vertical: bool,
}

impl Divider {
    /// Creates a line across the whole width.
    #[doc(alias = "HorizontalDivider")]
    pub fn horizontal() -> Self {
        let thickness = divider::THICKNESS;
        Self { modifier: Modifier::new(), thickness, color: None, vertical: false }
    }

    /// Creates a line across the whole height.
    #[doc(alias = "VerticalDivider")]
    pub fn vertical() -> Self {
        Self { vertical: true, ..Self::horizontal() }
    }

    /// Adds a modifier, for example for the size or the position. Several calls add up.
    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    /// Sets the thickness in dp. The default is 1.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Sets the color. By default it follows from the theme.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Adds the divider to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let color = self.color.unwrap_or_else(|| ui.theme().color(divider::COLOR));
        let modifier = if self.vertical {
            self.modifier.fill_height().width(self.thickness)
        } else {
            self.modifier.fill_width().height(self.thickness)
        };
        ui.space(modifier.background(color, Shape::RECT));
    }
}
