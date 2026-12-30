use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use material3_icons::{IconData, Pen};
use material3_ui::{
    Affine, Brush, Canvas, Color, Modifier, Path, PathBuilder, Point, Role, Semantics, Ui, Val,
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

pub fn draw_icon(c: &mut Canvas<'_>, icon: &IconData, color: Color) {
    if color.a <= 0.0 {
        return;
    }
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

#[derive(Clone)]
#[must_use = "call `show` to add the icon"]
pub struct Icon {
    icon: IconData,
    modifier: Modifier,
    size: Option<f32>,
    tint: Option<Val<Color>>,
    fill: Option<Val<f32>>,
    weight: Option<Val<f32>>,
    label: Option<Rc<str>>,
}

impl Icon {
    pub fn new(icon: IconData) -> Self {
        Self {
            icon,
            modifier: Modifier::new(),
            size: None,
            tint: None,
            fill: None,
            weight: None,
            label: None,
        }
    }

    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = self.modifier.then(modifier);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn tint(mut self, tint: impl Into<Val<Color>>) -> Self {
        self.tint = Some(tint.into());
        self
    }

    pub fn fill(mut self, fill: impl Into<Val<f32>>) -> Self {
        self.fill = Some(fill.into());
        self
    }

    pub fn weight(mut self, weight: impl Into<Val<f32>>) -> Self {
        self.weight = Some(weight.into());
        self
    }

    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let Self { icon, mut modifier, size, tint, fill, weight, label } = self;
        if let Some(label) = label {
            modifier = modifier.semantics(Semantics::role(Role::Image).label(label));
        }
        let size = size.unwrap_or_else(|| ui.icon_size());
        let tint = tint.unwrap_or_else(|| ui.content_color());
        ui.canvas(modifier.square(size), move |c| {
            let mut icon = icon;
            if let Some(fill) = &fill {
                icon = icon.fill(fill.get());
            }
            if let Some(weight) = &weight {
                icon = icon.weight(weight.get());
            }
            draw_icon(c, &icon, tint.get());
        });
    }
}
