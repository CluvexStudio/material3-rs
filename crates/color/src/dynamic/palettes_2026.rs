use crate::{CorePalettes, Hct, TonalPalette};

pub(super) fn core_palettes([source, second_source]: [Hct; 2]) -> CorePalettes {
    let (hue, chroma) = (source.hue(), source.chroma());
    let tertiary = if source == second_source {
        TonalPalette::from_hue_chroma(hue, chroma * 0.75)
    } else {
        TonalPalette::from_hue_chroma(second_source.hue(), second_source.chroma())
    };
    let neutral = TonalPalette::from_hue_chroma(hue, chroma * 0.2);
    CorePalettes {
        primary: TonalPalette::from_hue_chroma(hue, chroma),
        secondary: TonalPalette::from_hue_chroma(hue, chroma * 0.5),
        tertiary,
        neutral,
        neutral_variant: neutral,
        error: TonalPalette::from_hue_chroma(error_hue(hue, tertiary.hue()), chroma.max(50.0)),
    }
}

fn error_hue(primary: f64, tertiary: f64) -> f64 {
    let is_within = |above: f64, to: f64| above < tertiary && tertiary <= to;
    let pick = |condition, then, otherwise| if condition { then } else { otherwise };
    if primary <= 8.0 {
        pick(tertiary <= 24.0, 28.0, pick(tertiary <= 32.0, 16.0, 20.0))
    } else if primary <= 16.0 {
        pick(tertiary <= 24.0, 32.0, pick(tertiary <= 32.0, 20.0, 24.0))
    } else if primary <= 20.0 {
        pick(tertiary <= 28.0, 32.0, pick(tertiary <= 32.0, 24.0, 28.0))
    } else if primary <= 28.0 {
        pick(tertiary <= 24.0, 32.0, 16.0)
    } else if primary <= 32.0 {
        pick(tertiary <= 20.0, 24.0, pick(tertiary <= 28.0, 16.0, 20.0))
    } else if primary <= 40.0 {
        pick(is_within(20.0, 28.0), 16.0, 24.0)
    } else if primary <= 152.0 {
        pick(is_within(24.0, 36.0), 20.0, 32.0)
    } else if primary <= 272.0 {
        pick(is_within(20.0, 28.0), 16.0, 24.0)
    } else {
        pick(is_within(12.0, 28.0), 32.0, 16.0)
    }
}
