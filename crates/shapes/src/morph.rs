use crate::cubic::Cubic;
use crate::mapping::ProgressMapping;
use crate::math::{self, PROGRESS_EPSILON, wrap};
use crate::measure::{MeasuredPolygon, start_at};
use crate::polygon::{RoundedPolygon, union};

/// The transition between two polygons.
///
/// Corners turn into the closest corners of the same kind. Creating a morph takes much longer than
/// reading it, so keep it for the whole animation.
#[derive(Clone, Debug, PartialEq)]
pub struct Morph {
    pairs: Box<[(Cubic, Cubic)]>,
    approximate_bounds: [f32; 4],
    exact_bounds: [f32; 4],
    max_bounds: [f32; 4],
}

impl Morph {
    /// Prepares the transition from `start` to `end`.
    pub fn new(start: &RoundedPolygon, end: &RoundedPolygon) -> Self {
        let pairs = match_cubics(start, end);
        Self {
            pairs: pairs.into_boxed_slice(),
            approximate_bounds: union(start.calculate_bounds(true), end.calculate_bounds(true)),
            exact_bounds: union(start.calculate_bounds(false), end.calculate_bounds(false)),
            max_bounds: union(start.calculate_max_bounds(), end.calculate_max_bounds()),
        }
    }

    /// Returns the outline at `progress`, from 0.0 (start) to 1.0 (end).
    ///
    /// Values outside of this range exaggerate the shapes, which suits springs that overshoot.
    pub fn cubics(&self, progress: f32) -> Vec<Cubic> {
        let mut cubics = Vec::with_capacity(self.pairs.len());
        self.for_each_cubic(progress, |cubic| cubics.push(*cubic));
        cubics
    }

    /// Calls `f` for each curve of the outline at `progress`, without allocating memory.
    pub fn for_each_cubic(&self, progress: f32, mut f: impl FnMut(&Cubic)) {
        for (start, end) in &self.pairs {
            f(&start.lerp(end, progress));
        }
    }

    /// Returns the left, top, right and bottom edge of both polygons together.
    ///
    /// With `approximate`, they contain the control points, too. This is faster, but may be too
    /// large.
    pub fn bounds(&self, approximate: bool) -> [f32; 4] {
        if approximate { self.approximate_bounds } else { self.exact_bounds }
    }

    /// Returns the edges of a square that contains both polygons even if they rotate around their
    /// centers.
    pub fn max_bounds(&self) -> [f32; 4] {
        self.max_bounds
    }
}

fn match_cubics(start: &RoundedPolygon, end: &RoundedPolygon) -> Vec<(Cubic, Cubic)> {
    let start = MeasuredPolygon::new(start);
    let end = MeasuredPolygon::new(end);
    let mapping = ProgressMapping::between(&start.corners, &end.corners);
    let offset = mapping.map(0.0);
    let mut cubics1 = start.cubics.into_iter();
    let mut cubics2 = start_at(end.cubics, offset).into_iter();

    let mut pairs = Vec::with_capacity(cubics1.len() + cubics2.len());
    let mut next1 = cubics1.next();
    let mut next2 = cubics2.next();
    while let (Some(cubic1), Some(cubic2)) = (next1, next2) {
        let end1 = if cubics1.len() == 0 { 1.0 } else { cubic1.end };
        let end2 =
            if cubics2.len() == 0 { 1.0 } else { mapping.map_back(wrap(cubic2.end + offset)) };

        let end = math::min(end1, end2);
        let part1 = if end1 > end + PROGRESS_EPSILON {
            let (before, after) = cubic1.cut(end);
            next1 = Some(after);
            before
        } else {
            next1 = cubics1.next();
            cubic1
        };
        let part2 = if end2 > end + PROGRESS_EPSILON {
            let (before, after) = cubic2.cut(wrap(mapping.map(end) - offset));
            next2 = Some(after);
            before
        } else {
            next2 = cubics2.next();
            cubic2
        };
        pairs.push((part1.cubic, part2.cubic));
    }
    assert!(
        next1.is_none() && next2.is_none(),
        "all curves of both polygons should have been matched"
    );

    let (first1, first2) = pairs[0];
    let last = pairs.len() - 1;
    pairs[last].0.set_anchor1(first1.anchor0());
    pairs[last].1.set_anchor1(first2.anchor0());
    pairs
}
