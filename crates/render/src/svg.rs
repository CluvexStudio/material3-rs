use crate::geom::Point;
use crate::path::{PathBuilder, SvgError};

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn error(&self, message: &'static str) -> SvgError {
        SvgError { offset: self.at, message }
    }

    fn skip_separators(&mut self) {
        while self.bytes.get(self.at).is_some_and(|b| b.is_ascii_whitespace() || *b == b',') {
            self.at += 1;
        }
    }

    fn at_number(&mut self) -> bool {
        self.skip_separators();
        self.bytes
            .get(self.at)
            .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.'))
    }

    fn number(&mut self) -> Result<f32, SvgError> {
        self.skip_separators();
        let start = self.at;
        let digits = |c: &mut Self| {
            while c.bytes.get(c.at).is_some_and(u8::is_ascii_digit) {
                c.at += 1;
            }
        };
        if matches!(self.bytes.get(self.at), Some(b'-' | b'+')) {
            self.at += 1;
        }
        digits(self);
        if self.bytes.get(self.at) == Some(&b'.') {
            self.at += 1;
            digits(self);
        }
        if matches!(self.bytes.get(self.at), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.bytes.get(self.at), Some(b'-' | b'+')) {
                self.at += 1;
            }
            digits(self);
        }
        std::str::from_utf8(&self.bytes[start..self.at])
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or(SvgError { offset: start, message: "expected a number" })
    }

    fn flag(&mut self) -> Result<bool, SvgError> {
        self.skip_separators();
        let flag = match self.bytes.get(self.at) {
            Some(b'0') => false,
            Some(b'1') => true,
            _ => return Err(self.error("expected an arc flag")),
        };
        self.at += 1;
        Ok(flag)
    }
}

pub(crate) fn parse(data: &str, out: &mut PathBuilder) -> Result<(), SvgError> {
    let mut c = Cursor { bytes: data.as_bytes(), at: 0 };
    let mut command = 0u8;
    let mut control: Option<(u8, Point)> = None;
    let mut start = Point::ZERO;
    loop {
        c.skip_separators();
        let Some(&byte) = c.bytes.get(c.at) else { return Ok(()) };
        if byte.is_ascii_alphabetic() {
            command = byte;
            c.at += 1;
        } else if command == 0 || matches!(command, b'z' | b'Z') || !c.at_number() {
            return Err(c.error("expected a command"));
        }
        if out.verbs_is_empty() && !matches!(command, b'M' | b'm') {
            return Err(c.error("path must start with a move"));
        }

        let origin = if command.is_ascii_lowercase() { out.current() } else { Point::ZERO };
        let point = |c: &mut Cursor| -> Result<Point, SvgError> {
            Ok(origin + Point::new(c.number()?, c.number()?))
        };
        let from = out.current();
        let mut next_control = None;
        match command.to_ascii_uppercase() {
            b'M' => {
                start = point(&mut c)?;
                out.move_to(start);
                command = if command == b'm' { b'l' } else { b'L' };
            }
            b'L' => {
                out.line_to(point(&mut c)?);
            }
            b'H' => {
                out.line_to((origin.x + c.number()?, from.y));
            }
            b'V' => {
                out.line_to((from.x, origin.y + c.number()?));
            }
            b'C' => {
                let (a, b, p) = (point(&mut c)?, point(&mut c)?, point(&mut c)?);
                out.cubic_to(a, b, p);
                next_control = Some((b'C', b));
            }
            b'S' => {
                let a = reflect(control, b'C', from);
                let (b, p) = (point(&mut c)?, point(&mut c)?);
                out.cubic_to(a, b, p);
                next_control = Some((b'C', b));
            }
            b'Q' => {
                let (a, p) = (point(&mut c)?, point(&mut c)?);
                out.quad_to(a, p);
                next_control = Some((b'Q', a));
            }
            b'T' => {
                let a = reflect(control, b'Q', from);
                out.quad_to(a, point(&mut c)?);
                next_control = Some((b'Q', a));
            }
            b'A' => {
                let radii = Point::new(c.number()?, c.number()?);
                let rotation = c.number()?.to_radians();
                let (large, sweep) = (c.flag()?, c.flag()?);
                arc(out, from, point(&mut c)?, radii, rotation, large, sweep);
            }
            b'Z' => {
                out.close();
                c.skip_separators();
                if c.bytes.get(c.at).is_some_and(|b| !matches!(b, b'M' | b'm')) {
                    out.move_to(start);
                }
            }
            _ => return Err(c.error("unknown command")),
        }
        control = next_control;
    }
}

fn reflect(control: Option<(u8, Point)>, kind: u8, current: Point) -> Point {
    match control {
        Some((k, p)) if k == kind => current * 2.0 - p,
        _ => current,
    }
}

fn arc(
    out: &mut PathBuilder,
    from: Point,
    to: Point,
    radii: Point,
    rotation: f32,
    large: bool,
    sweep: bool,
) {
    let (mut rx, mut ry) = (radii.x.abs(), radii.y.abs());
    if from == to {
        return;
    }
    if rx == 0.0 || ry == 0.0 {
        out.line_to(to);
        return;
    }
    let (sin, cos) = rotation.sin_cos();
    let half = (from - to) * 0.5;
    let p = Point::new(cos * half.x + sin * half.y, -sin * half.x + cos * half.y);
    let lambda = (p.x / rx).powi(2) + (p.y / ry).powi(2);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let denominator = (rx * p.y).powi(2) + (ry * p.x).powi(2);
    let mut k = (((rx * ry).powi(2) - denominator) / denominator).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let c = Point::new(k * rx * p.y / ry, -k * ry * p.x / rx);
    let mid = (from + to) * 0.5;
    let center = Point::new(cos * c.x - sin * c.y + mid.x, sin * c.x + cos * c.y + mid.y);
    let angle = |x: f32, y: f32| (y / ry).atan2(x / rx);
    let start = angle(p.x - c.x, p.y - c.y);
    let mut delta = angle(-p.x - c.x, -p.y - c.y) - start;
    if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    } else if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    }

    let steps = (delta.abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.0) as u32;
    let step = delta / steps as f32;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let map = |x: f32, y: f32| {
        let (x, y) = (x * rx, y * ry);
        Point::new(cos * x - sin * y + center.x, sin * x + cos * y + center.y)
    };
    for i in 0..steps {
        let (s0, c0) = (start + step * i as f32).sin_cos();
        let (s1, c1) = (start + step * (i + 1) as f32).sin_cos();
        let end = if i + 1 == steps { to } else { map(c1, s1) };
        out.cubic_to(map(c0 - k * s0, s0 + k * c0), map(c1 + k * s1, s1 - k * c1), end);
    }
}
