#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerRounding {
    pub radius: f32,
    pub smoothing: f32,
}

impl CornerRounding {
    pub const UNROUNDED: Self = Self::new(0.0, 0.0);

    pub const fn new(radius: f32, smoothing: f32) -> Self {
        Self { radius, smoothing }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rounding<'a> {
    Uniform(CornerRounding),
    Alternating { outer: CornerRounding, inner: CornerRounding },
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
