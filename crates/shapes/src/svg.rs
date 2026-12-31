use std::error::Error;
use std::f64::consts::PI;
use std::fmt;

use crate::cubic::{Cubic, is_same_point};
use crate::detect::{detect_features, make_clockwise};
use crate::feature::Feature;
use crate::math;
use crate::point::Point;
use crate::polygon::RoundedPolygon;

/// Reads the path data of an SVG picture and finds its corners.
///
/// Only the first closed shape counts. The result can be passed to
/// [`RoundedPolygon::from_features`](crate::RoundedPolygon::from_features).
///
/// # Errors
///
/// Returns an error if the path is not valid, or if it does not describe a polygon.
pub fn parse_svg_path(path: &str) -> Result<Vec<Feature>, SvgPathError> {
    let cubics = parse_cubics(path)?;
    let gap =
        cubics.windows(2).position(|pair| !is_same_point(pair[0].anchor1(), pair[1].anchor0()));
    let first_shape = &cubics[..gap.unwrap_or(cubics.len())];
    RoundedPolygon::try_from_features(detect_features(first_shape), None)
        .and_then(make_clockwise)
        .map(|polygon| polygon.features().to_vec())
        .map_err(SvgPathError::NotAPolygon)
}

/// The reason why [`parse_svg_path`] cannot read a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SvgPathError {
    /// This part of the path is not a number.
    InvalidNumber(String),
    /// This letter is not a command.
    UnknownCommand(char),
    /// This command does not have enough parameters.
    MissingParameters(char),
    /// The path does not describe a polygon, for this reason.
    NotAPolygon(&'static str),
}

impl fmt::Display for SvgPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNumber(text) => write!(f, "`{text}` is not a number"),
            Self::UnknownCommand(letter) => write!(f, "`{letter}` is not a command"),
            Self::MissingParameters(letter) => {
                write!(f, "the command `{letter}` does not have enough parameters")
            }
            Self::NotAPolygon(reason) => f.write_str(reason),
        }
    }
}

impl Error for SvgPathError {}

fn parse_cubics(path: &str) -> Result<Vec<Cubic>, SvgPathError> {
    let mut pen = Pen::default();
    let mut is_first = true;
    let mut rest = path;
    while let Some(letter) = rest.chars().next() {
        let (parameters, following) = {
            let text = &rest[letter.len_utf8()..];
            let is_letter = |c: char| c.is_ascii_alphabetic();
            text.split_at(text.find(is_letter).unwrap_or(text.len()))
        };
        rest = following;
        if letter.is_whitespace() && parameters.trim().is_empty() {
            continue;
        }
        let command = Command { letter, parameters: parse_parameters(parameters)? };
        if is_first || command.name() == 'm' {
            pen.start_shape(&command)?;
        } else {
            pen.draw(&command)?;
        }
        is_first = false;
    }
    Ok(pen.cubics)
}

fn parse_parameters(text: &str) -> Result<Vec<f32>, SvgPathError> {
    text.split([' ', ','])
        .map(str::trim)
        .filter(|number| !number.is_empty())
        .map(|number| number.parse().map_err(|_| SvgPathError::InvalidNumber(number.to_owned())))
        .collect()
}

struct Command {
    letter: char,
    parameters: Vec<f32>,
}

impl Command {
    fn name(&self) -> char {
        self.letter.to_ascii_lowercase()
    }

    fn is_relative(&self) -> bool {
        self.letter.is_lowercase()
    }

    fn parameter_count(&self) -> Option<usize> {
        match self.name() {
            'm' | 'l' | 't' => Some(2),
            'h' | 'v' => Some(1),
            'c' => Some(6),
            's' | 'q' => Some(4),
            'a' => Some(7),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Pen {
    cubics: Vec<Cubic>,
    start: Point,
    position: Point,
    previous: Option<char>,
}

impl Pen {
    fn start_shape(&mut self, command: &Command) -> Result<(), SvgPathError> {
        let [x, y, ..] = command.parameters[..] else {
            return Err(SvgPathError::MissingParameters(command.letter));
        };
        let origin = if command.is_relative() { self.start } else { Point::ZERO };
        self.start = origin + Point::new(x, y);
        self.position = self.start;
        self.previous = None;
        let used = command.parameter_count().unwrap_or(0);
        self.draw(&Command {
            letter: if command.is_relative() { 'l' } else { 'L' },
            parameters: command.parameters.iter().skip(used).copied().collect(),
        })
    }

    fn draw(&mut self, command: &Command) -> Result<(), SvgPathError> {
        if command.name() == 'z' {
            self.line_to(self.start);
            return Ok(());
        }
        let count =
            command.parameter_count().ok_or(SvgPathError::UnknownCommand(command.letter))?;
        for parameters in command.parameters.chunks(count) {
            if parameters.len() < count {
                return Err(SvgPathError::MissingParameters(command.letter));
            }
            self.draw_once(command.name(), command.is_relative(), parameters);
            self.previous = Some(command.name());
        }
        Ok(())
    }

    fn draw_once(&mut self, name: char, is_relative: bool, parameters: &[f32]) {
        let position = self.position;
        let coordinate = |i: usize, origin: f32| {
            if is_relative { origin + parameters[i] } else { parameters[i] }
        };
        let x = |i: usize| coordinate(i, position.x);
        let y = |i: usize| coordinate(i, position.y);
        let point = |i: usize| Point::new(x(i), y(i + 1));
        match name {
            'l' => self.line_to(point(0)),
            'h' => self.line_to(Point::new(x(0), position.y)),
            'v' => self.line_to(Point::new(position.x, y(0))),
            'c' => self.curve_to(point(0), point(2), point(4)),
            's' => self.curve_to(self.reflected_control(['c', 's']), point(0), point(2)),
            'q' => self.curve_to(point(0), point(0), point(2)),
            't' => {
                let control = self.reflected_control(['q', 't']);
                self.curve_to(control, control, point(0));
            }
            'a' => {
                let arc = Arc {
                    start: position,
                    end: point(5),
                    radius_x: parameters[0],
                    radius_y: parameters[1],
                    rotation: parameters[2],
                    is_large: parameters[3] != 0.0,
                    is_clockwise: parameters[4] != 0.0,
                };
                for cubic in arc.to_cubics() {
                    self.add(cubic);
                }
            }
            _ => unreachable!("only commands with parameters are repeated"),
        }
    }

    fn line_to(&mut self, end: Point) {
        self.add(Cubic::straight_line(self.position, end));
    }

    fn curve_to(&mut self, control0: Point, control1: Point, end: Point) {
        self.add(Cubic::new(self.position, control0, control1, end));
    }

    fn add(&mut self, cubic: Cubic) {
        self.position = cubic.anchor1();
        self.cubics.push(cubic);
    }

    fn reflected_control(&self, commands: [char; 2]) -> Point {
        match (self.previous, self.cubics.last()) {
            (Some(previous), Some(cubic)) if commands.contains(&previous) => {
                self.position + (self.position - cubic.control1())
            }
            _ => self.position,
        }
    }
}

#[derive(Clone, Copy)]
struct Arc {
    start: Point,
    end: Point,
    radius_x: f32,
    radius_y: f32,
    rotation: f32,
    is_large: bool,
    is_clockwise: bool,
}

impl Arc {
    fn to_cubics(self) -> Vec<Cubic> {
        let [x0, y0, x1, y1] = [self.start.x, self.start.y, self.end.x, self.end.y].map(f64::from);
        let [radius_x, radius_y] = [self.radius_x, self.radius_y].map(f64::from);
        let rotation = f64::from(self.rotation) / 180.0 * PI;
        let (sin, cos) = rotation.sin_cos();

        let (x0, y0) = ((x0 * cos + y0 * sin) / radius_x, (-x0 * sin + y0 * cos) / radius_y);
        let (x1, y1) = ((x1 * cos + y1 * sin) / radius_x, (-x1 * sin + y1 * cos) / radius_y);
        let dx = x0 - x1;
        let dy = y0 - y1;
        let distance_squared = dx * dx + dy * dy;
        if distance_squared == 0.0 {
            return Vec::new();
        }
        let discriminant = 1.0 / distance_squared - 1.0 / 4.0;
        if discriminant < 0.0 {
            let scale = (distance_squared.sqrt() / 1.99999) as f32;
            return Self {
                radius_x: self.radius_x * scale,
                radius_y: self.radius_y * scale,
                ..self
            }
            .to_cubics();
        }
        let offset = discriminant.sqrt();
        let offset_x = offset * dx;
        let offset_y = offset * dy;
        let middle_x = (x0 + x1) / 2.0;
        let middle_y = (y0 + y1) / 2.0;
        let (center_x, center_y) = if self.is_large == self.is_clockwise {
            (middle_x - offset_y, middle_y + offset_x)
        } else {
            (middle_x + offset_y, middle_y - offset_x)
        };

        let start_angle = (y0 - center_y).atan2(x0 - center_x);
        let end_angle = (y1 - center_y).atan2(x1 - center_x);
        let mut sweep = end_angle - start_angle;
        if self.is_clockwise != (sweep >= 0.0) {
            sweep += if sweep > 0.0 { -2.0 * PI } else { 2.0 * PI };
        }

        let center_x = center_x * radius_x;
        let center_y = center_y * radius_y;
        let center = Point::new(
            (center_x * cos - center_y * sin) as f32,
            (center_x * sin + center_y * cos) as f32,
        );
        self.approximate(center, rotation as f32, start_angle as f32, sweep as f32)
    }

    fn approximate(self, center: Point, rotation: f32, start: f32, sweep: f32) -> Vec<Cubic> {
        let (radius_x, radius_y) = (self.radius_x, self.radius_y);
        let (sin, cos) = (math::sin(rotation), math::cos(rotation));
        let derivative_at = |sin_angle: f32, cos_angle: f32| {
            Point::new(
                -radius_x * cos * sin_angle - radius_y * sin * cos_angle,
                -radius_x * sin * sin_angle + radius_y * cos * cos_angle,
            )
        };

        let count = (f64::from(sweep * 4.0) / PI).abs().ceil() as usize;
        let step = sweep / count as f32;
        let mut angle = start;
        let mut position = self.start;
        let mut derivative = derivative_at(math::sin(angle), math::cos(angle));
        let mut cubics = Vec::with_capacity(count);
        for _ in 0..count {
            let next_angle = angle + step;
            let sin_angle = math::sin(next_angle);
            let cos_angle = math::cos(next_angle);
            let next_position = Point::new(
                center.x + radius_x * cos * cos_angle - radius_y * sin * sin_angle,
                center.y + radius_x * sin * cos_angle + radius_y * cos * sin_angle,
            );
            let next_derivative = derivative_at(sin_angle, cos_angle);
            let tan = math::tan((next_angle - angle) / 2.0);
            let alpha =
                math::sin(next_angle - angle) * ((4.0 + 3.0 * tan * tan).sqrt() - 1.0) / 3.0;
            cubics.push(Cubic::new(
                position,
                position + derivative * alpha,
                next_position - next_derivative * alpha,
                next_position,
            ));
            angle = next_angle;
            position = next_position;
            derivative = next_derivative;
        }
        cubics
    }
}
