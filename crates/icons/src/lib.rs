#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use std::borrow::Cow;
use std::hash::{Hash, Hasher};

mod drawings;
/// The icons in the style Outlined.
#[rustfmt::skip]
pub mod outlined;
#[rustfmt::skip]
mod rounded;
/// The icons in the style Sharp, with straight corners.
#[rustfmt::skip]
pub mod sharp;

pub use drawings::Pen;
pub use rounded::*;

use drawings::SvgPen;

/// An icon: a Material Symbol or an outline of your own.
///
/// The constants of this crate are symbols in the style Rounded. [`outlined`] and [`sharp`] have
/// the others.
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
    /// Creates an icon from the path data of an SVG picture whose view box is `0 0 width height`.
    ///
    /// [`weight`](Self::weight) and [`fill`](Self::fill) do not change such an icon.
    pub const fn new(path: &'static str, width: f32, height: f32) -> Self {
        Self { shape: Shape::Path(path), view_box: [0.0, 0.0, width, height], is_mirrored: false }
    }

    const fn symbol(drawings: &'static str) -> Self {
        let shape = Shape::Symbol { drawings, weight: 400.0, fill: 0.0 };
        Self { shape, view_box: [0.0, -960.0, 960.0, 960.0], is_mirrored: false }
    }

    /// Makes the icon point to the other side in right-to-left layouts.
    pub const fn mirrored(mut self) -> Self {
        self.is_mirrored = true;
        self
    }

    /// Sets the thickness of the lines from 100.0 to 700.0. The default is 400.0.
    pub const fn weight(mut self, value: f32) -> Self {
        if let Shape::Symbol { weight, .. } = &mut self.shape {
            *weight = value.max(100.0).min(700.0);
        }
        self
    }

    /// Sets how far the icon is filled, from 0.0 to 1.0. The default is 0.0.
    pub const fn fill(mut self, value: f32) -> Self {
        if let Shape::Symbol { fill, .. } = &mut self.shape {
            *fill = value.max(0.0).min(1.0);
        }
        self
    }

    /// Fills the icon completely.
    pub const fn filled(self) -> Self {
        self.fill(1.0)
    }

    /// Returns the area that the icon is drawn in: left, top, width and height.
    pub const fn view_box(&self) -> [f32; 4] {
        self.view_box
    }

    /// Returns whether the icon points to the other side in right-to-left layouts.
    pub const fn is_mirrored(&self) -> bool {
        self.is_mirrored
    }

    /// Returns the outline as the path data of an SVG picture.
    pub fn path(&self) -> Cow<'static, str> {
        if let Shape::Path(path) = self.shape {
            return path.into();
        }
        let mut pen = SvgPen::default();
        self.trace(&mut pen);
        pen.0.into()
    }

    /// Draws the outline of a symbol with `pen`.
    ///
    /// Returns `false` without drawing anything if the icon comes from [`new`](Self::new).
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
