use material3_tokens::divider;
use material3_ui::{Color, Modifier, Shape, Ui};

use crate::theme::Material;

#[derive(Clone)]
#[must_use = "call `show` to add the divider"]
pub struct Divider {
    modifier: Modifier,
    thickness: f32,
    color: Option<Color>,
    vertical: bool,
}

impl Divider {
    #[doc(alias = "HorizontalDivider")]
    pub fn horizontal() -> Self {
        let thickness = divider::THICKNESS;
        Self { modifier: Modifier::new(), thickness, color: None, vertical: false }
    }

    #[doc(alias = "VerticalDivider")]
    pub fn vertical() -> Self {
        Self { vertical: true, ..Self::horizontal() }
    }

    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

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
