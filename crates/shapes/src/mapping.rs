use crate::math::{DISTANCE_EPSILON, wrap};
use crate::measure::MeasuredCorner;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProgressMapping(Vec<(f32, f32)>);

impl ProgressMapping {
    fn new(mut pairs: Vec<(f32, f32)>) -> Self {
        assert!(
            pairs.len() > 1,
            "only one pair of corners can be matched, but a morph needs at least two"
        );
        pairs.push(pairs[0]);
        Self(pairs)
    }

    pub(crate) fn between(corners1: &[MeasuredCorner], corners2: &[MeasuredCorner]) -> Self {
        let mut candidates = Vec::with_capacity(corners1.len() * corners2.len());
        for (index1, corner1) in corners1.iter().enumerate() {
            for (index2, corner2) in corners2.iter().enumerate() {
                if corner1.kind == corner2.kind {
                    let distance = (corner1.position - corner2.position).length_squared();
                    let pair = index1 * corners2.len() + index2;
                    candidates.push(u64::from(distance.to_bits()) << 32 | pair as u64);
                }
            }
        }
        let indices = |candidate: u64| {
            let pair = candidate as u32 as usize;
            (pair / corners2.len(), pair % corners2.len())
        };
        let progress = |(index1, index2): (usize, usize)| {
            (corners1[index1].progress, corners2[index2].progress)
        };

        Self::new(match candidates[..] {
            [] => vec![(0.0, 0.0), (0.5, 0.5)],
            [candidate] => {
                let (progress1, progress2) = progress(indices(candidate));
                let opposite = ((progress1 + 0.5).fract(), (progress2 + 0.5).fract());
                vec![(progress1, progress2), opposite]
            }
            _ => {
                candidates.sort_unstable();
                let mut pairs = Vec::new();
                let mut used1 = vec![false; corners1.len()];
                let mut used2 = vec![false; corners2.len()];
                for (index1, index2) in candidates.into_iter().map(indices) {
                    if !used1[index1]
                        && !used2[index2]
                        && try_insert(&mut pairs, progress((index1, index2)))
                    {
                        used1[index1] = true;
                        used2[index2] = true;
                    }
                }
                pairs
            }
        })
    }

    pub(crate) fn map(&self, progress: f32) -> f32 {
        self.interpolate(progress, |pair| pair)
    }

    pub(crate) fn map_back(&self, progress: f32) -> f32 {
        self.interpolate(progress, |(progress1, progress2)| (progress2, progress1))
    }

    fn interpolate(&self, x: f32, order: impl Fn((f32, f32)) -> (f32, f32)) -> f32 {
        let ((x0, y0), (x1, y1)) = self
            .0
            .array_windows()
            .map(|&[start, end]| (order(start), order(end)))
            .find(|&((x0, _), (x1, _))| is_between(x, x0, x1))
            .expect("the pairs should cover the whole outline");
        let size_x = wrap(x1 - x0);
        let size_y = wrap(y1 - y0);
        let position = if size_x < 0.001 { 0.5 } else { wrap(x - x0) / size_x };
        wrap(y0 + size_y * position)
    }
}

fn try_insert(pairs: &mut Vec<(f32, f32)>, pair: (f32, f32)) -> bool {
    let Err(index) = pairs.binary_search_by(|other| other.0.total_cmp(&pair.0)) else {
        panic!("two corners of a polygon to morph must not be at the same place");
    };
    let n = pairs.len();
    if n > 0 {
        let before = pairs[(index + n - 1) % n];
        let after = pairs[index % n];
        let is_too_close = [before, after].iter().any(|other| {
            distance(pair.0, other.0) < DISTANCE_EPSILON
                || distance(pair.1, other.1) < DISTANCE_EPSILON
        });
        if is_too_close || n > 1 && !is_between(pair.1, before.1, after.1) {
            return false;
        }
    }
    pairs.insert(index, pair);
    true
}

fn is_between(progress: f32, from: f32, to: f32) -> bool {
    if to >= from { (from..=to).contains(&progress) } else { progress >= from || progress <= to }
}

fn distance(progress1: f32, progress2: f32) -> f32 {
    let distance = (progress1 - progress2).abs();
    distance.min(1.0 - distance)
}
