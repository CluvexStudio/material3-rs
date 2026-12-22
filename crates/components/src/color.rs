use material3_color::{DynamicScheme, Hct, Platform, Role, SpecVersion, Variant};
use material3_tokens::{ColorKey, color_dark, color_light, palette};
use material3_ui::Color;

macro_rules! scheme {
    ($($(#[$doc:meta])* $field:ident: $key:ident $token:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct ColorScheme {
            $($(#[$doc])* pub $field: Color,)*
        }

        impl ColorScheme {
            pub const fn light() -> Self {
                Self { $($field: Color::argb(color_light::$token),)* }
            }

            pub const fn dark() -> Self {
                Self { $($field: Color::argb(color_dark::$token),)* }
            }

            pub fn get(&self, key: ColorKey) -> Color {
                match key {
                    $(ColorKey::$key => self.$field,)*
                }
            }

            pub fn from_fn(mut color: impl FnMut(ColorKey) -> Color) -> Self {
                Self { $($field: color(ColorKey::$key),)* }
            }

            pub fn dynamic(scheme: &DynamicScheme) -> Self {
                Self { $($field: Color::argb(scheme.color(Role::$key)),)* }
            }
        }
    };
}

scheme! {
    primary: Primary PRIMARY,
    on_primary: OnPrimary ON_PRIMARY,
    primary_container: PrimaryContainer PRIMARY_CONTAINER,
    on_primary_container: OnPrimaryContainer ON_PRIMARY_CONTAINER,
    inverse_primary: InversePrimary INVERSE_PRIMARY,
    secondary: Secondary SECONDARY,
    on_secondary: OnSecondary ON_SECONDARY,
    secondary_container: SecondaryContainer SECONDARY_CONTAINER,
    on_secondary_container: OnSecondaryContainer ON_SECONDARY_CONTAINER,
    tertiary: Tertiary TERTIARY,
    on_tertiary: OnTertiary ON_TERTIARY,
    tertiary_container: TertiaryContainer TERTIARY_CONTAINER,
    on_tertiary_container: OnTertiaryContainer ON_TERTIARY_CONTAINER,
    background: Background BACKGROUND,
    on_background: OnBackground ON_BACKGROUND,
    surface: Surface SURFACE,
    on_surface: OnSurface ON_SURFACE,
    surface_variant: SurfaceVariant SURFACE_VARIANT,
    on_surface_variant: OnSurfaceVariant ON_SURFACE_VARIANT,
    surface_tint: SurfaceTint SURFACE_TINT,
    inverse_surface: InverseSurface INVERSE_SURFACE,
    inverse_on_surface: InverseOnSurface INVERSE_ON_SURFACE,
    error: Error ERROR,
    on_error: OnError ON_ERROR,
    error_container: ErrorContainer ERROR_CONTAINER,
    on_error_container: OnErrorContainer ON_ERROR_CONTAINER,
    outline: Outline OUTLINE,
    outline_variant: OutlineVariant OUTLINE_VARIANT,
    scrim: Scrim SCRIM,
    surface_bright: SurfaceBright SURFACE_BRIGHT,
    surface_dim: SurfaceDim SURFACE_DIM,
    surface_container: SurfaceContainer SURFACE_CONTAINER,
    surface_container_high: SurfaceContainerHigh SURFACE_CONTAINER_HIGH,
    surface_container_highest: SurfaceContainerHighest SURFACE_CONTAINER_HIGHEST,
    surface_container_low: SurfaceContainerLow SURFACE_CONTAINER_LOW,
    surface_container_lowest: SurfaceContainerLowest SURFACE_CONTAINER_LOWEST,
    primary_fixed: PrimaryFixed PRIMARY_FIXED,
    primary_fixed_dim: PrimaryFixedDim PRIMARY_FIXED_DIM,
    on_primary_fixed: OnPrimaryFixed ON_PRIMARY_FIXED,
    on_primary_fixed_variant: OnPrimaryFixedVariant ON_PRIMARY_FIXED_VARIANT,
    secondary_fixed: SecondaryFixed SECONDARY_FIXED,
    secondary_fixed_dim: SecondaryFixedDim SECONDARY_FIXED_DIM,
    on_secondary_fixed: OnSecondaryFixed ON_SECONDARY_FIXED,
    on_secondary_fixed_variant: OnSecondaryFixedVariant ON_SECONDARY_FIXED_VARIANT,
    tertiary_fixed: TertiaryFixed TERTIARY_FIXED,
    tertiary_fixed_dim: TertiaryFixedDim TERTIARY_FIXED_DIM,
    on_tertiary_fixed: OnTertiaryFixed ON_TERTIARY_FIXED,
    on_tertiary_fixed_variant: OnTertiaryFixedVariant ON_TERTIARY_FIXED_VARIANT,
}

impl ColorScheme {
    pub const fn expressive_light() -> Self {
        Self {
            on_primary_container: Color::argb(palette::PRIMARY30),
            on_secondary_container: Color::argb(palette::SECONDARY30),
            on_tertiary_container: Color::argb(palette::TERTIARY30),
            on_error_container: Color::argb(palette::ERROR30),
            ..Self::light()
        }
    }

    pub fn from_seed(seed: Color, dark: bool) -> Self {
        let source = Hct::from_argb(seed.to_argb());
        let (style, spec) = (Variant::TonalSpot, SpecVersion::Spec2025);
        Self::dynamic(&DynamicScheme::new(source, style, dark, 0.0, Platform::Phone, spec))
    }

    pub fn is_dark(&self) -> bool {
        self.surface.luminance() < 0.5
    }

    pub fn content_for(&self, background: Color) -> Option<Color> {
        let surfaces = [
            self.surface,
            self.surface_bright,
            self.surface_container,
            self.surface_container_high,
            self.surface_container_highest,
            self.surface_container_low,
            self.surface_container_lowest,
            self.surface_dim,
        ];
        let pairs = [
            (self.primary, self.on_primary),
            (self.secondary, self.on_secondary),
            (self.tertiary, self.on_tertiary),
            (self.background, self.on_background),
            (self.error, self.on_error),
            (self.primary_container, self.on_primary_container),
            (self.secondary_container, self.on_secondary_container),
            (self.tertiary_container, self.on_tertiary_container),
            (self.error_container, self.on_error_container),
            (self.inverse_surface, self.inverse_on_surface),
            (self.surface, self.on_surface),
            (self.surface_variant, self.on_surface_variant),
        ];
        let fixed = [
            (self.primary_fixed, self.on_primary_fixed),
            (self.primary_fixed_dim, self.on_primary_fixed),
            (self.secondary_fixed, self.on_secondary_fixed),
            (self.secondary_fixed_dim, self.on_secondary_fixed),
            (self.tertiary_fixed, self.on_tertiary_fixed),
            (self.tertiary_fixed_dim, self.on_tertiary_fixed),
        ];
        let find = |pairs: &[(Color, Color)]| {
            pairs.iter().find(|(color, _)| *color == background).map(|(_, on)| *on)
        };
        find(&pairs)
            .or_else(|| surfaces.contains(&background).then_some(self.on_surface))
            .or_else(|| find(&fixed))
    }

    pub fn surface_at(&self, elevation: f32) -> Color {
        if elevation == 0.0 {
            return self.surface;
        }
        let alpha = (4.5 * (elevation + 1.0).ln() + 2.0) / 100.0;
        self.surface_tint.with_alpha(alpha).over(self.surface)
    }
}
