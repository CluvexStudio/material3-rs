use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::panic::Location;
use std::rc::Rc;

use material3_render::{Point, Size};
use smallvec::SmallVec;

use crate::layout::{
    Align, Arrange, Axis, Constraints, Cross, Intrinsic, Measure, MeasureCx, Policy,
};
use crate::modifier::{Insets, Modifier};
use crate::motion::{Anim, Motion};
use crate::scroll::{REVEAL, Scrollable, Scroller, resting_place};
use crate::state::{State, Val, untracked};
use crate::tree::{Locals, NodeId, Remembered};
use crate::ui::{Ui, site};

const OVERSCAN: f32 = 96.0;

const GLIDE: Motion = Motion::spring(1.0, 200.0);
const LONG_WAY: usize = 40;
const MOST_LINES: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Position {
    index: usize,
    offset: f32,
    driven: f32,
}

/// The place of an item of a [`LazyList`] that is in view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisibleItem {
    /// The index of the item.
    pub index: usize,
    /// The distance in dp from the edge of the list where the first item begins. Negative if partly
    /// out of view.
    pub offset: f32,
    /// The extent of the item along the list, in dp. In a grid, it is that of its whole line.
    pub size: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Info {
    items: Vec<VisibleItem>,
    viewport: f32,
    count: usize,
    per_line: usize,
    gap: f32,
    before: f32,
    after: f32,
    at: (usize, f32),
    seen: Range<usize>,
    seen_size: f32,
}

/// The scroll position of a [`LazyList`], which can be read and changed from outside.
///
/// It is created with [`Ui::lazy_state`](crate::Ui::lazy_state) and given to the list with
/// [`LazyList::state`].
#[doc(alias = "LazyListState")]
#[doc(alias = "LazyGridState")]
#[doc(alias = "PagerState")]
#[doc(alias = "rememberLazyListState")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LazyState {
    position: State<Position>,
    info: State<Info>,
    first: State<usize>,
    scrolled: State<bool>,
    page: State<usize>,
    direction: State<(Axis, bool)>,
    goal: State<Option<usize>>,
    drive: Anim<f32>,
}

impl LazyState {
    /// Creates a state that lives as long as the thread and starts at the item `first`.
    ///
    /// Inside the interface, use [`Ui::lazy_state_at`](crate::Ui::lazy_state_at) instead.
    pub fn new(first: usize) -> Self {
        Self {
            position: State::new(Position { index: first, offset: 0.0, driven: 0.0 }),
            info: State::new(Info::default()),
            first: State::new(first),
            scrolled: State::new(false),
            page: State::new(first),
            direction: State::new((Axis::Vertical, false)),
            goal: State::new(None),
            drive: Anim::new(0.0),
        }
    }

    /// Returns the index of the first item in view.
    pub fn first(self) -> usize {
        self.first.get()
    }

    /// Returns whether the list is away from its beginning.
    pub fn is_scrolled(self) -> bool {
        self.scrolled.get()
    }

    /// Calls `f` with all items that are in view.
    pub fn with_visible<R>(self, f: impl FnOnce(&[VisibleItem]) -> R) -> R {
        self.info.with(|info| f(&info.items))
    }

    /// Returns the visible extent along the list in dp.
    pub fn viewport(self) -> f32 {
        self.info.with(|info| info.viewport)
    }

    /// Returns the axis of the list and whether it is reversed.
    pub fn direction(self) -> (Axis, bool) {
        self.direction.get()
    }

    /// Returns the distance from the beginning and the extent of the whole content, in dp.
    ///
    /// Both are estimated from the sizes of the items seen so far.
    pub fn extent(self) -> (f32, f32) {
        self.info.with(Info::extent)
    }

    /// Returns the index of the item closest to the beginning of the view.
    pub fn page(self) -> usize {
        self.page.get()
    }

    /// Returns the position as a number of items, for example `1.5` halfway between the items 1 and
    /// 2.
    ///
    /// This is meant for lists with [`LazyList::paged`].
    pub fn page_position(self) -> f32 {
        self.info.with(|info| {
            let Some(first) = info.items.first() else { return self.position.get().index as f32 };
            first.index as f32 + (info.before - first.offset) / (first.size + info.gap)
        })
    }

    /// Returns the item that an animation is moving to, or [`page`](Self::page) if there is none.
    pub fn target(self) -> usize {
        self.goal.get().unwrap_or_else(|| self.page())
    }

    /// Jumps to an item so that it is at the beginning of the view, or as close as the end of the
    /// list allows.
    pub fn scroll_to(self, index: usize) {
        self.stop();
        self.position.update(|p| (p.index, p.offset) = (index, 0.0));
    }

    /// Jumps to a distance in dp from the beginning, as estimated by [`extent`](Self::extent).
    pub fn scroll_to_position(self, position: f32) {
        let (index, offset) = self.info.peek_with(|info| info.at_position(position));
        self.scroll_to(index);
        self.position.update(|p| p.offset = offset);
    }

    /// Scrolls to an item with an animation. Of a long way, only the last part is shown.
    pub fn animate_to(self, index: usize) {
        let first = self.position.peek().index;
        let long_way = LONG_WAY * self.info.peek_with(|info| info.per_line.max(1));
        if index.abs_diff(first) > long_way {
            let near = if index > first { index - long_way / 2 } else { index + long_way / 2 };
            self.scroll_to(near);
        }
        let distance = self.info.peek_with(|info| {
            let known = info.items.iter().find(|item| item.index == index);
            let line = |index| info.line(index) as f32;
            let steps = line(index) - line(self.position.peek().index);
            known.map_or(steps * info.step(), |item| item.offset - info.before)
        });
        self.goal.set(Some(index));
        self.drive.animate_to(self.drive.peek() + distance, GLIDE);
    }

    fn stop(self) {
        self.goal.set(None);
        self.drive.stop();
    }

    fn publish(self, mut info: Info) {
        self.info.peek_with(|last| info.learn(last));
        let first = info.items.first();
        self.first.set(first.map_or(self.position.peek().index, |item| item.index));
        self.scrolled.set(first.is_some_and(|item| item.index > 0 || item.offset < info.before));
        self.info.set(info);
        self.page.set(untracked(|| self.page_position()).round() as usize);
    }

    fn moved(self, info: &Info) -> f32 {
        let position = self.position.peek();
        if position.index == info.at.0 { position.offset - info.at.1 } else { 0.0 }
    }
}

impl Info {
    fn line(&self, index: usize) -> usize {
        index / self.per_line.max(1)
    }

    fn lines(&self) -> usize {
        self.count.div_ceil(self.per_line.max(1))
    }

    fn step(&self) -> f32 {
        let total: f32 = self.items.iter().map(|item| item.size).sum();
        self.gap + total / self.items.len().max(1) as f32
    }

    fn typical_step(&self) -> f32 {
        self.gap + self.seen_size / self.seen.len().max(1) as f32
    }

    fn learn(&mut self, last: &Self) {
        let (Some(first), Some(end)) = (self.items.first(), self.items.last()) else { return };
        let (start, end) = (first.index, end.index + 1);
        let shift = last.items.first().map_or(0, |item| item.index);
        let before = |item: &VisibleItem| last.items.get(item.index.checked_sub(shift)?);
        let changed = self.items.iter().any(|i| before(i).is_some_and(|old| old.size != i.size));
        let known = if changed || start > last.seen.end || end < last.seen.start {
            0..0
        } else {
            last.seen.clone()
        };
        let new = self.items.iter().filter(|item| !known.contains(&item.index));
        self.seen_size = new.map(|item| item.size).sum();
        self.seen = start..end;
        if !known.is_empty() {
            self.seen_size += last.seen_size;
            self.seen = start.min(known.start)..end.max(known.end);
        }
    }

    fn extent(&self) -> (f32, f32) {
        let (start, end) = (self.before, self.viewport - self.after);
        let first = self.items.iter().find(|item| item.offset + item.size + self.gap > start);
        let last = self.items.iter().rfind(|item| item.offset < end);
        let (Some(first), Some(last)) = (first, last) else { return (0.0, self.viewport) };
        let part = |distance: f32, item: &VisibleItem| distance / (item.size + self.gap).max(1.0);
        let above = self.line(first.index) as f32 + part(start - first.offset, first);
        let rest = self.lines() - 1 - self.line(last.index);
        let below = rest as f32 + part(last.offset + last.size - end, last);
        let step = self.typical_step();
        (step * above, step * (above + below) + self.viewport)
    }

    fn at_position(&self, position: f32) -> (usize, f32) {
        let position = position.max(0.0);
        if position >= self.extent().1 - self.viewport {
            return (self.count.saturating_sub(1), 0.0);
        }
        let step = self.typical_step();
        let index = (position / step) as usize * self.per_line;
        let item = self.items.iter().find(|item| item.index == index);
        let size = item.map_or(step, |item| item.size + self.gap);
        (index, (position / step).fract() * size)
    }

    fn left(&self, moved: f32) -> f32 {
        match self.items.last() {
            Some(last) if last.index + 1 == self.count => {
                (last.offset + last.size + self.after - self.viewport - moved).max(0.0)
            }
            Some(_) => f32::INFINITY,
            None => 0.0,
        }
    }

    fn rest(&self, moved: f32, glide: f32, velocity: f32, max_fling: f32) -> f32 {
        let (Some(first), Some(last)) = (self.items.first(), self.items.last()) else { return 0.0 };
        let (from, to, step) = (self.line(first.index), self.line(last.index), self.step());
        let left = self.left(moved);
        let place = |line: usize| {
            let item = self.items.iter().find(|item| self.line(item.index) == line);
            let (item, lines) = item.map_or_else(
                || {
                    if line < from {
                        (first, line as f32 - from as f32)
                    } else {
                        (last, (line - to) as f32)
                    }
                },
                |item| (item, 0.0),
            );
            (item.offset - self.before - moved + step * lines).min(left)
        };
        place(resting_place(self.lines(), step, max_fling, glide, velocity, place))
    }
}

impl Remembered for LazyState {
    fn dispose(self: Box<Self>) {
        self.position.dispose();
        self.info.dispose();
        self.first.dispose();
        self.scrolled.dispose();
        self.page.dispose();
        self.direction.dispose();
        self.goal.dispose();
        self.drive.dispose();
    }
}

impl Scrollable for LazyState {
    fn scroll_by(&self, delta: f32) -> f32 {
        if self.goal.peek().is_some() {
            LazyState::stop(*self);
        }
        let position = self.position.peek();
        let backward = if position.index == 0 { position.offset.max(0.0) } else { f32::INFINITY };
        let forward = self.info.peek_with(|info| info.left(self.moved(info)));
        let delta = delta.min(forward).max(-backward);
        if delta != 0.0 {
            self.position.update(|p| p.offset += delta);
        }
        delta
    }

    fn glide_by(&self, distance: f32) {
        LazyState::stop(*self);
        self.drive.animate_to(self.drive.peek() + distance, REVEAL);
    }

    fn stop(&self) {
        LazyState::stop(*self);
    }

    fn position(&self) -> Option<(f32, f32)> {
        let (offset, extent) = self.info.peek_with(Info::extent);
        Some((offset, extent - self.info.peek_with(|info| info.viewport)))
    }
}

struct Snapping {
    state: LazyState,
    paged: bool,
    max_fling: f32,
}

impl Scrollable for Snapping {
    fn scroll_by(&self, delta: f32) -> f32 {
        self.state.scroll_by(delta)
    }

    fn glide_by(&self, distance: f32) {
        if !self.paged {
            self.state.glide_by(distance);
        }
    }

    fn stop(&self) {
        self.state.stop();
    }

    fn position(&self) -> Option<(f32, f32)> {
        self.state.position()
    }

    fn notch(&self, distance: f32) -> bool {
        let state = self.state;
        let (step, last) = state.info.peek_with(|i| (i.step(), i.count.saturating_sub(1)));
        if !self.paged || step > distance.abs() {
            return false;
        }
        let page = untracked(|| state.target());
        let next = if distance > 0.0 { (page + 1).min(last) } else { page.saturating_sub(1) };
        if next != page {
            state.animate_to(next);
        }
        next != page || state.drive.is_running()
    }

    fn settle(&self, distance: f32, velocity: f32) -> Option<f32> {
        let state = self.state;
        let free = state.goal.peek().is_none();
        free.then(|| {
            state.info.peek_with(|i| i.rest(state.moved(i), distance, velocity, self.max_fling))
        })
    }
}

/// The number of items next to each other in a grid.
#[doc(alias = "GridCells")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cells {
    /// A fixed number of items. `0` counts as `1`.
    Count(usize),
    /// As many items as fit if each is at least this many dp large. They grow to fill the line.
    Size(f32),
}

impl Cells {
    fn per_line(self, space: f32, gap: f32) -> usize {
        let count = match self {
            Self::Count(count) => count,
            Self::Size(size) => ((space + gap) / (size + gap) + 1e-3) as usize,
        };
        count.max(1)
    }
}

pub(crate) struct Items {
    pub item: Rc<dyn Fn(&mut Ui<'_>, usize)>,
    pub locals: Locals,
    pub rtl: bool,
}

impl Items {
    fn new(ui: &Ui<'_>, item: impl Fn(&mut Ui<'_>, usize) + 'static) -> Self {
        Self { item: Rc::new(item), locals: ui.core.locals.clone(), rtl: ui.core.rtl }
    }
}

struct LazyLayout<M> {
    items: Items,
    measure: M,
}

impl<M: Measure> Measure for LazyLayout<M> {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let mut lazy = MeasureCx::lazy(cx.core, cx.node, &self.items);
        let size = self.measure.measure(&mut lazy, c);
        let items = lazy.children.to_vec();
        cx.core.keep_items(cx.node, items);
        size
    }

    fn intrinsic(&self, _: &mut MeasureCx<'_>, _: Axis, _: Intrinsic, _: f32) -> f32 {
        0.0
    }
}

/// A scrolling list or grid that builds only the items in view.
///
/// The number of items hardly affects the speed. The list needs a limited extent, so inside of
/// another container that scrolls the same way, set its size. Otherwise it builds all items.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let list = LazyList::column(10_000).padding(16.0).spaced(8.0);
/// list.modifier(Modifier::new().fill()).show(ui, |ui, index| {
///     let text = TextSpec::new(format!("Message {}", index + 1), TextStyle::default());
///     ui.text_node(Modifier::new(), text, Color::BLACK);
/// });
/// # }
/// ```
#[doc(alias = "LazyColumn")]
#[doc(alias = "LazyRow")]
#[doc(alias = "LazyVerticalGrid")]
#[doc(alias = "LazyHorizontalGrid")]
#[must_use]
pub struct LazyList {
    axis: Axis,
    count: usize,
    state: Option<LazyState>,
    modifier: Modifier,
    padding: Insets,
    gap: f32,
    cross: Option<Cross>,
    reverse: bool,
    key: Option<Rc<dyn Fn(usize) -> u64>>,
    cells: Option<Cells>,
    sticky: Option<Rc<dyn Fn(usize) -> bool>>,
    snapping: bool,
    paged: bool,
    page_extent: Option<f32>,
    max_fling: Option<usize>,
}

impl LazyList {
    /// Creates a list of `count` items below each other.
    pub fn column(count: usize) -> Self {
        Self {
            axis: Axis::Vertical,
            count,
            state: None,
            modifier: Modifier::new(),
            padding: Insets::ZERO,
            gap: 0.0,
            cross: None,
            reverse: false,
            key: None,
            cells: None,
            sticky: None,
            snapping: false,
            paged: false,
            page_extent: None,
            max_fling: None,
        }
    }

    /// Creates a list of `count` items next to each other.
    pub fn row(count: usize) -> Self {
        Self { axis: Axis::Horizontal, ..Self::column(count) }
    }

    /// Sets the state that holds the scroll position. By default the list has one of its own.
    pub fn state(mut self, state: LazyState) -> Self {
        self.state = Some(state);
        self
    }

    /// Adds a modifier, for example for the size or the position. Several calls add up.
    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    /// Sets the space around the content. It scrolls with the items.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the space between the items in dp, in grids in both directions. The default is `0.0`.
    pub fn spaced(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the alignment of the items across the list. The default is [`Cross::START`].
    pub fn align(mut self, cross: Cross) -> Self {
        self.cross = Some(cross);
        self
    }

    /// Begins at the bottom, or at the end edge of a row, so that the first item is there, as in a
    /// chat.
    pub fn reversed(mut self) -> Self {
        self.reverse = true;
        self
    }

    /// Sets a unique key for every item, so that what an item remembers follows it when its index
    /// changes.
    ///
    /// By default the index is the key.
    pub fn key<K: Hash>(mut self, key: impl Fn(usize) -> K + 'static) -> Self {
        self.key = Some(Rc::new(move |index| {
            let mut hasher = DefaultHasher::new();
            key(index).hash(&mut hasher);
            hasher.finish()
        }));
        self
    }

    /// Makes the list a grid with several items in each line.
    pub fn cells(mut self, cells: Cells) -> Self {
        self.cells = Some(cells);
        self
    }

    /// Keeps the last item for which `is_header` returned `true` at the edge while the items after
    /// it scroll.
    ///
    /// The next header pushes it away.
    #[doc(alias = "stickyHeader")]
    pub fn sticky(mut self, is_header: impl Fn(usize) -> bool + 'static) -> Self {
        self.sticky = Some(Rc::new(is_header));
        self
    }

    /// Always comes to rest with an item at the beginning of the view.
    pub fn snapping(mut self) -> Self {
        self.snapping = true;
        self
    }

    /// Makes every item as large as the view and moves on by one item with every swipe.
    #[doc(alias = "HorizontalPager")]
    #[doc(alias = "VerticalPager")]
    pub fn paged(mut self) -> Self {
        self.paged = true;
        self
    }

    /// Turns on [`paged`](Self::paged) with items of `extent` dp in the middle of the view.
    ///
    /// The items before and after stay partly visible.
    pub fn page_extent(mut self, extent: f32) -> Self {
        self.page_extent = Some(extent);
        self.paged()
    }

    /// Sets how many items one swipe can pass at most, for [`paged`](Self::paged) and
    /// [`snapping`](Self::snapping).
    ///
    /// The default is 1 with pages and unlimited with snapping. `0` counts as `1`.
    pub fn max_fling(mut self, items: usize) -> Self {
        self.max_fling = Some(items.max(1));
        self
    }

    /// Adds the list to the interface. `item` builds the item with the given index.
    ///
    /// Several elements of one item follow each other in the direction of the list. In a grid
    /// without [`align`](Self::align), they lie on top of each other.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, item: impl Fn(&mut Ui<'_>, usize) + 'static) {
        let at = site(Location::caller());
        let own = ui.component(|ui| ui.lazy_state());
        let state = self.state.unwrap_or(own);
        let scroller = if self.snapping || self.paged {
            let most = if self.paged { 1.0 } else { f32::INFINITY };
            let max_fling = self.max_fling.map_or(most, |items| items as f32);
            Scroller::new(Snapping { state, paged: self.paged, max_fling }, self.axis)
        } else {
            Scroller::new(state, self.axis)
        };
        let scroller = scroller.reversed(self.reverse);
        let modifier = self.modifier.scroller(scroller).clip(crate::Shape::RECT);
        let measure = Lazy {
            state,
            axis: self.axis,
            count: self.count,
            padding: self.padding,
            gap: self.gap,
            cross: self.cross,
            reverse: self.reverse,
            key: self.key,
            cells: self.cells,
            sticky: self.sticky,
            paged: self.paged,
            page_extent: self.page_extent,
            items: Items::new(ui, item),
        };
        ui.lazy(at, modifier, measure);
    }
}

pub(crate) struct Lazy {
    state: LazyState,
    axis: Axis,
    count: usize,
    padding: Insets,
    gap: f32,
    cross: Option<Cross>,
    reverse: bool,
    key: Option<Rc<dyn Fn(usize) -> u64>>,
    cells: Option<Cells>,
    sticky: Option<Rc<dyn Fn(usize) -> bool>>,
    paged: bool,
    page_extent: Option<f32>,
    items: Items,
}

struct Line {
    index: usize,
    items: SmallVec<[NodeId; 1]>,
    at: f32,
    size: f32,
}

impl Line {
    fn end(&self) -> f32 {
        self.at + self.size
    }

    fn next(&self) -> usize {
        self.index + self.items.len()
    }
}

struct Filling<'a, 'b> {
    lazy: &'a Lazy,
    cx: &'a mut MeasureCx<'b>,
    constraints: Constraints,
    per_line: usize,
    gap: f32,
    from: f32,
    to: f32,
    first: (usize, f32),
    lines: VecDeque<Line>,
}

impl Filling<'_, '_> {
    fn build(&mut self, index: usize, at: f32) -> Line {
        let (mut items, mut size) = (SmallVec::new(), 0.0_f32);
        for index in index..index.saturating_add(self.per_line).min(self.lazy.count) {
            let key = self.lazy.key.as_ref().map_or(index as u64, |key| key(index));
            let id = self.lazy.build(self.cx, key, index);
            size = size.max(self.lazy.axis.main(self.cx.core.measure(id, self.constraints)));
            items.push(id);
        }
        Line { index, items, at, size }
    }

    fn forward(&mut self) {
        let (mut index, mut at) = match self.lines.back() {
            Some(last) => (last.next(), last.end() + self.gap),
            None => self.first,
        };
        while index < self.lazy.count && at < self.to && self.lines.len() < MOST_LINES {
            let line = self.build(index, at);
            index = line.next();
            at = line.end() + self.gap;
            self.lines.push_back(line);
        }
    }

    fn backward(&mut self) {
        let (mut index, mut at) = match self.lines.front() {
            Some(head) => (head.index, head.at),
            None => self.first,
        };
        while index > 0 && at - self.gap > self.from && self.lines.len() < MOST_LINES {
            index -= self.per_line;
            let mut line = self.build(index, 0.0);
            at -= self.gap + line.size;
            line.at = at;
            self.lines.push_front(line);
        }
    }

    fn begin_at(&mut self, mut at: f32) {
        for line in &mut self.lines {
            line.at = at;
            at = line.end() + self.gap;
        }
    }

    fn end_at(&mut self, mut at: f32) {
        for line in self.lines.iter_mut().rev() {
            line.at = at - line.size;
            at = line.at - self.gap;
        }
    }

    fn pinned(&mut self, before: f32) -> Option<Line> {
        let sticky = self.lazy.sticky.as_ref()?;
        let top = self.lines.iter().find(|line| line.end() + self.gap > before)?;
        let index = (0..=top.index).rev().find(|&index| sticky(index))?;
        let known = self.lines.iter().position(|line| line.index == index);
        if known.is_some_and(|i| self.lines[i].at >= before) {
            return None;
        }
        let next = self.lines.iter().find(|line| line.index > index && sticky(line.index));
        let limit = next.map_or(f32::INFINITY, |line| line.at);
        let line = known.and_then(|i| self.lines.remove(i));
        let mut line = line.unwrap_or_else(|| self.build(index, 0.0));
        line.at = before.min(limit - line.size);
        Some(line)
    }
}

impl Lazy {
    fn build(&self, cx: &mut MeasureCx<'_>, key: u64, index: usize) -> NodeId {
        let policy = if self.cells.is_some() && self.cross.is_none() {
            Policy::Box(Align::TOP_START, true)
        } else {
            let cross = self.cross.unwrap_or(Cross::START);
            Policy::Linear { axis: self.axis, arrange: Arrange::START, cross }
        };
        let state = self.state;
        let in_view = move |items: &[VisibleItem]| items.iter().any(|item| item.index == index);
        let modifier = if self.paged {
            Modifier::new().inert(Val::new(move || !state.with_visible(in_view)))
        } else {
            Modifier::new()
        };
        cx.core.compose_item(cx.node, key, index, &self.items, modifier, policy)
    }

    fn first(&self, position: Position, per_line: usize, viewport: f32) -> (usize, f32) {
        let last = self.count.saturating_sub(1) / per_line;
        let (mut line, mut offset) = ((position.index / per_line).min(last), position.offset);
        let step = self.state.info.peek_with(Info::typical_step);
        let way = (offset / step).trunc();
        if offset.abs() > viewport && way.abs() > LONG_WAY as f32 {
            let from = line;
            line = if way > 0.0 {
                line.saturating_add(way as usize).min(last)
            } else {
                line.saturating_sub(-way as usize)
            };
            offset -= step * (line as f32 - from as f32);
        }
        (line, if line == 0 { offset.max(0.0) } else { offset })
    }
}

impl Measure for Lazy {
    fn measure(&self, cx: &mut MeasureCx<'_>, c: Constraints) -> Size {
        let axis = self.axis;
        let p = self.padding;
        let (left, right) = if self.items.rtl { (p.end, p.start) } else { (p.start, p.end) };
        let flip = self.reverse ^ (self.items.rtl && axis == Axis::Horizontal);
        let (mut before, mut after, aside, padding) = match axis {
            Axis::Horizontal => (left, right, p.top, p.height()),
            Axis::Vertical => (p.top, p.bottom, left, p.width()),
        };
        if flip {
            (before, after) = (after, before);
        }
        let (main_min, main_max, cross_min, cross_max) = c.along(axis);
        let shrink = |v: f32| (v - padding).max(0.0);
        let finite = |v: f32| if v.is_finite() { v } else { 0.0 };
        let gap = finite(cx.round(self.gap));

        let space = shrink(cross_max);
        let per_line = self.cells.map_or(1, |cells| cells.per_line(space, gap));
        let edge =
            |cx: &MeasureCx<'_>, i: usize| cx.round((space + gap) * i as f32 / per_line as f32);
        if let Some(extent) = self.page_extent {
            before = cx.round((main_max - extent) / 2.0);
            after = main_max - before - cx.round(extent);
        }
        (before, after) = (finite(before), finite(after));
        let page = (main_max - before - after).max(1.0);
        let overscan = if self.paged { OVERSCAN.min(page) } else { OVERSCAN };
        let constraints = Constraints::from_axis(
            axis,
            if self.paged { (page, page) } else { (0.0, f32::INFINITY) },
            match self.cells {
                Some(_) => {
                    let cell = edge(cx, 1) - gap;
                    (cell, cell)
                }
                None => (shrink(cross_min), space),
            },
        );

        let state = self.state;
        let mut position = state.position.get();
        let driven = state.drive.get();
        position.offset += driven - position.driven;

        let (first, offset) = self.first(position, per_line, main_max);
        let mut filling = Filling {
            lazy: self,
            cx: &mut *cx,
            constraints,
            per_line,
            gap,
            from: -overscan,
            to: main_max + overscan,
            first: (first * per_line, before - offset),
            lines: VecDeque::new(),
        };
        filling.forward();
        if let Some(last) = filling.lines.back() {
            let end = main_max - after;
            if last.next() == self.count && last.end() < end && end.is_finite() {
                filling.end_at(end);
            }
        }
        filling.backward();
        if let Some(head) = filling.lines.front()
            && head.index == 0
            && head.at > before
        {
            filling.begin_at(before);
            filling.forward();
        }
        let content_end = filling.lines.back().map_or(before, Line::end) + after;
        let main_size = content_end.max(main_min).min(main_max);

        let top = |line: &&Line| line.end() + gap > before || line.next() == self.count;
        if let Some(line) = filling.lines.iter().find(top) {
            position = Position { index: line.index, offset: before - line.at, driven };
            state.position.set_quietly(position);
        }
        if let Some(goal) = state.goal.peek() {
            let found = filling.lines.iter().find(|line| (line.index..line.next()).contains(&goal));
            if !state.drive.is_running() {
                state.goal.set(None);
            } else if let Some(line) = found {
                let last = filling.lines.back().filter(|last| last.next() == self.count);
                let left = last.map_or(f32::INFINITY, |last| last.end() + after - main_size);
                let target = driven + (line.at - before).min(left.max(0.0));
                if (state.drive.target() - target).abs() > 0.5 {
                    state.drive.animate_to(target, GLIDE);
                }
            }
        }
        state.direction.set((axis, self.reverse));
        let shown = filling.lines.iter().filter(|line| line.end() > 0.0 && line.at < main_size);
        state.publish(Info {
            items: shown
                .flat_map(|line| {
                    let item = |index| VisibleItem { index, offset: line.at, size: line.size };
                    (line.index..line.next()).map(item)
                })
                .collect(),
            viewport: main_size,
            count: self.count,
            per_line,
            gap,
            before,
            after,
            at: (position.index, position.offset),
            ..Info::default()
        });

        let pinned = filling.pinned(before);
        let mut lines = filling.lines;
        lines.retain(|line| line.end() >= -overscan && line.at <= main_max + overscan);
        lines.extend(pinned);
        let items = lines.iter().flat_map(|line| line.items.iter().copied()).collect();
        cx.core.keep_items(cx.node, items);

        let extent = |cx: &MeasureCx<'_>, id: NodeId| axis.cross(cx.core.node(id).size);
        let items = lines.iter().flat_map(|line| &line.items);
        let widest = items.map(|&id| extent(cx, id)).fold(0.0, f32::max);
        let content = if self.cells.is_some() && space.is_finite() { space } else { widest };
        let cross_size = (content + padding).max(cross_min).min(cross_max);
        let mirrored = self.items.rtl && axis == Axis::Vertical;
        let bias = match self.cross.unwrap_or(Cross::START) {
            Cross::Bias(bias) if mirrored => -bias,
            Cross::Bias(bias) => bias,
            Cross::Baseline => -1.0,
        };
        for line in &lines {
            let main = if flip { main_size - line.end() } else { line.at };
            for (i, &id) in line.items.iter().enumerate() {
                let extent = extent(cx, id);
                let cross = match self.cells {
                    Some(_) if mirrored => space - edge(cx, i) - extent,
                    Some(_) => edge(cx, i),
                    None => (cross_size - padding - extent) * 0.5 * (1.0 + bias),
                };
                let at = axis.point(main, aside + cross);
                let at = Point::new(cx.core.round(at.x), cx.core.round(at.y));
                cx.core.node_mut(id).position = at;
            }
        }
        axis.size(main_size, cross_size)
    }

    fn intrinsic(&self, _: &mut MeasureCx<'_>, _: Axis, _: Intrinsic, _: f32) -> f32 {
        0.0
    }
}

impl Ui<'_> {
    /// Adds a layout of your own that builds only the items requested with [`MeasureCx::item`].
    #[track_caller]
    pub fn lazy_layout(
        &mut self,
        modifier: Modifier,
        measure: impl Measure + 'static,
        item: impl Fn(&mut Ui<'_>, usize) + 'static,
    ) {
        let items = Items::new(self, item);
        self.lazy(site(Location::caller()), modifier, LazyLayout { items, measure });
    }

    /// Returns a [`LazyState`] that starts at the first item and is kept as long as this call is
    /// part of the interface.
    #[track_caller]
    pub fn lazy_state(&mut self) -> LazyState {
        self.lazy_state_at(0)
    }

    /// Returns a [`LazyState`] that starts at the item `first` and is kept as long as this call is
    /// part of the interface.
    #[track_caller]
    pub fn lazy_state_at(&mut self, first: usize) -> LazyState {
        *self.slot(site(Location::caller()), |_| LazyState::new(first)).0
    }
}
