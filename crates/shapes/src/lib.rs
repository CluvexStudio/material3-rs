#![forbid(unsafe_code)]

mod corner;
mod cubic;
mod feature;
mod generators;
mod math;
mod point;
mod polygon;
mod rounding;

pub use cubic::Cubic;
pub use feature::{Feature, FeatureKind};
pub use generators::PillStar;
pub use point::Point;
pub use polygon::RoundedPolygon;
pub use rounding::{CornerRounding, Rounding};
