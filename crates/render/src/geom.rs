use std::ops::{Add, AddAssign, Mul, Neg, Sub};

/// A point, or a vector, in the plane. The y axis points down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// The horizontal coordinate.
    pub x: f32,
    /// The vertical coordinate.
    pub y: f32,
}

impl Point {
    /// The origin.
    pub const ZERO: Self = Self::new(0.0, 0.0);

    /// Creates a point.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Returns the vector of length 1.0 in this direction. Angles go clockwise from the right.
    pub fn from_angle(radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self::new(cos, sin)
    }

    /// Returns the length of the vector.
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// Returns the distance between two points.
    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    /// Returns the dot product.
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// Returns the cross product. It is positive if `other` is clockwise from this vector.
    pub fn cross(self, other: Self) -> f32 {
        self.x * other.y - self.y * other.x
    }

    /// Returns a point between both. A `t` of 0.0 gives this one, 1.0 gives `other`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    /// Returns the vector with the length 1.0. The zero vector stays as it is.
    pub fn normalized(self) -> Self {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { Self::ZERO }
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Point {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl From<(f32, f32)> for Point {
    fn from((x, y): (f32, f32)) -> Self {
        Self::new(x, y)
    }
}

/// A width and a height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

impl Size {
    /// No width and no height.
    pub const ZERO: Self = Self::new(0.0, 0.0);

    /// Creates a size.
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    /// Creates a size with the same width and height.
    pub const fn square(side: f32) -> Self {
        Self::new(side, side)
    }

    /// Returns the shorter side.
    pub fn min_side(self) -> f32 {
        self.width.min(self.height)
    }

    /// Returns the longer side.
    pub fn max_side(self) -> f32 {
        self.width.max(self.height)
    }

    /// Returns the center of a rectangle of this size at the origin.
    pub fn center(self) -> Point {
        Point::new(self.width * 0.5, self.height * 0.5)
    }

    /// Returns the rectangle of this size at the origin.
    pub fn to_rect(self) -> Rect {
        Rect::new(0.0, 0.0, self.width, self.height)
    }
}

impl From<(f32, f32)> for Size {
    fn from((width, height): (f32, f32)) -> Self {
        Self::new(width, height)
    }
}

/// A rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// The left edge.
    pub x0: f32,
    /// The top edge.
    pub y0: f32,
    /// The right edge.
    pub x1: f32,
    /// The bottom edge.
    pub y1: f32,
}

impl Rect {
    /// An empty rectangle at the origin.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0, 0.0);

    /// Creates a rectangle from its left, top, right and bottom edge.
    pub const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    /// Creates a rectangle from its top left corner and its size.
    pub fn from_origin_size(origin: Point, size: Size) -> Self {
        Self::new(origin.x, origin.y, origin.x + size.width, origin.y + size.height)
    }

    /// Creates a rectangle from its center and its size.
    pub fn from_center_size(center: Point, size: Size) -> Self {
        let (hw, hh) = (size.width * 0.5, size.height * 0.5);
        Self::new(center.x - hw, center.y - hh, center.x + hw, center.y + hh)
    }

    /// Returns the width. It is negative if the edges are in the wrong order.
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    /// Returns the height. It is negative if the edges are in the wrong order.
    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }

    /// Returns the width and the height.
    pub fn size(&self) -> Size {
        Size::new(self.width(), self.height())
    }

    /// Returns the top left corner.
    pub fn origin(&self) -> Point {
        Point::new(self.x0, self.y0)
    }

    /// Returns the center.
    pub fn center(&self) -> Point {
        Point::new((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }

    /// Returns whether the rectangle has no area.
    pub fn is_empty(&self) -> bool {
        !(self.x1 > self.x0 && self.y1 > self.y0)
    }

    /// Returns whether `p` is inside. The left and the top edge belong to the rectangle, the others
    /// do not.
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x0 && p.x < self.x1 && p.y >= self.y0 && p.y < self.y1
    }

    /// Returns whether `other` is completely inside.
    pub fn contains_rect(&self, other: &Rect) -> bool {
        other.x0 >= self.x0 && other.x1 <= self.x1 && other.y0 >= self.y0 && other.y1 <= self.y1
    }

    /// Returns whether both have an area in common.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }

    /// Returns the area that both have in common. It may be empty.
    pub fn intersect(&self, other: &Rect) -> Rect {
        Rect::new(
            self.x0.max(other.x0),
            self.y0.max(other.y0),
            self.x1.min(other.x1),
            self.y1.min(other.y1),
        )
    }

    /// Returns the smallest rectangle that contains both.
    pub fn union(&self, other: &Rect) -> Rect {
        Rect::new(
            self.x0.min(other.x0),
            self.y0.min(other.y0),
            self.x1.max(other.x1),
            self.y1.max(other.y1),
        )
    }

    /// Returns the rectangle with every edge moved outwards by `by`, or inwards if this is
    /// negative.
    pub fn expand(&self, by: f32) -> Rect {
        Rect::new(self.x0 - by, self.y0 - by, self.x1 + by, self.y1 + by)
    }

    /// Returns the rectangle moved by `by`.
    pub fn translate(&self, by: Point) -> Rect {
        Rect::new(self.x0 + by.x, self.y0 + by.y, self.x1 + by.x, self.y1 + by.y)
    }

    pub(crate) fn to_array(self) -> [f32; 4] {
        [self.x0, self.y0, self.x1, self.y1]
    }
}

/// The radii of rounded corners: top left, top right, bottom right, bottom left.
///
/// An infinite radius rounds the corner as much as possible.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Radii(pub [f32; 4]);

impl Radii {
    /// Sharp corners.
    pub const ZERO: Self = Self([0.0; 4]);
    /// Corners that are as round as possible, as those of a pill.
    pub const FULL: Self = Self([f32::INFINITY; 4]);

    /// Creates four equal radii.
    pub const fn all(radius: f32) -> Self {
        Self([radius; 4])
    }

    /// Returns the radii for a rectangle of this size.
    ///
    /// Infinite ones become half of the shorter side. If neighbors do not fit beside each other,
    /// all shrink.
    pub fn resolve(self, size: Size) -> [f32; 4] {
        let half = size.min_side().max(0.0) * 0.5;
        let r = self.0.map(|r| if r.is_finite() { r.max(0.0) } else { half });
        let ratio = |sum: f32, side: f32| if sum > side { side / sum } else { 1.0 };
        let scale = ratio(r[0] + r[1], size.width)
            .min(ratio(r[3] + r[2], size.width))
            .min(ratio(r[0] + r[3], size.height))
            .min(ratio(r[1] + r[2], size.height))
            .max(0.0);
        r.map(|r| r * scale)
    }

    /// Returns whether `p` is inside of a rounded rectangle of this size at the origin.
    pub fn contains(self, size: Size, p: Point) -> bool {
        if !size.to_rect().contains(p) {
            return false;
        }
        let (left, top) = (p.x < size.width * 0.5, p.y < size.height * 0.5);
        let [tl, tr, br, bl] = self.resolve(size);
        let r = match (left, top) {
            (true, true) => tl,
            (false, true) => tr,
            (false, false) => br,
            (true, false) => bl,
        };
        let dx = r - if left { p.x } else { size.width - p.x };
        let dy = r - if top { p.y } else { size.height - p.y };
        dx <= 0.0 || dy <= 0.0 || dx * dx + dy * dy <= r * r
    }

    /// Returns the radii with left and right exchanged.
    pub fn mirrored(self) -> Self {
        let [tl, tr, br, bl] = self.0;
        Self([tr, tl, bl, br])
    }
}

impl From<f32> for Radii {
    fn from(radius: f32) -> Self {
        Self::all(radius)
    }
}

impl From<[f32; 4]> for Radii {
    fn from(radii: [f32; 4]) -> Self {
        Self(radii)
    }
}

/// A transformation that keeps lines straight: moving, scaling, rotating and skewing.
///
/// It maps x to `a * x + c * y + e` and y to `b * x + d * y + f`. The product `m * n` applies `n`
/// first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    /// The factor from x to x.
    pub a: f32,
    /// The factor from x to y.
    pub b: f32,
    /// The factor from y to x.
    pub c: f32,
    /// The factor from y to y.
    pub d: f32,
    /// The horizontal movement.
    pub e: f32,
    /// The vertical movement.
    pub f: f32,
}

impl Default for Affine {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Affine {
    /// The transformation that changes nothing.
    pub const IDENTITY: Self = Self::scale(1.0, 1.0);

    /// Creates a transformation from its factors.
    pub const fn new(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) -> Self {
        Self { a, b, c, d, e, f }
    }

    /// Creates a movement.
    pub const fn translate(x: f32, y: f32) -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, x, y)
    }

    /// Creates a scaling from the origin.
    pub const fn scale(x: f32, y: f32) -> Self {
        Self::new(x, 0.0, 0.0, y, 0.0, 0.0)
    }

    /// Creates a clockwise rotation around the origin.
    pub fn rotate(radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self::new(cos, sin, -sin, cos, 0.0, 0.0)
    }

    /// Returns the transformation without the movement.
    pub const fn linear(self) -> Self {
        Self { e: 0.0, f: 0.0, ..self }
    }

    /// Returns the transformation with `pivot` as its fixed point instead of the origin.
    pub fn around(self, pivot: Point) -> Self {
        Self::translate(pivot.x, pivot.y) * self * Self::translate(-pivot.x, -pivot.y)
    }

    /// Transforms a point.
    pub fn apply(&self, p: Point) -> Point {
        Point::new(self.a * p.x + self.c * p.y + self.e, self.b * p.x + self.d * p.y + self.f)
    }

    /// Returns the transformation that undoes this one, or `None` if there is none.
    pub fn inverse(&self) -> Option<Self> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-12 {
            return None;
        }
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Some(Self::new(a, b, c, d, -(a * self.e + c * self.f), -(b * self.e + d * self.f)))
    }

    /// Returns whether this only moves and scales, without mirroring.
    pub fn is_axis_aligned(&self) -> bool {
        self.b == 0.0 && self.c == 0.0 && self.a >= 0.0 && self.d >= 0.0
    }

    /// Returns the factor by which lengths grow on average.
    pub fn mean_scale(&self) -> f32 {
        if self.is_axis_aligned() && self.a == self.d {
            return self.a;
        }
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }

    /// Returns the smallest rectangle that contains the transformed `r`.
    pub fn map_rect(&self, r: &Rect) -> Rect {
        let p = self.apply(r.origin());
        let q = self.apply(Point::new(r.x1, r.y1));
        if self.b == 0.0 && self.c == 0.0 {
            return Rect::new(p.x.min(q.x), p.y.min(q.y), p.x.max(q.x), p.y.max(q.y));
        }
        let s = self.apply(Point::new(r.x1, r.y0));
        let t = self.apply(Point::new(r.x0, r.y1));
        Rect::new(
            p.x.min(q.x).min(s.x).min(t.x),
            p.y.min(q.y).min(s.y).min(t.y),
            p.x.max(q.x).max(s.x).max(t.x),
            p.y.max(q.y).max(s.y).max(t.y),
        )
    }
}

impl Mul for Affine {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        Self::new(
            self.a * r.a + self.c * r.b,
            self.b * r.a + self.d * r.b,
            self.a * r.c + self.c * r.d,
            self.b * r.c + self.d * r.d,
            self.a * r.e + self.c * r.f + self.e,
            self.b * r.e + self.d * r.f + self.f,
        )
    }
}
