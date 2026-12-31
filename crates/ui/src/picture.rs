use std::rc::Rc;

use material3_render::{Brush, Color, Image, Rect, Size};

use crate::canvas::Canvas;
use crate::layout::{Align, Constraints, MeasureCx};
use crate::modifier::Modifier;
use crate::semantics::{Role, Semantics};
use crate::state::Val;
use crate::ui::Ui;

/// How an image is scaled to the space of a [`Picture`].
#[doc(alias = "ContentScale")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    /// As large as possible while the whole image is visible.
    #[default]
    Contain,
    /// As small as possible while the whole space is covered. The rest of the image is cut off.
    Cover,
    /// Exactly as large as the space, which can distort the image.
    Stretch,
    /// Like [`Contain`](Self::Contain), but never larger than the image itself.
    Inside,
}

impl Fit {
    fn size(self, image: Size, space: Size) -> Size {
        let (across, down) = (space.width / image.width, space.height / image.height);
        let factor = match self {
            Self::Contain => across.min(down),
            Self::Cover => across.max(down),
            Self::Stretch => return space,
            Self::Inside => across.min(down).min(1.0),
        };
        Size::new(image.width * factor, image.height * factor)
    }
}

/// An image in the interface.
///
/// Without a size from a modifier, one pixel of the image takes one dp.
///
/// # Examples
///
/// ```
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>, portrait: Image) {
/// let round = Modifier::new().square(56.0).clip(Shape::PILL);
/// Picture::new(portrait).label("Grace Hopper").fit(Fit::Cover).modifier(round).show(ui);
/// # }
/// ```
#[doc(alias = "Image")]
#[must_use = "call `show` to add the picture"]
pub struct Picture {
    image: Image,
    modifier: Modifier,
    label: Option<Rc<str>>,
    fit: Fit,
    align: Align,
    alpha: Val<f32>,
    tint: Option<Val<Color>>,
}

impl Picture {
    /// Creates a picture that shows the whole image in the middle of its space.
    pub fn new(image: Image) -> Self {
        Self {
            image,
            modifier: Modifier::new(),
            label: None,
            fit: Fit::default(),
            align: Align::CENTER,
            alpha: Val::from(1.0),
            tint: None,
        }
    }

    /// Adds a modifier, for example for the size or the position. Several calls add up.
    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    /// Sets the name that screen readers announce. Without one, they skip the picture.
    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets how the image is scaled. The default is [`Fit::Contain`].
    pub fn fit(mut self, fit: Fit) -> Self {
        self.fit = fit;
        self
    }

    /// Sets where the image is in its space. The default is [`Align::CENTER`].
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets the opacity, in `0.0..=1.0`. The default is `1.0`.
    pub fn alpha(mut self, alpha: impl Into<Val<f32>>) -> Self {
        self.alpha = alpha.into();
        self
    }

    /// Draws the image in one color. Only its transparency is kept.
    #[doc(alias = "ColorFilter")]
    pub fn tint(mut self, color: impl Into<Val<Color>>) -> Self {
        self.tint = Some(color.into());
        self
    }

    /// Adds the picture to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let Self { image, mut modifier, label, fit, align, alpha, tint } = self;
        if let Some(label) = label {
            modifier = modifier.semantics(Semantics::role(Role::Image).label(label));
        }
        let size = image.size();
        let draw = move |c: &mut Canvas<'_>| {
            let scaled = fit.size(size, c.size());
            let at = align.offset(scaled, c.size(), c.is_rtl());
            let target = Rect::new(at.x, at.y, at.x + scaled.width, at.y + scaled.height);
            let (image, source, alpha) = (image.clone(), size.to_rect(), alpha.get());
            let tint = tint.as_ref().map(Val::get);
            let brush = Brush::Image { image, source, target, alpha, tint };
            let visible = target.intersect(&c.rect());
            c.fill_rect(visible, &brush);
        };
        let measure = move |_: &mut MeasureCx<'_>, c: Constraints| {
            c.constrain(fit.size(size, c.constrain(size)))
        };
        ui.layout(modifier.draw_behind(draw), measure, |_| {});
    }
}
