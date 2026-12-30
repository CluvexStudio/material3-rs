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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shapes {
    pub extra_small: Corners,
    pub small: Corners,
    pub medium: Corners,
    pub large: Corners,
    pub large_increased: Corners,
    pub extra_large: Corners,
    pub extra_large_increased: Corners,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionScheme {
    pub default_spatial: Motion,
    pub fast_spatial: Motion,
    pub slow_spatial: Motion,
    pub default_effects: Motion,
    pub fast_effects: Motion,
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
    pub const fn standard() -> Self {
        motion_scheme!(standard_motion)
    }

    pub const fn expressive() -> Self {
        motion_scheme!(expressive_motion)
    }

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

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub colors: Rc<ColorScheme>,
    pub typography: Rc<Typography>,
    pub shapes: Rc<Shapes>,
    pub motion: MotionScheme,
    pub feedback: Feedback,
    pub precise_pointer: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl Theme {
    pub fn light() -> Self {
        Self::new(ColorScheme::expressive_light())
    }

    pub fn dark() -> Self {
        Self::new(ColorScheme::dark())
    }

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

    pub fn colors(mut self, colors: ColorScheme) -> Self {
        self.colors = Rc::new(colors);
        self
    }

    pub fn typography(mut self, typography: Typography) -> Self {
        self.typography = Rc::new(typography);
        self
    }

    pub fn shapes(mut self, shapes: Shapes) -> Self {
        self.shapes = Rc::new(shapes);
        self
    }

    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.motion = motion;
        self
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = feedback;
        self
    }

    pub fn focus_ring(mut self, ring: FocusRing) -> Self {
        self.feedback.ring = Some(ring);
        self
    }

    #[doc(alias = "isPrecisionPointerComponentSizingEnabled")]
    pub fn precise_pointer(mut self, precise_pointer: bool) -> Self {
        self.precise_pointer = precise_pointer;
        self
    }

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

pub trait Material {
    fn theme(&self) -> Rc<Theme>;

    fn colors(&self) -> Rc<ColorScheme>;

    fn typography(&self) -> Rc<Typography>;

    fn content_color(&self) -> Val<Color>;

    fn text_style(&self) -> TextStyle;

    fn icon_size(&self) -> f32;

    #[track_caller]
    fn with_content<R>(
        &mut self,
        color: impl Into<Val<Color>>,
        style: TextStyle,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R;

    #[track_caller]
    fn with_color<R>(
        &mut self,
        color: impl Into<Val<Color>>,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R;

    #[track_caller]
    #[doc(alias = "ProvideTextStyle")]
    fn with_style<R>(&mut self, style: TextStyle, content: impl FnOnce(&mut Ui<'_>) -> R) -> R;

    fn locale(&self) -> &'static Locale;

    #[track_caller]
    fn with_locale<R>(
        &mut self,
        locale: &'static Locale,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> R;

    fn label(&self, label: Label) -> &'static str;

    #[doc(alias = "currentWindowAdaptiveInfo")]
    #[doc(alias = "calculateWindowSizeClass")]
    #[track_caller]
    fn window_class(&mut self) -> WindowClass;

    #[track_caller]
    fn text(&mut self, text: impl Into<Rc<str>>);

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
