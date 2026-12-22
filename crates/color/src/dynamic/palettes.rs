use super::{Platform, SpecVersion, Variant, palettes_2021, palettes_2025, palettes_2026};
use crate::math::sanitize_degrees;
use crate::{CorePalettes, Hct, TonalPalette};

pub(super) fn core_palettes(
    sources: [Hct; 2],
    variant: Variant,
    is_dark: bool,
    platform: Platform,
    spec: SpecVersion,
) -> CorePalettes {
    let [source, second_source] = sources;
    let mut palettes = match spec {
        SpecVersion::Spec2021 => palettes_2021::core_palettes(source, variant),
        SpecVersion::Spec2025 => palettes_2025::core_palettes(source, variant, is_dark, platform),
        SpecVersion::Spec2026 => palettes_2026::core_palettes(sources),
    };
    if variant == Variant::Content && platform == Platform::Watch && source != second_source {
        palettes.tertiary =
            TonalPalette::from_hue_chroma(second_source.hue(), second_source.chroma());
    }
    palettes
}

pub(super) type HueTable<'a> = (&'a [u16], &'a [i16]);

pub(super) fn by_hue(source: Hct, (starts, values): HueTable) -> f64 {
    let mut ranges = starts.iter().zip(values).rev();
    let range = ranges.find(|(start, _)| source.hue() >= f64::from(**start));
    range.map_or(0.0, |(_, value)| f64::from(*value))
}

pub(super) fn rotated_hue(source: Hct, table: HueTable) -> f64 {
    sanitize_degrees(source.hue() + sanitize_degrees(by_hue(source, table)))
}
