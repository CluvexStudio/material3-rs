mod cam16;
mod critical_planes;
pub(crate) mod solver;
mod viewing_conditions;

use std::fmt;

pub use cam16::Cam16;
pub use viewing_conditions::ViewingConditions;

use crate::convert::{lstar_from_argb, lstar_from_y, xyz_from_argb};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hct {
    hue: f64,
    chroma: f64,
    tone: f64,
    argb: u32,
}

impl Hct {
    pub fn new(hue: f64, chroma: f64, tone: f64) -> Self {
        Self::from_argb(solver::solve_to_argb(hue, chroma, tone))
    }

    pub fn from_argb(argb: u32) -> Self {
        let cam = cam16::correlates(xyz_from_argb(argb), &ViewingConditions::DEFAULT);
        Self { hue: cam.hue, chroma: cam.chroma, tone: lstar_from_argb(argb), argb }
    }

    pub const fn hue(self) -> f64 {
        self.hue
    }

    pub const fn chroma(self) -> f64 {
        self.chroma
    }

    pub const fn tone(self) -> f64 {
        self.tone
    }

    pub const fn to_argb(self) -> u32 {
        self.argb
    }

    pub fn with_hue(self, hue: f64) -> Self {
        Self::new(hue, self.chroma, self.tone)
    }

    pub fn with_chroma(self, chroma: f64) -> Self {
        Self::new(self.hue, chroma, self.tone)
    }

    pub fn with_tone(self, tone: f64) -> Self {
        Self::new(self.hue, self.chroma, tone)
    }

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
