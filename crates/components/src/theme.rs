use std::rc::Rc;

use material3_locale::{EN, Label, Locale};
use material3_tokens::{
    ColorKey, MotionKey, ShapeKey, TypeKey, expressive_motion, standard_motion,
};
use material3_ui::{Color, Corners, Motion, TextMenu, TextStyle, Ui, Val};

use crate::color::ColorScheme;
use crate::icon::{Icon, ToIcon};
use crate::ripple::{Feedback, FocusRing};
use crate::text::Text;
use crate::text_menu::text_menu;
use crate::typography::Typography;
use crate::window_class::WindowClass;

/// The corner sizes of the theme, from slightly rounded to very round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shapes {
    /// The corners of the smallest elements, such as text fields and menus. The default is 4 dp.
    pub extra_small: Corners,
    /// The corners of small elements, such as chips. The default is 8 dp.
    pub small: Corners,
    /// The corners of elements of medium size, such as cards. The default is 12 dp.
    pub medium: Corners,
    /// The corners of large elements, such as floating action buttons. The default is 16 dp.
    pub large: Corners,
    /// Corners that are slightly rounder than [`large`](Self::large). The default is 20 dp.
    pub large_increased: Corners,
    /// The corners of very large elements, such as dialogs and sheets. The default is 28 dp.
    pub extra_large: Corners,
    /// Corners that are slightly rounder than [`extra_large`](Self::extra_large). The default is 32
    /// dp.
    pub extra_large_increased: Corners,
    /// The largest corners that are not a full circle. The default is 48 dp.
    pub extra_extra_large: Corners,
}

impl Default for Shapes {
    fn default() -> Self {
        use material3_tokens::shape as t;
        Self {
            extra_small: Corners::new(t::CORNER_EXTRA_SMALL),
            small: Corners::new(t::CORNER_SMALL),
            medium: Corners::new(t::CORNER_MEDIUM),
            large: Corners::new(t::CORNER_LARGE),
            large_increased: Corners::new(t::CORNER_LARGE_INCREASED),
            extra_large: Corners::new(t::CORNER_EXTRA_LARGE),
            extra_large_increased: Corners::new(t::CORNER_EXTRA_LARGE_INCREASED),
            extra_extra_large: Corners::new(t::CORNER_EXTRA_EXTRA_LARGE),
        }
    }
}

impl Shapes {
    /// Returns the corners for a shape token.
    ///
    /// Tokens for one side, such as `CornerLargeTop`, keep the corners of that side and make the
    /// others square.
    pub fn get(&self, key: ShapeKey) -> Corners {
        let only = |corners: Corners, keep: [bool; 4]| Corners {
            dp: std::array::from_fn(|i| if keep[i] { corners.dp[i] } else { 0.0 }),
            full: std::array::from_fn(|i| if keep[i] { corners.full[i] } else { 0.0 }),
        };
        let top = [true, true, false, false];
        match key {
            ShapeKey::CornerNone => Corners::NONE,
            ShapeKey::CornerExtraSmall => self.extra_small,
            ShapeKey::CornerExtraSmallTop => only(self.extra_small, top),
            ShapeKey::CornerSmall => self.small,
            ShapeKey::CornerMedium => self.medium,
            ShapeKey::CornerLarge => self.large,
            ShapeKey::CornerLargeStart => only(self.large, [true, false, false, true]),
            ShapeKey::CornerLargeEnd => only(self.large, [false, true, true, false]),
            ShapeKey::CornerLargeTop => only(self.large, top),
            ShapeKey::CornerLargeIncreased => self.large_increased,
            ShapeKey::CornerExtraLarge => self.extra_large,
            ShapeKey::CornerExtraLargeTop => only(self.extra_large, top),
            ShapeKey::CornerExtraLargeIncreased => self.extra_large_increased,
            ShapeKey::CornerExtraExtraLarge => self.extra_extra_large,
            ShapeKey::CornerFull => Corners::FULL,
        }
    }
}

/// The springs that animate the components.
///
/// Spatial springs move, resize and reshape elements and can overshoot. Effects springs change
/// colors and opacity and never overshoot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionScheme {
    /// The spring for movements of elements that cover a part of the screen.
    pub default_spatial: Motion,
    /// The spring for movements of small elements, such as buttons and switches.
    pub fast_spatial: Motion,
    /// The spring for movements of elements that fill the screen.
    pub slow_spatial: Motion,
    /// The spring for colors and opacity of elements that cover a part of the screen.
    pub default_effects: Motion,
    /// The spring for colors and opacity of small elements.
    pub fast_effects: Motion,
    /// The spring for colors and opacity of elements that fill the screen.
    pub slow_effects: Motion,
}

macro_rules! motion_scheme {
    ($t:ident) => {
        Self {
            default_spatial: Motion::spring(
                $t::SPRING_DEFAULT_SPATIAL_DAMPING,
                $t::SPRING_DEFAULT_SPATIAL_STIFFNESS,
            ),
            fast_spatial: Motion::spring(
                $t::SPRING_FAST_SPATIAL_DAMPING,
                $t::SPRING_FAST_SPATIAL_STIFFNESS,
            ),
            slow_spatial: Motion::spring(
                $t::SPRING_SLOW_SPATIAL_DAMPING,
                $t::SPRING_SLOW_SPATIAL_STIFFNESS,
            ),
            default_effects: Motion::spring(
                $t::SPRING_DEFAULT_EFFECTS_DAMPING,
                $t::SPRING_DEFAULT_EFFECTS_STIFFNESS,
            ),
            fast_effects: Motion::spring(
                $t::SPRING_FAST_EFFECTS_DAMPING,
                $t::SPRING_FAST_EFFECTS_STIFFNESS,
            ),
            slow_effects: Motion::spring(
                $t::SPRING_SLOW_EFFECTS_DAMPING,
                $t::SPRING_SLOW_EFFECTS_STIFFNESS,
            ),
        }
    };
}

impl MotionScheme {
    /// Returns the scheme for calm interfaces, with little overshoot.
    pub const fn standard() -> Self {
        motion_scheme!(standard_motion)
    }

    /// Returns the scheme of Material 3 Expressive, with visible overshoot. [`Theme`] uses it by
    /// default.
    pub const fn expressive() -> Self {
        motion_scheme!(expressive_motion)
    }

    /// Returns the spring for a motion token.
    pub fn get(&self, key: MotionKey) -> Motion {
        match key {
            MotionKey::DefaultSpatial => self.default_spatial,
            MotionKey::FastSpatial => self.fast_spatial,
            MotionKey::SlowSpatial => self.slow_spatial,
            MotionKey::DefaultEffects => self.default_effects,
            MotionKey::FastEffects => self.fast_effects,
            MotionKey::SlowEffects => self.slow_effects,
        }
    }
}

/// The colors, text styles, shapes and motion of an interface.
///
/// Components read the theme from the [`Ui`] they are added to. Without a [`Theme::show`] around
/// them, they use [`Theme::light`].
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let colors = ColorScheme::from_seed(Color::rgb(0x00897e), true);
/// Theme::new(colors).show(ui, |ui| {
///     Button::filled("Save").show(ui);
/// });
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// The colors.
    pub colors: Rc<ColorScheme>,
    /// The text styles.
    pub typography: Rc<Typography>,
    /// The corner sizes.
    pub shapes: Rc<Shapes>,
    /// The springs for animations.
    pub motion: MotionScheme,
    /// How components show that they are hovered, focused, pressed or dragged.
    pub feedback: Feedback,
    /// Whether components use the smaller sizes for a mouse.
    pub precise_pointer: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl Theme {
    /// Creates the light theme with the colors of [`ColorScheme::expressive_light`].
    pub fn light() -> Self {
        Self::new(ColorScheme::expressive_light())
    }

    /// Creates the dark theme with the colors of [`ColorScheme::dark`].
    pub fn dark() -> Self {
        Self::new(ColorScheme::dark())
    }

    /// Creates a theme with the given colors and the default text styles, shapes and motion.
    pub fn new(colors: ColorScheme) -> Self {
        Self {
            colors: Rc::new(colors),
            typography: Rc::default(),
            shapes: Rc::default(),
            motion: MotionScheme::expressive(),
            feedback: Feedback::default(),
            precise_pointer: false,
        }
    }

    /// Sets the colors.
    pub fn colors(mut self, colors: ColorScheme) -> Self {
        self.colors = Rc::new(colors);
        self
    }

    /// Sets the text styles.
    pub fn typography(mut self, typography: Typography) -> Self {
        self.typography = Rc::new(typography);
        self
    }

    /// Sets the corner sizes.
    pub fn shapes(mut self, shapes: Shapes) -> Self {
        self.shapes = Rc::new(shapes);
        self
    }

    /// Sets the springs for animations. The default is [`MotionScheme::expressive`].
    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.motion = motion;
        self
    }

    /// Sets how components show that they are hovered, focused, pressed or dragged.
    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = feedback;
        self
    }

    /// Shows the keyboard focus with a ring instead of a tint.
    pub fn focus_ring(mut self, ring: FocusRing) -> Self {
        self.feedback.ring = Some(ring);
        self
    }

    /// Sets whether components use smaller sizes for a mouse. The default is `false`.
    ///
    /// It affects small buttons, menus, list items and dialogs.
    #[doc(alias = "isPrecisionPointerComponentSizingEnabled")]
    pub fn precise_pointer(mut self, precise_pointer: bool) -> Self {
        self.precise_pointer = precise_pointer;
        self
    }

    /// Adds `content` with this theme, and returns its result.
    ///
    /// Text in it has the style [`body_large`](Typography::body_large) and the color
    /// [`on_surface`](ColorScheme::on_surface) by default. The theme does not paint a background.
    #[track_caller]
    #[doc(alias = "MaterialTheme")]
    #[doc(alias = "MaterialExpressiveTheme")]
    pub fn show<R>(&self, ui: &mut Ui<'_>, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        ui.component(|ui| {
            let ambient = Content {
                color: self.colors.on_surface.into(),
                style: self.typography.body_large.clone(),
                icon_size: ICON_SIZE,
            };
            ui.provide(TextMenu(text_menu), |ui| {
                ui.provide(self.clone(), |ui| ui.provide(ambient, content))
            })
        })
    }

    pub(crate) fn color(&self, key: ColorKey) -> Color {
        self.colors.get(key)
    }

    pub(crate) fn corners(&self, key: ShapeKey) -> Corners {
        self.shapes.get(key)
    }

    pub(crate) fn style(&self, key: TypeKey) -> TextStyle {
        self.typography.get(key).clone()
    }
}

#[derive(PartialEq)]
struct Language(&'static Locale);

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Content {
    pub color: Val<Color>,
    pub style: TextStyle,
    pub icon_size: f32,
}

pub(crate) const ICON_SIZE: f32 = material3_tokens::icon_button_small::ICON_SIZE;

thread_local! {
    static DEFAULT: Rc<Theme> = Rc::new(Theme::default());
}

/// Access to the theme, the language and the surrounding text style from a [`Ui`].
pub trait Material {
    /// Returns the theme that applies here.
    fn theme(&self) -> Rc<Theme>;

    /// Returns the colors of the theme.
    fn colors(&self) -> Rc<ColorScheme>;

    /// Returns the text styles of the theme.
    fn typography(&self) -> Rc<Typography>;

    /// Returns the default color for texts and icons at this place, for example inside a button.
    fn content_color(&self) -> Val<Color>;

    /// Returns the default style for texts at this place.
    fn text_style(&self) -> TextStyle;

    /// Returns the default size for icons at this place, in dp.
    fn icon_size(&self) -> f32;

    /// Adds `content` with another default color and style for texts. The color also applies to
    /// icons.
    #[track_caller]
    fn with_content<R>(
        &mut self,
        color: impl Into<Val<Color>>,
        style: TextStyle,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R;

    /// Adds `content` with another default color for texts and icons.
    #[track_caller]
    fn with_color<R>(
        &mut self,
        color: impl Into<Val<Color>>,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R;

    /// Adds `content` with another default style for texts.
    #[track_caller]
    #[doc(alias = "ProvideTextStyle")]
    fn with_style<R>(&mut self, style: TextStyle, content: impl FnOnce(&mut Ui<'_>) -> R) -> R;

    /// Returns the language that applies here. The default is English.
    fn locale(&self) -> &'static Locale;

    /// Adds `content` in another language, including its writing direction.
    #[track_caller]
    fn with_locale<R>(
        &mut self,
        locale: &'static Locale,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R;

    /// Returns a built-in text of the components in the language that applies here.
    fn label(&self, label: Label) -> &'static str;

    /// Returns the size class of the window. The surrounding component updates when it changes.
    #[doc(alias = "currentWindowAdaptiveInfo")]
    #[doc(alias = "calculateWindowSizeClass")]
    #[track_caller]
    fn window_class(&mut self) -> WindowClass;

    /// Adds a text with the default style and color. [`Text`] offers more options.
    #[track_caller]
    fn text(&mut self, text: impl Into<Rc<str>>);

    /// Adds an icon with the default size and color. `None` adds nothing. [`Icon`] offers more
    /// options.
    #[track_caller]
    fn icon(&mut self, icon: impl ToIcon);
}

impl Material for Ui<'_> {
    fn theme(&self) -> Rc<Theme> {
        self.local().unwrap_or_else(|| DEFAULT.with(Rc::clone))
    }

    fn colors(&self) -> Rc<ColorScheme> {
        self.theme().colors.clone()
    }

    fn typography(&self) -> Rc<Typography> {
        self.theme().typography.clone()
    }

    fn content_color(&self) -> Val<Color> {
        match self.local::<Content>() {
            Some(content) => content.color.clone(),
            None => self.theme().colors.on_surface.into(),
        }
    }

    fn text_style(&self) -> TextStyle {
        match self.local::<Content>() {
            Some(content) => content.style.clone(),
            None => self.theme().typography.body_large.clone(),
        }
    }

    fn icon_size(&self) -> f32 {
        self.local::<Content>().map_or(ICON_SIZE, |content| content.icon_size)
    }

    #[track_caller]
    fn with_content<R>(
        &mut self,
        color: impl Into<Val<Color>>,
        style: TextStyle,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        let icon_size = self.icon_size();
        self.provide(Content { color: color.into(), style, icon_size }, content)
    }

    #[track_caller]
    fn with_color<R>(
        &mut self,
        color: impl Into<Val<Color>>,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        let style = self.text_style();
        self.with_content(color, style, content)
    }

    #[track_caller]
    fn with_style<R>(&mut self, style: TextStyle, content: impl FnOnce(&mut Ui<'_>) -> R) -> R {
        let color = self.content_color();
        self.with_content(color, style, content)
    }

    fn locale(&self) -> &'static Locale {
        self.local::<Language>().map_or(&EN, |language| language.0)
    }

    #[track_caller]
    fn with_locale<R>(
        &mut self,
        locale: &'static Locale,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R {
        self.direction(locale.rtl, |ui| ui.provide(Language(locale), content))
    }

    fn label(&self, label: Label) -> &'static str {
        self.locale().label(label)
    }

    #[track_caller]
    fn window_class(&mut self) -> WindowClass {
        let (window, hinges) = (self.window(), self.hinges());
        self.derive(move || WindowClass::with_hinges(window.get(), &hinges.get())).get()
    }

    #[track_caller]
    fn text(&mut self, text: impl Into<Rc<str>>) {
        Text::new(text).show(self);
    }

    #[track_caller]
    fn icon(&mut self, icon: impl ToIcon) {
        Icon::new(icon).show(self);
    }
}
