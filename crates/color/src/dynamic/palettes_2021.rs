use super::Variant;
use super::palettes::{HueTable, rotated_hue};
use crate::dislike::fix_if_disliked;
use crate::math::sanitize_degrees;
use crate::temperature::TemperatureCache;
use crate::{CorePalettes, Hct, TonalPalette};

pub(super) fn core_palettes(source: Hct, variant: Variant) -> CorePalettes {
    let (hue, chroma) = (source.hue(), source.chroma());
    let rotated = |degrees| sanitize_degrees(hue + degrees);
    let by_hue = |table: HueTable| rotated_hue(source, table);
    let palettes = match variant {
        Variant::Monochrome => [(hue, 0.0); 5],
        Variant::Neutral => [(hue, 12.0), (hue, 8.0), (hue, 16.0), (hue, 2.0), (hue, 2.0)],
        Variant::TonalSpot => {
            [(hue, 36.0), (hue, 16.0), (rotated(60.0), 24.0), (hue, 6.0), (hue, 8.0)]
        }
        Variant::Vibrant => {
            let hues = &[0, 41, 61, 101, 131, 181, 251, 301];
            let secondary = by_hue((hues, &[18, 15, 10, 12, 15, 18, 15, 12]));
            let tertiary = by_hue((hues, &[35, 30, 20, 25, 30, 35, 30, 25]));
            [(hue, 200.0), (secondary, 24.0), (tertiary, 32.0), (hue, 10.0), (hue, 12.0)]
        }
        Variant::Expressive => {
            let hues = &[0, 21, 51, 121, 151, 191, 271, 321];
            let secondary = by_hue((hues, &[45, 95, 45, 20, 45, 90, 45, 45]));
            let tertiary = by_hue((hues, &[120, 120, 20, 45, 20, 15, 20, 120]));
            let primary = rotated(240.0);
            let neutral = rotated(15.0);
            [(primary, 40.0), (secondary, 24.0), (tertiary, 32.0), (neutral, 8.0), (neutral, 12.0)]
        }
        Variant::Rainbow => {
            [(hue, 48.0), (hue, 16.0), (rotated(60.0), 24.0), (hue, 0.0), (hue, 0.0)]
        }
        Variant::FruitSalad => {
            [(rotated(-50.0), 48.0), (rotated(-50.0), 36.0), (hue, 36.0), (hue, 10.0), (hue, 16.0)]
        }
        Variant::Fidelity | Variant::Content | Variant::Cmf => {
            let secondary = (chroma - 32.0).max(chroma * 0.5);
            let neutral = chroma / 8.0;
            [(hue, chroma), (hue, secondary), (hue, chroma), (hue, neutral), (hue, neutral + 4.0)]
        }
    };
    let [primary, secondary, tertiary, neutral, neutral_variant] =
        palettes.map(|(hue, chroma)| TonalPalette::from_hue_chroma(hue, chroma));
    let tertiary = match variant {
        Variant::Fidelity => {
            TonalPalette::from_hct(fix_if_disliked(TemperatureCache::new(source).complement()))
        }
        Variant::Content => {
            let analogous = TemperatureCache::new(source).analogous_colors(3, 6);
            TonalPalette::from_hct(fix_if_disliked(analogous[2]))
        }
        _ => tertiary,
    };
    let error = TonalPalette::from_hue_chroma(25.0, 84.0);
    CorePalettes { primary, secondary, tertiary, neutral, neutral_variant, error }
}
