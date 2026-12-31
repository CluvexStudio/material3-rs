use super::palettes::core_palettes;
use super::resolver::Resolver;
use super::{Platform, Role, SpecVersion, Variant};
use crate::{CorePalettes, Hct};

/// The colors of a user interface, computed from one source color.
///
/// # Examples
///
/// ```
/// use material3_color::{DynamicScheme, Hct, Platform, Role, SpecVersion, Variant};
///
/// let source = Hct::from_argb(0xff6750a4);
/// let (is_dark, contrast_level) = (true, 0.0);
/// let scheme = DynamicScheme::new(
///     source,
///     Variant::TonalSpot,
///     is_dark,
///     contrast_level,
///     Platform::Phone,
///     SpecVersion::Spec2025,
/// );
/// let (background, text) = (scheme.color(Role::Surface), scheme.color(Role::OnSurface));
/// # assert_ne!(background, text);
/// ```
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
    /// Computes a scheme.
    ///
    /// `contrast_level` goes from -1.0 (low) to 1.0 (high), and 0.0 is the usual contrast. An older
    /// edition than `spec_version` is used if that has no rules for the variant and the platform.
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

    /// Computes a scheme from two source colors.
    ///
    /// [`Variant::Cmf`] takes the tertiary colors from the second one, and so does
    /// [`Variant::Content`] on a watch. The other variants ignore it.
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

    /// Computes a scheme with the given palettes instead of those that follow from the source
    /// color.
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

    /// Returns the color for `role` as ARGB.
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

    /// Returns the source color.
    pub const fn source(&self) -> Hct {
        self.source
    }

    /// Returns the variant.
    pub const fn variant(&self) -> Variant {
        self.variant
    }

    /// Returns whether this is a dark scheme.
    pub const fn is_dark(&self) -> bool {
        self.is_dark
    }

    /// Returns the contrast level.
    pub const fn contrast_level(&self) -> f64 {
        self.contrast_level
    }

    /// Returns the platform.
    pub const fn platform(&self) -> Platform {
        self.platform
    }

    /// Returns the edition of the rules that was used, which may be older than the requested one.
    pub const fn spec_version(&self) -> SpecVersion {
        self.spec_version
    }

    /// Returns the palettes that the colors are taken from.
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
