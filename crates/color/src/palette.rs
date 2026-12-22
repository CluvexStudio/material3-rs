use crate::hct::solver::solve_to_argb;
use crate::hct::{Hct, is_yellow, max_chroma};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TonalPalette {
    hue: f64,
    chroma: f64,
    origin: Option<Hct>,
}

impl TonalPalette {
    pub const fn from_hue_chroma(hue: f64, chroma: f64) -> Self {
        Self { hue, chroma, origin: None }
    }

    pub const fn from_hct(hct: Hct) -> Self {
        Self { hue: hct.hue(), chroma: hct.chroma(), origin: Some(hct) }
    }

    pub fn from_argb(argb: u32) -> Self {
        Self::from_hct(Hct::from_argb(argb))
    }

    pub const fn hue(&self) -> f64 {
        self.hue
    }

    pub const fn chroma(&self) -> f64 {
        self.chroma
    }

    pub fn tone(&self, tone: f64) -> u32 {
        if tone == 99.0 && is_yellow(self.hue) {
            return average_argb(self.tone(98.0), self.tone(100.0));
        }
        solve_to_argb(self.hue, self.chroma, tone)
    }

    pub fn hct(&self, tone: f64) -> Hct {
        Hct::from_argb(self.tone(tone))
    }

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorePalettes {
    pub primary: TonalPalette,
    pub secondary: TonalPalette,
    pub tertiary: TonalPalette,
    pub neutral: TonalPalette,
    pub neutral_variant: TonalPalette,
    pub error: TonalPalette,
}
