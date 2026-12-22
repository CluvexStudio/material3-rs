use crate::hct::{Cam16, Hct};
use crate::math::{difference_degrees, lerp, rotation_direction, sanitize_degrees};

pub fn harmonize(design_color: u32, source_color: u32) -> u32 {
    let from = Hct::from_argb(design_color);
    let to = Hct::from_argb(source_color);
    let rotation = (difference_degrees(from.hue(), to.hue()) * 0.5).min(15.0);
    let hue = sanitize_degrees(from.hue() + rotation * rotation_direction(from.hue(), to.hue()));
    from.with_hue(hue).to_argb()
}

pub fn hct_hue(from: u32, to: u32, amount: f64) -> u32 {
    let blended = Hct::from_argb(cam16_ucs(from, to, amount));
    Hct::from_argb(from).with_hue(blended.hue()).to_argb()
}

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
