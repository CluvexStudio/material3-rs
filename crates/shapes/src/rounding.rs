/// How round one corner is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerRounding {
    /// The radius of the corner. It becomes smaller if the sides are too short for it.
    pub radius: f32,
    /// How gently the sides turn into the arc, from 0.0 (at once) to 1.0 (there is no arc any
    /// more).
    pub smoothing: f32,
}

impl CornerRounding {
    /// A sharp corner.
    pub const UNROUNDED: Self = Self::new(0.0, 0.0);

    /// Creates a rounding from a radius and a smoothing.
    pub const fn new(radius: f32, smoothing: f32) -> Self {
        Self { radius, smoothing }
    }
}

/// How round the corners of a polygon are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rounding<'a> {
    /// All corners are the same.
    Uniform(CornerRounding),
    /// The even corners are `outer`, the odd ones `inner`, such as the points and inner corners of
    /// a star.
    Alternating {
        /// The rounding of the even corners.
        outer: CornerRounding,
        /// The rounding of the odd corners.
        inner: CornerRounding,
    },
    /// Every corner has its own rounding.
    PerVertex(&'a [CornerRounding]),
}

impl Rounding<'_> {
    pub(crate) fn of_vertex(&self, index: usize) -> CornerRounding {
        match *self {
            Rounding::Uniform(rounding) => rounding,
            Rounding::Alternating { outer, .. } if index.is_multiple_of(2) => outer,
            Rounding::Alternating { inner, .. } => inner,
            Rounding::PerVertex(roundings) => roundings[index],
        }
    }
}

impl Default for Rounding<'_> {
    fn default() -> Self {
        CornerRounding::UNROUNDED.into()
    }
}

impl From<CornerRounding> for Rounding<'_> {
    fn from(rounding: CornerRounding) -> Self {
        Rounding::Uniform(rounding)
    }
}

impl<'a> From<&'a [CornerRounding]> for Rounding<'a> {
    fn from(roundings: &'a [CornerRounding]) -> Self {
        Rounding::PerVertex(roundings)
    }
}

impl<'a, const N: usize> From<&'a [CornerRounding; N]> for Rounding<'a> {
    fn from(roundings: &'a [CornerRounding; N]) -> Self {
        Rounding::PerVertex(roundings)
    }
}
