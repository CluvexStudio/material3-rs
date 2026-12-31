use material3_ui::{Hinge, Size};

/// The width of a window in steps at which layouts usually change.
#[doc(alias = "WindowWidthSizeClass")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WidthClass {
    /// Less than 600 dp, such as most phones.
    Compact,
    /// From 600 dp.
    Medium,
    /// From 840 dp.
    Expanded,
    /// From 1200 dp.
    Large,
    /// From 1600 dp.
    ExtraLarge,
}

impl WidthClass {
    /// Returns the class of a width in dp.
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

/// The height of a window in steps at which layouts usually change.
#[doc(alias = "WindowHeightSizeClass")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HeightClass {
    /// Less than 480 dp, such as most phones in landscape orientation.
    Compact,
    /// From 480 dp.
    Medium,
    /// From 900 dp.
    Expanded,
}

impl HeightClass {
    /// Returns the class of a height in dp.
    pub fn of(height: f32) -> Self {
        match height {
            900.0.. => Self::Expanded,
            480.0.. => Self::Medium,
            _ => Self::Compact,
        }
    }
}

/// The size of a window in steps, for layouts that adapt to it.
///
/// [`Material::window_class`](crate::Material::window_class) returns the one of the current window.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// let window = WindowClass::of(Size::new(1280.0, 800.0));
/// assert_eq!(window.width, WidthClass::Large);
/// assert_eq!(window.height, HeightClass::Medium);
/// ```
#[doc(alias = "WindowSizeClass")]
#[doc(alias = "WindowAdaptiveInfo")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowClass {
    /// The class of the width.
    pub width: WidthClass,
    /// The class of the height.
    pub height: HeightClass,
    /// Whether the device is half folded along a horizontal line, so that it can stand on a table.
    #[doc(alias = "isTabletop")]
    pub is_tabletop: bool,
}

impl WindowClass {
    /// Returns the class of a window size in dp.
    pub fn of(size: Size) -> Self {
        let (width, height) = (WidthClass::of(size.width), HeightClass::of(size.height));
        Self { width, height, is_tabletop: false }
    }

    /// Returns the class of a window size in dp on a device with `hinges`.
    #[doc(alias = "calculatePosture")]
    pub fn with_hinges(size: Size, hinges: &[Hinge]) -> Self {
        let is_tabletop = hinges.iter().any(|hinge| !hinge.is_vertical() && !hinge.is_flat);
        Self { is_tabletop, ..Self::of(size) }
    }
}
