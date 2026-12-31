use std::ops::{Add, Sub};

const INDEX_BITS: u32 = 5;
const SIDE: usize = (1 << INDEX_BITS) + 1;

/// Divides the colors of `pixels` into at most `max_colors` boxes and returns the average color of
/// each.
///
/// This is the algorithm of Xiaolin Wu. The alpha component is ignored.
pub fn wu(pixels: &[u32], max_colors: usize) -> Vec<u32> {
    if max_colors == 0 {
        return Vec::new();
    }
    let histogram = Histogram::new(pixels);
    let mut colors = Vec::new();
    for cube in histogram.divide(max_colors) {
        let Moments { weight, r, g, b, .. } = histogram.volume(&cube);
        if weight > 0 {
            let color = u32::from_be_bytes([
                255,
                (r / weight) as u8,
                (g / weight) as u8,
                (b / weight) as u8,
            ]);
            if !colors.contains(&color) {
                colors.push(color);
            }
        }
    }
    colors
}

#[derive(Clone, Copy, Default)]
struct Moments {
    weight: i32,
    r: i32,
    g: i32,
    b: i32,
    squares: f64,
}

impl Moments {
    fn hypotenuse(self) -> f64 {
        let square = |sum: i32| sum.wrapping_mul(sum);
        f64::from(square(self.r).wrapping_add(square(self.g)).wrapping_add(square(self.b)))
    }

    fn variance(self) -> f64 {
        self.squares - self.hypotenuse() / f64::from(self.weight)
    }
}

impl Add for Moments {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            weight: self.weight.wrapping_add(other.weight),
            r: self.r.wrapping_add(other.r),
            g: self.g.wrapping_add(other.g),
            b: self.b.wrapping_add(other.b),
            squares: self.squares + other.squares,
        }
    }
}

impl Sub for Moments {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            weight: self.weight.wrapping_sub(other.weight),
            r: self.r.wrapping_sub(other.r),
            g: self.g.wrapping_sub(other.g),
            b: self.b.wrapping_sub(other.b),
            squares: self.squares - other.squares,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Cube {
    low: [usize; 3],
    high: [usize; 3],
}

impl Cube {
    fn cell_count(&self) -> usize {
        (0..3).map(|axis| self.high[axis] - self.low[axis]).product()
    }
}

struct Histogram(Vec<Moments>);

fn index([r, g, b]: [usize; 3]) -> usize {
    (r * SIDE + g) * SIDE + b
}

impl Histogram {
    fn new(pixels: &[u32]) -> Self {
        let mut cells = vec![Moments::default(); SIDE * SIDE * SIDE];
        for &pixel in pixels {
            let [_, r, g, b] = pixel.to_be_bytes().map(i32::from);
            let cell = [r, g, b].map(|channel| (channel >> (8 - INDEX_BITS)) as usize + 1);
            let squares = f64::from(r * r + g * g + b * b);
            let moments = &mut cells[index(cell)];
            *moments = *moments + Moments { weight: 1, r, g, b, squares };
        }
        for r in 1..SIDE {
            let mut area = [Moments::default(); SIDE];
            for g in 1..SIDE {
                let mut line = Moments::default();
                for b in 1..SIDE {
                    line = line + cells[index([r, g, b])];
                    area[b] = area[b] + line;
                    cells[index([r, g, b])] = cells[index([r - 1, g, b])] + area[b];
                }
            }
        }
        Self(cells)
    }

    fn at(&self, cell: [usize; 3]) -> Moments {
        self.0[index(cell)]
    }

    fn volume(&self, cube: &Cube) -> Moments {
        let ([r0, g0, b0], [r1, g1, b1]) = (cube.low, cube.high);
        self.at([r1, g1, b1]) - self.at([r1, g1, b0]) - self.at([r1, g0, b1])
            + self.at([r1, g0, b0])
            - self.at([r0, g1, b1])
            + self.at([r0, g1, b0])
            + self.at([r0, g0, b1])
            - self.at([r0, g0, b0])
    }

    fn divide(&self, max: usize) -> Vec<Cube> {
        let mut cubes = vec![Cube { low: [0; 3], high: [SIDE - 1; 3] }];
        let mut variances = vec![0.0];
        let mut next = 0;
        while cubes.len() < max {
            let variance = |cube: &Cube| {
                if cube.cell_count() > 1 { self.volume(cube).variance() } else { 0.0 }
            };
            if let Some((one, two)) = self.cut(&cubes[next]) {
                variances[next] = variance(&one);
                variances.push(variance(&two));
                cubes[next] = one;
                cubes.push(two);
            } else {
                variances[next] = 0.0;
            }
            next = 0;
            for (i, variance) in variances.iter().enumerate() {
                if *variance > variances[next] {
                    next = i;
                }
            }
            if variances[next] <= 0.0 {
                break;
            }
        }
        cubes
    }

    fn cut(&self, cube: &Cube) -> Option<(Cube, Cube)> {
        let whole = self.volume(cube);
        let cuts = [0, 1, 2].map(|axis| self.best_cut(cube, axis, whole));
        let [(_, red), (_, green), (_, blue)] = cuts;
        let axis = if red >= green && red >= blue {
            0
        } else if green >= red && green >= blue {
            1
        } else {
            2
        };
        let position = cuts[axis].0?;
        let (mut one, mut two) = (*cube, *cube);
        one.high[axis] = position;
        two.low[axis] = position;
        Some((one, two))
    }

    fn best_cut(&self, cube: &Cube, axis: usize, whole: Moments) -> (Option<usize>, f64) {
        let mut best = (None, 0.0);
        for position in cube.low[axis] + 1..cube.high[axis] {
            let mut lower = *cube;
            lower.high[axis] = position;
            let half = self.volume(&lower);
            let other_half = whole - half;
            if half.weight == 0 || other_half.weight == 0 {
                continue;
            }
            let goodness = half.hypotenuse() / f64::from(half.weight)
                + other_half.hypotenuse() / f64::from(other_half.weight);
            if goodness > best.1 {
                best = (Some(position), goodness);
            }
        }
        best
    }
}
