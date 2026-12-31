#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
#![forbid(unsafe_code)]

/// Blends colors, and moves the hue of one color towards another.
pub mod blend;
/// Contrast ratios as WCAG defines them, and tones that reach them.
pub mod contrast;
/// Conversions between ARGB, linear RGB, XYZ and L\*a\*b\*.
pub mod convert;
/// Finds dark yellow-greens, which most people dislike.
pub mod dislike;
mod dynamic;
mod extract;
/// HCT, the color space of Material Design, and CAM16, the model of color vision behind it.
pub mod hct;
mod linearized;
mod math;
mod palette;
/// Reduces the pixels of a picture to a few colors.
pub mod quantize;
/// Ranks the colors of a picture by how well they suit as the source of a scheme.
pub mod score;
/// Warm and cool colors, complements and analogous colors.
pub mod temperature;

pub use blend::harmonize;
pub use dynamic::{DynamicScheme, Platform, Role, SpecVersion, Variant};
pub use extract::extract_seed_colors;
pub use hct::Hct;
pub use palette::{CorePalettes, TonalPalette};
