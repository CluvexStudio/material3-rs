use std::rc::Rc;

use material3_locale::Label;
use material3_tokens::{ShapeKey, sheet_bottom as tokens};
use material3_ui::{
    Align, Anchored, Anim, Axis, BackGesture, Color, Column, Constraints, Drag, Easing, Insets,
    Layer, MeasureCx, Modifier, Motion, NestedScroll, Point, Popup, Role, ScrollSource, Semantics,
    Shape, Size, Stack, State, Ui, Val, untracked,
};

use crate::scrim::Scrim;
use crate::setters::{Slot, setters, slots};
use crate::surface::Surface;
use crate::theme::Material;
use crate::tooltip::Tooltip;

const MAX_WIDTH: f32 = 640.0;
const PEEK_HEIGHT: f32 = 56.0;
const HANDLE_PADDING: f32 = 22.0;

const DRAG_DISTANCE: f32 = 56.0;
const FLING: f32 = 125.0;
const DAMPENING_ZONE: f32 = 125.0;

const BACK_SHRINK: Size = Size::new(48.0, 24.0);
const BACK_EASING: Easing = Easing::Cubic([0.1, 0.1, 0.0, 1.0]);

const SHEET: u32 = 0;
const SNACKBAR: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetValue {
    Hidden,
    PartiallyExpanded,
    Expanded,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SheetState {
    position: Anchored<SheetValue>,
    start: State<SheetValue>,
    motion: State<[Motion; 2]>,
}

impl SheetState {
    #[doc(alias = "rememberBottomSheetState")]
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>) -> Self {
        ui.component(|ui| Self {
            position: ui.anchored(SheetValue::Hidden).thresholds(|_| DRAG_DISTANCE, FLING),
            start: ui.remember(|| SheetValue::PartiallyExpanded),
            motion: ui.remember(|| [Motion::Snap; 2]),
        })
    }

    #[doc(alias = "targetValue")]
    pub fn value(self) -> SheetValue {
        self.position.target()
    }

    #[doc(alias = "requireOffset")]
    pub fn offset(self) -> f32 {
        self.position.offset()
    }

    pub fn expansion(self) -> f32 {
        self.position.progress(SheetValue::PartiallyExpanded, SheetValue::Expanded)
    }

    pub fn expand(self) {
        self.go(SheetValue::Expanded);
    }

    #[doc(alias = "partialExpand")]
    pub fn collapse(self) {
        self.go(SheetValue::PartiallyExpanded);
    }

    fn go(self, to: SheetValue) {
        if self.is_at(SheetValue::Hidden) {
            self.start.set(to);
        } else {
            self.animate_to(to);
        }
    }

    fn animate_to(self, to: SheetValue) {
        let (position, [up, down]) = (self.position, self.motion.peek());
        untracked(|| {
            let to = if self.can_rest(to) { to } else { SheetValue::Expanded };
            let is_higher = position.offset_of(to).is_none_or(|at| at < position.offset());
            position.animate_to(to, if is_higher { up } else { down });
        });
    }

    fn take_start(self) -> SheetValue {
        let start = self.start.peek();
        self.start.set(SheetValue::PartiallyExpanded);
        start
    }

    fn is_at(self, value: SheetValue) -> bool {
        untracked(|| self.value()) == value
    }

    fn can_rest(self, at: SheetValue) -> bool {
        let is_known = |at| untracked(|| self.position.offset_of(at)).is_some();
        is_known(at) || !is_known(SheetValue::Expanded)
    }

    fn top(self) -> f32 {
        self.position.offset_of(SheetValue::Expanded).unwrap_or(0.0)
    }
}

#[doc(alias = "ModalBottomSheet")]
#[doc(alias = "BottomSheetScaffold")]
#[must_use = "call `show` to add the sheet"]
pub struct BottomSheet<'a> {
    modal: bool,
    open: bool,
    on_dismiss: Option<Rc<dyn Fn()>>,
    state: Option<SheetState>,
    peek_height: Option<f32>,
    can_peek: bool,
    gestures: bool,
    max_width: f32,
    has_handle: bool,
    drag_handle: Option<Slot<'a>>,
    over: Option<Slot<'a>>,
    snackbar: Option<Slot<'a>>,
    color: Option<Val<Color>>,
    content_color: Option<Val<Color>>,
    shape: Option<Val<Shape>>,
    elevation: f32,
    scrim_color: Option<Color>,
    modifier: Modifier,
}

impl<'a> BottomSheet<'a> {
    pub fn modal(open: bool) -> Self {
        Self {
            modal: true,
            open,
            on_dismiss: None,
            state: None,
            peek_height: None,
            can_peek: true,
            gestures: true,
            max_width: MAX_WIDTH,
            has_handle: true,
            drag_handle: None,
            over: None,
            snackbar: None,
            color: None,
            content_color: None,
            shape: None,
            elevation: 0.0,
            scrim_color: None,
            modifier: Modifier::new(),
        }
    }

    pub fn standard(open: bool) -> Self {
        Self {
            modal: false,
            peek_height: Some(PEEK_HEIGHT),
            elevation: tokens::DOCKED_STANDARD_CONTAINER_ELEVATION,
            ..Self::modal(open)
        }
    }

    #[doc(alias = "onDismissRequest")]
    pub fn on_dismiss(mut self, f: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    pub fn state(mut self, state: SheetState) -> Self {
        self.state = Some(state);
        self
    }

    #[doc(alias = "sheetPeekHeight")]
    pub fn peek_height(mut self, height: f32) -> Self {
        self.peek_height = Some(height);
        self
    }

    pub fn skip_partially_expanded(mut self) -> Self {
        self.can_peek = false;
        self
    }

    #[doc(alias = "sheetGesturesEnabled")]
    pub fn gestures(mut self, enabled: bool) -> Self {
        self.gestures = enabled;
        self
    }

    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    slots! {
        drag_handle
        over
        snackbar
    }

    pub fn without_drag_handle(mut self) -> Self {
        self.has_handle = false;
        self
    }

    pub fn color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn content_color(mut self, color: impl Into<Val<Color>>) -> Self {
        self.content_color = Some(color.into());
        self
    }

    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    pub fn elevation(mut self, elevation: f32) -> Self {
        self.elevation = elevation;
        self
    }

    pub fn scrim_color(mut self, color: Color) -> Self {
        self.scrim_color = Some(color);
        self
    }

    setters!(modifier);

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| self.build(ui, content));
    }

    fn build(mut self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        let mut slide = Slide::new(ui, &self);
        let fill = Modifier::new().fill();
        if self.modal {
            let shade = {
                let state = slide.state;
                let shade = Val::new(move || (state.value() != SheetValue::Hidden) as u8 as f32);
                ui.follow(shade, ui.theme().motion.default_effects)
            };
            if slide.is_present(ui, Some(shade)) {
                Popup::window().inert(!self.open).show(ui, Modifier::new(), |ui| {
                    slide.inset = ui.safe_area().bottom;
                    let mut scrim = Scrim::new(shade).color(self.scrim_color);
                    if let Some(dismiss) = slide.dismiss.clone() {
                        scrim = scrim.on_click(ui.label(Label::CloseSheet), move || dismiss());
                    }
                    ui.layout(fill, slide.arrange(), |ui| {
                        self.show_sheet(ui, &slide, content);
                        scrim.show(ui);
                    });
                });
            }
            return;
        }

        let insets = ui.safe_area();
        slide.inset = insets.bottom;
        let is_present = slide.is_present(ui, None);
        ui.layout(fill, slide.arrange(), |ui| {
            if let Some(screen) = self.over.take() {
                let rest = Insets { bottom: slide.peek().unwrap_or(insets.bottom), ..insets };
                ui.with_safe_area(rest, |ui| Stack::new().stretch().show(ui, screen));
            }
            let snackbar = self.snackbar.take();
            if is_present {
                self.show_sheet(ui, &slide, content);
            }
            if let Some(snackbar) = snackbar {
                let slide = slide.clone();
                let edge = Val::new(move || Point::new(0.0, slide.snackbar_edge()));
                let modifier = Modifier::new().layout_id(SNACKBAR).offset(edge);
                Stack::new().modifier(modifier).show(ui, snackbar);
            }
        });
    }

    fn show_sheet(self, ui: &mut Ui<'_>, slide: &Slide, content: impl FnOnce(&mut Ui<'_>)) {
        let (theme, insets, state) = (ui.theme(), ui.safe_area(), slide.state);
        let back = {
            let slide = slide.clone();
            ui.on_back(self.open && slide.dismiss.is_some(), move || slide.go_back())
        };

        let place = Val::new(move || Point::new(0.0, state.offset()));
        let mut modifier = Modifier::new()
            .layout_id(SHEET)
            .z_index(self.modal as u8 as f32)
            .then(self.modifier)
            .width_in(0.0, self.max_width)
            .fill_width()
            .offset(place);
        if self.gestures && self.open {
            let owner = slide.clone();
            let drag = Drag::new(Axis::Vertical, move |event| {
                state.position.drag(event.delta.y);
            });
            modifier = modifier
                .nested_scroll(Rc::new(slide.clone()))
                .draggable(drag.on_end(move |velocity| owner.let_go(velocity.y)));
        }
        let [outer, inner] = [0, 1].map(|i| {
            let slide = slide.clone();
            Val::new(move || slide.layers(back)[i])
        });
        let color =
            self.color.unwrap_or_else(|| theme.color(tokens::DOCKED_CONTAINER_COLOR).into());
        let corners = || theme.corners(tokens::DOCKED_CONTAINER_SHAPE).into();
        let mut surface = Surface::new()
            .modifier(modifier.layer(outer))
            .color(color)
            .shape(self.shape.unwrap_or_else(corners))
            .elevation(self.elevation);
        if let Some(color) = self.content_color {
            surface = surface.content_color(color);
        }
        if self.modal {
            let title = ui.label(Label::BottomSheetPaneTitle);
            surface = surface.semantics(Semantics::role(Role::Dialog).label(title));
        }
        let (modifier, color) = surface.decorate(ui);

        let measure = move |cx: &mut MeasureCx<'_>, c: Constraints| {
            let free = c.shrink(0.0, insets.top + insets.bottom);
            let own = cx.measure(0, free);
            cx.place(0, 0.0, 0.0);
            let is_full = own.height >= free.max_height;
            let height = if is_full { c.max_height } else { own.height + insets.bottom };
            c.constrain(Size::new(own.width, height))
        };
        let below_bar = Val::new(move || Point::new(0.0, (insets.top - state.offset()).max(0.0)));
        ui.layout(modifier, measure, |ui| {
            let modifier = Modifier::new().fill_width().offset(below_bar).layer(inner);
            Column::new().modifier(modifier).show(ui, |ui| {
                ui.with_color(color, |ui| {
                    if self.has_handle {
                        slide.show_handle(ui, self.drag_handle);
                    }
                    let focused = ui.remember(|| false);
                    ui.on_change(
                        move || focused.get(),
                        move |focused| {
                            if focused {
                                state.expand();
                            }
                        },
                    );
                    let modifier = Modifier::new().fill_width().focus_within(focused);
                    let rest = Insets { top: 0.0, bottom: 0.0, ..insets };
                    ui.with_safe_area(rest, |ui| {
                        Column::new().modifier(modifier).show(ui, content);
                    });
                });
            });
        });
    }
}

#[derive(Clone)]
struct Slide {
    state: SheetState,
    open: bool,
    can_peek: bool,
    peek_height: Option<f32>,
    inset: f32,
    dismiss: Option<Rc<dyn Fn()>>,
    size: State<Size>,
}

impl Slide {
    fn new(ui: &mut Ui<'_>, sheet: &BottomSheet<'_>) -> Self {
        let (motion, open) = (ui.theme().motion, sheet.open);
        let state = sheet.state.unwrap_or_else(|| SheetState::new(ui));
        state.motion.set([motion.default_spatial, motion.fast_effects]);
        ui.remember(|| {
            if open && state.is_at(SheetValue::Hidden) {
                state.position.snap_to(state.take_start());
            }
        });

        let wishes = ui.remember(|| 0u32);
        wishes.get();
        let dismiss = sheet.on_dismiss.clone().map(|f| -> Rc<dyn Fn()> {
            Rc::new(move || {
                wishes.update(|count| *count += 1);
                f();
            })
        });
        Self {
            state,
            open,
            can_peek: sheet.can_peek,
            peek_height: sheet.peek_height,
            inset: 0.0,
            dismiss,
            size: ui.remember(|| Size::ZERO),
        }
    }

    fn is_present(&self, ui: &mut Ui<'_>, shade: Option<Anim<f32>>) -> bool {
        let position = self.state.position;
        let is_gone = ui.derive(move || {
            let floor = position.offset_of(SheetValue::Hidden);
            position.target() == SheetValue::Hidden
                && floor.is_none_or(|floor| position.offset() >= floor)
                && shade.is_none_or(|shade| shade.get() <= 0.0)
        });
        self.open || !is_gone.get()
    }

    fn peek(&self) -> Option<f32> {
        self.peek_height.map(|height| height + self.inset)
    }

    fn arrange(&self) -> impl Fn(&mut MeasureCx<'_>, Constraints) -> Size + 'static {
        let slide = self.clone();
        move |cx, c| slide.measure(cx, c)
    }

    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let size = c.max();
        let (sheet, snackbar) = (cx.find(SHEET), cx.find(SNACKBAR));
        for i in (0..cx.len()).filter(|i| ![sheet, snackbar].contains(&Some(*i))) {
            cx.measure(i, Constraints::fixed(size));
            cx.place(i, 0.0, 0.0);
        }
        if let Some(snackbar) = snackbar {
            let own = cx.measure(snackbar, Constraints::up_to(size));
            cx.place(snackbar, (size.width - own.width) / 2.0, -own.height);
        }
        let peek = self.peek().map(|peek| peek.min(size.height));
        let own = sheet.map_or(Size::ZERO, |sheet| {
            let least = peek.unwrap_or(0.0);
            let c = Constraints { min_height: least, ..Constraints::up_to(size) };
            let own = cx.measure(sheet, c);
            cx.place(sheet, (size.width - own.width) / 2.0, 0.0);
            own
        });
        if !cx.is_intrinsic() {
            self.size.set(own);
            let part = peek.unwrap_or(own.height / 2.0);
            let can_hide =
                self.dismiss.is_some() || !self.open || self.state.value() == SheetValue::Hidden;
            let places = [
                (SheetValue::Expanded, own.height, true),
                (SheetValue::PartiallyExpanded, part, self.can_peek && part < own.height),
                (SheetValue::Hidden, 0.0, can_hide),
            ];
            let places = places.into_iter().filter(|place| place.2);
            let position = self.state.position;
            position.set_anchors(places.map(|(at, height, _)| (at, size.height - height)));
            self.follow_application();
        }
        size
    }

    fn follow_application(&self) {
        let (state, position) = (self.state, self.state.position);
        let is_closed = state.is_at(SheetValue::Hidden) && !position.is_dragged();
        if self.open && is_closed {
            let last = untracked(|| position.settled());
            let start = state.take_start();
            state.animate_to(if last == SheetValue::Hidden { start } else { last });
        } else if !self.open && !is_closed {
            state.animate_to(SheetValue::Hidden);
        }
    }

    fn snackbar_edge(&self) -> f32 {
        let state = self.state;
        let floor = state.top() + self.size.get().height - self.inset;
        let part = state.position.offset_of(SheetValue::PartiallyExpanded).unwrap_or(floor);
        let above_sheet = state.offset().max(part).min(floor);
        above_sheet + (floor - above_sheet) * state.expansion()
    }

    fn layers(&self, back: BackGesture) -> [Layer; 2] {
        let (size, offset) = (self.size.get(), self.state.offset());
        let (width, height) = (size.width.max(1.0), size.height.max(1.0));
        let layer = |x: f32, y: f32, pivot: f32| Layer {
            scale: Point::new(x, y),
            origin: Point::new(0.5, pivot),
            ..Layer::default()
        };
        let back = BACK_EASING.apply(back.progress());
        if back > 0.0 {
            let x = 1.0 - back * BACK_SHRINK.width.min(width) / width;
            let y = 1.0 - back * BACK_SHRINK.height.min(height) / height;
            return [layer(x, y, (offset + height) / height), layer(1.0, x / y.max(0.01), 0.0)];
        }
        let stretch = 1.0 + (self.state.top() - offset).max(0.0) / height;
        [layer(1.0, stretch, 0.0), layer(1.0, 1.0 / stretch, 0.0)]
    }

    fn go_back(&self) {
        let state = self.state;
        if state.is_at(SheetValue::Expanded) && state.can_rest(SheetValue::PartiallyExpanded) {
            state.collapse();
        } else if let Some(dismiss) = &self.dismiss {
            dismiss();
        }
    }

    fn let_go(&self, velocity: f32) {
        let position = self.state.position;
        let floor = untracked(|| position.offset_of(SheetValue::Hidden));
        let velocity = match floor {
            Some(floor) if velocity > 0.0 => {
                let part = ((floor - position.anim().peek()) / DAMPENING_ZONE).min(1.0);
                (velocity * part * part).max(velocity.min(FLING))
            }
            _ => velocity,
        };
        let [motion, _] = self.state.motion.peek();
        if position.release(velocity, motion) == SheetValue::Hidden
            && let Some(dismiss) = &self.dismiss
        {
            dismiss();
        }
    }

    fn is_at_top(&self) -> bool {
        untracked(|| self.state.offset() <= self.state.top())
    }

    fn show_handle(&self, ui: &mut Ui<'_>, custom: Option<Slot<'_>>) {
        let name = ui.label(Label::BottomSheetDragHandleDescription);
        let (state, dismiss) = (self.state, self.dismiss.clone());
        let after = match dismiss {
            Some(_) => Label::BottomSheetDismissDescription,
            None => Label::BottomSheetCollapseDescription,
        };
        let actions = [Label::BottomSheetExpandDescription, after].map(|label| ui.label(label));
        let semantics = Val::new(move || {
            let is_expanded = state.value() == SheetValue::Expanded;
            Semantics::role(Role::Button)
                .label(name)
                .description(actions[is_expanded as usize])
                .expanded(is_expanded)
        });
        let surface = Surface::new().color(Color::TRANSPARENT).on_click(move || match &dismiss {
            _ if state.is_at(SheetValue::PartiallyExpanded) => state.expand(),
            Some(dismiss) => dismiss(),
            None => state.collapse(),
        });

        let middle = Stack::new().modifier(Modifier::new().fill_width()).align(Align::CENTER);
        middle.show(ui, |ui| {
            let (modifier, _) = surface.decorate(ui);
            Stack::new().modifier(modifier.semantics(semantics)).show(ui, |ui| {
                Tooltip::new(name).show(ui, |ui| match custom {
                    Some(handle) => handle(ui),
                    None => handle_bar(ui),
                });
            });
        });
    }
}

pub(crate) fn handle_bar(ui: &mut Ui<'_>) {
    let theme = ui.theme();
    let color = theme.color(tokens::DOCKED_DRAG_HANDLE_COLOR);
    let (width, height) = (tokens::DOCKED_DRAG_HANDLE_WIDTH, tokens::DOCKED_DRAG_HANDLE_HEIGHT);
    let bar = Modifier::new().padding_xy(0.0, HANDLE_PADDING).size(width, height);
    ui.space(bar.background(color, theme.corners(ShapeKey::CornerExtraLarge)));
}

impl NestedScroll for Slide {
    fn pre_scroll(&self, axis: Axis, delta: f32, source: ScrollSource) -> f32 {
        if axis != Axis::Vertical || delta <= 0.0 || self.is_at_top() {
            return 0.0;
        }
        match source {
            ScrollSource::User => -self.state.position.drag(-delta),
            ScrollSource::Wheel => {
                self.state.expand();
                delta
            }
            ScrollSource::Fling => 0.0,
        }
    }

    fn post_scroll(&self, axis: Axis, _consumed: f32, left: f32, source: ScrollSource) -> f32 {
        if axis != Axis::Vertical || source != ScrollSource::User || left == 0.0 {
            return 0.0;
        }
        -self.state.position.drag(-left)
    }

    fn pre_fling(&self, axis: Axis, velocity: f32) -> f32 {
        if axis != Axis::Vertical || !self.state.position.is_dragged() {
            return 0.0;
        }
        let velocity = if self.is_at_top() { 0.0 } else { velocity };
        self.let_go(-velocity);
        velocity
    }
}
