#![doc = include_str!("../README.md")]

mod atlas;
mod color;
pub mod cpu;
#[cfg(all(unix, not(target_vendor = "apple")))]
mod damage;
mod emoji;
#[cfg(feature = "formats")]
mod formats;
mod geom;
#[cfg(all(unix, not(target_vendor = "apple")))]
pub mod gl;
#[cfg(any(not(unix), target_vendor = "apple", feature = "wgpu"))]
pub mod gpu;
mod image;
mod mask;
mod path;
mod ramps;
mod raster;
mod scene;
mod svg;

pub use color::Color;
#[cfg(feature = "formats")]
pub use formats::ImageError;
pub use geom::{Affine, Point, Radii, Rect, Size};
pub use image::Image;
pub use linebender_resource_handle::{Blob, FontData};
pub use path::{Cap, Join, Path, PathBuilder, PathMeasure, Stroke, SvgError, Verb};
pub use scene::{Brush, GlyphRun, Recording, Scene, Stops};
