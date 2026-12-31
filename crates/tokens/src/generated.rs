/// The role of a color in a color scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ColorKey {
    /// The background of the whole screen.
    Background,
    /// Errors, such as the border of an invalid text field.
    Error,
    /// Containers of error messages.
    ErrorContainer,
    /// Text and icons on [`InverseSurface`](Self::InverseSurface).
    InverseOnSurface,
    /// Actions on [`InverseSurface`](Self::InverseSurface), such as the button of a snackbar.
    InversePrimary,
    /// Containers that contrast with the surfaces around them, such as snackbars.
    InverseSurface,
    /// Text and icons on [`Background`](Self::Background).
    OnBackground,
    /// Text and icons on [`Error`](Self::Error).
    OnError,
    /// Text and icons on [`ErrorContainer`](Self::ErrorContainer).
    OnErrorContainer,
    /// Text and icons on [`Primary`](Self::Primary).
    OnPrimary,
    /// Text and icons on [`PrimaryContainer`](Self::PrimaryContainer).
    OnPrimaryContainer,
    /// Text and icons on [`PrimaryFixed`](Self::PrimaryFixed).
    OnPrimaryFixed,
    /// Text and icons with less emphasis on [`PrimaryFixed`](Self::PrimaryFixed).
    OnPrimaryFixedVariant,
    /// Text and icons on [`Secondary`](Self::Secondary).
    OnSecondary,
    /// Text and icons on [`SecondaryContainer`](Self::SecondaryContainer).
    OnSecondaryContainer,
    /// Text and icons on [`SecondaryFixed`](Self::SecondaryFixed).
    OnSecondaryFixed,
    /// Text and icons with less emphasis on [`SecondaryFixed`](Self::SecondaryFixed).
    OnSecondaryFixedVariant,
    /// Text and icons on every surface.
    OnSurface,
    /// Text and icons with less emphasis on every surface.
    OnSurfaceVariant,
    /// Text and icons on [`Tertiary`](Self::Tertiary).
    OnTertiary,
    /// Text and icons on [`TertiaryContainer`](Self::TertiaryContainer).
    OnTertiaryContainer,
    /// Text and icons on [`TertiaryFixed`](Self::TertiaryFixed).
    OnTertiaryFixed,
    /// Text and icons with less emphasis on [`TertiaryFixed`](Self::TertiaryFixed).
    OnTertiaryFixedVariant,
    /// Borders that have to be seen, such as those of text fields.
    Outline,
    /// Decorative lines, such as dividers.
    OutlineVariant,
    /// The most noticeable components, such as filled buttons.
    Primary,
    /// Noticeable containers, such as floating action buttons.
    PrimaryContainer,
    /// Like [`PrimaryContainer`](Self::PrimaryContainer), but for both light and dark schemes.
    PrimaryFixed,
    /// A stronger version of [`PrimaryFixed`](Self::PrimaryFixed).
    PrimaryFixedDim,
    /// The cover of everything behind a modal component. It is black in every scheme.
    Scrim,
    /// Less noticeable components.
    Secondary,
    /// Containers with less emphasis, such as tonal buttons.
    SecondaryContainer,
    /// Like [`SecondaryContainer`](Self::SecondaryContainer), but for both light and dark schemes.
    SecondaryFixed,
    /// A stronger version of [`SecondaryFixed`](Self::SecondaryFixed).
    SecondaryFixedDim,
    /// The usual color of pages, bars and other large areas.
    Surface,
    /// The lightest surface.
    SurfaceBright,
    /// Containers such as menus and navigation bars.
    SurfaceContainer,
    /// Containers with more emphasis, such as dialogs.
    SurfaceContainerHigh,
    /// Containers with the most emphasis, such as filled cards.
    SurfaceContainerHighest,
    /// Containers with little emphasis.
    SurfaceContainerLow,
    /// Containers with the least emphasis.
    SurfaceContainerLowest,
    /// The darkest surface.
    SurfaceDim,
    /// The tint of raised surfaces.
    SurfaceTint,
    /// A surface that stands out from [`Surface`](Self::Surface).
    SurfaceVariant,
    /// Components that contrast with the primary and secondary colors.
    Tertiary,
    /// Containers that contrast with those of the other accents.
    TertiaryContainer,
    /// Like [`TertiaryContainer`](Self::TertiaryContainer), but for both light and dark schemes.
    TertiaryFixed,
    /// A stronger version of [`TertiaryFixed`](Self::TertiaryFixed).
    TertiaryFixedDim,
}

impl ColorKey {
    /// All variants in the order of their declaration.
    pub const ALL: [ColorKey; 48] = [
        ColorKey::Background,
        ColorKey::Error,
        ColorKey::ErrorContainer,
        ColorKey::InverseOnSurface,
        ColorKey::InversePrimary,
        ColorKey::InverseSurface,
        ColorKey::OnBackground,
        ColorKey::OnError,
        ColorKey::OnErrorContainer,
        ColorKey::OnPrimary,
        ColorKey::OnPrimaryContainer,
        ColorKey::OnPrimaryFixed,
        ColorKey::OnPrimaryFixedVariant,
        ColorKey::OnSecondary,
        ColorKey::OnSecondaryContainer,
        ColorKey::OnSecondaryFixed,
        ColorKey::OnSecondaryFixedVariant,
        ColorKey::OnSurface,
        ColorKey::OnSurfaceVariant,
        ColorKey::OnTertiary,
        ColorKey::OnTertiaryContainer,
        ColorKey::OnTertiaryFixed,
        ColorKey::OnTertiaryFixedVariant,
        ColorKey::Outline,
        ColorKey::OutlineVariant,
        ColorKey::Primary,
        ColorKey::PrimaryContainer,
        ColorKey::PrimaryFixed,
        ColorKey::PrimaryFixedDim,
        ColorKey::Scrim,
        ColorKey::Secondary,
        ColorKey::SecondaryContainer,
        ColorKey::SecondaryFixed,
        ColorKey::SecondaryFixedDim,
        ColorKey::Surface,
        ColorKey::SurfaceBright,
        ColorKey::SurfaceContainer,
        ColorKey::SurfaceContainerHigh,
        ColorKey::SurfaceContainerHighest,
        ColorKey::SurfaceContainerLow,
        ColorKey::SurfaceContainerLowest,
        ColorKey::SurfaceDim,
        ColorKey::SurfaceTint,
        ColorKey::SurfaceVariant,
        ColorKey::Tertiary,
        ColorKey::TertiaryContainer,
        ColorKey::TertiaryFixed,
        ColorKey::TertiaryFixedDim,
    ];
}

/// The roundness of corners in the shape scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ShapeKey {
    /// Corners of 48 dp.
    CornerExtraExtraLarge,
    /// Corners of 28 dp.
    CornerExtraLarge,
    /// Corners of 32 dp.
    CornerExtraLargeIncreased,
    /// Corners of 28, 28, 0, 0 dp.
    CornerExtraLargeTop,
    /// Corners of 4 dp.
    CornerExtraSmall,
    /// Corners of 4, 4, 0, 0 dp.
    CornerExtraSmallTop,
    /// Round ends.
    CornerFull,
    /// Corners of 16 dp.
    CornerLarge,
    /// Corners of 0, 16, 16, 0 dp.
    CornerLargeEnd,
    /// Corners of 20 dp.
    CornerLargeIncreased,
    /// Corners of 16, 0, 0, 16 dp.
    CornerLargeStart,
    /// Corners of 16, 16, 0, 0 dp.
    CornerLargeTop,
    /// Corners of 12 dp.
    CornerMedium,
    /// Sharp corners.
    CornerNone,
    /// Corners of 8 dp.
    CornerSmall,
}

impl ShapeKey {
    /// All variants in the order of their declaration.
    pub const ALL: [ShapeKey; 15] = [
        ShapeKey::CornerExtraExtraLarge,
        ShapeKey::CornerExtraLarge,
        ShapeKey::CornerExtraLargeIncreased,
        ShapeKey::CornerExtraLargeTop,
        ShapeKey::CornerExtraSmall,
        ShapeKey::CornerExtraSmallTop,
        ShapeKey::CornerFull,
        ShapeKey::CornerLarge,
        ShapeKey::CornerLargeEnd,
        ShapeKey::CornerLargeIncreased,
        ShapeKey::CornerLargeStart,
        ShapeKey::CornerLargeTop,
        ShapeKey::CornerMedium,
        ShapeKey::CornerNone,
        ShapeKey::CornerSmall,
    ];
}

/// A text style of the type scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TypeKey {
    /// 16 sp in lines of 24 sp, with the weight 400.
    BodyLarge,
    /// 14 sp in lines of 20 sp, with the weight 400.
    BodyMedium,
    /// 12 sp in lines of 16 sp, with the weight 400.
    BodySmall,
    /// 57 sp in lines of 64 sp, with the weight 400.
    DisplayLarge,
    /// 45 sp in lines of 52 sp, with the weight 400.
    DisplayMedium,
    /// 36 sp in lines of 44 sp, with the weight 400.
    DisplaySmall,
    /// 32 sp in lines of 40 sp, with the weight 400.
    HeadlineLarge,
    /// 28 sp in lines of 36 sp, with the weight 400.
    HeadlineMedium,
    /// 24 sp in lines of 32 sp, with the weight 400.
    HeadlineSmall,
    /// 14 sp in lines of 20 sp, with the weight 500.
    LabelLarge,
    /// 12 sp in lines of 16 sp, with the weight 500.
    LabelMedium,
    /// 11 sp in lines of 16 sp, with the weight 500.
    LabelSmall,
    /// 22 sp in lines of 28 sp, with the weight 400.
    TitleLarge,
    /// 16 sp in lines of 24 sp, with the weight 500.
    TitleMedium,
    /// 14 sp in lines of 20 sp, with the weight 500.
    TitleSmall,
    /// 16 sp in lines of 24 sp, with the weight 500.
    BodyLargeEmphasized,
    /// 14 sp in lines of 20 sp, with the weight 500.
    BodyMediumEmphasized,
    /// 12 sp in lines of 16 sp, with the weight 500.
    BodySmallEmphasized,
    /// 57 sp in lines of 64 sp, with the weight 500.
    DisplayLargeEmphasized,
    /// 45 sp in lines of 52 sp, with the weight 500.
    DisplayMediumEmphasized,
    /// 36 sp in lines of 44 sp, with the weight 500.
    DisplaySmallEmphasized,
    /// 32 sp in lines of 40 sp, with the weight 500.
    HeadlineLargeEmphasized,
    /// 28 sp in lines of 36 sp, with the weight 500.
    HeadlineMediumEmphasized,
    /// 24 sp in lines of 32 sp, with the weight 500.
    HeadlineSmallEmphasized,
    /// 14 sp in lines of 20 sp, with the weight 700.
    LabelLargeEmphasized,
    /// 12 sp in lines of 16 sp, with the weight 700.
    LabelMediumEmphasized,
    /// 11 sp in lines of 16 sp, with the weight 700.
    LabelSmallEmphasized,
    /// 22 sp in lines of 28 sp, with the weight 500.
    TitleLargeEmphasized,
    /// 16 sp in lines of 24 sp, with the weight 700.
    TitleMediumEmphasized,
    /// 14 sp in lines of 20 sp, with the weight 700.
    TitleSmallEmphasized,
}

impl TypeKey {
    /// All variants in the order of their declaration.
    pub const ALL: [TypeKey; 30] = [
        TypeKey::BodyLarge,
        TypeKey::BodyMedium,
        TypeKey::BodySmall,
        TypeKey::DisplayLarge,
        TypeKey::DisplayMedium,
        TypeKey::DisplaySmall,
        TypeKey::HeadlineLarge,
        TypeKey::HeadlineMedium,
        TypeKey::HeadlineSmall,
        TypeKey::LabelLarge,
        TypeKey::LabelMedium,
        TypeKey::LabelSmall,
        TypeKey::TitleLarge,
        TypeKey::TitleMedium,
        TypeKey::TitleSmall,
        TypeKey::BodyLargeEmphasized,
        TypeKey::BodyMediumEmphasized,
        TypeKey::BodySmallEmphasized,
        TypeKey::DisplayLargeEmphasized,
        TypeKey::DisplayMediumEmphasized,
        TypeKey::DisplaySmallEmphasized,
        TypeKey::HeadlineLargeEmphasized,
        TypeKey::HeadlineMediumEmphasized,
        TypeKey::HeadlineSmallEmphasized,
        TypeKey::LabelLargeEmphasized,
        TypeKey::LabelMediumEmphasized,
        TypeKey::LabelSmallEmphasized,
        TypeKey::TitleLargeEmphasized,
        TypeKey::TitleMediumEmphasized,
        TypeKey::TitleSmallEmphasized,
    ];
}

/// The kind of a movement in the motion scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MotionKey {
    /// The usual change of colors and opacity. It never overshoots.
    DefaultEffects,
    /// The usual movement of positions, sizes and shapes.
    DefaultSpatial,
    /// Changes of colors and opacity in small components.
    FastEffects,
    /// Movements of small components, such as switches.
    FastSpatial,
    /// Changes of colors and opacity that fill the screen.
    SlowEffects,
    /// Movements that fill the screen.
    SlowSpatial,
}

impl MotionKey {
    /// All variants in the order of their declaration.
    pub const ALL: [MotionKey; 6] = [
        MotionKey::DefaultEffects,
        MotionKey::DefaultSpatial,
        MotionKey::FastEffects,
        MotionKey::FastSpatial,
        MotionKey::SlowEffects,
        MotionKey::SlowSpatial,
    ];
}

/// `AppBarLargeFlexibleTokens` in Compose.
pub mod app_bar_large_flexible {
    /// `SubtitleFont`: [`TypeKey::TitleMedium`](super::TypeKey::TitleMedium).
    pub const SUBTITLE_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    /// `TitleFont`: [`TypeKey::DisplaySmall`](super::TypeKey::DisplaySmall).
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::DisplaySmall;
    /// `ContainerHeight`: 120 dp.
    pub const CONTAINER_HEIGHT: f32 = 120.0;
    /// `LargeContainerHeight`: 152 dp.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 152.0;
}

/// `AppBarLargeTokens` in Compose.
pub mod app_bar_large {
    /// `TitleFont`: [`TypeKey::HeadlineMedium`](super::TypeKey::HeadlineMedium).
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::HeadlineMedium;
    /// `ContainerHeight`: 152 dp.
    pub const CONTAINER_HEIGHT: f32 = 152.0;
}

/// `AppBarMediumFlexibleTokens` in Compose.
pub mod app_bar_medium_flexible {
    /// `SubtitleFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const SUBTITLE_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `TitleFont`: [`TypeKey::HeadlineMedium`](super::TypeKey::HeadlineMedium).
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::HeadlineMedium;
    /// `ContainerHeight`: 112 dp.
    pub const CONTAINER_HEIGHT: f32 = 112.0;
    /// `LargeContainerHeight`: 136 dp.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 136.0;
}

/// `AppBarMediumTokens` in Compose.
pub mod app_bar_medium {
    /// `TitleFont`: [`TypeKey::HeadlineSmall`](super::TypeKey::HeadlineSmall).
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::HeadlineSmall;
    /// `ContainerHeight`: 112 dp.
    pub const CONTAINER_HEIGHT: f32 = 112.0;
}

/// `AppBarSmallTokens` in Compose.
pub mod app_bar_small {
    /// `SearchContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SEARCH_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `SearchLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const SEARCH_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `SubtitleFont`: [`TypeKey::LabelMedium`](super::TypeKey::LabelMedium).
    pub const SUBTITLE_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    /// `TitleFont`: [`TypeKey::TitleLarge`](super::TypeKey::TitleLarge).
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::TitleLarge;
    /// `ContainerHeight`: 64 dp.
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    /// `SearchContainerHeight`: 56 dp.
    pub const SEARCH_CONTAINER_HEIGHT: f32 = 56.0;
}

/// `AppBarTokens` in Compose.
pub mod app_bar {
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `LeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `OnScrollContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const ON_SCROLL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `SearchContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const SEARCH_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `SearchLabelColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SEARCH_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SearchOnScrollContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const SEARCH_ON_SCROLL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `SubtitleColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUBTITLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `TitleColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TITLE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `AvatarSize`: 32 dp.
    pub const AVATAR_SIZE: f32 = 32.0;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `IconButtonSpace`: 0 dp.
    pub const ICON_BUTTON_SPACE: f32 = super::measurement::SPACE0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `LeadingSpace`: 4 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE50;
    /// `OnScrollContainerElevation`: 3 dp.
    pub const ON_SCROLL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `SearchLeadingSpace`: 8 dp.
    pub const SEARCH_LEADING_SPACE: f32 = super::measurement::SPACE100;
    /// `SearchTrailingSpace`: 8 dp.
    pub const SEARCH_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    /// `TrailingSpace`: 4 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE50;
}

/// `AssistChipTokens` in Compose.
pub mod assist_chip {
    /// `ContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DraggedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const DRAGGED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DraggedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ElevatedContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const ELEVATED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ElevatedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ELEVATED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatDisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FLAT_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatFocusOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FLAT_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const FLAT_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `FocusIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `IconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `LabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `PressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DraggedContainerElevation`: 8 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ElevatedContainerElevation`: 1 dp.
    pub const ELEVATED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ElevatedDisabledContainerElevation`: 0 dp.
    pub const ELEVATED_DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ElevatedDisabledContainerOpacity`: 0.12.
    pub const ELEVATED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    /// `ElevatedFocusContainerElevation`: 1 dp.
    pub const ELEVATED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ElevatedHoverContainerElevation`: 3 dp.
    pub const ELEVATED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `ElevatedPressedContainerElevation`: 1 dp.
    pub const ELEVATED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `FlatContainerElevation`: 0 dp.
    pub const FLAT_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatDisabledOutlineOpacity`: 0.12.
    pub const FLAT_DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `FlatOutlineWidth`: 1 dp.
    pub const FLAT_OUTLINE_WIDTH: f32 = 1.0;
    /// `IconSize`: 18 dp.
    pub const ICON_SIZE: f32 = 18.0;
}

/// `BadgeTokens` in Compose.
pub mod badge {
    /// `Color`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const COLOR: super::ColorKey = super::ColorKey::Error;
    /// `LargeColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const LARGE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `LargeLabelTextColor`: [`ColorKey::OnError`](super::ColorKey::OnError).
    pub const LARGE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnError;
    /// `LargeLabelTextFont`: [`TypeKey::LabelSmall`](super::TypeKey::LabelSmall).
    pub const LARGE_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    /// `LargeShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const LARGE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `Shape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `LargeSize`: 16 dp.
    pub const LARGE_SIZE: f32 = 16.0;
    /// `Size`: 6 dp.
    pub const SIZE: f32 = 6.0;
}

/// `BaselineButtonTokens` in Compose.
pub mod baseline_button {
    /// `ContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `FocusedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `IconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `LabelText`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `LabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `LabelTextSelectedColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const LABEL_TEXT_SELECTED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `LabelTextUnselectedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_TEXT_UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `PressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `UnselectedContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `UnselectedFocusedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `DisabledContainerElevation`: 0 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `FocusedContainerElevation`: 0 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `IconLabelSpace`: 8 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    /// `IconSize`: 20 dp.
    pub const ICON_SIZE: f32 = 20.0;
    /// `LeadingSpace`: 24 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE300;
    /// `PressedContainerElevation`: 0 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `TrailingSpace`: 24 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

/// `BottomAppBarTokens` in Compose.
pub mod bottom_app_bar {
    /// `ContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ContainerElevation`: 3 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `ContainerHeight`: 80 dp.
    pub const CONTAINER_HEIGHT: f32 = 80.0;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
}

/// `ButtonLargeTokens` in Compose.
pub mod button_large {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `LabelText`: [`TypeKey::HeadlineSmall`](super::TypeKey::HeadlineSmall).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::HeadlineSmall;
    /// `PressedContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 96 dp.
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    /// `IconLabelSpace`: 12 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE150;
    /// `IconSize`: 32 dp.
    pub const ICON_SIZE: f32 = 32.0;
    /// `LeadingSpace`: 48 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE600;
    /// `OutlinedOutlineWidth`: 2 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 2.0;
    /// `TrailingSpace`: 48 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE600;
}

/// `ButtonMediumTokens` in Compose.
pub mod button_medium {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `LabelText`: [`TypeKey::TitleMedium`](super::TypeKey::TitleMedium).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::TitleMedium;
    /// `PressedContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `IconLabelSpace`: 8 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `LeadingSpace`: 24 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE300;
    /// `OutlinedOutlineWidth`: 1 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    /// `TrailingSpace`: 24 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

/// `ButtonSmallTokens` in Compose.
pub mod button_small {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `LabelText`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `PressedContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `IconLabelSpace`: 8 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    /// `IconSize`: 20 dp.
    pub const ICON_SIZE: f32 = 20.0;
    /// `LeadingSpace`: 16 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `OutlinedOutlineWidth`: 1 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    /// `TrailingSpace`: 16 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `ButtonXLargeTokens` in Compose.
pub mod button_x_large {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `LabelText`: [`TypeKey::HeadlineLarge`](super::TypeKey::HeadlineLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::HeadlineLarge;
    /// `PressedContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 136 dp.
    pub const CONTAINER_HEIGHT: f32 = 136.0;
    /// `IconLabelSpace`: 16 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    /// `IconSize`: 40 dp.
    pub const ICON_SIZE: f32 = 40.0;
    /// `LeadingSpace`: 64 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE800;
    /// `OutlinedOutlineWidth`: 3 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 3.0;
    /// `TrailingSpace`: 64 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE800;
}

/// `ButtonXSmallTokens` in Compose.
pub mod button_x_small {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `LabelText`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `PressedContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `IconLabelSpace`: 4 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    /// `IconSize`: 20 dp.
    pub const ICON_SIZE: f32 = 20.0;
    /// `LeadingSpace`: 12 dp.
    pub const LEADING_SPACE: f32 = 12.0;
    /// `OutlinedOutlineWidth`: 1 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    /// `TrailingSpace`: 12 dp.
    pub const TRAILING_SPACE: f32 = 12.0;
}

/// `CheckboxTokens` in Compose.
pub mod checkbox {
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `SelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedDisabledIconColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const SELECTED_DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `SelectedErrorContainerColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const SELECTED_ERROR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `SelectedErrorFocusContainerColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const SELECTED_ERROR_FOCUS_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `SelectedErrorFocusIconColor`: [`ColorKey::OnError`](super::ColorKey::OnError).
    pub const SELECTED_ERROR_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    /// `SelectedErrorHoverContainerColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const SELECTED_ERROR_HOVER_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `SelectedErrorHoverIconColor`: [`ColorKey::OnError`](super::ColorKey::OnError).
    pub const SELECTED_ERROR_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    /// `SelectedErrorIconColor`: [`ColorKey::OnError`](super::ColorKey::OnError).
    pub const SELECTED_ERROR_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    /// `SelectedErrorPressedContainerColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const SELECTED_ERROR_PRESSED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `SelectedErrorPressedIconColor`: [`ColorKey::OnError`](super::ColorKey::OnError).
    pub const SELECTED_ERROR_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    /// `SelectedFocusContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_FOCUS_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoverContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_HOVER_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedHoverIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_PRESSED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedPressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `StateLayerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `UnselectedDisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedErrorFocusOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const UNSELECTED_ERROR_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `UnselectedErrorHoverOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const UNSELECTED_ERROR_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `UnselectedErrorOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const UNSELECTED_ERROR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `UnselectedErrorPressedOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const UNSELECTED_ERROR_PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `UnselectedFocusOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedHoverOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedOutlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ContainerShape`: corners of 2 dp.
    pub const CONTAINER_SHAPE: [f32; 4] = [2.0; 4];
    /// `ContainerSize`: 18 dp.
    pub const CONTAINER_SIZE: f32 = 18.0;
    /// `IconSize`: 18 dp.
    pub const ICON_SIZE: f32 = 18.0;
    /// `SelectedDisabledContainerOpacity`: 0.38.
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `SelectedDisabledContainerOutlineWidth`: 0 dp.
    pub const SELECTED_DISABLED_CONTAINER_OUTLINE_WIDTH: f32 = 0.0;
    /// `SelectedFocusOutlineWidth`: 0 dp.
    pub const SELECTED_FOCUS_OUTLINE_WIDTH: f32 = 0.0;
    /// `SelectedHoverOutlineWidth`: 0 dp.
    pub const SELECTED_HOVER_OUTLINE_WIDTH: f32 = 0.0;
    /// `SelectedOutlineWidth`: 0 dp.
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    /// `SelectedPressedOutlineWidth`: 0 dp.
    pub const SELECTED_PRESSED_OUTLINE_WIDTH: f32 = 0.0;
    /// `StateLayerSize`: 40 dp.
    pub const STATE_LAYER_SIZE: f32 = 40.0;
    /// `UnselectedDisabledContainerOpacity`: 0.38.
    pub const UNSELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `UnselectedDisabledOutlineWidth`: 2 dp.
    pub const UNSELECTED_DISABLED_OUTLINE_WIDTH: f32 = 2.0;
    /// `UnselectedFocusOutlineWidth`: 2 dp.
    pub const UNSELECTED_FOCUS_OUTLINE_WIDTH: f32 = 2.0;
    /// `UnselectedHoverOutlineWidth`: 2 dp.
    pub const UNSELECTED_HOVER_OUTLINE_WIDTH: f32 = 2.0;
    /// `UnselectedOutlineWidth`: 2 dp.
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 2.0;
    /// `UnselectedPressedOutlineWidth`: 2 dp.
    pub const UNSELECTED_PRESSED_OUTLINE_WIDTH: f32 = 2.0;
}

/// `ChipsTokens` in Compose.
pub mod chips {
    /// `AvatarShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusedIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUSED_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `LabelText`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `PressedShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `PressedShapeMotion`: [`MotionKey::FastSpatial`](super::MotionKey::FastSpatial).
    pub const PRESSED_SHAPE_MOTION: super::MotionKey = super::MotionKey::FastSpatial;
    /// `SelectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `SelectedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `SelectedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedDisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const UNSELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `UnselectedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `AvatarSize`: 24 dp.
    pub const AVATAR_SIZE: f32 = 24.0;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DraggedContainerElevation`: 8 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `FilterPaddingLeading`: 16 dp.
    pub const FILTER_PADDING_LEADING: f32 = super::measurement::SPACE200;
    /// `FilterPaddingTrailing`: 16 dp.
    pub const FILTER_PADDING_TRAILING: f32 = super::measurement::SPACE200;
    /// `GapHorizontal`: 4 dp.
    pub const GAP_HORIZONTAL: f32 = super::measurement::SPACE50;
    /// `Height`: 32 dp.
    pub const HEIGHT: f32 = 32.0;
    /// `InputPaddingLeading`: 12 dp.
    pub const INPUT_PADDING_LEADING: f32 = super::measurement::SPACE150;
    /// `InputPaddingTrailing`: 12 dp.
    pub const INPUT_PADDING_TRAILING: f32 = super::measurement::SPACE150;
    /// `LeadingIconSize`: 18 dp.
    pub const LEADING_ICON_SIZE: f32 = 18.0;
    /// `PaddingBottom`: 6 dp.
    pub const PADDING_BOTTOM: f32 = super::measurement::SPACE75;
    /// `PaddingLeadingWithAvatar`: 4 dp.
    pub const PADDING_LEADING_WITH_AVATAR: f32 = super::measurement::SPACE50;
    /// `PaddingLeadingWithLeadingIcon`: 8 dp.
    pub const PADDING_LEADING_WITH_LEADING_ICON: f32 = super::measurement::SPACE100;
    /// `PaddingTop`: 6 dp.
    pub const PADDING_TOP: f32 = super::measurement::SPACE75;
    /// `PaddingTrailing`: 8 dp.
    pub const PADDING_TRAILING: f32 = super::measurement::SPACE100;
    /// `SelectedDisabledContainerOpacity`: 0.12.
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    /// `SelectedOutlineWidth`: 0 dp.
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    /// `TrailingIconSize`: 18 dp.
    pub const TRAILING_ICON_SIZE: f32 = 18.0;
    /// `UnselectedDisabledOutlineOpacity`: 0.1.
    pub const UNSELECTED_DISABLED_OUTLINE_OPACITY: f32 = 0.1;
    /// `UnselectedOutlineWidth`: 1 dp.
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
}

/// `CircularProgressIndicatorTokens` in Compose.
pub mod circular_progress_indicator {
    /// `ActiveThickness`: 4 dp.
    pub const ACTIVE_THICKNESS: f32 = 4.0;
    /// `ActiveWaveAmplitude`: 1.6 dp.
    pub const ACTIVE_WAVE_AMPLITUDE: f32 = 1.6;
    /// `ActiveWaveWavelength`: 15 dp.
    pub const ACTIVE_WAVE_WAVELENGTH: f32 = 15.0;
    /// `LargeSize`: 48 dp.
    pub const LARGE_SIZE: f32 = 48.0;
    /// `Size`: 40 dp.
    pub const SIZE: f32 = 40.0;
    /// `TrackActiveSpace`: 4 dp.
    pub const TRACK_ACTIVE_SPACE: f32 = super::measurement::SPACE50;
    /// `TrackThickness`: 4 dp.
    pub const TRACK_THICKNESS: f32 = 4.0;
}

/// `ColorDarkTokens` in Compose.
pub mod color_dark {
    /// `Background`: `0xFF141218`.
    pub const BACKGROUND: u32 = super::palette::NEUTRAL6;
    /// `Error`: `0xFFF2B8B5`.
    pub const ERROR: u32 = super::palette::ERROR80;
    /// `ErrorContainer`: `0xFF8C1D18`.
    pub const ERROR_CONTAINER: u32 = super::palette::ERROR30;
    /// `InverseOnSurface`: `0xFF322F35`.
    pub const INVERSE_ON_SURFACE: u32 = super::palette::NEUTRAL20;
    /// `InversePrimary`: `0xFF6750A4`.
    pub const INVERSE_PRIMARY: u32 = super::palette::PRIMARY40;
    /// `InverseSurface`: `0xFFE6E0E9`.
    pub const INVERSE_SURFACE: u32 = super::palette::NEUTRAL90;
    /// `OnBackground`: `0xFFE6E0E9`.
    pub const ON_BACKGROUND: u32 = super::palette::NEUTRAL90;
    /// `OnError`: `0xFF601410`.
    pub const ON_ERROR: u32 = super::palette::ERROR20;
    /// `OnErrorContainer`: `0xFFF9DEDC`.
    pub const ON_ERROR_CONTAINER: u32 = super::palette::ERROR90;
    /// `OnPrimary`: `0xFF381E72`.
    pub const ON_PRIMARY: u32 = super::palette::PRIMARY20;
    /// `OnPrimaryContainer`: `0xFFEADDFF`.
    pub const ON_PRIMARY_CONTAINER: u32 = super::palette::PRIMARY90;
    /// `OnPrimaryFixed`: `0xFF21005D`.
    pub const ON_PRIMARY_FIXED: u32 = super::palette::PRIMARY10;
    /// `OnPrimaryFixedVariant`: `0xFF4F378B`.
    pub const ON_PRIMARY_FIXED_VARIANT: u32 = super::palette::PRIMARY30;
    /// `OnSecondary`: `0xFF332D41`.
    pub const ON_SECONDARY: u32 = super::palette::SECONDARY20;
    /// `OnSecondaryContainer`: `0xFFE8DEF8`.
    pub const ON_SECONDARY_CONTAINER: u32 = super::palette::SECONDARY90;
    /// `OnSecondaryFixed`: `0xFF1D192B`.
    pub const ON_SECONDARY_FIXED: u32 = super::palette::SECONDARY10;
    /// `OnSecondaryFixedVariant`: `0xFF4A4458`.
    pub const ON_SECONDARY_FIXED_VARIANT: u32 = super::palette::SECONDARY30;
    /// `OnSurface`: `0xFFE6E0E9`.
    pub const ON_SURFACE: u32 = super::palette::NEUTRAL90;
    /// `OnSurfaceVariant`: `0xFFCAC4D0`.
    pub const ON_SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT80;
    /// `OnTertiary`: `0xFF492532`.
    pub const ON_TERTIARY: u32 = super::palette::TERTIARY20;
    /// `OnTertiaryContainer`: `0xFFFFD8E4`.
    pub const ON_TERTIARY_CONTAINER: u32 = super::palette::TERTIARY90;
    /// `OnTertiaryFixed`: `0xFF31111D`.
    pub const ON_TERTIARY_FIXED: u32 = super::palette::TERTIARY10;
    /// `OnTertiaryFixedVariant`: `0xFF633B48`.
    pub const ON_TERTIARY_FIXED_VARIANT: u32 = super::palette::TERTIARY30;
    /// `Outline`: `0xFF938F99`.
    pub const OUTLINE: u32 = super::palette::NEUTRAL_VARIANT60;
    /// `OutlineVariant`: `0xFF49454F`.
    pub const OUTLINE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT30;
    /// `Primary`: `0xFFD0BCFF`.
    pub const PRIMARY: u32 = super::palette::PRIMARY80;
    /// `PrimaryContainer`: `0xFF4F378B`.
    pub const PRIMARY_CONTAINER: u32 = super::palette::PRIMARY30;
    /// `PrimaryFixed`: `0xFFEADDFF`.
    pub const PRIMARY_FIXED: u32 = super::palette::PRIMARY90;
    /// `PrimaryFixedDim`: `0xFFD0BCFF`.
    pub const PRIMARY_FIXED_DIM: u32 = super::palette::PRIMARY80;
    /// `Scrim`: `0xFF000000`.
    pub const SCRIM: u32 = super::palette::NEUTRAL0;
    /// `Secondary`: `0xFFCCC2DC`.
    pub const SECONDARY: u32 = super::palette::SECONDARY80;
    /// `SecondaryContainer`: `0xFF4A4458`.
    pub const SECONDARY_CONTAINER: u32 = super::palette::SECONDARY30;
    /// `SecondaryFixed`: `0xFFE8DEF8`.
    pub const SECONDARY_FIXED: u32 = super::palette::SECONDARY90;
    /// `SecondaryFixedDim`: `0xFFCCC2DC`.
    pub const SECONDARY_FIXED_DIM: u32 = super::palette::SECONDARY80;
    /// `Surface`: `0xFF141218`.
    pub const SURFACE: u32 = super::palette::NEUTRAL6;
    /// `SurfaceBright`: `0xFF3B383E`.
    pub const SURFACE_BRIGHT: u32 = super::palette::NEUTRAL24;
    /// `SurfaceContainer`: `0xFF211F26`.
    pub const SURFACE_CONTAINER: u32 = super::palette::NEUTRAL12;
    /// `SurfaceContainerHigh`: `0xFF2B2930`.
    pub const SURFACE_CONTAINER_HIGH: u32 = super::palette::NEUTRAL17;
    /// `SurfaceContainerHighest`: `0xFF36343B`.
    pub const SURFACE_CONTAINER_HIGHEST: u32 = super::palette::NEUTRAL22;
    /// `SurfaceContainerLow`: `0xFF1D1B20`.
    pub const SURFACE_CONTAINER_LOW: u32 = super::palette::NEUTRAL10;
    /// `SurfaceContainerLowest`: `0xFF0F0D13`.
    pub const SURFACE_CONTAINER_LOWEST: u32 = super::palette::NEUTRAL4;
    /// `SurfaceDim`: `0xFF141218`.
    pub const SURFACE_DIM: u32 = super::palette::NEUTRAL6;
    /// `SurfaceTint`: `0xFFD0BCFF`.
    pub const SURFACE_TINT: u32 = PRIMARY;
    /// `SurfaceVariant`: `0xFF49454F`.
    pub const SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT30;
    /// `Tertiary`: `0xFFEFB8C8`.
    pub const TERTIARY: u32 = super::palette::TERTIARY80;
    /// `TertiaryContainer`: `0xFF633B48`.
    pub const TERTIARY_CONTAINER: u32 = super::palette::TERTIARY30;
    /// `TertiaryFixed`: `0xFFFFD8E4`.
    pub const TERTIARY_FIXED: u32 = super::palette::TERTIARY90;
    /// `TertiaryFixedDim`: `0xFFEFB8C8`.
    pub const TERTIARY_FIXED_DIM: u32 = super::palette::TERTIARY80;
}

/// `ColorLightTokens` in Compose.
pub mod color_light {
    /// `Background`: `0xFFFEF7FF`.
    pub const BACKGROUND: u32 = super::palette::NEUTRAL98;
    /// `Error`: `0xFFB3261E`.
    pub const ERROR: u32 = super::palette::ERROR40;
    /// `ErrorContainer`: `0xFFF9DEDC`.
    pub const ERROR_CONTAINER: u32 = super::palette::ERROR90;
    /// `InverseOnSurface`: `0xFFF5EFF7`.
    pub const INVERSE_ON_SURFACE: u32 = super::palette::NEUTRAL95;
    /// `InversePrimary`: `0xFFD0BCFF`.
    pub const INVERSE_PRIMARY: u32 = super::palette::PRIMARY80;
    /// `InverseSurface`: `0xFF322F35`.
    pub const INVERSE_SURFACE: u32 = super::palette::NEUTRAL20;
    /// `OnBackground`: `0xFF1D1B20`.
    pub const ON_BACKGROUND: u32 = super::palette::NEUTRAL10;
    /// `OnError`: `0xFFFFFFFF`.
    pub const ON_ERROR: u32 = super::palette::ERROR100;
    /// `OnErrorContainer`: `0xFF410E0B`.
    pub const ON_ERROR_CONTAINER: u32 = super::palette::ERROR10;
    /// `OnPrimary`: `0xFFFFFFFF`.
    pub const ON_PRIMARY: u32 = super::palette::PRIMARY100;
    /// `OnPrimaryContainer`: `0xFF21005D`.
    pub const ON_PRIMARY_CONTAINER: u32 = super::palette::PRIMARY10;
    /// `OnPrimaryFixed`: `0xFF21005D`.
    pub const ON_PRIMARY_FIXED: u32 = super::palette::PRIMARY10;
    /// `OnPrimaryFixedVariant`: `0xFF4F378B`.
    pub const ON_PRIMARY_FIXED_VARIANT: u32 = super::palette::PRIMARY30;
    /// `OnSecondary`: `0xFFFFFFFF`.
    pub const ON_SECONDARY: u32 = super::palette::SECONDARY100;
    /// `OnSecondaryContainer`: `0xFF1D192B`.
    pub const ON_SECONDARY_CONTAINER: u32 = super::palette::SECONDARY10;
    /// `OnSecondaryFixed`: `0xFF1D192B`.
    pub const ON_SECONDARY_FIXED: u32 = super::palette::SECONDARY10;
    /// `OnSecondaryFixedVariant`: `0xFF4A4458`.
    pub const ON_SECONDARY_FIXED_VARIANT: u32 = super::palette::SECONDARY30;
    /// `OnSurface`: `0xFF1D1B20`.
    pub const ON_SURFACE: u32 = super::palette::NEUTRAL10;
    /// `OnSurfaceVariant`: `0xFF49454F`.
    pub const ON_SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT30;
    /// `OnTertiary`: `0xFFFFFFFF`.
    pub const ON_TERTIARY: u32 = super::palette::TERTIARY100;
    /// `OnTertiaryContainer`: `0xFF31111D`.
    pub const ON_TERTIARY_CONTAINER: u32 = super::palette::TERTIARY10;
    /// `OnTertiaryFixed`: `0xFF31111D`.
    pub const ON_TERTIARY_FIXED: u32 = super::palette::TERTIARY10;
    /// `OnTertiaryFixedVariant`: `0xFF633B48`.
    pub const ON_TERTIARY_FIXED_VARIANT: u32 = super::palette::TERTIARY30;
    /// `Outline`: `0xFF79747E`.
    pub const OUTLINE: u32 = super::palette::NEUTRAL_VARIANT50;
    /// `OutlineVariant`: `0xFFCAC4D0`.
    pub const OUTLINE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT80;
    /// `Primary`: `0xFF6750A4`.
    pub const PRIMARY: u32 = super::palette::PRIMARY40;
    /// `PrimaryContainer`: `0xFFEADDFF`.
    pub const PRIMARY_CONTAINER: u32 = super::palette::PRIMARY90;
    /// `PrimaryFixed`: `0xFFEADDFF`.
    pub const PRIMARY_FIXED: u32 = super::palette::PRIMARY90;
    /// `PrimaryFixedDim`: `0xFFD0BCFF`.
    pub const PRIMARY_FIXED_DIM: u32 = super::palette::PRIMARY80;
    /// `Scrim`: `0xFF000000`.
    pub const SCRIM: u32 = super::palette::NEUTRAL0;
    /// `Secondary`: `0xFF625B71`.
    pub const SECONDARY: u32 = super::palette::SECONDARY40;
    /// `SecondaryContainer`: `0xFFE8DEF8`.
    pub const SECONDARY_CONTAINER: u32 = super::palette::SECONDARY90;
    /// `SecondaryFixed`: `0xFFE8DEF8`.
    pub const SECONDARY_FIXED: u32 = super::palette::SECONDARY90;
    /// `SecondaryFixedDim`: `0xFFCCC2DC`.
    pub const SECONDARY_FIXED_DIM: u32 = super::palette::SECONDARY80;
    /// `Surface`: `0xFFFEF7FF`.
    pub const SURFACE: u32 = super::palette::NEUTRAL98;
    /// `SurfaceBright`: `0xFFFEF7FF`.
    pub const SURFACE_BRIGHT: u32 = super::palette::NEUTRAL98;
    /// `SurfaceContainer`: `0xFFF3EDF7`.
    pub const SURFACE_CONTAINER: u32 = super::palette::NEUTRAL94;
    /// `SurfaceContainerHigh`: `0xFFECE6F0`.
    pub const SURFACE_CONTAINER_HIGH: u32 = super::palette::NEUTRAL92;
    /// `SurfaceContainerHighest`: `0xFFE6E0E9`.
    pub const SURFACE_CONTAINER_HIGHEST: u32 = super::palette::NEUTRAL90;
    /// `SurfaceContainerLow`: `0xFFF7F2FA`.
    pub const SURFACE_CONTAINER_LOW: u32 = super::palette::NEUTRAL96;
    /// `SurfaceContainerLowest`: `0xFFFFFFFF`.
    pub const SURFACE_CONTAINER_LOWEST: u32 = super::palette::NEUTRAL100;
    /// `SurfaceDim`: `0xFFDED8E1`.
    pub const SURFACE_DIM: u32 = super::palette::NEUTRAL87;
    /// `SurfaceTint`: `0xFF6750A4`.
    pub const SURFACE_TINT: u32 = PRIMARY;
    /// `SurfaceVariant`: `0xFFE7E0EC`.
    pub const SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT90;
    /// `Tertiary`: `0xFF7D5260`.
    pub const TERTIARY: u32 = super::palette::TERTIARY40;
    /// `TertiaryContainer`: `0xFFFFD8E4`.
    pub const TERTIARY_CONTAINER: u32 = super::palette::TERTIARY90;
    /// `TertiaryFixed`: `0xFFFFD8E4`.
    pub const TERTIARY_FIXED: u32 = super::palette::TERTIARY90;
    /// `TertiaryFixedDim`: `0xFFEFB8C8`.
    pub const TERTIARY_FIXED_DIM: u32 = super::palette::TERTIARY80;
}

/// `ConnectedButtonGroupSmallTokens` in Compose.
pub mod connected_button_group_small {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `BetweenSpace`: 2 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `InnerCornerCornerSize`: 8 dp.
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    /// `PressedInnerCornerCornerSize`: 4 dp.
    pub const PRESSED_INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    /// `SelectedInnerCornerCornerSizePercent`: 50.
    pub const SELECTED_INNER_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

/// `DateInputModalTokens` in Compose.
pub mod date_input_modal {
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ContainerHeight`: 512 dp.
    pub const CONTAINER_HEIGHT: f32 = 512.0;
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `ContainerSurfaceTintLayerColor`: [`ColorKey::SurfaceTint`](super::ColorKey::SurfaceTint).
    pub const CONTAINER_SURFACE_TINT_LAYER_COLOR: super::ColorKey = super::ColorKey::SurfaceTint;
    /// `ContainerWidth`: 328 dp.
    pub const CONTAINER_WIDTH: f32 = 328.0;
    /// `HeaderContainerHeight`: 120 dp.
    pub const HEADER_CONTAINER_HEIGHT: f32 = 120.0;
    /// `HeaderContainerWidth`: 328 dp.
    pub const HEADER_CONTAINER_WIDTH: f32 = 328.0;
    /// `HeaderHeadlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADER_HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeaderHeadlineFont`: [`TypeKey::HeadlineLarge`](super::TypeKey::HeadlineLarge).
    pub const HEADER_HEADLINE_FONT: super::TypeKey = super::TypeKey::HeadlineLarge;
    /// `HeaderSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeaderSupportingTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const HEADER_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
}

/// `DatePickerModalTokens` in Compose.
pub mod date_picker_modal {
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHigh`](super::ColorKey::SurfaceContainerHigh).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `DateContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const DATE_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `DateLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const DATE_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `DateSelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const DATE_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DateSelectedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const DATE_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `DateStateLayerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const DATE_STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `DateTodayContainerOutlineColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const DATE_TODAY_CONTAINER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DateTodayLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const DATE_TODAY_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DateUnselectedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DATE_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HeaderHeadlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADER_HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeaderHeadlineFont`: [`TypeKey::HeadlineLarge`](super::TypeKey::HeadlineLarge).
    pub const HEADER_HEADLINE_FONT: super::TypeKey = super::TypeKey::HeadlineLarge;
    /// `HeaderSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeaderSupportingTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const HEADER_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `RangeSelectionActiveIndicatorContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `RangeSelectionActiveIndicatorContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `RangeSelectionContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const RANGE_SELECTION_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `RangeSelectionHeaderHeadlineFont`: [`TypeKey::TitleLarge`](super::TypeKey::TitleLarge).
    pub const RANGE_SELECTION_HEADER_HEADLINE_FONT: super::TypeKey = super::TypeKey::TitleLarge;
    /// `RangeSelectionMonthSubheadColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const RANGE_SELECTION_MONTH_SUBHEAD_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `RangeSelectionMonthSubheadFont`: [`TypeKey::TitleSmall`](super::TypeKey::TitleSmall).
    pub const RANGE_SELECTION_MONTH_SUBHEAD_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    /// `SelectionDateInRangeRangeLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTION_DATE_IN_RANGE_RANGE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `WeekdaysLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const WEEKDAYS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `WeekdaysLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const WEEKDAYS_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `YearLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const YEAR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `YearSelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const YEAR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `YearSelectedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const YEAR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `YearStateLayerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const YEAR_STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `YearUnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const YEAR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ContainerHeight`: 568 dp.
    pub const CONTAINER_HEIGHT: f32 = 568.0;
    /// `ContainerWidth`: 360 dp.
    pub const CONTAINER_WIDTH: f32 = 360.0;
    /// `DateContainerHeight`: 40 dp.
    pub const DATE_CONTAINER_HEIGHT: f32 = 40.0;
    /// `DateContainerWidth`: 40 dp.
    pub const DATE_CONTAINER_WIDTH: f32 = 40.0;
    /// `DateStateLayerHeight`: 40 dp.
    pub const DATE_STATE_LAYER_HEIGHT: f32 = 40.0;
    /// `DateStateLayerWidth`: 40 dp.
    pub const DATE_STATE_LAYER_WIDTH: f32 = 40.0;
    /// `DateTodayContainerOutlineWidth`: 1 dp.
    pub const DATE_TODAY_CONTAINER_OUTLINE_WIDTH: f32 = 1.0;
    /// `HeaderContainerHeight`: 120 dp.
    pub const HEADER_CONTAINER_HEIGHT: f32 = 120.0;
    /// `HeaderContainerWidth`: 360 dp.
    pub const HEADER_CONTAINER_WIDTH: f32 = 360.0;
    /// `RangeSelectionActiveIndicatorContainerHeight`: 40 dp.
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_HEIGHT: f32 = 40.0;
    /// `RangeSelectionContainerElevation`: 0 dp.
    pub const RANGE_SELECTION_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `RangeSelectionHeaderContainerHeight`: 128 dp.
    pub const RANGE_SELECTION_HEADER_CONTAINER_HEIGHT: f32 = 128.0;
    /// `YearContainerHeight`: 36 dp.
    pub const YEAR_CONTAINER_HEIGHT: f32 = 36.0;
    /// `YearContainerWidth`: 72 dp.
    pub const YEAR_CONTAINER_WIDTH: f32 = 72.0;
    /// `YearStateLayerHeight`: 36 dp.
    pub const YEAR_STATE_LAYER_HEIGHT: f32 = 36.0;
    /// `YearStateLayerWidth`: 72 dp.
    pub const YEAR_STATE_LAYER_WIDTH: f32 = 72.0;
}

/// `DialogTokens` in Compose.
pub mod dialog {
    /// `ActionFocusLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActionHoverLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActionLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActionLabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const ACTION_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ActionPressedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHigh`](super::ColorKey::SurfaceContainerHigh).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `HeadlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HeadlineFont`: [`TypeKey::HeadlineSmall`](super::TypeKey::HeadlineSmall).
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::HeadlineSmall;
    /// `IconColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `SupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingTextFont`: [`TypeKey::BodyMedium`](super::TypeKey::BodyMedium).
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
}

/// `DividerTokens` in Compose.
pub mod divider {
    /// `Color`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `Thickness`: 1 dp.
    pub const THICKNESS: f32 = 1.0;
}

/// `DockedToolbarTokens` in Compose.
pub mod docked_toolbar {
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ContainerHeight`: 64 dp.
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    /// `ContainerLeadingSpace`: 16 dp.
    pub const CONTAINER_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `ContainerMaxSpacing`: 32 dp.
    pub const CONTAINER_MAX_SPACING: f32 = 32.0;
    /// `ContainerMinSpacing`: 4 dp.
    pub const CONTAINER_MIN_SPACING: f32 = 4.0;
    /// `ContainerTrailingSpace`: 16 dp.
    pub const CONTAINER_TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `DragHandleTokens` in Compose.
pub mod drag_handle {
    /// `Color`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `DraggedColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DRAGGED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DraggedShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const DRAGGED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `PressedColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `PressedShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `Shape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerWidth`: 24 dp.
    pub const CONTAINER_WIDTH: f32 = 24.0;
    /// `DraggedElevation`: 0 dp.
    pub const DRAGGED_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DraggedHeight`: 52 dp.
    pub const DRAGGED_HEIGHT: f32 = 52.0;
    /// `DraggedWidth`: 12 dp.
    pub const DRAGGED_WIDTH: f32 = 12.0;
    /// `Elevation`: 0 dp.
    pub const ELEVATION: f32 = super::elevation::LEVEL0;
    /// `Height`: 48 dp.
    pub const HEIGHT: f32 = 48.0;
    /// `PressedElevation`: 0 dp.
    pub const PRESSED_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `PressedHeight`: 52 dp.
    pub const PRESSED_HEIGHT: f32 = 52.0;
    /// `PressedWidth`: 12 dp.
    pub const PRESSED_WIDTH: f32 = 12.0;
    /// `Width`: 4 dp.
    pub const WIDTH: f32 = 4.0;
}

/// `ElevatedButtonTokens` in Compose.
pub mod elevated_button {
    /// `ContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HoveredIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HoveredLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `IconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `LabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `UnselectedContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `UnselectedFocusedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedFocusedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedHoveredIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedHoveredLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedPressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerElevation`: 1 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `DisabledContainerElevation`: 0 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `FocusedContainerElevation`: 1 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `HoveredContainerElevation`: 3 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `PressedContainerElevation`: 1 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
}

/// `ElevatedCardTokens` in Compose.
pub mod elevated_card {
    /// `ContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `DisabledContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `IconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerElevation`: 1 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `DisabledContainerElevation`: 1 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `DisabledContainerOpacity`: 0.38.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `DraggedContainerElevation`: 8 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `FocusContainerElevation`: 1 dp.
    pub const FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `HoverContainerElevation`: 3 dp.
    pub const HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `PressedContainerElevation`: 1 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
}

/// `ElevationTokens` in Compose.
pub mod elevation {
    /// `Level0`: 0 dp.
    pub const LEVEL0: f32 = 0.0;
    /// `Level1`: 1 dp.
    pub const LEVEL1: f32 = 1.0;
    /// `Level2`: 3 dp.
    pub const LEVEL2: f32 = 3.0;
    /// `Level3`: 6 dp.
    pub const LEVEL3: f32 = 6.0;
    /// `Level4`: 8 dp.
    pub const LEVEL4: f32 = 8.0;
    /// `Level5`: 12 dp.
    pub const LEVEL5: f32 = 12.0;
}

/// `ExpandedListTokens` in Compose.
pub mod expanded_list {
    /// `CollapsedItemTrailingIconContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const COLLAPSED_ITEM_TRAILING_ICON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `CollapsedItemTrailingIconIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const COLLAPSED_ITEM_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ExpandedItemContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const EXPANDED_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ExpandedItemSegmentedContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const EXPANDED_ITEM_SEGMENTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ExpandedItemTrailingIconContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const EXPANDED_ITEM_TRAILING_ICON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ExpandedItemTrailingIconIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const EXPANDED_ITEM_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TrailingIconShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const TRAILING_ICON_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
}

/// `ExpressiveMotionTokens` in Compose.
pub mod expressive_motion {
    /// `SpringDefaultEffectsDamping`: 1.
    pub const SPRING_DEFAULT_EFFECTS_DAMPING: f32 = 1.0;
    /// `SpringDefaultEffectsStiffness`: 1600.
    pub const SPRING_DEFAULT_EFFECTS_STIFFNESS: f32 = 1600.0;
    /// `SpringDefaultSpatialDamping`: 0.8.
    pub const SPRING_DEFAULT_SPATIAL_DAMPING: f32 = 0.8;
    /// `SpringDefaultSpatialStiffness`: 380.
    pub const SPRING_DEFAULT_SPATIAL_STIFFNESS: f32 = 380.0;
    /// `SpringFastEffectsDamping`: 1.
    pub const SPRING_FAST_EFFECTS_DAMPING: f32 = 1.0;
    /// `SpringFastEffectsStiffness`: 3800.
    pub const SPRING_FAST_EFFECTS_STIFFNESS: f32 = 3800.0;
    /// `SpringFastSpatialDamping`: 0.6.
    pub const SPRING_FAST_SPATIAL_DAMPING: f32 = 0.6;
    /// `SpringFastSpatialStiffness`: 800.
    pub const SPRING_FAST_SPATIAL_STIFFNESS: f32 = 800.0;
    /// `SpringSlowEffectsDamping`: 1.
    pub const SPRING_SLOW_EFFECTS_DAMPING: f32 = 1.0;
    /// `SpringSlowEffectsStiffness`: 800.
    pub const SPRING_SLOW_EFFECTS_STIFFNESS: f32 = 800.0;
    /// `SpringSlowSpatialDamping`: 0.8.
    pub const SPRING_SLOW_SPATIAL_DAMPING: f32 = 0.8;
    /// `SpringSlowSpatialStiffness`: 200.
    pub const SPRING_SLOW_SPATIAL_STIFFNESS: f32 = 200.0;
}

/// `ExtendedFabLargeTokens` in Compose.
pub mod extended_fab_large {
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `LabelText`: [`TypeKey::HeadlineSmall`](super::TypeKey::HeadlineSmall).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::HeadlineSmall;
    /// `ContainerHeight`: 96 dp.
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    /// `IconLabelSpace`: 16 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    /// `IconSize`: 36 dp.
    pub const ICON_SIZE: f32 = 36.0;
    /// `LeadingSpace`: 28 dp.
    pub const LEADING_SPACE: f32 = 28.0;
    /// `TrailingSpace`: 28 dp.
    pub const TRAILING_SPACE: f32 = 28.0;
}

/// `ExtendedFabMediumTokens` in Compose.
pub mod extended_fab_medium {
    /// `ContainerShape`: [`ShapeKey::CornerLargeIncreased`](super::ShapeKey::CornerLargeIncreased).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeIncreased;
    /// `LabelText`: [`TypeKey::TitleLarge`](super::TypeKey::TitleLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::TitleLarge;
    /// `ContainerHeight`: 80 dp.
    pub const CONTAINER_HEIGHT: f32 = 80.0;
    /// `IconLabelSpace`: 12 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE150;
    /// `IconSize`: 28 dp.
    pub const ICON_SIZE: f32 = 28.0;
    /// `LeadingSpace`: 26 dp.
    pub const LEADING_SPACE: f32 = 26.0;
    /// `TrailingSpace`: 26 dp.
    pub const TRAILING_SPACE: f32 = 26.0;
}

/// `ExtendedFabPrimaryContainerTokens` in Compose.
pub mod extended_fab_primary_container {
    /// `ContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `FocusedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `FocusedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `HoveredIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `HoveredLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `IconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `LabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `PressedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `PressedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `ExtendedFabPrimaryTokens` in Compose.
pub mod extended_fab_primary {
    /// `ContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `FocusedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `IconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `LabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `ExtendedFabSecondaryContainerTokens` in Compose.
pub mod extended_fab_secondary_container {
    /// `ContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `FocusedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `FocusedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `HoveredIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `HoveredLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `IconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `LabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `PressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `PressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `ExtendedFabSmallTokens` in Compose.
pub mod extended_fab_small {
    /// `ContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `LabelText`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `IconLabelSpace`: 8 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `LeadingSpace`: 16 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `TrailingSpace`: 16 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `FabBaselineTokens` in Compose.
pub mod fab_baseline {
    /// `ContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `ContainerWidth`: 56 dp.
    pub const CONTAINER_WIDTH: f32 = 56.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
}

/// `FabLargeTokens` in Compose.
pub mod fab_large {
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `ContainerHeight`: 96 dp.
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    /// `ContainerWidth`: 96 dp.
    pub const CONTAINER_WIDTH: f32 = 96.0;
    /// `IconSize`: 36 dp.
    pub const ICON_SIZE: f32 = 36.0;
}

/// `FabMediumTokens` in Compose.
pub mod fab_medium {
    /// `ContainerShape`: [`ShapeKey::CornerLargeIncreased`](super::ShapeKey::CornerLargeIncreased).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeIncreased;
    /// `ContainerHeight`: 80 dp.
    pub const CONTAINER_HEIGHT: f32 = 80.0;
    /// `ContainerWidth`: 80 dp.
    pub const CONTAINER_WIDTH: f32 = 80.0;
    /// `IconSize`: 28 dp.
    pub const ICON_SIZE: f32 = 28.0;
}

/// `FabMenuBaselineTokens` in Compose.
pub mod fab_menu_baseline {
    /// `CloseButtonContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CLOSE_BUTTON_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ItemContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ITEM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ItemLabelText`: [`TypeKey::TitleMedium`](super::TypeKey::TitleMedium).
    pub const ITEM_LABEL_TEXT: super::TypeKey = super::TypeKey::TitleMedium;
    /// `CloseButtonBetweenSpace`: 8 dp.
    pub const CLOSE_BUTTON_BETWEEN_SPACE: f32 = super::measurement::SPACE100;
    /// `CloseButtonContainerElevation`: 6 dp.
    pub const CLOSE_BUTTON_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `CloseButtonContainerHeight`: 56 dp.
    pub const CLOSE_BUTTON_CONTAINER_HEIGHT: f32 = 56.0;
    /// `CloseButtonContainerWidth`: 56 dp.
    pub const CLOSE_BUTTON_CONTAINER_WIDTH: f32 = 56.0;
    /// `CloseButtonIconSize`: 20 dp.
    pub const CLOSE_BUTTON_ICON_SIZE: f32 = 20.0;
    /// `ItemBetweenSpace`: 4 dp.
    pub const ITEM_BETWEEN_SPACE: f32 = super::measurement::SPACE50;
    /// `ItemContainerElevation`: 0 dp.
    pub const ITEM_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ItemContainerHeight`: 56 dp.
    pub const ITEM_CONTAINER_HEIGHT: f32 = 56.0;
    /// `ItemIconLabelSpace`: 8 dp.
    pub const ITEM_ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    /// `ItemIconSize`: 24 dp.
    pub const ITEM_ICON_SIZE: f32 = 24.0;
    /// `ItemLeadingSpace`: 24 dp.
    pub const ITEM_LEADING_SPACE: f32 = super::measurement::SPACE300;
    /// `ItemTrailingSpace`: 24 dp.
    pub const ITEM_TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

/// `FabMenuPrimaryContainerTokens` in Compose.
pub mod fab_menu_primary_container {
    /// `ListItemContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const LIST_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `ListItemFocusedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemFocusedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemHoveredIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemHoveredLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemPressedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemPressedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LIST_ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ListItemFocusedContainerElevation`: 6 dp.
    pub const LIST_ITEM_FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ListItemHoveredContainerElevation`: 8 dp.
    pub const LIST_ITEM_HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ListItemPressedContainerElevation`: 6 dp.
    pub const LIST_ITEM_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabMenuSecondaryContainerTokens` in Compose.
pub mod fab_menu_secondary_container {
    /// `ListItemContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const LIST_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ListItemFocusedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemFocusedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemHoveredIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemHoveredLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemPressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LIST_ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ListItemFocusedContainerElevation`: 6 dp.
    pub const LIST_ITEM_FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ListItemHoveredContainerElevation`: 8 dp.
    pub const LIST_ITEM_HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ListItemPressedContainerElevation`: 6 dp.
    pub const LIST_ITEM_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabMenuTertiaryContainerTokens` in Compose.
pub mod fab_menu_tertiary_container {
    /// `ListItemContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const LIST_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `ListItemFocusedIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemFocusedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemHoveredIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemHoveredLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemPressedIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemPressedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const LIST_ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ListItemFocusedContainerElevation`: 6 dp.
    pub const LIST_ITEM_FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ListItemHoveredContainerElevation`: 8 dp.
    pub const LIST_ITEM_HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ListItemPressedContainerElevation`: 6 dp.
    pub const LIST_ITEM_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabPrimaryContainerTokens` in Compose.
pub mod fab_primary_container {
    /// `ContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `FocusedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `HoveredIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `IconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `PressedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabPrimaryTokens` in Compose.
pub mod fab_primary {
    /// `ContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `IconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabSecondaryContainerTokens` in Compose.
pub mod fab_secondary_container {
    /// `ContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `FocusedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `HoveredIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `IconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `PressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabSecondaryTokens` in Compose.
pub mod fab_secondary {
    /// `ContainerColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusedIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `HoveredIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `IconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `PressedIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FabSmallTokens` in Compose.
pub mod fab_small {
    /// `ContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `ContainerWidth`: 40 dp.
    pub const CONTAINER_WIDTH: f32 = 40.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
}

/// `FabTertiaryTokens` in Compose.
pub mod fab_tertiary {
    /// `ContainerColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `FocusedIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `HoveredIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `IconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `PressedIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusedContainerElevation`: 6 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `HoveredContainerElevation`: 8 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `PressedContainerElevation`: 6 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

/// `FilledAutocompleteTokens` in Compose.
pub mod filled_autocomplete {
    /// `ActiveIndicatorColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `CaretColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmallTop`](super::ShapeKey::CornerExtraSmallTop).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmallTop;
    /// `DisabledActiveIndicatorColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorActiveIndicatorColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusActiveIndicatorColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusCaretColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorFocusLabelTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorFocusSupportingTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverActiveIndicatorColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorHoverLabelTextColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorHoverSupportingTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverTrailingIconColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorLabelTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorSupportingTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `FocusActiveIndicatorColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverActiveIndicatorColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InputTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `MenuContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const MENU_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `MenuContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const MENU_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `SupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingTextFont`: [`TypeKey::BodySmall`](super::TypeKey::BodySmall).
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodySmall;
    /// `TrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ActiveIndicatorHeight`: 1 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    /// `DisabledActiveIndicatorHeight`: 1 dp.
    pub const DISABLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    /// `DisabledActiveIndicatorOpacity`: 0.38.
    pub const DISABLED_ACTIVE_INDICATOR_OPACITY: f32 = 0.38;
    /// `DisabledContainerOpacity`: 0.04.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.04;
    /// `DisabledInputTextOpacity`: 0.38.
    pub const DISABLED_INPUT_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledSupportingTextOpacity`: 0.38.
    pub const DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`: 0.38.
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `FocusActiveIndicatorHeight`: 2 dp.
    pub const FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
    /// `HoverActiveIndicatorHeight`: 1 dp.
    pub const HOVER_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    /// `LeadingIconSize`: 20 dp.
    pub const LEADING_ICON_SIZE: f32 = 20.0;
    /// `MenuContainerElevation`: 3 dp.
    pub const MENU_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `TrailingIconSize`: 24 dp.
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

/// `FilledButtonTokens` in Compose.
pub mod filled_button {
    /// `ContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `FocusedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `IconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `LabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `UnselectedContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `UnselectedFocusedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerElevation`: 0 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `FocusedContainerElevation`: 0 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `HoveredContainerElevation`: 1 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `PressedContainerElevation`: 0 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

/// `FilledCardTokens` in Compose.
pub mod filled_card {
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `ContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `DisabledContainerColor`: [`ColorKey::SurfaceVariant`](super::ColorKey::SurfaceVariant).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceVariant;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `IconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerElevation`: 0 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerOpacity`: 0.38.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `DraggedContainerElevation`: 6 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusContainerElevation`: 0 dp.
    pub const FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `HoverContainerElevation`: 1 dp.
    pub const HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `PressedContainerElevation`: 0 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

/// `FilledIconButtonTokens` in Compose.
pub mod filled_icon_button {
    /// `Color`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `ContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DisabledColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusedColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusedColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `UnselectedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `UnselectedFocusedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledOpacity`: 0.38.
    pub const DISABLED_OPACITY: f32 = 0.38;
}

/// `FilledTextFieldTokens` in Compose.
pub mod filled_text_field {
    /// `ActiveIndicatorColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `CaretColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmallTop`](super::ShapeKey::CornerExtraSmallTop).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmallTop;
    /// `DisabledActiveIndicatorColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSupportingColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorActiveIndicatorColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusActiveIndicatorColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusCaretColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorFocusLabelColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorFocusSupportingColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverActiveIndicatorColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorHoverLabelColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorHoverSupportingColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverTrailingIconColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorLabelColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorSupportingColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `FocusActiveIndicatorColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusLabelColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusSupportingColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverActiveIndicatorColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverLabelColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverSupportingColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InputFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const INPUT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `InputPlaceholderColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INPUT_PLACEHOLDER_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputPrefixColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INPUT_PREFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputSuffixColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INPUT_SUFFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const LABEL_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingFont`: [`TypeKey::BodySmall`](super::TypeKey::BodySmall).
    pub const SUPPORTING_FONT: super::TypeKey = super::TypeKey::BodySmall;
    /// `TrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ActiveIndicatorHeight`: 1 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    /// `DisabledActiveIndicatorHeight`: 1 dp.
    pub const DISABLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    /// `DisabledActiveIndicatorOpacity`: 0.38.
    pub const DISABLED_ACTIVE_INDICATOR_OPACITY: f32 = 0.38;
    /// `DisabledContainerOpacity`: 0.04.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.04;
    /// `DisabledInputOpacity`: 0.38.
    pub const DISABLED_INPUT_OPACITY: f32 = 0.38;
    /// `DisabledLabelOpacity`: 0.38.
    pub const DISABLED_LABEL_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledSupportingOpacity`: 0.38.
    pub const DISABLED_SUPPORTING_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`: 0.38.
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `FocusActiveIndicatorHeight`: 2 dp.
    pub const FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
    /// `HoverActiveIndicatorHeight`: 1 dp.
    pub const HOVER_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    /// `LeadingIconSize`: 24 dp.
    pub const LEADING_ICON_SIZE: f32 = 24.0;
    /// `TrailingIconSize`: 24 dp.
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

/// `FilledTonalButtonTokens` in Compose.
pub mod filled_tonal_button {
    /// `ContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `FocusedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `HoveredIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `HoveredLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `IconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `LabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `PressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `PressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedContainerColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedPressedIconColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `UnselectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `UnselectedFocusedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedFocusedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedHoveredIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedHoveredLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerElevation`: 0 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `FocusedContainerElevation`: 0 dp.
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `HoveredContainerElevation`: 1 dp.
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `PressedContainerElevation`: 0 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

/// `FilledTonalIconButtonTokens` in Compose.
pub mod filled_tonal_icon_button {
    /// `Color`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `DisabledColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusedColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `HoveredColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `PressedColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedContainerColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `SelectedFocusedColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedHoveredColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `SelectedPressedColor`: [`ColorKey::OnSecondary`](super::ColorKey::OnSecondary).
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    /// `UnselectedColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `UnselectedFocusedColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedHoveredColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedPressedColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledOpacity`: 0.38.
    pub const DISABLED_OPACITY: f32 = 0.38;
}

/// `FilterChipTokens` in Compose.
pub mod filter_chip {
    /// `ContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ElevatedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ELEVATED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ElevatedSelectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const ELEVATED_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ElevatedUnselectedContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const ELEVATED_UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `FlatDisabledSelectedContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FLAT_DISABLED_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatDisabledUnselectedOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FLAT_DISABLED_UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatSelectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const FLAT_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `FlatUnselectedFocusOutlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FLAT_UNSELECTED_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FlatUnselectedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const FLAT_UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `SelectedDraggedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedDraggedLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedDraggedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedFocusLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedFocusLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedFocusTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedDraggedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedDraggedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedDraggedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedFocusTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoverLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedHoverTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedPressedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`: 0.38.
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `DraggedContainerElevation`: 8 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ElevatedContainerElevation`: 1 dp.
    pub const ELEVATED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ElevatedDisabledContainerElevation`: 0 dp.
    pub const ELEVATED_DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ElevatedDisabledContainerOpacity`: 0.12.
    pub const ELEVATED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    /// `ElevatedFocusContainerElevation`: 1 dp.
    pub const ELEVATED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ElevatedHoverContainerElevation`: 3 dp.
    pub const ELEVATED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `ElevatedPressedContainerElevation`: 1 dp.
    pub const ELEVATED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `FlatContainerElevation`: 0 dp.
    pub const FLAT_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatDisabledSelectedContainerOpacity`: 0.12.
    pub const FLAT_DISABLED_SELECTED_CONTAINER_OPACITY: f32 = 0.12;
    /// `FlatDisabledUnselectedOutlineOpacity`: 0.12.
    pub const FLAT_DISABLED_UNSELECTED_OUTLINE_OPACITY: f32 = 0.12;
    /// `FlatSelectedFocusContainerElevation`: 0 dp.
    pub const FLAT_SELECTED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatSelectedHoverContainerElevation`: 1 dp.
    pub const FLAT_SELECTED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `FlatSelectedOutlineWidth`: 0 dp.
    pub const FLAT_SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    /// `FlatSelectedPressedContainerElevation`: 0 dp.
    pub const FLAT_SELECTED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatUnselectedFocusContainerElevation`: 0 dp.
    pub const FLAT_UNSELECTED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatUnselectedHoverContainerElevation`: 0 dp.
    pub const FLAT_UNSELECTED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatUnselectedOutlineWidth`: 1 dp.
    pub const FLAT_UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
    /// `FlatUnselectedPressedContainerElevation`: 0 dp.
    pub const FLAT_UNSELECTED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `IconSize`: 18 dp.
    pub const ICON_SIZE: f32 = 18.0;
}

/// `FloatingToolbarFabTokens` in Compose.
pub mod floating_toolbar_fab {
    /// `ContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `MediumContainerShape`: [`ShapeKey::CornerLargeIncreased`](super::ShapeKey::CornerLargeIncreased).
    pub const MEDIUM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeIncreased;
    /// `StandardContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const STANDARD_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `StandardIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const STANDARD_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `VibrantContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const VIBRANT_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `VibrantIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const VIBRANT_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `BetweenSpace`: 8 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE100;
    /// `ContainerElevation`: 1 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `ContainerWidth`: 56 dp.
    pub const CONTAINER_WIDTH: f32 = 56.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `MediumContainerElevation`: 3 dp.
    pub const MEDIUM_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `MediumContainerHeight`: 80 dp.
    pub const MEDIUM_CONTAINER_HEIGHT: f32 = 80.0;
    /// `MediumContainerWidth`: 80 dp.
    pub const MEDIUM_CONTAINER_WIDTH: f32 = 80.0;
    /// `MediumIconSize`: 28 dp.
    pub const MEDIUM_ICON_SIZE: f32 = 28.0;
}

/// `FloatingToolbarTokens` in Compose.
pub mod floating_toolbar {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerBetweenSpace`: 4 dp.
    pub const CONTAINER_BETWEEN_SPACE: f32 = super::measurement::SPACE50;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ContainerLeadingSpace`: 8 dp.
    pub const CONTAINER_LEADING_SPACE: f32 = super::measurement::SPACE100;
    /// `ContainerTrailingSpace`: 8 dp.
    pub const CONTAINER_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    /// `HorizontalContainerExternalSpace`: 16 dp.
    pub const HORIZONTAL_CONTAINER_EXTERNAL_SPACE: f32 = super::measurement::SPACE200;
    /// `HorizontalContainerHeight`: 64 dp.
    pub const HORIZONTAL_CONTAINER_HEIGHT: f32 = 64.0;
    /// `VerticalContainerExternalSpace`: 24 dp.
    pub const VERTICAL_CONTAINER_EXTERNAL_SPACE: f32 = super::measurement::SPACE300;
    /// `VerticalContainerWidth`: 64 dp.
    pub const VERTICAL_CONTAINER_WIDTH: f32 = 64.0;
}

/// `IconButtonLargeTokens` in Compose.
pub mod icon_button_large {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `PressedContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 96 dp.
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    /// `DefaultLeadingSpace`: 32 dp.
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE400;
    /// `DefaultTrailingSpace`: 32 dp.
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE400;
    /// `IconSize`: 32 dp.
    pub const ICON_SIZE: f32 = 32.0;
    /// `NarrowLeadingSpace`: 16 dp.
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `NarrowTrailingSpace`: 16 dp.
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `OutlinedOutlineWidth`: 2 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 2.0;
    /// `WideLeadingSpace`: 48 dp.
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE600;
    /// `WideTrailingSpace`: 48 dp.
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE600;
}

/// `IconButtonMediumTokens` in Compose.
pub mod icon_button_medium {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `PressedContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `DefaultLeadingSpace`: 16 dp.
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `DefaultTrailingSpace`: 16 dp.
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `NarrowLeadingSpace`: 12 dp.
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE150;
    /// `NarrowTrailingSpace`: 12 dp.
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE150;
    /// `OutlinedOutlineWidth`: 1 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    /// `WideLeadingSpace`: 24 dp.
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE300;
    /// `WideTrailingSpace`: 24 dp.
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

/// `IconButtonSmallTokens` in Compose.
pub mod icon_button_small {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `PressedContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `DefaultLeadingSpace`: 8 dp.
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE100;
    /// `DefaultTrailingSpace`: 8 dp.
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `NarrowLeadingSpace`: 4 dp.
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE50;
    /// `NarrowTrailingSpace`: 4 dp.
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    /// `OutlinedOutlineWidth`: 1 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    /// `WideLeadingSpace`: 14 dp.
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE175;
    /// `WideTrailingSpace`: 14 dp.
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE175;
}

/// `IconButtonTokens` in Compose.
pub mod icon_button {
    /// `ContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `HoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `IconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `PressedContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `PressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedPressedIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `UnselectedContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `UnselectedFocusedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `DefaultLeadingSpace`: 8 dp.
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE100;
    /// `DefaultTrailingSpace`: 8 dp.
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `NarrowLeadingSpace`: 4 dp.
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE50;
    /// `NarrowTrailingSpace`: 4 dp.
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    /// `WideLeadingSpace`: 14 dp.
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE175;
    /// `WideTrailingSpace`: 14 dp.
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE175;
}

/// `IconButtonXLargeTokens` in Compose.
pub mod icon_button_x_large {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `PressedContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 136 dp.
    pub const CONTAINER_HEIGHT: f32 = 136.0;
    /// `DefaultLeadingSpace`: 48 dp.
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE600;
    /// `DefaultTrailingSpace`: 48 dp.
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE600;
    /// `IconSize`: 40 dp.
    pub const ICON_SIZE: f32 = 40.0;
    /// `NarrowLeadingSpace`: 32 dp.
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE400;
    /// `NarrowTrailingSpace`: 32 dp.
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE400;
    /// `OutlinedOutlineWidth`: 3 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 3.0;
    /// `WideLeadingSpace`: 72 dp.
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE900;
    /// `WideTrailingSpace`: 72 dp.
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE900;
}

/// `IconButtonXSmallTokens` in Compose.
pub mod icon_button_x_small {
    /// `ContainerShapeRound`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShapeSquare`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `PressedContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `SelectedContainerShapeRound`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SelectedContainerShapeSquare`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `DefaultLeadingSpace`: 6 dp.
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE75;
    /// `DefaultTrailingSpace`: 6 dp.
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE75;
    /// `IconSize`: 20 dp.
    pub const ICON_SIZE: f32 = 20.0;
    /// `NarrowLeadingSpace`: 4 dp.
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE50;
    /// `NarrowTrailingSpace`: 4 dp.
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    /// `OutlinedOutlineWidth`: 1 dp.
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    /// `WideLeadingSpace`: 10 dp.
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE125;
    /// `WideTrailingSpace`: 10 dp.
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE125;
}

/// `InputChipTokens` in Compose.
pub mod input_chip {
    /// `AvatarShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSelectedContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledUnselectedOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `SelectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `SelectedDraggedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedDraggedLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedDraggedTrailingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedFocusLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedHoverTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedPressedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `UnselectedDraggedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedDraggedLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedDraggedTrailingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedFocusLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedFocusOutlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoverLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedHoverTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const UNSELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedPressedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `AvatarSize`: 24 dp.
    pub const AVATAR_SIZE: f32 = 24.0;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `DisabledAvatarOpacity`: 0.38.
    pub const DISABLED_AVATAR_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledSelectedContainerOpacity`: 0.12.
    pub const DISABLED_SELECTED_CONTAINER_OPACITY: f32 = 0.12;
    /// `DisabledTrailingIconOpacity`: 0.38.
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledUnselectedOutlineOpacity`: 0.12.
    pub const DISABLED_UNSELECTED_OUTLINE_OPACITY: f32 = 0.12;
    /// `DraggedContainerElevation`: 8 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `LeadingIconSize`: 18 dp.
    pub const LEADING_ICON_SIZE: f32 = 18.0;
    /// `SelectedOutlineWidth`: 0 dp.
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    /// `TrailingIconSize`: 18 dp.
    pub const TRAILING_ICON_SIZE: f32 = 18.0;
    /// `UnselectedOutlineWidth`: 1 dp.
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
}

/// `LinearProgressIndicatorTokens` in Compose.
pub mod linear_progress_indicator {
    /// `ActiveThickness`: 4 dp.
    pub const ACTIVE_THICKNESS: f32 = 4.0;
    /// `ActiveWaveAmplitude`: 3 dp.
    pub const ACTIVE_WAVE_AMPLITUDE: f32 = 3.0;
    /// `ActiveWaveWavelength`: 40 dp.
    pub const ACTIVE_WAVE_WAVELENGTH: f32 = 40.0;
    /// `Height`: 4 dp.
    pub const HEIGHT: f32 = 4.0;
    /// `IndeterminateActiveWaveWavelength`: 20 dp.
    pub const INDETERMINATE_ACTIVE_WAVE_WAVELENGTH: f32 = 20.0;
    /// `LargeHeight`: 10 dp.
    pub const LARGE_HEIGHT: f32 = 10.0;
    /// `StopSize`: 4 dp.
    pub const STOP_SIZE: f32 = 4.0;
    /// `StopTrailingSpace`: 0 dp.
    pub const STOP_TRAILING_SPACE: f32 = super::measurement::SPACE0;
    /// `TrackActiveSpace`: 4 dp.
    pub const TRACK_ACTIVE_SPACE: f32 = super::measurement::SPACE50;
    /// `TrackThickness`: 4 dp.
    pub const TRACK_THICKNESS: f32 = 4.0;
}

/// `ListTokens` in Compose.
pub mod list {
    /// `ContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `ItemContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ItemContainerExpressiveShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const ITEM_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `ItemContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const ITEM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ItemDisabledContainerExpressiveShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const ITEM_DISABLED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `ItemDisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledOverlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDraggedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_DRAGGED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemDraggedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDraggedLeadingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_DRAGGED_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemDraggedTrailingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_DRAGGED_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemFocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemFocusLeadingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_FOCUS_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemFocusTrailingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_FOCUS_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemFocusedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemHoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemHoverLeadingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_HOVER_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemHoverTrailingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_HOVER_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemHoveredContainerExpressiveShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const ITEM_HOVERED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `ItemLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const ITEM_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `ItemLeadingAvatarColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const ITEM_LEADING_AVATAR_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `ItemLeadingAvatarLabelColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const ITEM_LEADING_AVATAR_LABEL_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ItemLeadingAvatarLabelFont`: [`TypeKey::TitleMedium`](super::TypeKey::TitleMedium).
    pub const ITEM_LEADING_AVATAR_LABEL_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    /// `ItemLeadingAvatarShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ITEM_LEADING_AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ItemLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemLeadingImageExpressiveShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const ITEM_LEADING_IMAGE_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `ItemLeadingImageShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const ITEM_LEADING_IMAGE_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ItemLeadingVideoShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const ITEM_LEADING_VIDEO_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `ItemOverlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemOverlineFont`: [`TypeKey::LabelSmall`](super::TypeKey::LabelSmall).
    pub const ITEM_OVERLINE_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    /// `ItemPressedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_PRESSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemPressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemPressedLeadingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_PRESSED_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemPressedTrailingIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_PRESSED_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemSegmentedContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const ITEM_SEGMENTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ItemSelectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const ITEM_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ItemSelectedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDisabledContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_DISABLED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedDisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDisabledOverlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDisabledSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDisabledTrailingSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDraggedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_DRAGGED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedDraggedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedDraggedLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedDraggedTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedFocusLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedFocusLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedFocusTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedFocusedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedHoverLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedHoverLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedHoverTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedHoveredContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_HOVERED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedLeadingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedOverlineColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedPressedContainerExpressiveShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SELECTED_PRESSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSelectedPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedPressedLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedPressedTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemSelectedSupportingTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedTrailingIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSelectedTrailingSupportingTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_SELECTED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemSupportingTextFont`: [`TypeKey::BodyMedium`](super::TypeKey::BodyMedium).
    pub const ITEM_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    /// `ItemTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemTrailingSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemTrailingSupportingTextFont`: [`TypeKey::LabelSmall`](super::TypeKey::LabelSmall).
    pub const ITEM_TRAILING_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    /// `ItemUnselectedTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DividerBottomSpace`: 0 dp.
    pub const DIVIDER_BOTTOM_SPACE: f32 = super::measurement::SPACE0;
    /// `DividerLeadingSpace`: 16 dp.
    pub const DIVIDER_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `DividerTopSpace`: 0 dp.
    pub const DIVIDER_TOP_SPACE: f32 = super::measurement::SPACE0;
    /// `DividerTrailingSpace`: 16 dp.
    pub const DIVIDER_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `ItemBetweenSpace`: 12 dp.
    pub const ITEM_BETWEEN_SPACE: f32 = super::measurement::SPACE150;
    /// `ItemBottomSpace`: 10 dp.
    pub const ITEM_BOTTOM_SPACE: f32 = super::measurement::SPACE125;
    /// `ItemContainerElevation`: 0 dp.
    pub const ITEM_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ItemDisabledLabelTextOpacity`: 0.38.
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledLeadingIconOpacity`: 0.38.
    pub const ITEM_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `ItemDisabledOverlineOpacity`: 0.38.
    pub const ITEM_DISABLED_OVERLINE_OPACITY: f32 = 0.38;
    /// `ItemDisabledStateLayerOpacity`: 0.1.
    pub const ITEM_DISABLED_STATE_LAYER_OPACITY: f32 = 0.1;
    /// `ItemDisabledSupportingTextOpacity`: 0.38.
    pub const ITEM_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledTrailingIconOpacity`: 0.38.
    pub const ITEM_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `ItemDraggedContainerElevation`: 8 dp.
    pub const ITEM_DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ItemLargeLeadingVideoHeight`: 64 dp.
    pub const ITEM_LARGE_LEADING_VIDEO_HEIGHT: f32 = 64.0;
    /// `ItemLargeLeadingVideoWidth`: 114 dp.
    pub const ITEM_LARGE_LEADING_VIDEO_WIDTH: f32 = 114.0;
    /// `ItemLeadingAvatarSize`: 40 dp.
    pub const ITEM_LEADING_AVATAR_SIZE: f32 = 40.0;
    /// `ItemLeadingIconExpressiveSize`: 20 dp.
    pub const ITEM_LEADING_ICON_EXPRESSIVE_SIZE: f32 = 20.0;
    /// `ItemLeadingIconSize`: 24 dp.
    pub const ITEM_LEADING_ICON_SIZE: f32 = 24.0;
    /// `ItemLeadingImageHeight`: 56 dp.
    pub const ITEM_LEADING_IMAGE_HEIGHT: f32 = 56.0;
    /// `ItemLeadingImageWidth`: 56 dp.
    pub const ITEM_LEADING_IMAGE_WIDTH: f32 = 56.0;
    /// `ItemLeadingSpace`: 16 dp.
    pub const ITEM_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `ItemLeadingVideoWidth`: 100 dp.
    pub const ITEM_LEADING_VIDEO_WIDTH: f32 = 100.0;
    /// `ItemOneLineContainerHeight`: 56 dp.
    pub const ITEM_ONE_LINE_CONTAINER_HEIGHT: f32 = 56.0;
    /// `ItemSelectedDisabledContainerOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledLabelTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledLeadingIconOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledOverlineOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_OVERLINE_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledStateLayerOpacity`: 0.1.
    pub const ITEM_SELECTED_DISABLED_STATE_LAYER_OPACITY: f32 = 0.1;
    /// `ItemSelectedDisabledSupportingTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledTrailingIconOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledTrailingSupportingTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSmallLeadingVideoHeight`: 56 dp.
    pub const ITEM_SMALL_LEADING_VIDEO_HEIGHT: f32 = 56.0;
    /// `ItemSmallLeadingVideoWidth`: 100 dp.
    pub const ITEM_SMALL_LEADING_VIDEO_WIDTH: f32 = 100.0;
    /// `ItemThreeLineContainerHeight`: 88 dp.
    pub const ITEM_THREE_LINE_CONTAINER_HEIGHT: f32 = 88.0;
    /// `ItemTopSpace`: 10 dp.
    pub const ITEM_TOP_SPACE: f32 = super::measurement::SPACE125;
    /// `ItemTrailingIconExpressiveSize`: 20 dp.
    pub const ITEM_TRAILING_ICON_EXPRESSIVE_SIZE: f32 = 20.0;
    /// `ItemTrailingIconSize`: 24 dp.
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 24.0;
    /// `ItemTrailingSpace`: 16 dp.
    pub const ITEM_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `ItemTwoLineContainerHeight`: 72 dp.
    pub const ITEM_TWO_LINE_CONTAINER_HEIGHT: f32 = 72.0;
    /// `SegmentedGap`: 2 dp.
    pub const SEGMENTED_GAP: f32 = super::measurement::SPACE25;
}

/// `LoadingIndicatorTokens` in Compose.
pub mod loading_indicator {
    /// `ActiveIndicatorColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainedActiveColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const CONTAINED_ACTIVE_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `ContainedContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const CONTAINED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ActiveSize`: 38 dp.
    pub const ACTIVE_SIZE: f32 = 38.0;
    /// `ContainerHeight`: 48 dp.
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    /// `ContainerWidth`: 48 dp.
    pub const CONTAINER_WIDTH: f32 = 48.0;
}

/// `MeasurementTokens` in Compose.
pub mod measurement {
    /// `Space0`: 0 dp.
    pub const SPACE0: f32 = 0.0;
    /// `Space100`: 8 dp.
    pub const SPACE100: f32 = 8.0;
    /// `Space125`: 10 dp.
    pub const SPACE125: f32 = 10.0;
    /// `Space150`: 12 dp.
    pub const SPACE150: f32 = 12.0;
    /// `Space175`: 14 dp.
    pub const SPACE175: f32 = 14.0;
    /// `Space200`: 16 dp.
    pub const SPACE200: f32 = 16.0;
    /// `Space25`: 2 dp.
    pub const SPACE25: f32 = 2.0;
    /// `Space250`: 20 dp.
    pub const SPACE250: f32 = 20.0;
    /// `Space300`: 24 dp.
    pub const SPACE300: f32 = 24.0;
    /// `Space400`: 32 dp.
    pub const SPACE400: f32 = 32.0;
    /// `Space450`: 36 dp.
    pub const SPACE450: f32 = 36.0;
    /// `Space50`: 4 dp.
    pub const SPACE50: f32 = 4.0;
    /// `Space500`: 40 dp.
    pub const SPACE500: f32 = 40.0;
    /// `Space600`: 48 dp.
    pub const SPACE600: f32 = 48.0;
    /// `Space700`: 56 dp.
    pub const SPACE700: f32 = 56.0;
    /// `Space75`: 6 dp.
    pub const SPACE75: f32 = 6.0;
    /// `Space800`: 64 dp.
    pub const SPACE800: f32 = 64.0;
    /// `Space900`: 72 dp.
    pub const SPACE900: f32 = 72.0;
}

/// `MenuTokens` in Compose.
pub mod menu {
    /// `ContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `ContainerElevation`: 3 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
}

/// `MotionTokens` in Compose.
pub mod motion {
    /// `DurationExtraLong1`: 700.
    pub const DURATION_EXTRA_LONG1: f32 = 700.0;
    /// `DurationExtraLong2`: 800.
    pub const DURATION_EXTRA_LONG2: f32 = 800.0;
    /// `DurationExtraLong3`: 900.
    pub const DURATION_EXTRA_LONG3: f32 = 900.0;
    /// `DurationExtraLong4`: 1000.
    pub const DURATION_EXTRA_LONG4: f32 = 1000.0;
    /// `DurationLong1`: 450.
    pub const DURATION_LONG1: f32 = 450.0;
    /// `DurationLong2`: 500.
    pub const DURATION_LONG2: f32 = 500.0;
    /// `DurationLong3`: 550.
    pub const DURATION_LONG3: f32 = 550.0;
    /// `DurationLong4`: 600.
    pub const DURATION_LONG4: f32 = 600.0;
    /// `DurationMedium1`: 250.
    pub const DURATION_MEDIUM1: f32 = 250.0;
    /// `DurationMedium2`: 300.
    pub const DURATION_MEDIUM2: f32 = 300.0;
    /// `DurationMedium3`: 350.
    pub const DURATION_MEDIUM3: f32 = 350.0;
    /// `DurationMedium4`: 400.
    pub const DURATION_MEDIUM4: f32 = 400.0;
    /// `DurationShort1`: 50.
    pub const DURATION_SHORT1: f32 = 50.0;
    /// `DurationShort2`: 100.
    pub const DURATION_SHORT2: f32 = 100.0;
    /// `DurationShort3`: 150.
    pub const DURATION_SHORT3: f32 = 150.0;
    /// `DurationShort4`: 200.
    pub const DURATION_SHORT4: f32 = 200.0;
    /// `EasingEmphasizedCubicBezier`: a cubic Bézier curve with the control points 0.2, 0, 0, 1.
    pub const EASING_EMPHASIZED_CUBIC_BEZIER: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
    /// `EasingEmphasizedAccelerateCubicBezier`: a cubic Bézier curve with the control points 0.3, 0, 0.8, 0.15.
    pub const EASING_EMPHASIZED_ACCELERATE_CUBIC_BEZIER: [f32; 4] = [0.3, 0.0, 0.8, 0.15];
    /// `EasingEmphasizedDecelerateCubicBezier`: a cubic Bézier curve with the control points 0.05, 0.7, 0.1, 1.
    pub const EASING_EMPHASIZED_DECELERATE_CUBIC_BEZIER: [f32; 4] = [0.05, 0.7, 0.1, 1.0];
    /// `EasingLegacyCubicBezier`: a cubic Bézier curve with the control points 0.4, 0, 0.2, 1.
    pub const EASING_LEGACY_CUBIC_BEZIER: [f32; 4] = [0.4, 0.0, 0.2, 1.0];
    /// `EasingLegacyAccelerateCubicBezier`: a cubic Bézier curve with the control points 0.4, 0, 1, 1.
    pub const EASING_LEGACY_ACCELERATE_CUBIC_BEZIER: [f32; 4] = [0.4, 0.0, 1.0, 1.0];
    /// `EasingLegacyDecelerateCubicBezier`: a cubic Bézier curve with the control points 0, 0, 0.2, 1.
    pub const EASING_LEGACY_DECELERATE_CUBIC_BEZIER: [f32; 4] = [0.0, 0.0, 0.2, 1.0];
    /// `EasingLinearCubicBezier`: a cubic Bézier curve with the control points 0, 0, 1, 1.
    pub const EASING_LINEAR_CUBIC_BEZIER: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
    /// `EasingStandardCubicBezier`: a cubic Bézier curve with the control points 0.2, 0, 0, 1.
    pub const EASING_STANDARD_CUBIC_BEZIER: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
    /// `EasingStandardAccelerateCubicBezier`: a cubic Bézier curve with the control points 0.3, 0, 1, 1.
    pub const EASING_STANDARD_ACCELERATE_CUBIC_BEZIER: [f32; 4] = [0.3, 0.0, 1.0, 1.0];
    /// `EasingStandardDecelerateCubicBezier`: a cubic Bézier curve with the control points 0, 0, 0, 1.
    pub const EASING_STANDARD_DECELERATE_CUBIC_BEZIER: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
}

/// `NavigationBarHorizontalItemTokens` in Compose.
pub mod navigation_bar_horizontal_item {
    /// `LabelTextFont`: [`TypeKey::LabelMedium`](super::TypeKey::LabelMedium).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    /// `ActiveIndicatorHeight`: 40 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 40.0;
    /// `ActiveIndicatorIconLabelSpace`: 4 dp.
    pub const ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    /// `ActiveIndicatorLeadingSpace`: 16 dp.
    pub const ACTIVE_INDICATOR_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `ActiveIndicatorTrailingSpace`: 16 dp.
    pub const ACTIVE_INDICATOR_TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `NavigationBarTokens` in Compose.
pub mod navigation_bar {
    /// `ContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ItemActiveIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemActiveIndicatorColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const ITEM_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ItemActiveIndicatorShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ITEM_ACTIVE_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ItemActiveLabelTextColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const ITEM_ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `ItemInactiveIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemInactiveLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainerElevation`: 3 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `ContainerHeight`: 64 dp.
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    /// `ItemActiveIndicatorIconLabelSpace`: 4 dp.
    pub const ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = 4.0;
    /// `ItemBetweenSpace`: 0 dp.
    pub const ITEM_BETWEEN_SPACE: f32 = super::measurement::SPACE0;
    /// `ItemIconSize`: 24 dp.
    pub const ITEM_ICON_SIZE: f32 = 24.0;
    /// `TallContainerHeight`: 80 dp.
    pub const TALL_CONTAINER_HEIGHT: f32 = 80.0;
}

/// `NavigationBarVerticalItemTokens` in Compose.
pub mod navigation_bar_vertical_item {
    /// `LabelTextFont`: [`TypeKey::LabelMedium`](super::TypeKey::LabelMedium).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    /// `ActiveIndicatorHeight`: 32 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 32.0;
    /// `ActiveIndicatorIconLabelSpace`: 4 dp.
    pub const ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    /// `ActiveIndicatorWidth`: 56 dp.
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 56.0;
    /// `ContainerBetweenSpace`: 6 dp.
    pub const CONTAINER_BETWEEN_SPACE: f32 = super::measurement::SPACE75;
}

/// `NavigationDrawerTokens` in Compose.
pub mod navigation_drawer {
    /// `ActiveFocusIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActiveFocusLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActiveHoverIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActiveHoverLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActiveIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActiveIndicatorColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ActiveIndicatorHeight`: 56 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 56.0;
    /// `ActiveIndicatorShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ACTIVE_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ActiveIndicatorWidth`: 336 dp.
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 336.0;
    /// `ActiveLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActivePressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ActivePressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `BottomContainerShape`: [`ShapeKey::CornerLargeTop`](super::ShapeKey::CornerLargeTop).
    pub const BOTTOM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeTop;
    /// `ContainerHeightPercent`: 100.
    pub const CONTAINER_HEIGHT_PERCENT: f32 = 100.0;
    /// `ContainerShape`: [`ShapeKey::CornerLargeEnd`](super::ShapeKey::CornerLargeEnd).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeEnd;
    /// `ContainerWidth`: 360 dp.
    pub const CONTAINER_WIDTH: f32 = 360.0;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `HeadlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeadlineFont`: [`TypeKey::TitleSmall`](super::TypeKey::TitleSmall).
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `InactiveFocusIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveFocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveHoverIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveHoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InactiveLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InactivePressedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactivePressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `LargeBadgeLabelColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LARGE_BADGE_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LargeBadgeLabelFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LARGE_BADGE_LABEL_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ModalContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const MODAL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ModalContainerElevation`: 1 dp.
    pub const MODAL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `StandardContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const STANDARD_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `StandardContainerElevation`: 0 dp.
    pub const STANDARD_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

/// `NavigationRailBaselineItemTokens` in Compose.
pub mod navigation_rail_baseline_item {
    /// `ActiveIndicatorShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ACTIVE_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ActiveIndicatorIconLabelSpace`: 8 dp.
    pub const ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    /// `ActiveIndicatorLeadingSpace`: 16 dp.
    pub const ACTIVE_INDICATOR_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `ActiveIndicatorTrailingSpace`: 16 dp.
    pub const ACTIVE_INDICATOR_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `ContainerHeight`: 64 dp.
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    /// `ContainerVerticalSpace`: 6 dp.
    pub const CONTAINER_VERTICAL_SPACE: f32 = super::measurement::SPACE75;
    /// `HeaderSpaceMinimum`: 40 dp.
    pub const HEADER_SPACE_MINIMUM: f32 = super::measurement::SPACE500;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `ShortContainerHeight`: 56 dp.
    pub const SHORT_CONTAINER_HEIGHT: f32 = 56.0;
}

/// `NavigationRailCollapsedTokens` in Compose.
pub mod navigation_rail_collapsed {
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ContainerWidth`: 96 dp.
    pub const CONTAINER_WIDTH: f32 = 96.0;
    /// `ItemVerticalSpace`: 4 dp.
    pub const ITEM_VERTICAL_SPACE: f32 = super::measurement::SPACE50;
    /// `NarrowContainerWidth`: 80 dp.
    pub const NARROW_CONTAINER_WIDTH: f32 = 80.0;
    /// `TopSpace`: 44 dp.
    pub const TOP_SPACE: f32 = 44.0;
}

/// `NavigationRailColorTokens` in Compose.
pub mod navigation_rail_color {
    /// `ItemActiveFocusedStateLayer`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_ACTIVE_FOCUSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemActiveHoveredStateLayer`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_ACTIVE_HOVERED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemActiveIcon`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_ACTIVE_ICON: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemActiveIndicator`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const ITEM_ACTIVE_INDICATOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ItemActiveLabelText`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const ITEM_ACTIVE_LABEL_TEXT: super::ColorKey = super::ColorKey::Secondary;
    /// `ItemActivePressedStateLayer`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_ACTIVE_PRESSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemInactiveFocusedStateLayer`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_INACTIVE_FOCUSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemInactiveHoveredStateLayer`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_INACTIVE_HOVERED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemInactiveIcon`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_INACTIVE_ICON: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemInactiveLabelText`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_INACTIVE_LABEL_TEXT: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemInactivePressedStateLayer`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_INACTIVE_PRESSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
}

/// `NavigationRailExpandedTokens` in Compose.
pub mod navigation_rail_expanded {
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `ModalContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const MODAL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ModalContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const MODAL_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ContainerWidthMaximum`: 360 dp.
    pub const CONTAINER_WIDTH_MAXIMUM: f32 = 360.0;
    /// `ContainerWidthMinimum`: 220 dp.
    pub const CONTAINER_WIDTH_MINIMUM: f32 = 220.0;
    /// `ModalContainerElevation`: 3 dp.
    pub const MODAL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `TopSpace`: 44 dp.
    pub const TOP_SPACE: f32 = 44.0;
}

/// `NavigationRailHorizontalItemTokens` in Compose.
pub mod navigation_rail_horizontal_item {
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ActiveIndicatorHeight`: 56 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 56.0;
    /// `FullWidthLeadingSpace`: 16 dp.
    pub const FULL_WIDTH_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `FullWidthTrailingSpace`: 16 dp.
    pub const FULL_WIDTH_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `IconLabelSpace`: 8 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
}

/// `NavigationRailVerticalItemTokens` in Compose.
pub mod navigation_rail_vertical_item {
    /// `LabelTextFont`: [`TypeKey::LabelMedium`](super::TypeKey::LabelMedium).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    /// `ActiveIndicatorHeight`: 32 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 32.0;
    /// `ActiveIndicatorWidth`: 56 dp.
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 56.0;
    /// `IconLabelSpace`: 4 dp.
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    /// `LeadingSpace`: 16 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `TrailingSpace`: 16 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `OutlinedAutocompleteTokens` in Compose.
pub mod outlined_autocomplete {
    /// `CaretColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `DisabledInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorFocusCaretColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorFocusLabelTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorFocusOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusSupportingTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorHoverLabelTextColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorHoverOutlineColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverSupportingTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverTrailingIconColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorLabelTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorSupportingTextColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `FocusInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusOutlineColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InputTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `MenuContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const MENU_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `MenuContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const MENU_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `OutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `SupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingTextFont`: [`TypeKey::BodySmall`](super::TypeKey::BodySmall).
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodySmall;
    /// `TrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledInputTextOpacity`: 0.38.
    pub const DISABLED_INPUT_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledOutlineOpacity`: 0.12.
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `DisabledOutlineWidth`: 1 dp.
    pub const DISABLED_OUTLINE_WIDTH: f32 = 1.0;
    /// `DisabledSupportingTextOpacity`: 0.38.
    pub const DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`: 0.38.
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `FocusOutlineWidth`: 2 dp.
    pub const FOCUS_OUTLINE_WIDTH: f32 = 2.0;
    /// `HoverOutlineWidth`: 1 dp.
    pub const HOVER_OUTLINE_WIDTH: f32 = 1.0;
    /// `LeadingIconSize`: 24 dp.
    pub const LEADING_ICON_SIZE: f32 = 24.0;
    /// `MenuContainerElevation`: 3 dp.
    pub const MENU_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `OutlineWidth`: 1 dp.
    pub const OUTLINE_WIDTH: f32 = 1.0;
    /// `TrailingIconSize`: 24 dp.
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

/// `OutlinedButtonTokens` in Compose.
pub mod outlined_button {
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `FocusedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const FOCUSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `HoveredIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoveredLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoveredOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const HOVERED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `IconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `OutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `PressedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `SelectedContainerColor`: [`ColorKey::InverseSurface`](super::ColorKey::InverseSurface).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    /// `SelectedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedFocusedIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedHoveredIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedLabelTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedPressedIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `UnselectedDisabledOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedFocusedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_FOCUSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedHoveredIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_HOVERED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

/// `OutlinedCardTokens` in Compose.
pub mod outlined_card {
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `DisabledOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `DraggedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const DRAGGED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `IconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `OutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `PressedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledContainerElevation`: 0 dp.
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `DisabledOutlineOpacity`: 0.12.
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `DraggedContainerElevation`: 6 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `FocusContainerElevation`: 0 dp.
    pub const FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `HoverContainerElevation`: 1 dp.
    pub const HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `OutlineWidth`: 1 dp.
    pub const OUTLINE_WIDTH: f32 = 1.0;
    /// `PressedContainerElevation`: 0 dp.
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

/// `OutlinedIconButtonTokens` in Compose.
pub mod outlined_icon_button {
    /// `Color`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `FocusedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoveredColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `OutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `PressedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SelectedColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedContainerColor`: [`ColorKey::InverseSurface`](super::ColorKey::InverseSurface).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    /// `SelectedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedFocusedColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedHoveredColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SelectedPressedColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `UnselectedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedDisabledOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedFocusedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `UnselectedPressedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledOpacity`: 0.38.
    pub const DISABLED_OPACITY: f32 = 0.38;
    /// `SelectedDisabledContainerOpacity`: 0.1.
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.1;
}

/// `OutlinedSegmentedButtonTokens` in Compose.
pub mod outlined_segmented_button {
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `OutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `SelectedContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `SelectedFocusIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedFocusLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoverLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `Shape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `UnselectedFocusIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedFocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedHoverIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedHoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedPressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledOutlineOpacity`: 0.12.
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `IconSize`: 18 dp.
    pub const ICON_SIZE: f32 = 18.0;
    /// `OutlineWidth`: 1 dp.
    pub const OUTLINE_WIDTH: f32 = 1.0;
}

/// `OutlinedTextFieldTokens` in Compose.
pub mod outlined_text_field {
    /// `CaretColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `DisabledInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSupportingColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorFocusCaretColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorFocusLabelColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorFocusOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusSupportingColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorFocusTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorHoverLabelColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorHoverOutlineColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorHoverSupportingColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorHoverTrailingIconColor`: [`ColorKey::OnErrorContainer`](super::ColorKey::OnErrorContainer).
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    /// `ErrorInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ERROR_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ErrorLabelColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ErrorOutlineColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorSupportingColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `ErrorTrailingIconColor`: [`ColorKey::Error`](super::ColorKey::Error).
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    /// `FocusInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusLabelColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusOutlineColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusSupportingColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverInputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverLabelColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverSupportingColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InputFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const INPUT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `InputPlaceholderColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INPUT_PLACEHOLDER_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputPrefixColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INPUT_PREFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputSuffixColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INPUT_SUFFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const LABEL_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `OutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `SupportingColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingFont`: [`TypeKey::BodySmall`](super::TypeKey::BodySmall).
    pub const SUPPORTING_FONT: super::TypeKey = super::TypeKey::BodySmall;
    /// `TrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledInputOpacity`: 0.38.
    pub const DISABLED_INPUT_OPACITY: f32 = 0.38;
    /// `DisabledLabelOpacity`: 0.38.
    pub const DISABLED_LABEL_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DisabledOutlineOpacity`: 0.12.
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `DisabledOutlineWidth`: 1 dp.
    pub const DISABLED_OUTLINE_WIDTH: f32 = 1.0;
    /// `DisabledSupportingOpacity`: 0.38.
    pub const DISABLED_SUPPORTING_OPACITY: f32 = 0.38;
    /// `DisabledTrailingIconOpacity`: 0.38.
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `FocusOutlineWidth`: 3 dp.
    pub const FOCUS_OUTLINE_WIDTH: f32 = 3.0;
    /// `HoverOutlineWidth`: 1 dp.
    pub const HOVER_OUTLINE_WIDTH: f32 = 1.0;
    /// `LeadingIconSize`: 24 dp.
    pub const LEADING_ICON_SIZE: f32 = 24.0;
    /// `OutlineWidth`: 1 dp.
    pub const OUTLINE_WIDTH: f32 = 1.0;
    /// `TrailingIconSize`: 24 dp.
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

/// `PaletteTokens` in Compose.
pub mod palette {
    /// `Black`: `0xFF000000`.
    pub const BLACK: u32 = 0xFF000000;
    /// `Blue0`: `0xFF000000`.
    pub const BLUE0: u32 = 0xFF000000;
    /// `Blue10`: `0xFF001944`.
    pub const BLUE10: u32 = 0xFF001944;
    /// `Blue100`: `0xFFFFFFFF`.
    pub const BLUE100: u32 = 0xFFFFFFFF;
    /// `Blue20`: `0xFF012C6F`.
    pub const BLUE20: u32 = 0xFF012C6F;
    /// `Blue30`: `0xFF04409F`.
    pub const BLUE30: u32 = 0xFF04409F;
    /// `Blue40`: `0xFF1157CE`.
    pub const BLUE40: u32 = 0xFF1157CE;
    /// `Blue50`: `0xFF3271EA`.
    pub const BLUE50: u32 = 0xFF3271EA;
    /// `Blue60`: `0xFF4E8FF8`.
    pub const BLUE60: u32 = 0xFF4E8FF8;
    /// `Blue70`: `0xFF76ACFF`.
    pub const BLUE70: u32 = 0xFF76ACFF;
    /// `Blue80`: `0xFFA1C9FF`.
    pub const BLUE80: u32 = 0xFFA1C9FF;
    /// `Blue90`: `0xFFD0E4FF`.
    pub const BLUE90: u32 = 0xFFD0E4FF;
    /// `Blue95`: `0xFFE7F2FF`.
    pub const BLUE95: u32 = 0xFFE7F2FF;
    /// `Blue98`: `0xFFF5FAFF`.
    pub const BLUE98: u32 = 0xFFF5FAFF;
    /// `BlueVariant0`: `0xFF000000`.
    pub const BLUE_VARIANT0: u32 = 0xFF000000;
    /// `BlueVariant10`: `0xFF001F2D`.
    pub const BLUE_VARIANT10: u32 = 0xFF001F2D;
    /// `BlueVariant100`: `0xFFFFFFFF`.
    pub const BLUE_VARIANT100: u32 = 0xFFFFFFFF;
    /// `BlueVariant20`: `0xFF003549`.
    pub const BLUE_VARIANT20: u32 = 0xFF003549;
    /// `BlueVariant30`: `0xFF004D68`.
    pub const BLUE_VARIANT30: u32 = 0xFF004D68;
    /// `BlueVariant40`: `0xFF006788`.
    pub const BLUE_VARIANT40: u32 = 0xFF006788;
    /// `BlueVariant50`: `0xFF0081A8`.
    pub const BLUE_VARIANT50: u32 = 0xFF0081A8;
    /// `BlueVariant60`: `0xFF009DC9`.
    pub const BLUE_VARIANT60: u32 = 0xFF009DC9;
    /// `BlueVariant70`: `0xFF00BBEA`.
    pub const BLUE_VARIANT70: u32 = 0xFF00BBEA;
    /// `BlueVariant80`: `0xFF67D4FF`.
    pub const BLUE_VARIANT80: u32 = 0xFF67D4FF;
    /// `BlueVariant90`: `0xFFBDE9FF`.
    pub const BLUE_VARIANT90: u32 = 0xFFBDE9FF;
    /// `BlueVariant95`: `0xFFE0F4FF`.
    pub const BLUE_VARIANT95: u32 = 0xFFE0F4FF;
    /// `BlueVariant98`: `0xFFF4FAFF`.
    pub const BLUE_VARIANT98: u32 = 0xFFF4FAFF;
    /// `Cyan0`: `0xFF000000`.
    pub const CYAN0: u32 = 0xFF000000;
    /// `Cyan10`: `0xFF001F26`.
    pub const CYAN10: u32 = 0xFF001F26;
    /// `Cyan100`: `0xFFFFFFFF`.
    pub const CYAN100: u32 = 0xFFFFFFFF;
    /// `Cyan20`: `0xFF003641`.
    pub const CYAN20: u32 = 0xFF003641;
    /// `Cyan30`: `0xFF004E5D`.
    pub const CYAN30: u32 = 0xFF004E5D;
    /// `Cyan40`: `0xFF00687C`.
    pub const CYAN40: u32 = 0xFF00687C;
    /// `Cyan50`: `0xFF00839B`.
    pub const CYAN50: u32 = 0xFF00839B;
    /// `Cyan60`: `0xFF009EBB`.
    pub const CYAN60: u32 = 0xFF009EBB;
    /// `Cyan70`: `0xFF00BBDF`.
    pub const CYAN70: u32 = 0xFF00BBDF;
    /// `Cyan80`: `0xFF60D5F3`.
    pub const CYAN80: u32 = 0xFF60D5F3;
    /// `Cyan90`: `0xFFACEDFF`.
    pub const CYAN90: u32 = 0xFFACEDFF;
    /// `Cyan95`: `0xFFD8F6FF`.
    pub const CYAN95: u32 = 0xFFD8F6FF;
    /// `Cyan98`: `0xFFF0FBFF`.
    pub const CYAN98: u32 = 0xFFF0FBFF;
    /// `Error0`: `0xFF000000`.
    pub const ERROR0: u32 = 0xFF000000;
    /// `Error10`: `0xFF410E0B`.
    pub const ERROR10: u32 = 0xFF410E0B;
    /// `Error100`: `0xFFFFFFFF`.
    pub const ERROR100: u32 = 0xFFFFFFFF;
    /// `Error20`: `0xFF601410`.
    pub const ERROR20: u32 = 0xFF601410;
    /// `Error30`: `0xFF8C1D18`.
    pub const ERROR30: u32 = 0xFF8C1D18;
    /// `Error40`: `0xFFB3261E`.
    pub const ERROR40: u32 = 0xFFB3261E;
    /// `Error50`: `0xFFDC362E`.
    pub const ERROR50: u32 = 0xFFDC362E;
    /// `Error60`: `0xFFE46962`.
    pub const ERROR60: u32 = 0xFFE46962;
    /// `Error70`: `0xFFEC928E`.
    pub const ERROR70: u32 = 0xFFEC928E;
    /// `Error80`: `0xFFF2B8B5`.
    pub const ERROR80: u32 = 0xFFF2B8B5;
    /// `Error90`: `0xFFF9DEDC`.
    pub const ERROR90: u32 = 0xFFF9DEDC;
    /// `Error95`: `0xFFFCEEEE`.
    pub const ERROR95: u32 = 0xFFFCEEEE;
    /// `Error98`: `0xFFFFF8F7`.
    pub const ERROR98: u32 = 0xFFFFF8F7;
    /// `Error99`: `0xFFFFFBF9`.
    pub const ERROR99: u32 = 0xFFFFFBF9;
    /// `Green0`: `0xFF000000`.
    pub const GREEN0: u32 = 0xFF000000;
    /// `Green10`: `0xFF002110`.
    pub const GREEN10: u32 = 0xFF002110;
    /// `Green100`: `0xFFFFFFFF`.
    pub const GREEN100: u32 = 0xFFFFFFFF;
    /// `Green20`: `0xFF00381F`.
    pub const GREEN20: u32 = 0xFF00381F;
    /// `Green30`: `0xFF00522C`.
    pub const GREEN30: u32 = 0xFF00522C;
    /// `Green40`: `0xFF006C35`.
    pub const GREEN40: u32 = 0xFF006C35;
    /// `Green50`: `0xFF128937`.
    pub const GREEN50: u32 = 0xFF128937;
    /// `Green60`: `0xFF1AA64A`.
    pub const GREEN60: u32 = 0xFF1AA64A;
    /// `Green70`: `0xFF44C265`.
    pub const GREEN70: u32 = 0xFF44C265;
    /// `Green80`: `0xFF80DA88`.
    pub const GREEN80: u32 = 0xFF80DA88;
    /// `Green90`: `0xFFBEEFBB`.
    pub const GREEN90: u32 = 0xFFBEEFBB;
    /// `Green95`: `0xFFDDF8D8`.
    pub const GREEN95: u32 = 0xFFDDF8D8;
    /// `Green98`: `0xFFF2FCEF`.
    pub const GREEN98: u32 = 0xFFF2FCEF;
    /// `Grey0`: `0xFF000000`.
    pub const GREY0: u32 = 0xFF000000;
    /// `Grey10`: `0xFF1B1B1C`.
    pub const GREY10: u32 = 0xFF1B1B1C;
    /// `Grey100`: `0xFFFFFFFF`.
    pub const GREY100: u32 = 0xFFFFFFFF;
    /// `Grey20`: `0xFF303030`.
    pub const GREY20: u32 = 0xFF303030;
    /// `Grey30`: `0xFF474747`.
    pub const GREY30: u32 = 0xFF474747;
    /// `Grey40`: `0xFF5E5E5E`.
    pub const GREY40: u32 = 0xFF5E5E5E;
    /// `Grey50`: `0xFF777777`.
    pub const GREY50: u32 = 0xFF777777;
    /// `Grey60`: `0xFF919191`.
    pub const GREY60: u32 = 0xFF919191;
    /// `Grey70`: `0xFFABABAB`.
    pub const GREY70: u32 = 0xFFABABAB;
    /// `Grey80`: `0xFFC7C7C7`.
    pub const GREY80: u32 = 0xFFC7C7C7;
    /// `Grey90`: `0xFFE3E3E3`.
    pub const GREY90: u32 = 0xFFE3E3E3;
    /// `Grey95`: `0xFFF2F2F2`.
    pub const GREY95: u32 = 0xFFF2F2F2;
    /// `Grey98`: `0xFFF9F9F9`.
    pub const GREY98: u32 = 0xFFF9F9F9;
    /// `GreyVariant0`: `0xFF000000`.
    pub const GREY_VARIANT0: u32 = 0xFF000000;
    /// `GreyVariant10`: `0xFF191D1C`.
    pub const GREY_VARIANT10: u32 = 0xFF191D1C;
    /// `GreyVariant100`: `0xFFFFFFFF`.
    pub const GREY_VARIANT100: u32 = 0xFFFFFFFF;
    /// `GreyVariant20`: `0xFF2D312F`.
    pub const GREY_VARIANT20: u32 = 0xFF2D312F;
    /// `GreyVariant30`: `0xFF444746`.
    pub const GREY_VARIANT30: u32 = 0xFF444746;
    /// `GreyVariant40`: `0xFF5C5F5E`.
    pub const GREY_VARIANT40: u32 = 0xFF5C5F5E;
    /// `GreyVariant50`: `0xFF747775`.
    pub const GREY_VARIANT50: u32 = 0xFF747775;
    /// `GreyVariant60`: `0xFF8E918F`.
    pub const GREY_VARIANT60: u32 = 0xFF8E918F;
    /// `GreyVariant70`: `0xFFA9ACAA`.
    pub const GREY_VARIANT70: u32 = 0xFFA9ACAA;
    /// `GreyVariant80`: `0xFFC4C7C5`.
    pub const GREY_VARIANT80: u32 = 0xFFC4C7C5;
    /// `GreyVariant90`: `0xFFE1E3E1`.
    pub const GREY_VARIANT90: u32 = 0xFFE1E3E1;
    /// `GreyVariant95`: `0xFFEFF2EF`.
    pub const GREY_VARIANT95: u32 = 0xFFEFF2EF;
    /// `GreyVariant98`: `0xFFF7FAF7`.
    pub const GREY_VARIANT98: u32 = 0xFFF7FAF7;
    /// `Neutral0`: `0xFF000000`.
    pub const NEUTRAL0: u32 = 0xFF000000;
    /// `Neutral10`: `0xFF1D1B20`.
    pub const NEUTRAL10: u32 = 0xFF1D1B20;
    /// `Neutral100`: `0xFFFFFFFF`.
    pub const NEUTRAL100: u32 = 0xFFFFFFFF;
    /// `Neutral12`: `0xFF211F26`.
    pub const NEUTRAL12: u32 = 0xFF211F26;
    /// `Neutral17`: `0xFF2B2930`.
    pub const NEUTRAL17: u32 = 0xFF2B2930;
    /// `Neutral20`: `0xFF322F35`.
    pub const NEUTRAL20: u32 = 0xFF322F35;
    /// `Neutral22`: `0xFF36343B`.
    pub const NEUTRAL22: u32 = 0xFF36343B;
    /// `Neutral24`: `0xFF3B383E`.
    pub const NEUTRAL24: u32 = 0xFF3B383E;
    /// `Neutral30`: `0xFF48464C`.
    pub const NEUTRAL30: u32 = 0xFF48464C;
    /// `Neutral4`: `0xFF0F0D13`.
    pub const NEUTRAL4: u32 = 0xFF0F0D13;
    /// `Neutral40`: `0xFF605D64`.
    pub const NEUTRAL40: u32 = 0xFF605D64;
    /// `Neutral50`: `0xFF79767D`.
    pub const NEUTRAL50: u32 = 0xFF79767D;
    /// `Neutral6`: `0xFF141218`.
    pub const NEUTRAL6: u32 = 0xFF141218;
    /// `Neutral60`: `0xFF938F96`.
    pub const NEUTRAL60: u32 = 0xFF938F96;
    /// `Neutral70`: `0xFFAEA9B1`.
    pub const NEUTRAL70: u32 = 0xFFAEA9B1;
    /// `Neutral80`: `0xFFCAC5CD`.
    pub const NEUTRAL80: u32 = 0xFFCAC5CD;
    /// `Neutral87`: `0xFFDED8E1`.
    pub const NEUTRAL87: u32 = 0xFFDED8E1;
    /// `Neutral90`: `0xFFE6E0E9`.
    pub const NEUTRAL90: u32 = 0xFFE6E0E9;
    /// `Neutral92`: `0xFFECE6F0`.
    pub const NEUTRAL92: u32 = 0xFFECE6F0;
    /// `Neutral94`: `0xFFF3EDF7`.
    pub const NEUTRAL94: u32 = 0xFFF3EDF7;
    /// `Neutral95`: `0xFFF5EFF7`.
    pub const NEUTRAL95: u32 = 0xFFF5EFF7;
    /// `Neutral96`: `0xFFF7F2FA`.
    pub const NEUTRAL96: u32 = 0xFFF7F2FA;
    /// `Neutral98`: `0xFFFEF7FF`.
    pub const NEUTRAL98: u32 = 0xFFFEF7FF;
    /// `Neutral99`: `0xFFFFFBFF`.
    pub const NEUTRAL99: u32 = 0xFFFFFBFF;
    /// `NeutralVariant0`: `0xFF000000`.
    pub const NEUTRAL_VARIANT0: u32 = 0xFF000000;
    /// `NeutralVariant10`: `0xFF1D1A22`.
    pub const NEUTRAL_VARIANT10: u32 = 0xFF1D1A22;
    /// `NeutralVariant100`: `0xFFFFFFFF`.
    pub const NEUTRAL_VARIANT100: u32 = 0xFFFFFFFF;
    /// `NeutralVariant20`: `0xFF322F37`.
    pub const NEUTRAL_VARIANT20: u32 = 0xFF322F37;
    /// `NeutralVariant30`: `0xFF49454F`.
    pub const NEUTRAL_VARIANT30: u32 = 0xFF49454F;
    /// `NeutralVariant40`: `0xFF605D66`.
    pub const NEUTRAL_VARIANT40: u32 = 0xFF605D66;
    /// `NeutralVariant50`: `0xFF79747E`.
    pub const NEUTRAL_VARIANT50: u32 = 0xFF79747E;
    /// `NeutralVariant60`: `0xFF938F99`.
    pub const NEUTRAL_VARIANT60: u32 = 0xFF938F99;
    /// `NeutralVariant70`: `0xFFAEA9B4`.
    pub const NEUTRAL_VARIANT70: u32 = 0xFFAEA9B4;
    /// `NeutralVariant80`: `0xFFCAC4D0`.
    pub const NEUTRAL_VARIANT80: u32 = 0xFFCAC4D0;
    /// `NeutralVariant90`: `0xFFE7E0EC`.
    pub const NEUTRAL_VARIANT90: u32 = 0xFFE7E0EC;
    /// `NeutralVariant95`: `0xFFF5EEFA`.
    pub const NEUTRAL_VARIANT95: u32 = 0xFFF5EEFA;
    /// `NeutralVariant98`: `0xFFFDF7FF`.
    pub const NEUTRAL_VARIANT98: u32 = 0xFFFDF7FF;
    /// `NeutralVariant99`: `0xFFFFFBFE`.
    pub const NEUTRAL_VARIANT99: u32 = 0xFFFFFBFE;
    /// `Orange0`: `0xFF000000`.
    pub const ORANGE0: u32 = 0xFF000000;
    /// `Orange10`: `0xFF321200`.
    pub const ORANGE10: u32 = 0xFF321200;
    /// `Orange100`: `0xFFFFFFFF`.
    pub const ORANGE100: u32 = 0xFFFFFFFF;
    /// `Orange20`: `0xFF522302`.
    pub const ORANGE20: u32 = 0xFF522302;
    /// `Orange30`: `0xFF753403`.
    pub const ORANGE30: u32 = 0xFF753403;
    /// `Orange40`: `0xFF9A4600`.
    pub const ORANGE40: u32 = 0xFF9A4600;
    /// `Orange50`: `0xFFC05A01`.
    pub const ORANGE50: u32 = 0xFFC05A01;
    /// `Orange60`: `0xFFE86E00`.
    pub const ORANGE60: u32 = 0xFFE86E00;
    /// `Orange70`: `0xFFFF8D41`.
    pub const ORANGE70: u32 = 0xFFFF8D41;
    /// `Orange80`: `0xFFFFB683`.
    pub const ORANGE80: u32 = 0xFFFFB683;
    /// `Orange90`: `0xFFFFDCC3`.
    pub const ORANGE90: u32 = 0xFFFFDCC3;
    /// `Orange95`: `0xFFFFEDE1`.
    pub const ORANGE95: u32 = 0xFFFFEDE1;
    /// `Orange98`: `0xFFFFF8F4`.
    pub const ORANGE98: u32 = 0xFFFFF8F4;
    /// `Pink0`: `0xFF000000`.
    pub const PINK0: u32 = 0xFF000000;
    /// `Pink10`: `0xFF3D0023`.
    pub const PINK10: u32 = 0xFF3D0023;
    /// `Pink100`: `0xFFFFFFFF`.
    pub const PINK100: u32 = 0xFFFFFFFF;
    /// `Pink20`: `0xFF620438`.
    pub const PINK20: u32 = 0xFF620438;
    /// `Pink30`: `0xFF8D0053`.
    pub const PINK30: u32 = 0xFF8D0053;
    /// `Pink40`: `0xFFB60D6E`.
    pub const PINK40: u32 = 0xFFB60D6E;
    /// `Pink50`: `0xFFDC258D`.
    pub const PINK50: u32 = 0xFFDC258D;
    /// `Pink60`: `0xFFF94AAB`.
    pub const PINK60: u32 = 0xFFF94AAB;
    /// `Pink70`: `0xFFFF7DD2`.
    pub const PINK70: u32 = 0xFFFF7DD2;
    /// `Pink80`: `0xFFFFAEE4`.
    pub const PINK80: u32 = 0xFFFFAEE4;
    /// `Pink90`: `0xFFFFD8EF`.
    pub const PINK90: u32 = 0xFFFFD8EF;
    /// `Pink95`: `0xFFFFECF6`.
    pub const PINK95: u32 = 0xFFFFECF6;
    /// `Pink98`: `0xFFFFF7FC`.
    pub const PINK98: u32 = 0xFFFFF7FC;
    /// `Primary0`: `0xFF000000`.
    pub const PRIMARY0: u32 = 0xFF000000;
    /// `Primary10`: `0xFF21005D`.
    pub const PRIMARY10: u32 = 0xFF21005D;
    /// `Primary100`: `0xFFFFFFFF`.
    pub const PRIMARY100: u32 = 0xFFFFFFFF;
    /// `Primary20`: `0xFF381E72`.
    pub const PRIMARY20: u32 = 0xFF381E72;
    /// `Primary30`: `0xFF4F378B`.
    pub const PRIMARY30: u32 = 0xFF4F378B;
    /// `Primary40`: `0xFF6750A4`.
    pub const PRIMARY40: u32 = 0xFF6750A4;
    /// `Primary50`: `0xFF7F67BE`.
    pub const PRIMARY50: u32 = 0xFF7F67BE;
    /// `Primary60`: `0xFF9A82DB`.
    pub const PRIMARY60: u32 = 0xFF9A82DB;
    /// `Primary70`: `0xFFB69DF8`.
    pub const PRIMARY70: u32 = 0xFFB69DF8;
    /// `Primary80`: `0xFFD0BCFF`.
    pub const PRIMARY80: u32 = 0xFFD0BCFF;
    /// `Primary90`: `0xFFEADDFF`.
    pub const PRIMARY90: u32 = 0xFFEADDFF;
    /// `Primary95`: `0xFFF6EDFF`.
    pub const PRIMARY95: u32 = 0xFFF6EDFF;
    /// `Primary98`: `0xFFFEF7FF`.
    pub const PRIMARY98: u32 = 0xFFFEF7FF;
    /// `Primary99`: `0xFFFFFBFE`.
    pub const PRIMARY99: u32 = 0xFFFFFBFE;
    /// `Purple0`: `0xFF000000`.
    pub const PURPLE0: u32 = 0xFF000000;
    /// `Purple10`: `0xFF280255`.
    pub const PURPLE10: u32 = 0xFF280255;
    /// `Purple100`: `0xFFFFFFFF`.
    pub const PURPLE100: u32 = 0xFFFFFFFF;
    /// `Purple20`: `0xFF400B84`.
    pub const PURPLE20: u32 = 0xFF400B84;
    /// `Purple30`: `0xFF5629A4`.
    pub const PURPLE30: u32 = 0xFF5629A4;
    /// `Purple40`: `0xFF7438D2`.
    pub const PURPLE40: u32 = 0xFF7438D2;
    /// `Purple50`: `0xFF9254EA`.
    pub const PURPLE50: u32 = 0xFF9254EA;
    /// `Purple60`: `0xFFAD72FF`.
    pub const PURPLE60: u32 = 0xFFAD72FF;
    /// `Purple70`: `0xFFC597FF`.
    pub const PURPLE70: u32 = 0xFFC597FF;
    /// `Purple80`: `0xFFD9BAFD`.
    pub const PURPLE80: u32 = 0xFFD9BAFD;
    /// `Purple90`: `0xFFEEDCFE`.
    pub const PURPLE90: u32 = 0xFFEEDCFE;
    /// `Purple95`: `0xFFF7ECFE`.
    pub const PURPLE95: u32 = 0xFFF7ECFE;
    /// `Purple98`: `0xFFFDF8FF`.
    pub const PURPLE98: u32 = 0xFFFDF8FF;
    /// `Red0`: `0xFF000000`.
    pub const RED0: u32 = 0xFF000000;
    /// `Red10`: `0xFF3A0907`.
    pub const RED10: u32 = 0xFF3A0907;
    /// `Red100`: `0xFFFFFFFF`.
    pub const RED100: u32 = 0xFFFFFFFF;
    /// `Red20`: `0xFF60150F`.
    pub const RED20: u32 = 0xFF60150F;
    /// `Red30`: `0xFF8A1A16`.
    pub const RED30: u32 = 0xFF8A1A16;
    /// `Red40`: `0xFFB3251E`.
    pub const RED40: u32 = 0xFFB3251E;
    /// `Red50`: `0xFFDB372D`.
    pub const RED50: u32 = 0xFFDB372D;
    /// `Red60`: `0xFFF55E57`.
    pub const RED60: u32 = 0xFFF55E57;
    /// `Red70`: `0xFFFF8983`.
    pub const RED70: u32 = 0xFFFF8983;
    /// `Red80`: `0xFFFFB3AE`.
    pub const RED80: u32 = 0xFFFFB3AE;
    /// `Red90`: `0xFFFFDADC`.
    pub const RED90: u32 = 0xFFFFDADC;
    /// `Red95`: `0xFFFFECEE`.
    pub const RED95: u32 = 0xFFFFECEE;
    /// `Red98`: `0xFFFFF8F8`.
    pub const RED98: u32 = 0xFFFFF8F8;
    /// `Secondary0`: `0xFF000000`.
    pub const SECONDARY0: u32 = 0xFF000000;
    /// `Secondary10`: `0xFF1D192B`.
    pub const SECONDARY10: u32 = 0xFF1D192B;
    /// `Secondary100`: `0xFFFFFFFF`.
    pub const SECONDARY100: u32 = 0xFFFFFFFF;
    /// `Secondary20`: `0xFF332D41`.
    pub const SECONDARY20: u32 = 0xFF332D41;
    /// `Secondary30`: `0xFF4A4458`.
    pub const SECONDARY30: u32 = 0xFF4A4458;
    /// `Secondary40`: `0xFF625B71`.
    pub const SECONDARY40: u32 = 0xFF625B71;
    /// `Secondary50`: `0xFF7A7289`.
    pub const SECONDARY50: u32 = 0xFF7A7289;
    /// `Secondary60`: `0xFF958DA5`.
    pub const SECONDARY60: u32 = 0xFF958DA5;
    /// `Secondary70`: `0xFFB0A7C0`.
    pub const SECONDARY70: u32 = 0xFFB0A7C0;
    /// `Secondary80`: `0xFFCCC2DC`.
    pub const SECONDARY80: u32 = 0xFFCCC2DC;
    /// `Secondary90`: `0xFFE8DEF8`.
    pub const SECONDARY90: u32 = 0xFFE8DEF8;
    /// `Secondary95`: `0xFFF6EDFF`.
    pub const SECONDARY95: u32 = 0xFFF6EDFF;
    /// `Secondary98`: `0xFFFEF7FF`.
    pub const SECONDARY98: u32 = 0xFFFEF7FF;
    /// `Secondary99`: `0xFFFFFBFE`.
    pub const SECONDARY99: u32 = 0xFFFFFBFE;
    /// `Tertiary0`: `0xFF000000`.
    pub const TERTIARY0: u32 = 0xFF000000;
    /// `Tertiary10`: `0xFF31111D`.
    pub const TERTIARY10: u32 = 0xFF31111D;
    /// `Tertiary100`: `0xFFFFFFFF`.
    pub const TERTIARY100: u32 = 0xFFFFFFFF;
    /// `Tertiary20`: `0xFF492532`.
    pub const TERTIARY20: u32 = 0xFF492532;
    /// `Tertiary30`: `0xFF633B48`.
    pub const TERTIARY30: u32 = 0xFF633B48;
    /// `Tertiary40`: `0xFF7D5260`.
    pub const TERTIARY40: u32 = 0xFF7D5260;
    /// `Tertiary50`: `0xFF986977`.
    pub const TERTIARY50: u32 = 0xFF986977;
    /// `Tertiary60`: `0xFFB58392`.
    pub const TERTIARY60: u32 = 0xFFB58392;
    /// `Tertiary70`: `0xFFD29DAC`.
    pub const TERTIARY70: u32 = 0xFFD29DAC;
    /// `Tertiary80`: `0xFFEFB8C8`.
    pub const TERTIARY80: u32 = 0xFFEFB8C8;
    /// `Tertiary90`: `0xFFFFD8E4`.
    pub const TERTIARY90: u32 = 0xFFFFD8E4;
    /// `Tertiary95`: `0xFFFFECF1`.
    pub const TERTIARY95: u32 = 0xFFFFECF1;
    /// `Tertiary98`: `0xFFFFF8F8`.
    pub const TERTIARY98: u32 = 0xFFFFF8F8;
    /// `Tertiary99`: `0xFFFFFBFA`.
    pub const TERTIARY99: u32 = 0xFFFFFBFA;
    /// `White`: `0xFFFFFFFF`.
    pub const WHITE: u32 = 0xFFFFFFFF;
    /// `Yellow0`: `0xFF000000`.
    pub const YELLOW0: u32 = 0xFF000000;
    /// `Yellow10`: `0xFF2F1400`.
    pub const YELLOW10: u32 = 0xFF2F1400;
    /// `Yellow100`: `0xFFFFFFFF`.
    pub const YELLOW100: u32 = 0xFFFFFFFF;
    /// `Yellow20`: `0xFF4D2600`.
    pub const YELLOW20: u32 = 0xFF4D2600;
    /// `Yellow30`: `0xFF6D3A01`.
    pub const YELLOW30: u32 = 0xFF6D3A01;
    /// `Yellow40`: `0xFF8F4E06`.
    pub const YELLOW40: u32 = 0xFF8F4E06;
    /// `Yellow50`: `0xFFB16300`.
    pub const YELLOW50: u32 = 0xFFB16300;
    /// `Yellow60`: `0xFFD37B00`.
    pub const YELLOW60: u32 = 0xFFD37B00;
    /// `Yellow70`: `0xFFEF9800`.
    pub const YELLOW70: u32 = 0xFFEF9800;
    /// `Yellow80`: `0xFFFCBD00`.
    pub const YELLOW80: u32 = 0xFFFCBD00;
    /// `Yellow90`: `0xFFFFE07C`.
    pub const YELLOW90: u32 = 0xFFFFE07C;
    /// `Yellow95`: `0xFFFFF2B4`.
    pub const YELLOW95: u32 = 0xFFFFF2B4;
    /// `Yellow98`: `0xFFFFFADE`.
    pub const YELLOW98: u32 = 0xFFFFFADE;
}

/// `PlainTooltipTokens` in Compose.
pub mod plain_tooltip {
    /// `ContainerColor`: [`ColorKey::InverseSurface`](super::ColorKey::InverseSurface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `SupportingTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SupportingTextType`: [`TypeKey::BodySmall`](super::TypeKey::BodySmall).
    pub const SUPPORTING_TEXT_TYPE: super::TypeKey = super::TypeKey::BodySmall;
    /// `GapTrigger`: 4 dp.
    pub const GAP_TRIGGER: f32 = super::measurement::SPACE50;
    /// `MaxHeight`: 56 dp.
    pub const MAX_HEIGHT: f32 = 56.0;
    /// `MaxWidth`: 320 dp.
    pub const MAX_WIDTH: f32 = 320.0;
    /// `MinHeight`: 24 dp.
    pub const MIN_HEIGHT: f32 = 24.0;
    /// `MinWidth`: 40 dp.
    pub const MIN_WIDTH: f32 = 40.0;
    /// `PaddingHorizontal`: 8 dp.
    pub const PADDING_HORIZONTAL: f32 = super::measurement::SPACE100;
    /// `PaddingVertical`: 4 dp.
    pub const PADDING_VERTICAL: f32 = super::measurement::SPACE50;
}

/// `PrimaryNavigationTabTokens` in Compose.
pub mod primary_navigation_tab {
    /// `ActiveFocusIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveFocusLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveHoverIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveHoverLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveIndicatorColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActivePressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActivePressedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `InactiveFocusIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveFocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveHoverIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveHoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InactiveLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InactivePressedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactivePressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `LabelTextFont`: [`TypeKey::TitleSmall`](super::TypeKey::TitleSmall).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    /// `ActiveIndicatorHeight`: 3 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 3.0;
    /// `ActiveIndicatorShape`: corners of 3 dp.
    pub const ACTIVE_INDICATOR_SHAPE: [f32; 4] = [3.0; 4];
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ContainerHeight`: 48 dp.
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `LargeContainerHeight`: 64 dp.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 64.0;
}

/// `ProgressIndicatorTokens` in Compose.
pub mod progress_indicator {
    /// `ActiveIndicatorColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ACTIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `StopColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const STOP_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `StopShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const STOP_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `TrackColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `TrackShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
}

/// `RadioButtonTokens` in Compose.
pub mod radio_button {
    /// `DisabledSelectedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledUnselectedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedFocusIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedHoverIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedPressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedFocusIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedHoverIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `UnselectedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSelectedIconOpacity`: 0.38.
    pub const DISABLED_SELECTED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledUnselectedIconOpacity`: 0.38.
    pub const DISABLED_UNSELECTED_ICON_OPACITY: f32 = 0.38;
    /// `IconSize`: 20 dp.
    pub const ICON_SIZE: f32 = 20.0;
    /// `StateLayerSize`: 40 dp.
    pub const STATE_LAYER_SIZE: f32 = 40.0;
}

/// `ReorderListTokens` in Compose.
pub mod reorder_list {
    /// `ItemContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `ItemDropZoneColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const ITEM_DROP_ZONE_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ItemLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemOverlineColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
}

/// `RevealListTokens` in Compose.
pub mod reveal_list {
    /// `ItemActionButtonIconIconColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ITEM_ACTION_BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `ItemActionIconButtonContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ITEM_ACTION_ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ItemButtonIconIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const ITEM_BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `ItemContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ItemContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemIconButtonActionContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_ICON_BUTTON_ACTION_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `ItemIconButtonContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const ITEM_ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `ItemIconButtonContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ITEM_ICON_BUTTON_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ItemSegmentedContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const ITEM_SEGMENTED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
}

/// `RichTooltipTokens` in Compose.
pub mod rich_tooltip {
    /// `ActionFocusLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActionHoverLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActionLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActionLabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const ACTION_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ActionPressedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTION_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ContainerShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `SubheadColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUBHEAD_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SubheadFont`: [`TypeKey::TitleSmall`](super::TypeKey::TitleSmall).
    pub const SUBHEAD_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    /// `SupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingTextFont`: [`TypeKey::BodyMedium`](super::TypeKey::BodyMedium).
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    /// `ContainerElevation`: 3 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
}

/// `ScrimTokens` in Compose.
pub mod scrim {
    /// `ContainerColor`: [`ColorKey::Scrim`](super::ColorKey::Scrim).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Scrim;
    /// `ContainerOpacity`: 0.32.
    pub const CONTAINER_OPACITY: f32 = 0.32;
}

/// `SearchBarTokens` in Compose.
pub mod search_bar {
    /// `AvatarShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainedMotionSpring`: [`MotionKey::FastSpatial`](super::MotionKey::FastSpatial).
    pub const CONTAINED_MOTION_SPRING: super::MotionKey = super::MotionKey::FastSpatial;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHigh`](super::ColorKey::SurfaceContainerHigh).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `HoverSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InputTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `LeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `PressedSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SupportingTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `TrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `AvatarSize`: 30 dp.
    pub const AVATAR_SIZE: f32 = 30.0;
    /// `ContainedActionsTrailingTrailingSpace`: 4 dp.
    pub const CONTAINED_ACTIONS_TRAILING_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    /// `ContainedAvatarTargetSize`: 48 dp.
    pub const CONTAINED_AVATAR_TARGET_SIZE: f32 = 48.0;
    /// `ContainedIconLabelGap`: 4 dp.
    pub const CONTAINED_ICON_LABEL_GAP: f32 = super::measurement::SPACE50;
    /// `ContainedLeadingMargin`: 24 dp.
    pub const CONTAINED_LEADING_MARGIN: f32 = super::measurement::SPACE300;
    /// `ContainedLeadingSpace`: 4 dp.
    pub const CONTAINED_LEADING_SPACE: f32 = super::measurement::SPACE50;
    /// `ContainedNoActionsLeadingSpace`: 16 dp.
    pub const CONTAINED_NO_ACTIONS_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `ContainedNoActionsTrailingSpace`: 16 dp.
    pub const CONTAINED_NO_ACTIONS_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    /// `ContainedTrailingActionsGap`: 0 dp.
    pub const CONTAINED_TRAILING_ACTIONS_GAP: f32 = super::measurement::SPACE0;
    /// `ContainedTrailingActionsLeadingSpace`: 4 dp.
    pub const CONTAINED_TRAILING_ACTIONS_LEADING_SPACE: f32 = super::measurement::SPACE50;
    /// `ContainedTrailingMargin`: 24 dp.
    pub const CONTAINED_TRAILING_MARGIN: f32 = super::measurement::SPACE300;
    /// `ContainedTrailingSpace`: 4 dp.
    pub const CONTAINED_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `LabelTrailingTrailingIconIconSpace`: 16 dp.
    pub const LABEL_TRAILING_TRAILING_ICON_ICON_SPACE: f32 = super::measurement::SPACE200;
    /// `LeadingLeadingIconIconLabelSpace`: 16 dp.
    pub const LEADING_LEADING_ICON_ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    /// `LeadingSpace`: 16 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `TrailingSpace`: 16 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `SearchViewTokens` in Compose.
pub mod search_view {
    /// `ContainedBackgroundColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const CONTAINED_BACKGROUND_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ContainedDockedBarShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINED_DOCKED_BAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ContainedDockedResultsShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const CONTAINED_DOCKED_RESULTS_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHigh`](super::ColorKey::SurfaceContainerHigh).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    /// `DividerColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const DIVIDER_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `DockedContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const DOCKED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `FullScreenContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const FULL_SCREEN_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `HeaderInputTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HEADER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HeaderInputTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const HEADER_INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `HeaderLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HEADER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HeaderSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeaderSupportingTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const HEADER_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `HeaderTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ContainedDockedBarResultsGap`: 2 dp.
    pub const CONTAINED_DOCKED_BAR_RESULTS_GAP: f32 = super::measurement::SPACE25;
    /// `ContainedFullScreenBarContainerHeight`: 56 dp.
    pub const CONTAINED_FULL_SCREEN_BAR_CONTAINER_HEIGHT: f32 = 56.0;
    /// `ContainedIconLabelGap`: 4 dp.
    pub const CONTAINED_ICON_LABEL_GAP: f32 = super::measurement::SPACE50;
    /// `ContainedLeadingMargin`: 12 dp.
    pub const CONTAINED_LEADING_MARGIN: f32 = super::measurement::SPACE150;
    /// `ContainedTrailingMargin`: 12 dp.
    pub const CONTAINED_TRAILING_MARGIN: f32 = super::measurement::SPACE150;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `DockedHeaderContainerHeight`: 56 dp.
    pub const DOCKED_HEADER_CONTAINER_HEIGHT: f32 = 56.0;
    /// `FullScreenHeaderContainerHeight`: 72 dp.
    pub const FULL_SCREEN_HEADER_CONTAINER_HEIGHT: f32 = 72.0;
    /// `LabelTrailingTrailingIconIconSpace`: 16 dp.
    pub const LABEL_TRAILING_TRAILING_ICON_ICON_SPACE: f32 = super::measurement::SPACE200;
    /// `LeadingLeadingIconIconLabelSpace`: 16 dp.
    pub const LEADING_LEADING_ICON_ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    /// `LeadingSpace`: 16 dp.
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `TrailingSpace`: 16 dp.
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

/// `SecondaryNavigationTabTokens` in Compose.
pub mod secondary_navigation_tab {
    /// `ActiveIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ActiveIndicatorColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ContainerColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `ContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `FocusIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `HoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `InactiveIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `InactiveLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelTextFont`: [`TypeKey::TitleSmall`](super::TypeKey::TitleSmall).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    /// `PressedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `PressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ActiveIndicatorHeight`: 2 dp.
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
    /// `ContainerElevation`: 0 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ContainerHeight`: 48 dp.
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
}

/// `SegmentedMenuTokens` in Compose.
pub mod segmented_menu {
    /// `ActiveContainerShape`: 24 dp.
    pub const ACTIVE_CONTAINER_SHAPE: f32 = 24.0;
    /// `ContainerElevation`: 3 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `ContainerShape`: [`ShapeKey::CornerLarge`](super::ShapeKey::CornerLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    /// `GroupContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const GROUP_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `GroupPadding`: 4 dp.
    pub const GROUP_PADDING: f32 = 4.0;
    /// `GroupShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const GROUP_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `HorizontalContainerBottomSpace`: 8 dp.
    pub const HORIZONTAL_CONTAINER_BOTTOM_SPACE: f32 = 8.0;
    /// `HorizontalContainerTopSpace`: 8 dp.
    pub const HORIZONTAL_CONTAINER_TOP_SPACE: f32 = 8.0;
    /// `HorizontalIconOnlyItemBottomSpace`: 16 dp.
    pub const HORIZONTAL_ICON_ONLY_ITEM_BOTTOM_SPACE: f32 = 16.0;
    /// `HorizontalIconOnlyItemLeadingSpace`: 16 dp.
    pub const HORIZONTAL_ICON_ONLY_ITEM_LEADING_SPACE: f32 = 16.0;
    /// `HorizontalIconOnlyItemSelectedShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const HORIZONTAL_ICON_ONLY_ITEM_SELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `HorizontalIconOnlyItemTopSpace`: 16 dp.
    pub const HORIZONTAL_ICON_ONLY_ITEM_TOP_SPACE: f32 = 16.0;
    /// `HorizontalIconOnlyItemTrailingSpace`: 16 dp.
    pub const HORIZONTAL_ICON_ONLY_ITEM_TRAILING_SPACE: f32 = 16.0;
    /// `HorizontalIconOnlySegmentedGap`: 4 dp.
    pub const HORIZONTAL_ICON_ONLY_SEGMENTED_GAP: f32 = 4.0;
    /// `HorizontalItemBetweenSpace`: 12 dp.
    pub const HORIZONTAL_ITEM_BETWEEN_SPACE: f32 = 12.0;
    /// `HorizontalItemBottomSpace`: 6 dp.
    pub const HORIZONTAL_ITEM_BOTTOM_SPACE: f32 = 6.0;
    /// `HorizontalItemFocusedShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const HORIZONTAL_ITEM_FOCUSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `HorizontalItemHoveredShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const HORIZONTAL_ITEM_HOVERED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `HorizontalItemLeadingSpace`: 12 dp.
    pub const HORIZONTAL_ITEM_LEADING_SPACE: f32 = 12.0;
    /// `HorizontalItemPressedShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const HORIZONTAL_ITEM_PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `HorizontalItemSelectedFocusedShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const HORIZONTAL_ITEM_SELECTED_FOCUSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `HorizontalItemSelectedHoveredShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const HORIZONTAL_ITEM_SELECTED_HOVERED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `HorizontalItemSelectedPressedShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const HORIZONTAL_ITEM_SELECTED_PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `HorizontalItemTopSpace`: 6 dp.
    pub const HORIZONTAL_ITEM_TOP_SPACE: f32 = 6.0;
    /// `HorizontalItemTrailingSpace`: 12 dp.
    pub const HORIZONTAL_ITEM_TRAILING_SPACE: f32 = 12.0;
    /// `HorizontalSegmentedGap`: 2 dp.
    pub const HORIZONTAL_SEGMENTED_GAP: f32 = 2.0;
    /// `InactiveContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const INACTIVE_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `Item`: 44 dp.
    pub const ITEM: f32 = 44.0;
    /// `ItemBetweenSpace`: 12 dp.
    pub const ITEM_BETWEEN_SPACE: f32 = 12.0;
    /// `ItemBottomSpace`: 8 dp.
    pub const ITEM_BOTTOM_SPACE: f32 = 8.0;
    /// `ItemFirstChildInnerCornerCornerSize`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const ITEM_FIRST_CHILD_INNER_CORNER_CORNER_SIZE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `ItemFirstChildShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const ITEM_FIRST_CHILD_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `ItemFocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const ITEM_FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `ItemLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const ITEM_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `ItemLastChildInnerCornerCornerSize`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const ITEM_LAST_CHILD_INNER_CORNER_CORNER_SIZE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `ItemLastChildShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const ITEM_LAST_CHILD_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `ItemLeadingIconSize`: 20 dp.
    pub const ITEM_LEADING_ICON_SIZE: f32 = 20.0;
    /// `ItemLeadingSpace`: 16 dp.
    pub const ITEM_LEADING_SPACE: f32 = 16.0;
    /// `ItemSelectedShape`: [`ShapeKey::CornerMedium`](super::ShapeKey::CornerMedium).
    pub const ITEM_SELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    /// `ItemShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const ITEM_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `ItemSupportingTextFont`: [`TypeKey::BodyMedium`](super::TypeKey::BodyMedium).
    pub const ITEM_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    /// `ItemTopSpace`: 8 dp.
    pub const ITEM_TOP_SPACE: f32 = 8.0;
    /// `ItemTrailingIconSize`: 20 dp.
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 20.0;
    /// `ItemTrailingSpace`: 16 dp.
    pub const ITEM_TRAILING_SPACE: f32 = 16.0;
    /// `ItemTrailingSupportingTextFont`: [`TypeKey::LabelSmall`](super::TypeKey::LabelSmall).
    pub const ITEM_TRAILING_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    /// `SegmentedGap`: 2 dp.
    pub const SEGMENTED_GAP: f32 = 2.0;
}

/// `ShapeTokens` in Compose.
pub mod shape {
    /// `CornerExtraExtraLarge`: corners of 48 dp.
    pub const CORNER_EXTRA_EXTRA_LARGE: [f32; 4] = [48.0; 4];
    /// `CornerExtraLarge`: corners of 28 dp.
    pub const CORNER_EXTRA_LARGE: [f32; 4] = [28.0; 4];
    /// `CornerExtraLargeIncreased`: corners of 32 dp.
    pub const CORNER_EXTRA_LARGE_INCREASED: [f32; 4] = [32.0; 4];
    /// `CornerExtraLargeTop`: corners of 28, 28, 0, 0 dp.
    pub const CORNER_EXTRA_LARGE_TOP: [f32; 4] = [28.0, 28.0, 0.0, 0.0];
    /// `CornerExtraSmall`: corners of 4 dp.
    pub const CORNER_EXTRA_SMALL: [f32; 4] = [4.0; 4];
    /// `CornerExtraSmallTop`: corners of 4, 4, 0, 0 dp.
    pub const CORNER_EXTRA_SMALL_TOP: [f32; 4] = [4.0, 4.0, 0.0, 0.0];
    /// `CornerFull`: round ends.
    pub const CORNER_FULL: [f32; 4] = [f32::INFINITY; 4];
    /// `CornerLarge`: corners of 16 dp.
    pub const CORNER_LARGE: [f32; 4] = [16.0; 4];
    /// `CornerLargeEnd`: corners of 0, 16, 16, 0 dp.
    pub const CORNER_LARGE_END: [f32; 4] = [0.0, 16.0, 16.0, 0.0];
    /// `CornerLargeIncreased`: corners of 20 dp.
    pub const CORNER_LARGE_INCREASED: [f32; 4] = [20.0; 4];
    /// `CornerLargeStart`: corners of 16, 0, 0, 16 dp.
    pub const CORNER_LARGE_START: [f32; 4] = [16.0, 0.0, 0.0, 16.0];
    /// `CornerLargeTop`: corners of 16, 16, 0, 0 dp.
    pub const CORNER_LARGE_TOP: [f32; 4] = [16.0, 16.0, 0.0, 0.0];
    /// `CornerMedium`: corners of 12 dp.
    pub const CORNER_MEDIUM: [f32; 4] = [12.0; 4];
    /// `CornerNone`: sharp corners.
    pub const CORNER_NONE: [f32; 4] = [0.0; 4];
    /// `CornerSmall`: corners of 8 dp.
    pub const CORNER_SMALL: [f32; 4] = [8.0; 4];
    /// `CornerValueExtraExtraLarge`: 48 dp.
    pub const CORNER_VALUE_EXTRA_EXTRA_LARGE: f32 = 48.0;
    /// `CornerValueExtraLarge`: 28 dp.
    pub const CORNER_VALUE_EXTRA_LARGE: f32 = 28.0;
    /// `CornerValueExtraLargeIncreased`: 32 dp.
    pub const CORNER_VALUE_EXTRA_LARGE_INCREASED: f32 = 32.0;
    /// `CornerValueExtraSmall`: 4 dp.
    pub const CORNER_VALUE_EXTRA_SMALL: f32 = 4.0;
    /// `CornerValueLarge`: 16 dp.
    pub const CORNER_VALUE_LARGE: f32 = 16.0;
    /// `CornerValueLargeIncreased`: 20 dp.
    pub const CORNER_VALUE_LARGE_INCREASED: f32 = 20.0;
    /// `CornerValueMedium`: 12 dp.
    pub const CORNER_VALUE_MEDIUM: f32 = 12.0;
    /// `CornerValueNone`: 0 dp.
    pub const CORNER_VALUE_NONE: f32 = 0.0;
    /// `CornerValueSmall`: 8 dp.
    pub const CORNER_VALUE_SMALL: f32 = 8.0;
}

/// `SheetBottomTokens` in Compose.
pub mod sheet_bottom {
    /// `DockedContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const DOCKED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `DockedContainerShape`: [`ShapeKey::CornerExtraLargeTop`](super::ShapeKey::CornerExtraLargeTop).
    pub const DOCKED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLargeTop;
    /// `DockedDragHandleColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DOCKED_DRAG_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DockedMinimizedContainerShape`: [`ShapeKey::CornerNone`](super::ShapeKey::CornerNone).
    pub const DOCKED_MINIMIZED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `DockedDragHandleHeight`: 4 dp.
    pub const DOCKED_DRAG_HANDLE_HEIGHT: f32 = 4.0;
    /// `DockedDragHandleWidth`: 32 dp.
    pub const DOCKED_DRAG_HANDLE_WIDTH: f32 = 32.0;
    /// `DockedModalContainerElevation`: 1 dp.
    pub const DOCKED_MODAL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `DockedStandardContainerElevation`: 1 dp.
    pub const DOCKED_STANDARD_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
}

/// `SliderTokens` in Compose.
pub mod slider {
    /// `ActiveHandleColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_HANDLE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveHandleShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ACTIVE_HANDLE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ActiveStopIndicatorContainerColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const ACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `ActiveTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ActiveTrackOuterCornerCornerSize`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ACTIVE_TRACK_OUTER_CORNER_CORNER_SIZE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ActiveTrackShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const ACTIVE_TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `DisabledActiveStopIndicatorContainerColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const DISABLED_ACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `DisabledActiveTrackColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledHandleColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledInactiveStopIndicatorContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_INACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledInactiveTrackColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusActiveTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusInactiveTrackColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const FOCUS_INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `HandleColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HANDLE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HandleShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const HANDLE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `InactiveStopIndicatorContainerColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const INACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `InactiveTrackColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `InactiveTrackShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const INACTIVE_TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `PressedActiveTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedHandleColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_HANDLE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedInactiveTrackColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const PRESSED_INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `StopIndicatorColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const STOP_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `StopIndicatorColorSelected`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const STOP_INDICATOR_COLOR_SELECTED: super::ColorKey = super::ColorKey::OnPrimary;
    /// `StopIndicatorShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const STOP_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ValueIndicatorContainerColor`: [`ColorKey::InverseSurface`](super::ColorKey::InverseSurface).
    pub const VALUE_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    /// `ValueIndicatorLabelLabelTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const VALUE_INDICATOR_LABEL_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `ValueIndicatorLabelLabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const VALUE_INDICATOR_LABEL_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ActiveHandleHeight`: 44 dp.
    pub const ACTIVE_HANDLE_HEIGHT: f32 = 44.0;
    /// `ActiveHandleLeadingSpace`: 6 dp.
    pub const ACTIVE_HANDLE_LEADING_SPACE: f32 = super::measurement::SPACE75;
    /// `ActiveHandlePadding`: 6 dp.
    pub const ACTIVE_HANDLE_PADDING: f32 = super::measurement::SPACE75;
    /// `ActiveHandleTrailingSpace`: 6 dp.
    pub const ACTIVE_HANDLE_TRAILING_SPACE: f32 = super::measurement::SPACE75;
    /// `ActiveHandleWidth`: 4 dp.
    pub const ACTIVE_HANDLE_WIDTH: f32 = 4.0;
    /// `ActiveStopIndicatorContainerOpacity`: 1.
    pub const ACTIVE_STOP_INDICATOR_CONTAINER_OPACITY: f32 = 1.0;
    /// `ActiveTrackHeight`: 16 dp.
    pub const ACTIVE_TRACK_HEIGHT: f32 = 16.0;
    /// `DisabledActiveTrackOpacity`: 0.38.
    pub const DISABLED_ACTIVE_TRACK_OPACITY: f32 = 0.38;
    /// `DisabledHandleOpacity`: 0.38.
    pub const DISABLED_HANDLE_OPACITY: f32 = 0.38;
    /// `DisabledHandleWidth`: 4 dp.
    pub const DISABLED_HANDLE_WIDTH: f32 = 4.0;
    /// `DisabledInactiveTrackOpacity`: 0.12.
    pub const DISABLED_INACTIVE_TRACK_OPACITY: f32 = 0.12;
    /// `FocusHandleWidth`: 2 dp.
    pub const FOCUS_HANDLE_WIDTH: f32 = 2.0;
    /// `HandleHeight`: 44 dp.
    pub const HANDLE_HEIGHT: f32 = 44.0;
    /// `HandleWidth`: 4 dp.
    pub const HANDLE_WIDTH: f32 = 4.0;
    /// `HoverHandleWidth`: 4 dp.
    pub const HOVER_HANDLE_WIDTH: f32 = 4.0;
    /// `InactiveStopIndicatorContainerOpacity`: 1.
    pub const INACTIVE_STOP_INDICATOR_CONTAINER_OPACITY: f32 = 1.0;
    /// `InactiveTrackHeight`: 16 dp.
    pub const INACTIVE_TRACK_HEIGHT: f32 = 16.0;
    /// `PressedHandleWidth`: 2 dp.
    pub const PRESSED_HANDLE_WIDTH: f32 = 2.0;
    /// `StopIndicatorSize`: 4 dp.
    pub const STOP_INDICATOR_SIZE: f32 = 4.0;
    /// `StopIndicatorTrailingSpace`: 4 dp.
    pub const STOP_INDICATOR_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    /// `ValueIndicatorActiveBottomSpace`: 12 dp.
    pub const VALUE_INDICATOR_ACTIVE_BOTTOM_SPACE: f32 = super::measurement::SPACE150;
}

/// `SnackbarTokens` in Compose.
pub mod snackbar {
    /// `ActionFocusLabelTextColor`: [`ColorKey::InversePrimary`](super::ColorKey::InversePrimary).
    pub const ACTION_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    /// `ActionHoverLabelTextColor`: [`ColorKey::InversePrimary`](super::ColorKey::InversePrimary).
    pub const ACTION_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    /// `ActionLabelTextColor`: [`ColorKey::InversePrimary`](super::ColorKey::InversePrimary).
    pub const ACTION_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    /// `ActionLabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const ACTION_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `ActionPressedLabelTextColor`: [`ColorKey::InversePrimary`](super::ColorKey::InversePrimary).
    pub const ACTION_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    /// `ContainerColor`: [`ColorKey::InverseSurface`](super::ColorKey::InverseSurface).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    /// `ContainerShape`: [`ShapeKey::CornerExtraSmall`](super::ShapeKey::CornerExtraSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    /// `FocusIconIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const FOCUS_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `HoverIconIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const HOVER_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `IconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `PressedIconIconColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const PRESSED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SupportingTextColor`: [`ColorKey::InverseOnSurface`](super::ColorKey::InverseOnSurface).
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    /// `SupportingTextFont`: [`TypeKey::BodyMedium`](super::TypeKey::BodyMedium).
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ContainerHeight`: 48 dp.
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    /// `IconSize`: 24 dp.
    pub const ICON_SIZE: f32 = 24.0;
    /// `LargeContainerHeight`: 68 dp.
    pub const LARGE_CONTAINER_HEIGHT: f32 = 68.0;
}

/// `SplitButtonLargeTokens` in Compose.
pub mod split_button_large {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `BetweenSpace`: 2 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    /// `ContainerHeight`: 96 dp.
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    /// `InnerCornerCornerSize`: 8 dp.
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    /// `InnerHoveredCornerCornerSize`: 20 dp.
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    /// `InnerPressedCornerCornerSize`: 20 dp.
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    /// `LeadingButtonLeadingSpace`: 48 dp.
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE600;
    /// `LeadingButtonTrailingSpace`: 48 dp.
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE600;
    /// `TrailingButtonLeadingSpace`: 29 dp.
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 29.0;
    /// `TrailingButtonTrailingSpace`: 29 dp.
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 29.0;
    /// `TrailingIconSize`: 38 dp.
    pub const TRAILING_ICON_SIZE: f32 = 38.0;
    /// `TrailingInnerSelectedCornerCornerSizePercent`: 50.
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

/// `SplitButtonMediumTokens` in Compose.
pub mod split_button_medium {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `BetweenSpace`: 2 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    /// `ContainerHeight`: 56 dp.
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    /// `InnerCornerCornerSize`: 4 dp.
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    /// `InnerHoveredCornerCornerSize`: 12 dp.
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    /// `InnerPressedCornerCornerSize`: 12 dp.
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    /// `LeadingButtonLeadingSpace`: 24 dp.
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE300;
    /// `LeadingButtonTrailingSpace`: 24 dp.
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE300;
    /// `TrailingButtonLeadingSpace`: 15 dp.
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 15.0;
    /// `TrailingButtonTrailingSpace`: 15 dp.
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 15.0;
    /// `TrailingIconSize`: 26 dp.
    pub const TRAILING_ICON_SIZE: f32 = 26.0;
    /// `TrailingInnerSelectedCornerCornerSizePercent`: 50.
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

/// `SplitButtonSmallTokens` in Compose.
pub mod split_button_small {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `BetweenSpace`: 2 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `InnerCornerCornerSize`: 4 dp.
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    /// `InnerHoveredCornerCornerSize`: 12 dp.
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    /// `InnerPressedCornerCornerSize`: 12 dp.
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    /// `LeadingButtonLeadingSpace`: 16 dp.
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE200;
    /// `LeadingButtonTrailingSpace`: 12 dp.
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE150;
    /// `TrailingButtonLeadingSpace`: 13 dp.
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 13.0;
    /// `TrailingButtonTrailingSpace`: 13 dp.
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 13.0;
    /// `TrailingIconSize`: 22 dp.
    pub const TRAILING_ICON_SIZE: f32 = 22.0;
    /// `TrailingInnerSelectedCornerCornerSizePercent`: 50.
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

/// `SplitButtonXLargeTokens` in Compose.
pub mod split_button_x_large {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `BetweenSpace`: 2 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    /// `ContainerHeight`: 136 dp.
    pub const CONTAINER_HEIGHT: f32 = 136.0;
    /// `InnerCornerCornerSize`: 12 dp.
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    /// `InnerHoveredCornerCornerSize`: 20 dp.
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    /// `InnerPressedCornerCornerSize`: 20 dp.
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    /// `LeadingButtonLeadingSpace`: 64 dp.
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE800;
    /// `LeadingButtonTrailingSpace`: 64 dp.
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE800;
    /// `TrailingButtonLeadingSpace`: 43 dp.
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 43.0;
    /// `TrailingButtonTrailingSpace`: 43 dp.
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 43.0;
    /// `TrailingIconSize`: 50 dp.
    pub const TRAILING_ICON_SIZE: f32 = 50.0;
    /// `TrailingInnerSelectedCornerCornerSizePercent`: 50.
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

/// `SplitButtonXSmallTokens` in Compose.
pub mod split_button_x_small {
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `BetweenSpace`: 2 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `InnerCornerCornerSize`: 4 dp.
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    /// `InnerHoveredCornerCornerSize`: 8 dp.
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    /// `InnerPressedCornerCornerSize`: 8 dp.
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    /// `LeadingButtonLeadingSpace`: 12 dp.
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE150;
    /// `LeadingButtonTrailingSpace`: 10 dp.
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE125;
    /// `OuterCornerCornerSizePercent`: 50.
    pub const OUTER_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
    /// `TrailingButtonLeadingSpace`: 13 dp.
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 13.0;
    /// `TrailingButtonTrailingSpace`: 13 dp.
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 13.0;
    /// `TrailingIconSize`: 22 dp.
    pub const TRAILING_ICON_SIZE: f32 = 22.0;
    /// `TrailingInnerSelectedCornerCornerSizePercent`: 50.
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

/// `StandardButtonGroupSmallTokens` in Compose.
pub mod standard_button_group_small {
    /// `BetweenSpace`: 12 dp.
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE150;
    /// `ContainerHeight`: 40 dp.
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    /// `PressedItemWidthMultiplierPercent`: 15.
    pub const PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT: f32 = 15.0;
}

/// `StandardIconButtonTokens` in Compose.
pub mod standard_icon_button {
    /// `Color`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoveredColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SelectedColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusedColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedHoveredColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedPressedColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `UnselectedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoveredColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DisabledOpacity`: 0.38.
    pub const DISABLED_OPACITY: f32 = 0.38;
}

/// `StandardMenuTokens` in Compose.
pub mod standard_menu {
    /// `ButtonDisabledIconIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const BUTTON_DISABLED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ButtonIconIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ButtonSelectedIconIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const BUTTON_SELECTED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `DisabledButtonIconIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `IconButtonContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `IconButtonSelectedContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const ICON_BUTTON_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `ItemContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ItemDisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledLabelTextOpacity`: 0.38.
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledLeadingIconOpacity`: 0.38.
    pub const ITEM_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `ItemDisabledSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledSupportingTextOpacity`: 0.38.
    pub const ITEM_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledTrailingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledTrailingIconOpacity`: 0.38.
    pub const ITEM_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `ItemDisabledTrailingSupportingTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemDisabledTrailingSupportingTextOpacity`: 0.38.
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemFocusedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemFocusedLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_FOCUSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemFocusedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_FOCUSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemHoveredLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemHoveredLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_HOVERED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemHoveredTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_HOVERED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemPressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ItemPressedLeadingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemPressedTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemSelectedContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const ITEM_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `ItemSelectedDisabledContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const ITEM_SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `ItemSelectedDisabledContainerOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedDisabledLabelTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedDisabledLeadingIconOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedDisabledTrailingIconOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedFocusedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedFocusedLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_FOCUSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedFocusedSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_FOCUSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedFocusedTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_FOCUSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedFocusedTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_FOCUSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedHoveredLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedHoveredLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_HOVERED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedHoveredSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_HOVERED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedHoveredTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_HOVERED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedHoveredTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_HOVERED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedPressedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedPressedLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedPressedSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_PRESSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedPressedTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedPressedTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_PRESSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SELECTED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemTrailingIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `ItemTrailingSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
}

/// `StandardMotionTokens` in Compose.
pub mod standard_motion {
    /// `SpringDefaultEffectsDamping`: 1.
    pub const SPRING_DEFAULT_EFFECTS_DAMPING: f32 = 1.0;
    /// `SpringDefaultEffectsStiffness`: 1600.
    pub const SPRING_DEFAULT_EFFECTS_STIFFNESS: f32 = 1600.0;
    /// `SpringDefaultSpatialDamping`: 0.9.
    pub const SPRING_DEFAULT_SPATIAL_DAMPING: f32 = 0.9;
    /// `SpringDefaultSpatialStiffness`: 700.
    pub const SPRING_DEFAULT_SPATIAL_STIFFNESS: f32 = 700.0;
    /// `SpringFastEffectsDamping`: 1.
    pub const SPRING_FAST_EFFECTS_DAMPING: f32 = 1.0;
    /// `SpringFastEffectsStiffness`: 3800.
    pub const SPRING_FAST_EFFECTS_STIFFNESS: f32 = 3800.0;
    /// `SpringFastSpatialDamping`: 0.9.
    pub const SPRING_FAST_SPATIAL_DAMPING: f32 = 0.9;
    /// `SpringFastSpatialStiffness`: 1400.
    pub const SPRING_FAST_SPATIAL_STIFFNESS: f32 = 1400.0;
    /// `SpringSlowEffectsDamping`: 1.
    pub const SPRING_SLOW_EFFECTS_DAMPING: f32 = 1.0;
    /// `SpringSlowEffectsStiffness`: 800.
    pub const SPRING_SLOW_EFFECTS_STIFFNESS: f32 = 800.0;
    /// `SpringSlowSpatialDamping`: 0.9.
    pub const SPRING_SLOW_SPATIAL_DAMPING: f32 = 0.9;
    /// `SpringSlowSpatialStiffness`: 300.
    pub const SPRING_SLOW_SPATIAL_STIFFNESS: f32 = 300.0;
}

/// `StandardToolbarTokens` in Compose.
pub mod standard_toolbar {
    /// `ButtonContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoveredIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoveredLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `IconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedIconColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `SelectedButtonContainerColor`: [`ColorKey::SecondaryContainer`](super::ColorKey::SecondaryContainer).
    pub const SELECTED_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedIconColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnSecondaryContainer`](super::ColorKey::OnSecondaryContainer).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

/// `StateLayerTokens` in Compose.
pub mod state_layer {
    /// `DisabledOpacity`: 0.38.
    pub const DISABLED_OPACITY: f32 = 0.38;
    /// `DraggedOpacity`: 0.16.
    pub const DRAGGED_OPACITY: f32 = 0.16;
    /// `FocusOpacity`: 0.1.
    pub const FOCUS_OPACITY: f32 = 0.1;
    /// `HoverOpacity`: 0.08.
    pub const HOVER_OPACITY: f32 = 0.08;
    /// `PressedOpacity`: 0.1.
    pub const PRESSED_OPACITY: f32 = 0.1;
}

/// `SuggestionChipTokens` in Compose.
pub mod suggestion_chip {
    /// `ContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLeadingIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DraggedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `DraggedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ElevatedContainerColor`: [`ColorKey::SurfaceContainerLow`](super::ColorKey::SurfaceContainerLow).
    pub const ELEVATED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    /// `ElevatedDisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const ELEVATED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatDisabledOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const FLAT_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FlatFocusOutlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FLAT_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FlatOutlineColor`: [`ColorKey::OutlineVariant`](super::ColorKey::OutlineVariant).
    pub const FLAT_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `FocusLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HoverLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `LabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `LabelTextFont`: [`TypeKey::LabelLarge`](super::TypeKey::LabelLarge).
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    /// `LeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PressedLeadingIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ContainerHeight`: 32 dp.
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `DisabledLeadingIconOpacity`: 0.38.
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `DraggedContainerElevation`: 8 dp.
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    /// `ElevatedContainerElevation`: 1 dp.
    pub const ELEVATED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ElevatedDisabledContainerElevation`: 0 dp.
    pub const ELEVATED_DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `ElevatedDisabledContainerOpacity`: 0.12.
    pub const ELEVATED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    /// `ElevatedFocusContainerElevation`: 1 dp.
    pub const ELEVATED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `ElevatedHoverContainerElevation`: 3 dp.
    pub const ELEVATED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    /// `ElevatedPressedContainerElevation`: 1 dp.
    pub const ELEVATED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    /// `FlatContainerElevation`: 0 dp.
    pub const FLAT_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    /// `FlatDisabledOutlineOpacity`: 0.12.
    pub const FLAT_DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    /// `FlatOutlineWidth`: 1 dp.
    pub const FLAT_OUTLINE_WIDTH: f32 = 1.0;
    /// `LeadingIconSize`: 18 dp.
    pub const LEADING_ICON_SIZE: f32 = 18.0;
}

/// `SwitchTokens` in Compose.
pub mod switch {
    /// `DisabledSelectedHandleColor`: [`ColorKey::Surface`](super::ColorKey::Surface).
    pub const DISABLED_SELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::Surface;
    /// `DisabledSelectedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledSelectedTrackColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_SELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledUnselectedHandleColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_UNSELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledUnselectedIconColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const DISABLED_UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `DisabledUnselectedTrackColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const DISABLED_UNSELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `DisabledUnselectedTrackOutlineColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_UNSELECTED_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `HandleShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const HANDLE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `SelectedFocusHandleColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const SELECTED_FOCUS_HANDLE_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `SelectedFocusIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedFocusTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_FOCUS_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedHandleColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const SELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `SelectedHoverHandleColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const SELECTED_HOVER_HANDLE_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `SelectedHoverIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedHoverTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_HOVER_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `SelectedPressedHandleColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const SELECTED_PRESSED_HANDLE_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `SelectedPressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedPressedTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_PRESSED_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `SelectedTrackColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const SELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `StateLayerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `TrackShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `UnselectedFocusHandleColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_FOCUS_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedFocusIconColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedFocusTrackColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_FOCUS_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedFocusTrackOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const UNSELECTED_FOCUS_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `UnselectedHandleColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const UNSELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `UnselectedHoverHandleColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_HOVER_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedHoverIconColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedHoverTrackColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_HOVER_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedHoverTrackOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const UNSELECTED_HOVER_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `UnselectedIconColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedPressedHandleColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const UNSELECTED_PRESSED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `UnselectedPressedIconColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedPressedTrackColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_PRESSED_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedPressedTrackOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const UNSELECTED_PRESSED_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `UnselectedTrackColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const UNSELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `UnselectedTrackOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const UNSELECTED_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `DisabledSelectedHandleOpacity`: 1.
    pub const DISABLED_SELECTED_HANDLE_OPACITY: f32 = 1.0;
    /// `DisabledSelectedIconOpacity`: 0.38.
    pub const DISABLED_SELECTED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledTrackOpacity`: 0.12.
    pub const DISABLED_TRACK_OPACITY: f32 = 0.12;
    /// `DisabledUnselectedHandleOpacity`: 0.38.
    pub const DISABLED_UNSELECTED_HANDLE_OPACITY: f32 = 0.38;
    /// `DisabledUnselectedIconOpacity`: 0.38.
    pub const DISABLED_UNSELECTED_ICON_OPACITY: f32 = 0.38;
    /// `HandleHeight`: 24 dp.
    pub const HANDLE_HEIGHT: f32 = 24.0;
    /// `HandleWidth`: 24 dp.
    pub const HANDLE_WIDTH: f32 = 24.0;
    /// `PressedHandleHeight`: 28 dp.
    pub const PRESSED_HANDLE_HEIGHT: f32 = 28.0;
    /// `PressedHandleWidth`: 28 dp.
    pub const PRESSED_HANDLE_WIDTH: f32 = 28.0;
    /// `SelectedHandleHeight`: 24 dp.
    pub const SELECTED_HANDLE_HEIGHT: f32 = 24.0;
    /// `SelectedHandleWidth`: 24 dp.
    pub const SELECTED_HANDLE_WIDTH: f32 = 24.0;
    /// `SelectedIconSize`: 16 dp.
    pub const SELECTED_ICON_SIZE: f32 = 16.0;
    /// `StateLayerSize`: 40 dp.
    pub const STATE_LAYER_SIZE: f32 = 40.0;
    /// `TrackHeight`: 32 dp.
    pub const TRACK_HEIGHT: f32 = 32.0;
    /// `TrackOutlineWidth`: 2 dp.
    pub const TRACK_OUTLINE_WIDTH: f32 = 2.0;
    /// `TrackWidth`: 52 dp.
    pub const TRACK_WIDTH: f32 = 52.0;
    /// `UnselectedHandleHeight`: 16 dp.
    pub const UNSELECTED_HANDLE_HEIGHT: f32 = 16.0;
    /// `UnselectedHandleWidth`: 16 dp.
    pub const UNSELECTED_HANDLE_WIDTH: f32 = 16.0;
    /// `UnselectedIconSize`: 16 dp.
    pub const UNSELECTED_ICON_SIZE: f32 = 16.0;
}

/// `TextButtonTokens` in Compose.
pub mod text_button {
    /// `DisabledContainerColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `FocusedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `FocusedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HoveredIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `HoveredLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `IconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `LabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedIconColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `PressedLabelTextColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `DisabledContainerOpacity`: 0.1.
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

/// `TimeInputTokens` in Compose.
pub mod time_input {
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHigh`](super::ColorKey::SurfaceContainerHigh).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `FocusIndicatorColor`: [`ColorKey::Secondary`](super::ColorKey::Secondary).
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    /// `HeadlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeadlineFont`: [`TypeKey::LabelMedium`](super::TypeKey::LabelMedium).
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    /// `PeriodSelectorContainerHeight`: 72 dp.
    pub const PERIOD_SELECTOR_CONTAINER_HEIGHT: f32 = 72.0;
    /// `PeriodSelectorContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PERIOD_SELECTOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `PeriodSelectorContainerWidth`: 52 dp.
    pub const PERIOD_SELECTOR_CONTAINER_WIDTH: f32 = 52.0;
    /// `PeriodSelectorLabelTextFont`: [`TypeKey::TitleMedium`](super::TypeKey::TitleMedium).
    pub const PERIOD_SELECTOR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    /// `PeriodSelectorOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const PERIOD_SELECTOR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `PeriodSelectorOutlineWidth`: 1 dp.
    pub const PERIOD_SELECTOR_OUTLINE_WIDTH: f32 = 1.0;
    /// `PeriodSelectorSelectedContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `PeriodSelectorSelectedFocusLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorSelectedHoverLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorSelectedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorSelectedPressedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorUnselectedFocusLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PeriodSelectorUnselectedHoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PeriodSelectorUnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PeriodSelectorUnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `TimeFieldContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const TIME_FIELD_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `TimeFieldContainerHeight`: 72 dp.
    pub const TIME_FIELD_CONTAINER_HEIGHT: f32 = 72.0;
    /// `TimeFieldContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const TIME_FIELD_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `TimeFieldContainerWidth`: 96 dp.
    pub const TIME_FIELD_CONTAINER_WIDTH: f32 = 96.0;
    /// `TimeFieldFocusContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const TIME_FIELD_FOCUS_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `TimeFieldFocusLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const TIME_FIELD_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `TimeFieldFocusOutlineColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const TIME_FIELD_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `TimeFieldFocusOutlineWidth`: 2 dp.
    pub const TIME_FIELD_FOCUS_OUTLINE_WIDTH: f32 = 2.0;
    /// `TimeFieldHoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_FIELD_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeFieldLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_FIELD_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeFieldLabelTextFont`: [`TypeKey::DisplayMedium`](super::TypeKey::DisplayMedium).
    pub const TIME_FIELD_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::DisplayMedium;
    /// `TimeFieldSeparatorColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_FIELD_SEPARATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeFieldSeparatorFont`: [`TypeKey::DisplayLarge`](super::TypeKey::DisplayLarge).
    pub const TIME_FIELD_SEPARATOR_FONT: super::TypeKey = super::TypeKey::DisplayLarge;
    /// `TimeFieldSupportingTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const TIME_FIELD_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `TimeFieldSupportingTextFont`: [`TypeKey::BodySmall`](super::TypeKey::BodySmall).
    pub const TIME_FIELD_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodySmall;
}

/// `TimePickerTokens` in Compose.
pub mod time_picker {
    /// `ClockDialColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const CLOCK_DIAL_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `ClockDialLabelTextFont`: [`TypeKey::BodyLarge`](super::TypeKey::BodyLarge).
    pub const CLOCK_DIAL_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    /// `ClockDialSelectedLabelTextColor`: [`ColorKey::OnPrimary`](super::ColorKey::OnPrimary).
    pub const CLOCK_DIAL_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    /// `ClockDialSelectorCenterContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ClockDialSelectorCenterContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ClockDialSelectorHandleContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ClockDialSelectorHandleContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ClockDialSelectorTrackContainerColor`: [`ColorKey::Primary`](super::ColorKey::Primary).
    pub const CLOCK_DIAL_SELECTOR_TRACK_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    /// `ClockDialShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CLOCK_DIAL_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `ClockDialUnselectedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const CLOCK_DIAL_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ContainerColor`: [`ColorKey::SurfaceContainerHigh`](super::ColorKey::SurfaceContainerHigh).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    /// `ContainerShape`: [`ShapeKey::CornerExtraLarge`](super::ShapeKey::CornerExtraLarge).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    /// `HeadlineColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `HeadlineFont`: [`TypeKey::LabelMedium`](super::TypeKey::LabelMedium).
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    /// `PeriodSelectorContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const PERIOD_SELECTOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `PeriodSelectorLabelTextFont`: [`TypeKey::TitleMedium`](super::TypeKey::TitleMedium).
    pub const PERIOD_SELECTOR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    /// `PeriodSelectorOutlineColor`: [`ColorKey::Outline`](super::ColorKey::Outline).
    pub const PERIOD_SELECTOR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    /// `PeriodSelectorSelectedContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `PeriodSelectorSelectedFocusLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorSelectedHoverLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorSelectedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorSelectedPressedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const PERIOD_SELECTOR_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `PeriodSelectorUnselectedFocusLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PeriodSelectorUnselectedHoverLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PeriodSelectorUnselectedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `PeriodSelectorUnselectedPressedLabelTextColor`: [`ColorKey::OnSurfaceVariant`](super::ColorKey::OnSurfaceVariant).
    pub const PERIOD_SELECTOR_UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    /// `TimeSelectorContainerShape`: [`ShapeKey::CornerSmall`](super::ShapeKey::CornerSmall).
    pub const TIME_SELECTOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    /// `TimeSelectorLabelTextFont`: [`TypeKey::DisplayLarge`](super::TypeKey::DisplayLarge).
    pub const TIME_SELECTOR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::DisplayLarge;
    /// `TimeSelectorSelectedContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const TIME_SELECTOR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `TimeSelectorSelectedFocusLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const TIME_SELECTOR_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `TimeSelectorSelectedHoverLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const TIME_SELECTOR_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `TimeSelectorSelectedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const TIME_SELECTOR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `TimeSelectorSelectedPressedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const TIME_SELECTOR_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `TimeSelectorSeparatorColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_SELECTOR_SEPARATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeSelectorSeparatorFont`: [`TypeKey::DisplayLarge`](super::TypeKey::DisplayLarge).
    pub const TIME_SELECTOR_SEPARATOR_FONT: super::TypeKey = super::TypeKey::DisplayLarge;
    /// `TimeSelectorUnselectedContainerColor`: [`ColorKey::SurfaceContainerHighest`](super::ColorKey::SurfaceContainerHighest).
    pub const TIME_SELECTOR_UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    /// `TimeSelectorUnselectedFocusLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_SELECTOR_UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeSelectorUnselectedHoverLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_SELECTOR_UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeSelectorUnselectedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `TimeSelectorUnselectedPressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const TIME_SELECTOR_UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `ClockDialContainerSize`: 256 dp.
    pub const CLOCK_DIAL_CONTAINER_SIZE: f32 = 256.0;
    /// `ClockDialSelectorCenterContainerSize`: 8 dp.
    pub const CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_SIZE: f32 = 8.0;
    /// `ClockDialSelectorHandleContainerSize`: 48 dp.
    pub const CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_SIZE: f32 = 48.0;
    /// `ClockDialSelectorTrackContainerWidth`: 2 dp.
    pub const CLOCK_DIAL_SELECTOR_TRACK_CONTAINER_WIDTH: f32 = 2.0;
    /// `ContainerElevation`: 6 dp.
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    /// `PeriodSelectorHorizontalContainerHeight`: 38 dp.
    pub const PERIOD_SELECTOR_HORIZONTAL_CONTAINER_HEIGHT: f32 = 38.0;
    /// `PeriodSelectorHorizontalContainerWidth`: 216 dp.
    pub const PERIOD_SELECTOR_HORIZONTAL_CONTAINER_WIDTH: f32 = 216.0;
    /// `PeriodSelectorOutlineWidth`: 1 dp.
    pub const PERIOD_SELECTOR_OUTLINE_WIDTH: f32 = 1.0;
    /// `PeriodSelectorVerticalContainerHeight`: 80 dp.
    pub const PERIOD_SELECTOR_VERTICAL_CONTAINER_HEIGHT: f32 = 80.0;
    /// `PeriodSelectorVerticalContainerWidth`: 52 dp.
    pub const PERIOD_SELECTOR_VERTICAL_CONTAINER_WIDTH: f32 = 52.0;
    /// `TimeSelector24HVerticalContainerWidth`: 114 dp.
    pub const TIME_SELECTOR24_H_VERTICAL_CONTAINER_WIDTH: f32 = 114.0;
    /// `TimeSelectorContainerHeight`: 80 dp.
    pub const TIME_SELECTOR_CONTAINER_HEIGHT: f32 = 80.0;
    /// `TimeSelectorContainerWidth`: 96 dp.
    pub const TIME_SELECTOR_CONTAINER_WIDTH: f32 = 96.0;
}

/// `TypeScaleTokens` in Compose.
pub mod type_scale {
    /// `BodyLargeFont`: `sans-serif`.
    pub const BODY_LARGE_FONT: &str = super::typeface::PLAIN;
    /// `BodyLargeLineHeight`: 24 sp.
    pub const BODY_LARGE_LINE_HEIGHT: f32 = 24.0;
    /// `BodyLargeSize`: 16 sp.
    pub const BODY_LARGE_SIZE: f32 = 16.0;
    /// `BodyLargeTracking`: 0.5 sp.
    pub const BODY_LARGE_TRACKING: f32 = 0.5;
    /// `BodyLargeWeight`: 400.
    pub const BODY_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `BodyMediumFont`: `sans-serif`.
    pub const BODY_MEDIUM_FONT: &str = super::typeface::PLAIN;
    /// `BodyMediumLineHeight`: 20 sp.
    pub const BODY_MEDIUM_LINE_HEIGHT: f32 = 20.0;
    /// `BodyMediumSize`: 14 sp.
    pub const BODY_MEDIUM_SIZE: f32 = 14.0;
    /// `BodyMediumTracking`: 0.25 sp.
    pub const BODY_MEDIUM_TRACKING: f32 = 0.25;
    /// `BodyMediumWeight`: 400.
    pub const BODY_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `BodySmallFont`: `sans-serif`.
    pub const BODY_SMALL_FONT: &str = super::typeface::PLAIN;
    /// `BodySmallLineHeight`: 16 sp.
    pub const BODY_SMALL_LINE_HEIGHT: f32 = 16.0;
    /// `BodySmallSize`: 12 sp.
    pub const BODY_SMALL_SIZE: f32 = 12.0;
    /// `BodySmallTracking`: 0.4 sp.
    pub const BODY_SMALL_TRACKING: f32 = 0.4;
    /// `BodySmallWeight`: 400.
    pub const BODY_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `DisplayLargeFont`: `sans-serif`.
    pub const DISPLAY_LARGE_FONT: &str = super::typeface::BRAND;
    /// `DisplayLargeLineHeight`: 64 sp.
    pub const DISPLAY_LARGE_LINE_HEIGHT: f32 = 64.0;
    /// `DisplayLargeSize`: 57 sp.
    pub const DISPLAY_LARGE_SIZE: f32 = 57.0;
    /// `DisplayLargeTracking`: -0.25 sp.
    pub const DISPLAY_LARGE_TRACKING: f32 = -0.25;
    /// `DisplayLargeWeight`: 400.
    pub const DISPLAY_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `DisplayMediumFont`: `sans-serif`.
    pub const DISPLAY_MEDIUM_FONT: &str = super::typeface::BRAND;
    /// `DisplayMediumLineHeight`: 52 sp.
    pub const DISPLAY_MEDIUM_LINE_HEIGHT: f32 = 52.0;
    /// `DisplayMediumSize`: 45 sp.
    pub const DISPLAY_MEDIUM_SIZE: f32 = 45.0;
    /// `DisplayMediumTracking`: 0 sp.
    pub const DISPLAY_MEDIUM_TRACKING: f32 = 0.0;
    /// `DisplayMediumWeight`: 400.
    pub const DISPLAY_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `DisplaySmallFont`: `sans-serif`.
    pub const DISPLAY_SMALL_FONT: &str = super::typeface::BRAND;
    /// `DisplaySmallLineHeight`: 44 sp.
    pub const DISPLAY_SMALL_LINE_HEIGHT: f32 = 44.0;
    /// `DisplaySmallSize`: 36 sp.
    pub const DISPLAY_SMALL_SIZE: f32 = 36.0;
    /// `DisplaySmallTracking`: 0 sp.
    pub const DISPLAY_SMALL_TRACKING: f32 = 0.0;
    /// `DisplaySmallWeight`: 400.
    pub const DISPLAY_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `HeadlineLargeFont`: `sans-serif`.
    pub const HEADLINE_LARGE_FONT: &str = super::typeface::BRAND;
    /// `HeadlineLargeLineHeight`: 40 sp.
    pub const HEADLINE_LARGE_LINE_HEIGHT: f32 = 40.0;
    /// `HeadlineLargeSize`: 32 sp.
    pub const HEADLINE_LARGE_SIZE: f32 = 32.0;
    /// `HeadlineLargeTracking`: 0 sp.
    pub const HEADLINE_LARGE_TRACKING: f32 = 0.0;
    /// `HeadlineLargeWeight`: 400.
    pub const HEADLINE_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `HeadlineMediumFont`: `sans-serif`.
    pub const HEADLINE_MEDIUM_FONT: &str = super::typeface::BRAND;
    /// `HeadlineMediumLineHeight`: 36 sp.
    pub const HEADLINE_MEDIUM_LINE_HEIGHT: f32 = 36.0;
    /// `HeadlineMediumSize`: 28 sp.
    pub const HEADLINE_MEDIUM_SIZE: f32 = 28.0;
    /// `HeadlineMediumTracking`: 0 sp.
    pub const HEADLINE_MEDIUM_TRACKING: f32 = 0.0;
    /// `HeadlineMediumWeight`: 400.
    pub const HEADLINE_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `HeadlineSmallFont`: `sans-serif`.
    pub const HEADLINE_SMALL_FONT: &str = super::typeface::BRAND;
    /// `HeadlineSmallLineHeight`: 32 sp.
    pub const HEADLINE_SMALL_LINE_HEIGHT: f32 = 32.0;
    /// `HeadlineSmallSize`: 24 sp.
    pub const HEADLINE_SMALL_SIZE: f32 = 24.0;
    /// `HeadlineSmallTracking`: 0 sp.
    pub const HEADLINE_SMALL_TRACKING: f32 = 0.0;
    /// `HeadlineSmallWeight`: 400.
    pub const HEADLINE_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `LabelLargeFont`: `sans-serif`.
    pub const LABEL_LARGE_FONT: &str = super::typeface::PLAIN;
    /// `LabelLargeLineHeight`: 20 sp.
    pub const LABEL_LARGE_LINE_HEIGHT: f32 = 20.0;
    /// `LabelLargeSize`: 14 sp.
    pub const LABEL_LARGE_SIZE: f32 = 14.0;
    /// `LabelLargeTracking`: 0.1 sp.
    pub const LABEL_LARGE_TRACKING: f32 = 0.1;
    /// `LabelLargeWeight`: 500.
    pub const LABEL_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `LabelMediumFont`: `sans-serif`.
    pub const LABEL_MEDIUM_FONT: &str = super::typeface::PLAIN;
    /// `LabelMediumLineHeight`: 16 sp.
    pub const LABEL_MEDIUM_LINE_HEIGHT: f32 = 16.0;
    /// `LabelMediumSize`: 12 sp.
    pub const LABEL_MEDIUM_SIZE: f32 = 12.0;
    /// `LabelMediumTracking`: 0.5 sp.
    pub const LABEL_MEDIUM_TRACKING: f32 = 0.5;
    /// `LabelMediumWeight`: 500.
    pub const LABEL_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `LabelSmallFont`: `sans-serif`.
    pub const LABEL_SMALL_FONT: &str = super::typeface::PLAIN;
    /// `LabelSmallLineHeight`: 16 sp.
    pub const LABEL_SMALL_LINE_HEIGHT: f32 = 16.0;
    /// `LabelSmallSize`: 11 sp.
    pub const LABEL_SMALL_SIZE: f32 = 11.0;
    /// `LabelSmallTracking`: 0.5 sp.
    pub const LABEL_SMALL_TRACKING: f32 = 0.5;
    /// `LabelSmallWeight`: 500.
    pub const LABEL_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `TitleLargeFont`: `sans-serif`.
    pub const TITLE_LARGE_FONT: &str = super::typeface::BRAND;
    /// `TitleLargeLineHeight`: 28 sp.
    pub const TITLE_LARGE_LINE_HEIGHT: f32 = 28.0;
    /// `TitleLargeSize`: 22 sp.
    pub const TITLE_LARGE_SIZE: f32 = 22.0;
    /// `TitleLargeTracking`: 0 sp.
    pub const TITLE_LARGE_TRACKING: f32 = 0.0;
    /// `TitleLargeWeight`: 400.
    pub const TITLE_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    /// `TitleMediumFont`: `sans-serif`.
    pub const TITLE_MEDIUM_FONT: &str = super::typeface::PLAIN;
    /// `TitleMediumLineHeight`: 24 sp.
    pub const TITLE_MEDIUM_LINE_HEIGHT: f32 = 24.0;
    /// `TitleMediumSize`: 16 sp.
    pub const TITLE_MEDIUM_SIZE: f32 = 16.0;
    /// `TitleMediumTracking`: 0.15 sp.
    pub const TITLE_MEDIUM_TRACKING: f32 = 0.15;
    /// `TitleMediumWeight`: 500.
    pub const TITLE_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `TitleSmallFont`: `sans-serif`.
    pub const TITLE_SMALL_FONT: &str = super::typeface::PLAIN;
    /// `TitleSmallLineHeight`: 20 sp.
    pub const TITLE_SMALL_LINE_HEIGHT: f32 = 20.0;
    /// `TitleSmallSize`: 14 sp.
    pub const TITLE_SMALL_SIZE: f32 = 14.0;
    /// `TitleSmallTracking`: 0.1 sp.
    pub const TITLE_SMALL_TRACKING: f32 = 0.1;
    /// `TitleSmallWeight`: 500.
    pub const TITLE_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `BodyLargeEmphasizedFont`: `sans-serif`.
    pub const BODY_LARGE_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `BodyLargeEmphasizedLineHeight`: 24 sp.
    pub const BODY_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 24.0;
    /// `BodyLargeEmphasizedSize`: 16 sp.
    pub const BODY_LARGE_EMPHASIZED_SIZE: f32 = 16.0;
    /// `BodyLargeEmphasizedTracking`: 0.5 sp.
    pub const BODY_LARGE_EMPHASIZED_TRACKING: f32 = 0.5;
    /// `BodyLargeEmphasizedWeight`: 500.
    pub const BODY_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `BodyMediumEmphasizedFont`: `sans-serif`.
    pub const BODY_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `BodyMediumEmphasizedLineHeight`: 20 sp.
    pub const BODY_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 20.0;
    /// `BodyMediumEmphasizedSize`: 14 sp.
    pub const BODY_MEDIUM_EMPHASIZED_SIZE: f32 = 14.0;
    /// `BodyMediumEmphasizedTracking`: 0.25 sp.
    pub const BODY_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.25;
    /// `BodyMediumEmphasizedWeight`: 500.
    pub const BODY_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `BodySmallEmphasizedFont`: `sans-serif`.
    pub const BODY_SMALL_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `BodySmallEmphasizedLineHeight`: 16 sp.
    pub const BODY_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 16.0;
    /// `BodySmallEmphasizedSize`: 12 sp.
    pub const BODY_SMALL_EMPHASIZED_SIZE: f32 = 12.0;
    /// `BodySmallEmphasizedTracking`: 0.4 sp.
    pub const BODY_SMALL_EMPHASIZED_TRACKING: f32 = 0.4;
    /// `BodySmallEmphasizedWeight`: 500.
    pub const BODY_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `DisplayLargeEmphasizedFont`: `sans-serif`.
    pub const DISPLAY_LARGE_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `DisplayLargeEmphasizedLineHeight`: 64 sp.
    pub const DISPLAY_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 64.0;
    /// `DisplayLargeEmphasizedSize`: 57 sp.
    pub const DISPLAY_LARGE_EMPHASIZED_SIZE: f32 = 57.0;
    /// `DisplayLargeEmphasizedTracking`: -0.25 sp.
    pub const DISPLAY_LARGE_EMPHASIZED_TRACKING: f32 = -0.25;
    /// `DisplayLargeEmphasizedWeight`: 500.
    pub const DISPLAY_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `DisplayMediumEmphasizedFont`: `sans-serif`.
    pub const DISPLAY_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `DisplayMediumEmphasizedLineHeight`: 52 sp.
    pub const DISPLAY_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 52.0;
    /// `DisplayMediumEmphasizedSize`: 45 sp.
    pub const DISPLAY_MEDIUM_EMPHASIZED_SIZE: f32 = 45.0;
    /// `DisplayMediumEmphasizedTracking`: 0 sp.
    pub const DISPLAY_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.0;
    /// `DisplayMediumEmphasizedWeight`: 500.
    pub const DISPLAY_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `DisplaySmallEmphasizedFont`: `sans-serif`.
    pub const DISPLAY_SMALL_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `DisplaySmallEmphasizedLineHeight`: 44 sp.
    pub const DISPLAY_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 44.0;
    /// `DisplaySmallEmphasizedSize`: 36 sp.
    pub const DISPLAY_SMALL_EMPHASIZED_SIZE: f32 = 36.0;
    /// `DisplaySmallEmphasizedTracking`: 0 sp.
    pub const DISPLAY_SMALL_EMPHASIZED_TRACKING: f32 = 0.0;
    /// `DisplaySmallEmphasizedWeight`: 500.
    pub const DISPLAY_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `HeadlineLargeEmphasizedFont`: `sans-serif`.
    pub const HEADLINE_LARGE_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `HeadlineLargeEmphasizedLineHeight`: 40 sp.
    pub const HEADLINE_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 40.0;
    /// `HeadlineLargeEmphasizedSize`: 32 sp.
    pub const HEADLINE_LARGE_EMPHASIZED_SIZE: f32 = 32.0;
    /// `HeadlineLargeEmphasizedTracking`: 0 sp.
    pub const HEADLINE_LARGE_EMPHASIZED_TRACKING: f32 = 0.0;
    /// `HeadlineLargeEmphasizedWeight`: 500.
    pub const HEADLINE_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `HeadlineMediumEmphasizedFont`: `sans-serif`.
    pub const HEADLINE_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `HeadlineMediumEmphasizedLineHeight`: 36 sp.
    pub const HEADLINE_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 36.0;
    /// `HeadlineMediumEmphasizedSize`: 28 sp.
    pub const HEADLINE_MEDIUM_EMPHASIZED_SIZE: f32 = 28.0;
    /// `HeadlineMediumEmphasizedTracking`: 0 sp.
    pub const HEADLINE_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.0;
    /// `HeadlineMediumEmphasizedWeight`: 500.
    pub const HEADLINE_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `HeadlineSmallEmphasizedFont`: `sans-serif`.
    pub const HEADLINE_SMALL_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `HeadlineSmallEmphasizedLineHeight`: 32 sp.
    pub const HEADLINE_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 32.0;
    /// `HeadlineSmallEmphasizedSize`: 24 sp.
    pub const HEADLINE_SMALL_EMPHASIZED_SIZE: f32 = 24.0;
    /// `HeadlineSmallEmphasizedTracking`: 0 sp.
    pub const HEADLINE_SMALL_EMPHASIZED_TRACKING: f32 = 0.0;
    /// `HeadlineSmallEmphasizedWeight`: 500.
    pub const HEADLINE_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `LabelLargeEmphasizedFont`: `sans-serif`.
    pub const LABEL_LARGE_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `LabelLargeEmphasizedLineHeight`: 20 sp.
    pub const LABEL_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 20.0;
    /// `LabelLargeEmphasizedSize`: 14 sp.
    pub const LABEL_LARGE_EMPHASIZED_SIZE: f32 = 14.0;
    /// `LabelLargeEmphasizedTracking`: 0.1 sp.
    pub const LABEL_LARGE_EMPHASIZED_TRACKING: f32 = 0.1;
    /// `LabelLargeEmphasizedWeight`: 700.
    pub const LABEL_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    /// `LabelMediumEmphasizedFont`: `sans-serif`.
    pub const LABEL_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `LabelMediumEmphasizedLineHeight`: 16 sp.
    pub const LABEL_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 16.0;
    /// `LabelMediumEmphasizedSize`: 12 sp.
    pub const LABEL_MEDIUM_EMPHASIZED_SIZE: f32 = 12.0;
    /// `LabelMediumEmphasizedTracking`: 0.5 sp.
    pub const LABEL_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.5;
    /// `LabelMediumEmphasizedWeight`: 700.
    pub const LABEL_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    /// `LabelSmallEmphasizedFont`: `sans-serif`.
    pub const LABEL_SMALL_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `LabelSmallEmphasizedLineHeight`: 16 sp.
    pub const LABEL_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 16.0;
    /// `LabelSmallEmphasizedSize`: 11 sp.
    pub const LABEL_SMALL_EMPHASIZED_SIZE: f32 = 11.0;
    /// `LabelSmallEmphasizedTracking`: 0.5 sp.
    pub const LABEL_SMALL_EMPHASIZED_TRACKING: f32 = 0.5;
    /// `LabelSmallEmphasizedWeight`: 700.
    pub const LABEL_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    /// `TitleLargeEmphasizedFont`: `sans-serif`.
    pub const TITLE_LARGE_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    /// `TitleLargeEmphasizedLineHeight`: 28 sp.
    pub const TITLE_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 28.0;
    /// `TitleLargeEmphasizedSize`: 22 sp.
    pub const TITLE_LARGE_EMPHASIZED_SIZE: f32 = 22.0;
    /// `TitleLargeEmphasizedTracking`: 0 sp.
    pub const TITLE_LARGE_EMPHASIZED_TRACKING: f32 = 0.0;
    /// `TitleLargeEmphasizedWeight`: 500.
    pub const TITLE_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    /// `TitleMediumEmphasizedFont`: `sans-serif`.
    pub const TITLE_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `TitleMediumEmphasizedLineHeight`: 24 sp.
    pub const TITLE_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 24.0;
    /// `TitleMediumEmphasizedSize`: 16 sp.
    pub const TITLE_MEDIUM_EMPHASIZED_SIZE: f32 = 16.0;
    /// `TitleMediumEmphasizedTracking`: 0.15 sp.
    pub const TITLE_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.15;
    /// `TitleMediumEmphasizedWeight`: 700.
    pub const TITLE_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    /// `TitleSmallEmphasizedFont`: `sans-serif`.
    pub const TITLE_SMALL_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    /// `TitleSmallEmphasizedLineHeight`: 20 sp.
    pub const TITLE_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 20.0;
    /// `TitleSmallEmphasizedSize`: 14 sp.
    pub const TITLE_SMALL_EMPHASIZED_SIZE: f32 = 14.0;
    /// `TitleSmallEmphasizedTracking`: 0.1 sp.
    pub const TITLE_SMALL_EMPHASIZED_TRACKING: f32 = 0.1;
    /// `TitleSmallEmphasizedWeight`: 700.
    pub const TITLE_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
}

/// `TypefaceTokens` in Compose.
pub mod typeface {
    /// `Brand`: `sans-serif`.
    pub const BRAND: &str = "sans-serif";
    /// `Plain`: `sans-serif`.
    pub const PLAIN: &str = "sans-serif";
    /// `VariableBrand`: `Roboto Flex`.
    pub const VARIABLE_BRAND: &str = "Roboto Flex";
    /// `VariablePlain`: `Roboto Flex`.
    pub const VARIABLE_PLAIN: &str = "Roboto Flex";
    /// `WeightBold`: 700.
    pub const WEIGHT_BOLD: f32 = 700.0;
    /// `WeightMedium`: 500.
    pub const WEIGHT_MEDIUM: f32 = 500.0;
    /// `WeightRegular`: 400.
    pub const WEIGHT_REGULAR: f32 = 400.0;
    /// `WeightSemibold`: 600.
    pub const WEIGHT_SEMIBOLD: f32 = 600.0;
}

/// `VibrantMenuTokens` in Compose.
pub mod vibrant_menu {
    /// `ButtonDisabledIconIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const BUTTON_DISABLED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ButtonIconIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ButtonSelectedDisabledIconIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const BUTTON_SELECTED_DISABLED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ButtonSelectedIconIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const BUTTON_SELECTED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `IconButtonContainerColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `IconButtonSelectedContainerColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ICON_BUTTON_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemColor`: [`ColorKey::TertiaryContainer`](super::ColorKey::TertiaryContainer).
    pub const ITEM_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    /// `ItemDisabledLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemDisabledLabelTextOpacity`: 0.38.
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemDisabledLeadingIconOpacity`: 0.38.
    pub const ITEM_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `ItemDisabledSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemDisabledSupportingTextOpacity`: 0.38.
    pub const ITEM_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemDisabledTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemDisabledTrailingIconOpacity`: 0.38.
    pub const ITEM_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `ItemDisabledTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemDisabledTrailingSupportingTextOpacity`: 0.38.
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemFocusedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemFocusedLeadingIconColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_FOCUSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemFocusedSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_FOCUSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemFocusedTrailingIconColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_FOCUSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemFocusedTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_FOCUSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemHoveredLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemHoveredLeadingIconColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_HOVERED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemHoveredSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_HOVERED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemHoveredTrailingIconColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_HOVERED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemHoveredTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_HOVERED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemLeadingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemPressedLabelTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemPressedLeadingIconColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemPressedSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_PRESSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemPressedTrailingIconColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemPressedTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_PRESSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemSelectedContainerColor`: [`ColorKey::Tertiary`](super::ColorKey::Tertiary).
    pub const ITEM_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    /// `ItemSelectedDisabledLabelTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledLeadingIconOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledSupportingTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledTrailingIconOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    /// `ItemSelectedDisabledTrailingSupportingTextOpacity`: 0.38.
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    /// `ItemSelectedFocusedLabelTextColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedHoveredLabelTextColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedLabelTextColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedLeadingIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedPressedLabelTextColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedSupportingTextColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedTrailingIconColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSelectedTrailingSupportingTextColor`: [`ColorKey::OnTertiary`](super::ColorKey::OnTertiary).
    pub const ITEM_SELECTED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    /// `ItemSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemTrailingIconColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    /// `ItemTrailingSupportingTextColor`: [`ColorKey::OnTertiaryContainer`](super::ColorKey::OnTertiaryContainer).
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
}

/// `VibrantToolbarTokens` in Compose.
pub mod vibrant_toolbar {
    /// `ButtonContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `ContainerColor`: [`ColorKey::PrimaryContainer`](super::ColorKey::PrimaryContainer).
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    /// `ContainerShape`: [`ShapeKey::CornerFull`](super::ShapeKey::CornerFull).
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    /// `DisabledIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `FocusedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `FocusedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `HoveredIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `HoveredLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `IconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `LabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `PressedIconColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `PressedLabelTextColor`: [`ColorKey::OnPrimaryContainer`](super::ColorKey::OnPrimaryContainer).
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    /// `SelectedButtonContainerColor`: [`ColorKey::SurfaceContainer`](super::ColorKey::SurfaceContainer).
    pub const SELECTED_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    /// `SelectedFocusedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedFocusedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedHoveredIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedHoveredLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedPressedIconColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `SelectedPressedLabelTextColor`: [`ColorKey::OnSurface`](super::ColorKey::OnSurface).
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    /// `DisabledIconOpacity`: 0.38.
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    /// `DisabledLabelTextOpacity`: 0.38.
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}
