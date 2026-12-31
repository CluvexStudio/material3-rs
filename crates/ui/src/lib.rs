#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod anchored;
mod back;
mod canvas;
mod containers;
mod fonts;
mod hinge;
mod input;
mod layout;
mod lazy;
mod modifier;
mod motion;
mod paint;
mod picture;
mod popup;
mod preferences;
mod root;
mod scroll;
mod semantics;
mod shown_text;
mod state;
mod tasks;
/// Tests of interfaces without a window.
pub mod testing;
mod text;
mod text_input;
mod text_tools;
mod tree;
mod ui;
mod words;

pub use anchored::Anchored;
pub use back::{BackEvent, BackGesture};
pub use canvas::{Canvas, Drawing};
pub use containers::{Column, Flow, Row, Stack};
pub use fonts::{FindFont, FontWish, SystemFont};
pub use hinge::Hinge;
pub use input::{
    Click, CursorIcon, Drag, DragEvent, Event, FocusMove, ImeEvent, Interaction, Key, KeyEvent,
    Modifiers, PointerButton, PointerEvent, PointerKind, PointerType, Press, clear_focus,
    move_focus,
};
pub use layout::{Align, Arrange, Axis, Constraints, Cross, Intrinsic, Measure, MeasureCx};
pub use lazy::{Cells, LazyList, LazyState, VisibleItem};
pub use modifier::{Insets, Layer, Modifier, Shape};
pub use motion::{Anim, Animate, Corners, Easing, Lanes, Motion, Sample, momentum};
pub use picture::{Fit, Picture};
pub use popup::{Placement, Popup};
pub use preferences::Preferences;
pub use root::Root;
pub use scroll::{NestedScroll, ScrollSource, ScrollState, Scrollable, Scroller, resting_place};
pub use semantics::{Element, RangeInfo, Role, Semantics, SetValue, Toggle};
pub use shown_text::ShownText;
pub use state::{State, Val, untracked};
pub use tasks::{Sender, Sleep, sleep};
pub use text::{
    AutoSize, Family, Fonts, Overflow, SpanStyle, TextAlign, TextLayout, TextLine, TextPart,
    TextSpec, TextStyle,
};
pub use text_input::{
    Clipboard, Edit, Editing, EnterKey, Keyboard, TextContent, TextInput, TextState, copy_text,
    paste_text, set_clipboard,
};
pub use text_tools::{TextActions, TextMenu};
pub use ui::Ui;
pub use words::FindWords;

pub use material3_render::{
    Affine, Brush, Cap, Color, Image, Join, Path, PathBuilder, PathMeasure, Point, Radii, Rect,
    Scene, Size, Stops, Stroke,
};
