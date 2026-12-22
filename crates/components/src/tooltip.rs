use std::cell::Cell;
use std::rc::Rc;

use material3_tokens::{plain_tooltip, rich_tooltip};
use material3_ui::{
    Color, Constraints, Corners, Key, Layer, MeasureCx, Modifier, Path, Placement, Point, Popup,
    Role, Semantics, Shape, Size, Stack, State, Ui, Val, sleep,
};

use crate::button::Button;
use crate::color::ColorScheme;
use crate::setters::setters;
use crate::surface::Surface;
use crate::text::Text;
use crate::theme::Material;

const SHOWN: f64 = 1.5;
const CLOSED_SCALE: f32 = 0.8;

const PLAIN_MAX_WIDTH: f32 = 200.0;
const RICH_MAX_WIDTH: f32 = 320.0;
const CARET: Size = Size::new(16.0, 8.0);

const TITLE_BASELINE: f32 = 28.0;
const TEXT_BASELINE: f32 = 24.0;
const RICH_PADDING: f32 = 16.0;
const TEXT_SPACE: f32 = 16.0;
const ACTION_SPACE: f32 = 8.0;
const ACTION_MIN_HEIGHT: f32 = 36.0;

const TITLE: u32 = 0;
const TEXT: u32 = 1;
const ACTION: u32 = 2;

#[doc(alias = "TooltipAnchorPosition")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipPosition {
    #[default]
    Above,
    Below,
    Start,
    End,
}

impl TooltipPosition {
    pub(crate) fn place(self, p: &Placement, gap: f32) -> Point {
        let (anchor, area, size) = (p.anchor, p.area, p.size);
        let (above, below) = (anchor.y0 - gap - size.height, anchor.y1 + gap);
        let (left, right) = (anchor.x0 - gap - size.width, anchor.x1 + gap);
        let center = anchor.center() - size.to_rect().center();
        let at = match self {
            Self::Above => Point::new(center.x, if above < area.y0 { below } else { above }),
            Self::Below => {
                let fits = below + size.height <= area.y1;
                Point::new(center.x, if fits { below } else { above })
            }
            Self::Start | Self::End if (self == Self::Start) != p.rtl => {
                Point::new(if left < area.x0 { right } else { left }, center.y)
            }
            Self::Start | Self::End => {
                let fits = right + size.width <= area.x1;
                Point::new(if fits { right } else { left }, center.y)
            }
        };
        Point::new(
            at.x.min(area.x1 - size.width).max(area.x0),
            at.y.min(area.y1 - size.height).max(area.y0),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    Mouse,
    Focus,
    Finger,
    Program,
}

thread_local! {
    static OPEN: Cell<Option<TooltipState>> = const { Cell::new(None) };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipState {
    cause: State<Option<Cause>>,
    entered: State<bool>,
}

impl TooltipState {
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>) -> Self {
        Self { cause: ui.remember(|| None), entered: ui.remember(|| false) }
    }

    pub fn show(self) {
        self.open(Cause::Program);
    }

    pub fn dismiss(self) {
        self.cause.set(None);
        self.entered.set(false);
    }

    pub fn is_open(self) -> bool {
        self.cause.get().is_some()
    }

    fn open(self, cause: Cause) {
        if let Some(other) = OPEN.replace(Some(self))
            && other != self
        {
            other.dismiss();
        }
        self.cause.set(Some(cause));
    }

    fn is_open_for(self, cause: Cause) -> bool {
        self.cause.peek() == Some(cause)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TooltipColors {
    pub container: Val<Color>,
    pub content: Val<Color>,
    pub title: Val<Color>,
}

impl TooltipColors {
    pub fn plain(colors: &ColorScheme) -> Self {
        let content = colors.get(plain_tooltip::SUPPORTING_TEXT_COLOR);
        Self {
            container: colors.get(plain_tooltip::CONTAINER_COLOR).into(),
            content: content.into(),
            title: content.into(),
        }
    }

    pub fn rich(colors: &ColorScheme) -> Self {
        Self {
            container: colors.get(rich_tooltip::CONTAINER_COLOR).into(),
            content: colors.get(rich_tooltip::SUPPORTING_TEXT_COLOR).into(),
            title: colors.get(rich_tooltip::SUBHEAD_COLOR).into(),
        }
    }
}

#[doc(alias = "TooltipBox")]
#[doc(alias = "PlainTooltip")]
#[doc(alias = "RichTooltip")]
#[must_use = "call `show` to add the tooltip and what it belongs to"]
pub struct Tooltip {
    rich: bool,
    text: Rc<str>,
    title: Option<Rc<str>>,
    action: Option<Button>,
    content: Option<Rc<dyn Fn(&mut Ui<'_>)>>,
    modifier: Modifier,
    state: Option<TooltipState>,
    position: TooltipPosition,
    persistent: bool,
    manual: bool,
    caret: Option<Size>,
    max_width: f32,
    colors: Option<TooltipColors>,
    shape: Option<Corners>,
}

impl Tooltip {
    pub fn new(text: impl Into<Rc<str>>) -> Self {
        Self {
            rich: false,
            text: text.into(),
            title: None,
            action: None,
            content: None,
            modifier: Modifier::new(),
            state: None,
            position: TooltipPosition::default(),
            persistent: false,
            manual: false,
            caret: None,
            max_width: PLAIN_MAX_WIDTH,
            colors: None,
            shape: None,
        }
    }

    pub fn rich(text: impl Into<Rc<str>>) -> Self {
        Self { rich: true, max_width: RICH_MAX_WIDTH, ..Self::new(text) }
    }

    setters!(modifier);

    pub fn title(mut self, title: impl Into<Rc<str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn action(self, label: impl Into<Rc<str>>, f: impl Fn() + 'static) -> Self {
        self.action_button(Button::text(label).on_click(f))
    }

    pub fn action_button(mut self, button: Button) -> Self {
        self.action = Some(button);
        self.persistent()
    }

    pub fn content(mut self, content: impl Fn(&mut Ui<'_>) + 'static) -> Self {
        self.content = Some(Rc::new(content));
        self
    }

    #[doc(alias = "isPersistent")]
    #[doc(alias = "hasAction")]
    pub fn persistent(mut self) -> Self {
        self.persistent = true;
        self
    }

    pub fn state(mut self, state: TooltipState) -> Self {
        self.state = Some(state);
        self
    }

    #[doc(alias = "enableUserInput")]
    pub fn manual(mut self) -> Self {
        self.manual = true;
        self
    }

    pub fn position(mut self, position: TooltipPosition) -> Self {
        self.position = position;
        self
    }

    pub fn caret(self) -> Self {
        self.caret_size(CARET.width, CARET.height)
    }

    pub fn caret_size(mut self, width: f32, height: f32) -> Self {
        self.caret = Some(Size::new(width, height));
        self
    }

    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    pub fn colors(mut self, colors: TooltipColors) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn shape(mut self, corners: impl Into<Corners>) -> Self {
        self.shape = Some(corners.into());
        self
    }

    #[track_caller]
    pub fn show<R>(self, ui: &mut Ui<'_>, anchor: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        ui.component(|ui| {
            let state = self.state.unwrap_or_else(|| TooltipState::new(ui));
            let persistent = self.persistent;
            let hover = ui.interaction();
            ui.on_change(
                move || hover.is_hovered(),
                move |hovered| {
                    if !hovered && !persistent && state.is_open_for(Cause::Mouse) {
                        state.dismiss();
                    } else if hovered && !state.is_open_for(Cause::Focus) {
                        state.open(Cause::Mouse);
                    }
                },
            );
            let focused = ui.remember(|| false);
            ui.on_change(
                move || focused.get(),
                move |focused| {
                    if focused {
                        state.open(Cause::Focus);
                    } else if state.is_open_for(Cause::Focus) {
                        state.dismiss();
                    }
                },
            );
            let held = ui.remember(|| false);
            ui.on_change(
                move || held.get(),
                move |held| {
                    if held {
                        state.open(Cause::Finger);
                    }
                },
            );

            let mut modifier = self.modifier.clone();
            if !self.manual {
                modifier = modifier.hoverable(hover).focus_within(focused).long_press(held);
            }
            modifier = modifier.on_key(move |event| {
                if !event.pressed || state.cause.peek().is_none() {
                    return false;
                }
                match event.key {
                    Key::Tab if persistent && !event.modifiers.shift => state.entered.set(true),
                    Key::Escape if state.is_open_for(Cause::Focus) => state.dismiss(),
                    _ => return false,
                }
                true
            });
            Stack::new().modifier(modifier).stretch().show(ui, |ui| {
                let result = anchor(ui);
                ui.scope(move |ui| self.popup(ui, state, held));
                result
            })
        })
    }

    fn popup(&self, ui: &mut Ui<'_>, state: TooltipState, held: State<bool>) {
        let motion = ui.theme().motion;
        let cause = state.cause.get();
        let open = cause.is_some();
        ui.presence(open, motion.fast_effects, motion.fast_effects, |ui, alpha| {
            let is_brief = matches!(cause, Some(Cause::Finger | Cause::Program));
            let is_over = ui.remember(|| false);
            if is_brief && !self.persistent {
                ui.launch(cause, move || async move {
                    is_over.set(false);
                    sleep(SHOWN).await;
                    is_over.set(true);
                });
                ui.watch(move || {
                    if is_over.get() && !held.get() {
                        state.dismiss();
                    }
                });
            }

            let size = ui.anim(alpha.peek());
            ui.effect(open, move || size.animate_to(open as u8 as f32, motion.fast_spatial));
            let layer = Val::new(move || {
                let scale = CLOSED_SCALE + (1.0 - CLOSED_SCALE) * size.get();
                Layer { alpha: alpha.get(), ..Layer::scale(scale) }
            });

            let (position, target) = (self.position, ui.remember(Target::default));
            let mut popup = Popup::new(move |p| {
                let at = position.place(p, plain_tooltip::GAP_TRIGGER);
                target.set(Target::new(p, position, at));
                at
            });
            popup = if state.entered.get() { popup.modal() } else { popup.hint() };
            let popup = popup.inert(!open).on_dismiss(move || state.dismiss());

            let theme = ui.theme();
            let (colors, corners, elevation, style) = if self.rich {
                (
                    TooltipColors::rich(&theme.colors),
                    rich_tooltip::CONTAINER_SHAPE,
                    rich_tooltip::CONTAINER_ELEVATION,
                    rich_tooltip::SUPPORTING_TEXT_FONT,
                )
            } else {
                (
                    TooltipColors::plain(&theme.colors),
                    plain_tooltip::CONTAINER_SHAPE,
                    0.0,
                    plain_tooltip::SUPPORTING_TEXT_TYPE,
                )
            };
            let colors = self.colors.clone().unwrap_or(colors);
            let corners = self.shape.unwrap_or_else(|| theme.corners(corners));
            let mut semantics = Semantics::role(Role::Tooltip);
            if self.content.is_some() {
                semantics.label = Some(self.text.clone());
            }
            let (modifier, color) = Surface::new()
                .modifier(Modifier::new().layer(layer).shadow(elevation, corners))
                .color(colors.container)
                .content_color(colors.content)
                .shape(self.outline(ui, corners, target))
                .semantics(semantics)
                .decorate(ui);
            let modifier = modifier
                .width_in(plain_tooltip::MIN_WIDTH, self.max_width)
                .height_in(plain_tooltip::MIN_HEIGHT, f32::INFINITY);
            popup.show(ui, modifier, |ui| {
                ui.with_content(color, theme.style(style), |ui| {
                    if self.rich {
                        let parts = |ui: &mut Ui<'_>| self.parts(ui, colors.title, state);
                        ui.layout(Modifier::new(), arrange, parts);
                    } else {
                        let (x, y) =
                            (plain_tooltip::PADDING_HORIZONTAL, plain_tooltip::PADDING_VERTICAL);
                        self.body(ui, Modifier::new().padding_xy(x, y));
                    }
                });
            });
        });
    }

    fn outline(&self, ui: &mut Ui<'_>, corners: Corners, target: State<Target>) -> Val<Shape> {
        match self.caret {
            None => corners.into(),
            Some(caret) => {
                let shape = ui.derive(move || {
                    let target = target.get();
                    Shape::path(move |size, rtl| {
                        bubble(size, corners.resolve(size, rtl).0, caret, target)
                    })
                });
                shape.into()
            }
        }
    }

    fn body(&self, ui: &mut Ui<'_>, modifier: Modifier) {
        match &self.content {
            Some(content) => ui.stack(modifier, |ui| content(ui)),
            None => Text::new(self.text.clone()).modifier(modifier).show(ui),
        }
    }

    fn parts(&self, ui: &mut Ui<'_>, title_color: Val<Color>, state: TooltipState) {
        if let Some(title) = &self.title {
            Text::new(title.clone())
                .style(rich_tooltip::SUBHEAD_FONT)
                .color(title_color)
                .modifier(Modifier::new().layout_id(TITLE))
                .show(ui);
        }
        self.body(ui, Modifier::new().layout_id(TEXT));
        if let Some(button) = self.action.clone() {
            let f = button.on_click.clone();
            let button = button.on_click(move || {
                state.dismiss();
                if let Some(f) = &f {
                    f();
                }
            });
            button.modifier(Modifier::new().layout_id(ACTION)).show(ui);
        }
    }
}

fn arrange(cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
    let [title, text, action] = [TITLE, TEXT, ACTION].map(|id| cx.find(id));
    let inner = c.loose().shrink(2.0 * RICH_PADDING, 0.0);
    let mut width = 0.0f32;
    for i in [title, text, action].into_iter().flatten() {
        width = width.max(cx.measure(i, inner).width);
    }
    let width = c.constrain_width(width + 2.0 * RICH_PADDING);

    let mut y = 0.0;
    let mut put = |cx: &mut MeasureCx<'_>, i: usize, above: f32, below: f32| {
        cx.place_start(i, RICH_PADDING, y + above, width);
        y += above + cx.size(i).height + below;
    };
    let to_baseline = |cx: &MeasureCx<'_>, i: usize, distance: f32| {
        (cx.round(distance) - cx.baseline(i).unwrap_or(0.0)).max(0.0)
    };
    if let Some(i) = title {
        put(cx, i, to_baseline(cx, i, TITLE_BASELINE), 0.0);
    }
    if let Some(i) = text {
        if title.is_some() || action.is_some() {
            put(cx, i, to_baseline(cx, i, TEXT_BASELINE), TEXT_SPACE);
        } else {
            put(cx, i, plain_tooltip::PADDING_VERTICAL, plain_tooltip::PADDING_VERTICAL);
        }
    }
    if let Some(i) = action {
        let rest = ACTION_MIN_HEIGHT - cx.size(i).height;
        put(cx, i, 0.0, rest.max(ACTION_SPACE));
    }
    Size::new(width, c.constrain_height(y))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Target {
    center: Point,
    direction: Point,
}

impl Target {
    fn new(p: &Placement, position: TooltipPosition, at: Point) -> Self {
        let direction = match position {
            TooltipPosition::Above | TooltipPosition::Below => {
                Point::new(0.0, (p.anchor.y0 - at.y).signum())
            }
            TooltipPosition::Start | TooltipPosition::End => {
                Point::new((p.anchor.x0 - at.x).signum(), 0.0)
            }
        };
        Self { center: p.anchor.center() - at, direction }
    }
}

fn bubble(size: Size, radii: [f32; 4], caret: Size, target: Target) -> Path {
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let (Size { width, height }, out) = (size, target.direction);
    let half = caret.width / 2.0;
    let fit = |at: f32, length: f32, first: f32, last: f32| {
        let (low, high) = (first + half, length - last - half);
        if low <= high { at.clamp(low, high) } else { length / 2.0 }
    };
    let base = if out.y > 0.0 {
        Point::new(fit(target.center.x, width, bottom_left, bottom_right), height)
    } else if out.y < 0.0 {
        Point::new(fit(target.center.x, width, top_left, top_right), 0.0)
    } else if out.x > 0.0 {
        Point::new(width, fit(target.center.y, height, top_right, bottom_right))
    } else {
        Point::new(0.0, fit(target.center.y, height, top_left, bottom_left))
    };
    let along = Point::new(out.y, -out.x) * half;
    Path::build(|path| {
        path.rrect(size.to_rect(), radii);
        path.move_to(base + along).line_to(base + out * caret.height).line_to(base - along);
        path.close();
    })
}
