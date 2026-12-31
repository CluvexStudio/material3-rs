use std::f64::consts::PI;

use super::ViewingConditions;
use crate::convert::{argb_from_xyz, xyz_from_argb};
use crate::math::{Matrix, sanitize_degrees, sign, transform};

pub(super) const XYZ_TO_CAM16RGB: Matrix = [
    [0.401288, 0.650173, -0.051461],
    [-0.250268, 1.204414, 0.045854],
    [-0.002079, 0.048952, 0.953127],
];

const CAM16RGB_TO_XYZ: Matrix = [
    [1.8620678, -1.0112547, 0.14918678],
    [0.38752654, 0.62144744, -0.00897398],
    [-0.0158415, -0.03412294, 1.0499644],
];

/// A color as people see it, in the color appearance model CAM16.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam16 {
    /// The hue in degrees.
    pub hue: f64,
    /// The colorfulness in relation to white.
    pub chroma: f64,
    /// The lightness.
    pub j: f64,
    /// The brightness.
    pub q: f64,
    /// The colorfulness.
    pub m: f64,
    /// The saturation.
    pub s: f64,
    /// The lightness J\* in the uniform color space CAM16-UCS.
    pub jstar: f64,
    /// The coordinate a\* in CAM16-UCS.
    pub astar: f64,
    /// The coordinate b\* in CAM16-UCS.
    pub bstar: f64,
}

pub(super) struct Correlates {
    pub hue: f64,
    pub chroma: f64,
    j: f64,
    alpha: f64,
}

pub(super) fn correlates(xyz: [f64; 3], vc: &ViewingConditions) -> Correlates {
    let cone = transform(xyz, &XYZ_TO_CAM16RGB);
    let [r_a, g_a, b_a] = std::array::from_fn(|i| {
        let discounted = vc.rgb_d[i] * cone[i];
        let factor = (vc.fl * discounted.abs() / 100.0).powf(0.42);
        sign(discounted) * 400.0 * factor / (factor + 27.13)
    });
    let a = (11.0 * r_a + -12.0 * g_a + b_a) / 11.0;
    let b = (r_a + g_a - 2.0 * b_a) / 9.0;
    let u = (20.0 * r_a + 20.0 * g_a + 21.0 * b_a) / 20.0;
    let p2 = (40.0 * r_a + 20.0 * g_a + b_a) / 20.0;

    let hue = sanitize_degrees(b.atan2(a).to_degrees());
    let j = 100.0 * (p2 * vc.nbb / vc.aw).powf(vc.c * vc.z);
    let hue_prime = if hue < 20.14 { hue + 360.0 } else { hue };
    let e_hue = 0.25 * ((hue_prime.to_radians() + 2.0).cos() + 3.8);
    let p1 = 50000.0 / 13.0 * e_hue * vc.nc * vc.ncb;
    let t = p1 * a.hypot(b) / (u + 0.305);
    let alpha = vc.chroma_scale * t.powf(0.9);
    Correlates { hue, chroma: alpha * (j / 100.0).sqrt(), j, alpha }
}

impl Cam16 {
    /// Converts an ARGB color under the usual viewing conditions.
    pub fn from_argb(argb: u32) -> Self {
        Self::from_argb_in(argb, &ViewingConditions::DEFAULT)
    }

    /// Converts an ARGB color under the viewing conditions `vc`.
    pub fn from_argb_in(argb: u32, vc: &ViewingConditions) -> Self {
        Self::from_xyz_in(xyz_from_argb(argb), vc)
    }

    /// Converts an XYZ color under the viewing conditions `vc`.
    pub fn from_xyz_in(xyz: [f64; 3], vc: &ViewingConditions) -> Self {
        let Correlates { hue, chroma, j, alpha } = correlates(xyz, vc);
        Self::complete(j, chroma, hue, alpha, vc)
    }

    /// Creates a color from lightness, chroma and hue under the viewing conditions `vc`.
    pub fn from_jch_in(j: f64, chroma: f64, hue: f64, vc: &ViewingConditions) -> Self {
        Self::complete(j, chroma, hue, chroma / (j / 100.0).sqrt(), vc)
    }

    /// Creates a color from CAM16-UCS under the usual viewing conditions.
    pub fn from_ucs(jstar: f64, astar: f64, bstar: f64) -> Self {
        Self::from_ucs_in(jstar, astar, bstar, &ViewingConditions::DEFAULT)
    }

    /// Creates a color from CAM16-UCS under the viewing conditions `vc`.
    pub fn from_ucs_in(jstar: f64, astar: f64, bstar: f64, vc: &ViewingConditions) -> Self {
        let m = (astar.hypot(bstar) * 0.0228).exp_m1() / 0.0228;
        let hue = bstar.atan2(astar) * (180.0 / PI);
        let hue = if hue < 0.0 { hue + 360.0 } else { hue };
        let j = jstar / (1.0 - (jstar - 100.0) * 0.007);
        Self::from_jch_in(j, m / vc.fl_root, hue, vc)
    }

    fn complete(j: f64, chroma: f64, hue: f64, alpha: f64, vc: &ViewingConditions) -> Self {
        let m = chroma * vc.fl_root;
        let mstar = 1.0 / 0.0228 * (0.0228 * m).ln_1p();
        let hue_radians = hue.to_radians();
        Self {
            hue,
            chroma,
            j,
            q: 4.0 / vc.c * (j / 100.0).sqrt() * (vc.aw + 4.0) * vc.fl_root,
            m,
            s: 50.0 * (alpha * vc.c / (vc.aw + 4.0)).sqrt(),
            jstar: (1.0 + 100.0 * 0.007) * j / (1.0 + 0.007 * j),
            astar: mstar * hue_radians.cos(),
            bstar: mstar * hue_radians.sin(),
        }
    }

    /// Returns the color as ARGB under the usual viewing conditions.
    pub fn to_argb(self) -> u32 {
        self.to_argb_in(&ViewingConditions::DEFAULT)
    }

    /// Returns the color as ARGB under the viewing conditions `vc`.
    pub fn to_argb_in(self, vc: &ViewingConditions) -> u32 {
        argb_from_xyz(self.to_xyz_in(vc))
    }

    /// Returns the color in XYZ under the viewing conditions `vc`.
    pub fn to_xyz_in(self, vc: &ViewingConditions) -> [f64; 3] {
        let alpha = if self.chroma == 0.0 || self.j == 0.0 {
            0.0
        } else {
            self.chroma / (self.j / 100.0).sqrt()
        };
        let t = (alpha / vc.chroma_scale).powf(1.0 / 0.9);
        let hue = self.hue.to_radians();
        let e_hue = 0.25 * ((hue + 2.0).cos() + 3.8);
        let ac = vc.aw * (self.j / 100.0).powf(1.0 / vc.c / vc.z);
        let p1 = e_hue * (50000.0 / 13.0) * vc.nc * vc.ncb;
        let p2 = ac / vc.nbb;
        let adapted = adapted_cone_responses(p1, p2, t, hue.sin_cos());
        let cone = std::array::from_fn(|i| {
            let base = (27.13 * adapted[i].abs() / (400.0 - adapted[i].abs())).max(0.0);
            sign(adapted[i]) * (100.0 / vc.fl) * base.powf(1.0 / 0.42) / vc.rgb_d[i]
        });
        transform(cone, &CAM16RGB_TO_XYZ)
    }

    /// Returns how different two colors look, as ΔE in CAM16-UCS.
    pub fn distance(self, other: Self) -> f64 {
        let j = self.jstar - other.jstar;
        let a = self.astar - other.astar;
        let b = self.bstar - other.bstar;
        1.41 * (j * j + a * a + b * b).sqrt().powf(0.63)
    }
}

pub(super) fn adapted_cone_responses(p1: f64, p2: f64, t: f64, (sin, cos): (f64, f64)) -> [f64; 3] {
    let gamma = 23.0 * (p2 + 0.305) * t / (23.0 * p1 + 11.0 * t * cos + 108.0 * t * sin);
    let a = gamma * cos;
    let b = gamma * sin;
    [
        (460.0 * p2 + 451.0 * a + 288.0 * b) / 1403.0,
        (460.0 * p2 - 891.0 * a - 261.0 * b) / 1403.0,
        (460.0 * p2 - 220.0 * a - 6300.0 * b) / 1403.0,
    ]
}
