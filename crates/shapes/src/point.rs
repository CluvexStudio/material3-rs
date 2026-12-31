use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::math::{self, lerp};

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

    pub(crate) fn on_circle(radius: f32, angle: f32) -> Self {
        Self::new(math::cos(angle), math::sin(angle)) * radius
    }

    pub(crate) fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    pub(crate) fn length_squared(self) -> f32 {
        self.dot(self)
    }

    #[track_caller]
    pub(crate) fn direction(self) -> Self {
        let length = self.length();
        assert!(length > 0.0, "a vector without length has no direction");
        self / length
    }

    pub(crate) fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub(crate) fn rotated90(self) -> Self {
        Self::new(-self.y, self.x)
    }

    pub(crate) fn lerp(self, other: Self, t: f32) -> Self {
        Self::new(lerp(self.x, other.x, t), lerp(self.y, other.y, t))
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Point {
    type Output = Self;

    fn mul(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }
}

impl Div<f32> for Point {
    type Output = Self;

    fn div(self, divisor: f32) -> Self {
        Self::new(self.x / divisor, self.y / divisor)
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

impl From<Point> for (f32, f32) {
    fn from(point: Point) -> Self {
        (point.x, point.y)
    }
}

pub(crate) fn is_convex(previous: Point, current: Point, next: Point) -> bool {
    let incoming = current - previous;
    let outgoing = next - current;
    incoming.x * outgoing.y - incoming.y * outgoing.x > 0.0
}

pub(crate) fn is_collinear(a: Point, b: Point, c: Point, tolerance: f32) -> bool {
    let normal = (b - a).rotated90();
    let ac = c - a;
    let projection = normal.dot(ac).abs();
    projection < tolerance || projection < tolerance * normal.length() * ac.length()
}
