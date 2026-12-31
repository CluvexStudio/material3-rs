use material3_color::{DynamicScheme, Hct, Platform, Role, SpecVersion, Variant};
use material3_tokens::{ColorKey, color_dark, color_light, palette};
use material3_ui::Color;

macro_rules! scheme {
    ($($(#[$doc:meta])* $field:ident: $key:ident $token:ident,)*) => {
        /// The colors of a theme, named after their roles.
        ///
        /// Every color for containers has a counterpart that starts with `on_` and is readable on
        /// it.
        ///
        /// # Examples
        ///
        /// ```
        /// # use material3_components::*;
        /// # use material3_ui::*;
        /// # fn example(ui: &mut Ui<'_>) {
        /// let colors = ColorScheme {
        ///     primary: Color::rgb(0x00696e),
        ///     on_primary: Color::WHITE,
        ///     ..ColorScheme::from_seed(Color::rgb(0x00897e), false)
        /// };
        /// Theme::new(colors).show(ui, |ui| ui.text("Hello"));
        /// # }
        /// ```
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct ColorScheme {
            $($(#[$doc])* pub $field: Color,)*
        }

        impl ColorScheme {
            /// Returns the baseline light scheme.
            pub const fn light() -> Self {
                Self { $($field: Color::argb(color_light::$token),)* }
            }

            /// Returns the baseline dark scheme.
            pub const fn dark() -> Self {
                Self { $($field: Color::argb(color_dark::$token),)* }
            }

            /// Returns the color for a color token.
            pub fn get(&self, key: ColorKey) -> Color {
                match key {
                    $(ColorKey::$key => self.$field,)*
                }
            }

            /// Creates a scheme by calling `color` once for every role.
            pub fn from_fn(mut color: impl FnMut(ColorKey) -> Color) -> Self {
                Self { $($field: color(ColorKey::$key),)* }
            }

            /// Creates a scheme from a [`DynamicScheme`], which offers more options than
            /// [`ColorScheme::from_seed`].
            pub fn dynamic(scheme: &DynamicScheme) -> Self {
                Self { $($field: Color::argb(scheme.color(Role::$key)),)* }
            }
        }
    };
}

scheme! {
    /// The main color, for the most important elements, such as filled buttons.
    primary: Primary PRIMARY,
    /// The color of content on [`primary`](Self::primary).
    on_primary: OnPrimary ON_PRIMARY,
    /// The softer variant of the main color, for containers that should stand out.
    primary_container: PrimaryContainer PRIMARY_CONTAINER,
    /// The color of content on [`primary_container`](Self::primary_container).
    on_primary_container: OnPrimaryContainer ON_PRIMARY_CONTAINER,
    /// The main color for elements on [`inverse_surface`](Self::inverse_surface).
    inverse_primary: InversePrimary INVERSE_PRIMARY,
    /// The second color, for less important elements.
    secondary: Secondary SECONDARY,
    /// The color of content on [`secondary`](Self::secondary).
    on_secondary: OnSecondary ON_SECONDARY,
    /// The softer variant of the second color, for example for tonal buttons.
    secondary_container: SecondaryContainer SECONDARY_CONTAINER,
    /// The color of content on [`secondary_container`](Self::secondary_container).
    on_secondary_container: OnSecondaryContainer ON_SECONDARY_CONTAINER,
    /// The third color, for accents that contrast with the other two.
    tertiary: Tertiary TERTIARY,
    /// The color of content on [`tertiary`](Self::tertiary).
    on_tertiary: OnTertiary ON_TERTIARY,
    /// The softer variant of the third color.
    tertiary_container: TertiaryContainer TERTIARY_CONTAINER,
    /// The color of content on [`tertiary_container`](Self::tertiary_container).
    on_tertiary_container: OnTertiaryContainer ON_TERTIARY_CONTAINER,
    /// The color behind scrollable content.
    background: Background BACKGROUND,
    /// The color of content on [`background`](Self::background).
    on_background: OnBackground ON_BACKGROUND,
    /// The color of surfaces, such as the background of a screen.
    surface: Surface SURFACE,
    /// The color of content on [`surface`](Self::surface) and on the surface containers.
    on_surface: OnSurface ON_SURFACE,
    /// A variant of the surface color that differs more from the background.
    surface_variant: SurfaceVariant SURFACE_VARIANT,
    /// The color of less important content on surfaces, such as supporting text.
    on_surface_variant: OnSurfaceVariant ON_SURFACE_VARIANT,
    /// The color that tints raised surfaces in [`ColorScheme::surface_at`].
    surface_tint: SurfaceTint SURFACE_TINT,
    /// The surface color with inverted brightness, for example for snackbars.
    inverse_surface: InverseSurface INVERSE_SURFACE,
    /// The color of content on [`inverse_surface`](Self::inverse_surface).
    inverse_on_surface: InverseOnSurface INVERSE_ON_SURFACE,
    /// The color of errors, for example in text fields.
    error: Error ERROR,
    /// The color of content on [`error`](Self::error).
    on_error: OnError ON_ERROR,
    /// The softer variant of the error color.
    error_container: ErrorContainer ERROR_CONTAINER,
    /// The color of content on [`error_container`](Self::error_container).
    on_error_container: OnErrorContainer ON_ERROR_CONTAINER,
    /// The color of borders that have to be noticeable, such as those of text fields.
    outline: Outline OUTLINE,
    /// The color of decorative borders, such as dividers.
    outline_variant: OutlineVariant OUTLINE_VARIANT,
    /// The color that covers the content behind dialogs and sheets.
    scrim: Scrim SCRIM,
    /// A surface color that is bright in both the light and the dark scheme.
    surface_bright: SurfaceBright SURFACE_BRIGHT,
    /// A surface color that is dim in both the light and the dark scheme.
    surface_dim: SurfaceDim SURFACE_DIM,
    /// The color of containers on a surface, such as menus.
    surface_container: SurfaceContainer SURFACE_CONTAINER,
    /// The color of containers that stand out more, such as dialogs.
    surface_container_high: SurfaceContainerHigh SURFACE_CONTAINER_HIGH,
    /// The color of containers that stand out most, such as filled cards.
    surface_container_highest: SurfaceContainerHighest SURFACE_CONTAINER_HIGHEST,
    /// The color of containers that stand out less, such as elevated cards.
    surface_container_low: SurfaceContainerLow SURFACE_CONTAINER_LOW,
    /// The color of containers that stand out least.
    surface_container_lowest: SurfaceContainerLowest SURFACE_CONTAINER_LOWEST,
    /// A container color that is meant to be the same in the light and the dark scheme.
    primary_fixed: PrimaryFixed PRIMARY_FIXED,
    /// A stronger variant of [`primary_fixed`](Self::primary_fixed).
    primary_fixed_dim: PrimaryFixedDim PRIMARY_FIXED_DIM,
    /// The color of content on [`primary_fixed`](Self::primary_fixed).
    on_primary_fixed: OnPrimaryFixed ON_PRIMARY_FIXED,
    /// The color of less important content on [`primary_fixed`](Self::primary_fixed).
    on_primary_fixed_variant: OnPrimaryFixedVariant ON_PRIMARY_FIXED_VARIANT,
    /// A container color that is meant to be the same in the light and the dark scheme.
    secondary_fixed: SecondaryFixed SECONDARY_FIXED,
    /// A stronger variant of [`secondary_fixed`](Self::secondary_fixed).
    secondary_fixed_dim: SecondaryFixedDim SECONDARY_FIXED_DIM,
    /// The color of content on [`secondary_fixed`](Self::secondary_fixed).
    on_secondary_fixed: OnSecondaryFixed ON_SECONDARY_FIXED,
    /// The color of less important content on [`secondary_fixed`](Self::secondary_fixed).
    on_secondary_fixed_variant: OnSecondaryFixedVariant ON_SECONDARY_FIXED_VARIANT,
    /// A container color that is meant to be the same in the light and the dark scheme.
    tertiary_fixed: TertiaryFixed TERTIARY_FIXED,
    /// A stronger variant of [`tertiary_fixed`](Self::tertiary_fixed).
    tertiary_fixed_dim: TertiaryFixedDim TERTIARY_FIXED_DIM,
    /// The color of content on [`tertiary_fixed`](Self::tertiary_fixed).
    on_tertiary_fixed: OnTertiaryFixed ON_TERTIARY_FIXED,
    /// The color of less important content on [`tertiary_fixed`](Self::tertiary_fixed).
    on_tertiary_fixed_variant: OnTertiaryFixedVariant ON_TERTIARY_FIXED_VARIANT,
}

impl ColorScheme {
    /// Returns the light scheme of Material 3 Expressive, with more colorful content on containers.
    pub const fn expressive_light() -> Self {
        Self {
            on_primary_container: Color::argb(palette::PRIMARY30),
            on_secondary_container: Color::argb(palette::SECONDARY30),
            on_tertiary_container: Color::argb(palette::TERTIARY30),
            on_error_container: Color::argb(palette::ERROR30),
            ..Self::light()
        }
    }

    /// Creates a light or a dark scheme whose colors all follow from `seed`.
    pub fn from_seed(seed: Color, dark: bool) -> Self {
        let source = Hct::from_argb(seed.to_argb());
        let (style, spec) = (Variant::TonalSpot, SpecVersion::Spec2025);
        Self::dynamic(&DynamicScheme::new(source, style, dark, 0.0, Platform::Phone, spec))
    }

    /// Returns whether the surface color is dark.
    pub fn is_dark(&self) -> bool {
        self.surface.luminance() < 0.5
    }

    /// Returns the color for content on `background`, or `None` if it is not a color of this
    /// scheme.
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

    /// Returns the surface color for a height in dp. The higher the surface, the stronger its tint.
    pub fn surface_at(&self, elevation: f32) -> Color {
        if elevation == 0.0 {
            return self.surface;
        }
        let alpha = (4.5 * (elevation + 1.0).ln() + 2.0) / 100.0;
        self.surface_tint.with_alpha(alpha).over(self.surface)
    }
}
