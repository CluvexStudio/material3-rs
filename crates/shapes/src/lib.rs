#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod corner;
mod cubic;
mod detect;
mod feature;
mod generators;
mod mapping;
mod material;
mod math;
mod measure;
mod morph;
mod point;
mod polygon;
mod rounding;
mod serialize;
mod svg;

pub use cubic::Cubic;
pub use feature::{Feature, FeatureKind};
pub use generators::PillStar;
pub use material::MaterialShape;
pub use morph::Morph;
pub use point::Point;
pub use polygon::RoundedPolygon;
pub use rounding::{CornerRounding, Rounding};
pub use serialize::{ParseFeaturesError, parse_features, serialize_features};
pub use svg::{SvgPathError, parse_svg_path};
