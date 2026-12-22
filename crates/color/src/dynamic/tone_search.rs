use std::cell::OnceCell;

use crate::Hct;
use crate::hct::max_chroma;

const CHROMA_TOLERANCE: f64 = 0.4;

const MAX_ROUNDING: f64 = 3.0;

#[derive(Default)]
pub(super) struct ToneSearches {
    pub highest: OnceCell<f64>,
    pub lowest: OnceCell<f64>,
    pub main: OnceCell<f64>,
    pub dim: OnceCell<f64>,
    pub container: OnceCell<f64>,
}

fn displayed_chroma(hue: f64, chroma: f64, tone: f64) -> f64 {
    Hct::new(hue, chroma, tone).chroma()
}

pub(super) fn highest_tone(hue: f64, chroma: f64) -> f64 {
    first_tone(hue, chroma, Tones::new(100.0, 0.0))
}

pub(super) fn lowest_tone(hue: f64, chroma: f64) -> f64 {
    first_tone(hue, chroma, Tones::new(0.0, 100.0))
}

fn first_tone(hue: f64, chroma: f64, tones: Tones) -> f64 {
    let displayed = |index| displayed_chroma(hue, chroma, tones.at(index));
    let first = tones.first_colorful(hue, chroma);
    let mut best = (first, displayed(first));
    for index in first + 1..=tones.last {
        if best.1 >= chroma {
            break;
        }
        let displayed = displayed(index);
        if displayed > best.1 {
            best = (index, displayed);
        } else if best.1 < chroma - MAX_ROUNDING && displayed < best.1 - MAX_ROUNDING {
            break;
        }
    }
    tones.at(best.0)
}

pub(super) fn first_close_tone(hue: f64, chroma: f64, start: f64, end: f64) -> f64 {
    let tones = Tones::new(start, end);
    let displayed = |index| displayed_chroma(hue, chroma, tones.at(index));
    let mut first = tones.first_colorful(hue, chroma);
    let mut closest = (first, displayed(first));
    if closest.1 >= chroma + CHROMA_TOLERANCE {
        first = 0;
        closest = (first, displayed(first));
    }
    for index in first + 1..=tones.last {
        if closest.1 >= chroma || chroma - closest.1 < CHROMA_TOLERANCE {
            break;
        }
        let displayed = displayed(index);
        if (displayed - chroma).abs() < (closest.1 - chroma).abs() {
            closest = (index, displayed);
        }
    }
    tones.at(closest.0)
}

pub(super) fn first_close_or_past_peak_tone(hue: f64, chroma: f64, start: f64, end: f64) -> f64 {
    let tones = Tones::new(start, end);
    let mut closest = displayed_chroma(hue, chroma, start);
    let mut peak = closest;
    let mut index = 0;
    while closest < chroma && index < tones.last {
        index += 1;
        let displayed = displayed_chroma(hue, chroma, tones.at(index));
        if peak > displayed || (displayed - chroma).abs() < CHROMA_TOLERANCE {
            break;
        }
        if (displayed - chroma).abs() < (closest - chroma).abs() {
            closest = displayed;
        }
        peak = peak.max(displayed);
    }
    tones.at(index)
}

#[derive(Clone, Copy)]
struct Tones {
    start: f64,
    step: f64,
    last: u32,
}

impl Tones {
    fn new(start: f64, end: f64) -> Self {
        let step = if end < start { -1.0 } else { 1.0 };
        Self { start, step, last: (end - start).abs() as u32 }
    }

    fn at(self, index: u32) -> f64 {
        self.start + self.step * f64::from(index)
    }

    fn first_colorful(self, hue: f64, chroma: f64) -> u32 {
        const STRIDE: u32 = 10;
        let most = |index| max_chroma(hue, self.at(index));
        let (mut lower, mut index) = (0, 0);
        let mut most_here = most(0);
        while most_here < chroma - MAX_ROUNDING && index + STRIDE <= self.last {
            let most_ahead = most(index + STRIDE);
            if most_ahead < most_here + MAX_ROUNDING {
                break;
            }
            lower = index + 1;
            index += STRIDE;
            most_here = most_ahead;
        }
        let enough = most_here.min(chroma) - MAX_ROUNDING;
        while lower < index {
            let middle = (lower + index) / 2;
            if most(middle) < enough {
                lower = middle + 1;
            } else {
                index = middle;
            }
        }
        index
    }
}
