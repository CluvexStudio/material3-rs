use crate::hct::Hct;
use crate::math::difference_degrees;

const TARGET_CHROMA: f64 = 48.0;
const WEIGHT_PROPORTION: f64 = 0.7;
const WEIGHT_CHROMA_ABOVE: f64 = 0.3;
const WEIGHT_CHROMA_BELOW: f64 = 0.1;
const CUTOFF_CHROMA: f64 = 5.0;
const CUTOFF_EXCITED_PROPORTION: f64 = 0.01;

/// Google Blue, for pictures without any color that suits as a source.
pub const FALLBACK_COLOR: u32 = 0xff4285f4;

/// Returns up to `max` of the colors, the best one first. Their hues differ as much as possible.
///
/// `populations` has ARGB colors with their number of pixels. Common and colorful ones are better.
/// With `filter`, colors that are nearly gray or rare are left out. If nothing remains, the result
/// is `fallback` alone.
pub fn score(populations: &[(u32, u32)], max: usize, fallback: u32, filter: bool) -> Vec<u32> {
    if max == 0 {
        return Vec::new();
    }
    let colors: Vec<Hct> = populations.iter().map(|&(argb, _)| Hct::from_argb(argb)).collect();
    let mut population_by_hue = [0.0; 360];
    let mut total = 0.0;
    for (color, &(_, population)) in colors.iter().zip(populations) {
        population_by_hue[color.hue() as usize % 360] += f64::from(population);
        total += f64::from(population);
    }
    let mut excited_proportions = [0.0; 360];
    for (hue, population) in population_by_hue.into_iter().enumerate() {
        let proportion = population / total;
        for neighbor in hue + 360 - 14..hue + 360 + 16 {
            excited_proportions[neighbor % 360] += proportion;
        }
    }

    let mut scored: Vec<(Hct, f64)> = Vec::with_capacity(colors.len());
    for color in colors {
        let proportion = excited_proportions[color.hue().round() as usize % 360];
        if filter && (color.chroma() < CUTOFF_CHROMA || proportion <= CUTOFF_EXCITED_PROPORTION) {
            continue;
        }
        let chroma_weight =
            if color.chroma() < TARGET_CHROMA { WEIGHT_CHROMA_BELOW } else { WEIGHT_CHROMA_ABOVE };
        let score = proportion * 100.0 * WEIGHT_PROPORTION
            + (color.chroma() - TARGET_CHROMA) * chroma_weight;
        scored.push((color, score));
    }
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut chosen: Vec<Hct> = Vec::new();
    for min_difference in (15..=90).rev().map(f64::from) {
        chosen.clear();
        for (color, _) in &scored {
            if chosen.len() >= max {
                break;
            }
            if chosen
                .iter()
                .all(|other| difference_degrees(color.hue(), other.hue()) >= min_difference)
            {
                chosen.push(*color);
            }
        }
        if chosen.len() >= max {
            break;
        }
    }
    if chosen.is_empty() {
        return vec![fallback];
    }
    chosen.into_iter().map(Hct::to_argb).collect()
}
