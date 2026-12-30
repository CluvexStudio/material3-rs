use std::cell::RefCell;
use std::rc::Rc;

use material3_render::{Affine, Brush, Color, Path, Point, Radii, Size};
use smallvec::SmallVec;

use crate::canvas::Canvas;
use crate::input::{Click, CursorIcon, Drag, Interaction, KeyEvent, PointerEvent};
use crate::layout::{Align, Axis, Intrinsic};
use crate::motion::{Anim, Corners};
use crate::scroll::{NestedScroll, ScrollState, Scroller};
use crate::semantics::Semantics;
use crate::state::{State, Val};
use crate::text::TextLayout;
use crate::text_input::TextInput;

#[doc(alias = "PaddingValues")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub start: f32,
    pub top: f32,
    pub end: f32,
    pub bottom: f32,
}

impl Insets {
    pub const ZERO: Self = Self::all(0.0);

    pub const fn new(start: f32, top: f32, end: f32, bottom: f32) -> Self {
        Self { start, top, end, bottom }
    }

    pub const fn all(v: f32) -> Self {
        Self::new(v, v, v, v)
    }

    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self::new(horizontal, vertical, horizontal, vertical)
    }

    pub const fn horizontal(v: f32) -> Self {
        Self::symmetric(v, 0.0)
    }

    pub const fn vertical(v: f32) -> Self {
        Self::symmetric(0.0, v)
    }

    pub fn width(&self) -> f32 {
        self.start + self.end
    }

    pub fn height(&self) -> f32 {
        self.top + self.bottom
    }

    pub fn max(self, other: Self) -> Self {
        Self {
            start: self.start.max(other.start),
            top: self.top.max(other.top),
            end: self.end.max(other.end),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

impl std::ops::Add for Insets {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            start: self.start + other.start,
            top: self.top + other.top,
            end: self.end + other.end,
            bottom: self.bottom + other.bottom,
        }
    }
}

impl From<f32> for Insets {
    fn from(all: f32) -> Self {
        Self::all(all)
    }
}

impl From<f32> for Val<Insets> {
    fn from(all: f32) -> Self {
        Self::Const(Insets::all(all))
    }
}

#[derive(Clone)]
pub enum Shape {
    Corners(Corners),
    Path(Rc<PathShape>),
}

pub struct PathShape {
    build: Box<dyn Fn(Size, bool) -> Path>,
    cache: RefCell<Option<(Size, bool, Path)>>,
}

impl Shape {
    pub const RECT: Self = Self::Corners(Corners::NONE);
    pub const PILL: Self = Self::Corners(Corners::FULL);

    pub const fn rounded(radius: f32) -> Self {
        Self::Corners(Corners::all(radius))
    }

    pub fn path(build: impl Fn(Size, bool) -> Path + 'static) -> Self {
        Self::Path(Rc::new(PathShape { build: Box::new(build), cache: RefCell::new(None) }))
    }

    pub(crate) fn outline(&self, size: Size, rtl: bool) -> Outline {
        match self {
            Self::Corners(corners) => Outline::Rounded(corners.resolve(size, rtl)),
            Self::Path(shape) => {
                let mut cache = shape.cache.borrow_mut();
                match &*cache {
                    Some((s, r, path)) if *s == size && *r == rtl => Outline::Path(path.clone()),
                    _ => {
                        let path = (shape.build)(size, rtl);
                        *cache = Some((size, rtl, path.clone()));
                        Outline::Path(path)
                    }
                }
            }
        }
    }
}

pub(crate) enum Outline {
    Rounded(Radii),
    Path(Path),
}

impl PartialEq for Shape {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Corners(a), Self::Corners(b)) => a == b,
            (Self::Path(a), Self::Path(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl std::fmt::Debug for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Corners(corners) => corners.fmt(f),
            Self::Path(_) => f.write_str("Path"),
        }
    }
}

impl From<Corners> for Shape {
    fn from(corners: Corners) -> Self {
        Self::Corners(corners)
    }
}

impl From<f32> for Shape {
    fn from(radius: f32) -> Self {
        Self::rounded(radius)
    }
}

impl From<f32> for Val<Shape> {
    fn from(radius: f32) -> Self {
        Self::Const(radius.into())
    }
}

impl From<Corners> for Val<Shape> {
    fn from(corners: Corners) -> Self {
        Self::Const(corners.into())
    }
}

impl From<Anim<Corners>> for Val<Shape> {
    fn from(anim: Anim<Corners>) -> Self {
        Val::new(move || anim.get().into())
    }
}

impl From<Val<Corners>> for Val<Shape> {
    fn from(corners: Val<Corners>) -> Self {
        corners.map(Shape::Corners)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub alpha: f32,
    pub scale: Point,
    pub translation: Point,
    pub rotation: f32,
    pub origin: Point,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            alpha: 1.0,
            scale: Point::new(1.0, 1.0),
            translation: Point::ZERO,
            rotation: 0.0,
            origin: Point::new(0.5, 0.5),
        }
    }
}

impl Layer {
    pub fn alpha(alpha: f32) -> Self {
        Self { alpha, ..Self::default() }
    }

    pub fn scale(scale: f32) -> Self {
        Self { scale: Point::new(scale, scale), ..Self::default() }
    }

    pub(crate) fn matrix(&self, size: Size) -> Affine {
        let pivot = Point::new(size.width * self.origin.x, size.height * self.origin.y);
        let turn = Affine::rotate(self.rotation) * Affine::scale(self.scale.x, self.scale.y);
        Affine::translate(self.translation.x, self.translation.y) * turn.around(pivot)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Bounds {
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub required: bool,
}

#[derive(Clone)]
pub(crate) enum Mod {
    Padding(Val<Insets>),
    Size(Bounds),
    SizeOf(Val<Size>),
    DefaultMinSize(f32, f32),
    Fill { width: Option<f32>, height: Option<f32> },
    Wrap { width: bool, height: bool, align: Align, unbounded: bool },
    AspectRatio(f32),
    Intrinsic { axis: Axis, kind: Intrinsic },
    TouchTarget(f32),
    Offset(Val<Point>),
    Background(Val<Color>, Val<Shape>),
    BackgroundBrush(Rc<Brush>, Val<Shape>),
    Border(Val<f32>, Val<Color>, Val<Shape>),
    Shadow(Val<f32>, Val<Shape>),
    Clip(Val<Shape>),
    Layer(Val<Layer>),
    DrawBehind(Rc<dyn Fn(&mut Canvas<'_>)>),
    DrawFront(Rc<dyn Fn(&mut Canvas<'_>)>),
    Cached,
    Click(Rc<Click>),
    Hover(Interaction),
    HoverMove(Rc<dyn Fn(Option<Point>)>),
    Drag(Rc<Drag>),
    Scroll { state: ScrollState, axis: Axis, reverse: bool },
    Scroller(Rc<Scroller>),
    NestedScroll(Rc<dyn NestedScroll>),
    Cursor(CursorIcon),
    Block,
    Inert(Val<bool>),
    FocusGroup,
    Pointer(Rc<dyn Fn(&PointerEvent) -> bool>),
    LongPress(State<bool>),
    Key(Rc<dyn Fn(&KeyEvent) -> bool>),
    Focus(Interaction),
    FocusEntry(Interaction),
    FocusWithin(State<bool>),
    TextField,
    TextInput(Rc<TextInput>),
    OnPlaced(Rc<dyn Fn(material3_render::Rect)>),
    OnSize(Rc<dyn Fn(Size)>),
    OnText(Rc<dyn Fn(&TextLayout)>),
    Semantics(Rc<Val<Semantics>>),
}

impl Mod {
    pub fn changes_layout(&self, next: &Self) -> bool {
        match (self, next) {
            (Self::Padding(a), Self::Padding(b)) => a != b,
            (Self::Size(a), Self::Size(b)) => a != b,
            (Self::SizeOf(a), Self::SizeOf(b)) => a != b,
            (Self::DefaultMinSize(a, b), Self::DefaultMinSize(c, d)) => (a, b) != (c, d),
            (Self::Fill { width: a, height: b }, Self::Fill { width: c, height: d }) => {
                (a, b) != (c, d)
            }
            (
                Self::Wrap { width: a, height: b, align: c, unbounded: d },
                Self::Wrap { width: e, height: f, align: g, unbounded: h },
            ) => (a, b, d) != (e, f, h) || c != g,
            (Self::AspectRatio(a), Self::AspectRatio(b)) => a != b,
            (Self::Intrinsic { axis: a, kind: b }, Self::Intrinsic { axis: c, kind: d }) => {
                (a, b) != (c, d)
            }
            (Self::Scroll { state: a, axis: b, .. }, Self::Scroll { state: c, axis: d, .. }) => {
                a != c || b != d
            }
            (Self::TouchTarget(a), Self::TouchTarget(b)) => a != b,
            (Self::TextInput(a), Self::TextInput(b)) => !a.same_layout(b),
            _ => std::mem::discriminant(self) != std::mem::discriminant(next),
        }
    }
}

pub(crate) const TOUCH_TARGET: f32 = 48.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ParentData {
    pub weight: f32,
    pub fill: bool,
    pub align: Option<Align>,
    pub match_parent: bool,
    pub id: Option<u32>,
}

#[derive(Clone, Default)]
#[must_use]
pub struct Modifier {
    pub(crate) mods: SmallVec<[Mod; 2]>,
    pub(crate) data: ParentData,
    pub(crate) z: Option<Val<f32>>,
}

impl Modifier {
    pub fn new() -> Self {
        Self::default()
    }

    fn push(mut self, m: Mod) -> Self {
        self.mods.push(m);
        self
    }

    pub fn then(mut self, other: Self) -> Self {
        self.mods.extend(other.mods);
        let (own, new) = (&mut self.data, other.data);
        if new.weight > 0.0 {
            (own.weight, own.fill) = (new.weight, new.fill);
        }
        own.align = new.align.or(own.align);
        own.id = new.id.or(own.id);
        own.match_parent |= new.match_parent;
        self.z = other.z.or(self.z);
        self
    }

    pub fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }

    pub fn padding(self, insets: impl Into<Val<Insets>>) -> Self {
        self.push(Mod::Padding(insets.into()))
    }

    pub fn padding_all(self, dp: f32) -> Self {
        self.padding(Insets::all(dp))
    }

    pub fn padding_xy(self, horizontal: f32, vertical: f32) -> Self {
        self.padding(Insets::symmetric(horizontal, vertical))
    }

    fn bounds(self, bounds: Bounds) -> Self {
        self.push(Mod::Size(bounds))
    }

    pub fn width(self, dp: f32) -> Self {
        self.width_in(dp, dp)
    }

    pub fn height(self, dp: f32) -> Self {
        self.height_in(dp, dp)
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        self.bounds(Bounds {
            min_width: Some(width),
            max_width: Some(width),
            min_height: Some(height),
            max_height: Some(height),
            required: false,
        })
    }

    pub fn square(self, side: f32) -> Self {
        self.size(side, side)
    }

    pub fn required_size(self, width: f32, height: f32) -> Self {
        self.bounds(Bounds {
            min_width: Some(width),
            max_width: Some(width),
            min_height: Some(height),
            max_height: Some(height),
            required: true,
        })
    }

    pub fn size_of(self, size: impl Into<Val<Size>>) -> Self {
        self.push(Mod::SizeOf(size.into()))
    }

    pub fn width_in(self, min: f32, max: f32) -> Self {
        self.bounds(Bounds { min_width: Some(min), max_width: Some(max), ..Bounds::default() })
    }

    pub fn height_in(self, min: f32, max: f32) -> Self {
        self.bounds(Bounds { min_height: Some(min), max_height: Some(max), ..Bounds::default() })
    }

    pub fn min_size(self, width: f32, height: f32) -> Self {
        self.bounds(Bounds {
            min_width: Some(width),
            min_height: Some(height),
            ..Bounds::default()
        })
    }

    pub fn default_min_size(self, width: f32, height: f32) -> Self {
        self.push(Mod::DefaultMinSize(width, height))
    }

    pub fn fill_width(self) -> Self {
        self.fill_width_fraction(1.0)
    }

    pub fn fill_height(self) -> Self {
        self.push(Mod::Fill { width: None, height: Some(1.0) })
    }

    pub fn fill(self) -> Self {
        self.push(Mod::Fill { width: Some(1.0), height: Some(1.0) })
    }

    pub fn fill_width_fraction(self, fraction: f32) -> Self {
        self.push(Mod::Fill { width: Some(fraction), height: None })
    }

    #[doc(alias = "wrapContentSize")]
    pub fn wrap(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: true, height: true, align, unbounded: false })
    }

    pub fn wrap_width(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: true, height: false, align, unbounded: false })
    }

    pub fn wrap_height(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: false, height: true, align, unbounded: false })
    }

    pub fn wrap_unbounded(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: true, height: true, align, unbounded: true })
    }

    pub fn aspect_ratio(self, ratio: f32) -> Self {
        self.push(Mod::AspectRatio(ratio))
    }

    pub fn intrinsic_width(self) -> Self {
        self.push(Mod::Intrinsic { axis: Axis::Horizontal, kind: Intrinsic::Max })
    }

    pub fn intrinsic_height(self) -> Self {
        self.push(Mod::Intrinsic { axis: Axis::Vertical, kind: Intrinsic::Min })
    }

    #[doc(alias = "minimumInteractiveComponentSize")]
    pub fn touch_target(self) -> Self {
        self.push(Mod::TouchTarget(TOUCH_TARGET))
    }

    pub fn offset(self, offset: impl Into<Val<Point>>) -> Self {
        self.push(Mod::Offset(offset.into()))
    }

    pub fn weight(mut self, weight: f32) -> Self {
        (self.data.weight, self.data.fill) = (weight, true);
        self
    }

    pub fn weight_loose(mut self, weight: f32) -> Self {
        (self.data.weight, self.data.fill) = (weight, false);
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.data.align = Some(align);
        self
    }

    #[doc(alias = "matchParentSize")]
    pub fn match_parent(mut self) -> Self {
        self.data.match_parent = true;
        self
    }

    pub fn layout_id(mut self, id: u32) -> Self {
        self.data.id = Some(id);
        self
    }

    pub fn z_index(mut self, z: impl Into<Val<f32>>) -> Self {
        self.z = Some(z.into());
        self
    }

    pub fn background(self, color: impl Into<Val<Color>>, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::Background(color.into(), shape.into()))
    }

    pub fn background_brush(self, brush: Brush, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::BackgroundBrush(Rc::new(brush), shape.into()))
    }

    pub fn border(
        self,
        width: impl Into<Val<f32>>,
        color: impl Into<Val<Color>>,
        shape: impl Into<Val<Shape>>,
    ) -> Self {
        self.push(Mod::Border(width.into(), color.into(), shape.into()))
    }

    pub fn shadow(self, elevation: impl Into<Val<f32>>, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::Shadow(elevation.into(), shape.into()))
    }

    pub fn clip(self, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::Clip(shape.into()))
    }

    #[doc(alias = "graphicsLayer")]
    pub fn layer(self, layer: impl Into<Val<Layer>>) -> Self {
        self.push(Mod::Layer(layer.into()))
    }

    pub fn alpha(self, alpha: impl Into<Val<f32>>) -> Self {
        self.layer(alpha.into().map(Layer::alpha))
    }

    pub fn draw_behind(self, f: impl Fn(&mut Canvas<'_>) + 'static) -> Self {
        self.push(Mod::DrawBehind(Rc::new(f)))
    }

    #[doc(alias = "drawWithContent")]
    pub fn draw_front(self, f: impl Fn(&mut Canvas<'_>) + 'static) -> Self {
        self.push(Mod::DrawFront(Rc::new(f)))
    }

    pub fn cached(self) -> Self {
        self.push(Mod::Cached)
    }

    #[doc(alias = "combinedClickable")]
    pub fn click(self, click: Click) -> Self {
        self.push(Mod::Click(Rc::new(click)))
    }

    #[doc(alias = "clickable")]
    pub fn on_click(self, interaction: Interaction, f: impl Fn() + 'static) -> Self {
        self.click(Click::new(interaction, f))
    }

    pub fn hoverable(self, interaction: Interaction) -> Self {
        self.push(Mod::Hover(interaction))
    }

    pub fn on_hover(self, f: impl Fn(Option<Point>) + 'static) -> Self {
        self.push(Mod::HoverMove(Rc::new(f)))
    }

    pub fn draggable(self, drag: Drag) -> Self {
        self.push(Mod::Drag(Rc::new(drag)))
    }

    pub fn scroll(self, state: ScrollState, axis: Axis) -> Self {
        self.scroller(Scroller::new(state, axis)).push(Mod::Scroll { state, axis, reverse: false })
    }

    pub fn scroll_from_end(self, state: ScrollState, axis: Axis) -> Self {
        self.scroller(Scroller::new(state, axis).reversed(true)).push(Mod::Scroll {
            state,
            axis,
            reverse: true,
        })
    }

    pub fn scroller(self, scroller: Scroller) -> Self {
        self.push(Mod::Scroller(Rc::new(scroller)))
    }

    pub fn vertical_scroll(self, state: ScrollState) -> Self {
        self.scroll(state, Axis::Vertical)
    }

    pub fn horizontal_scroll(self, state: ScrollState) -> Self {
        self.scroll(state, Axis::Horizontal)
    }

    pub fn nested_scroll(self, connection: Rc<dyn NestedScroll>) -> Self {
        self.push(Mod::NestedScroll(connection))
    }

    pub fn cursor(self, icon: CursorIcon) -> Self {
        self.push(Mod::Cursor(icon))
    }

    pub fn block_input(self) -> Self {
        self.push(Mod::Block)
    }

    pub fn inert(self, inert: impl Into<Val<bool>>) -> Self {
        self.push(Mod::Inert(inert.into()))
    }

    pub fn visible(self, visible: impl Into<Val<bool>>) -> Self {
        let visible = visible.into();
        self.alpha(visible.clone().map(|visible| visible as u8 as f32))
            .inert(visible.map(|visible| !visible))
    }

    #[doc(alias = "pointerInput")]
    pub fn on_pointer(self, f: impl Fn(&PointerEvent) -> bool + 'static) -> Self {
        self.push(Mod::Pointer(Rc::new(f)))
    }

    pub fn long_press(self, held: State<bool>) -> Self {
        self.push(Mod::LongPress(held))
    }

    pub fn on_key(self, f: impl Fn(&KeyEvent) -> bool + 'static) -> Self {
        self.push(Mod::Key(Rc::new(f)))
    }

    pub fn focusable(self, interaction: Interaction) -> Self {
        self.push(Mod::Focus(interaction))
    }

    pub fn focus_entry(self, entry: Interaction) -> Self {
        self.push(Mod::FocusEntry(entry))
    }

    pub fn focus_within(self, focused: State<bool>) -> Self {
        self.push(Mod::FocusWithin(focused))
    }

    pub fn text_field(self) -> Self {
        self.push(Mod::TextField)
    }

    pub fn focus_group(self) -> Self {
        self.push(Mod::FocusGroup)
    }

    #[doc(alias = "onGloballyPositioned")]
    pub fn on_placed(self, f: impl Fn(material3_render::Rect) + 'static) -> Self {
        self.push(Mod::OnPlaced(Rc::new(f)))
    }

    #[doc(alias = "onSizeChanged")]
    pub fn on_size(self, f: impl Fn(Size) + 'static) -> Self {
        self.push(Mod::OnSize(Rc::new(f)))
    }

    #[doc(alias = "onTextLayout")]
    pub fn on_text_layout(self, f: impl Fn(&TextLayout) + 'static) -> Self {
        self.push(Mod::OnText(Rc::new(f)))
    }

    pub fn size_into(self, state: State<Size>) -> Self {
        self.on_size(move |size| state.set(size))
    }

    pub fn semantics(self, semantics: impl Into<Val<Semantics>>) -> Self {
        self.push(Mod::Semantics(Rc::new(semantics.into())))
    }
}
