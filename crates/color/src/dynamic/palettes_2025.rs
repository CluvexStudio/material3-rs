use super::palettes::{HueTable, by_hue, rotated_hue};
use super::{Platform, Variant};
use crate::hct::{is_blue, is_yellow};
use crate::math::clamp;
use crate::{CorePalettes, Hct, TonalPalette};

pub(super) fn core_palettes(
    source: Hct,
    variant: Variant,
    is_dark: bool,
    platform: Platform,
) -> CorePalettes {
    let (hue, chroma) = (source.hue(), source.chroma());
    let is_phone = platform == Platform::Phone;
    let phone_or_watch = |phone: f64, watch: f64| if is_phone { phone } else { watch };
    let rotated = |phone: HueTable, watch: HueTable| {
        rotated_hue(source, if is_phone { phone } else { watch })
    };
    let is_blue_on_watch = (250.0..=270.0).contains(&hue);

    let (primary, secondary, tertiary, neutral, neutral_variant) = match variant {
        Variant::Neutral => {
            let [primary, secondary] = match platform {
                Platform::Phone if is_blue(hue) => [12.0, 6.0],
                Platform::Phone => [8.0, 4.0],
                Platform::Watch if is_blue_on_watch => [16.0, 10.0],
                Platform::Watch => [12.0, 6.0],
            };
            let tertiary = rotated(
                (&[0, 38, 105, 161, 204, 278, 333], &[-32, 26, 10, -39, 24, -15, -32]),
                (&[0, 41, 61, 101, 131, 181, 250, 270], &[25, 25, 26, 25, -39, 25, 28, 25]),
            );
            let neutral = phone_or_watch(1.4, 6.0);
            (
                (hue, primary),
                (hue, secondary),
                (tertiary, phone_or_watch(20.0, 36.0)),
                (hue, neutral),
                (hue, neutral * 2.2),
            )
        }
        Variant::TonalSpot => {
            let tertiary = rotated(
                (&[0, 20, 71, 161, 333], &[-40, 48, -32, 40, -32]),
                (&[0, 40, 101, 210, 301], &[-32, 32, -32, 32, -32]),
            );
            let neutral = phone_or_watch(5.0, 10.0);
            (
                (hue, if is_phone && is_dark { 26.0 } else { 32.0 }),
                (hue, 16.0),
                (tertiary, phone_or_watch(28.0, 32.0)),
                (hue, neutral),
                (hue, neutral * 1.7),
            )
        }
        Variant::Expressive => {
            let secondary = rotated(
                (
                    &[0, 105, 140, 204, 253, 278, 300, 333],
                    &[-160, 155, -100, 96, -96, -156, -165, -160],
                ),
                (&[0, 21, 51, 121, 151, 191, 271, 321], &[204, 175, 155, 150, 204, 260, 204, 204]),
            );
            let tertiary = rotated(
                (
                    &[0, 105, 140, 204, 253, 278, 300, 333],
                    &[-165, 160, -105, 101, -101, -160, -170, -165],
                ),
                (&[0, 21, 51, 121, 151, 191, 271, 321], &[200, 200, 160, 169, 200, 220, 200, 200]),
            );
            let neutral = rotated(
                (&[0, 71, 124, 253, 278, 300], &[10, 0, 10, 0, 10, 0]),
                (&[0, 271, 321], &[0, 10, 0]),
            );
            let neutral_chroma = match platform {
                Platform::Phone if !is_dark => 18.0,
                Platform::Phone if is_yellow(neutral) => 6.0,
                Platform::Phone => 14.0,
                Platform::Watch => 12.0,
            };
            (
                (hue, phone_or_watch(if is_dark { 36.0 } else { 48.0 }, 40.0)),
                (secondary, if is_phone && is_dark { 16.0 } else { 24.0 }),
                (tertiary, 48.0),
                (neutral, neutral_chroma),
                (neutral, neutral_chroma * if is_yellow(neutral) { 1.6 } else { 2.3 }),
            )
        }
        Variant::Vibrant => {
            let rotated_slightly = rotated(
                (&[0, 38, 105, 140, 333], &[-14, 10, -14, 10, -14]),
                (&[0, 41, 61, 101, 131, 181, 251, 301], &[-14, 0, 355, 357, 0, 3, 10, 331]),
            );
            let tertiary = rotated(
                (&[0, 38, 71, 105, 140, 161, 253, 333], &[-72, 35, 24, -24, 62, 50, 62, -72]),
                (&[0, 41, 61, 101, 131, 181, 251, 301], &[-72, 55, 45, 50, 55, 50, 62, 303]),
            );
            let neutral_chroma = if is_phone || is_blue_on_watch { 28.0 } else { 20.0 };
            (
                (hue, phone_or_watch(74.0, 48.0)),
                (rotated_slightly, phone_or_watch(56.0, 36.0)),
                (tertiary, phone_or_watch(56.0, 48.0)),
                (rotated_slightly, neutral_chroma),
                (rotated_slightly, neutral_chroma * 1.29),
            )
        }
        _ => {
            let tertiary = rotated_hue(source, (&[0, 40, 101, 210, 301], &[-32, 32, -32, 32, -32]));
            let neutral = (hue, clamp(chroma * 0.333, 6.0, 20.0));
            (
                (hue, chroma),
                (hue, clamp(chroma * 0.5, 16.0, 36.0)),
                (tertiary, chroma),
                neutral,
                neutral,
            )
        }
    };
    let error_hue =
        by_hue(source, (&[0, 3, 13, 23, 33, 43, 153, 273], &[12, 22, 32, 12, 22, 32, 22, 12]));
    let error_chroma = match variant {
        Variant::Neutral => phone_or_watch(50.0, 40.0),
        Variant::TonalSpot => phone_or_watch(60.0, 48.0),
        Variant::Expressive => phone_or_watch(64.0, 48.0),
        Variant::Vibrant => phone_or_watch(80.0, 48.0),
        _ => chroma.max(40.0),
    };

    let palette = |(hue, chroma)| TonalPalette::from_hue_chroma(hue, chroma);
    CorePalettes {
        primary: palette(primary),
        secondary: palette(secondary),
        tertiary: palette(tertiary),
        neutral: palette(neutral),
        neutral_variant: palette(if is_phone { neutral_variant } else { neutral }),
        error: palette((error_hue, error_chroma)),
    }
}
