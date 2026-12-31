use crate::hct::{Cam16, Hct};
use crate::math::{difference_degrees, lerp, rotation_direction, sanitize_degrees};

/// Moves the hue of `design_color` halfway towards `source_color`, but by 15 degrees at most.
///
/// Chroma and tone stay. Both colors and the result are ARGB. This makes a color with a fixed
/// meaning, such as a warning, fit into a scheme.
pub fn harmonize(design_color: u32, source_color: u32) -> u32 {
    let from = Hct::from_argb(design_color);
    let to = Hct::from_argb(source_color);
    let rotation = (difference_degrees(from.hue(), to.hue()) * 0.5).min(15.0);
    let hue = sanitize_degrees(from.hue() + rotation * rotation_direction(from.hue(), to.hue()));
    from.with_hue(hue).to_argb()
}

/// Returns `from` with a hue between those of both colors. Chroma and tone stay.
///
/// An `amount` of 0.0 gives the hue of `from`, 1.0 that of `to`.
pub fn hct_hue(from: u32, to: u32, amount: f64) -> u32 {
    let blended = Hct::from_argb(cam16_ucs(from, to, amount));
    Hct::from_argb(from).with_hue(blended.hue()).to_argb()
}

/// Returns a color between both, in the CAM16-UCS color space. Hue, chroma and tone change.
///
/// An `amount` of 0.0 gives `from`, 1.0 gives `to`.
pub fn cam16_ucs(from: u32, to: u32, amount: f64) -> u32 {
    let from = Cam16::from_argb(from);
    let to = Cam16::from_argb(to);
    Cam16::from_ucs(
        lerp(from.jstar, to.jstar, amount),
        lerp(from.astar, to.astar, amount),
        lerp(from.bstar, to.bstar, amount),
    )
    .to_argb()
}
