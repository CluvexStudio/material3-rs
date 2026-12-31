use std::f64::consts::PI;

use super::cam16::XYZ_TO_CAM16RGB;
use crate::convert::{WHITE_POINT_D65, y_from_lstar};
use crate::math::{Vec3, lerp, transform};

/// The surroundings in which a color is seen, as factors of CAM16.
///
/// Use [`new`](Self::new) to compute the factors from the light in a room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewingConditions {
    /// The luminance of the background in relation to white.
    pub n: f64,
    /// The achromatic response to white.
    pub aw: f64,
    /// The influence of the background on the brightness.
    pub nbb: f64,
    /// The influence of the background on the colorfulness.
    pub ncb: f64,
    /// The influence of the surroundings on the lightness.
    pub c: f64,
    /// The influence of the surroundings on the colorfulness.
    pub nc: f64,
    /// The adaptation of each kind of cones in the eye to white.
    pub rgb_d: [f64; 3],
    /// The adaptation to the luminance.
    pub fl: f64,
    /// The fourth root of [`fl`](Self::fl).
    pub fl_root: f64,
    /// The exponent for the lightness that follows from the background.
    pub z: f64,
    pub(crate) chroma_scale: f64,
}

impl ViewingConditions {
    /// A screen in an averagely lit room, as sRGB assumes it.
    pub const DEFAULT: Self = Self {
        n: 0.18418651851244416,
        aw: 29.980997194447333,
        nbb: 1.0169191804458755,
        ncb: 1.0169191804458755,
        c: 0.69,
        nc: 1.0,
        rgb_d: [1.02117770275752, 0.9863077294280124, 0.9339605082802299],
        fl: 0.3884814537800353,
        fl_root: 0.7894826179304937,
        z: 1.909169568483652,
        chroma_scale: 0.8834525670408592,
    };

    /// Computes the factors.
    ///
    /// - `white_point`: the color of white in XYZ, such as [`WHITE_POINT_D65`].
    /// - `adapting_luminance`: how bright the room is, as the light in lux multiplied by 0.0586.
    /// - `background_lstar`: the lightness L\* of the area around the color.
    /// - `surround`: 0.0 for a dark room, 1.0 for a dim one, 2.0 for the usual light.
    /// - `discounting_illuminant`: whether the eye fully compensates for the color of the light.
    pub fn new(
        white_point: [f64; 3],
        adapting_luminance: f64,
        background_lstar: f64,
        surround: f64,
        discounting_illuminant: bool,
    ) -> Self {
        let background_lstar = background_lstar.max(0.1);
        let rgb_w = transform(white_point, &XYZ_TO_CAM16RGB);
        let f = 0.8 + surround / 10.0;
        let c = if f >= 0.9 {
            lerp(0.59, 0.69, (f - 0.9) * 10.0)
        } else {
            lerp(0.525, 0.59, (f - 0.8) * 10.0)
        };
        let d = if discounting_illuminant {
            1.0
        } else {
            f * (1.0 - 1.0 / 3.6 * ((-adapting_luminance - 42.0) / 92.0).exp())
        };
        let d = d.clamp(0.0, 1.0);
        let rgb_d = rgb_w.map(|white| d * (100.0 / white) + 1.0 - d);
        let k = 1.0 / (5.0 * adapting_luminance + 1.0);
        let k4 = k * k * k * k;
        let k4f = 1.0 - k4;
        let fl = k4 * adapting_luminance + 0.1 * k4f * k4f * (5.0 * adapting_luminance).cbrt();
        let n = y_from_lstar(background_lstar) / white_point[1];
        let nbb = 0.725 / n.powf(0.2);
        let rgb_a: Vec3 = std::array::from_fn(|i| {
            let factor = (fl * rgb_d[i] * rgb_w[i] / 100.0).powf(0.42);
            400.0 * factor / (factor + 27.13)
        });
        Self {
            n,
            aw: (2.0 * rgb_a[0] + rgb_a[1] + 0.05 * rgb_a[2]) * nbb,
            nbb,
            ncb: nbb,
            c,
            nc: f,
            rgb_d,
            fl,
            fl_root: fl.powf(0.25),
            z: 1.48 + n.sqrt(),
            chroma_scale: (1.64 - 0.29_f64.powf(n)).powf(0.73),
        }
    }

    /// Returns the usual conditions with the lightness `lstar` around the color.
    pub fn with_background_lstar(lstar: f64) -> Self {
        Self::new(WHITE_POINT_D65, 200.0 / PI * y_from_lstar(50.0) / 100.0, lstar, 2.0, false)
    }
}

impl Default for ViewingConditions {
    fn default() -> Self {
        Self::DEFAULT
    }
}
