use crate::cubic::Cubic;
use crate::math::DISTANCE_EPSILON;
use crate::point::Point;

/// The kind of a [`Feature`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeatureKind {
    /// An edge between two corners, or curves that [`Morph`](crate::Morph) ignores.
    Edge,
    /// A corner that points outwards.
    ConvexCorner,
    /// A corner that points inwards.
    ConcaveCorner,
}

/// A corner or an edge of a [`RoundedPolygon`](crate::RoundedPolygon).
///
/// [`Morph`](crate::Morph) turns corners into corners of the same kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
    kind: FeatureKind,
    cubics: Vec<Cubic>,
}

impl Feature {
    /// Creates an edge of one curve.
    pub fn edge(cubic: Cubic) -> Self {
        Self::new_unchecked(FeatureKind::Edge, vec![cubic])
    }

    /// Creates a part of an outline that [`Morph`](crate::Morph) ignores when it looks for corners.
    ///
    /// # Panics
    ///
    /// Panics if there is no curve, or if one does not start where the previous one ends.
    #[track_caller]
    pub fn ignorable(cubics: Vec<Cubic>) -> Self {
        Self::new(FeatureKind::Edge, cubics)
    }

    /// Creates a corner that points outwards.
    ///
    /// # Panics
    ///
    /// Panics if there is no curve, or if one does not start where the previous one ends.
    #[track_caller]
    pub fn convex_corner(cubics: Vec<Cubic>) -> Self {
        Self::new(FeatureKind::ConvexCorner, cubics)
    }

    /// Creates a corner that points inwards.
    ///
    /// # Panics
    ///
    /// Panics if there is no curve, or if one does not start where the previous one ends.
    #[track_caller]
    pub fn concave_corner(cubics: Vec<Cubic>) -> Self {
        Self::new(FeatureKind::ConcaveCorner, cubics)
    }

    #[track_caller]
    fn new(kind: FeatureKind, cubics: Vec<Cubic>) -> Self {
        assert!(!cubics.is_empty(), "a feature needs at least one cubic");
        assert!(
            cubics.windows(2).all(|pair| connects(&pair[0], &pair[1])),
            "each cubic of a feature must start where the previous one ends"
        );
        Self::new_unchecked(kind, cubics)
    }

    pub(crate) fn new_unchecked(kind: FeatureKind, cubics: Vec<Cubic>) -> Self {
        Self { kind, cubics }
    }

    /// Returns the kind.
    pub fn kind(&self) -> FeatureKind {
        self.kind
    }

    /// Returns the curves.
    pub fn cubics(&self) -> &[Cubic] {
        &self.cubics
    }

    pub(crate) fn start(&self) -> Point {
        self.cubics[0].anchor0()
    }

    pub(crate) fn end(&self) -> Point {
        self.cubics[self.cubics.len() - 1].anchor1()
    }

    /// Returns the feature with `f` applied to all points.
    pub fn transformed(&self, f: impl Fn(f32, f32) -> (f32, f32)) -> Self {
        let cubics = self.cubics.iter().map(|cubic| cubic.transformed(&f));
        Self::new_unchecked(self.kind, cubics.collect())
    }

    /// Returns the feature in the other direction. A convex corner becomes a concave one, and vice
    /// versa.
    pub fn reversed(&self) -> Self {
        let kind = match self.kind {
            FeatureKind::Edge => FeatureKind::Edge,
            FeatureKind::ConvexCorner => FeatureKind::ConcaveCorner,
            FeatureKind::ConcaveCorner => FeatureKind::ConvexCorner,
        };
        Self::new_unchecked(kind, self.cubics.iter().rev().map(Cubic::reversed).collect())
    }
}

pub(crate) fn connects(previous: &Cubic, next: &Cubic) -> bool {
    let gap = next.anchor0() - previous.anchor1();
    !(gap.x.abs() > DISTANCE_EPSILON || gap.y.abs() > DISTANCE_EPSILON)
}
