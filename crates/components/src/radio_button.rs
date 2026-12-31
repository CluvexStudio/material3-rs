use std::rc::Rc;

use material3_tokens::radio_button as t;
use material3_ui::{
    Align, Brush, Color, Interaction, Modifier, Radii, Role, Semantics, Shape, Ui, Val,
};

use crate::checkbox::control;
use crate::color::ColorScheme;
use crate::ripple::{Area, feedback, fill_circle, focus_ring};
use crate::setters::setters;
use crate::theme::Material;

const PADDING: f32 = 2.0;
const DOT_SIZE: f32 = 12.0;
const STROKE_WIDTH: f32 = 2.0;

/// The colors of a [`RadioButton`] in its states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadioButtonColors {
    /// The color of a selected button.
    pub selected: Color,
    /// The color of a button that is not selected.
    pub unselected: Color,
    /// The color of a selected button that is disabled.
    pub disabled_selected: Color,
    /// The color of a disabled button that is not selected.
    pub disabled_unselected: Color,
}

impl RadioButtonColors {
    /// Returns the default colors in the color scheme `c`.
    pub fn new(c: &ColorScheme) -> Self {
        Self {
            selected: c.get(t::SELECTED_ICON_COLOR),
            unselected: c.get(t::UNSELECTED_ICON_COLOR),
            disabled_selected: c
                .get(t::DISABLED_SELECTED_ICON_COLOR)
                .with_alpha(t::DISABLED_SELECTED_ICON_OPACITY),
            disabled_unselected: c
                .get(t::DISABLED_UNSELECTED_ICON_COLOR)
                .with_alpha(t::DISABLED_UNSELECTED_ICON_OPACITY),
        }
    }
}

/// A button for one of several options, of which exactly one is selected.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let size = ui.remember(|| 1);
/// for (i, name) in ["Small", "Medium", "Large"].into_iter().enumerate() {
///     ui.key(i, |ui| {
///         Row::new().align(Cross::CENTER).show(ui, |ui| {
///             let button = RadioButton::new(size.get() == i).label(name);
///             button.on_click(move || size.set(i)).show(ui);
///             ui.text(name);
///         });
///     });
/// }
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the radio button"]
pub struct RadioButton {
    selected: bool,
    modifier: Modifier,
    label: Option<Rc<str>>,
    enabled: bool,
    on_click: Option<Rc<dyn Fn()>>,
    interaction: Option<Interaction>,
    colors: Option<RadioButtonColors>,
}

impl RadioButton {
    /// Creates a radio button that is selected or not.
    pub fn new(selected: bool) -> Self {
        Self {
            selected,
            modifier: Modifier::new(),
            label: None,
            enabled: true,
            on_click: None,
            interaction: None,
            colors: None,
        }
    }

    setters!(modifier label enabled interaction on_click);

    /// Sets the colors. By default they follow from the theme.
    pub fn colors(mut self, colors: RadioButtonColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Adds the radio button to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| {
            let theme = ui.theme();
            let Self { selected, enabled, .. } = self;
            let interaction = self.interaction.unwrap_or_else(|| ui.interaction());

            let colors = self.colors.unwrap_or_else(|| RadioButtonColors::new(&theme.colors));
            let color: Val<Color> = match (enabled, selected) {
                (false, true) => colors.disabled_selected.into(),
                (false, false) => colors.disabled_unselected.into(),
                (true, _) => {
                    let color = if selected { colors.selected } else { colors.unselected };
                    ui.animate(color, theme.motion.default_effects).into()
                }
            };
            let radius = if selected { DOT_SIZE / 2.0 } else { 0.0 };
            let radius = ui.animate(radius, theme.motion.fast_spatial);

            let mut semantics = Semantics::role(Role::RadioButton).selected(selected);
            semantics.label = self.label;
            let modifier = control(self.modifier, semantics, interaction, enabled, self.on_click);
            let modifier = focus_ring(modifier, ui, &theme, interaction, &Shape::PILL.into());
            let halo = Area::Circle(Some(t::STATE_LAYER_SIZE / 2.0));
            let modifier = feedback(modifier, &theme, interaction, ui.content_color(), halo)
                .wrap(Align::CENTER)
                .padding_all(PADDING)
                .required_size(t::ICON_SIZE, t::ICON_SIZE);
            ui.canvas(modifier, move |c| {
                let (rect, brush) = (c.rect(), Brush::Solid(color.get()));
                c.stroke_rrect(rect, Radii::FULL, STROKE_WIDTH, &brush);
                fill_circle(c, rect.center(), radius.get() - STROKE_WIDTH / 2.0, &brush);
            });
        });
    }
}
