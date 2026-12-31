use std::rc::Rc;

use material3_tokens::scrim;
use material3_ui::{Click, Color, Modifier, Role, Semantics, Shape, Ui, Val};

use crate::setters::setters;
use crate::theme::Material;

/// A dark layer over the content, which directs attention to what is in front of it.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_open = ui.remember(|| true);
/// let motion = ui.theme().motion.default_effects;
/// let visibility = ui.animate(if is_open.get() { 1.0 } else { 0.0 }, motion);
/// Scrim::new(visibility).on_click("Close the panel", move || is_open.set(false)).show(ui);
/// # }
/// ```
#[must_use = "call `show` to add the scrim"]
pub struct Scrim {
    visibility: Val<f32>,
    modifier: Modifier,
    color: Option<Color>,
    on_click: Option<(Rc<str>, Rc<dyn Fn()>)>,
}

impl Scrim {
    /// Creates a scrim that fills its space. `visibility` goes from 0.0 for invisible to 1.0.
    pub fn new(visibility: impl Into<Val<f32>>) -> Self {
        Self {
            visibility: visibility.into(),
            modifier: Modifier::new(),
            color: None,
            on_click: None,
        }
    }

    setters!(modifier);

    /// Sets the color at full visibility. The default, also for `None`, is the scrim color of the
    /// theme with an opacity of 0.32.
    pub fn color(mut self, color: impl Into<Option<Color>>) -> Self {
        self.color = color.into();
        self
    }

    /// Calls `f` when the scrim is clicked. Screen readers announce `label`.
    pub fn on_click(mut self, label: impl Into<Rc<str>>, f: impl Fn() + 'static) -> Self {
        self.on_click = Some((label.into(), Rc::new(f)));
        self
    }

    /// Adds the scrim to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| {
            let color = self.color.unwrap_or_else(|| {
                ui.theme().color(scrim::CONTAINER_COLOR).with_alpha(scrim::CONTAINER_OPACITY)
            });
            let visibility = self.visibility;
            let color = Val::new(move || color.fade(visibility.get().clamp(0.0, 1.0)));
            let mut modifier = self.modifier.fill().background(color, Shape::RECT);
            if let Some((label, f)) = self.on_click {
                let click = Click::shared(ui.interaction(), f).focusable(false);
                modifier =
                    modifier.semantics(Semantics::role(Role::Button).label(label)).click(click);
            }
            ui.space(modifier);
        });
    }
}
