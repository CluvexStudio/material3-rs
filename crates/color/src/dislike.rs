use crate::hct::Hct;

/// Returns whether the color is a dark yellow-green.
pub fn is_disliked(hct: Hct) -> bool {
    let hue_passes = (90.0..=111.0).contains(&hct.hue().round_ties_even());
    let chroma_passes = hct.chroma().round_ties_even() > 16.0;
    let tone_passes = hct.tone().round_ties_even() < 65.0;
    hue_passes && chroma_passes && tone_passes
}

/// Returns a dark yellow-green with the lighter tone 70, and other colors unchanged.
pub fn fix_if_disliked(hct: Hct) -> Hct {
    if is_disliked(hct) { hct.with_tone(70.0) } else { hct }
}
