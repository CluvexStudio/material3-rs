mod cam16;
mod critical_planes;
pub(crate) mod solver;
mod viewing_conditions;

use std::fmt;

pub use cam16::Cam16;
pub use viewing_conditions::ViewingConditions;

use crate::convert::{lstar_from_argb, lstar_from_y, xyz_from_argb};

/// A color with a hue, a chroma and a tone.
///
/// Hue and chroma are those of CAM16, the tone is the lightness L\*. The difference of two tones
/// says how much the colors contrast: 40 is enough for buttons and icons, 50 for text.
///
/// # Examples
///
/// ```
/// use material3_color::Hct;
///
/// let purple = Hct::from_argb(0xff6750a4);
/// let light = purple.with_tone(90.0);
/// assert!((light.hue() - purple.hue()).abs() < 2.0);
/// assert!(light.tone() > purple.tone());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hct {
    hue: f64,
    chroma: f64,
    tone: f64,
    argb: u32,
}

impl Hct {
    /// Creates the color with this hue in degrees, chroma and tone from 0.0 to 100.0.
    ///
    /// The chroma is lower than requested if sRGB has no such colorful color with this hue and
    /// tone.
    pub fn new(hue: f64, chroma: f64, tone: f64) -> Self {
        Self::from_argb(solver::solve_to_argb(hue, chroma, tone))
    }

    /// Converts an ARGB color. The alpha component is only kept for [`to_argb`](Self::to_argb).
    pub fn from_argb(argb: u32) -> Self {
        let cam = cam16::correlates(xyz_from_argb(argb), &ViewingConditions::DEFAULT);
        Self { hue: cam.hue, chroma: cam.chroma, tone: lstar_from_argb(argb), argb }
    }

    /// Returns the hue in degrees, from 0.0 up to 360.0.
    pub const fn hue(self) -> f64 {
        self.hue
    }

    /// Returns the chroma. It begins at 0.0, and the maximum depends on the hue and the tone.
    pub const fn chroma(self) -> f64 {
        self.chroma
    }

    /// Returns the tone from 0.0 (black) to 100.0 (white).
    pub const fn tone(self) -> f64 {
        self.tone
    }

    /// Returns the color as ARGB.
    pub const fn to_argb(self) -> u32 {
        self.argb
    }

    /// Returns the color with another hue in degrees. The chroma may become lower.
    pub fn with_hue(self, hue: f64) -> Self {
        Self::new(hue, self.chroma, self.tone)
    }

    /// Returns the color with another chroma.
    pub fn with_chroma(self, chroma: f64) -> Self {
        Self::new(self.hue, chroma, self.tone)
    }

    /// Returns the color with another tone. The chroma may become lower.
    pub fn with_tone(self, tone: f64) -> Self {
        Self::new(self.hue, self.chroma, tone)
    }

    /// Returns the color that looks under `vc` like this one looks under the usual conditions.
    pub fn in_viewing_conditions(self, vc: &ViewingConditions) -> Self {
        let viewed = Cam16::from_argb(self.argb).to_xyz_in(vc);
        let recast = cam16::correlates(viewed, &ViewingConditions::DEFAULT);
        Self::new(recast.hue, recast.chroma, lstar_from_y(viewed[1]))
    }
}

impl fmt::Display for Hct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HCT({:.0}, {:.0}, {:.0})", self.hue, self.chroma, self.tone)
    }
}

pub(crate) fn max_chroma(hue: f64, tone: f64) -> f64 {
    let argb = solver::most_colorful_argb(hue, tone);
    cam16::correlates(xyz_from_argb(argb), &ViewingConditions::DEFAULT).chroma
}

pub(crate) fn is_blue(hue: f64) -> bool {
    (250.0..270.0).contains(&hue)
}

pub(crate) fn is_yellow(hue: f64) -> bool {
    (105.0..125.0).contains(&hue)
}

pub(crate) fn is_cyan(hue: f64) -> bool {
    (170.0..207.0).contains(&hue)
}
