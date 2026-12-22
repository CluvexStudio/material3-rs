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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    Monochrome,
    Neutral,
    TonalSpot,
    Vibrant,
    Expressive,
    Fidelity,
    Content,
    Rainbow,
    FruitSalad,
    Cmf,
}

impl Variant {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    Phone,
    Watch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SpecVersion {
    Spec2021,
    Spec2025,
    Spec2026,
}
