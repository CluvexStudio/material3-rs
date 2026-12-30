use std::rc::Rc;

use material3_render::{Brush, Color, Image, Rect, Size};

use crate::canvas::Canvas;
use crate::layout::{Align, Constraints, MeasureCx};
use crate::modifier::Modifier;
use crate::semantics::{Role, Semantics};
use crate::state::Val;
use crate::ui::Ui;

#[doc(alias = "ContentScale")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    #[default]
    Contain,
    Cover,
    Stretch,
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

    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn fit(mut self, fit: Fit) -> Self {
        self.fit = fit;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn alpha(mut self, alpha: impl Into<Val<f32>>) -> Self {
        self.alpha = alpha.into();
        self
    }

    #[doc(alias = "ColorFilter")]
    pub fn tint(mut self, color: impl Into<Val<Color>>) -> Self {
        self.tint = Some(color.into());
        self
    }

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
