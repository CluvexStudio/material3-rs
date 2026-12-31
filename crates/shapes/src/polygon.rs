use crate::corner::round_corners;
use crate::cubic::Cubic;
use crate::feature::{Feature, connects};
use crate::math;
use crate::point::Point;
use crate::rounding::Rounding;

/// A closed outline that knows its corners.
///
/// # Examples
///
/// ```
/// use material3_shapes::{CornerRounding, Point, RoundedPolygon};
///
/// let hexagon = RoundedPolygon::regular(6, 100.0, Point::ZERO, CornerRounding::new(20.0, 0.0));
/// assert_eq!(hexagon.center(), Point::ZERO);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RoundedPolygon {
    features: Vec<Feature>,
    cubics: Vec<Cubic>,
    center: Point,
}

impl RoundedPolygon {
    /// Creates a polygon from its corners in clockwise order.
    ///
    /// Without a `center`, it is the average of the corners.
    ///
    /// # Panics
    ///
    /// Panics if there are fewer than 3 corners, or if [`Rounding::PerVertex`] has another number
    /// of roundings.
    #[track_caller]
    pub fn from_vertices<'a>(
        vertices: &[Point],
        center: Option<Point>,
        rounding: impl Into<Rounding<'a>>,
    ) -> Self {
        let rounding = rounding.into();
        assert!(vertices.len() >= 3, "a polygon must have at least 3 vertices");
        if let Rounding::PerVertex(roundings) = rounding {
            assert!(
                roundings.len() == vertices.len(),
                "there must be one rounding for each vertex"
            );
        }
        let center = center.unwrap_or_else(|| average(vertices.iter().copied()));
        Self::assemble(round_corners(vertices, rounding), center)
    }

    /// Creates a polygon from corners and edges in clockwise order.
    ///
    /// Without a `center`, it is the average of the points on the outline.
    ///
    /// # Panics
    ///
    /// Panics if there are fewer than 2 features, or if one does not start where the previous one
    /// ends.
    #[track_caller]
    pub fn from_features(features: Vec<Feature>, center: Option<Point>) -> Self {
        match Self::try_from_features(features, center) {
            Ok(polygon) => polygon,
            Err(message) => panic!("{message}"),
        }
    }

    pub(crate) fn try_from_features(
        features: Vec<Feature>,
        center: Option<Point>,
    ) -> Result<Self, &'static str> {
        if features.len() < 2 {
            return Err("a polygon must have at least 2 features");
        }
        let center = center.unwrap_or_else(|| {
            let cubics = features.iter().flat_map(Feature::cubics);
            average(cubics.map(Cubic::anchor0))
        });
        Self::try_assemble(features, center)
    }

    #[track_caller]
    fn assemble(features: Vec<Feature>, center: Point) -> Self {
        match Self::try_assemble(features, center) {
            Ok(polygon) => polygon,
            Err(message) => panic!("{message}"),
        }
    }

    fn try_assemble(features: Vec<Feature>, center: Point) -> Result<Self, &'static str> {
        let cubics = outline(&features, center);
        let mut previous = &cubics[cubics.len() - 1];
        for cubic in &cubics {
            if !connects(previous, cubic) {
                return Err("each feature of a polygon must start where the previous one ends");
            }
            previous = cubic;
        }
        Ok(Self { features, cubics, center })
    }

    /// Returns the curves of the outline.
    pub fn cubics(&self) -> &[Cubic] {
        &self.cubics
    }

    /// Returns the corners and edges.
    pub fn features(&self) -> &[Feature] {
        &self.features
    }

    /// Returns the center.
    pub fn center(&self) -> Point {
        self.center
    }

    /// Returns the polygon with `f` applied to all points.
    ///
    /// # Panics
    ///
    /// Panics if `f` tears the outline apart, because it returns different results for the same
    /// point.
    #[track_caller]
    pub fn transformed(&self, f: impl Fn(f32, f32) -> (f32, f32)) -> Self {
        let features = self.features.iter().map(|feature| feature.transformed(&f));
        Self::assemble(features.collect(), f(self.center.x, self.center.y).into())
    }

    /// Returns the polygon scaled and moved into the square from 0.0 to 1.0. The proportions stay.
    pub fn normalized(&self) -> Self {
        let [left, top, right, bottom] = self.calculate_bounds(true);
        let width = right - left;
        let height = bottom - top;
        let side = math::max(width, height);
        let offset_x = (side - width) / 2.0 - left;
        let offset_y = (side - height) / 2.0 - top;
        self.transformed(|x, y| ((x + offset_x) / side, (y + offset_y) / side))
    }

    /// Returns the left, top, right and bottom edge.
    ///
    /// With `approximate`, they contain the control points, too. This is faster, but may be too
    /// large.
    pub fn calculate_bounds(&self, approximate: bool) -> [f32; 4] {
        const START: f32 = f32::from_bits(1);
        self.cubics
            .iter()
            .map(|cubic| cubic.calculate_bounds(approximate))
            .fold([f32::MAX, f32::MAX, START, START], union)
    }

    /// Returns the edges of a square that contains the polygon even if it rotates around its
    /// center.
    pub fn calculate_max_bounds(&self) -> [f32; 4] {
        let Point { x, y } = self.center;
        let radius = self
            .cubics
            .iter()
            .flat_map(|cubic| [cubic.anchor0(), cubic.point_on_curve(0.5)])
            .map(|point| (point - self.center).length_squared())
            .fold(0.0, math::max)
            .sqrt();
        [x - radius, y - radius, x + radius, y + radius]
    }
}

fn outline(features: &[Feature], center: Point) -> Vec<Cubic> {
    let count: usize = features.iter().map(|feature| feature.cubics().len()).sum();
    let mut cubics = Vec::<Cubic>::with_capacity(count + 1);
    let mut add = |cubic: &Cubic| {
        if !cubic.is_zero_length() {
            cubics.push(*cubic);
        } else if let Some(last) = cubics.last_mut() {
            last.set_anchor1(cubic.anchor1());
        }
    };

    if let [first, rest @ ..] = features
        && let [before, middle, after] = first.cubics()
    {
        let (start, end) = middle.split(0.5);
        add(&end);
        add(after);
        rest.iter().flat_map(Feature::cubics).for_each(&mut add);
        add(before);
        add(&start);
    } else {
        features.iter().flat_map(Feature::cubics).for_each(add);
    }

    let Some(start) = cubics.first().map(Cubic::anchor0) else {
        return vec![Cubic::empty(center)];
    };
    let last = cubics.len() - 1;
    cubics[last].set_anchor1(start);
    cubics
}

fn average(points: impl Iterator<Item = Point>) -> Point {
    let mut count = 0;
    let mut sum = Point::ZERO;
    for point in points {
        sum = sum + point;
        count += 1;
    }
    sum / count as f32
}

pub(crate) fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [math::min(a[0], b[0]), math::min(a[1], b[1]), math::max(a[2], b[2]), math::max(a[3], b[3])]
}
