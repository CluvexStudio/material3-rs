use crate::cubic::Cubic;
use crate::feature::{Feature, FeatureKind};
use crate::math::{self, DISTANCE_EPSILON};
use crate::point::{Point, is_convex};
use crate::rounding::{CornerRounding, Rounding};

pub(crate) fn round_corners(vertices: &[Point], rounding: Rounding) -> Vec<Feature> {
    let n = vertices.len();
    let next = |i: usize| (i + 1) % n;
    let previous = |i: usize| (i + n - 1) % n;

    let corners: Vec<Corner> = (0..n)
        .map(|i| {
            Corner::new(
                vertices[previous(i)],
                vertices[i],
                vertices[next(i)],
                rounding.of_vertex(i),
            )
        })
        .collect();

    let shares: Vec<Share> = (0..n)
        .map(|i| {
            let side = (vertices[i] - vertices[next(i)]).length();
            let arcs = corners[i].arc_cut + corners[next(i)].arc_cut;
            let total = corners[i].full_cut() + corners[next(i)].full_cut();
            let (arc, smoothing) = if arcs > side {
                (side / arcs, 0.0)
            } else if total > side {
                (1.0, (side - arcs) / (total - arcs))
            } else {
                (1.0, 1.0)
            };
            Share { arc, smoothing }
        })
        .collect();

    let rounded: Vec<Vec<Cubic>> = (0..n)
        .map(|i| {
            let corner = &corners[i];
            corner.cubics(corner.cut(shares[previous(i)]), corner.cut(shares[i]))
        })
        .collect();
    let starts: Vec<Point> = rounded.iter().map(|cubics| cubics[0].anchor0()).collect();

    let mut features = Vec::with_capacity(n * 2);
    for (i, cubics) in rounded.into_iter().enumerate() {
        let end = cubics[cubics.len() - 1].anchor1();
        let kind = if is_convex(vertices[previous(i)], vertices[i], vertices[next(i)]) {
            FeatureKind::ConvexCorner
        } else {
            FeatureKind::ConcaveCorner
        };
        features.push(Feature::new_unchecked(kind, cubics));
        features.push(Feature::edge(Cubic::straight_line(end, starts[next(i)])));
    }
    features
}

#[derive(Clone, Copy)]
struct Share {
    arc: f32,
    smoothing: f32,
}

struct Corner {
    previous: Point,
    vertex: Point,
    next: Point,
    to_previous: Point,
    to_next: Point,
    rounding: CornerRounding,
    arc_cut: f32,
}

impl Corner {
    fn new(previous: Point, vertex: Point, next: Point, rounding: CornerRounding) -> Self {
        let to_previous = (previous - vertex) / (previous - vertex).length();
        let to_next = (next - vertex) / (next - vertex).length();
        let cos_angle = to_previous.dot(to_next);
        let sin_angle = (1.0 - cos_angle * cos_angle).sqrt();
        let arc_cut = if f64::from(sin_angle) > 1e-3 {
            rounding.radius * (cos_angle + 1.0) / sin_angle
        } else {
            0.0
        };
        Self { previous, vertex, next, to_previous, to_next, rounding, arc_cut }
    }

    fn full_cut(&self) -> f32 {
        (1.0 + self.rounding.smoothing) * self.arc_cut
    }

    fn cut(&self, share: Share) -> f32 {
        self.arc_cut * share.arc + (self.full_cut() - self.arc_cut) * share.smoothing
    }

    fn cubics(&self, cut_before: f32, cut_after: f32) -> Vec<Cubic> {
        let cut = math::min(cut_before, cut_after);
        if self.arc_cut < DISTANCE_EPSILON
            || cut < DISTANCE_EPSILON
            || self.rounding.radius < DISTANCE_EPSILON
        {
            return vec![Cubic::straight_line(self.vertex, self.vertex)];
        }
        let arc_cut = math::min(cut, self.arc_cut);
        let radius = self.rounding.radius * arc_cut / self.arc_cut;
        let center_distance = (radius * radius + arc_cut * arc_cut).sqrt();
        let bisector = ((self.to_previous + self.to_next) / 2.0).direction();
        let arc = Arc { center: self.vertex + bisector * center_distance, radius, cut: arc_cut };
        let start = self.vertex + self.to_previous * arc_cut;
        let end = self.vertex + self.to_next * arc_cut;
        let before = self.flanking_curve(&arc, cut_before, self.previous, start, end);
        let after = self.flanking_curve(&arc, cut_after, self.next, end, start).reversed();
        vec![before, Cubic::circular_arc(arc.center, before.anchor1(), after.anchor0()), after]
    }

    fn smoothing_within(&self, cut: f32) -> f32 {
        let smoothing = self.rounding.smoothing;
        if cut > self.full_cut() {
            smoothing
        } else if cut > self.arc_cut {
            smoothing * (cut - self.arc_cut) / (self.full_cut() - self.arc_cut)
        } else {
            0.0
        }
    }

    fn flanking_curve(
        &self,
        arc: &Arc,
        cut: f32,
        neighbor: Point,
        arc_start: Point,
        arc_end: Point,
    ) -> Cubic {
        let smoothing = self.smoothing_within(cut);
        let side = (neighbor - self.vertex).direction();
        let curve_start = self.vertex + side * arc.cut * (1.0 + smoothing);
        let towards = arc_start.lerp((arc_start + arc_end) / 2.0, smoothing);
        let curve_end = arc.center + (towards - arc.center).direction() * arc.radius;
        let tangent = (curve_end - arc.center).rotated90();
        let control1 = intersection(neighbor, side, curve_end, tangent).unwrap_or(arc_start);
        let control0 = (curve_start + control1 * 2.0) / 3.0;
        Cubic::new(curve_start, control0, control1, curve_end)
    }
}

struct Arc {
    center: Point,
    radius: f32,
    cut: f32,
}

fn intersection(p0: Point, direction0: Point, p1: Point, direction1: Point) -> Option<Point> {
    let normal = direction1.rotated90();
    let denominator = direction0.dot(normal);
    let numerator = (p1 - p0).dot(normal);
    if denominator.abs() < DISTANCE_EPSILON
        || denominator.abs() < DISTANCE_EPSILON * numerator.abs()
    {
        return None;
    }
    Some(p0 + direction0 * (numerator / denominator))
}
