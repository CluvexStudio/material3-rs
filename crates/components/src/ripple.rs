use material3_tokens::state_layer;
use material3_ui::{
    Anim, Brush, Canvas, Color, Corners, Easing, Interaction, Modifier, Motion, Point, Press,
    Radii, Rect, Shape, Size, State, Stroke, Ui, Val, untracked,
};

use crate::theme::{Material, Theme};

const FADE_IN: f64 = 0.075;
const SPREAD: f64 = 0.225;
const FADE_OUT: f64 = 0.150;

/// How components show that they are hovered, focused, pressed or dragged.
///
/// A component is covered with a tint, whose opacity depends on the state. Presses spread as a
/// ripple.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(alias = "RippleConfiguration")]
#[doc(alias = "RippleThemeConfiguration")]
pub struct Feedback {
    /// The color of the tint. With `None`, it is the content color of the component.
    pub color: Option<Color>,
    /// The opacity while the mouse is over the component, from 0.0 to 1.0. The default is 0.08.
    pub hovered: f32,
    /// The opacity while the component has the keyboard focus, from 0.0 to 1.0. The default is 0.1.
    ///
    /// It has no effect together with a [`ring`](Self::ring).
    pub focused: f32,
    /// The opacity of the ripple, from 0.0 to 1.0. The default is 0.1. With 0.0 there is no ripple.
    pub pressed: f32,
    /// The opacity while the component is dragged, from 0.0 to 1.0. The default is 0.16.
    pub dragged: f32,
    /// The ring around the component with the keyboard focus. With `None`, a tint shows the focus.
    pub ring: Option<FocusRing>,
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            color: None,
            hovered: state_layer::HOVER_OPACITY,
            focused: state_layer::FOCUS_OPACITY,
            pressed: state_layer::PRESSED_OPACITY,
            dragged: state_layer::DRAGGED_OPACITY,
            ring: None,
        }
    }
}

impl Feedback {
    /// No feedback at all.
    pub const NONE: Self =
        Self { color: None, hovered: 0.0, focused: 0.0, pressed: 0.0, dragged: 0.0, ring: None };
}

/// The ring around the component with the keyboard focus, made of two lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusRing {
    /// The outer line. By default it is 2 dp wide and has the secondary color.
    pub outer: RingLine,
    /// The inner line. By default it is 3 dp wide and contrasts with the outer one.
    pub inner: RingLine,
}

/// A line of a [`FocusRing`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingLine {
    /// The distance from the edge of the component to the line, in dp.
    pub inset: f32,
    /// The width in dp.
    pub width: f32,
    /// The color. With `None`, it follows from the theme.
    pub color: Option<Color>,
}

impl Default for FocusRing {
    fn default() -> Self {
        Self {
            outer: RingLine { inset: 0.0, width: 2.0, color: None },
            inner: RingLine { inset: 1.0, width: 3.0, color: None },
        }
    }
}

/// Methods that add the feedback of the theme to a [`Modifier`], for components of your own.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let interaction = ui.interaction();
/// let modifier = Modifier::new()
///     .clip(Shape::PILL)
///     .click(Click::new(interaction, || println!("clicked")))
///     .ripple(ui, interaction, ui.content_color());
/// ui.stack(modifier, |ui| ui.text("Click"));
/// # }
/// ```
pub trait Ripple {
    /// Shows the states of `interaction` inside the bounds of the element.
    fn ripple(self, ui: &Ui<'_>, interaction: Interaction, color: impl Into<Val<Color>>) -> Self;

    /// Shows the states of `interaction` as a circle, which can be larger than the element.
    ///
    /// `radius` is in dp. With `None`, the circle encloses the element.
    fn ripple_circle(
        self,
        ui: &Ui<'_>,
        interaction: Interaction,
        color: impl Into<Val<Color>>,
        radius: Option<f32>,
    ) -> Self;

    /// Draws the focus ring of the theme, if it has one, while `interaction` has the keyboard
    /// focus.
    fn focus_ring(
        self,
        ui: &mut Ui<'_>,
        interaction: Interaction,
        shape: impl Into<Val<Shape>>,
    ) -> Self;
}

impl Ripple for Modifier {
    fn ripple(self, ui: &Ui<'_>, interaction: Interaction, color: impl Into<Val<Color>>) -> Self {
        feedback(self, &ui.theme(), interaction, color.into(), Area::Bounds)
    }

    fn ripple_circle(
        self,
        ui: &Ui<'_>,
        interaction: Interaction,
        color: impl Into<Val<Color>>,
        radius: Option<f32>,
    ) -> Self {
        feedback(self, &ui.theme(), interaction, color.into(), Area::Circle(radius))
    }

    #[track_caller]
    fn focus_ring(
        self,
        ui: &mut Ui<'_>,
        interaction: Interaction,
        shape: impl Into<Val<Shape>>,
    ) -> Self {
        let (theme, shape) = (ui.theme(), shape.into());
        ui.component(|ui| focus_ring(self, ui, &theme, interaction, &shape))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Area {
    Bounds,
    Circle(Option<f32>),
    Pill(State<Rect>),
}

pub(crate) fn feedback(
    modifier: Modifier,
    theme: &Theme,
    interaction: Interaction,
    color: Val<Color>,
    area: Area,
) -> Modifier {
    let style = theme.feedback;
    let color = style.color.map_or(color, Val::from);
    modifier.draw_front(move |c| draw(c, &style, interaction, &color, area))
}

fn draw(
    c: &mut Canvas<'_>,
    style: &Feedback,
    interaction: Interaction,
    color: &Val<Color>,
    area: Area,
) {
    let bounds = match area {
        Area::Pill(part) => part.get(),
        _ => c.rect(),
    };
    let size = bounds.size();
    let radius = size.width.hypot(size.height) / 2.0;
    let reach = match area {
        Area::Bounds | Area::Pill(_) => radius + 10.0,
        Area::Circle(own) => own.unwrap_or(radius),
    };
    let layer = if interaction.is_dragged() {
        style.dragged
    } else if style.ring.is_none() && interaction.is_focus_visible() {
        style.focused
    } else if interaction.is_hovered() {
        style.hovered
    } else {
        0.0
    };
    if layer > 0.0 {
        let brush = Brush::Solid(color.get().fade(layer));
        match area {
            Area::Bounds => c.fill_rect(bounds, &brush),
            Area::Circle(_) => fill_circle(c, bounds.center(), reach, &brush),
            Area::Pill(_) => c.fill_rrect(bounds, Radii::FULL, &brush),
        }
    }

    let now = c.now();
    let [spread, fade_in, fade_out] = [SPREAD, FADE_IN, FADE_OUT].map(|time| c.duration(time));
    let fading_until =
        |p: &Press| p.ended.map_or(f64::INFINITY, |ended| ended.max(p.started + spread) + fade_out);
    let is_visible = |p: &Press| now < fading_until(p);
    if style.pressed <= 0.0 || !interaction.with_presses(|presses| presses.iter().any(is_visible)) {
        return;
    }
    let color = color.get().fade(style.pressed);
    let start_radius = size.max_side() * 0.3;
    let presses: Vec<_> =
        interaction.with_presses(|presses| presses.iter().copied().filter(is_visible).collect());
    c.scoped(|c| {
        match area {
            Area::Bounds => c.clip_rect(bounds),
            Area::Circle(_) => {}
            Area::Pill(_) => c.clip_rrect(bounds, Radii::FULL),
        }
        for press in presses {
            let age = now - press.started;
            let progress = (age / spread).clamp(0.0, 1.0) as f32;
            let left = fading_until(&press) - now;
            let alpha = match press.ended {
                None => (age / fade_in).min(1.0),
                Some(_) => (left / fade_out).min(1.0),
            };
            if press.ended.is_some() || progress < 1.0 {
                c.time();
            }
            let spread = Easing::FAST_OUT_SLOW_IN.apply(progress);
            let radius = start_radius + (reach - start_radius) * spread;
            let center = press.position.lerp(bounds.center(), progress);
            fill_circle(c, center, radius, &Brush::Solid(color.fade(alpha.max(0.0) as f32)));
        }
    });
}

pub(crate) fn fill_circle(c: &mut Canvas<'_>, center: Point, radius: f32, brush: &Brush) {
    let rect = Rect::from_center_size(center, Size::new(radius * 2.0, radius * 2.0));
    c.fill_rrect(rect, Radii::all(radius), brush);
}

#[track_caller]
pub(crate) fn focus_ring(
    modifier: Modifier,
    ui: &mut Ui<'_>,
    theme: &Theme,
    interaction: Interaction,
    shape: &Val<Shape>,
) -> Modifier {
    let Some(FocusRing { outer, inner }) = theme.feedback.ring else { return modifier };
    let (show, hide) = (theme.motion.fast_spatial, theme.motion.fast_effects);
    let progress = ui.anim(0.0);
    ui.watch(move || {
        let focused = interaction.is_focus_visible();
        progress.animate_to(focused as u8 as f32, if focused { show } else { hide });
    });
    let colors = [theme.colors.on_secondary, theme.colors.secondary];
    let shape = shape.clone();
    modifier.draw_front(move |c| {
        let t = progress.get();
        if t <= 0.0 {
            return;
        }
        let shape = shape.get();
        for (line, color) in [inner, outer].into_iter().zip(colors) {
            ring(c, &shape, line.inset * t, line.width * t, line.color.unwrap_or(color));
        }
    })
}

fn ring(c: &mut Canvas<'_>, shape: &Shape, inset: f32, width: f32, color: Color) {
    let (brush, pixel) = (Brush::Solid(color), c.pixel());
    let [inset, width] = [inset, width].map(|v| (v / pixel).ceil() * pixel);
    match shape {
        Shape::Corners(corners) => {
            let radii = corners.resolve(c.size(), c.is_rtl());
            let radii = Radii(radii.0.map(|r| (r - inset).max(0.0)));
            let bounds = c.rect().expand(-inset);
            c.stroke_rrect(bounds, radii, width, &brush);
        }
        Shape::Path(_) => {
            let path = c.shape_path(shape);
            c.scoped(|c| {
                c.clip_path(&path);
                let stroke = Stroke::round((inset + width) * 2.0);
                c.stroke_path(&path, &stroke, &brush);
            });
        }
    }
}

pub(crate) fn morph(
    ui: &mut Ui<'_>,
    motion: Motion,
    target: impl Fn() -> Corners + 'static,
) -> Anim<Corners> {
    let corners = ui.anim(untracked(&target));
    ui.watch(move || corners.animate_to(target(), motion));
    corners
}
