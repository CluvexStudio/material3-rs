use super::palettes::core_palettes;
use super::resolver::Resolver;
use super::{Platform, Role, SpecVersion, Variant};
use crate::{CorePalettes, Hct};

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicScheme {
    pub(super) source: Hct,
    pub(super) second_source: Hct,
    pub(super) variant: Variant,
    pub(super) is_dark: bool,
    pub(super) contrast_level: f64,
    pub(super) platform: Platform,
    pub(super) spec_version: SpecVersion,
    pub(super) palettes: CorePalettes,
    colors: [u32; Role::ALL.len()],
}

impl DynamicScheme {
    pub fn new(
        source: Hct,
        variant: Variant,
        is_dark: bool,
        contrast_level: f64,
        platform: Platform,
        spec_version: SpecVersion,
    ) -> Self {
        Self::from_two_sources(
            [source; 2],
            variant,
            is_dark,
            contrast_level,
            platform,
            spec_version,
        )
    }

    pub fn from_two_sources(
        sources: [Hct; 2],
        variant: Variant,
        is_dark: bool,
        contrast_level: f64,
        platform: Platform,
        spec_version: SpecVersion,
    ) -> Self {
        let spec_version = effective_spec_version(variant, platform, spec_version);
        let palettes = core_palettes(sources, variant, is_dark, platform, spec_version);
        let [source, second_source] = sources;
        Self {
            source,
            second_source,
            variant,
            is_dark,
            contrast_level,
            platform,
            spec_version,
            palettes,
            colors: [0; _],
        }
        .resolved()
    }

    pub fn from_palettes(
        palettes: CorePalettes,
        source: Hct,
        variant: Variant,
        is_dark: bool,
        contrast_level: f64,
        platform: Platform,
        spec_version: SpecVersion,
    ) -> Self {
        Self {
            source,
            second_source: source,
            variant,
            is_dark,
            contrast_level,
            platform,
            spec_version: effective_spec_version(variant, platform, spec_version),
            palettes,
            colors: [0; _],
        }
        .resolved()
    }

    fn resolved(self) -> Self {
        let colors = Resolver::new(&self).colors();
        Self { colors, ..self }
    }

    pub fn color(&self, role: Role) -> u32 {
        let palette = match role {
            Role::PrimaryPaletteKeyColor => self.palettes.primary,
            Role::SecondaryPaletteKeyColor => self.palettes.secondary,
            Role::TertiaryPaletteKeyColor => self.palettes.tertiary,
            Role::NeutralPaletteKeyColor => self.palettes.neutral,
            Role::NeutralVariantPaletteKeyColor => self.palettes.neutral_variant,
            Role::ErrorPaletteKeyColor => self.palettes.error,
            _ => return self.colors[role as usize],
        };
        palette.tone(palette.key_color().tone())
    }

    pub const fn source(&self) -> Hct {
        self.source
    }

    pub const fn variant(&self) -> Variant {
        self.variant
    }

    pub const fn is_dark(&self) -> bool {
        self.is_dark
    }

    pub const fn contrast_level(&self) -> f64 {
        self.contrast_level
    }

    pub const fn platform(&self) -> Platform {
        self.platform
    }

    pub const fn spec_version(&self) -> SpecVersion {
        self.spec_version
    }

    pub const fn palettes(&self) -> &CorePalettes {
        &self.palettes
    }
}

fn effective_spec_version(
    variant: Variant,
    platform: Platform,
    requested: SpecVersion,
) -> SpecVersion {
    match variant {
        Variant::Cmf => SpecVersion::Spec2026,
        Variant::Neutral | Variant::TonalSpot | Variant::Vibrant | Variant::Expressive => {
            requested.min(SpecVersion::Spec2025)
        }
        Variant::Content if platform == Platform::Watch => requested.min(SpecVersion::Spec2025),
        _ => SpecVersion::Spec2021,
    }
}
