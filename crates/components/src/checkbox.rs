use std::cell::RefCell;
use std::rc::Rc;

use material3_tokens::checkbox as t;
use material3_ui::{
    Align, Canvas, Cap, Click, Color, Corners, Easing, Interaction, Join, Modifier, Motion, Path,
    PathMeasure, Point, Radii, Role, Semantics, Shape, Stroke, Toggle, Ui, Val,
};

use crate::color::ColorScheme;
use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::setters;
use crate::theme::Material;

const STROKE_WIDTH: f32 = 2.0;
const CHECK: [Point; 3] = [Point::new(0.25, 0.5), Point::new(0.4, 0.65), Point::new(0.75, 0.3)];
const LINE: [Point; 3] = [Point::new(0.25, 0.5), Point::new(0.5, 0.5), Point::new(0.75, 0.5)];
const VANISH: Motion = Motion::tween(0.0, Easing::Linear).delayed(0.1);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckboxColors {
    pub checked_box: Color,
    pub checked_border: Color,
    pub checked_mark: Color,
    pub unchecked_box: Color,
    pub unchecked_border: Color,
    pub unchecked_mark: Color,
    pub disabled_checked_box: Color,
    pub disabled_checked_border: Color,
    pub disabled_unchecked_box: Color,
    pub disabled_unchecked_border: Color,
    pub disabled_mixed_box: Color,
    pub disabled_mixed_border: Color,
    pub disabled_mark: Color,
}

impl CheckboxColors {
    pub fn new(c: &ColorScheme) -> Self {
        let checked = c.get(t::SELECTED_CONTAINER_COLOR);
        let disabled = c
            .get(t::SELECTED_DISABLED_CONTAINER_COLOR)
            .with_alpha(t::SELECTED_DISABLED_CONTAINER_OPACITY);
        Self {
            checked_box: checked,
            checked_border: checked,
            checked_mark: c.get(t::SELECTED_ICON_COLOR),
            unchecked_box: Color::TRANSPARENT,
            unchecked_border: c.get(t::UNSELECTED_OUTLINE_COLOR),
            unchecked_mark: Color::TRANSPARENT,
            disabled_checked_box: disabled,
            disabled_checked_border: disabled,
            disabled_unchecked_box: Color::TRANSPARENT,
            disabled_unchecked_border: c
                .get(t::UNSELECTED_DISABLED_OUTLINE_COLOR)
                .with_alpha(t::UNSELECTED_DISABLED_CONTAINER_OPACITY),
            disabled_mixed_box: disabled,
            disabled_mixed_border: disabled,
            disabled_mark: c.get(t::SELECTED_DISABLED_ICON_COLOR),
        }
    }

    fn pick(&self, enabled: bool, state: Toggle) -> (Color, Color, Color) {
        let mark = self.disabled_mark;
        match (enabled, state) {
            (true, Toggle::Off) => (self.unchecked_box, self.unchecked_border, self.unchecked_mark),
            (true, _) => (self.checked_box, self.checked_border, self.checked_mark),
            (false, Toggle::Off) => {
                (self.disabled_unchecked_box, self.disabled_unchecked_border, mark)
            }
            (false, Toggle::On) => (self.disabled_checked_box, self.disabled_checked_border, mark),
            (false, Toggle::Mixed) => (self.disabled_mixed_box, self.disabled_mixed_border, mark),
        }
    }
}

#[doc(alias = "TriStateCheckbox")]
#[derive(Clone)]
#[must_use = "call `show` to add the checkbox"]
pub struct Checkbox {
    state: Toggle,
    modifier: Modifier,
    label: Option<Rc<str>>,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(bool)>>,
    interaction: Option<Interaction>,
    colors: Option<CheckboxColors>,
    mark_stroke: Option<Stroke>,
    border_width: Option<f32>,
}

impl Checkbox {
    pub fn new(state: impl Into<Toggle>) -> Self {
        Self {
            state: state.into(),
            modifier: Modifier::new(),
            label: None,
            enabled: true,
            on_change: None,
            interaction: None,
            colors: None,
            mark_stroke: None,
            border_width: None,
        }
    }

    setters!(modifier label enabled interaction on_change);

    pub fn colors(mut self, colors: CheckboxColors) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn mark_stroke(mut self, stroke: Stroke) -> Self {
        self.mark_stroke = Some(stroke);
        self
    }

    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = Some(width);
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| {
            let theme = ui.theme();
            let Self { state, enabled, mark_stroke, border_width, .. } = self;
            let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
            let is_off = state == Toggle::Off;

            let effects =
                if is_off { theme.motion.fast_effects } else { theme.motion.default_effects };
            let colors = self.colors.unwrap_or_else(|| CheckboxColors::new(&theme.colors));
            let (fill, border, mark) = colors.pick(enabled, state);
            let mark = ui.animate(mark, effects);
            let (fill, border): (Val<Color>, Val<Color>) = if enabled {
                (ui.animate(fill, effects).into(), ui.animate(border, effects).into())
            } else {
                (fill.into(), border.into())
            };

            let spatial = if is_off { VANISH } else { theme.motion.default_spatial };
            let drawn = ui.animate(if is_off { 0.0 } else { 1.0 }, spatial);
            let bend = if drawn.peek() == 0.0 { Motion::Snap } else { spatial };
            let flat = ui.animate(if state == Toggle::Mixed { 1.0 } else { 0.0 }, bend);

            let mut semantics = Semantics::role(Role::Checkbox).toggled(state);
            semantics.label = self.label;
            let on_click =
                self.on_change.map(|f| -> Rc<dyn Fn()> { Rc::new(move || f(state != Toggle::On)) });
            let modifier = control(self.modifier, semantics, interaction, enabled, on_click);
            let ring = Shape::Corners(Corners { full: [0.5; 4], ..Corners::NONE });
            let modifier = focus_ring(modifier, ui, &theme, interaction, &ring.into());
            let ripple = if is_off { colors.unchecked_box } else { colors.checked_box };
            let ripple = if ripple.a == 0.0 { ui.content_color() } else { ripple.into() };
            let halo = Area::Circle(Some(t::STATE_LAYER_SIZE / 2.0));
            let modifier = feedback(modifier, &theme, interaction, ripple, halo)
                .wrap(Align::CENTER)
                .required_size(t::CONTAINER_SIZE, t::CONTAINER_SIZE);

            let path = RefCell::new((0.0, 0.0, 0.0, Path::build(|_| ())));
            ui.canvas(modifier, move |c| {
                let width = (STROKE_WIDTH / c.pixel()).floor().max(1.0) * c.pixel();
                draw_box(c, fill.get(), border.get(), border_width.unwrap_or(width));
                let (side, drawn, flat) = (c.size().width, drawn.get(), flat.get());
                let mut path = path.borrow_mut();
                if (path.0, path.1, path.2) != (side, drawn, flat) {
                    *path = (side, drawn, flat, mark_path(side, drawn, flat));
                }
                let default = Stroke { width, cap: Cap::Square, join: Join::Miter };
                c.stroke_path(&path.3, &mark_stroke.unwrap_or(default), &mark.get().into());
            });
        });
    }
}

fn draw_box(c: &mut Canvas<'_>, fill: Color, border: Color, width: f32) {
    let (rect, radii) = (c.rect(), Radii(t::CONTAINER_SHAPE));
    if fill == border {
        return c.fill_rrect(rect, radii, &fill.into());
    }
    let inner = Radii(t::CONTAINER_SHAPE.map(|radius| (radius - width).max(0.0)));
    c.fill_rrect(rect.expand(-width), inner, &fill.into());
    c.stroke_rrect(rect, radii, width, &border.into());
}

fn mark_path(side: f32, drawn: f32, flat: f32) -> Path {
    let [start, corner, end] = [0, 1, 2].map(|i| CHECK[i].lerp(LINE[i], flat) * side);
    let whole = Path::build(|path| {
        path.move_to(start).line_to(corner).line_to(end);
    });
    let measure = PathMeasure::new(&whole, 1.0);
    Path::build(|path| measure.segment(0.0, measure.length() * drawn, path))
}

pub(crate) fn control(
    modifier: Modifier,
    semantics: Semantics,
    interaction: Interaction,
    enabled: bool,
    on_click: Option<Rc<dyn Fn()>>,
) -> Modifier {
    let modifier = modifier.semantics(semantics.disabled(!enabled));
    match on_click {
        Some(f) => modifier.touch_target().click(Click::shared(interaction, f).enabled(enabled)),
        None => modifier,
    }
}
