use std::rc::Rc;

use material3_render::{Point, Size};

use crate::lazy::Items;
use crate::modifier::Modifier;
use crate::text_input::TextInput;
use crate::tree::{Core, NodeId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Constraints {
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
}

impl Constraints {
    pub const UNBOUNDED: Self = Self::new(0.0, f32::INFINITY, 0.0, f32::INFINITY);

    pub const fn new(min_width: f32, max_width: f32, min_height: f32, max_height: f32) -> Self {
        Self { min_width, max_width, min_height, max_height }
    }

    pub const fn fixed(size: Size) -> Self {
        Self::new(size.width, size.width, size.height, size.height)
    }

    pub const fn up_to(size: Size) -> Self {
        Self::new(0.0, size.width, 0.0, size.height)
    }

    pub fn constrain(&self, size: Size) -> Size {
        Size::new(self.constrain_width(size.width), self.constrain_height(size.height))
    }

    pub fn constrain_width(&self, width: f32) -> f32 {
        width.max(self.min_width).min(self.max_width)
    }

    pub fn constrain_height(&self, height: f32) -> f32 {
        height.max(self.min_height).min(self.max_height)
    }

    pub fn min(&self) -> Size {
        Size::new(self.min_width, self.min_height)
    }

    pub fn max(&self) -> Size {
        Size::new(self.max_width, self.max_height)
    }

    pub fn loose(self) -> Self {
        Self { min_width: 0.0, min_height: 0.0, ..self }
    }

    pub fn shrink(self, width: f32, height: f32) -> Self {
        let less = |v: f32, by: f32| (v - by).max(0.0);
        Self::new(
            less(self.min_width, width),
            less(self.max_width, width),
            less(self.min_height, height),
            less(self.max_height, height),
        )
    }

    pub fn has_fixed_width(&self) -> bool {
        self.min_width == self.max_width
    }

    pub fn has_fixed_height(&self) -> bool {
        self.min_height == self.max_height
    }

    pub fn along(&self, axis: Axis) -> (f32, f32, f32, f32) {
        let (w, h) = ((self.min_width, self.max_width), (self.min_height, self.max_height));
        let ((a, b), (c, d)) = if axis == Axis::Horizontal { (w, h) } else { (h, w) };
        (a, b, c, d)
    }

    pub fn from_axis(axis: Axis, main: (f32, f32), cross: (f32, f32)) -> Self {
        let (w, h) = if axis == Axis::Horizontal { (main, cross) } else { (cross, main) };
        Self::new(w.0, w.1, h.0, h.1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    pub fn main(self, size: Size) -> f32 {
        if self == Self::Horizontal { size.width } else { size.height }
    }

    pub fn cross(self, size: Size) -> f32 {
        if self == Self::Horizontal { size.height } else { size.width }
    }

    pub fn size(self, main: f32, cross: f32) -> Size {
        if self == Self::Horizontal { Size::new(main, cross) } else { Size::new(cross, main) }
    }

    pub fn point(self, main: f32, cross: f32) -> Point {
        if self == Self::Horizontal { Point::new(main, cross) } else { Point::new(cross, main) }
    }

    pub fn of(self, point: Point) -> f32 {
        if self == Self::Horizontal { point.x } else { point.y }
    }
}

#[doc(alias = "Alignment")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Align {
    pub x: f32,
    pub y: f32,
}

impl Align {
    pub const TOP_START: Self = Self::new(-1.0, -1.0);
    pub const TOP_CENTER: Self = Self::new(0.0, -1.0);
    pub const TOP_END: Self = Self::new(1.0, -1.0);
    pub const CENTER_START: Self = Self::new(-1.0, 0.0);
    pub const CENTER: Self = Self::new(0.0, 0.0);
    pub const CENTER_END: Self = Self::new(1.0, 0.0);
    pub const BOTTOM_START: Self = Self::new(-1.0, 1.0);
    pub const BOTTOM_CENTER: Self = Self::new(0.0, 1.0);
    pub const BOTTOM_END: Self = Self::new(1.0, 1.0);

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

#[doc(alias = "Alignment")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cross {
    Bias(f32),
    Baseline,
}

impl Cross {
    pub const START: Self = Self::Bias(-1.0);
    pub const CENTER: Self = Self::Bias(0.0);
    pub const END: Self = Self::Bias(1.0);
}

#[doc(alias = "Arrangement")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrange {
    Bias(f32),
    Spaced(f32, f32),
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl Arrange {
    pub const START: Self = Self::Bias(-1.0);
    pub const CENTER: Self = Self::Bias(0.0);
    pub const END: Self = Self::Bias(1.0);

    pub const fn spaced(gap: f32) -> Self {
        Self::Spaced(gap, -1.0)
    }

    pub fn gap(self) -> f32 {
        if let Self::Spaced(gap, _) = self { gap } else { 0.0 }
    }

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

#[doc(alias = "IntrinsicSize")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intrinsic {
    Min,
    Max,
}

#[doc(alias = "MeasurePolicy")]
pub trait Measure {
    fn measure(&self, cx: &mut MeasureCx<'_>, constraints: Constraints) -> Size;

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

    pub fn len(&self) -> usize {
        self.children.len()
    }

    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    pub fn is_rtl(&self) -> bool {
        self.core.node(self.node).rtl
    }

    pub fn is_intrinsic(&self) -> bool {
        self.probe.is_some()
    }

    pub fn find(&self, id: u32) -> Option<usize> {
        self.children.iter().position(|&c| self.core.node(c).data.id == Some(id))
    }

    pub fn measure(&mut self, child: usize, constraints: Constraints) -> Size {
        let id = self.children[child];
        let Some((axis, kind)) = self.probe else {
            return self.core.measure(id, constraints);
        };
        let (_, main_max, _, cross_max) = constraints.along(axis);
        let main = self.core.intrinsic(id, axis, kind, cross_max).min(main_max);
        constraints.constrain(axis.size(main, if cross_max.is_finite() { cross_max } else { 0.0 }))
    }

    pub fn intrinsic(&mut self, child: usize, axis: Axis, kind: Intrinsic, cross: f32) -> f32 {
        self.core.intrinsic(self.children[child], axis, kind, cross)
    }

    pub fn size(&self, child: usize) -> Size {
        self.core.node(self.children[child]).size
    }

    pub fn weight(&self, child: usize) -> f32 {
        self.core.node(self.children[child]).data.weight
    }

    pub fn align(&self, child: usize) -> Option<Align> {
        self.core.node(self.children[child]).data.align
    }

    pub fn baseline(&self, child: usize) -> Option<f32> {
        self.core.baseline(self.children[child], false)
    }

    pub fn last_baseline(&self, child: usize) -> Option<f32> {
        self.core.baseline(self.children[child], true)
    }

    pub fn touch_margin(&self, child: usize) -> Option<Point> {
        self.core.touch_margin(self.children[child])
    }

    pub fn place(&mut self, child: usize, x: f32, y: f32) {
        if self.probe.is_none() {
            let at = Point::new(self.core.round(x), self.core.round(y));
            self.core.node_mut(self.children[child]).position = at;
        }
    }

    pub fn place_start(&mut self, child: usize, start: f32, y: f32, width: f32) {
        let x = if self.is_rtl() { width - start - self.size(child).width } else { start };
        self.place(child, x, y);
    }

    pub fn round(&self, dp: f32) -> f32 {
        self.core.round(dp)
    }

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
