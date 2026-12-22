use std::ops::RangeInclusive;
use std::rc::Rc;

use material3_tokens::ShapeKey;
use material3_ui::{
    Anim, Axis, Color, Constraints, Insets, LazyState, MeasureCx, Modifier, Motion, Point, Role,
    Scrollable, Scroller, Semantics, Shape, Size, State, Ui, Val, resting_place,
};

use crate::carousel_keylines::{Kind, Plan, Strategy};
use crate::setters::setters;
use crate::theme::Material;

const GLIDE: Motion = Motion::spring(1.0, 1500.0);
const LONG_WAY: f32 = 3.0;
const SMALL_WIDTHS: (f32, f32) = (40.0, 56.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarouselState {
    scroll: Anim<f32>,
    strategy: State<Option<Rc<Strategy>>>,
    current: State<usize>,
    goal: State<Option<usize>>,
}

impl CarouselState {
    #[track_caller]
    pub fn new(ui: &mut Ui<'_>, first: usize) -> Self {
        ui.component(|ui| Self {
            scroll: ui.anim(0.0),
            strategy: ui.remember(|| None),
            current: ui.remember(|| first),
            goal: ui.remember(|| Some(first)),
        })
    }

    pub fn current(self) -> usize {
        self.current.get()
    }

    pub fn target(self) -> usize {
        self.goal.get().unwrap_or_else(|| self.current())
    }

    pub fn scroll_to(self, index: usize) {
        if let Some((_, rest)) = self.choose(index) {
            self.scroll.snap_to(rest);
        }
    }

    pub fn animate_to(self, index: usize) {
        let Some((strategy, rest)) = self.choose(index) else { return };
        let way = rest - self.scroll.peek();
        let longest = strategy.plan.space.max(LONG_WAY * strategy.step());
        if way.abs() > longest {
            self.scroll.snap_to(rest - longest.copysign(way));
        }
        self.scroll.animate_to(rest, GLIDE);
    }

    fn choose(self, index: usize) -> Option<(Rc<Strategy>, f32)> {
        let strategy = self.strategy.peek();
        let last = strategy.as_ref().map_or(usize::MAX, |strategy| strategy.plan.count - 1);
        self.goal.set(Some(index.min(last)));
        strategy.map(|strategy| (strategy.clone(), strategy.rest(index)))
    }

    fn adapt(self, plan: Plan) -> Option<Rc<Strategy>> {
        let old = self.strategy.peek();
        if old.as_ref().is_some_and(|old| old.plan == plan) {
            return old;
        }
        let new = Strategy::new(plan).map(Rc::new);
        if let Some(new) = &new {
            let goal = self.goal.peek().map(|goal| goal.min(plan.count - 1));
            self.goal.set(goal);
            let item = goal.unwrap_or_else(|| self.current.peek());
            let past = old.map_or(0.0, |old| (self.scroll.peek() - old.rest(item)) / old.step());
            let is_gliding = self.scroll.is_running();
            self.scroll.snap_to(new.rest(item) + past * new.step());
            if is_gliding {
                self.scroll.animate_to(new.rest(item), GLIDE);
            }
        }
        self.strategy.set(new.clone());
        new
    }

    fn publish(self, strategy: &Strategy) {
        let scroll = self.scroll.peek();
        let away = |item| (strategy.rest(item) - scroll).abs();
        let closest = closest(strategy, scroll);
        let goal = self.goal.peek().filter(|&goal| away(goal) <= away(closest));
        self.current.set(goal.unwrap_or(closest));
    }
}

fn closest(strategy: &Strategy, scroll: f32) -> usize {
    let place = |item| strategy.rest(item) - scroll;
    resting_place(strategy.plan.count, strategy.step(), 1.0, 0.0, 0.0, place)
}

struct Gestures {
    state: CarouselState,
    max_fling: Option<usize>,
}

impl Scrollable for Gestures {
    fn scroll_by(&self, delta: f32) -> f32 {
        let CarouselState { scroll, strategy, goal, .. } = self.state;
        let max = strategy.peek_with(|s| s.as_ref().map_or(0.0, |s| s.max_scroll()));
        let from = scroll.peek();
        let to = (from + delta).clamp(0.0, max);
        if to != from {
            goal.set(None);
            scroll.snap_to(to);
        }
        to - from
    }

    fn glide_by(&self, distance: f32) {
        let state = self.state;
        let Some(strategy) = state.strategy.peek() else { return };
        let to = (state.scroll.peek() + distance).clamp(0.0, strategy.max_scroll());
        if self.max_fling.is_some() {
            state.animate_to(closest(&strategy, to));
        } else {
            state.goal.set(None);
            state.scroll.animate_to(to, GLIDE);
        }
    }

    fn stop(&self) {
        if self.state.scroll.is_running() {
            self.state.goal.set(None);
            self.state.scroll.stop();
        }
    }

    fn position(&self) -> Option<(f32, f32)> {
        let strategy = self.state.strategy.peek()?;
        Some((self.state.scroll.peek(), strategy.max_scroll()))
    }

    fn settle(&self, distance: f32, velocity: f32) -> Option<f32> {
        let CarouselState { scroll, strategy, .. } = self.state;
        let most = self.max_fling.filter(|_| !scroll.is_running())? as f32;
        let (strategy, from) = (strategy.peek()?, scroll.peek());
        let place = |item| strategy.rest(item) - from;
        let (count, step) = (strategy.plan.count, strategy.step());
        Some(place(resting_place(count, step, most, distance, velocity, place)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarouselItem {
    pub index: usize,
    state: CarouselState,
}

impl CarouselItem {
    pub fn width(self) -> f32 {
        let scroll = self.state.scroll.get();
        self.state.strategy.with(|strategy| {
            strategy.as_ref().map_or(0.0, |strategy| strategy.item(self.index, scroll).size)
        })
    }

    pub fn full_width(self) -> f32 {
        self.state.strategy.with(|s| s.as_ref().map_or(0.0, |s| s.item_size()))
    }

    pub fn inset(self) -> f32 {
        (self.full_width() - self.width()) / 2.0
    }

    fn reveal(self) {
        if self.inset() > 0.5 {
            self.state.animate_to(self.index);
        }
    }
}

#[doc(alias = "HorizontalMultiBrowseCarousel")]
#[doc(alias = "HorizontalUncontainedCarousel")]
#[doc(alias = "HorizontalCenteredHeroCarousel")]
#[must_use = "call `show` to add the carousel"]
pub struct Carousel {
    plan: Plan,
    state: Option<CarouselState>,
    modifier: Modifier,
    label: Option<Rc<str>>,
    padding: Insets,
    max_fling: Option<usize>,
    scrollable: bool,
    shape: Option<Val<Shape>>,
    border: Option<(Val<f32>, Val<Color>)>,
}

impl Carousel {
    pub fn multi_browse(count: usize, item_width: f32) -> Self {
        Self::new(count, Kind::MultiBrowse(item_width), Some(1))
    }

    pub fn uncontained(count: usize, item_width: f32) -> Self {
        Self::new(count, Kind::Uncontained(item_width), None)
    }

    pub fn hero(count: usize) -> Self {
        Self::new(count, Kind::Hero { size: None, centered: false }, Some(1))
    }

    pub fn centered_hero(count: usize) -> Self {
        Self::new(count, Kind::Hero { size: None, centered: true }, Some(1))
    }

    fn new(count: usize, kind: Kind, max_fling: Option<usize>) -> Self {
        let (spacing, padding) = (0.0, (0.0, 0.0));
        let plan = Plan { kind, count, space: 0.0, spacing, padding, small: SMALL_WIDTHS };
        Self {
            plan,
            state: None,
            modifier: Modifier::new(),
            label: None,
            padding: Insets::ZERO,
            max_fling,
            scrollable: true,
            shape: None,
            border: None,
        }
    }

    setters!(modifier label);

    pub fn state(mut self, state: CarouselState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn item_width(mut self, width: f32) -> Self {
        self.plan.kind = match self.plan.kind {
            Kind::MultiBrowse(_) => Kind::MultiBrowse(width),
            Kind::Uncontained(_) => Kind::Uncontained(width),
            Kind::Hero { centered, .. } => Kind::Hero { size: Some(width), centered },
        };
        self
    }

    pub fn small_widths(mut self, widths: RangeInclusive<f32>) -> Self {
        let least = widths.start().max(0.0);
        self.plan.small = (least, widths.end().max(least));
        self
    }

    pub fn spaced(mut self, gap: f32) -> Self {
        self.plan.spacing = gap.max(0.0);
        self
    }

    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self.plan.padding = (self.padding.start, self.padding.end);
        self
    }

    pub fn max_fling(mut self, items: usize) -> Self {
        self.max_fling = Some(items.max(1));
        self
    }

    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    pub fn border(mut self, width: impl Into<Val<f32>>, color: impl Into<Val<Color>>) -> Self {
        self.border = Some((width.into(), color.into()));
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl Fn(&mut Ui<'_>, CarouselItem) + 'static) {
        ui.component(|ui| {
            let own = CarouselState::new(ui, 0);
            let state = self.state.unwrap_or(own);
            let shape =
                self.shape.unwrap_or_else(|| ui.theme().corners(ShapeKey::CornerExtraLarge).into());
            let border = self.border;
            let item = move |ui: &mut Ui<'_>, index: usize| {
                let item = CarouselItem { index, state };
                let focused = ui.remember(|| false);
                let follow = move |focused| {
                    if focused {
                        item.reveal();
                    }
                };
                ui.on_change(move || focused.get(), follow);
                let mut modifier = Modifier::new().focus_within(focused);
                if let Some((width, color)) = border.clone() {
                    modifier = modifier.border(width, color, shape.clone());
                }
                ui.layout(modifier.clip(shape.clone()), show_middle, |ui| content(ui, item));
            };

            let gestures = Gestures { state, max_fling: self.max_fling };
            let scroller = Scroller::new(gestures, Axis::Horizontal).enabled(self.scrollable);
            let mut semantics = Semantics::role(Role::List);
            semantics.label = self.label;
            let modifier = self.modifier.semantics(semantics).scroller(scroller).clip(Shape::RECT);
            ui.lazy_layout(modifier, row(self.plan, self.padding, state), item);
        });
    }
}

fn row(
    plan: Plan,
    padding: Insets,
    state: CarouselState,
) -> impl Fn(&mut MeasureCx<'_>, Constraints) -> Size {
    move |cx, c| {
        let spacing = cx.round(plan.spacing);
        let plan = Plan { space: c.max_width, spacing, ..plan };
        let Some(strategy) = state.adapt(plan) else { return c.min() };
        let scroll = state.scroll.get().clamp(0.0, strategy.max_scroll());
        state.publish(&strategy);

        let full = cx.ceil(strategy.item_size());
        let inner = |height: f32| (height - padding.height()).max(0.0);
        let (min_height, max_height) = (inner(c.min_height), inner(c.max_height));
        let mut height = 0.0_f32;
        for index in strategy.items(scroll) {
            let part = strategy.item(index, scroll);
            let (start, end) = (cx.round(part.start()), cx.round(part.end()));
            let width = end - start;
            let item = cx.item(index);
            let constraints = Constraints::new(width, full.max(width), min_height, max_height);
            height = height.max(cx.measure(item, constraints).height);
            cx.place_start(item, start, padding.top, c.max_width);
        }
        c.constrain(Size::new(c.max_width, height + padding.height()))
    }
}

fn show_middle(cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
    let mut height = c.min_height;
    for child in 0..cx.len() {
        let size = cx.measure(child, Constraints { min_width: c.max_width, ..c });
        cx.place(child, (c.min_width - size.width) / 2.0, 0.0);
        height = height.max(size.height);
    }
    Size::new(c.min_width, height)
}

#[doc(alias = "carouselParallaxScrollEffect")]
#[must_use = "call `show` to add the item"]
pub struct Parallax {
    list: LazyState,
    index: usize,
    modifier: Modifier,
    shape: Option<Val<Shape>>,
    border: Option<(Val<f32>, Val<Color>)>,
}

impl Parallax {
    pub fn new(list: LazyState, index: usize) -> Self {
        Self { list, index, modifier: Modifier::new(), shape: None, border: None }
    }

    setters!(modifier);

    pub fn shape(mut self, shape: impl Into<Val<Shape>>) -> Self {
        self.shape = Some(shape.into());
        self
    }

    pub fn border(mut self, width: impl Into<Val<f32>>, color: impl Into<Val<Color>>) -> Self {
        self.border = Some((width.into(), color.into()));
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>)) {
        ui.component(|ui| {
            let Self { list, index, .. } = self;
            let shape =
                self.shape.unwrap_or_else(|| ui.theme().corners(ShapeKey::CornerExtraLarge).into());
            let size = ui.remember(|| Size::ZERO);
            let mask = ui.derive(move || Mask::new(list, index, size.get()));
            let hidden = Val::new(move || mask.get().hidden);
            let mut modifier = self.modifier.on_size(move |s| size.set(s)).padding(hidden);
            if let Some((width, color)) = self.border {
                modifier = modifier.border(width, color, shape.clone());
            }
            let layout = move |cx: &mut MeasureCx<'_>, c: Constraints| mask.get().lay_out(cx, c);
            ui.layout(modifier.clip(shape), layout, content);
        });
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mask {
    hidden: Insets,
    shift: Point,
}

impl Mask {
    fn new(list: LazyState, index: usize, size: Size) -> Self {
        let find = |items: &[material3_ui::VisibleItem]| {
            items.iter().find(|item| item.index == index).map(|item| item.offset)
        };
        let (axis, reversed) = list.direction();
        let (length, viewport) = (axis.main(size), list.viewport());
        let extent = length.min(viewport);
        let Some(offset) = list.with_visible(find).filter(|_| extent > 0.0) else {
            return Self::default();
        };
        let space = viewport - length;
        let mut before = ((space.min(0.0) - offset) / extent).clamp(0.0, 1.0);
        let mut after = ((offset - space.max(0.0)) / extent).clamp(0.0, 1.0);
        if reversed {
            (before, after) = (after, before);
        }
        let intensity = intensity(length / axis.cross(size));
        let hidden = extent * (1.0 - intensity);
        let shift = extent * intensity * (before - after);
        let (before, after) = (axis.point(hidden * before, 0.0), axis.point(hidden * after, 0.0));
        Self {
            hidden: Insets::new(before.x, before.y, after.x, after.y),
            shift: axis.point(shift, 0.0),
        }
    }

    fn lay_out(self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let Self { hidden, shift } = self;
        let (width, height) = (hidden.width(), hidden.height());
        let whole = Constraints::new(
            c.min_width + width,
            c.max_width + width,
            c.min_height + height,
            c.max_height + height,
        );
        let mut size = Size::ZERO;
        for child in 0..cx.len() {
            let own = cx.measure(child, whole);
            size = Size::new(size.width.max(own.width), size.height.max(own.height));
        }
        let size = Size::new(size.width - width, size.height - height);
        for child in 0..cx.len() {
            cx.place_start(child, shift.x - hidden.start, shift.y - hidden.top, size.width);
        }
        size
    }
}

fn intensity(aspect_ratio: f32) -> f32 {
    const WIDE: f32 = 16.0 / 9.0;
    const TALL: f32 = 9.0 / 16.0;
    let (narrow, wide, from, to) = if aspect_ratio < 1.0 {
        (TALL, 1.0, 1.0 / 4.0, 1.0 / 3.0)
    } else {
        (1.0, WIDE, 1.0 / 3.0, 1.0 / 2.0)
    };
    from + (to - from) * ((aspect_ratio - narrow) / (wide - narrow)).clamp(0.0, 1.0)
}
