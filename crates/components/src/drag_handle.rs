use std::ops::RangeInclusive;
use std::rc::Rc;

use material3_tokens::drag_handle as tokens;
use material3_ui::{
    Axis, Color, Corners, CursorIcon, Drag, Interaction, Key, Modifier, Role, Semantics, Shape,
    Size, Ui, Val, untracked,
};

use crate::ripple::{Area, feedback, focus_ring};
use crate::setters::setters;
use crate::theme::{Material, Theme};

const KEY_STEP: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragHandleStyle {
    pub size: Size,
    pub color: Color,
    pub shape: Corners,
}

#[doc(alias = "DragHandleSizes")]
#[doc(alias = "DragHandleColors")]
#[doc(alias = "DragHandleShapes")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragHandleStyles {
    pub rest: DragHandleStyle,
    pub pressed: DragHandleStyle,
    pub dragged: DragHandleStyle,
}

impl DragHandleStyles {
    pub fn new(theme: &Theme) -> Self {
        let style = |width, height, color, shape| DragHandleStyle {
            size: Size::new(width, height),
            color: theme.color(color),
            shape: theme.corners(shape),
        };
        Self {
            rest: style(tokens::WIDTH, tokens::HEIGHT, tokens::COLOR, tokens::SHAPE),
            pressed: style(
                tokens::PRESSED_WIDTH,
                tokens::PRESSED_HEIGHT,
                tokens::PRESSED_COLOR,
                tokens::PRESSED_SHAPE,
            ),
            dragged: style(
                tokens::DRAGGED_WIDTH,
                tokens::DRAGGED_HEIGHT,
                tokens::DRAGGED_COLOR,
                tokens::DRAGGED_SHAPE,
            ),
        }
    }
}

#[doc(alias = "VerticalDragHandle")]
#[must_use = "call `show` to add the handle"]
pub struct DragHandle {
    label: Rc<str>,
    value: Val<f32>,
    range: RangeInclusive<f32>,
    on_change: Option<Rc<dyn Fn(f32)>>,
    styles: Option<DragHandleStyles>,
    modifier: Modifier,
    interaction: Option<Interaction>,
}

impl DragHandle {
    pub fn new(
        label: impl Into<Rc<str>>,
        value: impl Into<Val<f32>>,
        range: RangeInclusive<f32>,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            range,
            on_change: None,
            styles: None,
            modifier: Modifier::new(),
            interaction: None,
        }
    }

    pub fn on_change(mut self, f: impl Fn(f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn styles(mut self, styles: DragHandleStyles) -> Self {
        self.styles = Some(styles);
        self
    }

    setters!(modifier interaction);

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        ui.component(|ui| self.build(ui));
    }

    fn build(self, ui: &mut Ui<'_>) {
        let interaction = self.interaction.unwrap_or_else(|| ui.interaction());
        let styles = self.styles.unwrap_or_else(|| DragHandleStyles::new(&ui.theme()));
        let (min, max) = self.range.into_inner();
        let set = self
            .on_change
            .map(|f| -> Rc<dyn Fn(f32)> { Rc::new(move |new: f32| f(new.min(max).max(min))) });
        let (label, value, choose) = (self.label, self.value.clone(), set.clone());
        let semantics = Val::new(move || {
            let semantics =
                Semantics::role(Role::Slider).label(label.clone()).range(value.get(), min, max);
            match choose.clone() {
                Some(set) => semantics.on_set(move |new| set(new)),
                None => semantics,
            }
        });
        let mut modifier = touch_area(self.modifier.semantics(semantics), interaction);

        if let Some(set) = set {
            let value = move || untracked(|| self.value.get());
            let sign = if ui.is_rtl() { -1.0 } else { 1.0 };
            let finger = ui.remember(|| 0.0);
            let (start, step, choose) = (value.clone(), value, set.clone());
            let drag = Drag::new(Axis::Horizontal, move |event| {
                finger.update(|at| *at += sign * event.delta.x);
                choose(finger.peek());
            });
            let drag = drag.interaction(interaction).starts_on_press();
            let drag = drag.on_start(move |_| finger.set(start()));
            modifier = modifier.draggable(drag).focusable(interaction).on_key(move |event| {
                let new = match event.key {
                    Key::Right => step() + sign * KEY_STEP,
                    Key::Left => step() - sign * KEY_STEP,
                    Key::Home => min,
                    Key::End => max,
                    _ => return false,
                };
                if event.pressed {
                    set(new);
                }
                true
            });
        }
        bar(ui, modifier, styles, interaction);
    }
}

pub(crate) fn touch_area(modifier: Modifier, interaction: Interaction) -> Modifier {
    modifier.touch_target().cursor(CursorIcon::ResizeHorizontal).hoverable(interaction)
}

#[track_caller]
pub(crate) fn bar(
    ui: &mut Ui<'_>,
    modifier: Modifier,
    styles: DragHandleStyles,
    interaction: Interaction,
) {
    ui.component(|ui| {
        let (theme, motion) = (ui.theme(), ui.theme().motion);
        let style = move || {
            if interaction.is_dragged() {
                styles.dragged
            } else if interaction.is_pressed() || interaction.is_focus_visible() {
                styles.pressed
            } else {
                styles.rest
            }
        };
        let size = ui.follow(Val::new(move || style().size), motion.fast_spatial);
        let corners = ui.follow(Val::new(move || style().shape), motion.fast_spatial);
        let color = ui.follow(Val::new(move || style().color), motion.fast_effects);
        let shape: Val<Shape> = corners.into();

        let modifier = focus_ring(modifier.size_of(size), ui, &theme, interaction, &shape);
        let modifier = modifier.background(color, shape.clone()).clip(shape);
        let tint = ui.content_color();
        ui.space(feedback(modifier, &theme, interaction, tint, Area::Bounds));
    });
}
