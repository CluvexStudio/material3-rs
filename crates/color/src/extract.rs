use std::borrow::Cow;

use crate::convert::alpha_from_argb;
use crate::quantize::celebi;
use crate::score::{FALLBACK_COLOR, score};

/// Returns up to `max` colors of a picture that suit as the source of a scheme, the best one first.
///
/// `pixels` are ARGB colors in any order. Those that are not opaque do not count. If no color
/// suits, because the picture is gray for example, the result is
/// [`FALLBACK_COLOR`](crate::score::FALLBACK_COLOR) alone.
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
