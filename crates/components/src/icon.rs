use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use material3_icons::IconData;
use material3_ui::{Affine, Brush, Canvas, Color, Modifier, Path, Role, Semantics, Ui, Val};

use crate::theme::Material;

thread_local! {
    static PATHS: RefCell<HashMap<(usize, usize), Path>> = RefCell::default();
}

fn path(icon: &IconData) -> Path {
    PATHS.with(|paths| {
        let key = (icon.path.as_ptr() as usize, icon.path.len());
        let parse = || match Path::from_svg(icon.path) {
            Ok(path) => path,
            Err(error) => panic!("invalid path data in an icon: {error}"),
        };
        paths.borrow_mut().entry(key).or_insert_with(parse).clone()
    })
}

pub fn draw_icon(c: &mut Canvas<'_>, icon: &IconData, color: Color) {
    if color.a <= 0.0 {
        return;
    }
    let [left, top, width, height] = icon.view_box;
    let (size, flip) = (c.size(), icon.mirrored && c.is_rtl());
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
    label: Option<Rc<str>>,
}

impl Icon {
    pub fn new(icon: IconData) -> Self {
        Self { icon, modifier: Modifier::new(), size: None, tint: None, label: None }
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

    pub fn label(mut self, label: impl Into<Rc<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) {
        let Self { icon, mut modifier, size, tint, label } = self;
        if let Some(label) = label {
            modifier = modifier.semantics(Semantics::role(Role::Image).label(label));
        }
        let size = size.unwrap_or_else(|| ui.icon_size());
        let tint = tint.unwrap_or_else(|| ui.content_color());
        ui.canvas(modifier.square(size), move |c| draw_icon(c, &icon, tint.get()));
    }
}
