#![doc = include_str!("guide.md")]
#![warn(missing_docs)]

#[cfg(feature = "accessibility")]
mod access;
/// The connection to Android. Use it through [`android_main!`](crate::android_main).
#[cfg(target_os = "android")]
pub mod android;
mod app;
#[cfg(not(target_os = "android"))]
mod desktop;
mod gpu;
mod input;
mod memory;
mod open_url;
mod system_colors;
mod window;
mod worker;

pub use app::{App, Error, ThemeMode};
pub use open_url::open_url;
pub use system_colors::system_colors;

pub use material3_components::*;
#[cfg(feature = "images")]
pub use material3_render::ImageError;
pub use material3_ui::*;

/// Makes a function the entry point of the application on Android. Elsewhere, this does nothing.
///
/// An application for Android is a library of the type `cdylib` that calls this once, such as the
/// one that `cargo material new` creates.
///
/// # Examples
///
/// ```
/// fn main() -> Result<(), material3::Error> {
/// #   Ok(())
/// }
///
/// material3::android_main!(main);
/// ```
#[macro_export]
macro_rules! android_main {
    ($main:path) => {
        #[cfg(target_os = "android")]
        const _: () = {
            #[unsafe(no_mangle)]
            fn android_on_create(state: &$crate::android::OnCreateState<'_>) {
                $crate::android::create(state);
            }

            #[unsafe(no_mangle)]
            fn android_main(app: $crate::android::AndroidApp) {
                $crate::android::start(app, $main);
            }
        };
    };
}

/// What nearly every application needs, for `use material3::prelude::*`.
pub mod prelude {
    pub use crate::app::{App, Error, ThemeMode};
    pub use crate::open_url;
    pub use material3_components::*;
    pub use material3_ui::{
        Align, Arrange, Axis, Click, Color, Column, Constraints, Corners, Cross, Drag, EnterKey,
        Fit, Flow, Image, Insets, Interaction, Key, Keyboard, Layer, LazyList, LazyState,
        MeasureCx, Modifier, Motion, Picture, Point, Rect, Role, Row, ScrollState, Semantics,
        Shape, Size, SpanStyle, Stack, State, TextAlign, TextState, TextStyle, Toggle, Ui, Val,
        sleep,
    };
}
