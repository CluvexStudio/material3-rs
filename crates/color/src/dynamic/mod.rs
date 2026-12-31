mod contrast_curve;
mod palettes;
mod palettes_2021;
mod palettes_2025;
mod palettes_2026;
mod resolver;
mod role;
mod roles_2021;
mod roles_2025;
mod roles_2026;
mod scheme;
mod tone_search;

pub use role::Role;
pub use scheme::DynamicScheme;

/// The character of a scheme: how colorful it is, and how far its colors go from the source color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    /// Black, white and gray. Only errors have a color.
    Monochrome,
    /// Nearly gray, with a trace of the source color.
    Neutral,
    /// Calm colors. This is the usual scheme of Android.
    TonalSpot,
    /// Strong colors with a high chroma.
    Vibrant,
    /// Playful colors with hues that are far apart.
    Expressive,
    /// Stays close to the source color and adds its complement.
    Fidelity,
    /// Stays close to the source color and adds an analogous color. It suits screens around a
    /// picture.
    Content,
    /// Strong accents on gray surfaces.
    Rainbow,
    /// Accents beside the source color, on surfaces that have a tint of it.
    FruitSalad,
    /// Keeps the chroma of the source color and takes a second one. It needs
    /// [`SpecVersion::Spec2026`].
    Cmf,
}

impl Variant {
    /// All variants in the order of their declaration.
    pub const ALL: [Self; 10] = [
        Self::Monochrome,
        Self::Neutral,
        Self::TonalSpot,
        Self::Vibrant,
        Self::Expressive,
        Self::Fidelity,
        Self::Content,
        Self::Rainbow,
        Self::FruitSalad,
        Self::Cmf,
    ];
}

/// The kind of device that a scheme is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    /// Phones, tablets and computers.
    Phone,
    /// Watches.
    Watch,
}

/// The edition of the rules that turn a source color into a scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SpecVersion {
    /// The first edition, for every [`Variant`] except [`Variant::Cmf`].
    Spec2021,
    /// The edition of Material 3 Expressive, with stronger colors.
    Spec2025,
    /// The edition with [`Variant::Cmf`]. The other variants use an earlier one.
    Spec2026,
}
