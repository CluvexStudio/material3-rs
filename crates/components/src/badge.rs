use std::rc::Rc;

use material3_tokens::badge;
use material3_ui::{
    Align, Color, Constraints, MeasureCx, Modifier, Point, Rect, Role, Semantics, Shape, Size, Ui,
};

use crate::setters::setters;
use crate::text::Text;
use crate::theme::Material;

const TEXT_PADDING: f32 = 4.0;
const DOT_OVERLAP: [f32; 2] = [6.0, 6.0];
const TEXT_OVERLAP: [f32; 2] = [12.0, 14.0];

/// A small mark on an icon, for something new or a number.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Badge::new("7").label("7 new messages").show_on(ui, |ui| ui.icon(icons::MAIL));
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the badge"]
pub struct Badge {
    text: Option<Rc<str>>,
    label: Option<Rc<str>>,
    color: Option<Color>,
    content_color: Option<Color>,
    modifier: Modifier,
}

impl Badge {
    /// Creates a dot without a text, 6 dp wide and high.
    pub fn dot() -> Self {
        Self {
            text: None,
            label: None,
            color: None,
            content_color: None,
            modifier: Modifier::new(),
        }
    }

    /// Creates a badge with a short text, 16 dp high.
    pub fn new(text: impl Into<Rc<str>>) -> Self {
        Self { text: Some(text.into()), ..Self::dot() }
    }

    /// Sets the name that screen readers announce.
    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the color of the container. The default is
    /// [`ColorScheme::error`](crate::ColorScheme::error).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the color of the text. By default it matches the color of the container.
    pub fn content_color(mut self, color: Color) -> Self {
        self.content_color = Some(color);
        self
    }

    setters!(modifier);

    pub(crate) fn text(&self) -> Option<&Rc<str>> {
        self.text.as_ref()
    }

    pub(crate) fn words(&self) -> Option<Rc<str>> {
        self.label.clone().or_else(|| self.text.clone())
    }

    /// Adds the badge alone to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| {
            let theme = ui.theme();
            let color = self.color.unwrap_or_else(|| theme.color(badge::COLOR));
            let side = if self.text.is_some() { badge::LARGE_SIZE } else { badge::SIZE };
            let mut modifier =
                self.modifier.default_min_size(side, side).background(color, Shape::PILL);
            if let Some(label) = self.label {
                modifier = modifier.semantics(Semantics::role(Role::Image).label(label));
            }
            let Some(text) = self.text else {
                ui.space(modifier);
                return;
            };
            let content_color = self
                .content_color
                .or_else(|| theme.colors.content_for(color))
                .unwrap_or_else(|| theme.color(badge::LARGE_LABEL_TEXT_COLOR));
            Text::new(text)
                .style(badge::LARGE_LABEL_TEXT_FONT)
                .color(content_color)
                .no_wrap()
                .modifier(modifier.padding_xy(TEXT_PADDING, 0.0).wrap(Align::CENTER))
                .show(ui);
        });
    }

    /// Adds the element that `icon` creates, with the badge at its top end corner.
    #[doc(alias = "BadgedBox")]
    #[track_caller]
    pub fn show_on(self, ui: &mut Ui<'_>, icon: impl FnOnce(&mut Ui<'_>)) {
        let measure = |cx: &mut MeasureCx<'_>, c: Constraints| {
            let size = cx.measure(0, c);
            let badge = cx.measure(1, Constraints::UNBOUNDED);
            let at = corner(badge, size.to_rect());
            cx.place(0, 0.0, 0.0);
            cx.place_start(1, at.x, at.y, size.width);
            size
        };
        ui.layout(Modifier::new(), measure, |ui| {
            ui.stack(Modifier::new(), icon);
            self.show(ui);
        });
    }
}

impl From<&str> for Badge {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for Badge {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

pub(crate) fn corner(badge: Size, icon: Rect) -> Point {
    let is_dot = badge.height < badge::LARGE_SIZE / 2.0;
    let [x, y] = if is_dot { DOT_OVERLAP } else { TEXT_OVERLAP };
    Point::new(icon.x1 - x, icon.y0 + y - badge.height)
}
