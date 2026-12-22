macro_rules! roles {
    ($($(#[$attribute:meta])* $role:ident = $name:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Role {
            $($(#[$attribute])* $role,)*
        }

        impl Role {
            pub const ALL: [Self; [$($name),*].len()] = [$(Self::$role),*];

            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$role => $name,)*
                }
            }
        }
    };
}

roles! {
    PrimaryPaletteKeyColor = "primary_palette_key_color",
    SecondaryPaletteKeyColor = "secondary_palette_key_color",
    TertiaryPaletteKeyColor = "tertiary_palette_key_color",
    NeutralPaletteKeyColor = "neutral_palette_key_color",
    NeutralVariantPaletteKeyColor = "neutral_variant_palette_key_color",
    ErrorPaletteKeyColor = "error_palette_key_color",

    Background = "background",
    OnBackground = "on_background",
    Surface = "surface",
    SurfaceDim = "surface_dim",
    SurfaceBright = "surface_bright",
    SurfaceContainerLowest = "surface_container_lowest",
    SurfaceContainerLow = "surface_container_low",
    SurfaceContainer = "surface_container",
    SurfaceContainerHigh = "surface_container_high",
    SurfaceContainerHighest = "surface_container_highest",
    OnSurface = "on_surface",
    SurfaceVariant = "surface_variant",
    OnSurfaceVariant = "on_surface_variant",
    Outline = "outline",
    OutlineVariant = "outline_variant",
    InverseSurface = "inverse_surface",
    InverseOnSurface = "inverse_on_surface",
    Shadow = "shadow",
    Scrim = "scrim",
    SurfaceTint = "surface_tint",

    Primary = "primary",
    PrimaryDim = "primary_dim",
    OnPrimary = "on_primary",
    PrimaryContainer = "primary_container",
    OnPrimaryContainer = "on_primary_container",
    PrimaryFixed = "primary_fixed",
    PrimaryFixedDim = "primary_fixed_dim",
    OnPrimaryFixed = "on_primary_fixed",
    OnPrimaryFixedVariant = "on_primary_fixed_variant",
    InversePrimary = "inverse_primary",

    Secondary = "secondary",
    SecondaryDim = "secondary_dim",
    OnSecondary = "on_secondary",
    SecondaryContainer = "secondary_container",
    OnSecondaryContainer = "on_secondary_container",
    SecondaryFixed = "secondary_fixed",
    SecondaryFixedDim = "secondary_fixed_dim",
    OnSecondaryFixed = "on_secondary_fixed",
    OnSecondaryFixedVariant = "on_secondary_fixed_variant",

    Tertiary = "tertiary",
    TertiaryDim = "tertiary_dim",
    OnTertiary = "on_tertiary",
    TertiaryContainer = "tertiary_container",
    OnTertiaryContainer = "on_tertiary_container",
    TertiaryFixed = "tertiary_fixed",
    TertiaryFixedDim = "tertiary_fixed_dim",
    OnTertiaryFixed = "on_tertiary_fixed",
    OnTertiaryFixedVariant = "on_tertiary_fixed_variant",

    Error = "error",
    ErrorDim = "error_dim",
    OnError = "on_error",
    ErrorContainer = "error_container",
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
