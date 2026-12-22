use std::borrow::Cow;

use crate::convert::alpha_from_argb;
use crate::quantize::celebi;
use crate::score::{FALLBACK_COLOR, score};

pub fn extract_seed_colors(pixels: &[u32], max: usize) -> Vec<u32> {
    const CLUSTERS: usize = 128;
    let is_opaque = |&argb: &u32| alpha_from_argb(argb) == 255;
    let opaque = if pixels.iter().all(is_opaque) {
        Cow::Borrowed(pixels)
    } else {
        Cow::Owned(pixels.iter().copied().filter(is_opaque).collect())
    };
    score(&celebi(&opaque, CLUSTERS), max, FALLBACK_COLOR, true)
}
