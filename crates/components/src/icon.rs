use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use material3_icons::{IconData, Pen};
use material3_ui::{
    Affine, Brush, Canvas, Color, Image, Modifier, Path, PathBuilder, Point, Rect, Role, Semantics,
    Size, Ui, Val,
};

use crate::theme::Material;

const MOST_PATHS: usize = 1000;

thread_local! {
    static PATHS: RefCell<HashMap<IconData, Path>> = RefCell::default();
}

struct Tracer<'a>(&'a mut PathBuilder);

impl Pen for Tracer<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(Point::new(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(Point::new(x, y));
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(Point::new(cx, cy), Point::new(x, y));
    }

    fn close(&mut self) {
        self.0.close();
    }
}

fn trace(icon: &IconData) -> Path {
    let mut is_symbol = false;
    let path = Path::build(|path| is_symbol = icon.trace(&mut Tracer(path)));
    if is_symbol {
        return path;
    }
    match Path::from_svg(&icon.path()) {
        Ok(path) => path,
        Err(error) => panic!("invalid path data in an icon: {error}"),
    }
}

fn path(icon: &IconData) -> Path {
    PATHS.with_borrow_mut(|paths| {
        if paths.len() > MOST_PATHS {
            paths.clear();
        }
        paths.entry(*icon).or_insert_with(|| trace(icon)).clone()
    })
}

/// What an [`Icon`] shows.
#[doc(alias = "Painter")]
#[derive(Clone, Debug, PartialEq)]
pub enum IconSource {
    /// A vector icon, drawn in the color of the icon.
    Symbol(IconData),
    /// An image of which only the opacity counts, drawn in the color of the icon.
    Mask(Image),
    /// An image in its own colors. Of the color of the icon, only the opacity applies.
    Picture(Image),
}

impl IconSource {
    fn change(&mut self, f: impl FnOnce(IconData) -> IconData) {
        if let Self::Symbol(icon) = self {
            *icon = f(*icon);
        }
    }

    pub(crate) fn draw(&self, c: &mut Canvas<'_>, color: Color) {
        if color.a <= 0.0 {
            return;
        }
        match self {
            Self::Symbol(icon) => draw_symbol(c, icon, color),
            Self::Mask(image) => draw_image(c, image, 1.0, Some(color)),
            Self::Picture(image) => draw_image(c, image, color.a, None),
        }
    }
}

impl From<IconData> for IconSource {
    fn from(icon: IconData) -> Self {
        Self::Symbol(icon)
    }
}

impl From<Image> for IconSource {
    fn from(image: Image) -> Self {
        Self::Mask(image)
    }
}

/// Anything that can be an icon: an [`IconData`], an [`Image`], an [`IconSource`], or an [`Option`]
/// of them.
///
/// An [`Image`] becomes an [`IconSource::Mask`].
pub trait ToIcon {
    /// Returns the icon, or `None` for no icon.
    fn to_icon(self) -> Option<IconSource>;
}

impl ToIcon for IconSource {
    fn to_icon(self) -> Option<IconSource> {
        Some(self)
    }
}

impl ToIcon for IconData {
    fn to_icon(self) -> Option<IconSource> {
        Some(self.into())
    }
}

impl ToIcon for Image {
    fn to_icon(self) -> Option<IconSource> {
        Some(self.into())
    }
}

impl<T: ToIcon> ToIcon for Option<T> {
    fn to_icon(self) -> Option<IconSource> {
        self.and_then(T::to_icon)
    }
}

/// Draws an icon in the middle of the canvas, as large as fits.
pub fn draw_icon(c: &mut Canvas<'_>, icon: impl ToIcon, color: Color) {
    if let Some(icon) = icon.to_icon() {
        icon.draw(c, color);
    }
}

fn draw_symbol(c: &mut Canvas<'_>, icon: &IconData, color: Color) {
    let [left, top, width, height] = icon.view_box();
    let (size, flip) = (c.size(), icon.is_mirrored() && c.is_rtl());
    let scale = (size.width / width).min(size.height / height);
    let center = c.center();
    let outer = c.current_transform();
    c.transform(
        Affine::translate(center.x, center.y)
            * Affine::scale(if flip { -scale } else { scale }, scale)
            * Affine::translate(-left - width / 2.0, -top - height / 2.0),
    );
    c.fill_path(&path(icon), &Brush::Solid(color));
    c.set_transform(outer);
}

fn draw_image(c: &mut Canvas<'_>, image: &Image, alpha: f32, tint: Option<Color>) {
    let (size, own) = (c.size(), image.size());
    let scale = (size.width / own.width).min(size.height / own.height);
    let fitting = Size::new(own.width * scale, own.height * scale);
    let target = Rect::from_center_size(c.center(), fitting);
    let (image, source) = (image.clone(), own.to_rect());
    c.fill_rect(target, &Brush::Image { image, source, target, alpha, tint });
}

/// An icon.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// Icon::new(icons::FAVORITE.filled())
///     .size(32.0)
///     .tint(ui.colors().primary)
///     .label("Favorite")
///     .show(ui);
/// # }
/// ```
#[derive(Clone)]
#[must_use = "call `show` to add the icon"]
pub struct Icon {
    icon: Option<IconSource>,
    modifier: Modifier,
    size: Option<f32>,
    tint: Option<Val<Color>>,
    fill: Option<Val<f32>>,
    weight: Option<Val<f32>>,
    label: Option<Rc<str>>,
}

impl Icon {
    /// Creates an icon. With `None`, nothing is added.
    pub fn new(icon: impl ToIcon) -> Self {
        Self {
            icon: icon.to_icon(),
            modifier: Modifier::new(),
            size: None,
            tint: None,
            fill: None,
            weight: None,
            label: None,
        }
    }

    /// Adds a modifier, for example for the size or the position. Several calls add up.
    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    /// Sets the width and height in dp. By default they follow from the surrounding component.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the color. By default it follows from the surrounding component.
    pub fn tint(mut self, tint: impl Into<Val<Color>>) -> Self {
        self.tint = Some(tint.into());
        self
    }

    /// Sets how far the icon is filled, from 0.0 to 1.0. It only affects the symbols in
    /// [`icons`](crate::icons).
    pub fn fill(mut self, fill: impl Into<Val<f32>>) -> Self {
        self.fill = Some(fill.into());
        self
    }

    /// Sets the thickness of the lines, from 100.0 to 700.0. It only affects the symbols in
    /// [`icons`](crate::icons).
    pub fn weight(mut self, weight: impl Into<Val<f32>>) -> Self {
        self.weight = Some(weight.into());
        self
    }

    /// Sets the name that screen readers announce. Without it, they skip the icon.
    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Adds the icon to the interface.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let Self { icon, mut modifier, size, tint, fill, weight, label } = self;
        let Some(icon) = icon else { return };
        if let Some(label) = label {
            modifier = modifier.semantics(Semantics::role(Role::Image).label(label));
        }
        let size = size.unwrap_or_else(|| ui.icon_size());
        let tint = tint.unwrap_or_else(|| ui.content_color());
        ui.canvas(modifier.square(size), move |c| {
            let mut icon = icon.clone();
            if let Some(fill) = &fill {
                icon.change(|icon| icon.fill(fill.get()));
            }
            if let Some(weight) = &weight {
                icon.change(|icon| icon.weight(weight.get()));
            }
            icon.draw(c, tint.get());
        });
    }
}
