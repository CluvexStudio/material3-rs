use std::rc::Rc;

use material3_ui::{
    Align, Click, Color, Easing, Interaction, Modifier, Motion, Semantics, Shape, Stack, Ui, Val,
};

use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::setters;
use crate::theme::Material;

/// The height of the shadow of a component in its states, in dp.
///
/// A number converts into an elevation that is the same in all states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elevation {
    /// The height if no other state applies.
    pub rest: f32,
    /// The height while the component is pressed.
    pub pressed: f32,
    /// The height while the component has the keyboard focus.
    pub focused: f32,
    /// The height while the mouse is over the component.
    pub hovered: f32,
    /// The height while the component is dragged.
    pub dragged: f32,
    /// The height if the component is disabled.
    pub disabled: f32,
}

impl Elevation {
    /// No shadow in any state.
    pub const NONE: Self = Self::flat(0.0);

    /// Creates an elevation that is the same in all states.
    pub const fn flat(elevation: f32) -> Self {
        Self {
            rest: elevation,
            pressed: elevation,
            focused: elevation,
            hovered: elevation,
            dragged: elevation,
            disabled: elevation,
        }
    }

    /// Returns the current height in dp, which follows `interaction` with an animation.
    ///
    /// If several states apply, the order is disabled, pressed, dragged, hovered, focused.
    #[track_caller]
    pub fn animate(self, ui: &mut Ui<'_>, enabled: bool, interaction: Interaction) -> Val<f32> {
        const OUT: Easing = Easing::Cubic([0.4, 0.0, 0.6, 1.0]);
        const TO_ACTIVE: Motion = Motion::tween(0.12, Easing::FAST_OUT_SLOW_IN);
        const TO_REST: Motion = Motion::tween(0.15, OUT);
        const FROM_HOVER: Motion = Motion::tween(0.12, OUT);

        if self == Self::flat(self.rest) {
            return self.rest.into();
        }
        ui.component(|ui| {
            let shown = ui.anim(if enabled { self.rest } else { self.disabled });
            ui.watch(move || {
                let (target, motion) = if !enabled {
                    (self.disabled, Motion::Snap)
                } else if interaction.is_pressed() {
                    (self.pressed, TO_ACTIVE)
                } else if interaction.is_dragged() {
                    (self.dragged, TO_ACTIVE)
                } else if interaction.is_hovered() {
                    (self.hovered, TO_ACTIVE)
                } else if interaction.is_focus_visible() {
                    (self.focused, TO_ACTIVE)
                } else if shown.target() == self.hovered {
                    (self.rest, FROM_HOVER)
                } else {
                    (self.rest, TO_REST)
                };
                if shown.target() != target {
                    shown.animate_to(target, motion);
                }
            });
            shown.into()
        })
    }
}

impl From<f32> for Elevation {
    fn from(elevation: f32) -> Self {
        Self::flat(elevation)
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Tonal(f32);

/// A container with a color, a shape and a shadow, the base of most components.
///
/// Content is placed at the top start. A surface keeps clicks from reaching what is behind it.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Surface::new()
///     .color(ui.colors().primary_container)
///     .shape(16.0)
///     .elevation(3.0)
///     .show(ui, |ui| {
///         Column::new().padding(16.0).show(ui, |ui| ui.text("3 new messages"));
///     });
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the surface"]
pub struct Surface {
    pub(crate) modifier: Modifier,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    shape: Val<Shape>,
    elevation: Val<f32>,
    tonal: f32,
    border: Option<(Val<f32>, Val<Color>)>,
    enabled: bool,
    on_click: Option<Rc<dyn Fn()>>,
    on_long_click: Option<Rc<dyn Fn()>>,
    long_click_label: Option<Rc<str>>,
    interaction: Option<Interaction>,
    semantics: Option<Semantics>,
}

impl Default for Surface {
    fn default() -> Self {
        Self::new()
    }
}

impl Surface {
    /// Creates a rectangular surface without a shadow, in the surface color of the theme.
    pub fn new() -> Self {
        Self {
            modifier: Modifier::new(),
            color: None,
            content_color: None,
            shape: Shape::RECT.into(),
            elevation: 0.0.into(),
            tonal: 0.0,
            border: None,
            enabled: true,
            on_click: None,
            on_long_click: None,
            long_click_label: None,
            interaction: None,
            semantics: None,
        }
    }

    /// Adds a modifier, for example for the size or the position. Several calls add up.
    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    /// Sets the color of the container. The default is
    /// [`ColorScheme::surface`](crate::ColorScheme::surface).
    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the color of texts and icons inside. By default it matches the color of the container.
    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    /// Sets the shape. The default is a rectangle.
    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = shape.into();
        self
    }

    /// Sets the height of the shadow in dp. The default is 0.
    pub fn elevation(mut self, elevation: impl Into<Val<f32>>) -> Self {
        self.elevation = elevation.into();
        self
    }

    /// Sets the height in dp that tints the surface instead of casting a shadow. The default is 0.
    ///
    /// It adds to the height of the surfaces around it, and only affects surfaces in the surface
    /// color of the theme.
    pub fn tonal_elevation(mut self, elevation: f32) -> Self {
        self.tonal = elevation;
        self
    }

    /// Adds a border with a width in dp and a color.
    pub fn border(mut self, width: impl Into<Val<f32>>, color: impl Into<Val<Color>>) -> Self {
        self.border = Some((width.into(), color.into()));
        self
    }

    /// Calls `f` when the component is clicked, also with the keyboard or by a screen reader.
    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    setters!(on_long_click);

    pub(crate) fn click(mut self, f: Option<Rc<dyn Fn()>>) -> Self {
        self.on_click = Some(f.unwrap_or_else(|| Rc::new(|| ())));
        self
    }

    pub(crate) fn long_click(mut self, f: Option<Rc<dyn Fn()>>, label: Option<Rc<str>>) -> Self {
        (self.on_long_click, self.long_click_label) = (f, label);
        self
    }

    /// Sets whether the component reacts to input. The default is `true`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Reports presses, hovering, dragging and focus to `interaction`, so that others can follow
    /// them.
    pub fn interaction(mut self, interaction: Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }

    /// Sets what screen readers announce, such as the role and the name.
    pub fn semantics(mut self, semantics: Semantics) -> Self {
        self.semantics = Some(semantics);
        self
    }

    pub(crate) fn decorate(mut self, ui: &mut Ui<'_>) -> (Modifier, Val<Color>) {
        let theme = ui.theme();
        if self.on_long_click.is_some() && self.on_click.is_none() {
            self.on_click = Some(Rc::new(|| ()));
        }
        let color = match self.color {
            Some(color) => color,
            None => theme.colors.surface.into(),
        };
        let content = self.content_color.unwrap_or_else(|| match &color {
            Val::Const(color) => {
                theme.colors.content_for(*color).map_or_else(|| ui.content_color(), Val::from)
            }
            animated => {
                let (animated, colors) = (animated.clone(), theme.colors.clone());
                Val::new(move || colors.content_for(animated.get()).unwrap_or(colors.on_surface))
            }
        });
        let tonal = self.tonal + ui.local::<Tonal>().map_or(0.0, |t| t.0);
        let color = match color {
            Val::Const(color) if tonal > 0.0 && color == theme.colors.surface => {
                theme.colors.surface_at(tonal).into()
            }
            color => color,
        };

        let mut modifier = self.modifier;
        let shape = self.shape;
        let interaction = match self.interaction {
            Some(interaction) => Some(interaction),
            None => self.on_click.is_some().then(|| ui.interaction()),
        };
        if self.on_click.is_some() {
            modifier = modifier.touch_target();
            if let Some(interaction) = interaction {
                modifier = focus_ring(modifier, ui, &theme, interaction, &shape);
            }
        }
        if !matches!(self.elevation, Val::Const(0.0)) {
            modifier = modifier.shadow(self.elevation, shape.clone());
        }
        if let Some((width, color)) = self.border {
            modifier = modifier.border(width, color, shape.clone());
        }
        if !matches!(color, Val::Const(Color { a: 0.0, .. })) {
            modifier = modifier.background(color, shape.clone());
        }
        modifier = modifier.clip(shape);
        if let Some(semantics) = self.semantics {
            modifier = modifier.semantics(semantics);
        }
        match (self.on_click, interaction) {
            (Some(on_click), Some(interaction)) => {
                let mut click = Click::shared(interaction, on_click).enabled(self.enabled);
                if let Some(f) = self.on_long_click {
                    click = click.on_long_click(move || f());
                }
                if let Some(label) = self.long_click_label {
                    click = click.long_click_label(label);
                }
                modifier = modifier.click(click);
                modifier = feedback(modifier, &theme, interaction, content.clone(), Area::Bounds);
            }
            _ => modifier = modifier.block_input(),
        }
        (modifier, content)
    }

    /// Adds the surface with `content` to the interface, and returns the result of `content`.
    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        ui.component(|ui| {
            let tonal = self.tonal;
            let (modifier, color) = self.decorate(ui);
            Stack::new().modifier(modifier).align(Align::TOP_START).stretch().show(ui, |ui| {
                ui.with_color(color, |ui| {
                    if tonal == 0.0 {
                        return content(ui);
                    }
                    let sum = tonal + ui.local::<Tonal>().map_or(0.0, |t| t.0);
                    ui.provide(Tonal(sum), content)
                })
            })
        })
    }
}
