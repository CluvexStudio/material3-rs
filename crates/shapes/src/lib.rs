#![forbid(unsafe_code)]

mod corner;
mod cubic;
mod detect;
mod feature;
mod generators;
mod mapping;
mod math;
mod measure;
mod morph;
mod point;
mod polygon;
mod rounding;

pub use cubic::Cubic;
pub use feature::{Feature, FeatureKind};
pub use generators::PillStar;
pub use morph::Morph;
pub use point::Point;
pub use polygon::RoundedPolygon;
pub use rounding::{CornerRounding, Rounding};
