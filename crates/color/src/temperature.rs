use crate::convert::lab_from_argb;
use crate::hct::Hct;
use crate::hct::solver::solve_to_argb;
use crate::math::sanitize_degrees;

/// Returns how warm an ARGB color is. Cool colors have values below 0.0, warm ones above.
pub fn raw_temperature(argb: u32) -> f64 {
    let [_, a, b] = lab_from_argb(argb);
    let hue = sanitize_degrees(b.atan2(a).to_degrees());
    let chroma = a.hypot(b);
    -0.5 + 0.02 * chroma.powf(1.07) * sanitize_degrees(hue - 50.0).to_radians().cos()
}

/// The temperatures of all hues that have the chroma and tone of one color.
#[derive(Clone, Debug)]
pub struct TemperatureCache {
    input: Hct,
    input_temperature: f64,
    by_hue: Vec<(u32, f64)>,
    coldest: (Hct, f64),
    warmest: (Hct, f64),
}

impl TemperatureCache {
    /// Computes the temperatures for the chroma and tone of `input`.
    pub fn new(input: Hct) -> Self {
        let with_temperature = |argb| (argb, raw_temperature(argb));
        let by_hue: Vec<_> = (0..=360)
            .map(|hue| {
                with_temperature(solve_to_argb(f64::from(hue), input.chroma(), input.tone()))
            })
            .collect();
        let (_, input_temperature) = with_temperature(input.to_argb());

        let (mut coldest, mut warmest) = (by_hue[0], by_hue[0]);
        for &color in &by_hue {
            if color.1 < coldest.1 {
                coldest = color;
            }
            if color.1 >= warmest.1 {
                warmest = color;
            }
        }
        let mut coldest = (Hct::from_argb(coldest.0), coldest.1);
        let mut warmest = (Hct::from_argb(warmest.0), warmest.1);
        if input_temperature < coldest.1 {
            coldest = (input, input_temperature);
        }
        if input_temperature >= warmest.1 {
            warmest = (input, input_temperature);
        }
        Self { input, input_temperature, by_hue, coldest, warmest }
    }

    /// Returns the temperature of the input between the coldest (0.0) and the warmest hue (1.0).
    pub fn relative_temperature(&self) -> f64 {
        self.relative(self.input_temperature)
    }

    fn relative(&self, temperature: f64) -> f64 {
        let range = self.warmest.1 - self.coldest.1;
        if range == 0.0 { 0.5 } else { (temperature - self.coldest.1) / range }
    }

    /// Returns the complementary color: it is as warm as the input is cool.
    pub fn complement(&self) -> Hct {
        let (coldest_hue, warmest_hue) = (self.coldest.0.hue(), self.warmest.0.hue());
        let (start_hue, end_hue) = if is_between(self.input.hue(), coldest_hue, warmest_hue) {
            (warmest_hue, coldest_hue)
        } else {
            (coldest_hue, warmest_hue)
        };
        let range = self.warmest.1 - self.coldest.1;
        let target = 1.0 - self.relative_temperature();
        let mut smallest_error = 1000.0;
        let mut answer = self.at_hue(self.input.hue()).0;
        for addend in 0..=360 {
            let hue = sanitize_degrees(start_hue + f64::from(addend));
            if !is_between(hue, start_hue, end_hue) {
                continue;
            }
            let (candidate, temperature) = self.at_hue(hue);
            let error = (target - (temperature - self.coldest.1) / range).abs();
            if error < smallest_error {
                smallest_error = error;
                answer = candidate;
            }
        }
        Hct::from_argb(answer)
    }

    /// Returns `count` neighboring colors with the input in the middle.
    ///
    /// They are neighbors on a color wheel with `divisions` parts, between which the temperature
    /// changes equally.
    pub fn analogous_colors(&self, count: usize, divisions: usize) -> Vec<Hct> {
        let start_hue = self.input.hue().round() as usize;
        let at = |addend: usize| self.by_hue[(start_hue + addend) % 360];
        let start = self.by_hue[start_hue];

        let mut total_delta = 0.0_f32;
        let mut last = self.relative(start.1);
        for addend in 0..360 {
            let temperature = self.relative(at(addend).1);
            total_delta += (temperature - last).abs() as f32;
            last = temperature;
        }
        let step = f64::from(total_delta) / divisions as f64;

        let mut wheel = vec![start.0];
        let mut delta = 0.0;
        let mut last = self.relative(start.1);
        for addend in 1..=360 {
            if wheel.len() >= divisions {
                break;
            }
            let (color, temperature) = at(addend);
            let temperature = self.relative(temperature);
            delta += (temperature - last).abs();
            last = temperature;
            let mut satisfied = delta >= wheel.len() as f64 * step;
            let mut index_addend = 1;
            while satisfied && wheel.len() < divisions {
                wheel.push(color);
                satisfied = delta >= (wheel.len() + index_addend) as f64 * step;
                index_addend += 1;
            }
        }
        let last_color = at(360).0;
        while wheel.len() < divisions {
            wheel.push(last_color);
        }

        let before = count.saturating_sub(1) / 2;
        (0..count)
            .map(|i| {
                let offset = i as isize - before as isize;
                if offset == 0 {
                    return self.input;
                }
                Hct::from_argb(wheel[offset.rem_euclid(wheel.len() as isize) as usize])
            })
            .collect()
    }

    fn at_hue(&self, hue: f64) -> (u32, f64) {
        self.by_hue[hue.round() as usize]
    }
}

fn is_between(angle: f64, start: f64, end: f64) -> bool {
    if start < end { start <= angle && angle <= end } else { start <= angle || angle <= end }
}
