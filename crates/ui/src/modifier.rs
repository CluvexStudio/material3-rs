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

/// The space on the four sides of an element, in dp.
///
/// In right-to-left layouts, the start is on the right.
#[doc(alias = "PaddingValues")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    /// The space at the start edge.
    pub start: f32,
    /// The space at the top.
    pub top: f32,
    /// The space at the end edge.
    pub end: f32,
    /// The space at the bottom.
    pub bottom: f32,
}

impl Insets {
    /// No space on any side.
    pub const ZERO: Self = Self::all(0.0);

    /// Creates insets from the space at the start, at the top, at the end and at the bottom.
    pub const fn new(start: f32, top: f32, end: f32, bottom: f32) -> Self {
        Self { start, top, end, bottom }
    }

    /// Creates insets with the same space on all sides.
    pub const fn all(v: f32) -> Self {
        Self::new(v, v, v, v)
    }

    /// Creates insets with `horizontal` dp at the start and the end and `vertical` dp at the top
    /// and the bottom.
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self::new(horizontal, vertical, horizontal, vertical)
    }

    /// Creates insets with `v` dp at the start and the end.
    pub const fn horizontal(v: f32) -> Self {
        Self::symmetric(v, 0.0)
    }

    /// Creates insets with `v` dp at the top and the bottom.
    pub const fn vertical(v: f32) -> Self {
        Self::symmetric(0.0, v)
    }

    /// Returns the sum of the start and the end.
    pub fn width(&self) -> f32 {
        self.start + self.end
    }

    /// Returns the sum of the top and the bottom.
    pub fn height(&self) -> f32 {
        self.top + self.bottom
    }

    /// Returns the larger space of both for every side.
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

/// The outline of an element, for backgrounds, borders, shadows and clipping.
///
/// A number converts into a rectangle with corners of that radius in dp.
#[derive(Clone)]
pub enum Shape {
    /// A rectangle with rounded corners.
    Corners(Corners),
    /// Any other outline, see [`Shape::path`].
    Path(Rc<PathShape>),
}

pub struct PathShape {
    build: Box<dyn Fn(Size, bool) -> Path>,
    cache: RefCell<Option<(Size, bool, Path)>>,
}

impl Shape {
    /// A rectangle with sharp corners.
    pub const RECT: Self = Self::Corners(Corners::NONE);
    /// A rectangle whose shorter sides are half circles. A square becomes a circle.
    pub const PILL: Self = Self::Corners(Corners::FULL);

    /// Creates a rectangle whose corners have the given radius in dp.
    pub const fn rounded(radius: f32) -> Self {
        Self::Corners(Corners::all(radius))
    }

    /// Creates a shape from a function that returns the outline for a size in dp.
    ///
    /// The second argument of `build` is `true` in right-to-left layouts. The last outline is kept
    /// until the size or the direction changes.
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

/// A transformation of a drawn element that does not affect the layout.
///
/// Pointer input follows the transformation. See [`Modifier::layer`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// The opacity, in `0.0..=1.0`. At `0.0` the element is not drawn and takes no pointer input.
    pub alpha: f32,
    /// The horizontal and vertical scale. The default is `1.0` for both.
    pub scale: Point,
    /// The shift to the right and down, in dp.
    pub translation: Point,
    /// The clockwise rotation in radians.
    pub rotation: f32,
    /// The fixed point of scale and rotation, as a fraction of the size. The default is the center,
    /// `(0.5, 0.5)`.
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
    /// Creates a layer that only changes the opacity.
    pub fn alpha(alpha: f32) -> Self {
        Self { alpha, ..Self::default() }
    }

    /// Creates a layer that only scales, equally in both directions.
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

/// Changes the size, the look or the behavior of one element.
///
/// Modifiers are applied from the outside to the inside, so their order matters. Padding before a
/// background stays free, and padding after it is filled by it. The same method can be used more
/// than once.
///
/// Arguments of the type `impl Into<Val<T>>` take a value, a [`State`], an [`Anim`] or a [`Val`].
/// When one of these changes, only the layout or the drawing is updated.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let interaction = ui.interaction();
/// let card = Modifier::new()
///     .padding(8.0)
///     .fill_width()
///     .background(Color::rgb(0xeaddff), 12.0)
///     .on_click(interaction, || println!("opened"))
///     .padding(16.0);
/// Column::new().modifier(card).show(ui, |ui| {
///     let title = TextSpec::new("Shopping list", TextStyle::default());
///     ui.text_node(Modifier::new(), title, Color::BLACK);
/// });
/// # }
/// ```
#[derive(Clone, Default)]
#[must_use]
pub struct Modifier {
    pub(crate) mods: SmallVec<[Mod; 2]>,
    pub(crate) data: ParentData,
    pub(crate) z: Option<Val<f32>>,
}

impl Modifier {
    /// Creates a modifier that changes nothing.
    pub fn new() -> Self {
        Self::default()
    }

    fn push(mut self, m: Mod) -> Self {
        self.mods.push(m);
        self
    }

    /// Adds all modifiers of `other` inside of these.
    ///
    /// If both set a weight, an alignment, a layout id or a z-index, `other` wins.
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

    /// Applies `f` if `condition` is `true`.
    pub fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }

    /// Adds space around the content, in dp.
    pub fn padding(self, insets: impl Into<Val<Insets>>) -> Self {
        self.push(Mod::Padding(insets.into()))
    }

    /// Adds `dp` of space on all sides.
    pub fn padding_all(self, dp: f32) -> Self {
        self.padding(Insets::all(dp))
    }

    /// Adds `horizontal` dp at the start and the end and `vertical` dp at the top and the bottom.
    pub fn padding_xy(self, horizontal: f32, vertical: f32) -> Self {
        self.padding(Insets::symmetric(horizontal, vertical))
    }

    fn bounds(self, bounds: Bounds) -> Self {
        self.push(Mod::Size(bounds))
    }

    /// Sets the width in dp, within the limits of the surrounding layout.
    pub fn width(self, dp: f32) -> Self {
        self.width_in(dp, dp)
    }

    /// Sets the height in dp, within the limits of the surrounding layout.
    pub fn height(self, dp: f32) -> Self {
        self.height_in(dp, dp)
    }

    /// Sets the width and the height in dp, within the limits of the surrounding layout.
    pub fn size(self, width: f32, height: f32) -> Self {
        self.bounds(Bounds {
            min_width: Some(width),
            max_width: Some(width),
            min_height: Some(height),
            max_height: Some(height),
            required: false,
        })
    }

    /// Sets the width and the height to `side` dp, within the limits of the surrounding layout.
    pub fn square(self, side: f32) -> Self {
        self.size(side, side)
    }

    /// Sets the width and the height in dp, even if the surrounding layout does not allow them.
    ///
    /// An element that is too large or too small is centered in the space that it gets.
    pub fn required_size(self, width: f32, height: f32) -> Self {
        self.bounds(Bounds {
            min_width: Some(width),
            max_width: Some(width),
            min_height: Some(height),
            max_height: Some(height),
            required: true,
        })
    }

    /// Sets the size in dp from a value that may change, for example an animation.
    ///
    /// An infinite width or height leaves that direction as it is.
    pub fn size_of(self, size: impl Into<Val<Size>>) -> Self {
        self.push(Mod::SizeOf(size.into()))
    }

    /// Limits the width to `min..=max` dp, within the limits of the surrounding layout.
    pub fn width_in(self, min: f32, max: f32) -> Self {
        self.bounds(Bounds { min_width: Some(min), max_width: Some(max), ..Bounds::default() })
    }

    /// Limits the height to `min..=max` dp, within the limits of the surrounding layout.
    pub fn height_in(self, min: f32, max: f32) -> Self {
        self.bounds(Bounds { min_height: Some(min), max_height: Some(max), ..Bounds::default() })
    }

    /// Sets the smallest width and height in dp, within the limits of the surrounding layout.
    pub fn min_size(self, width: f32, height: f32) -> Self {
        self.bounds(Bounds {
            min_width: Some(width),
            min_height: Some(height),
            ..Bounds::default()
        })
    }

    /// Sets the smallest width and height in dp where nothing around the element sets a minimum.
    pub fn default_min_size(self, width: f32, height: f32) -> Self {
        self.push(Mod::DefaultMinSize(width, height))
    }

    /// Takes the whole available width. Has no effect if the width is unlimited.
    pub fn fill_width(self) -> Self {
        self.fill_width_fraction(1.0)
    }

    /// Takes the whole available height. Has no effect if the height is unlimited.
    pub fn fill_height(self) -> Self {
        self.push(Mod::Fill { width: None, height: Some(1.0) })
    }

    /// Takes the whole available width and height. An unlimited direction stays as it is.
    pub fn fill(self) -> Self {
        self.push(Mod::Fill { width: Some(1.0), height: Some(1.0) })
    }

    /// Takes a part of the available width, in `0.0..=1.0`. Has no effect if the width is
    /// unlimited.
    pub fn fill_width_fraction(self, fraction: f32) -> Self {
        self.push(Mod::Fill { width: Some(fraction), height: None })
    }

    /// Lets the content be smaller than the minimum size and places it at `align` in the remaining
    /// space.
    #[doc(alias = "wrapContentSize")]
    pub fn wrap(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: true, height: true, align, unbounded: false })
    }

    /// Lets the content be narrower than the minimum width and places it at `align`.
    pub fn wrap_width(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: true, height: false, align, unbounded: false })
    }

    /// Lets the content be lower than the minimum height and places it at `align`.
    pub fn wrap_height(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: false, height: true, align, unbounded: false })
    }

    /// Lets the content have any size, even beyond the available space, and places it at `align`.
    pub fn wrap_unbounded(self, align: Align) -> Self {
        self.push(Mod::Wrap { width: true, height: true, align, unbounded: true })
    }

    /// Sets the ratio of width to height.
    ///
    /// The element takes the largest available width. If the height does not fit then, it takes the
    /// largest available height. Has no effect if both are unlimited.
    pub fn aspect_ratio(self, ratio: f32) -> Self {
        self.push(Mod::AspectRatio(ratio))
    }

    /// Makes the element as wide as its content would like to be, for example text without line
    /// breaks.
    pub fn intrinsic_width(self) -> Self {
        self.push(Mod::Intrinsic { axis: Axis::Horizontal, kind: Intrinsic::Max })
    }

    /// Makes the element as high as its content needs at least.
    ///
    /// In a row, this lets elements with [`fill_height`](Self::fill_height) become as high as the
    /// highest of the others.
    pub fn intrinsic_height(self) -> Self {
        self.push(Mod::Intrinsic { axis: Axis::Vertical, kind: Intrinsic::Min })
    }

    /// Reserves at least 48 dp in both directions and centers the element in them.
    ///
    /// Touches anywhere in this area reach the element, even where
    /// [`Ui::with_touch_space`](crate::Ui::with_touch_space) has reduced the reserved space.
    #[doc(alias = "minimumInteractiveComponentSize")]
    pub fn touch_target(self) -> Self {
        self.push(Mod::TouchTarget(TOUCH_TARGET))
    }

    /// Moves the element by `offset` dp without affecting the layout. Input moves with it.
    ///
    /// In right-to-left layouts, a positive `x` moves it to the left.
    pub fn offset(self, offset: impl Into<Val<Point>>) -> Self {
        self.push(Mod::Offset(offset.into()))
    }

    /// Takes a share of the space that is left in a [`Row`](crate::Row) or a
    /// [`Column`](crate::Column).
    ///
    /// The space is divided in proportion to the weights of all elements, and the element fills its
    /// share.
    pub fn weight(mut self, weight: f32) -> Self {
        (self.data.weight, self.data.fill) = (weight, true);
        self
    }

    /// Takes a share of the space like [`weight`](Self::weight), but the element may be smaller
    /// than it.
    pub fn weight_loose(mut self, weight: f32) -> Self {
        (self.data.weight, self.data.fill) = (weight, false);
        self
    }

    /// Sets the position of this element in a [`Stack`](crate::Stack), a [`Row`](crate::Row) or a
    /// [`Column`](crate::Column).
    ///
    /// It replaces the alignment of the container. A row uses only the vertical part and a column
    /// only the horizontal part.
    pub fn align(mut self, align: Align) -> Self {
        self.data.align = Some(align);
        self
    }

    /// Gives the element the size of the surrounding [`Stack`](crate::Stack) without influencing
    /// that size.
    #[doc(alias = "matchParentSize")]
    pub fn match_parent(mut self) -> Self {
        self.data.match_parent = true;
        self
    }

    /// Sets a number by which [`MeasureCx::find`](crate::MeasureCx::find) finds the element.
    pub fn layout_id(mut self, id: u32) -> Self {
        self.data.id = Some(id);
        self
    }

    /// Sets the order in which overlapping siblings are drawn. The default is `0.0`.
    ///
    /// Elements with a higher value are in front and get input first. Equal values keep the order
    /// of the interface.
    pub fn z_index(mut self, z: impl Into<Val<f32>>) -> Self {
        self.z = Some(z.into());
        self
    }

    /// Fills the area behind the content with a color.
    pub fn background(self, color: impl Into<Val<Color>>, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::Background(color.into(), shape.into()))
    }

    /// Fills the area behind the content with a brush, for example a gradient.
    pub fn background_brush(self, brush: Brush, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::BackgroundBrush(Rc::new(brush), shape.into()))
    }

    /// Draws a border of `width` dp along the inside of the edge, on top of the content.
    ///
    /// The width is rounded up to whole pixels. The border takes no space, so add padding if the
    /// content should stay clear of it.
    pub fn border(
        self,
        width: impl Into<Val<f32>>,
        color: impl Into<Val<Color>>,
        shape: impl Into<Val<Shape>>,
    ) -> Self {
        self.push(Mod::Border(width.into(), color.into(), shape.into()))
    }

    /// Draws the shadow of an element that is raised by `elevation` dp.
    ///
    /// The shadow of a [`Shape::path`] is that of a rounded rectangle.
    pub fn shadow(self, elevation: impl Into<Val<f32>>, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::Shadow(elevation.into(), shape.into()))
    }

    /// Cuts off drawing and pointer input outside of `shape`.
    pub fn clip(self, shape: impl Into<Val<Shape>>) -> Self {
        self.push(Mod::Clip(shape.into()))
    }

    /// Transforms the drawn element without affecting the layout, see [`Layer`].
    #[doc(alias = "graphicsLayer")]
    pub fn layer(self, layer: impl Into<Val<Layer>>) -> Self {
        self.push(Mod::Layer(layer.into()))
    }

    /// Sets the opacity, in `0.0..=1.0`. At `0.0` the element is not drawn and takes no pointer
    /// input.
    pub fn alpha(self, alpha: impl Into<Val<f32>>) -> Self {
        self.layer(alpha.into().map(Layer::alpha))
    }

    /// Draws with `f` behind the content.
    ///
    /// When a state that `f` reads changes, the element is only drawn again.
    pub fn draw_behind(self, f: impl Fn(&mut Canvas<'_>) + 'static) -> Self {
        self.push(Mod::DrawBehind(Rc::new(f)))
    }

    /// Draws with `f` on top of the content.
    ///
    /// When a state that `f` reads changes, the element is only drawn again.
    #[doc(alias = "drawWithContent")]
    pub fn draw_front(self, f: impl Fn(&mut Canvas<'_>) + 'static) -> Self {
        self.push(Mod::DrawFront(Rc::new(f)))
    }

    /// Keeps the drawing of the content until something in it changes.
    ///
    /// This helps with detailed drawings that rarely change. Content that changes with the time and
    /// text that is being edited are not kept.
    pub fn cached(self) -> Self {
        self.push(Mod::Cached)
    }

    /// Reacts to clicks, long presses and the keyboard as `click` describes.
    #[doc(alias = "combinedClickable")]
    pub fn click(self, click: Click) -> Self {
        self.push(Mod::Click(Rc::new(click)))
    }

    /// Calls `f` when the element is clicked, also with the keyboard or by a screen reader.
    ///
    /// Presses, hovering and focus are reported to `interaction`.
    #[doc(alias = "clickable")]
    pub fn on_click(self, interaction: Interaction, f: impl Fn() + 'static) -> Self {
        self.click(Click::new(interaction, f))
    }

    /// Reports to `interaction` whether the mouse is over the element.
    pub fn hoverable(self, interaction: Interaction) -> Self {
        self.push(Mod::Hover(interaction))
    }

    /// Calls `f` with the position of the mouse in the element in dp, and with `None` when it
    /// leaves.
    pub fn on_hover(self, f: impl Fn(Option<Point>) + 'static) -> Self {
        self.push(Mod::HoverMove(Rc::new(f)))
    }

    /// Lets the element be dragged as `drag` describes.
    pub fn draggable(self, drag: Drag) -> Self {
        self.push(Mod::Drag(Rc::new(drag)))
    }

    /// Lets the content be larger than the element and scroll along `axis`.
    ///
    /// The content is cut off at both ends of the axis.
    pub fn scroll(self, state: ScrollState, axis: Axis) -> Self {
        self.scroller(Scroller::new(state, axis)).push(Mod::Scroll { state, axis, reverse: false })
    }

    /// Scrolls like [`scroll`](Self::scroll), but starts at the end, as in a chat.
    ///
    /// An offset of `0.0` shows the end of the content, and a larger one shows more of what is
    /// before it.
    pub fn scroll_from_end(self, state: ScrollState, axis: Axis) -> Self {
        self.scroller(Scroller::new(state, axis).reversed(true)).push(Mod::Scroll {
            state,
            axis,
            reverse: true,
        })
    }

    /// Passes scrolling to `scroller` without moving the content.
    pub fn scroller(self, scroller: Scroller) -> Self {
        self.push(Mod::Scroller(Rc::new(scroller)))
    }

    /// Lets the content be higher than the element and scroll vertically.
    pub fn vertical_scroll(self, state: ScrollState) -> Self {
        self.scroll(state, Axis::Vertical)
    }

    /// Lets the content be wider than the element and scroll horizontally.
    pub fn horizontal_scroll(self, state: ScrollState) -> Self {
        self.scroll(state, Axis::Horizontal)
    }

    /// Lets `connection` take part in the scrolling of the elements inside.
    pub fn nested_scroll(self, connection: Rc<dyn NestedScroll>) -> Self {
        self.push(Mod::NestedScroll(connection))
    }

    /// Sets the mouse cursor over the element. The innermost element with a cursor wins.
    pub fn cursor(self, icon: CursorIcon) -> Self {
        self.push(Mod::Cursor(icon))
    }

    /// Keeps presses from reaching the elements behind this one and the click of those around it.
    pub fn block_input(self) -> Self {
        self.push(Mod::Block)
    }

    /// Sets whether the element and its content are excluded from input, focus and accessibility.
    pub fn inert(self, inert: impl Into<Val<bool>>) -> Self {
        self.push(Mod::Inert(inert.into()))
    }

    /// Sets whether the element is shown and reacts to input. It keeps its space while it is
    /// hidden.
    pub fn visible(self, visible: impl Into<Val<bool>>) -> Self {
        let visible = visible.into();
        self.alpha(visible.clone().map(|visible| visible as u8 as f32))
            .inert(visible.map(|visible| !visible))
    }

    /// Calls `f` with the presses and movements of a pointer, with positions relative to the
    /// element.
    ///
    /// Every press is offered to `f`. If it returns `true`, it also gets the movements and the end
    /// of this press, and no other gesture uses them. The return value of these later calls has no
    /// meaning.
    #[doc(alias = "pointerInput")]
    pub fn on_pointer(self, f: impl Fn(&PointerEvent) -> bool + 'static) -> Self {
        self.push(Mod::Pointer(Rc::new(f)))
    }

    /// Sets `held` to `true` when a finger or a pen rests on the element for half a second.
    ///
    /// It is `false` again when the pointer is lifted. The click of that press does not happen. The
    /// mouse has no effect.
    pub fn long_press(self, held: State<bool>) -> Self {
        self.push(Mod::LongPress(held))
    }

    /// Calls `f` for keys that are pressed or released while the focus is in this element.
    ///
    /// If `f` returns `true`, the key counts as used. Otherwise the elements around this one get
    /// it. A text field handles keys before `f`.
    pub fn on_key(self, f: impl Fn(&KeyEvent) -> bool + 'static) -> Self {
        self.push(Mod::Key(Rc::new(f)))
    }

    /// Lets the element take the keyboard focus and reports it to `interaction`.
    pub fn focusable(self, interaction: Interaction) -> Self {
        self.push(Mod::Focus(interaction))
    }

    /// Lets [`Interaction::request_focus`] on `entry` focus the first suitable element inside this
    /// one.
    ///
    /// A focus that is already inside stays where it is.
    pub fn focus_entry(self, entry: Interaction) -> Self {
        self.push(Mod::FocusEntry(entry))
    }

    /// Sets `focused` to whether an element inside has a focus that is visible, as with a keyboard.
    pub fn focus_within(self, focused: State<bool>) -> Self {
        self.push(Mod::FocusWithin(focused))
    }

    /// Marks the area that belongs to the text input inside, such as its icons and padding.
    ///
    /// A press in it places the cursor, and the whole area is scrolled into view while typing.
    pub fn text_field(self) -> Self {
        self.push(Mod::TextField)
    }

    /// Combines the elements inside into one stop of the Tab key. The arrow keys move between them.
    pub fn focus_group(self) -> Self {
        self.push(Mod::FocusGroup)
    }

    /// Calls `f` with the bounds of the element in the window in dp, first and after every change.
    #[doc(alias = "onGloballyPositioned")]
    pub fn on_placed(self, f: impl Fn(material3_render::Rect) + 'static) -> Self {
        self.push(Mod::OnPlaced(Rc::new(f)))
    }

    /// Calls `f` with the size of the element in dp, first and after every change.
    #[doc(alias = "onSizeChanged")]
    pub fn on_size(self, f: impl Fn(Size) + 'static) -> Self {
        self.push(Mod::OnSize(Rc::new(f)))
    }

    /// Calls `f` with the laid out text of a text element, first and after every change.
    #[doc(alias = "onTextLayout")]
    pub fn on_text_layout(self, f: impl Fn(&TextLayout) + 'static) -> Self {
        self.push(Mod::OnText(Rc::new(f)))
    }

    /// Writes the size of the element in dp into `state`.
    pub fn size_into(self, state: State<Size>) -> Self {
        self.on_size(move |size| state.set(size))
    }

    /// Describes the element to screen readers and tests. Several calls add up, and the first one
    /// wins.
    pub fn semantics(self, semantics: impl Into<Val<Semantics>>) -> Self {
        self.push(Mod::Semantics(Rc::new(semantics.into())))
    }
}
