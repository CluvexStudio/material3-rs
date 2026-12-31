use std::fmt::Write;
use std::slice::Iter;

const WEIGHTS: [(f32, f32); 7] = [
    (100.0, -1.0),
    (200.0, -0.76923),
    (300.0, -0.38464),
    (400.0, 0.0),
    (500.0, 0.23914),
    (600.0, 0.56525),
    (700.0, 1.0),
];

const ZEROS: usize = 14;
const SHORT: usize = 78;
const LONG: usize = 92;
const LETTERS: usize = 93;

type Point = [f32; 2];

/// Receives the outline of a symbol from [`IconData::trace`](crate::IconData::trace).
pub trait Pen {
    /// Starts a new outline.
    fn move_to(&mut self, x: f32, y: f32);
    /// Draws a straight line.
    fn line_to(&mut self, x: f32, y: f32);
    /// Draws a quadratic Bézier curve with the control point `cx` and `cy`.
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32);
    /// Closes the outline.
    fn close(&mut self);
}

struct Numbers<'a> {
    letters: Iter<'a, u8>,
    zeros: usize,
}

impl Numbers<'_> {
    fn letter(&mut self) -> usize {
        let letter = *self.letters.next().expect("the drawings are complete");
        (letter - b' ') as usize - (letter > b'"') as usize - (letter > b'\\') as usize
    }

    fn next(&mut self) -> i32 {
        if self.zeros > 0 {
            self.zeros -= 1;
            return 0;
        }
        let code = match self.letter() {
            zeros if zeros < ZEROS => {
                self.zeros = zeros;
                return 0;
            }
            code if code < SHORT => code,
            first if first < LONG => SHORT + (first - SHORT) * LETTERS + self.letter(),
            _ => SHORT + (LONG - SHORT + self.letter()) * LETTERS + self.letter(),
        };
        let double = (code - ZEROS + 2) as i32;
        if double % 2 == 0 { -double / 2 } else { double / 2 }
    }
}

fn thickness(weight: f32) -> f32 {
    let next = WEIGHTS.iter().position(|(w, _)| *w >= weight).unwrap_or(1).max(1);
    let ((from, low), (to, high)) = (WEIGHTS[next - 1], WEIGHTS[next]);
    low + (high - low) * (weight - from) / (to - from)
}

pub fn trace(drawings: &str, weight: f32, fill: f32, pen: &mut impl Pen) {
    let mut numbers = Numbers { letters: drawings.as_bytes().iter(), zeros: 0 };
    let lengths: Vec<usize> = (0..numbers.next()).map(|_| numbers.next() as usize).collect();
    let count = lengths.iter().sum();
    let mut is_on_curve = Vec::with_capacity(count + 6);
    while is_on_curve.len() < count {
        let flags = numbers.letter();
        is_on_curve.extend((0..6).map(|i| flags >> i & 1 == 1));
    }

    let thickness = thickness(weight);
    let (light, bold) = ((-thickness).max(0.0), thickness.max(0.0));
    let parts = [1.0, fill, light, bold, fill * light, fill * bold];
    let used = parts.iter().rposition(|part| *part > 0.0).unwrap_or(0);
    let mut points = vec![[0.0; 2]; count];
    for part in &parts[..=used] {
        let mut shift = [0; 2];
        for point in &mut points {
            for (shift, at) in shift.iter_mut().zip(point) {
                *shift += numbers.next();
                *at += part * *shift as f32;
            }
        }
    }

    let mut start = 0;
    for length in lengths {
        let own = start..start + length;
        start = own.end;
        if has_area(&points[own.clone()]) {
            contour(&points[own.clone()], &is_on_curve[own], pen);
        }
    }
}

fn has_area(points: &[Point]) -> bool {
    let Some(&[x, y]) = points.first() else { return false };
    let mut ways = points.iter().map(|p| [p[0] - x, p[1] - y]);
    let is_long = |way: &Point| way[0].abs() + way[1].abs() > 0.5;
    let Some(first) = ways.find(is_long) else { return false };
    ways.any(|way| (way[0] * first[1] - way[1] * first[0]).abs() > 0.5)
}

fn contour(points: &[Point], is_on_curve: &[bool], pen: &mut impl Pen) {
    let start = points[0];
    pen.move_to(start[0], start[1]);
    let mut control: Option<Point> = None;
    let closing = is_on_curve.last().filter(|is_end| !**is_end).map(|_| (&start, &true));
    for (&point, &is_end) in points.iter().zip(is_on_curve).skip(1).chain(closing) {
        match control {
            None if is_end => pen.line_to(point[0], point[1]),
            None => {}
            Some([x, y]) => {
                let middle = [(x + point[0]) / 2.0, (y + point[1]) / 2.0];
                let end = if is_end { point } else { middle };
                pen.quad_to(x, y, end[0], end[1]);
            }
        }
        control = (!is_end).then_some(point);
    }
    pen.close();
}

#[derive(Default)]
pub struct SvgPen(pub String);

impl SvgPen {
    fn add(&mut self, letter: char, numbers: &[f32]) {
        self.0.push(letter);
        for (i, number) in numbers.iter().enumerate() {
            let tenths = (number * 10.0).round() / 10.0 + 0.0;
            let gap = if i > 0 && tenths >= 0.0 { " " } else { "" };
            _ = write!(self.0, "{gap}{tenths}");
        }
    }
}

impl Pen for SvgPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.add('M', &[x, y]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.add('L', &[x, y]);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.add('Q', &[cx, cy, x, y]);
    }

    fn close(&mut self) {
        self.0.push('Z');
    }
}
