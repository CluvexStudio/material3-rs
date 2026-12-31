use crate::convert::{lstar_from_argb, lstar_from_y, y_from_lstar};

const RATIO_EPSILON: f64 = 0.04;

const TONE_TOLERANCE: f64 = 0.4;

/// Returns the contrast ratio of two ARGB colors, from 1.0 to 21.0.
pub fn ratio_of_colors(a: u32, b: u32) -> f64 {
    ratio_of_tones(lstar_from_argb(a), lstar_from_argb(b))
}

/// Returns the contrast ratio of two tones, from 1.0 to 21.0.
pub fn ratio_of_tones(a: f64, b: f64) -> f64 {
    ratio_of_ys(y_from_lstar(a), y_from_lstar(b))
}

fn ratio_of_ys(a: f64, b: f64) -> f64 {
    let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
    (lighter + 5.0) / (darker + 5.0)
}

/// Returns the closest tone above `tone` that contrasts with it by `ratio`.
///
/// Returns `None` if no tone does, or if `tone` is not between 0.0 and 100.0.
pub fn lighter(tone: f64, ratio: f64) -> Option<f64> {
    if !(0.0..=100.0).contains(&tone) {
        return None;
    }
    let dark_y = y_from_lstar(tone);
    let light_y = ratio * (dark_y + 5.0) - 5.0;
    let light_tone = reachable_tone(light_y, dark_y, ratio)? + TONE_TOLERANCE;
    (0.0..=100.0).contains(&light_tone).then_some(light_tone)
}

/// Returns the closest tone below `tone` that contrasts with it by `ratio`.
///
/// Returns `None` if no tone does, or if `tone` is not between 0.0 and 100.0.
pub fn darker(tone: f64, ratio: f64) -> Option<f64> {
    if !(0.0..=100.0).contains(&tone) {
        return None;
    }
    let light_y = y_from_lstar(tone);
    let dark_y = (light_y + 5.0) / ratio - 5.0;
    let dark_tone = reachable_tone(dark_y, light_y, ratio)? - TONE_TOLERANCE;
    (0.0..=100.0).contains(&dark_tone).then_some(dark_tone)
}

fn reachable_tone(y: f64, other_y: f64, ratio: f64) -> Option<f64> {
    let reaches_ratio = ratio_of_ys(y, other_y) >= ratio - RATIO_EPSILON;
    ((0.0..=100.0).contains(&y) && reaches_ratio).then(|| lstar_from_y(y))
}

/// Returns the tone for text on a background with the tone `background`.
///
/// If both a lighter and a darker tone reach `ratio`, the one that is easier to read wins. If
/// neither does, it is the one with more contrast.
pub fn foreground_tone(background: f64, ratio: f64) -> f64 {
    let lighter_tone = lighter(background, ratio).unwrap_or(100.0);
    let darker_tone = darker(background, ratio).unwrap_or(0.0);
    let lighter_ratio = ratio_of_tones(lighter_tone, background);
    let darker_ratio = ratio_of_tones(darker_tone, background);
    let use_lighter = if prefers_light_foreground(background) {
        let negligible_difference = (lighter_ratio - darker_ratio).abs() < 0.1
            && lighter_ratio < ratio
            && darker_ratio < ratio;
        lighter_ratio >= ratio || lighter_ratio >= darker_ratio || negligible_difference
    } else {
        !(darker_ratio >= ratio || darker_ratio >= lighter_ratio)
    };
    if use_lighter { lighter_tone } else { darker_tone }
}

/// Returns whether light text is easier to read on this tone than dark text. This is so below 60.
pub fn prefers_light_foreground(tone: f64) -> bool {
    tone.round() < 60.0
}

/// Returns whether light text on this tone reaches a contrast ratio of 4.5. This is so up to 49.
pub fn allows_light_foreground(tone: f64) -> bool {
    tone.round() <= 49.0
}

/// Returns 49.0 for tones from 50 to 59, so that light text is readable on them, and other tones
/// unchanged.
pub fn enable_light_foreground(tone: f64) -> f64 {
    if prefers_light_foreground(tone) && !allows_light_foreground(tone) { 49.0 } else { tone }
}
