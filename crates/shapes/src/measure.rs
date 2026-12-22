use std::{array, iter};

use crate::cubic::Cubic;
use crate::feature::{Feature, FeatureKind};
use crate::math::{DISTANCE_EPSILON, wrap};
use crate::point::Point;
use crate::polygon::RoundedPolygon;

pub(crate) struct MeasuredPolygon {
    pub(crate) cubics: Vec<MeasuredCubic>,
    pub(crate) corners: Vec<MeasuredCorner>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MeasuredCubic {
    pub(crate) cubic: Cubic,
    pub(crate) start: f32,
    pub(crate) end: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MeasuredCorner {
    pub(crate) kind: FeatureKind,
    pub(crate) progress: f32,
    pub(crate) position: Point,
}

impl MeasuredPolygon {
    pub(crate) fn new(polygon: &RoundedPolygon) -> Self {
        let cubics = || polygon.features().iter().flat_map(Feature::cubics);

        let mut total = 0.0;
        let mut progress = vec![0.0];
        for cubic in cubics() {
            total += segment_lengths(cubic).iter().sum::<f32>();
            progress.push(total);
        }
        assert!(
            total > 0.0 && total.is_finite(),
            "the outline of a polygon to morph must have a finite length greater than 0"
        );
        for value in &mut progress {
            *value /= total;
        }

        let mut first = 0;
        let mut corners = Vec::new();
        for feature in polygon.features() {
            let count = feature.cubics().len();
            if feature.kind() != FeatureKind::Edge {
                let middle = first + count / 2;
                corners.push(MeasuredCorner {
                    kind: feature.kind(),
                    progress: wrap((progress[middle] + progress[middle + 1]) / 2.0),
                    position: (feature.start() + feature.end()) / 2.0,
                });
            }
            first += count;
        }

        Self { cubics: join(cubics().copied().zip(progress[1..].iter().copied())), corners }
    }
}

fn join(cubics: impl Iterator<Item = (Cubic, f32)>) -> Vec<MeasuredCubic> {
    let mut joined = Vec::new();
    let mut start = 0.0;
    let mut previous_end = 0.0;
    for (cubic, end) in cubics {
        if end - previous_end > DISTANCE_EPSILON {
            joined.push(MeasuredCubic { cubic, start, end });
            start = end;
        }
        previous_end = end;
    }
    let last = joined
        .last_mut()
        .expect("the outline of a polygon to morph must not consist of tiny curves only");
    last.end = 1.0;
    joined
}

pub(crate) fn start_at(cubics: Vec<MeasuredCubic>, progress: f32) -> Vec<MeasuredCubic> {
    if progress < DISTANCE_EPSILON {
        return cubics;
    }
    let target = cubics
        .iter()
        .position(|cubic| (cubic.start..=cubic.end).contains(&progress))
        .expect("the curves should cover the whole outline");
    let (before, after) = cubics[target].cut(progress);
    let rest = cubics[target + 1..].iter().chain(&cubics[..target]).map(|measured| {
        let end = wrap(measured.end - progress);
        (measured.cubic, if end == 0.0 { 1.0 } else { end })
    });
    let first = (after.cubic, wrap(after.end - progress));
    join(iter::once(first).chain(rest).chain([(before.cubic, 1.0)]))
}

impl MeasuredCubic {
    pub(crate) fn cut(&self, progress: f32) -> (Self, Self) {
        let progress = progress.clamp(self.start, self.end);
        let t = parameter_at(&self.cubic, (progress - self.start) / (self.end - self.start));
        assert!((0.0..=1.0).contains(&t), "a curve without length cannot be cut");
        let (first, second) = self.cubic.split(t);
        let before = Self { cubic: first, end: progress, ..*self };
        let after = Self { cubic: second, start: progress, ..*self };
        (before, after)
    }
}

fn segment_lengths(cubic: &Cubic) -> [f32; 3] {
    let points = [
        cubic.anchor0(),
        cubic.point_on_curve(1.0 / 3.0),
        cubic.point_on_curve(2.0 / 3.0),
        cubic.anchor1(),
    ];
    array::from_fn(|i| (points[i + 1] - points[i]).length())
}

fn parameter_at(cubic: &Cubic, fraction: f32) -> f32 {
    let lengths = segment_lengths(cubic);
    let mut remainder = fraction * lengths.iter().sum::<f32>();
    for (length, end) in lengths.into_iter().zip([1.0 / 3.0, 2.0 / 3.0, 1.0]) {
        if length >= remainder {
            return end - (1.0 - remainder / length) / 3.0;
        }
        remainder -= length;
    }
    1.0
}
