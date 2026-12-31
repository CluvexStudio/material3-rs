use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};

use crate::geom::{Affine, Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verb {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

#[derive(Debug)]
struct Data {
    id: u64,
    verbs: Vec<Verb>,
    bounds: Rect,
}

#[derive(Clone, Debug)]
pub struct Path(Arc<Data>);

pub(crate) struct PathWatch(Weak<Data>);

impl PathWatch {
    pub fn is_gone(&self) -> bool {
        self.0.strong_count() == 0
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}

impl Path {
    pub fn build(f: impl FnOnce(&mut PathBuilder)) -> Self {
        let mut builder = PathBuilder::default();
        f(&mut builder);
        builder.finish()
    }

    pub fn from_svg(data: &str) -> Result<Self, SvgError> {
        let mut builder = PathBuilder::default();
        crate::svg::parse(data, &mut builder)?;
        Ok(builder.finish())
    }

    pub(crate) fn id(&self) -> u64 {
        self.0.id
    }

    pub(crate) fn watch(&self) -> PathWatch {
        PathWatch(Arc::downgrade(&self.0))
    }

    pub fn verbs(&self) -> &[Verb] {
        &self.0.verbs
    }

    pub fn is_empty(&self) -> bool {
        self.0.verbs.is_empty()
    }

    pub fn bounds(&self) -> Rect {
        self.0.bounds
    }

    pub fn transformed(&self, m: &Affine) -> Self {
        Self::build(|b| {
            for verb in self.verbs() {
                b.push(match *verb {
                    Verb::Move(p) => Verb::Move(m.apply(p)),
                    Verb::Line(p) => Verb::Line(m.apply(p)),
                    Verb::Quad(c, p) => Verb::Quad(m.apply(c), m.apply(p)),
                    Verb::Cubic(c, d, p) => Verb::Cubic(m.apply(c), m.apply(d), m.apply(p)),
                    Verb::Close => Verb::Close,
                });
            }
        })
    }

    pub fn contains(&self, p: Point) -> bool {
        if !self.bounds().contains(p) {
            return false;
        }
        let mut winding = 0;
        for contour in flatten(self, &Affine::IDENTITY, 0.1) {
            let n = contour.points.len();
            for i in 0..n {
                let (a, b) = (contour.points[i], contour.points[(i + 1) % n]);
                if (a.y <= p.y) != (b.y <= p.y) {
                    let side = (b - a).cross(p - a);
                    if a.y <= p.y && side > 0.0 {
                        winding += 1;
                    } else if a.y > p.y && side < 0.0 {
                        winding -= 1;
                    }
                }
            }
        }
        winding != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SvgError {
    pub offset: usize,
    pub message: &'static str,
}

impl std::fmt::Display for SvgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid SVG path at byte {}: {}", self.offset, self.message)
    }
}

impl std::error::Error for SvgError {}

#[derive(Default)]
pub struct PathBuilder {
    verbs: Vec<Verb>,
    start: Point,
    current: Point,
}

impl PathBuilder {
    pub fn current(&self) -> Point {
        self.current
    }

    pub(crate) fn verbs_is_empty(&self) -> bool {
        self.verbs.is_empty()
    }

    pub fn move_to(&mut self, p: impl Into<Point>) -> &mut Self {
        self.push(Verb::Move(p.into()));
        self
    }

    pub fn line_to(&mut self, p: impl Into<Point>) -> &mut Self {
        self.push(Verb::Line(p.into()));
        self
    }

    pub fn quad_to(&mut self, c: impl Into<Point>, p: impl Into<Point>) -> &mut Self {
        self.push(Verb::Quad(c.into(), p.into()));
        self
    }

    pub fn cubic_to(
        &mut self,
        c0: impl Into<Point>,
        c1: impl Into<Point>,
        p: impl Into<Point>,
    ) -> &mut Self {
        self.push(Verb::Cubic(c0.into(), c1.into(), p.into()));
        self
    }

    pub fn close(&mut self) -> &mut Self {
        self.push(Verb::Close);
        self
    }

    pub fn rect(&mut self, r: Rect) -> &mut Self {
        self.move_to((r.x0, r.y0))
            .line_to((r.x1, r.y0))
            .line_to((r.x1, r.y1))
            .line_to((r.x0, r.y1))
            .close()
    }

    pub fn rrect(&mut self, r: Rect, [tl, tr, br, bl]: [f32; 4]) -> &mut Self {
        const K: f32 = 1.0 - 0.552_284_8;
        self.move_to((r.x0 + tl, r.y0));
        self.line_to((r.x1 - tr, r.y0));
        self.cubic_to((r.x1 - tr * K, r.y0), (r.x1, r.y0 + tr * K), (r.x1, r.y0 + tr));
        self.line_to((r.x1, r.y1 - br));
        self.cubic_to((r.x1, r.y1 - br * K), (r.x1 - br * K, r.y1), (r.x1 - br, r.y1));
        self.line_to((r.x0 + bl, r.y1));
        self.cubic_to((r.x0 + bl * K, r.y1), (r.x0, r.y1 - bl * K), (r.x0, r.y1 - bl));
        self.line_to((r.x0, r.y0 + tl));
        self.cubic_to((r.x0, r.y0 + tl * K), (r.x0 + tl * K, r.y0), (r.x0 + tl, r.y0));
        self.close()
    }

    pub fn circle(&mut self, center: Point, radius: f32) -> &mut Self {
        let r =
            Rect::new(center.x - radius, center.y - radius, center.x + radius, center.y + radius);
        self.rrect(r, [radius; 4])
    }

    pub fn arc(&mut self, center: Point, radius: f32, start: f32, sweep: f32) -> &mut Self {
        let first = center + Point::from_angle(start) * radius;
        if self.verbs.is_empty() || matches!(self.verbs.last(), Some(Verb::Close)) {
            self.move_to(first);
        } else if self.current.distance(first) > 1e-4 {
            self.line_to(first);
        }
        let steps = quarters(sweep);
        let step = sweep / steps as f32;
        let k = 4.0 / 3.0 * (step / 4.0).tan() * radius;
        for i in 0..steps {
            let (a0, a1) = (start + step * i as f32, start + step * (i + 1) as f32);
            let (d0, d1) = (Point::from_angle(a0), Point::from_angle(a1));
            let (p0, p1) = (center + d0 * radius, center + d1 * radius);
            self.cubic_to(p0 + Point::new(-d0.y, d0.x) * k, p1 - Point::new(-d1.y, d1.x) * k, p1);
        }
        self
    }

    pub fn push(&mut self, verb: Verb) {
        match verb {
            Verb::Move(p) => (self.start, self.current) = (p, p),
            Verb::Line(p) | Verb::Quad(_, p) | Verb::Cubic(_, _, p) => self.current = p,
            Verb::Close => self.current = self.start,
        }
        self.verbs.push(verb);
    }

    pub fn finish(self) -> Path {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let mut bounds = Rect::new(f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut include = |p: Point| {
            bounds = Rect::new(
                bounds.x0.min(p.x),
                bounds.y0.min(p.y),
                bounds.x1.max(p.x),
                bounds.y1.max(p.y),
            );
        };
        for verb in &self.verbs {
            match *verb {
                Verb::Move(p) | Verb::Line(p) => include(p),
                Verb::Quad(c, p) => [c, p].into_iter().for_each(&mut include),
                Verb::Cubic(c, d, p) => [c, d, p].into_iter().for_each(&mut include),
                Verb::Close => {}
            }
        }
        if bounds.x0 > bounds.x1 {
            bounds = Rect::ZERO;
        }
        Path(Arc::new(Data {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            verbs: self.verbs,
            bounds,
        }))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Join {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub width: f32,
    pub cap: Cap,
    pub join: Join,
}

impl Stroke {
    pub const fn new(width: f32) -> Self {
        Self { width, cap: Cap::Butt, join: Join::Miter }
    }

    pub const fn round(width: f32) -> Self {
        Self { width, cap: Cap::Round, join: Join::Round }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Contour {
    pub points: Vec<Point>,
    corner: Vec<bool>,
    closed: bool,
}

impl Contour {
    fn push(&mut self, p: Point, corner: bool) {
        if let Some(last) = self.points.last()
            && last.distance(p) < 1e-3
        {
            *self.corner.last_mut().unwrap() |= corner;
            return;
        }
        self.points.push(p);
        self.corner.push(corner);
    }
}

pub(crate) fn flatten(path: &Path, m: &Affine, tolerance: f32) -> Vec<Contour> {
    let mut contours = Vec::new();
    let mut contour = Contour::default();
    let finish = |contour: &mut Contour, contours: &mut Vec<Contour>| {
        if !contour.points.is_empty() {
            contours.push(std::mem::take(contour));
        }
    };
    let mut start = Point::ZERO;
    let mut current = Point::ZERO;
    for verb in path.verbs() {
        if contour.points.is_empty() && !matches!(verb, Verb::Move(_)) {
            contour.push(current, true);
        }
        match *verb {
            Verb::Move(p) => {
                finish(&mut contour, &mut contours);
                (start, current) = (m.apply(p), m.apply(p));
                contour.push(current, true);
            }
            Verb::Line(p) => {
                current = m.apply(p);
                contour.push(current, true);
            }
            Verb::Quad(c, p) => {
                let (p0, c, p) = (current, m.apply(c), m.apply(p));
                let n = subdivisions(0.25, (p0 - c * 2.0 + p).length(), tolerance);
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    contour.push(p0.lerp(c, t).lerp(c.lerp(p, t), t), false);
                }
                contour.push(p, true);
                current = p;
            }
            Verb::Cubic(c, d, p) => {
                let (p0, c, d, p) = (current, m.apply(c), m.apply(d), m.apply(p));
                let deviation = (p0 - c * 2.0 + d).length().max((c - d * 2.0 + p).length());
                let n = subdivisions(0.75, deviation, tolerance);
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    let mid = c.lerp(d, t);
                    let (a, b) = (p0.lerp(c, t).lerp(mid, t), mid.lerp(d.lerp(p, t), t));
                    contour.push(a.lerp(b, t), false);
                }
                contour.push(p, true);
                current = p;
            }
            Verb::Close => {
                contour.closed = true;
                if contour.points.len() > 1 && contour.points[0].distance(current) < 1e-3 {
                    contour.points.pop();
                    contour.corner.pop();
                }
                finish(&mut contour, &mut contours);
                current = start;
            }
        }
    }
    finish(&mut contour, &mut contours);
    contours
}

pub(crate) fn quarters(angle: f32) -> u32 {
    (angle.abs() / std::f32::consts::FRAC_PI_2 - 0.001).ceil().max(1.0) as u32
}

fn subdivisions(factor: f32, deviation: f32, tolerance: f32) -> u32 {
    ((factor * deviation / tolerance).sqrt().ceil() as u32).clamp(1, 256)
}

pub(crate) fn stroke_outline(contours: &[Contour], stroke: &Stroke) -> Vec<Vec<Point>> {
    let half = stroke.width * 0.5;
    let mut outlines = Vec::new();
    for contour in contours {
        let points = &contour.points;
        let n = points.len();
        if n < 2 {
            dot(points.first().copied(), half, stroke.cap, &mut outlines);
            continue;
        }
        let segments = if contour.closed && n > 2 { n } else { n - 1 };
        let normals: Vec<Point> = (0..segments)
            .map(|i| {
                let d = (points[(i + 1) % n] - points[i]).normalized();
                Point::new(d.y, -d.x) * half
            })
            .collect();
        let closed = segments == n;

        let mut left = Vec::with_capacity(n * 2 + 16);
        let mut right = Vec::with_capacity(n * 2 + 16);
        if !closed {
            left.push(points[0] + normals[0]);
            right.push(points[0] - normals[0]);
        }
        let joints = if closed { 0..n } else { 1..n - 1 };
        for i in joints {
            let (a, b) = (normals[(i + segments - 1) % segments], normals[i]);
            let style = if contour.corner[i] { stroke.join } else { Join::Round };
            let clockwise = a.cross(b) >= 0.0;
            let cos = a.dot(b) / (half * half);
            let reach = half * ((1.0 - cos).max(0.0) / (1.0 + cos).max(1e-6)).sqrt() * 2.0;
            let room = points[i]
                .distance(points[(i + n - 1) % n])
                .min(points[i].distance(points[(i + 1) % n]));
            if cos > 0.996 || (!contour.corner[i] && cos > 0.8 && reach < room) {
                left.extend([points[i] + a, points[i] + b]);
                right.extend([points[i] - a, points[i] - b]);
            } else {
                join(&mut left, points[i], a, b, clockwise, style);
                join(&mut right, points[i], -a, -b, !clockwise, style);
            }
        }
        if closed {
            right.reverse();
            outlines.push(left);
            outlines.push(right);
        } else {
            let (first, last) = (points[0], points[n - 1]);
            let end = normals[segments - 1];
            left.push(last + end);
            right.push(last - end);
            cap(&mut left, last, end, stroke.cap);
            left.extend(right.into_iter().rev());
            cap(&mut left, first, -normals[0], stroke.cap);
            outlines.push(left);
        }
    }
    outlines
}

fn dot(center: Option<Point>, half: f32, cap: Cap, outlines: &mut Vec<Vec<Point>>) {
    let Some(center) = center else { return };
    let mut outline = Vec::new();
    match cap {
        Cap::Butt => return,
        Cap::Round => arc(&mut outline, center, Point::new(half, 0.0), std::f32::consts::TAU),
        Cap::Square => outline.extend(
            [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(x, y)| center + Point::new(x, y)),
        ),
    }
    outlines.push(outline);
}

fn join(out: &mut Vec<Point>, pivot: Point, a: Point, b: Point, outer: bool, style: Join) {
    if !outer {
        out.extend([pivot + a, pivot, pivot + b]);
        return;
    }
    out.push(pivot + a);
    match style {
        Join::Round => arc(out, pivot, a, a.cross(b).atan2(a.dot(b))),
        Join::Miter => {
            let cos = a.dot(b) / a.dot(a).max(1e-12);
            if cos > -0.875 {
                out.push(pivot + (a + b) * (1.0 / (1.0 + cos)));
            }
        }
        Join::Bevel => {}
    }
    out.push(pivot + b);
}

fn cap(out: &mut Vec<Point>, center: Point, normal: Point, cap: Cap) {
    match cap {
        Cap::Butt => {}
        Cap::Round => arc(out, center, normal, std::f32::consts::PI),
        Cap::Square => {
            let forward = Point::new(-normal.y, normal.x);
            out.extend([center + normal + forward, center - normal + forward]);
        }
    }
}

fn arc(out: &mut Vec<Point>, center: Point, from: Point, sweep: f32) {
    let radius = from.length().max(0.01);
    let step = 2.0 * (1.0 - (0.08 / radius).min(0.5)).acos();
    let n = (sweep.abs() / step).ceil().max(1.0) as u32;
    let (sin, cos) = (sweep / n as f32).sin_cos();
    let mut v = from;
    for _ in 1..n {
        v = Point::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
        out.push(center + v);
    }
}

pub struct PathMeasure {
    points: Vec<Point>,
    lengths: Vec<f32>,
}

impl PathMeasure {
    pub fn new(path: &Path, tolerance: f32) -> Self {
        let mut contour =
            flatten(path, &Affine::IDENTITY, tolerance).into_iter().next().unwrap_or_default();
        if contour.closed && !contour.points.is_empty() {
            contour.points.push(contour.points[0]);
        }
        let mut total = 0.0;
        let mut lengths = Vec::with_capacity(contour.points.len());
        for (i, p) in contour.points.iter().enumerate() {
            if i > 0 {
                total += p.distance(contour.points[i - 1]);
            }
            lengths.push(total);
        }
        Self { points: contour.points, lengths }
    }

    pub fn length(&self) -> f32 {
        self.lengths.last().copied().unwrap_or(0.0)
    }

    fn locate(&self, distance: f32) -> (usize, Point) {
        let d = distance.min(self.length()).max(0.0);
        let i = self.lengths.partition_point(|&l| l < d).clamp(1, self.points.len() - 1);
        let span = self.lengths[i] - self.lengths[i - 1];
        let t = if span > 0.0 { (d - self.lengths[i - 1]) / span } else { 0.0 };
        (i, self.points[i - 1].lerp(self.points[i], t))
    }

    pub fn position(&self, distance: f32) -> Option<Point> {
        (self.points.len() > 1).then(|| self.locate(distance).1)
    }

    pub fn segment(&self, from: f32, to: f32, out: &mut PathBuilder) {
        if self.points.len() < 2 || to <= from {
            return;
        }
        let ((i, a), (j, b)) = (self.locate(from), self.locate(to));
        out.move_to(a);
        for p in &self.points[i..j] {
            out.line_to(*p);
        }
        out.line_to(b);
    }
}
