use material3_ui::Size;

#[doc(alias = "WindowWidthSizeClass")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WidthClass {
    Compact,
    Medium,
    Expanded,
    Large,
    ExtraLarge,
}

impl WidthClass {
    pub fn of(width: f32) -> Self {
        match width {
            1600.0.. => Self::ExtraLarge,
            1200.0.. => Self::Large,
            840.0.. => Self::Expanded,
            600.0.. => Self::Medium,
            _ => Self::Compact,
        }
    }
}

#[doc(alias = "WindowHeightSizeClass")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HeightClass {
    Compact,
    Medium,
    Expanded,
}

impl HeightClass {
    pub fn of(height: f32) -> Self {
        match height {
            900.0.. => Self::Expanded,
            480.0.. => Self::Medium,
            _ => Self::Compact,
        }
    }
}

#[doc(alias = "WindowSizeClass")]
#[doc(alias = "WindowAdaptiveInfo")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowClass {
    pub width: WidthClass,
    pub height: HeightClass,
}

impl WindowClass {
    pub fn of(size: Size) -> Self {
        Self { width: WidthClass::of(size.width), height: HeightClass::of(size.height) }
    }
}
