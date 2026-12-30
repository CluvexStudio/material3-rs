use material3_ui::{Hinge, Size};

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
    #[doc(alias = "isTabletop")]
    pub is_tabletop: bool,
}

impl WindowClass {
    pub fn of(size: Size) -> Self {
        let (width, height) = (WidthClass::of(size.width), HeightClass::of(size.height));
        Self { width, height, is_tabletop: false }
    }

    #[doc(alias = "calculatePosture")]
    pub fn with_hinges(size: Size, hinges: &[Hinge]) -> Self {
        let is_tabletop = hinges.iter().any(|hinge| !hinge.is_vertical() && !hinge.is_flat);
        Self { is_tabletop, ..Self::of(size) }
    }
}
