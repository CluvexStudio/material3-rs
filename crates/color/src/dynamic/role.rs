macro_rules! roles {
    ($($(#[$attribute:meta])* $role:ident = $name:literal,)*) => {
        /// The purpose of a color in a user interface.
        ///
        /// Every color for containers has one for the text and the icons on them. Its name begins with
        /// `On`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Role {
            $($(#[$attribute])* $role,)*
        }

        impl Role {
            /// All roles in the order of their declaration.
            pub const ALL: [Self; [$($name),*].len()] = [$(Self::$role),*];

            /// Returns the name in the style of the Material guidelines, such as `on_primary`.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$role => $name,)*
                }
            }
        }
    };
}

roles! {
    /// The key color of the primary palette.
    PrimaryPaletteKeyColor = "primary_palette_key_color",
    /// The key color of the secondary palette.
    SecondaryPaletteKeyColor = "secondary_palette_key_color",
    /// The key color of the tertiary palette.
    TertiaryPaletteKeyColor = "tertiary_palette_key_color",
    /// The key color of the neutral palette.
    NeutralPaletteKeyColor = "neutral_palette_key_color",
    /// The key color of the neutral variant palette.
    NeutralVariantPaletteKeyColor = "neutral_variant_palette_key_color",
    /// The key color of the error palette.
    ErrorPaletteKeyColor = "error_palette_key_color",

    /// The background of the whole screen.
    Background = "background",
    /// Text and icons on [`Background`](Self::Background).
    OnBackground = "on_background",
    /// The usual color of pages, bars and other large areas.
    Surface = "surface",
    /// The darkest surface.
    SurfaceDim = "surface_dim",
    /// The lightest surface.
    SurfaceBright = "surface_bright",
    /// Containers with the least emphasis.
    SurfaceContainerLowest = "surface_container_lowest",
    /// Containers with little emphasis.
    SurfaceContainerLow = "surface_container_low",
    /// Containers such as menus and navigation bars.
    SurfaceContainer = "surface_container",
    /// Containers with more emphasis, such as dialogs.
    SurfaceContainerHigh = "surface_container_high",
    /// Containers with the most emphasis, such as filled cards.
    SurfaceContainerHighest = "surface_container_highest",
    /// Text and icons on every surface.
    OnSurface = "on_surface",
    /// A surface that stands out from [`Surface`](Self::Surface).
    SurfaceVariant = "surface_variant",
    /// Text and icons with less emphasis on every surface.
    OnSurfaceVariant = "on_surface_variant",
    /// Borders that have to be seen, such as those of text fields.
    Outline = "outline",
    /// Decorative lines, such as dividers.
    OutlineVariant = "outline_variant",
    /// Containers that contrast with the surfaces around them, such as snackbars.
    InverseSurface = "inverse_surface",
    /// Text and icons on [`InverseSurface`](Self::InverseSurface).
    InverseOnSurface = "inverse_on_surface",
    /// Shadows. It is black in every scheme.
    Shadow = "shadow",
    /// The cover of everything behind a modal component. It is black in every scheme.
    Scrim = "scrim",
    /// The tint of raised surfaces.
    SurfaceTint = "surface_tint",

    /// The most noticeable components, such as filled buttons.
    Primary = "primary",
    /// A dimmer version of [`Primary`](Self::Primary).
    PrimaryDim = "primary_dim",
    /// Text and icons on [`Primary`](Self::Primary).
    OnPrimary = "on_primary",
    /// Noticeable containers, such as floating action buttons.
    PrimaryContainer = "primary_container",
    /// Text and icons on [`PrimaryContainer`](Self::PrimaryContainer).
    OnPrimaryContainer = "on_primary_container",
    /// Like [`PrimaryContainer`](Self::PrimaryContainer), but for both light and dark schemes.
    PrimaryFixed = "primary_fixed",
    /// A stronger version of [`PrimaryFixed`](Self::PrimaryFixed).
    PrimaryFixedDim = "primary_fixed_dim",
    /// Text and icons on [`PrimaryFixed`](Self::PrimaryFixed).
    OnPrimaryFixed = "on_primary_fixed",
    /// Text and icons with less emphasis on [`PrimaryFixed`](Self::PrimaryFixed).
    OnPrimaryFixedVariant = "on_primary_fixed_variant",
    /// Actions on [`InverseSurface`](Self::InverseSurface), such as the button of a snackbar.
    InversePrimary = "inverse_primary",

    /// Less noticeable components.
    Secondary = "secondary",
    /// A dimmer version of [`Secondary`](Self::Secondary).
    SecondaryDim = "secondary_dim",
    /// Text and icons on [`Secondary`](Self::Secondary).
    OnSecondary = "on_secondary",
    /// Containers with less emphasis, such as tonal buttons.
    SecondaryContainer = "secondary_container",
    /// Text and icons on [`SecondaryContainer`](Self::SecondaryContainer).
    OnSecondaryContainer = "on_secondary_container",
    /// Like [`SecondaryContainer`](Self::SecondaryContainer), but for both light and dark schemes.
    SecondaryFixed = "secondary_fixed",
    /// A stronger version of [`SecondaryFixed`](Self::SecondaryFixed).
    SecondaryFixedDim = "secondary_fixed_dim",
    /// Text and icons on [`SecondaryFixed`](Self::SecondaryFixed).
    OnSecondaryFixed = "on_secondary_fixed",
    /// Text and icons with less emphasis on [`SecondaryFixed`](Self::SecondaryFixed).
    OnSecondaryFixedVariant = "on_secondary_fixed_variant",

    /// Components that contrast with the primary and secondary colors.
    Tertiary = "tertiary",
    /// A dimmer version of [`Tertiary`](Self::Tertiary).
    TertiaryDim = "tertiary_dim",
    /// Text and icons on [`Tertiary`](Self::Tertiary).
    OnTertiary = "on_tertiary",
    /// Containers that contrast with those of the other accents.
    TertiaryContainer = "tertiary_container",
    /// Text and icons on [`TertiaryContainer`](Self::TertiaryContainer).
    OnTertiaryContainer = "on_tertiary_container",
    /// Like [`TertiaryContainer`](Self::TertiaryContainer), but for both light and dark schemes.
    TertiaryFixed = "tertiary_fixed",
    /// A stronger version of [`TertiaryFixed`](Self::TertiaryFixed).
    TertiaryFixedDim = "tertiary_fixed_dim",
    /// Text and icons on [`TertiaryFixed`](Self::TertiaryFixed).
    OnTertiaryFixed = "on_tertiary_fixed",
    /// Text and icons with less emphasis on [`TertiaryFixed`](Self::TertiaryFixed).
    OnTertiaryFixedVariant = "on_tertiary_fixed_variant",

    /// Errors, such as the border of an invalid text field.
    Error = "error",
    /// A dimmer version of [`Error`](Self::Error).
    ErrorDim = "error_dim",
    /// Text and icons on [`Error`](Self::Error).
    OnError = "on_error",
    /// Containers of error messages.
    ErrorContainer = "error_container",
    /// Text and icons on [`ErrorContainer`](Self::ErrorContainer).
    OnErrorContainer = "on_error_container",
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Accent {
    Primary,
    Secondary,
    Tertiary,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Base,
    Dim,
    On,
    Container,
    OnContainer,
    Fixed,
    FixedDim,
    OnFixed,
    OnFixedVariant,
}

impl Accent {
    pub(super) const ALL: [Self; 4] = [Self::Primary, Self::Secondary, Self::Tertiary, Self::Error];

    pub(super) const fn role(self, part: Part) -> Role {
        Role::ALL[self.first_role() as usize + part as usize]
    }

    const fn first_role(self) -> Role {
        match self {
            Self::Primary => Role::Primary,
            Self::Secondary => Role::Secondary,
            Self::Tertiary => Role::Tertiary,
            Self::Error => Role::Error,
        }
    }
}

impl Role {
    pub(super) const KEY_COLORS: usize = Self::Background as usize;

    pub(super) fn accent(self) -> Option<(Accent, Part)> {
        const PARTS: [Part; 9] = [
            Part::Base,
            Part::Dim,
            Part::On,
            Part::Container,
            Part::OnContainer,
            Part::Fixed,
            Part::FixedDim,
            Part::OnFixed,
            Part::OnFixedVariant,
        ];
        Accent::ALL.into_iter().find_map(|accent| {
            let offset = (self as usize).checked_sub(accent.first_role() as usize)?;
            Some((accent, *PARTS.get(offset)?))
        })
    }
}
