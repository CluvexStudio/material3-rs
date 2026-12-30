#![doc = include_str!("../README.md")]

use std::borrow::Cow;
use std::hash::{Hash, Hasher};

mod drawings;
#[rustfmt::skip]
pub mod outlined;
#[rustfmt::skip]
mod rounded;
#[rustfmt::skip]
pub mod sharp;

pub use drawings::Pen;
pub use rounded::*;

use drawings::SvgPen;

#[derive(Clone, Copy, Debug)]
pub struct IconData {
    shape: Shape,
    view_box: [f32; 4],
    is_mirrored: bool,
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Path(&'static str),
    Symbol { drawings: &'static str, weight: f32, fill: f32 },
}

impl IconData {
    pub const fn new(path: &'static str, width: f32, height: f32) -> Self {
        Self { shape: Shape::Path(path), view_box: [0.0, 0.0, width, height], is_mirrored: false }
    }

    const fn symbol(drawings: &'static str) -> Self {
        let shape = Shape::Symbol { drawings, weight: 400.0, fill: 0.0 };
        Self { shape, view_box: [0.0, -960.0, 960.0, 960.0], is_mirrored: false }
    }

    pub const fn mirrored(mut self) -> Self {
        self.is_mirrored = true;
        self
    }

    pub const fn weight(mut self, value: f32) -> Self {
        if let Shape::Symbol { weight, .. } = &mut self.shape {
            *weight = value.max(100.0).min(700.0);
        }
        self
    }

    pub const fn fill(mut self, value: f32) -> Self {
        if let Shape::Symbol { fill, .. } = &mut self.shape {
            *fill = value.max(0.0).min(1.0);
        }
        self
    }

    pub const fn filled(self) -> Self {
        self.fill(1.0)
    }

    pub const fn view_box(&self) -> [f32; 4] {
        self.view_box
    }

    pub const fn is_mirrored(&self) -> bool {
        self.is_mirrored
    }

    pub fn path(&self) -> Cow<'static, str> {
        if let Shape::Path(path) = self.shape {
            return path.into();
        }
        let mut pen = SvgPen::default();
        self.trace(&mut pen);
        pen.0.into()
    }

    pub fn trace(&self, pen: &mut impl Pen) -> bool {
        let Shape::Symbol { drawings, weight, fill } = self.shape else { return false };
        drawings::trace(drawings, weight, fill, pen);
        true
    }
}

impl IconData {
    fn key(&self) -> (&str, [u32; 2], [u32; 4], bool) {
        let (shape, look) = match self.shape {
            Shape::Path(path) => (path, [0.0; 2]),
            Shape::Symbol { drawings, weight, fill } => (drawings, [weight, fill]),
        };
        (shape, look.map(f32::to_bits), self.view_box.map(f32::to_bits), self.is_mirrored)
    }
}

impl PartialEq for IconData {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for IconData {}

impl Hash for IconData {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let (shape, look, ..) = self.key();
        let end = &shape.as_bytes()[shape.len().saturating_sub(16)..];
        (shape.len(), end, look).hash(state);
    }
}
