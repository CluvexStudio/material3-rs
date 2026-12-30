#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub mod blend;
pub mod contrast;
pub mod convert;
pub mod dislike;
mod dynamic;
mod extract;
pub mod hct;
mod linearized;
mod math;
mod palette;
pub mod quantize;
pub mod score;
pub mod temperature;

pub use blend::harmonize;
pub use dynamic::{DynamicScheme, Platform, Role, SpecVersion, Variant};
pub use extract::extract_seed_colors;
pub use hct::Hct;
pub use palette::{CorePalettes, TonalPalette};
