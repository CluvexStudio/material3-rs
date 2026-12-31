use crate::hct::solver::solve_to_argb;
use crate::hct::{Hct, is_yellow, max_chroma};

/// The colors with one hue and one chroma in all tones.
///
/// # Examples
///
/// ```
/// use material3_color::TonalPalette;
///
/// let blue = TonalPalette::from_argb(0xff4285f4);
/// let (text, container) = (blue.tone(30.0), blue.tone(90.0));
/// # assert_ne!(text, container);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TonalPalette {
    hue: f64,
    chroma: f64,
    origin: Option<Hct>,
}

impl TonalPalette {
    /// Creates a palette from a hue in degrees and a chroma.
    pub const fn from_hue_chroma(hue: f64, chroma: f64) -> Self {
        Self { hue, chroma, origin: None }
    }

    /// Creates a palette with the hue and chroma of `hct`, which becomes its key color.
    pub const fn from_hct(hct: Hct) -> Self {
        Self { hue: hct.hue(), chroma: hct.chroma(), origin: Some(hct) }
    }

    /// Creates a palette with the hue and chroma of an ARGB color, which becomes its key color.
    pub fn from_argb(argb: u32) -> Self {
        Self::from_hct(Hct::from_argb(argb))
    }

    /// Returns the hue in degrees.
    pub const fn hue(&self) -> f64 {
        self.hue
    }

    /// Returns the chroma.
    pub const fn chroma(&self) -> f64 {
        self.chroma
    }

    /// Returns the ARGB color with the given tone, from 0.0 (black) to 100.0 (white).
    ///
    /// The chroma is lower where sRGB has no such colorful color.
    pub fn tone(&self, tone: f64) -> u32 {
        if tone == 99.0 && is_yellow(self.hue) {
            return average_argb(self.tone(98.0), self.tone(100.0));
        }
        solve_to_argb(self.hue, self.chroma, tone)
    }

    /// Returns the color with the given tone, from 0.0 to 100.0.
    pub fn hct(&self, tone: f64) -> Hct {
        Hct::from_argb(self.tone(tone))
    }

    /// Returns the color that the palette was created from.
    ///
    /// For a palette from hue and chroma, it is the one that has this chroma and the tone closest
    /// to 50.
    pub fn key_color(&self) -> Hct {
        self.origin.unwrap_or_else(|| Hct::new(self.hue, self.chroma, f64::from(self.key_tone())))
    }

    fn key_tone(&self) -> u8 {
        const PIVOT: u8 = 50;
        const EPSILON: f64 = 0.01;

        let max_chroma = |tone: u8| max_chroma(self.hue, f64::from(tone));
        if max_chroma(PIVOT) >= self.chroma + 1.0 {
            return PIVOT;
        }
        let (mut lower, mut upper) = (0, 100);
        while lower < upper {
            let mid = (lower + upper) / 2;
            let mid_chroma = max_chroma(mid);
            if mid_chroma >= self.chroma - EPSILON {
                if PIVOT.abs_diff(lower) < PIVOT.abs_diff(upper) {
                    upper = mid;
                } else if lower == mid {
                    break;
                } else {
                    lower = mid;
                }
            } else if mid_chroma < max_chroma(mid + 1) {
                lower = mid + 1;
            } else {
                upper = mid;
            }
        }
        lower
    }
}

fn average_argb(a: u32, b: u32) -> u32 {
    let (a, b) = (a.to_be_bytes(), b.to_be_bytes());
    u32::from_be_bytes(std::array::from_fn(|i| {
        (u16::from(a[i]) + u16::from(b[i])).div_ceil(2) as u8
    }))
}

/// The palettes that the colors of a [`DynamicScheme`](crate::DynamicScheme) are taken from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorePalettes {
    /// The palette of the primary colors.
    pub primary: TonalPalette,
    /// The palette of the secondary colors.
    pub secondary: TonalPalette,
    /// The palette of the tertiary colors.
    pub tertiary: TonalPalette,
    /// The palette of surfaces and of the text on them.
    pub neutral: TonalPalette,
    /// The palette of outlines and of text with less emphasis.
    pub neutral_variant: TonalPalette,
    /// The palette of the error colors.
    pub error: TonalPalette,
}
