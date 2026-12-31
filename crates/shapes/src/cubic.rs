use std::array;
use std::ops::{Add, Div, Mul};

use crate::math::{self, DISTANCE_EPSILON, lerp};
use crate::point::{Point, is_convex};

/// A cubic Bézier curve.
///
/// The numbers are x and y of the start, the first control point, the second one, and the end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(transparent)]
pub struct Cubic(pub [f32; 8]);

impl Cubic {
    /// Creates a curve from its start, its control points and its end.
    pub const fn new(anchor0: Point, control0: Point, control1: Point, anchor1: Point) -> Self {
        Self([
            anchor0.x, anchor0.y, control0.x, control0.y, control1.x, control1.y, anchor1.x,
            anchor1.y,
        ])
    }

    /// Creates a straight line.
    pub fn straight_line(start: Point, end: Point) -> Self {
        Self::new(start, start.lerp(end, 1.0 / 3.0), start.lerp(end, 2.0 / 3.0), end)
    }

    /// Creates the arc of a circle around `center`, on the shorter way from `start` to `end`.
    ///
    /// An arc of up to 90 degrees is very close to the circle. A longer one deviates from it more
    /// and more.
    #[track_caller]
    pub fn circular_arc(center: Point, start: Point, end: Point) -> Self {
        let to_start = start - center;
        let to_end = end - center;
        let direction0 = to_start.direction();
        let direction1 = to_end.direction();
        let tangent0 = direction0.rotated90();
        let tangent1 = direction1.rotated90();
        let cos_angle = direction0.dot(direction1);
        if cos_angle > 0.999 {
            return Self::straight_line(start, end);
        }
        let clockwise = tangent0.dot(to_end) >= 0.0;
        let k = to_start.length() * 4.0 / 3.0
            * ((2.0 * (1.0 - cos_angle)).sqrt() - (1.0 - cos_angle * cos_angle).sqrt())
            / (1.0 - cos_angle)
            * if clockwise { 1.0 } else { -1.0 };
        Self::new(start, start + tangent0 * k, end - tangent1 * k, end)
    }

    pub(crate) const fn empty(at: Point) -> Self {
        Self::new(at, at, at, at)
    }

    /// Returns the start.
    pub const fn anchor0(&self) -> Point {
        Point::new(self.0[0], self.0[1])
    }

    /// Returns the first control point.
    pub const fn control0(&self) -> Point {
        Point::new(self.0[2], self.0[3])
    }

    /// Returns the second control point.
    pub const fn control1(&self) -> Point {
        Point::new(self.0[4], self.0[5])
    }

    /// Returns the end.
    pub const fn anchor1(&self) -> Point {
        Point::new(self.0[6], self.0[7])
    }

    pub(crate) fn set_anchor1(&mut self, anchor1: Point) {
        self.0[6] = anchor1.x;
        self.0[7] = anchor1.y;
    }

    /// Returns the point at `t`, from 0.0 (start) to 1.0 (end).
    pub fn point_on_curve(&self, t: f32) -> Point {
        Point::new(self.axis(0).at(t), self.axis(1).at(t))
    }

    /// Divides the curve at `t`, from 0.0 to 1.0, into two.
    pub fn split(&self, t: f32) -> (Self, Self) {
        let u = 1.0 - t;
        let middle = self.point_on_curve(t);
        let [anchor0, control0, control1, anchor1] = self.points();
        let first = Self::new(
            anchor0,
            anchor0 * u + control0 * t,
            anchor0 * (u * u) + control0 * (2.0 * u * t) + control1 * (t * t),
            middle,
        );
        let second = Self::new(
            middle,
            control0 * (u * u) + control1 * (2.0 * u * t) + anchor1 * (t * t),
            control1 * u + anchor1 * t,
            anchor1,
        );
        (first, second)
    }

    /// Returns the same curve in the other direction.
    pub fn reversed(&self) -> Self {
        let [anchor0, control0, control1, anchor1] = self.points();
        Self::new(anchor1, control1, control0, anchor0)
    }

    /// Returns the curve with `f` applied to its four points.
    pub fn transformed(&self, f: impl Fn(f32, f32) -> (f32, f32)) -> Self {
        let [anchor0, control0, control1, anchor1] =
            self.points().map(|point| f(point.x, point.y).into());
        Self::new(anchor0, control0, control1, anchor1)
    }

    /// Returns the left, top, right and bottom edge.
    ///
    /// With `approximate`, they contain the control points, too. This is faster, but may be too
    /// large.
    pub fn calculate_bounds(&self, approximate: bool) -> [f32; 4] {
        if self.is_zero_length() {
            let Point { x, y } = self.anchor0();
            return [x, y, x, y];
        }
        let extent = if approximate { Axis::hull } else { Axis::extent };
        let (left, right) = extent(&self.axis(0));
        let (top, bottom) = extent(&self.axis(1));
        [left, top, right, bottom]
    }

    pub(crate) fn is_zero_length(&self) -> bool {
        is_same_point(self.anchor0(), self.anchor1())
    }

    pub(crate) fn is_convex_to(&self, next: &Self) -> bool {
        is_convex(self.anchor0(), self.anchor1(), next.anchor1())
    }

    pub(crate) fn lerp(&self, other: &Self, t: f32) -> Self {
        Self(array::from_fn(|i| lerp(self.0[i], other.0[i], t)))
    }

    const fn points(&self) -> [Point; 4] {
        [self.anchor0(), self.control0(), self.control1(), self.anchor1()]
    }

    fn axis(&self, index: usize) -> Axis {
        Axis(array::from_fn(|i| self.0[i * 2 + index]))
    }
}

impl Add for Cubic {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(array::from_fn(|i| self.0[i] + other.0[i]))
    }
}

impl Mul<f32> for Cubic {
    type Output = Self;

    fn mul(self, factor: f32) -> Self {
        Self(self.0.map(|value| value * factor))
    }
}

impl Div<f32> for Cubic {
    type Output = Self;

    fn div(self, divisor: f32) -> Self {
        self * (1.0 / divisor)
    }
}

pub(crate) fn is_same_point(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < DISTANCE_EPSILON && (a.y - b.y).abs() < DISTANCE_EPSILON
}

struct Axis([f32; 4]);

impl Axis {
    fn at(&self, t: f32) -> f32 {
        let [anchor0, control0, control1, anchor1] = self.0;
        let u = 1.0 - t;
        anchor0 * (u * u * u)
            + control0 * (3.0 * t * u * u)
            + control1 * (3.0 * t * t * u)
            + anchor1 * (t * t * t)
    }

    fn hull(&self) -> (f32, f32) {
        let [anchor0, control0, control1, anchor1] = self.0;
        (
            math::min(math::min(anchor0, anchor1), math::min(control0, control1)),
            math::max(math::max(anchor0, anchor1), math::max(control0, control1)),
        )
    }

    fn extent(&self) -> (f32, f32) {
        let [anchor0, control0, control1, anchor1] = self.0;
        let mut min = math::min(anchor0, anchor1);
        let mut max = math::max(anchor0, anchor1);
        let mut include = |t: f32| {
            if (0.0..=1.0).contains(&t) {
                let value = self.at(t);
                if value < min {
                    min = value;
                }
                if value > max {
                    max = value;
                }
            }
        };

        let a = -anchor0 + 3.0 * control0 - 3.0 * control1 + anchor1;
        let b = 2.0 * anchor0 - 4.0 * control0 + 2.0 * control1;
        let c = -anchor0 + control0;
        if a.abs() < DISTANCE_EPSILON {
            if b != 0.0 {
                include(2.0 * c / (-2.0 * b));
            }
        } else {
            let discriminant = b * b - 4.0 * a * c;
            if discriminant >= 0.0 {
                let root = discriminant.sqrt();
                include((-b + root) / (2.0 * a));
                include((-b - root) / (2.0 * a));
            }
        }
        (min, max)
    }
}
