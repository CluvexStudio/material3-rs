use std::rc::Rc;

use material3_render::{Point, Size};

use crate::lazy::Items;
use crate::modifier::Modifier;
use crate::text_input::TextInput;
use crate::tree::{Core, NodeId};

/// The sizes that an element may choose from, in dp.
///
/// A maximum of [`f32::INFINITY`] means that there is no limit, as inside a scrolling container.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Constraints {
    /// The smallest allowed width.
    pub min_width: f32,
    /// The largest allowed width, possibly infinite.
    pub max_width: f32,
    /// The smallest allowed height.
    pub min_height: f32,
    /// The largest allowed height, possibly infinite.
    pub max_height: f32,
}

impl Constraints {
    /// Constraints that allow every size.
    pub const UNBOUNDED: Self = Self::new(0.0, f32::INFINITY, 0.0, f32::INFINITY);

    /// Creates constraints from the smallest and the largest width and height.
    pub const fn new(min_width: f32, max_width: f32, min_height: f32, max_height: f32) -> Self {
        Self { min_width, max_width, min_height, max_height }
    }

    /// Creates constraints that allow only `size`.
    pub const fn fixed(size: Size) -> Self {
        Self::new(size.width, size.width, size.height, size.height)
    }

    /// Creates constraints that allow every size up to `size`.
    pub const fn up_to(size: Size) -> Self {
        Self::new(0.0, size.width, 0.0, size.height)
    }

    /// Returns the allowed size that is closest to `size`.
    pub fn constrain(&self, size: Size) -> Size {
        Size::new(self.constrain_width(size.width), self.constrain_height(size.height))
    }

    /// Returns the allowed width that is closest to `width`.
    pub fn constrain_width(&self, width: f32) -> f32 {
        width.max(self.min_width).min(self.max_width)
    }

    /// Returns the allowed height that is closest to `height`.
    pub fn constrain_height(&self, height: f32) -> f32 {
        height.max(self.min_height).min(self.max_height)
    }

    /// Returns the smallest allowed size.
    pub fn min(&self) -> Size {
        Size::new(self.min_width, self.min_height)
    }

    /// Returns the largest allowed size, possibly infinite.
    pub fn max(&self) -> Size {
        Size::new(self.max_width, self.max_height)
    }

    /// Returns the same constraints without a minimum.
    pub fn loose(self) -> Self {
        Self { min_width: 0.0, min_height: 0.0, ..self }
    }

    /// Returns the constraints for the space that is left inside of `width` and `height` dp of
    /// padding.
    ///
    /// No limit falls below zero.
    pub fn shrink(self, width: f32, height: f32) -> Self {
        let less = |v: f32, by: f32| (v - by).max(0.0);
        Self::new(
            less(self.min_width, width),
            less(self.max_width, width),
            less(self.min_height, height),
            less(self.max_height, height),
        )
    }

    /// Returns whether only one width is allowed.
    pub fn has_fixed_width(&self) -> bool {
        self.min_width == self.max_width
    }

    /// Returns whether only one height is allowed.
    pub fn has_fixed_height(&self) -> bool {
        self.min_height == self.max_height
    }

    /// Returns the minimum and the maximum along `axis`, then the minimum and the maximum across
    /// it.
    pub fn along(&self, axis: Axis) -> (f32, f32, f32, f32) {
        let (w, h) = ((self.min_width, self.max_width), (self.min_height, self.max_height));
        let ((a, b), (c, d)) = if axis == Axis::Horizontal { (w, h) } else { (h, w) };
        (a, b, c, d)
    }

    /// Creates constraints from the minimum and maximum along `axis` and those across it.
    pub fn from_axis(axis: Axis, main: (f32, f32), cross: (f32, f32)) -> Self {
        let (w, h) = if axis == Axis::Horizontal { (main, cross) } else { (cross, main) };
        Self::new(w.0, w.1, h.0, h.1)
    }
}

/// A direction in which content is arranged, scrolled or dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// From one side to the other.
    Horizontal,
    /// From top to bottom.
    Vertical,
}

impl Axis {
    /// Returns the extent of `size` along the axis.
    pub fn main(self, size: Size) -> f32 {
        if self == Self::Horizontal { size.width } else { size.height }
    }

    /// Returns the extent of `size` across the axis.
    pub fn cross(self, size: Size) -> f32 {
        if self == Self::Horizontal { size.height } else { size.width }
    }

    /// Creates a size from the extents along and across the axis.
    pub fn size(self, main: f32, cross: f32) -> Size {
        if self == Self::Horizontal { Size::new(main, cross) } else { Size::new(cross, main) }
    }

    /// Creates a point from the coordinates along and across the axis.
    pub fn point(self, main: f32, cross: f32) -> Point {
        if self == Self::Horizontal { Point::new(main, cross) } else { Point::new(cross, main) }
    }

    /// Returns the coordinate of `point` along the axis.
    pub fn of(self, point: Point) -> f32 {
        if self == Self::Horizontal { point.x } else { point.y }
    }
}

/// A position of an element inside a larger area.
#[doc(alias = "Alignment")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Align {
    /// The horizontal position, from `-1.0` for the start to `1.0` for the end. It is mirrored in
    /// right-to-left layouts.
    pub x: f32,
    /// The vertical position, from `-1.0` for the top to `1.0` for the bottom.
    pub y: f32,
}

impl Align {
    /// At the top, at the start edge.
    pub const TOP_START: Self = Self::new(-1.0, -1.0);
    /// At the top, in the middle.
    pub const TOP_CENTER: Self = Self::new(0.0, -1.0);
    /// At the top, at the end edge.
    pub const TOP_END: Self = Self::new(1.0, -1.0);
    /// Halfway down, at the start edge.
    pub const CENTER_START: Self = Self::new(-1.0, 0.0);
    /// In the middle of the area.
    pub const CENTER: Self = Self::new(0.0, 0.0);
    /// Halfway down, at the end edge.
    pub const CENTER_END: Self = Self::new(1.0, 0.0);
    /// At the bottom, at the start edge.
    pub const BOTTOM_START: Self = Self::new(-1.0, 1.0);
    /// At the bottom, in the middle.
    pub const BOTTOM_CENTER: Self = Self::new(0.0, 1.0);
    /// At the bottom, at the end edge.
    pub const BOTTOM_END: Self = Self::new(1.0, 1.0);

    /// Creates an alignment. `0.0` is the middle, and values beyond `-1.0` and `1.0` lie outside.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub(crate) fn offset(self, inner: Size, outer: Size, rtl: bool) -> Point {
        let x = if rtl { -self.x } else { self.x };
        Point::new(bias(x, outer.width - inner.width), bias(self.y, outer.height - inner.height))
    }
}

fn bias(bias: f32, space: f32) -> f32 {
    space * 0.5 * (1.0 + bias)
}

/// The alignment across the direction of a [`Row`](crate::Row) or a [`Column`](crate::Column).
#[doc(alias = "Alignment")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cross {
    /// A position from `-1.0` for the start or the top to `1.0` for the end or the bottom.
    Bias(f32),
    /// Puts the first lines of text on one height. This is meant for rows.
    ///
    /// Elements without text are at the top.
    Baseline,
}

impl Cross {
    /// At the top of a row or at the start edge of a column.
    pub const START: Self = Self::Bias(-1.0);
    /// In the middle.
    pub const CENTER: Self = Self::Bias(0.0);
    /// At the bottom of a row or at the end edge of a column.
    pub const END: Self = Self::Bias(1.0);
}

/// The distribution of elements along a [`Row`](crate::Row) or a [`Column`](crate::Column).
#[doc(alias = "Arrangement")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrange {
    /// All elements together without a gap, from `-1.0` for the start to `1.0` for the end.
    Bias(f32),
    /// A gap in dp between the elements, and the position of all of them as in
    /// [`Bias`](Self::Bias).
    Spaced(f32, f32),
    /// Equal gaps between the elements and none at the ends. A single element is at the start.
    SpaceBetween,
    /// Equal gaps between the elements and half of a gap at both ends.
    SpaceAround,
    /// Equal gaps between the elements and at both ends.
    SpaceEvenly,
}

impl Arrange {
    /// All elements at the start or at the top.
    pub const START: Self = Self::Bias(-1.0);
    /// All elements in the middle.
    pub const CENTER: Self = Self::Bias(0.0);
    /// All elements at the end or at the bottom.
    pub const END: Self = Self::Bias(1.0);

    /// Puts `gap` dp between the elements, beginning at the start.
    pub const fn spaced(gap: f32) -> Self {
        Self::Spaced(gap, -1.0)
    }

    /// Returns the gap of [`Spaced`](Self::Spaced) in dp and `0.0` for everything else.
    pub fn gap(self) -> f32 {
        if let Self::Spaced(gap, _) = self { gap } else { 0.0 }
    }

    /// Divides `free` dp among `count` elements, where `count` is at least 1.
    ///
    /// Returns the space before the first element and the space between two elements. The gap of
    /// [`Spaced`](Self::Spaced) is not included.
    pub fn distribute(self, free: f32, count: usize) -> (f32, f32) {
        let n = count as f32;
        match self {
            Self::Bias(b) | Self::Spaced(_, b) => (bias(b, free), 0.0),
            Self::SpaceBetween if count > 1 => (0.0, free.max(0.0) / (n - 1.0)),
            Self::SpaceBetween => (0.0, 0.0),
            Self::SpaceAround => (free / n * 0.5, free / n),
            Self::SpaceEvenly => (free / (n + 1.0), free / (n + 1.0)),
        }
    }
}

/// The kind of size that an element is asked for before it is measured.
#[doc(alias = "IntrinsicSize")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intrinsic {
    /// The smallest size that shows the content properly. For text, this is the width of the
    /// longest word.
    Min,
    /// The size beyond which more space changes nothing. For text, this is the width without line
    /// breaks.
    Max,
}

/// The measuring function of a layout of your own, see [`Ui::layout`](crate::Ui::layout).
///
/// Closures with the signature of [`measure`](Self::measure) implement it.
#[doc(alias = "MeasurePolicy")]
pub trait Measure {
    /// Measures and places the children and returns the size of the layout.
    ///
    /// The size should be within `constraints`. Children that are not measured are not shown and do
    /// not react to input.
    fn measure(&self, cx: &mut MeasureCx<'_>, constraints: Constraints) -> Size;

    /// Returns the extent that the layout would like to have along `axis` if it is `cross` dp large
    /// across it.
    ///
    /// By default this runs [`measure`](Self::measure) with children that answer with their
    /// intrinsic sizes.
    fn intrinsic(&self, cx: &mut MeasureCx<'_>, axis: Axis, kind: Intrinsic, cross: f32) -> f32 {
        let outer = cx.probe.replace((axis, kind));
        let constraints = Constraints::from_axis(axis, (0.0, f32::INFINITY), (0.0, cross));
        let size = self.measure(cx, constraints);
        cx.probe = outer;
        axis.main(size)
    }
}

impl<F: Fn(&mut MeasureCx<'_>, Constraints) -> Size> Measure for F {
    fn measure(&self, cx: &mut MeasureCx<'_>, constraints: Constraints) -> Size {
        self(cx, constraints)
    }
}

/// The access of a [`Measure`] to the children of the layout.
///
/// Children are numbered from zero in the order in which they were added. Methods that take the
/// number of a child panic if there is no such child.
#[doc(alias = "MeasureScope")]
pub struct MeasureCx<'a> {
    pub(crate) core: &'a mut Core,
    pub(crate) node: NodeId,
    pub(crate) children: Children,
    probe: Option<(Axis, Intrinsic)>,
    items: Option<&'a Items>,
}

pub(crate) enum Children {
    Known(Rc<[NodeId]>),
    Built(Vec<NodeId>),
}

impl std::ops::Deref for Children {
    type Target = [NodeId];

    fn deref(&self) -> &[NodeId] {
        match self {
            Self::Known(children) => children,
            Self::Built(children) => children,
        }
    }
}

impl<'a> MeasureCx<'a> {
    pub(crate) fn new(core: &'a mut Core, node: NodeId) -> Self {
        let children = Children::Known(core.node(node).flat.clone());
        Self { core, node, children, probe: None, items: None }
    }

    pub(crate) fn lazy(core: &'a mut Core, node: NodeId, items: &'a Items) -> Self {
        let children = Children::Built(Vec::new());
        Self { core, node, children, probe: None, items: Some(items) }
    }

    /// Adds the item with the given index to a layout of
    /// [`Ui::lazy_layout`](crate::Ui::lazy_layout) and returns its number as a child.
    ///
    /// Items that are not requested during a measurement are removed from the interface.
    ///
    /// # Panics
    ///
    /// Panics if the layout does not come from [`Ui::lazy_layout`](crate::Ui::lazy_layout).
    pub fn item(&mut self, index: usize) -> usize {
        let (Some(items), Children::Built(children)) = (self.items, &mut self.children) else {
            panic!("only lazy layouts have items");
        };
        let policy = Policy::Box(Align::TOP_START, true);
        let modifier = Modifier::new();
        let id = self.core.compose_item(self.node, index as u64, index, items, modifier, policy);
        children.iter().position(|&child| child == id).unwrap_or_else(|| {
            children.push(id);
            children.len() - 1
        })
    }

    /// Returns the number of children. In a lazy layout, these are the items requested so far.
    pub fn len(&self) -> usize {
        self.children.len()
    }

    /// Returns whether there are no children.
    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    /// Returns whether the layout runs from right to left.
    pub fn is_rtl(&self) -> bool {
        self.core.node(self.node).rtl
    }

    /// Returns whether only an intrinsic size is wanted. Placing children has no effect then.
    pub fn is_intrinsic(&self) -> bool {
        self.probe.is_some()
    }

    /// Returns the first child with the given [`Modifier::layout_id`].
    pub fn find(&self, id: u32) -> Option<usize> {
        self.children.iter().position(|&c| self.core.node(c).data.id == Some(id))
    }

    /// Measures a child and returns its size in dp.
    pub fn measure(&mut self, child: usize, constraints: Constraints) -> Size {
        let id = self.children[child];
        let Some((axis, kind)) = self.probe else {
            return self.core.measure(id, constraints);
        };
        let (_, main_max, _, cross_max) = constraints.along(axis);
        let main = self.core.intrinsic(id, axis, kind, cross_max).min(main_max);
        constraints.constrain(axis.size(main, if cross_max.is_finite() { cross_max } else { 0.0 }))
    }

    /// Returns the intrinsic size of a child along `axis` if it is `cross` dp large across it.
    pub fn intrinsic(&mut self, child: usize, axis: Axis, kind: Intrinsic, cross: f32) -> f32 {
        self.core.intrinsic(self.children[child], axis, kind, cross)
    }

    /// Returns the size that a child had when it was last measured.
    pub fn size(&self, child: usize) -> Size {
        self.core.node(self.children[child]).size
    }

    /// Returns the [`Modifier::weight`] of a child, or `0.0` if it has none.
    pub fn weight(&self, child: usize) -> f32 {
        self.core.node(self.children[child]).data.weight
    }

    /// Returns the [`Modifier::align`] of a child.
    pub fn align(&self, child: usize) -> Option<Align> {
        self.core.node(self.children[child]).data.align
    }

    /// Returns the distance from the top of a child to the baseline of its first line of text.
    ///
    /// `None` means that the child contains no text. The child has to be measured before.
    pub fn baseline(&self, child: usize) -> Option<f32> {
        self.core.baseline(self.children[child], false)
    }

    /// Returns the distance from the top of a child to the baseline of its last line of text.
    ///
    /// `None` means that the child contains no text. The child has to be measured before.
    pub fn last_baseline(&self, child: usize) -> Option<f32> {
        self.core.baseline(self.children[child], true)
    }

    /// Returns how far the visible element of a child is away from the top left corner of its touch
    /// target.
    ///
    /// `None` means that the child contains no [`Modifier::touch_target`].
    pub fn touch_margin(&self, child: usize) -> Option<Point> {
        self.core.touch_margin(self.children[child])
    }

    /// Places a child `x` dp from the left and `y` dp from the top, rounded to whole pixels.
    pub fn place(&mut self, child: usize, x: f32, y: f32) {
        if self.probe.is_none() {
            let at = Point::new(self.core.round(x), self.core.round(y));
            self.core.node_mut(self.children[child]).position = at;
        }
    }

    /// Places a child `start` dp from the start edge of a layout that is `width` dp wide.
    pub fn place_start(&mut self, child: usize, start: f32, y: f32, width: f32) {
        let x = if self.is_rtl() { width - start - self.size(child).width } else { start };
        self.place(child, x, y);
    }

    /// Rounds a length in dp to whole pixels.
    pub fn round(&self, dp: f32) -> f32 {
        self.core.round(dp)
    }

    /// Rounds a length in dp up to whole pixels.
    pub fn ceil(&self, dp: f32) -> f32 {
        self.core.ceil(dp)
    }
}

#[derive(Clone)]
pub(crate) enum Policy {
    Group,
    Empty,
    Box(Align, bool),
    Linear { axis: Axis, arrange: Arrange, cross: Cross },
    Text,
    Editor(Rc<TextInput>),
    Custom(Rc<dyn Measure>),
}

impl PartialEq for Policy {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Group, Self::Group) | (Self::Empty, Self::Empty) | (Self::Text, Self::Text) => {
                true
            }
            (Self::Box(a, b), Self::Box(c, d)) => a == c && b == d,
            (
                Self::Linear { axis: a, arrange: b, cross: c },
                Self::Linear { axis: d, arrange: e, cross: f },
            ) => a == d && b == e && c == f,
            (Self::Editor(a), Self::Editor(b)) => a.same_layout(b),
            (Self::Custom(a), Self::Custom(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

pub(crate) fn measure_box(
    cx: &mut MeasureCx<'_>,
    align: Align,
    stretch: bool,
    c: Constraints,
) -> Size {
    let mut size = c.min();
    let inner = if stretch { c } else { c.loose() };
    for i in 0..cx.len() {
        if !cx.core.node(cx.children[i]).data.match_parent {
            let child = cx.measure(i, inner);
            size = Size::new(size.width.max(child.width), size.height.max(child.height));
        }
    }
    let rtl = cx.is_rtl();
    for i in 0..cx.len() {
        let data = cx.core.node(cx.children[i]).data;
        let child =
            if data.match_parent { cx.measure(i, Constraints::fixed(size)) } else { cx.size(i) };
        let at = data.align.unwrap_or(align).offset(child, size, rtl);
        cx.place(i, at.x, at.y);
    }
    size
}

pub(crate) fn measure_linear(
    cx: &mut MeasureCx<'_>,
    axis: Axis,
    arrange: Arrange,
    cross: Cross,
    c: Constraints,
) -> Size {
    let count = cx.len();
    let (main_min, main_max, cross_min, cross_max) = c.along(axis);
    let spacing = cx.round(arrange.gap());

    let (mut used, mut last_gap) = (0.0, 0.0);
    let (mut total_weight, mut weighted) = (0.0, 0);
    for i in 0..count {
        let weight = cx.core.node(cx.children[i]).data.weight;
        if weight > 0.0 {
            total_weight += weight;
            weighted += 1;
            continue;
        }
        let limit = (main_max - used).max(0.0);
        let size = cx.measure(i, Constraints::from_axis(axis, (0.0, limit), (0.0, cross_max)));
        last_gap = spacing.min((limit - axis.main(size)).max(0.0));
        used += axis.main(size) + last_gap;
    }
    if weighted == 0 {
        used -= last_gap;
    } else {
        let target = if main_max.is_finite() { main_max } else { main_min };
        let rest = (main_max - used).max(0.0);
        used += (spacing * (weighted - 1) as f32).min(rest);
        let mut left = (target - used).max(0.0);
        let mut weight_left = total_weight;
        for i in 0..count {
            let data = cx.core.node(cx.children[i]).data;
            if data.weight <= 0.0 {
                continue;
            }
            let share = cx.round(left * data.weight / weight_left);
            left -= share;
            weight_left -= data.weight;
            let main = if main_max.is_finite() {
                (if data.fill { share } else { 0.0 }, share)
            } else {
                (0.0, f32::INFINITY)
            };
            let size = cx.measure(i, Constraints::from_axis(axis, main, (0.0, cross_max)));
            used += axis.main(size);
        }
    }

    let baseline = (0..count)
        .filter(|&i| aligned_by_baseline(cx, i, cross))
        .filter_map(|i| cx.baseline(i))
        .fold(0.0f32, f32::max);
    let mut cross_size = cross_min;
    for i in 0..count {
        let mut extent = axis.cross(cx.size(i));
        if aligned_by_baseline(cx, i, cross) {
            extent += baseline - cx.baseline(i).unwrap_or(baseline);
        }
        cross_size = cross_size.max(extent);
    }
    let main_size = used.max(main_min);

    let rtl = cx.is_rtl();
    let (mut at, between) = arrange.distribute(main_size - used, count.max(1));
    for i in 0..count {
        let size = cx.size(i);
        let space = cross_size - axis.cross(size);
        let own = cx.core.node(cx.children[i]).data.align;
        let offset = if aligned_by_baseline(cx, i, cross) {
            baseline - cx.baseline(i).unwrap_or(baseline)
        } else {
            match (own, cross) {
                (Some(align), _) if axis == Axis::Horizontal => bias(align.y, space),
                (Some(align), _) => bias(if rtl { -align.x } else { align.x }, space),
                (None, Cross::Bias(b)) if rtl && axis == Axis::Vertical => bias(-b, space),
                (None, Cross::Bias(b)) => bias(b, space),
                (None, Cross::Baseline) => 0.0,
            }
        };
        let extent = axis.main(size);
        let room = (main_size - extent).max(0.0);
        if spacing != 0.0 {
            at = at.min(room);
        }
        let main = if rtl && axis == Axis::Horizontal { main_size - at - extent } else { at };
        let p = axis.point(main, offset);
        cx.place(i, p.x, p.y);
        at += extent + spacing.min((room - at).max(0.0)) + between;
    }
    axis.size(main_size, cross_size)
}

pub(crate) fn intrinsic_box(
    cx: &mut MeasureCx<'_>,
    axis: Axis,
    kind: Intrinsic,
    cross: f32,
) -> f32 {
    (0..cx.len())
        .filter(|&i| !cx.core.node(cx.children[i]).data.match_parent)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|i| cx.intrinsic(i, axis, kind, cross))
        .fold(0.0, f32::max)
}

pub(crate) fn intrinsic_linear(
    cx: &mut MeasureCx<'_>,
    layout_axis: Axis,
    gap: f32,
    axis: Axis,
    kind: Intrinsic,
    cross: f32,
) -> f32 {
    let count = cx.len();
    let gaps = cx.round(gap) * count.saturating_sub(1) as f32;
    let weights: Vec<f32> = (0..count).map(|i| cx.core.node(cx.children[i]).data.weight).collect();
    let total: f32 = weights.iter().sum();
    if axis == layout_axis {
        let (mut fixed, mut unit) = (0.0, 0.0f32);
        for (i, &weight) in weights.iter().enumerate() {
            let size = cx.intrinsic(i, axis, kind, cross);
            if weight > 0.0 { unit = unit.max(size / weight) } else { fixed += size }
        }
        return fixed + unit * total + gaps;
    }
    let mut left = (cross - gaps).max(0.0);
    let mut largest = 0.0f32;
    for (i, &weight) in weights.iter().enumerate() {
        if weight == 0.0 {
            let main = cx.intrinsic(i, layout_axis, Intrinsic::Max, f32::INFINITY).min(left);
            left -= main;
            largest = largest.max(cx.intrinsic(i, axis, kind, main));
        }
    }
    for (i, &weight) in weights.iter().enumerate() {
        if weight > 0.0 {
            largest = largest.max(cx.intrinsic(i, axis, kind, left * weight / total));
        }
    }
    largest
}

fn aligned_by_baseline(cx: &MeasureCx<'_>, child: usize, cross: Cross) -> bool {
    cross == Cross::Baseline && cx.core.node(cx.children[child]).data.align.is_none()
}
