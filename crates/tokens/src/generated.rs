#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ColorKey {
    Background,
    Error,
    ErrorContainer,
    InverseOnSurface,
    InversePrimary,
    InverseSurface,
    OnBackground,
    OnError,
    OnErrorContainer,
    OnPrimary,
    OnPrimaryContainer,
    OnPrimaryFixed,
    OnPrimaryFixedVariant,
    OnSecondary,
    OnSecondaryContainer,
    OnSecondaryFixed,
    OnSecondaryFixedVariant,
    OnSurface,
    OnSurfaceVariant,
    OnTertiary,
    OnTertiaryContainer,
    OnTertiaryFixed,
    OnTertiaryFixedVariant,
    Outline,
    OutlineVariant,
    Primary,
    PrimaryContainer,
    PrimaryFixed,
    PrimaryFixedDim,
    Scrim,
    Secondary,
    SecondaryContainer,
    SecondaryFixed,
    SecondaryFixedDim,
    Surface,
    SurfaceBright,
    SurfaceContainer,
    SurfaceContainerHigh,
    SurfaceContainerHighest,
    SurfaceContainerLow,
    SurfaceContainerLowest,
    SurfaceDim,
    SurfaceTint,
    SurfaceVariant,
    Tertiary,
    TertiaryContainer,
    TertiaryFixed,
    TertiaryFixedDim,
}

impl ColorKey {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ShapeKey {
    CornerExtraExtraLarge,
    CornerExtraLarge,
    CornerExtraLargeIncreased,
    CornerExtraLargeTop,
    CornerExtraSmall,
    CornerExtraSmallTop,
    CornerFull,
    CornerLarge,
    CornerLargeEnd,
    CornerLargeIncreased,
    CornerLargeStart,
    CornerLargeTop,
    CornerMedium,
    CornerNone,
    CornerSmall,
}

impl ShapeKey {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TypeKey {
    BodyLarge,
    BodyMedium,
    BodySmall,
    DisplayLarge,
    DisplayMedium,
    DisplaySmall,
    HeadlineLarge,
    HeadlineMedium,
    HeadlineSmall,
    LabelLarge,
    LabelMedium,
    LabelSmall,
    TitleLarge,
    TitleMedium,
    TitleSmall,
    BodyLargeEmphasized,
    BodyMediumEmphasized,
    BodySmallEmphasized,
    DisplayLargeEmphasized,
    DisplayMediumEmphasized,
    DisplaySmallEmphasized,
    HeadlineLargeEmphasized,
    HeadlineMediumEmphasized,
    HeadlineSmallEmphasized,
    LabelLargeEmphasized,
    LabelMediumEmphasized,
    LabelSmallEmphasized,
    TitleLargeEmphasized,
    TitleMediumEmphasized,
    TitleSmallEmphasized,
}

impl TypeKey {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MotionKey {
    DefaultEffects,
    DefaultSpatial,
    FastEffects,
    FastSpatial,
    SlowEffects,
    SlowSpatial,
}

impl MotionKey {
    pub const ALL: [MotionKey; 6] = [
        MotionKey::DefaultEffects,
        MotionKey::DefaultSpatial,
        MotionKey::FastEffects,
        MotionKey::FastSpatial,
        MotionKey::SlowEffects,
        MotionKey::SlowSpatial,
    ];
}

pub mod app_bar_large_flexible {
    pub const SUBTITLE_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::DisplaySmall;
    pub const CONTAINER_HEIGHT: f32 = 120.0;
    pub const LARGE_CONTAINER_HEIGHT: f32 = 152.0;
}

pub mod app_bar_large {
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::HeadlineMedium;
    pub const CONTAINER_HEIGHT: f32 = 152.0;
}

pub mod app_bar_medium_flexible {
    pub const SUBTITLE_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::HeadlineMedium;
    pub const CONTAINER_HEIGHT: f32 = 112.0;
    pub const LARGE_CONTAINER_HEIGHT: f32 = 136.0;
}

pub mod app_bar_medium {
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::HeadlineSmall;
    pub const CONTAINER_HEIGHT: f32 = 112.0;
}

pub mod app_bar_small {
    pub const SEARCH_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const SEARCH_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const SUBTITLE_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    pub const TITLE_FONT: super::TypeKey = super::TypeKey::TitleLarge;
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    pub const SEARCH_CONTAINER_HEIGHT: f32 = 56.0;
}

pub mod app_bar {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ON_SCROLL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const SEARCH_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const SEARCH_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SEARCH_ON_SCROLL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const SUBTITLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const TITLE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const AVATAR_SIZE: f32 = 32.0;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ICON_BUTTON_SPACE: f32 = super::measurement::SPACE0;
    pub const ICON_SIZE: f32 = 24.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE50;
    pub const ON_SCROLL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const SEARCH_LEADING_SPACE: f32 = super::measurement::SPACE100;
    pub const SEARCH_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE50;
}

pub mod assist_chip {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DRAGGED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ELEVATED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const ELEVATED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const ELEVATED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ELEVATED_DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ELEVATED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    pub const ELEVATED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ELEVATED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const ELEVATED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const FLAT_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    pub const FLAT_OUTLINE_WIDTH: f32 = 1.0;
    pub const ICON_SIZE: f32 = 18.0;
}

pub mod badge {
    pub const COLOR: super::ColorKey = super::ColorKey::Error;
    pub const LARGE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const LARGE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnError;
    pub const LARGE_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    pub const LARGE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const LARGE_SIZE: f32 = 16.0;
    pub const SIZE: f32 = 6.0;
}

pub mod baseline_button {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const LABEL_TEXT_SELECTED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const LABEL_TEXT_UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    pub const ICON_SIZE: f32 = 20.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE300;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

pub mod bottom_app_bar {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const CONTAINER_HEIGHT: f32 = 80.0;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
}

pub mod button_large {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::HeadlineSmall;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE150;
    pub const ICON_SIZE: f32 = 32.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE600;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 2.0;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE600;
}

pub mod button_medium {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::TitleMedium;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    pub const ICON_SIZE: f32 = 24.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE300;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

pub mod button_small {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    pub const ICON_SIZE: f32 = 20.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod button_x_large {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::HeadlineLarge;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 136.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    pub const ICON_SIZE: f32 = 40.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE800;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 3.0;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE800;
}

pub mod button_x_small {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    pub const ICON_SIZE: f32 = 20.0;
    pub const LEADING_SPACE: f32 = 12.0;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    pub const TRAILING_SPACE: f32 = 12.0;
}

pub mod checkbox {
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const SELECTED_ERROR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const SELECTED_ERROR_FOCUS_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const SELECTED_ERROR_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    pub const SELECTED_ERROR_HOVER_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const SELECTED_ERROR_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    pub const SELECTED_ERROR_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    pub const SELECTED_ERROR_PRESSED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const SELECTED_ERROR_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnError;
    pub const SELECTED_FOCUS_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVER_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_ERROR_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const UNSELECTED_ERROR_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const UNSELECTED_ERROR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const UNSELECTED_ERROR_PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const UNSELECTED_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CONTAINER_SHAPE: [f32; 4] = [2.0; 4];
    pub const CONTAINER_SIZE: f32 = 18.0;
    pub const ICON_SIZE: f32 = 18.0;
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    pub const SELECTED_DISABLED_CONTAINER_OUTLINE_WIDTH: f32 = 0.0;
    pub const SELECTED_FOCUS_OUTLINE_WIDTH: f32 = 0.0;
    pub const SELECTED_HOVER_OUTLINE_WIDTH: f32 = 0.0;
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    pub const SELECTED_PRESSED_OUTLINE_WIDTH: f32 = 0.0;
    pub const STATE_LAYER_SIZE: f32 = 40.0;
    pub const UNSELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    pub const UNSELECTED_DISABLED_OUTLINE_WIDTH: f32 = 2.0;
    pub const UNSELECTED_FOCUS_OUTLINE_WIDTH: f32 = 2.0;
    pub const UNSELECTED_HOVER_OUTLINE_WIDTH: f32 = 2.0;
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 2.0;
    pub const UNSELECTED_PRESSED_OUTLINE_WIDTH: f32 = 2.0;
}

pub mod chips {
    pub const AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUSED_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const PRESSED_SHAPE_MOTION: super::MotionKey = super::MotionKey::FastSpatial;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const AVATAR_SIZE: f32 = 24.0;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const FILTER_PADDING_LEADING: f32 = super::measurement::SPACE200;
    pub const FILTER_PADDING_TRAILING: f32 = super::measurement::SPACE200;
    pub const GAP_HORIZONTAL: f32 = super::measurement::SPACE50;
    pub const HEIGHT: f32 = 32.0;
    pub const INPUT_PADDING_LEADING: f32 = super::measurement::SPACE150;
    pub const INPUT_PADDING_TRAILING: f32 = super::measurement::SPACE150;
    pub const LEADING_ICON_SIZE: f32 = 18.0;
    pub const PADDING_BOTTOM: f32 = super::measurement::SPACE75;
    pub const PADDING_LEADING_WITH_AVATAR: f32 = super::measurement::SPACE50;
    pub const PADDING_LEADING_WITH_LEADING_ICON: f32 = super::measurement::SPACE100;
    pub const PADDING_TOP: f32 = super::measurement::SPACE75;
    pub const PADDING_TRAILING: f32 = super::measurement::SPACE100;
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    pub const TRAILING_ICON_SIZE: f32 = 18.0;
    pub const UNSELECTED_DISABLED_OUTLINE_OPACITY: f32 = 0.1;
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
}

pub mod circular_progress_indicator {
    pub const ACTIVE_THICKNESS: f32 = 4.0;
    pub const ACTIVE_WAVE_AMPLITUDE: f32 = 1.6;
    pub const ACTIVE_WAVE_WAVELENGTH: f32 = 15.0;
    pub const LARGE_SIZE: f32 = 48.0;
    pub const SIZE: f32 = 40.0;
    pub const TRACK_ACTIVE_SPACE: f32 = super::measurement::SPACE50;
    pub const TRACK_THICKNESS: f32 = 4.0;
}

pub mod color_dark {
    pub const BACKGROUND: u32 = super::palette::NEUTRAL6;
    pub const ERROR: u32 = super::palette::ERROR80;
    pub const ERROR_CONTAINER: u32 = super::palette::ERROR30;
    pub const INVERSE_ON_SURFACE: u32 = super::palette::NEUTRAL20;
    pub const INVERSE_PRIMARY: u32 = super::palette::PRIMARY40;
    pub const INVERSE_SURFACE: u32 = super::palette::NEUTRAL90;
    pub const ON_BACKGROUND: u32 = super::palette::NEUTRAL90;
    pub const ON_ERROR: u32 = super::palette::ERROR20;
    pub const ON_ERROR_CONTAINER: u32 = super::palette::ERROR90;
    pub const ON_PRIMARY: u32 = super::palette::PRIMARY20;
    pub const ON_PRIMARY_CONTAINER: u32 = super::palette::PRIMARY90;
    pub const ON_PRIMARY_FIXED: u32 = super::palette::PRIMARY10;
    pub const ON_PRIMARY_FIXED_VARIANT: u32 = super::palette::PRIMARY30;
    pub const ON_SECONDARY: u32 = super::palette::SECONDARY20;
    pub const ON_SECONDARY_CONTAINER: u32 = super::palette::SECONDARY90;
    pub const ON_SECONDARY_FIXED: u32 = super::palette::SECONDARY10;
    pub const ON_SECONDARY_FIXED_VARIANT: u32 = super::palette::SECONDARY30;
    pub const ON_SURFACE: u32 = super::palette::NEUTRAL90;
    pub const ON_SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT80;
    pub const ON_TERTIARY: u32 = super::palette::TERTIARY20;
    pub const ON_TERTIARY_CONTAINER: u32 = super::palette::TERTIARY90;
    pub const ON_TERTIARY_FIXED: u32 = super::palette::TERTIARY10;
    pub const ON_TERTIARY_FIXED_VARIANT: u32 = super::palette::TERTIARY30;
    pub const OUTLINE: u32 = super::palette::NEUTRAL_VARIANT60;
    pub const OUTLINE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT30;
    pub const PRIMARY: u32 = super::palette::PRIMARY80;
    pub const PRIMARY_CONTAINER: u32 = super::palette::PRIMARY30;
    pub const PRIMARY_FIXED: u32 = super::palette::PRIMARY90;
    pub const PRIMARY_FIXED_DIM: u32 = super::palette::PRIMARY80;
    pub const SCRIM: u32 = super::palette::NEUTRAL0;
    pub const SECONDARY: u32 = super::palette::SECONDARY80;
    pub const SECONDARY_CONTAINER: u32 = super::palette::SECONDARY30;
    pub const SECONDARY_FIXED: u32 = super::palette::SECONDARY90;
    pub const SECONDARY_FIXED_DIM: u32 = super::palette::SECONDARY80;
    pub const SURFACE: u32 = super::palette::NEUTRAL6;
    pub const SURFACE_BRIGHT: u32 = super::palette::NEUTRAL24;
    pub const SURFACE_CONTAINER: u32 = super::palette::NEUTRAL12;
    pub const SURFACE_CONTAINER_HIGH: u32 = super::palette::NEUTRAL17;
    pub const SURFACE_CONTAINER_HIGHEST: u32 = super::palette::NEUTRAL22;
    pub const SURFACE_CONTAINER_LOW: u32 = super::palette::NEUTRAL10;
    pub const SURFACE_CONTAINER_LOWEST: u32 = super::palette::NEUTRAL4;
    pub const SURFACE_DIM: u32 = super::palette::NEUTRAL6;
    pub const SURFACE_TINT: u32 = PRIMARY;
    pub const SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT30;
    pub const TERTIARY: u32 = super::palette::TERTIARY80;
    pub const TERTIARY_CONTAINER: u32 = super::palette::TERTIARY30;
    pub const TERTIARY_FIXED: u32 = super::palette::TERTIARY90;
    pub const TERTIARY_FIXED_DIM: u32 = super::palette::TERTIARY80;
}

pub mod color_light {
    pub const BACKGROUND: u32 = super::palette::NEUTRAL98;
    pub const ERROR: u32 = super::palette::ERROR40;
    pub const ERROR_CONTAINER: u32 = super::palette::ERROR90;
    pub const INVERSE_ON_SURFACE: u32 = super::palette::NEUTRAL95;
    pub const INVERSE_PRIMARY: u32 = super::palette::PRIMARY80;
    pub const INVERSE_SURFACE: u32 = super::palette::NEUTRAL20;
    pub const ON_BACKGROUND: u32 = super::palette::NEUTRAL10;
    pub const ON_ERROR: u32 = super::palette::ERROR100;
    pub const ON_ERROR_CONTAINER: u32 = super::palette::ERROR10;
    pub const ON_PRIMARY: u32 = super::palette::PRIMARY100;
    pub const ON_PRIMARY_CONTAINER: u32 = super::palette::PRIMARY10;
    pub const ON_PRIMARY_FIXED: u32 = super::palette::PRIMARY10;
    pub const ON_PRIMARY_FIXED_VARIANT: u32 = super::palette::PRIMARY30;
    pub const ON_SECONDARY: u32 = super::palette::SECONDARY100;
    pub const ON_SECONDARY_CONTAINER: u32 = super::palette::SECONDARY10;
    pub const ON_SECONDARY_FIXED: u32 = super::palette::SECONDARY10;
    pub const ON_SECONDARY_FIXED_VARIANT: u32 = super::palette::SECONDARY30;
    pub const ON_SURFACE: u32 = super::palette::NEUTRAL10;
    pub const ON_SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT30;
    pub const ON_TERTIARY: u32 = super::palette::TERTIARY100;
    pub const ON_TERTIARY_CONTAINER: u32 = super::palette::TERTIARY10;
    pub const ON_TERTIARY_FIXED: u32 = super::palette::TERTIARY10;
    pub const ON_TERTIARY_FIXED_VARIANT: u32 = super::palette::TERTIARY30;
    pub const OUTLINE: u32 = super::palette::NEUTRAL_VARIANT50;
    pub const OUTLINE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT80;
    pub const PRIMARY: u32 = super::palette::PRIMARY40;
    pub const PRIMARY_CONTAINER: u32 = super::palette::PRIMARY90;
    pub const PRIMARY_FIXED: u32 = super::palette::PRIMARY90;
    pub const PRIMARY_FIXED_DIM: u32 = super::palette::PRIMARY80;
    pub const SCRIM: u32 = super::palette::NEUTRAL0;
    pub const SECONDARY: u32 = super::palette::SECONDARY40;
    pub const SECONDARY_CONTAINER: u32 = super::palette::SECONDARY90;
    pub const SECONDARY_FIXED: u32 = super::palette::SECONDARY90;
    pub const SECONDARY_FIXED_DIM: u32 = super::palette::SECONDARY80;
    pub const SURFACE: u32 = super::palette::NEUTRAL98;
    pub const SURFACE_BRIGHT: u32 = super::palette::NEUTRAL98;
    pub const SURFACE_CONTAINER: u32 = super::palette::NEUTRAL94;
    pub const SURFACE_CONTAINER_HIGH: u32 = super::palette::NEUTRAL92;
    pub const SURFACE_CONTAINER_HIGHEST: u32 = super::palette::NEUTRAL90;
    pub const SURFACE_CONTAINER_LOW: u32 = super::palette::NEUTRAL96;
    pub const SURFACE_CONTAINER_LOWEST: u32 = super::palette::NEUTRAL100;
    pub const SURFACE_DIM: u32 = super::palette::NEUTRAL87;
    pub const SURFACE_TINT: u32 = PRIMARY;
    pub const SURFACE_VARIANT: u32 = super::palette::NEUTRAL_VARIANT90;
    pub const TERTIARY: u32 = super::palette::TERTIARY40;
    pub const TERTIARY_CONTAINER: u32 = super::palette::TERTIARY90;
    pub const TERTIARY_FIXED: u32 = super::palette::TERTIARY90;
    pub const TERTIARY_FIXED_DIM: u32 = super::palette::TERTIARY80;
}

pub mod connected_button_group_small {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    pub const PRESSED_INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    pub const SELECTED_INNER_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

pub mod date_input_modal {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CONTAINER_HEIGHT: f32 = 512.0;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const CONTAINER_SURFACE_TINT_LAYER_COLOR: super::ColorKey = super::ColorKey::SurfaceTint;
    pub const CONTAINER_WIDTH: f32 = 328.0;
    pub const HEADER_CONTAINER_HEIGHT: f32 = 120.0;
    pub const HEADER_CONTAINER_WIDTH: f32 = 328.0;
    pub const HEADER_HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADER_HEADLINE_FONT: super::TypeKey = super::TypeKey::HeadlineLarge;
    pub const HEADER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADER_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
}

pub mod date_picker_modal {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const DATE_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const DATE_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const DATE_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DATE_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const DATE_STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const DATE_TODAY_CONTAINER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DATE_TODAY_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DATE_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HEADER_HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADER_HEADLINE_FONT: super::TypeKey = super::TypeKey::HeadlineLarge;
    pub const HEADER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADER_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const RANGE_SELECTION_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const RANGE_SELECTION_HEADER_HEADLINE_FONT: super::TypeKey = super::TypeKey::TitleLarge;
    pub const RANGE_SELECTION_MONTH_SUBHEAD_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const RANGE_SELECTION_MONTH_SUBHEAD_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    pub const SELECTION_DATE_IN_RANGE_RANGE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const WEEKDAYS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const WEEKDAYS_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const YEAR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const YEAR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const YEAR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const YEAR_STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const YEAR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CONTAINER_HEIGHT: f32 = 568.0;
    pub const CONTAINER_WIDTH: f32 = 360.0;
    pub const DATE_CONTAINER_HEIGHT: f32 = 40.0;
    pub const DATE_CONTAINER_WIDTH: f32 = 40.0;
    pub const DATE_STATE_LAYER_HEIGHT: f32 = 40.0;
    pub const DATE_STATE_LAYER_WIDTH: f32 = 40.0;
    pub const DATE_TODAY_CONTAINER_OUTLINE_WIDTH: f32 = 1.0;
    pub const HEADER_CONTAINER_HEIGHT: f32 = 120.0;
    pub const HEADER_CONTAINER_WIDTH: f32 = 360.0;
    pub const RANGE_SELECTION_ACTIVE_INDICATOR_CONTAINER_HEIGHT: f32 = 40.0;
    pub const RANGE_SELECTION_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const RANGE_SELECTION_HEADER_CONTAINER_HEIGHT: f32 = 128.0;
    pub const YEAR_CONTAINER_HEIGHT: f32 = 36.0;
    pub const YEAR_CONTAINER_WIDTH: f32 = 72.0;
    pub const YEAR_STATE_LAYER_HEIGHT: f32 = 36.0;
    pub const YEAR_STATE_LAYER_WIDTH: f32 = 72.0;
}

pub mod dialog {
    pub const ACTION_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTION_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTION_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTION_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const ACTION_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::HeadlineSmall;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const ICON_SIZE: f32 = 24.0;
}

pub mod divider {
    pub const COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const THICKNESS: f32 = 1.0;
}

pub mod docked_toolbar {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    pub const CONTAINER_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const CONTAINER_MAX_SPACING: f32 = 32.0;
    pub const CONTAINER_MIN_SPACING: f32 = 4.0;
    pub const CONTAINER_TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod drag_handle {
    pub const COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const DRAGGED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DRAGGED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_WIDTH: f32 = 24.0;
    pub const DRAGGED_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DRAGGED_HEIGHT: f32 = 52.0;
    pub const DRAGGED_WIDTH: f32 = 12.0;
    pub const ELEVATION: f32 = super::elevation::LEVEL0;
    pub const HEIGHT: f32 = 48.0;
    pub const PRESSED_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const PRESSED_HEIGHT: f32 = 52.0;
    pub const PRESSED_WIDTH: f32 = 12.0;
    pub const WIDTH: f32 = 4.0;
}

pub mod elevated_button {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
}

pub mod elevated_card {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const ICON_SIZE: f32 = 24.0;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
}

pub mod elevation {
    pub const LEVEL0: f32 = 0.0;
    pub const LEVEL1: f32 = 1.0;
    pub const LEVEL2: f32 = 3.0;
    pub const LEVEL3: f32 = 6.0;
    pub const LEVEL4: f32 = 8.0;
    pub const LEVEL5: f32 = 12.0;
}

pub mod expanded_list {
    pub const COLLAPSED_ITEM_TRAILING_ICON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const COLLAPSED_ITEM_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const EXPANDED_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const EXPANDED_ITEM_SEGMENTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const EXPANDED_ITEM_TRAILING_ICON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const EXPANDED_ITEM_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TRAILING_ICON_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
}

pub mod expressive_motion {
    pub const SPRING_DEFAULT_EFFECTS_DAMPING: f32 = 1.0;
    pub const SPRING_DEFAULT_EFFECTS_STIFFNESS: f32 = 1600.0;
    pub const SPRING_DEFAULT_SPATIAL_DAMPING: f32 = 0.8;
    pub const SPRING_DEFAULT_SPATIAL_STIFFNESS: f32 = 380.0;
    pub const SPRING_FAST_EFFECTS_DAMPING: f32 = 1.0;
    pub const SPRING_FAST_EFFECTS_STIFFNESS: f32 = 3800.0;
    pub const SPRING_FAST_SPATIAL_DAMPING: f32 = 0.6;
    pub const SPRING_FAST_SPATIAL_STIFFNESS: f32 = 800.0;
    pub const SPRING_SLOW_EFFECTS_DAMPING: f32 = 1.0;
    pub const SPRING_SLOW_EFFECTS_STIFFNESS: f32 = 800.0;
    pub const SPRING_SLOW_SPATIAL_DAMPING: f32 = 0.8;
    pub const SPRING_SLOW_SPATIAL_STIFFNESS: f32 = 200.0;
}

pub mod extended_fab_large {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::HeadlineSmall;
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    pub const ICON_SIZE: f32 = 36.0;
    pub const LEADING_SPACE: f32 = 28.0;
    pub const TRAILING_SPACE: f32 = 28.0;
}

pub mod extended_fab_medium {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeIncreased;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::TitleLarge;
    pub const CONTAINER_HEIGHT: f32 = 80.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE150;
    pub const ICON_SIZE: f32 = 28.0;
    pub const LEADING_SPACE: f32 = 26.0;
    pub const TRAILING_SPACE: f32 = 26.0;
}

pub mod extended_fab_primary_container {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod extended_fab_primary {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod extended_fab_secondary_container {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod extended_fab_small {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const LABEL_TEXT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    pub const ICON_SIZE: f32 = 24.0;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod fab_baseline {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const CONTAINER_WIDTH: f32 = 56.0;
    pub const ICON_SIZE: f32 = 24.0;
}

pub mod fab_large {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    pub const CONTAINER_WIDTH: f32 = 96.0;
    pub const ICON_SIZE: f32 = 36.0;
}

pub mod fab_medium {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeIncreased;
    pub const CONTAINER_HEIGHT: f32 = 80.0;
    pub const CONTAINER_WIDTH: f32 = 80.0;
    pub const ICON_SIZE: f32 = 28.0;
}

pub mod fab_menu_baseline {
    pub const CLOSE_BUTTON_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ITEM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ITEM_LABEL_TEXT: super::TypeKey = super::TypeKey::TitleMedium;
    pub const CLOSE_BUTTON_BETWEEN_SPACE: f32 = super::measurement::SPACE100;
    pub const CLOSE_BUTTON_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CLOSE_BUTTON_CONTAINER_HEIGHT: f32 = 56.0;
    pub const CLOSE_BUTTON_CONTAINER_WIDTH: f32 = 56.0;
    pub const CLOSE_BUTTON_ICON_SIZE: f32 = 20.0;
    pub const ITEM_BETWEEN_SPACE: f32 = super::measurement::SPACE50;
    pub const ITEM_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ITEM_CONTAINER_HEIGHT: f32 = 56.0;
    pub const ITEM_ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    pub const ITEM_ICON_SIZE: f32 = 24.0;
    pub const ITEM_LEADING_SPACE: f32 = super::measurement::SPACE300;
    pub const ITEM_TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

pub mod fab_menu_primary_container {
    pub const LIST_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const LIST_ITEM_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LIST_ITEM_FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const LIST_ITEM_HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const LIST_ITEM_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_menu_secondary_container {
    pub const LIST_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const LIST_ITEM_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LIST_ITEM_FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const LIST_ITEM_HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const LIST_ITEM_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_menu_tertiary_container {
    pub const LIST_ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const LIST_ITEM_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const LIST_ITEM_FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const LIST_ITEM_HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const LIST_ITEM_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_primary_container {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_primary {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_secondary_container {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_secondary {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod fab_small {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const CONTAINER_WIDTH: f32 = 40.0;
    pub const ICON_SIZE: f32 = 24.0;
}

pub mod fab_tertiary {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
}

pub mod filled_autocomplete {
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmallTop;
    pub const DISABLED_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const MENU_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const MENU_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodySmall;
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    pub const DISABLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    pub const DISABLED_ACTIVE_INDICATOR_OPACITY: f32 = 0.38;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.04;
    pub const DISABLED_INPUT_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
    pub const HOVER_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    pub const LEADING_ICON_SIZE: f32 = 20.0;
    pub const MENU_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

pub mod filled_button {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

pub mod filled_card {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceVariant;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ICON_SIZE: f32 = 24.0;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

pub mod filled_icon_button {
    pub const COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_OPACITY: f32 = 0.38;
}

pub mod filled_text_field {
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmallTop;
    pub const DISABLED_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const FOCUS_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INPUT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const INPUT_PLACEHOLDER_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_PREFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_SUFFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_FONT: super::TypeKey = super::TypeKey::BodySmall;
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    pub const DISABLED_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    pub const DISABLED_ACTIVE_INDICATOR_OPACITY: f32 = 0.38;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.04;
    pub const DISABLED_INPUT_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_SUPPORTING_OPACITY: f32 = 0.38;
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const FOCUS_ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
    pub const HOVER_ACTIVE_INDICATOR_HEIGHT: f32 = 1.0;
    pub const LEADING_ICON_SIZE: f32 = 24.0;
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

pub mod filled_tonal_button {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const FOCUSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const HOVERED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

pub mod filled_tonal_icon_button {
    pub const COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSecondary;
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_OPACITY: f32 = 0.38;
}

pub mod filter_chip {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ELEVATED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ELEVATED_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const ELEVATED_UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const FLAT_DISABLED_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_DISABLED_UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const FLAT_UNSELECTED_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FLAT_UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const SELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const ELEVATED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ELEVATED_DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ELEVATED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    pub const ELEVATED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ELEVATED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const ELEVATED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const FLAT_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_DISABLED_SELECTED_CONTAINER_OPACITY: f32 = 0.12;
    pub const FLAT_DISABLED_UNSELECTED_OUTLINE_OPACITY: f32 = 0.12;
    pub const FLAT_SELECTED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_SELECTED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const FLAT_SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    pub const FLAT_SELECTED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_UNSELECTED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_UNSELECTED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
    pub const FLAT_UNSELECTED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ICON_SIZE: f32 = 18.0;
}

pub mod floating_toolbar_fab {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const MEDIUM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeIncreased;
    pub const STANDARD_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const STANDARD_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const VIBRANT_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const VIBRANT_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE100;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const CONTAINER_WIDTH: f32 = 56.0;
    pub const ICON_SIZE: f32 = 24.0;
    pub const MEDIUM_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const MEDIUM_CONTAINER_HEIGHT: f32 = 80.0;
    pub const MEDIUM_CONTAINER_WIDTH: f32 = 80.0;
    pub const MEDIUM_ICON_SIZE: f32 = 28.0;
}

pub mod floating_toolbar {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_BETWEEN_SPACE: f32 = super::measurement::SPACE50;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CONTAINER_LEADING_SPACE: f32 = super::measurement::SPACE100;
    pub const CONTAINER_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    pub const HORIZONTAL_CONTAINER_EXTERNAL_SPACE: f32 = super::measurement::SPACE200;
    pub const HORIZONTAL_CONTAINER_HEIGHT: f32 = 64.0;
    pub const VERTICAL_CONTAINER_EXTERNAL_SPACE: f32 = super::measurement::SPACE300;
    pub const VERTICAL_CONTAINER_WIDTH: f32 = 64.0;
}

pub mod icon_button_large {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE400;
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE400;
    pub const ICON_SIZE: f32 = 32.0;
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 2.0;
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE600;
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE600;
}

pub mod icon_button_medium {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const ICON_SIZE: f32 = 24.0;
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE150;
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE150;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE300;
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE300;
}

pub mod icon_button_small {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE100;
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    pub const ICON_SIZE: f32 = 24.0;
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE50;
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE175;
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE175;
}

pub mod icon_button {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE100;
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE100;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const ICON_SIZE: f32 = 24.0;
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE50;
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE175;
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE175;
}

pub mod icon_button_x_large {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 136.0;
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE600;
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE600;
    pub const ICON_SIZE: f32 = 40.0;
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE400;
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE400;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 3.0;
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE900;
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE900;
}

pub mod icon_button_x_small {
    pub const CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const PRESSED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const SELECTED_CONTAINER_SHAPE_ROUND: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SELECTED_CONTAINER_SHAPE_SQUARE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const DEFAULT_LEADING_SPACE: f32 = super::measurement::SPACE75;
    pub const DEFAULT_TRAILING_SPACE: f32 = super::measurement::SPACE75;
    pub const ICON_SIZE: f32 = 20.0;
    pub const NARROW_LEADING_SPACE: f32 = super::measurement::SPACE50;
    pub const NARROW_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    pub const OUTLINED_OUTLINE_WIDTH: f32 = 1.0;
    pub const WIDE_LEADING_SPACE: f32 = super::measurement::SPACE125;
    pub const WIDE_TRAILING_SPACE: f32 = super::measurement::SPACE125;
}

pub mod input_chip {
    pub const AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const SELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const UNSELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const AVATAR_SIZE: f32 = 24.0;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const DISABLED_AVATAR_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_SELECTED_CONTAINER_OPACITY: f32 = 0.12;
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_UNSELECTED_OUTLINE_OPACITY: f32 = 0.12;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const LEADING_ICON_SIZE: f32 = 18.0;
    pub const SELECTED_OUTLINE_WIDTH: f32 = 0.0;
    pub const TRAILING_ICON_SIZE: f32 = 18.0;
    pub const UNSELECTED_OUTLINE_WIDTH: f32 = 1.0;
}

pub mod linear_progress_indicator {
    pub const ACTIVE_THICKNESS: f32 = 4.0;
    pub const ACTIVE_WAVE_AMPLITUDE: f32 = 3.0;
    pub const ACTIVE_WAVE_WAVELENGTH: f32 = 40.0;
    pub const HEIGHT: f32 = 4.0;
    pub const INDETERMINATE_ACTIVE_WAVE_WAVELENGTH: f32 = 20.0;
    pub const LARGE_HEIGHT: f32 = 10.0;
    pub const STOP_SIZE: f32 = 4.0;
    pub const STOP_TRAILING_SPACE: f32 = super::measurement::SPACE0;
    pub const TRACK_ACTIVE_SPACE: f32 = super::measurement::SPACE50;
    pub const TRACK_THICKNESS: f32 = 4.0;
}

pub mod list {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const ITEM_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const ITEM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const ITEM_DISABLED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const ITEM_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DRAGGED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DRAGGED_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_DRAGGED_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_FOCUS_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_FOCUS_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_HOVER_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_HOVER_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_HOVERED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const ITEM_LEADING_AVATAR_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const ITEM_LEADING_AVATAR_LABEL_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const ITEM_LEADING_AVATAR_LABEL_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    pub const ITEM_LEADING_AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_LEADING_IMAGE_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const ITEM_LEADING_IMAGE_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const ITEM_LEADING_VIDEO_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const ITEM_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_OVERLINE_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    pub const ITEM_PRESSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_PRESSED_LEADING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_PRESSED_TRAILING_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_SEGMENTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const ITEM_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const ITEM_SELECTED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DISABLED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DISABLED_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DRAGGED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_DRAGGED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_FOCUSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_HOVERED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_PRESSED_CONTAINER_EXPRESSIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_SELECTED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SELECTED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_TRAILING_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    pub const ITEM_UNSELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DIVIDER_BOTTOM_SPACE: f32 = super::measurement::SPACE0;
    pub const DIVIDER_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const DIVIDER_TOP_SPACE: f32 = super::measurement::SPACE0;
    pub const DIVIDER_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const ITEM_BETWEEN_SPACE: f32 = super::measurement::SPACE150;
    pub const ITEM_BOTTOM_SPACE: f32 = super::measurement::SPACE125;
    pub const ITEM_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_OVERLINE_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_STATE_LAYER_OPACITY: f32 = 0.1;
    pub const ITEM_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const ITEM_LARGE_LEADING_VIDEO_HEIGHT: f32 = 64.0;
    pub const ITEM_LARGE_LEADING_VIDEO_WIDTH: f32 = 114.0;
    pub const ITEM_LEADING_AVATAR_SIZE: f32 = 40.0;
    pub const ITEM_LEADING_ICON_EXPRESSIVE_SIZE: f32 = 20.0;
    pub const ITEM_LEADING_ICON_SIZE: f32 = 24.0;
    pub const ITEM_LEADING_IMAGE_HEIGHT: f32 = 56.0;
    pub const ITEM_LEADING_IMAGE_WIDTH: f32 = 56.0;
    pub const ITEM_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const ITEM_LEADING_VIDEO_WIDTH: f32 = 100.0;
    pub const ITEM_ONE_LINE_CONTAINER_HEIGHT: f32 = 56.0;
    pub const ITEM_SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_OVERLINE_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_STATE_LAYER_OPACITY: f32 = 0.1;
    pub const ITEM_SELECTED_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SMALL_LEADING_VIDEO_HEIGHT: f32 = 56.0;
    pub const ITEM_SMALL_LEADING_VIDEO_WIDTH: f32 = 100.0;
    pub const ITEM_THREE_LINE_CONTAINER_HEIGHT: f32 = 88.0;
    pub const ITEM_TOP_SPACE: f32 = super::measurement::SPACE125;
    pub const ITEM_TRAILING_ICON_EXPRESSIVE_SIZE: f32 = 20.0;
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 24.0;
    pub const ITEM_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const ITEM_TWO_LINE_CONTAINER_HEIGHT: f32 = 72.0;
    pub const SEGMENTED_GAP: f32 = super::measurement::SPACE25;
}

pub mod loading_indicator {
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINED_ACTIVE_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const CONTAINED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ACTIVE_SIZE: f32 = 38.0;
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    pub const CONTAINER_WIDTH: f32 = 48.0;
}

pub mod measurement {
    pub const SPACE0: f32 = 0.0;
    pub const SPACE100: f32 = 8.0;
    pub const SPACE125: f32 = 10.0;
    pub const SPACE150: f32 = 12.0;
    pub const SPACE175: f32 = 14.0;
    pub const SPACE200: f32 = 16.0;
    pub const SPACE25: f32 = 2.0;
    pub const SPACE250: f32 = 20.0;
    pub const SPACE300: f32 = 24.0;
    pub const SPACE400: f32 = 32.0;
    pub const SPACE450: f32 = 36.0;
    pub const SPACE50: f32 = 4.0;
    pub const SPACE500: f32 = 40.0;
    pub const SPACE600: f32 = 48.0;
    pub const SPACE700: f32 = 56.0;
    pub const SPACE75: f32 = 6.0;
    pub const SPACE800: f32 = 64.0;
    pub const SPACE900: f32 = 72.0;
}

pub mod menu {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
}

pub mod motion {
    pub const DURATION_EXTRA_LONG1: f32 = 700.0;
    pub const DURATION_EXTRA_LONG2: f32 = 800.0;
    pub const DURATION_EXTRA_LONG3: f32 = 900.0;
    pub const DURATION_EXTRA_LONG4: f32 = 1000.0;
    pub const DURATION_LONG1: f32 = 450.0;
    pub const DURATION_LONG2: f32 = 500.0;
    pub const DURATION_LONG3: f32 = 550.0;
    pub const DURATION_LONG4: f32 = 600.0;
    pub const DURATION_MEDIUM1: f32 = 250.0;
    pub const DURATION_MEDIUM2: f32 = 300.0;
    pub const DURATION_MEDIUM3: f32 = 350.0;
    pub const DURATION_MEDIUM4: f32 = 400.0;
    pub const DURATION_SHORT1: f32 = 50.0;
    pub const DURATION_SHORT2: f32 = 100.0;
    pub const DURATION_SHORT3: f32 = 150.0;
    pub const DURATION_SHORT4: f32 = 200.0;
    pub const EASING_EMPHASIZED_CUBIC_BEZIER: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
    pub const EASING_EMPHASIZED_ACCELERATE_CUBIC_BEZIER: [f32; 4] = [0.3, 0.0, 0.8, 0.15];
    pub const EASING_EMPHASIZED_DECELERATE_CUBIC_BEZIER: [f32; 4] = [0.05, 0.7, 0.1, 1.0];
    pub const EASING_LEGACY_CUBIC_BEZIER: [f32; 4] = [0.4, 0.0, 0.2, 1.0];
    pub const EASING_LEGACY_ACCELERATE_CUBIC_BEZIER: [f32; 4] = [0.4, 0.0, 1.0, 1.0];
    pub const EASING_LEGACY_DECELERATE_CUBIC_BEZIER: [f32; 4] = [0.0, 0.0, 0.2, 1.0];
    pub const EASING_LINEAR_CUBIC_BEZIER: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
    pub const EASING_STANDARD_CUBIC_BEZIER: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
    pub const EASING_STANDARD_ACCELERATE_CUBIC_BEZIER: [f32; 4] = [0.3, 0.0, 1.0, 1.0];
    pub const EASING_STANDARD_DECELERATE_CUBIC_BEZIER: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
}

pub mod navigation_bar_horizontal_item {
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 40.0;
    pub const ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    pub const ACTIVE_INDICATOR_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const ACTIVE_INDICATOR_TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod navigation_bar {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const ITEM_ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const ITEM_ACTIVE_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ITEM_ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const ITEM_INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    pub const ITEM_ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = 4.0;
    pub const ITEM_BETWEEN_SPACE: f32 = super::measurement::SPACE0;
    pub const ITEM_ICON_SIZE: f32 = 24.0;
    pub const TALL_CONTAINER_HEIGHT: f32 = 80.0;
}

pub mod navigation_bar_vertical_item {
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 32.0;
    pub const ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 56.0;
    pub const CONTAINER_BETWEEN_SPACE: f32 = super::measurement::SPACE75;
}

pub mod navigation_drawer {
    pub const ACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 56.0;
    pub const ACTIVE_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 336.0;
    pub const ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const BOTTOM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeTop;
    pub const CONTAINER_HEIGHT_PERCENT: f32 = 100.0;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLargeEnd;
    pub const CONTAINER_WIDTH: f32 = 360.0;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    pub const ICON_SIZE: f32 = 24.0;
    pub const INACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const LARGE_BADGE_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LARGE_BADGE_LABEL_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const MODAL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const MODAL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const STANDARD_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const STANDARD_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

pub mod navigation_rail_baseline_item {
    pub const ACTIVE_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const ACTIVE_INDICATOR_ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
    pub const ACTIVE_INDICATOR_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const ACTIVE_INDICATOR_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const CONTAINER_HEIGHT: f32 = 64.0;
    pub const CONTAINER_VERTICAL_SPACE: f32 = super::measurement::SPACE75;
    pub const HEADER_SPACE_MINIMUM: f32 = super::measurement::SPACE500;
    pub const ICON_SIZE: f32 = 24.0;
    pub const SHORT_CONTAINER_HEIGHT: f32 = 56.0;
}

pub mod navigation_rail_collapsed {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const CONTAINER_WIDTH: f32 = 96.0;
    pub const ITEM_VERTICAL_SPACE: f32 = super::measurement::SPACE50;
    pub const NARROW_CONTAINER_WIDTH: f32 = 80.0;
    pub const TOP_SPACE: f32 = 44.0;
}

pub mod navigation_rail_color {
    pub const ITEM_ACTIVE_FOCUSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_ACTIVE_HOVERED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_ACTIVE_ICON: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_ACTIVE_INDICATOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const ITEM_ACTIVE_LABEL_TEXT: super::ColorKey = super::ColorKey::Secondary;
    pub const ITEM_ACTIVE_PRESSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_INACTIVE_FOCUSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_INACTIVE_HOVERED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_INACTIVE_ICON: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_INACTIVE_LABEL_TEXT: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_INACTIVE_PRESSED_STATE_LAYER: super::ColorKey = super::ColorKey::OnSecondaryContainer;
}

pub mod navigation_rail_expanded {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const MODAL_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const MODAL_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const CONTAINER_WIDTH_MAXIMUM: f32 = 360.0;
    pub const CONTAINER_WIDTH_MINIMUM: f32 = 220.0;
    pub const MODAL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const TOP_SPACE: f32 = 44.0;
}

pub mod navigation_rail_horizontal_item {
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 56.0;
    pub const FULL_WIDTH_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const FULL_WIDTH_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE100;
}

pub mod navigation_rail_vertical_item {
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 32.0;
    pub const ACTIVE_INDICATOR_WIDTH: f32 = 56.0;
    pub const ICON_LABEL_SPACE: f32 = super::measurement::SPACE50;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod outlined_autocomplete {
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const DISABLED_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const FOCUS_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const MENU_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const MENU_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodySmall;
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_INPUT_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    pub const DISABLED_OUTLINE_WIDTH: f32 = 1.0;
    pub const DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const FOCUS_OUTLINE_WIDTH: f32 = 2.0;
    pub const HOVER_OUTLINE_WIDTH: f32 = 1.0;
    pub const LEADING_ICON_SIZE: f32 = 24.0;
    pub const MENU_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const OUTLINE_WIDTH: f32 = 1.0;
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

pub mod outlined_button {
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVERED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

pub mod outlined_card {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const DRAGGED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const PRESSED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ICON_SIZE: f32 = 24.0;
    pub const OUTLINE_WIDTH: f32 = 1.0;
    pub const PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
}

pub mod outlined_icon_button {
    pub const COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    pub const SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_OPACITY: f32 = 0.38;
    pub const SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.1;
}

pub mod outlined_segmented_button {
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const UNSELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    pub const ICON_SIZE: f32 = 18.0;
    pub const OUTLINE_WIDTH: f32 = 1.0;
}

pub mod outlined_text_field {
    pub const CARET_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const DISABLED_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_FOCUS_CARET_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnErrorContainer;
    pub const ERROR_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ERROR_LABEL_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ERROR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const ERROR_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Error;
    pub const FOCUS_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_LABEL_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INPUT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const INPUT_PLACEHOLDER_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_PREFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_SUFFIX_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const SUPPORTING_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_FONT: super::TypeKey = super::TypeKey::BodySmall;
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_INPUT_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    pub const DISABLED_OUTLINE_WIDTH: f32 = 1.0;
    pub const DISABLED_SUPPORTING_OPACITY: f32 = 0.38;
    pub const DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const FOCUS_OUTLINE_WIDTH: f32 = 3.0;
    pub const HOVER_OUTLINE_WIDTH: f32 = 1.0;
    pub const LEADING_ICON_SIZE: f32 = 24.0;
    pub const OUTLINE_WIDTH: f32 = 1.0;
    pub const TRAILING_ICON_SIZE: f32 = 24.0;
}

pub mod palette {
    pub const BLACK: u32 = 0xFF000000;
    pub const BLUE0: u32 = 0xFF000000;
    pub const BLUE10: u32 = 0xFF001944;
    pub const BLUE100: u32 = 0xFFFFFFFF;
    pub const BLUE20: u32 = 0xFF012C6F;
    pub const BLUE30: u32 = 0xFF04409F;
    pub const BLUE40: u32 = 0xFF1157CE;
    pub const BLUE50: u32 = 0xFF3271EA;
    pub const BLUE60: u32 = 0xFF4E8FF8;
    pub const BLUE70: u32 = 0xFF76ACFF;
    pub const BLUE80: u32 = 0xFFA1C9FF;
    pub const BLUE90: u32 = 0xFFD0E4FF;
    pub const BLUE95: u32 = 0xFFE7F2FF;
    pub const BLUE98: u32 = 0xFFF5FAFF;
    pub const BLUE_VARIANT0: u32 = 0xFF000000;
    pub const BLUE_VARIANT10: u32 = 0xFF001F2D;
    pub const BLUE_VARIANT100: u32 = 0xFFFFFFFF;
    pub const BLUE_VARIANT20: u32 = 0xFF003549;
    pub const BLUE_VARIANT30: u32 = 0xFF004D68;
    pub const BLUE_VARIANT40: u32 = 0xFF006788;
    pub const BLUE_VARIANT50: u32 = 0xFF0081A8;
    pub const BLUE_VARIANT60: u32 = 0xFF009DC9;
    pub const BLUE_VARIANT70: u32 = 0xFF00BBEA;
    pub const BLUE_VARIANT80: u32 = 0xFF67D4FF;
    pub const BLUE_VARIANT90: u32 = 0xFFBDE9FF;
    pub const BLUE_VARIANT95: u32 = 0xFFE0F4FF;
    pub const BLUE_VARIANT98: u32 = 0xFFF4FAFF;
    pub const CYAN0: u32 = 0xFF000000;
    pub const CYAN10: u32 = 0xFF001F26;
    pub const CYAN100: u32 = 0xFFFFFFFF;
    pub const CYAN20: u32 = 0xFF003641;
    pub const CYAN30: u32 = 0xFF004E5D;
    pub const CYAN40: u32 = 0xFF00687C;
    pub const CYAN50: u32 = 0xFF00839B;
    pub const CYAN60: u32 = 0xFF009EBB;
    pub const CYAN70: u32 = 0xFF00BBDF;
    pub const CYAN80: u32 = 0xFF60D5F3;
    pub const CYAN90: u32 = 0xFFACEDFF;
    pub const CYAN95: u32 = 0xFFD8F6FF;
    pub const CYAN98: u32 = 0xFFF0FBFF;
    pub const ERROR0: u32 = 0xFF000000;
    pub const ERROR10: u32 = 0xFF410E0B;
    pub const ERROR100: u32 = 0xFFFFFFFF;
    pub const ERROR20: u32 = 0xFF601410;
    pub const ERROR30: u32 = 0xFF8C1D18;
    pub const ERROR40: u32 = 0xFFB3261E;
    pub const ERROR50: u32 = 0xFFDC362E;
    pub const ERROR60: u32 = 0xFFE46962;
    pub const ERROR70: u32 = 0xFFEC928E;
    pub const ERROR80: u32 = 0xFFF2B8B5;
    pub const ERROR90: u32 = 0xFFF9DEDC;
    pub const ERROR95: u32 = 0xFFFCEEEE;
    pub const ERROR98: u32 = 0xFFFFF8F7;
    pub const ERROR99: u32 = 0xFFFFFBF9;
    pub const GREEN0: u32 = 0xFF000000;
    pub const GREEN10: u32 = 0xFF002110;
    pub const GREEN100: u32 = 0xFFFFFFFF;
    pub const GREEN20: u32 = 0xFF00381F;
    pub const GREEN30: u32 = 0xFF00522C;
    pub const GREEN40: u32 = 0xFF006C35;
    pub const GREEN50: u32 = 0xFF128937;
    pub const GREEN60: u32 = 0xFF1AA64A;
    pub const GREEN70: u32 = 0xFF44C265;
    pub const GREEN80: u32 = 0xFF80DA88;
    pub const GREEN90: u32 = 0xFFBEEFBB;
    pub const GREEN95: u32 = 0xFFDDF8D8;
    pub const GREEN98: u32 = 0xFFF2FCEF;
    pub const GREY0: u32 = 0xFF000000;
    pub const GREY10: u32 = 0xFF1B1B1C;
    pub const GREY100: u32 = 0xFFFFFFFF;
    pub const GREY20: u32 = 0xFF303030;
    pub const GREY30: u32 = 0xFF474747;
    pub const GREY40: u32 = 0xFF5E5E5E;
    pub const GREY50: u32 = 0xFF777777;
    pub const GREY60: u32 = 0xFF919191;
    pub const GREY70: u32 = 0xFFABABAB;
    pub const GREY80: u32 = 0xFFC7C7C7;
    pub const GREY90: u32 = 0xFFE3E3E3;
    pub const GREY95: u32 = 0xFFF2F2F2;
    pub const GREY98: u32 = 0xFFF9F9F9;
    pub const GREY_VARIANT0: u32 = 0xFF000000;
    pub const GREY_VARIANT10: u32 = 0xFF191D1C;
    pub const GREY_VARIANT100: u32 = 0xFFFFFFFF;
    pub const GREY_VARIANT20: u32 = 0xFF2D312F;
    pub const GREY_VARIANT30: u32 = 0xFF444746;
    pub const GREY_VARIANT40: u32 = 0xFF5C5F5E;
    pub const GREY_VARIANT50: u32 = 0xFF747775;
    pub const GREY_VARIANT60: u32 = 0xFF8E918F;
    pub const GREY_VARIANT70: u32 = 0xFFA9ACAA;
    pub const GREY_VARIANT80: u32 = 0xFFC4C7C5;
    pub const GREY_VARIANT90: u32 = 0xFFE1E3E1;
    pub const GREY_VARIANT95: u32 = 0xFFEFF2EF;
    pub const GREY_VARIANT98: u32 = 0xFFF7FAF7;
    pub const NEUTRAL0: u32 = 0xFF000000;
    pub const NEUTRAL10: u32 = 0xFF1D1B20;
    pub const NEUTRAL100: u32 = 0xFFFFFFFF;
    pub const NEUTRAL12: u32 = 0xFF211F26;
    pub const NEUTRAL17: u32 = 0xFF2B2930;
    pub const NEUTRAL20: u32 = 0xFF322F35;
    pub const NEUTRAL22: u32 = 0xFF36343B;
    pub const NEUTRAL24: u32 = 0xFF3B383E;
    pub const NEUTRAL30: u32 = 0xFF48464C;
    pub const NEUTRAL4: u32 = 0xFF0F0D13;
    pub const NEUTRAL40: u32 = 0xFF605D64;
    pub const NEUTRAL50: u32 = 0xFF79767D;
    pub const NEUTRAL6: u32 = 0xFF141218;
    pub const NEUTRAL60: u32 = 0xFF938F96;
    pub const NEUTRAL70: u32 = 0xFFAEA9B1;
    pub const NEUTRAL80: u32 = 0xFFCAC5CD;
    pub const NEUTRAL87: u32 = 0xFFDED8E1;
    pub const NEUTRAL90: u32 = 0xFFE6E0E9;
    pub const NEUTRAL92: u32 = 0xFFECE6F0;
    pub const NEUTRAL94: u32 = 0xFFF3EDF7;
    pub const NEUTRAL95: u32 = 0xFFF5EFF7;
    pub const NEUTRAL96: u32 = 0xFFF7F2FA;
    pub const NEUTRAL98: u32 = 0xFFFEF7FF;
    pub const NEUTRAL99: u32 = 0xFFFFFBFF;
    pub const NEUTRAL_VARIANT0: u32 = 0xFF000000;
    pub const NEUTRAL_VARIANT10: u32 = 0xFF1D1A22;
    pub const NEUTRAL_VARIANT100: u32 = 0xFFFFFFFF;
    pub const NEUTRAL_VARIANT20: u32 = 0xFF322F37;
    pub const NEUTRAL_VARIANT30: u32 = 0xFF49454F;
    pub const NEUTRAL_VARIANT40: u32 = 0xFF605D66;
    pub const NEUTRAL_VARIANT50: u32 = 0xFF79747E;
    pub const NEUTRAL_VARIANT60: u32 = 0xFF938F99;
    pub const NEUTRAL_VARIANT70: u32 = 0xFFAEA9B4;
    pub const NEUTRAL_VARIANT80: u32 = 0xFFCAC4D0;
    pub const NEUTRAL_VARIANT90: u32 = 0xFFE7E0EC;
    pub const NEUTRAL_VARIANT95: u32 = 0xFFF5EEFA;
    pub const NEUTRAL_VARIANT98: u32 = 0xFFFDF7FF;
    pub const NEUTRAL_VARIANT99: u32 = 0xFFFFFBFE;
    pub const ORANGE0: u32 = 0xFF000000;
    pub const ORANGE10: u32 = 0xFF321200;
    pub const ORANGE100: u32 = 0xFFFFFFFF;
    pub const ORANGE20: u32 = 0xFF522302;
    pub const ORANGE30: u32 = 0xFF753403;
    pub const ORANGE40: u32 = 0xFF9A4600;
    pub const ORANGE50: u32 = 0xFFC05A01;
    pub const ORANGE60: u32 = 0xFFE86E00;
    pub const ORANGE70: u32 = 0xFFFF8D41;
    pub const ORANGE80: u32 = 0xFFFFB683;
    pub const ORANGE90: u32 = 0xFFFFDCC3;
    pub const ORANGE95: u32 = 0xFFFFEDE1;
    pub const ORANGE98: u32 = 0xFFFFF8F4;
    pub const PINK0: u32 = 0xFF000000;
    pub const PINK10: u32 = 0xFF3D0023;
    pub const PINK100: u32 = 0xFFFFFFFF;
    pub const PINK20: u32 = 0xFF620438;
    pub const PINK30: u32 = 0xFF8D0053;
    pub const PINK40: u32 = 0xFFB60D6E;
    pub const PINK50: u32 = 0xFFDC258D;
    pub const PINK60: u32 = 0xFFF94AAB;
    pub const PINK70: u32 = 0xFFFF7DD2;
    pub const PINK80: u32 = 0xFFFFAEE4;
    pub const PINK90: u32 = 0xFFFFD8EF;
    pub const PINK95: u32 = 0xFFFFECF6;
    pub const PINK98: u32 = 0xFFFFF7FC;
    pub const PRIMARY0: u32 = 0xFF000000;
    pub const PRIMARY10: u32 = 0xFF21005D;
    pub const PRIMARY100: u32 = 0xFFFFFFFF;
    pub const PRIMARY20: u32 = 0xFF381E72;
    pub const PRIMARY30: u32 = 0xFF4F378B;
    pub const PRIMARY40: u32 = 0xFF6750A4;
    pub const PRIMARY50: u32 = 0xFF7F67BE;
    pub const PRIMARY60: u32 = 0xFF9A82DB;
    pub const PRIMARY70: u32 = 0xFFB69DF8;
    pub const PRIMARY80: u32 = 0xFFD0BCFF;
    pub const PRIMARY90: u32 = 0xFFEADDFF;
    pub const PRIMARY95: u32 = 0xFFF6EDFF;
    pub const PRIMARY98: u32 = 0xFFFEF7FF;
    pub const PRIMARY99: u32 = 0xFFFFFBFE;
    pub const PURPLE0: u32 = 0xFF000000;
    pub const PURPLE10: u32 = 0xFF280255;
    pub const PURPLE100: u32 = 0xFFFFFFFF;
    pub const PURPLE20: u32 = 0xFF400B84;
    pub const PURPLE30: u32 = 0xFF5629A4;
    pub const PURPLE40: u32 = 0xFF7438D2;
    pub const PURPLE50: u32 = 0xFF9254EA;
    pub const PURPLE60: u32 = 0xFFAD72FF;
    pub const PURPLE70: u32 = 0xFFC597FF;
    pub const PURPLE80: u32 = 0xFFD9BAFD;
    pub const PURPLE90: u32 = 0xFFEEDCFE;
    pub const PURPLE95: u32 = 0xFFF7ECFE;
    pub const PURPLE98: u32 = 0xFFFDF8FF;
    pub const RED0: u32 = 0xFF000000;
    pub const RED10: u32 = 0xFF3A0907;
    pub const RED100: u32 = 0xFFFFFFFF;
    pub const RED20: u32 = 0xFF60150F;
    pub const RED30: u32 = 0xFF8A1A16;
    pub const RED40: u32 = 0xFFB3251E;
    pub const RED50: u32 = 0xFFDB372D;
    pub const RED60: u32 = 0xFFF55E57;
    pub const RED70: u32 = 0xFFFF8983;
    pub const RED80: u32 = 0xFFFFB3AE;
    pub const RED90: u32 = 0xFFFFDADC;
    pub const RED95: u32 = 0xFFFFECEE;
    pub const RED98: u32 = 0xFFFFF8F8;
    pub const SECONDARY0: u32 = 0xFF000000;
    pub const SECONDARY10: u32 = 0xFF1D192B;
    pub const SECONDARY100: u32 = 0xFFFFFFFF;
    pub const SECONDARY20: u32 = 0xFF332D41;
    pub const SECONDARY30: u32 = 0xFF4A4458;
    pub const SECONDARY40: u32 = 0xFF625B71;
    pub const SECONDARY50: u32 = 0xFF7A7289;
    pub const SECONDARY60: u32 = 0xFF958DA5;
    pub const SECONDARY70: u32 = 0xFFB0A7C0;
    pub const SECONDARY80: u32 = 0xFFCCC2DC;
    pub const SECONDARY90: u32 = 0xFFE8DEF8;
    pub const SECONDARY95: u32 = 0xFFF6EDFF;
    pub const SECONDARY98: u32 = 0xFFFEF7FF;
    pub const SECONDARY99: u32 = 0xFFFFFBFE;
    pub const TERTIARY0: u32 = 0xFF000000;
    pub const TERTIARY10: u32 = 0xFF31111D;
    pub const TERTIARY100: u32 = 0xFFFFFFFF;
    pub const TERTIARY20: u32 = 0xFF492532;
    pub const TERTIARY30: u32 = 0xFF633B48;
    pub const TERTIARY40: u32 = 0xFF7D5260;
    pub const TERTIARY50: u32 = 0xFF986977;
    pub const TERTIARY60: u32 = 0xFFB58392;
    pub const TERTIARY70: u32 = 0xFFD29DAC;
    pub const TERTIARY80: u32 = 0xFFEFB8C8;
    pub const TERTIARY90: u32 = 0xFFFFD8E4;
    pub const TERTIARY95: u32 = 0xFFFFECF1;
    pub const TERTIARY98: u32 = 0xFFFFF8F8;
    pub const TERTIARY99: u32 = 0xFFFFFBFA;
    pub const WHITE: u32 = 0xFFFFFFFF;
    pub const YELLOW0: u32 = 0xFF000000;
    pub const YELLOW10: u32 = 0xFF2F1400;
    pub const YELLOW100: u32 = 0xFFFFFFFF;
    pub const YELLOW20: u32 = 0xFF4D2600;
    pub const YELLOW30: u32 = 0xFF6D3A01;
    pub const YELLOW40: u32 = 0xFF8F4E06;
    pub const YELLOW50: u32 = 0xFFB16300;
    pub const YELLOW60: u32 = 0xFFD37B00;
    pub const YELLOW70: u32 = 0xFFEF9800;
    pub const YELLOW80: u32 = 0xFFFCBD00;
    pub const YELLOW90: u32 = 0xFFFFE07C;
    pub const YELLOW95: u32 = 0xFFFFF2B4;
    pub const YELLOW98: u32 = 0xFFFFFADE;
}

pub mod plain_tooltip {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SUPPORTING_TEXT_TYPE: super::TypeKey = super::TypeKey::BodySmall;
    pub const GAP_TRIGGER: f32 = super::measurement::SPACE50;
    pub const MAX_HEIGHT: f32 = 56.0;
    pub const MAX_WIDTH: f32 = 320.0;
    pub const MIN_HEIGHT: f32 = 24.0;
    pub const MIN_WIDTH: f32 = 40.0;
    pub const PADDING_HORIZONTAL: f32 = super::measurement::SPACE100;
    pub const PADDING_VERTICAL: f32 = super::measurement::SPACE50;
}

pub mod primary_navigation_tab {
    pub const ACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const INACTIVE_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INACTIVE_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 3.0;
    pub const ACTIVE_INDICATOR_SHAPE: [f32; 4] = [3.0; 4];
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    pub const ICON_SIZE: f32 = 24.0;
    pub const LARGE_CONTAINER_HEIGHT: f32 = 64.0;
}

pub mod progress_indicator {
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const STOP_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const STOP_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
}

pub mod radio_button {
    pub const DISABLED_SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SELECTED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_UNSELECTED_ICON_OPACITY: f32 = 0.38;
    pub const ICON_SIZE: f32 = 20.0;
    pub const STATE_LAYER_SIZE: f32 = 40.0;
}

pub mod reorder_list {
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ITEM_DROP_ZONE_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_OVERLINE_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
}

pub mod reveal_list {
    pub const ITEM_ACTION_BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ITEM_ACTION_ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ITEM_BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const ITEM_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_ICON_BUTTON_ACTION_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const ITEM_ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const ITEM_ICON_BUTTON_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ITEM_SEGMENTED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
}

pub mod rich_tooltip {
    pub const ACTION_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTION_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTION_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTION_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const ACTION_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const SUBHEAD_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUBHEAD_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
}

pub mod scrim {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Scrim;
    pub const CONTAINER_OPACITY: f32 = 0.32;
}

pub mod search_bar {
    pub const AVATAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINED_MOTION_SPRING: super::MotionKey = super::MotionKey::FastSpatial;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const HOVER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const PRESSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const AVATAR_SIZE: f32 = 30.0;
    pub const CONTAINED_ACTIONS_TRAILING_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    pub const CONTAINED_AVATAR_TARGET_SIZE: f32 = 48.0;
    pub const CONTAINED_ICON_LABEL_GAP: f32 = super::measurement::SPACE50;
    pub const CONTAINED_LEADING_MARGIN: f32 = super::measurement::SPACE300;
    pub const CONTAINED_LEADING_SPACE: f32 = super::measurement::SPACE50;
    pub const CONTAINED_NO_ACTIONS_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const CONTAINED_NO_ACTIONS_TRAILING_SPACE: f32 = super::measurement::SPACE200;
    pub const CONTAINED_TRAILING_ACTIONS_GAP: f32 = super::measurement::SPACE0;
    pub const CONTAINED_TRAILING_ACTIONS_LEADING_SPACE: f32 = super::measurement::SPACE50;
    pub const CONTAINED_TRAILING_MARGIN: f32 = super::measurement::SPACE300;
    pub const CONTAINED_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const ICON_SIZE: f32 = 24.0;
    pub const LABEL_TRAILING_TRAILING_ICON_ICON_SPACE: f32 = super::measurement::SPACE200;
    pub const LEADING_LEADING_ICON_ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod search_view {
    pub const CONTAINED_BACKGROUND_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const CONTAINED_DOCKED_BAR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CONTAINED_DOCKED_RESULTS_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    pub const DIVIDER_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const DOCKED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const FULL_SCREEN_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const HEADER_INPUT_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HEADER_INPUT_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const HEADER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HEADER_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADER_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const HEADER_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const CONTAINED_DOCKED_BAR_RESULTS_GAP: f32 = super::measurement::SPACE25;
    pub const CONTAINED_FULL_SCREEN_BAR_CONTAINER_HEIGHT: f32 = 56.0;
    pub const CONTAINED_ICON_LABEL_GAP: f32 = super::measurement::SPACE50;
    pub const CONTAINED_LEADING_MARGIN: f32 = super::measurement::SPACE150;
    pub const CONTAINED_TRAILING_MARGIN: f32 = super::measurement::SPACE150;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const DOCKED_HEADER_CONTAINER_HEIGHT: f32 = 56.0;
    pub const FULL_SCREEN_HEADER_CONTAINER_HEIGHT: f32 = 72.0;
    pub const LABEL_TRAILING_TRAILING_ICON_ICON_SPACE: f32 = super::measurement::SPACE200;
    pub const LEADING_LEADING_ICON_ICON_LABEL_SPACE: f32 = super::measurement::SPACE200;
    pub const LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const TRAILING_SPACE: f32 = super::measurement::SPACE200;
}

pub mod secondary_navigation_tab {
    pub const ACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ACTIVE_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const INACTIVE_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const INACTIVE_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleSmall;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ACTIVE_INDICATOR_HEIGHT: f32 = 2.0;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    pub const ICON_SIZE: f32 = 24.0;
}

pub mod segmented_menu {
    pub const ACTIVE_CONTAINER_SHAPE: f32 = 24.0;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerLarge;
    pub const GROUP_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const GROUP_PADDING: f32 = 4.0;
    pub const GROUP_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const HORIZONTAL_CONTAINER_BOTTOM_SPACE: f32 = 8.0;
    pub const HORIZONTAL_CONTAINER_TOP_SPACE: f32 = 8.0;
    pub const HORIZONTAL_ICON_ONLY_ITEM_BOTTOM_SPACE: f32 = 16.0;
    pub const HORIZONTAL_ICON_ONLY_ITEM_LEADING_SPACE: f32 = 16.0;
    pub const HORIZONTAL_ICON_ONLY_ITEM_SELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const HORIZONTAL_ICON_ONLY_ITEM_TOP_SPACE: f32 = 16.0;
    pub const HORIZONTAL_ICON_ONLY_ITEM_TRAILING_SPACE: f32 = 16.0;
    pub const HORIZONTAL_ICON_ONLY_SEGMENTED_GAP: f32 = 4.0;
    pub const HORIZONTAL_ITEM_BETWEEN_SPACE: f32 = 12.0;
    pub const HORIZONTAL_ITEM_BOTTOM_SPACE: f32 = 6.0;
    pub const HORIZONTAL_ITEM_FOCUSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const HORIZONTAL_ITEM_HOVERED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const HORIZONTAL_ITEM_LEADING_SPACE: f32 = 12.0;
    pub const HORIZONTAL_ITEM_PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const HORIZONTAL_ITEM_SELECTED_FOCUSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const HORIZONTAL_ITEM_SELECTED_HOVERED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const HORIZONTAL_ITEM_SELECTED_PRESSED_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const HORIZONTAL_ITEM_TOP_SPACE: f32 = 6.0;
    pub const HORIZONTAL_ITEM_TRAILING_SPACE: f32 = 12.0;
    pub const HORIZONTAL_SEGMENTED_GAP: f32 = 2.0;
    pub const INACTIVE_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const ITEM: f32 = 44.0;
    pub const ITEM_BETWEEN_SPACE: f32 = 12.0;
    pub const ITEM_BOTTOM_SPACE: f32 = 8.0;
    pub const ITEM_FIRST_CHILD_INNER_CORNER_CORNER_SIZE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const ITEM_FIRST_CHILD_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const ITEM_FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const ITEM_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const ITEM_LAST_CHILD_INNER_CORNER_CORNER_SIZE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const ITEM_LAST_CHILD_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const ITEM_LEADING_ICON_SIZE: f32 = 20.0;
    pub const ITEM_LEADING_SPACE: f32 = 16.0;
    pub const ITEM_SELECTED_SHAPE: super::ShapeKey = super::ShapeKey::CornerMedium;
    pub const ITEM_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const ITEM_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    pub const ITEM_TOP_SPACE: f32 = 8.0;
    pub const ITEM_TRAILING_ICON_SIZE: f32 = 20.0;
    pub const ITEM_TRAILING_SPACE: f32 = 16.0;
    pub const ITEM_TRAILING_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::LabelSmall;
    pub const SEGMENTED_GAP: f32 = 2.0;
}

pub mod shape {
    pub const CORNER_EXTRA_EXTRA_LARGE: [f32; 4] = [48.0; 4];
    pub const CORNER_EXTRA_LARGE: [f32; 4] = [28.0; 4];
    pub const CORNER_EXTRA_LARGE_INCREASED: [f32; 4] = [32.0; 4];
    pub const CORNER_EXTRA_LARGE_TOP: [f32; 4] = [28.0, 28.0, 0.0, 0.0];
    pub const CORNER_EXTRA_SMALL: [f32; 4] = [4.0; 4];
    pub const CORNER_EXTRA_SMALL_TOP: [f32; 4] = [4.0, 4.0, 0.0, 0.0];
    pub const CORNER_FULL: [f32; 4] = [f32::INFINITY; 4];
    pub const CORNER_LARGE: [f32; 4] = [16.0; 4];
    pub const CORNER_LARGE_END: [f32; 4] = [0.0, 16.0, 16.0, 0.0];
    pub const CORNER_LARGE_INCREASED: [f32; 4] = [20.0; 4];
    pub const CORNER_LARGE_START: [f32; 4] = [16.0, 0.0, 0.0, 16.0];
    pub const CORNER_LARGE_TOP: [f32; 4] = [16.0, 16.0, 0.0, 0.0];
    pub const CORNER_MEDIUM: [f32; 4] = [12.0; 4];
    pub const CORNER_NONE: [f32; 4] = [0.0; 4];
    pub const CORNER_SMALL: [f32; 4] = [8.0; 4];
    pub const CORNER_VALUE_EXTRA_EXTRA_LARGE: f32 = 48.0;
    pub const CORNER_VALUE_EXTRA_LARGE: f32 = 28.0;
    pub const CORNER_VALUE_EXTRA_LARGE_INCREASED: f32 = 32.0;
    pub const CORNER_VALUE_EXTRA_SMALL: f32 = 4.0;
    pub const CORNER_VALUE_LARGE: f32 = 16.0;
    pub const CORNER_VALUE_LARGE_INCREASED: f32 = 20.0;
    pub const CORNER_VALUE_MEDIUM: f32 = 12.0;
    pub const CORNER_VALUE_NONE: f32 = 0.0;
    pub const CORNER_VALUE_SMALL: f32 = 8.0;
}

pub mod sheet_bottom {
    pub const DOCKED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const DOCKED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLargeTop;
    pub const DOCKED_DRAG_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DOCKED_MINIMIZED_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerNone;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const DOCKED_DRAG_HANDLE_HEIGHT: f32 = 4.0;
    pub const DOCKED_DRAG_HANDLE_WIDTH: f32 = 32.0;
    pub const DOCKED_MODAL_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const DOCKED_STANDARD_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
}

pub mod slider {
    pub const ACTIVE_HANDLE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_HANDLE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ACTIVE_TRACK_OUTER_CORNER_CORNER_SIZE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const ACTIVE_TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const DISABLED_ACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const DISABLED_ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_INACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUS_INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const HANDLE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HANDLE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const INACTIVE_STOP_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const INACTIVE_TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const PRESSED_ACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_HANDLE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_INACTIVE_TRACK_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const STOP_INDICATOR_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const STOP_INDICATOR_COLOR_SELECTED: super::ColorKey = super::ColorKey::OnPrimary;
    pub const STOP_INDICATOR_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const VALUE_INDICATOR_CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    pub const VALUE_INDICATOR_LABEL_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const VALUE_INDICATOR_LABEL_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const ACTIVE_HANDLE_HEIGHT: f32 = 44.0;
    pub const ACTIVE_HANDLE_LEADING_SPACE: f32 = super::measurement::SPACE75;
    pub const ACTIVE_HANDLE_PADDING: f32 = super::measurement::SPACE75;
    pub const ACTIVE_HANDLE_TRAILING_SPACE: f32 = super::measurement::SPACE75;
    pub const ACTIVE_HANDLE_WIDTH: f32 = 4.0;
    pub const ACTIVE_STOP_INDICATOR_CONTAINER_OPACITY: f32 = 1.0;
    pub const ACTIVE_TRACK_HEIGHT: f32 = 16.0;
    pub const DISABLED_ACTIVE_TRACK_OPACITY: f32 = 0.38;
    pub const DISABLED_HANDLE_OPACITY: f32 = 0.38;
    pub const DISABLED_HANDLE_WIDTH: f32 = 4.0;
    pub const DISABLED_INACTIVE_TRACK_OPACITY: f32 = 0.12;
    pub const FOCUS_HANDLE_WIDTH: f32 = 2.0;
    pub const HANDLE_HEIGHT: f32 = 44.0;
    pub const HANDLE_WIDTH: f32 = 4.0;
    pub const HOVER_HANDLE_WIDTH: f32 = 4.0;
    pub const INACTIVE_STOP_INDICATOR_CONTAINER_OPACITY: f32 = 1.0;
    pub const INACTIVE_TRACK_HEIGHT: f32 = 16.0;
    pub const PRESSED_HANDLE_WIDTH: f32 = 2.0;
    pub const STOP_INDICATOR_SIZE: f32 = 4.0;
    pub const STOP_INDICATOR_TRAILING_SPACE: f32 = super::measurement::SPACE50;
    pub const VALUE_INDICATOR_ACTIVE_BOTTOM_SPACE: f32 = super::measurement::SPACE150;
}

pub mod snackbar {
    pub const ACTION_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    pub const ACTION_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    pub const ACTION_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    pub const ACTION_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const ACTION_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::InversePrimary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::InverseSurface;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraSmall;
    pub const FOCUS_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const HOVER_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const PRESSED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::InverseOnSurface;
    pub const SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodyMedium;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CONTAINER_HEIGHT: f32 = 48.0;
    pub const ICON_SIZE: f32 = 24.0;
    pub const LARGE_CONTAINER_HEIGHT: f32 = 68.0;
}

pub mod split_button_large {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    pub const CONTAINER_HEIGHT: f32 = 96.0;
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE600;
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE600;
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 29.0;
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 29.0;
    pub const TRAILING_ICON_SIZE: f32 = 38.0;
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

pub mod split_button_medium {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    pub const CONTAINER_HEIGHT: f32 = 56.0;
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE300;
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE300;
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 15.0;
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 15.0;
    pub const TRAILING_ICON_SIZE: f32 = 26.0;
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

pub mod split_button_small {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE200;
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE150;
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 13.0;
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 13.0;
    pub const TRAILING_ICON_SIZE: f32 = 22.0;
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

pub mod split_button_x_large {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    pub const CONTAINER_HEIGHT: f32 = 136.0;
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_MEDIUM;
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_LARGE_INCREASED;
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE800;
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE800;
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 43.0;
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 43.0;
    pub const TRAILING_ICON_SIZE: f32 = 50.0;
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

pub mod split_button_x_small {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE25;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const INNER_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_EXTRA_SMALL;
    pub const INNER_HOVERED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    pub const INNER_PRESSED_CORNER_CORNER_SIZE: f32 = super::shape::CORNER_VALUE_SMALL;
    pub const LEADING_BUTTON_LEADING_SPACE: f32 = super::measurement::SPACE150;
    pub const LEADING_BUTTON_TRAILING_SPACE: f32 = super::measurement::SPACE125;
    pub const OUTER_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
    pub const TRAILING_BUTTON_LEADING_SPACE: f32 = 13.0;
    pub const TRAILING_BUTTON_TRAILING_SPACE: f32 = 13.0;
    pub const TRAILING_ICON_SIZE: f32 = 22.0;
    pub const TRAILING_INNER_SELECTED_CORNER_CORNER_SIZE_PERCENT: f32 = 50.0;
}

pub mod standard_button_group_small {
    pub const BETWEEN_SPACE: f32 = super::measurement::SPACE150;
    pub const CONTAINER_HEIGHT: f32 = 40.0;
    pub const PRESSED_ITEM_WIDTH_MULTIPLIER_PERCENT: f32 = 15.0;
}

pub mod standard_icon_button {
    pub const COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SELECTED_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const UNSELECTED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVERED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DISABLED_OPACITY: f32 = 0.38;
}

pub mod standard_menu {
    pub const BUTTON_DISABLED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const BUTTON_SELECTED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const DISABLED_BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const ICON_BUTTON_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ITEM_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const ITEM_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_FOCUSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_FOCUSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_HOVERED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_HOVERED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const ITEM_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ITEM_SELECTED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ITEM_SELECTED_DISABLED_CONTAINER_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_FOCUSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_FOCUSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_FOCUSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_FOCUSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_HOVERED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_HOVERED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_HOVERED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_HOVERED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_PRESSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_PRESSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
}

pub mod standard_motion {
    pub const SPRING_DEFAULT_EFFECTS_DAMPING: f32 = 1.0;
    pub const SPRING_DEFAULT_EFFECTS_STIFFNESS: f32 = 1600.0;
    pub const SPRING_DEFAULT_SPATIAL_DAMPING: f32 = 0.9;
    pub const SPRING_DEFAULT_SPATIAL_STIFFNESS: f32 = 700.0;
    pub const SPRING_FAST_EFFECTS_DAMPING: f32 = 1.0;
    pub const SPRING_FAST_EFFECTS_STIFFNESS: f32 = 3800.0;
    pub const SPRING_FAST_SPATIAL_DAMPING: f32 = 0.9;
    pub const SPRING_FAST_SPATIAL_STIFFNESS: f32 = 1400.0;
    pub const SPRING_SLOW_EFFECTS_DAMPING: f32 = 1.0;
    pub const SPRING_SLOW_EFFECTS_STIFFNESS: f32 = 800.0;
    pub const SPRING_SLOW_SPATIAL_DAMPING: f32 = 0.9;
    pub const SPRING_SLOW_SPATIAL_STIFFNESS: f32 = 300.0;
}

pub mod standard_toolbar {
    pub const BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const SELECTED_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SecondaryContainer;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSecondaryContainer;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

pub mod state_layer {
    pub const DISABLED_OPACITY: f32 = 0.38;
    pub const DRAGGED_OPACITY: f32 = 0.16;
    pub const FOCUS_OPACITY: f32 = 0.1;
    pub const HOVER_OPACITY: f32 = 0.08;
    pub const PRESSED_OPACITY: f32 = 0.1;
}

pub mod suggestion_chip {
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DRAGGED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const DRAGGED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ELEVATED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerLow;
    pub const ELEVATED_DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_DISABLED_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FLAT_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FLAT_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OutlineVariant;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUS_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HOVER_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::LabelLarge;
    pub const LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CONTAINER_HEIGHT: f32 = 32.0;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const DRAGGED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL4;
    pub const ELEVATED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ELEVATED_DISABLED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const ELEVATED_DISABLED_CONTAINER_OPACITY: f32 = 0.12;
    pub const ELEVATED_FOCUS_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const ELEVATED_HOVER_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL2;
    pub const ELEVATED_PRESSED_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL1;
    pub const FLAT_CONTAINER_ELEVATION: f32 = super::elevation::LEVEL0;
    pub const FLAT_DISABLED_OUTLINE_OPACITY: f32 = 0.12;
    pub const FLAT_OUTLINE_WIDTH: f32 = 1.0;
    pub const LEADING_ICON_SIZE: f32 = 18.0;
}

pub mod switch {
    pub const DISABLED_SELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::Surface;
    pub const DISABLED_SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_SELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_UNSELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const DISABLED_UNSELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const DISABLED_UNSELECTED_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const HANDLE_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const SELECTED_FOCUS_HANDLE_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const SELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_FOCUS_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const SELECTED_HOVER_HANDLE_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const SELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_HOVER_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const SELECTED_PRESSED_HANDLE_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_PRESSED_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const SELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const STATE_LAYER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const TRACK_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const UNSELECTED_FOCUS_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_FOCUS_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_FOCUS_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_FOCUS_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const UNSELECTED_HANDLE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const UNSELECTED_HOVER_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_HOVER_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_HOVER_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_HOVER_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const UNSELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_PRESSED_HANDLE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const UNSELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_PRESSED_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_PRESSED_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const UNSELECTED_TRACK_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const UNSELECTED_TRACK_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const DISABLED_SELECTED_HANDLE_OPACITY: f32 = 1.0;
    pub const DISABLED_SELECTED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_TRACK_OPACITY: f32 = 0.12;
    pub const DISABLED_UNSELECTED_HANDLE_OPACITY: f32 = 0.38;
    pub const DISABLED_UNSELECTED_ICON_OPACITY: f32 = 0.38;
    pub const HANDLE_HEIGHT: f32 = 24.0;
    pub const HANDLE_WIDTH: f32 = 24.0;
    pub const PRESSED_HANDLE_HEIGHT: f32 = 28.0;
    pub const PRESSED_HANDLE_WIDTH: f32 = 28.0;
    pub const SELECTED_HANDLE_HEIGHT: f32 = 24.0;
    pub const SELECTED_HANDLE_WIDTH: f32 = 24.0;
    pub const SELECTED_ICON_SIZE: f32 = 16.0;
    pub const STATE_LAYER_SIZE: f32 = 40.0;
    pub const TRACK_HEIGHT: f32 = 32.0;
    pub const TRACK_OUTLINE_WIDTH: f32 = 2.0;
    pub const TRACK_WIDTH: f32 = 52.0;
    pub const UNSELECTED_HANDLE_HEIGHT: f32 = 16.0;
    pub const UNSELECTED_HANDLE_WIDTH: f32 = 16.0;
    pub const UNSELECTED_ICON_SIZE: f32 = 16.0;
}

pub mod text_button {
    pub const DISABLED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.1;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}

pub mod time_input {
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const FOCUS_INDICATOR_COLOR: super::ColorKey = super::ColorKey::Secondary;
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    pub const PERIOD_SELECTOR_CONTAINER_HEIGHT: f32 = 72.0;
    pub const PERIOD_SELECTOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const PERIOD_SELECTOR_CONTAINER_WIDTH: f32 = 52.0;
    pub const PERIOD_SELECTOR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    pub const PERIOD_SELECTOR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const PERIOD_SELECTOR_OUTLINE_WIDTH: f32 = 1.0;
    pub const PERIOD_SELECTOR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PERIOD_SELECTOR_UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PERIOD_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PERIOD_SELECTOR_UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const TIME_FIELD_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const TIME_FIELD_CONTAINER_HEIGHT: f32 = 72.0;
    pub const TIME_FIELD_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const TIME_FIELD_CONTAINER_WIDTH: f32 = 96.0;
    pub const TIME_FIELD_FOCUS_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const TIME_FIELD_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const TIME_FIELD_FOCUS_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const TIME_FIELD_FOCUS_OUTLINE_WIDTH: f32 = 2.0;
    pub const TIME_FIELD_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_FIELD_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_FIELD_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::DisplayMedium;
    pub const TIME_FIELD_SEPARATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_FIELD_SEPARATOR_FONT: super::TypeKey = super::TypeKey::DisplayLarge;
    pub const TIME_FIELD_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const TIME_FIELD_SUPPORTING_TEXT_FONT: super::TypeKey = super::TypeKey::BodySmall;
}

pub mod time_picker {
    pub const CLOCK_DIAL_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const CLOCK_DIAL_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::BodyLarge;
    pub const CLOCK_DIAL_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimary;
    pub const CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CLOCK_DIAL_SELECTOR_TRACK_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Primary;
    pub const CLOCK_DIAL_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const CLOCK_DIAL_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHigh;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerExtraLarge;
    pub const HEADLINE_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const HEADLINE_FONT: super::TypeKey = super::TypeKey::LabelMedium;
    pub const PERIOD_SELECTOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const PERIOD_SELECTOR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::TitleMedium;
    pub const PERIOD_SELECTOR_OUTLINE_COLOR: super::ColorKey = super::ColorKey::Outline;
    pub const PERIOD_SELECTOR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const PERIOD_SELECTOR_UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PERIOD_SELECTOR_UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PERIOD_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const PERIOD_SELECTOR_UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurfaceVariant;
    pub const TIME_SELECTOR_CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerSmall;
    pub const TIME_SELECTOR_LABEL_TEXT_FONT: super::TypeKey = super::TypeKey::DisplayLarge;
    pub const TIME_SELECTOR_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const TIME_SELECTOR_SELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const TIME_SELECTOR_SELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const TIME_SELECTOR_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const TIME_SELECTOR_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const TIME_SELECTOR_SEPARATOR_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_SELECTOR_SEPARATOR_FONT: super::TypeKey = super::TypeKey::DisplayLarge;
    pub const TIME_SELECTOR_UNSELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainerHighest;
    pub const TIME_SELECTOR_UNSELECTED_FOCUS_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_SELECTOR_UNSELECTED_HOVER_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_SELECTOR_UNSELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const TIME_SELECTOR_UNSELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const CLOCK_DIAL_CONTAINER_SIZE: f32 = 256.0;
    pub const CLOCK_DIAL_SELECTOR_CENTER_CONTAINER_SIZE: f32 = 8.0;
    pub const CLOCK_DIAL_SELECTOR_HANDLE_CONTAINER_SIZE: f32 = 48.0;
    pub const CLOCK_DIAL_SELECTOR_TRACK_CONTAINER_WIDTH: f32 = 2.0;
    pub const CONTAINER_ELEVATION: f32 = super::elevation::LEVEL3;
    pub const PERIOD_SELECTOR_HORIZONTAL_CONTAINER_HEIGHT: f32 = 38.0;
    pub const PERIOD_SELECTOR_HORIZONTAL_CONTAINER_WIDTH: f32 = 216.0;
    pub const PERIOD_SELECTOR_OUTLINE_WIDTH: f32 = 1.0;
    pub const PERIOD_SELECTOR_VERTICAL_CONTAINER_HEIGHT: f32 = 80.0;
    pub const PERIOD_SELECTOR_VERTICAL_CONTAINER_WIDTH: f32 = 52.0;
    pub const TIME_SELECTOR24_H_VERTICAL_CONTAINER_WIDTH: f32 = 114.0;
    pub const TIME_SELECTOR_CONTAINER_HEIGHT: f32 = 80.0;
    pub const TIME_SELECTOR_CONTAINER_WIDTH: f32 = 96.0;
}

pub mod type_scale {
    pub const BODY_LARGE_FONT: &str = super::typeface::PLAIN;
    pub const BODY_LARGE_LINE_HEIGHT: f32 = 24.0;
    pub const BODY_LARGE_SIZE: f32 = 16.0;
    pub const BODY_LARGE_TRACKING: f32 = 0.5;
    pub const BODY_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const BODY_MEDIUM_FONT: &str = super::typeface::PLAIN;
    pub const BODY_MEDIUM_LINE_HEIGHT: f32 = 20.0;
    pub const BODY_MEDIUM_SIZE: f32 = 14.0;
    pub const BODY_MEDIUM_TRACKING: f32 = 0.25;
    pub const BODY_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const BODY_SMALL_FONT: &str = super::typeface::PLAIN;
    pub const BODY_SMALL_LINE_HEIGHT: f32 = 16.0;
    pub const BODY_SMALL_SIZE: f32 = 12.0;
    pub const BODY_SMALL_TRACKING: f32 = 0.4;
    pub const BODY_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const DISPLAY_LARGE_FONT: &str = super::typeface::BRAND;
    pub const DISPLAY_LARGE_LINE_HEIGHT: f32 = 64.0;
    pub const DISPLAY_LARGE_SIZE: f32 = 57.0;
    pub const DISPLAY_LARGE_TRACKING: f32 = -0.25;
    pub const DISPLAY_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const DISPLAY_MEDIUM_FONT: &str = super::typeface::BRAND;
    pub const DISPLAY_MEDIUM_LINE_HEIGHT: f32 = 52.0;
    pub const DISPLAY_MEDIUM_SIZE: f32 = 45.0;
    pub const DISPLAY_MEDIUM_TRACKING: f32 = 0.0;
    pub const DISPLAY_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const DISPLAY_SMALL_FONT: &str = super::typeface::BRAND;
    pub const DISPLAY_SMALL_LINE_HEIGHT: f32 = 44.0;
    pub const DISPLAY_SMALL_SIZE: f32 = 36.0;
    pub const DISPLAY_SMALL_TRACKING: f32 = 0.0;
    pub const DISPLAY_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const HEADLINE_LARGE_FONT: &str = super::typeface::BRAND;
    pub const HEADLINE_LARGE_LINE_HEIGHT: f32 = 40.0;
    pub const HEADLINE_LARGE_SIZE: f32 = 32.0;
    pub const HEADLINE_LARGE_TRACKING: f32 = 0.0;
    pub const HEADLINE_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const HEADLINE_MEDIUM_FONT: &str = super::typeface::BRAND;
    pub const HEADLINE_MEDIUM_LINE_HEIGHT: f32 = 36.0;
    pub const HEADLINE_MEDIUM_SIZE: f32 = 28.0;
    pub const HEADLINE_MEDIUM_TRACKING: f32 = 0.0;
    pub const HEADLINE_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const HEADLINE_SMALL_FONT: &str = super::typeface::BRAND;
    pub const HEADLINE_SMALL_LINE_HEIGHT: f32 = 32.0;
    pub const HEADLINE_SMALL_SIZE: f32 = 24.0;
    pub const HEADLINE_SMALL_TRACKING: f32 = 0.0;
    pub const HEADLINE_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const LABEL_LARGE_FONT: &str = super::typeface::PLAIN;
    pub const LABEL_LARGE_LINE_HEIGHT: f32 = 20.0;
    pub const LABEL_LARGE_SIZE: f32 = 14.0;
    pub const LABEL_LARGE_TRACKING: f32 = 0.1;
    pub const LABEL_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const LABEL_MEDIUM_FONT: &str = super::typeface::PLAIN;
    pub const LABEL_MEDIUM_LINE_HEIGHT: f32 = 16.0;
    pub const LABEL_MEDIUM_SIZE: f32 = 12.0;
    pub const LABEL_MEDIUM_TRACKING: f32 = 0.5;
    pub const LABEL_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const LABEL_SMALL_FONT: &str = super::typeface::PLAIN;
    pub const LABEL_SMALL_LINE_HEIGHT: f32 = 16.0;
    pub const LABEL_SMALL_SIZE: f32 = 11.0;
    pub const LABEL_SMALL_TRACKING: f32 = 0.5;
    pub const LABEL_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const TITLE_LARGE_FONT: &str = super::typeface::BRAND;
    pub const TITLE_LARGE_LINE_HEIGHT: f32 = 28.0;
    pub const TITLE_LARGE_SIZE: f32 = 22.0;
    pub const TITLE_LARGE_TRACKING: f32 = 0.0;
    pub const TITLE_LARGE_WEIGHT: f32 = super::typeface::WEIGHT_REGULAR;
    pub const TITLE_MEDIUM_FONT: &str = super::typeface::PLAIN;
    pub const TITLE_MEDIUM_LINE_HEIGHT: f32 = 24.0;
    pub const TITLE_MEDIUM_SIZE: f32 = 16.0;
    pub const TITLE_MEDIUM_TRACKING: f32 = 0.15;
    pub const TITLE_MEDIUM_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const TITLE_SMALL_FONT: &str = super::typeface::PLAIN;
    pub const TITLE_SMALL_LINE_HEIGHT: f32 = 20.0;
    pub const TITLE_SMALL_SIZE: f32 = 14.0;
    pub const TITLE_SMALL_TRACKING: f32 = 0.1;
    pub const TITLE_SMALL_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const BODY_LARGE_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const BODY_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 24.0;
    pub const BODY_LARGE_EMPHASIZED_SIZE: f32 = 16.0;
    pub const BODY_LARGE_EMPHASIZED_TRACKING: f32 = 0.5;
    pub const BODY_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const BODY_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const BODY_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 20.0;
    pub const BODY_MEDIUM_EMPHASIZED_SIZE: f32 = 14.0;
    pub const BODY_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.25;
    pub const BODY_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const BODY_SMALL_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const BODY_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 16.0;
    pub const BODY_SMALL_EMPHASIZED_SIZE: f32 = 12.0;
    pub const BODY_SMALL_EMPHASIZED_TRACKING: f32 = 0.4;
    pub const BODY_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const DISPLAY_LARGE_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const DISPLAY_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 64.0;
    pub const DISPLAY_LARGE_EMPHASIZED_SIZE: f32 = 57.0;
    pub const DISPLAY_LARGE_EMPHASIZED_TRACKING: f32 = -0.25;
    pub const DISPLAY_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const DISPLAY_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const DISPLAY_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 52.0;
    pub const DISPLAY_MEDIUM_EMPHASIZED_SIZE: f32 = 45.0;
    pub const DISPLAY_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.0;
    pub const DISPLAY_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const DISPLAY_SMALL_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const DISPLAY_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 44.0;
    pub const DISPLAY_SMALL_EMPHASIZED_SIZE: f32 = 36.0;
    pub const DISPLAY_SMALL_EMPHASIZED_TRACKING: f32 = 0.0;
    pub const DISPLAY_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const HEADLINE_LARGE_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const HEADLINE_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 40.0;
    pub const HEADLINE_LARGE_EMPHASIZED_SIZE: f32 = 32.0;
    pub const HEADLINE_LARGE_EMPHASIZED_TRACKING: f32 = 0.0;
    pub const HEADLINE_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const HEADLINE_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const HEADLINE_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 36.0;
    pub const HEADLINE_MEDIUM_EMPHASIZED_SIZE: f32 = 28.0;
    pub const HEADLINE_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.0;
    pub const HEADLINE_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const HEADLINE_SMALL_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const HEADLINE_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 32.0;
    pub const HEADLINE_SMALL_EMPHASIZED_SIZE: f32 = 24.0;
    pub const HEADLINE_SMALL_EMPHASIZED_TRACKING: f32 = 0.0;
    pub const HEADLINE_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const LABEL_LARGE_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const LABEL_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 20.0;
    pub const LABEL_LARGE_EMPHASIZED_SIZE: f32 = 14.0;
    pub const LABEL_LARGE_EMPHASIZED_TRACKING: f32 = 0.1;
    pub const LABEL_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    pub const LABEL_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const LABEL_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 16.0;
    pub const LABEL_MEDIUM_EMPHASIZED_SIZE: f32 = 12.0;
    pub const LABEL_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.5;
    pub const LABEL_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    pub const LABEL_SMALL_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const LABEL_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 16.0;
    pub const LABEL_SMALL_EMPHASIZED_SIZE: f32 = 11.0;
    pub const LABEL_SMALL_EMPHASIZED_TRACKING: f32 = 0.5;
    pub const LABEL_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    pub const TITLE_LARGE_EMPHASIZED_FONT: &str = super::typeface::BRAND;
    pub const TITLE_LARGE_EMPHASIZED_LINE_HEIGHT: f32 = 28.0;
    pub const TITLE_LARGE_EMPHASIZED_SIZE: f32 = 22.0;
    pub const TITLE_LARGE_EMPHASIZED_TRACKING: f32 = 0.0;
    pub const TITLE_LARGE_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_MEDIUM;
    pub const TITLE_MEDIUM_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const TITLE_MEDIUM_EMPHASIZED_LINE_HEIGHT: f32 = 24.0;
    pub const TITLE_MEDIUM_EMPHASIZED_SIZE: f32 = 16.0;
    pub const TITLE_MEDIUM_EMPHASIZED_TRACKING: f32 = 0.15;
    pub const TITLE_MEDIUM_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
    pub const TITLE_SMALL_EMPHASIZED_FONT: &str = super::typeface::PLAIN;
    pub const TITLE_SMALL_EMPHASIZED_LINE_HEIGHT: f32 = 20.0;
    pub const TITLE_SMALL_EMPHASIZED_SIZE: f32 = 14.0;
    pub const TITLE_SMALL_EMPHASIZED_TRACKING: f32 = 0.1;
    pub const TITLE_SMALL_EMPHASIZED_WEIGHT: f32 = super::typeface::WEIGHT_BOLD;
}

pub mod typeface {
    pub const BRAND: &str = "sans-serif";
    pub const PLAIN: &str = "sans-serif";
    pub const VARIABLE_BRAND: &str = "Roboto Flex";
    pub const VARIABLE_PLAIN: &str = "Roboto Flex";
    pub const WEIGHT_BOLD: f32 = 700.0;
    pub const WEIGHT_MEDIUM: f32 = 500.0;
    pub const WEIGHT_REGULAR: f32 = 400.0;
    pub const WEIGHT_SEMIBOLD: f32 = 600.0;
}

pub mod vibrant_menu {
    pub const BUTTON_DISABLED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const BUTTON_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const BUTTON_SELECTED_DISABLED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const BUTTON_SELECTED_ICON_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ICON_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ICON_BUTTON_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_COLOR: super::ColorKey = super::ColorKey::TertiaryContainer;
    pub const ITEM_DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_FOCUSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_FOCUSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_FOCUSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_FOCUSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_HOVERED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_HOVERED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_HOVERED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_HOVERED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_PRESSED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_PRESSED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_PRESSED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_PRESSED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_SELECTED_CONTAINER_COLOR: super::ColorKey = super::ColorKey::Tertiary;
    pub const ITEM_SELECTED_DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_LEADING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_TRAILING_ICON_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_DISABLED_TRAILING_SUPPORTING_TEXT_OPACITY: f32 = 0.38;
    pub const ITEM_SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_LEADING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SELECTED_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiary;
    pub const ITEM_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_TRAILING_ICON_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
    pub const ITEM_TRAILING_SUPPORTING_TEXT_COLOR: super::ColorKey = super::ColorKey::OnTertiaryContainer;
}

pub mod vibrant_toolbar {
    pub const BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const CONTAINER_COLOR: super::ColorKey = super::ColorKey::PrimaryContainer;
    pub const CONTAINER_SHAPE: super::ShapeKey = super::ShapeKey::CornerFull;
    pub const DISABLED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnPrimaryContainer;
    pub const SELECTED_BUTTON_CONTAINER_COLOR: super::ColorKey = super::ColorKey::SurfaceContainer;
    pub const SELECTED_FOCUSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_FOCUSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_HOVERED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_HOVERED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_PRESSED_ICON_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const SELECTED_PRESSED_LABEL_TEXT_COLOR: super::ColorKey = super::ColorKey::OnSurface;
    pub const DISABLED_ICON_OPACITY: f32 = 0.38;
    pub const DISABLED_LABEL_TEXT_OPACITY: f32 = 0.38;
}
