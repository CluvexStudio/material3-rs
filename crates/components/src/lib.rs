mod button;
mod color;
mod divider;
mod icon;
mod icon_button;
mod ripple;
mod setters;
mod surface;
mod text;
mod theme;
mod typography;

pub use button::{Button, ButtonColors, ButtonShapes, ButtonSize, ButtonStyle};
pub use color::ColorScheme;
pub use divider::Divider;
pub use icon::{Icon, draw_icon};
pub use icon_button::{IconButton, IconButtonStyle, IconButtonWidth};
pub use ripple::{Feedback, FocusRing, RingLine, Ripple};
pub use surface::{Elevation, Surface};
pub use text::{Style, Text};
pub use theme::{Material, MotionScheme, Shapes, Theme};
pub use typography::Typography;

pub use material3_color as dynamic_color;
pub use material3_icons as icons;
pub use material3_icons::IconData;
pub use material3_locale::{self as locale, Label, Locale};
pub use material3_shapes::{MaterialShape, RoundedPolygon};
pub use material3_tokens::{self as tokens, ColorKey, MotionKey, ShapeKey, TypeKey};
