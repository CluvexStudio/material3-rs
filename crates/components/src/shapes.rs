use std::rc::Rc;

use material3_shapes::{Cubic, MaterialShape, Morph, RoundedPolygon};
use material3_ui::{Affine, Path, Point, Rect, Shape, Size};

/// Conversion of a polygon into a [`Shape`] for a component.
pub trait ToShape {
    /// Returns the shape, stretched to the size of the element that uses it.
    fn to_shape(&self) -> Shape;
}

impl ToShape for MaterialShape {
    fn to_shape(&self) -> Shape {
        let polygon = self.polygon();
        Shape::path(move |size, _| polygon_path(polygon, stretch(size)))
    }
}

impl ToShape for RoundedPolygon {
    fn to_shape(&self) -> Shape {
        let polygon = self.normalized();
        Shape::path(move |size, _| polygon_path(&polygon, stretch(size)))
    }
}

/// A transition from one polygon to another.
///
/// # Examples
///
/// ```
/// # use material3_components::*;
/// # use material3_ui::*;
/// # fn example(ui: &mut Ui<'_>) {
/// let is_on = ui.remember(|| false);
/// let motion = ui.theme().motion.default_spatial;
/// let progress = ui.animate(if is_on.get() { 1.0 } else { 0.0 }, motion);
/// let morph = ShapeMorph::new(MaterialShape::Circle.polygon(), MaterialShape::Flower.polygon());
/// Surface::new()
///     .modifier(Modifier::new().square(64.0))
///     .color(ui.colors().primary)
///     .shape(Val::new(move || morph.shape(progress.get())))
///     .on_click(move || is_on.toggle())
///     .show(ui, |_| {});
/// # }
/// ```
#[derive(Clone)]
pub struct ShapeMorph(Rc<Morph>);

impl ShapeMorph {
    /// Creates a transition between two polygons.
    ///
    /// The polygons are not resized. Coordinates from 0.0 to 1.0 cover the element that uses the
    /// shape.
    pub fn new(from: &RoundedPolygon, to: &RoundedPolygon) -> Self {
        Self(Rc::new(Morph::new(from, to)))
    }

    /// Returns the shape at `progress`, where 0.0 is the first polygon and 1.0 the second.
    pub fn shape(&self, progress: f32) -> Shape {
        let morph = self.0.clone();
        Shape::path(move |size, _| morph_path(&morph, progress, stretch(size)))
    }

    /// Returns the outline at `progress`, stretched to `area`.
    pub fn path(&self, progress: f32, area: Rect) -> Path {
        let to = Affine::translate(area.x0, area.y0) * stretch(area.size());
        morph_path(&self.0, progress, to)
    }
}

impl PartialEq for ShapeMorph {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

fn stretch(size: Size) -> Affine {
    Affine::scale(size.width, size.height)
}

pub(crate) fn polygon_path(polygon: &RoundedPolygon, to: Affine) -> Path {
    outline(to, |add| polygon.cubics().iter().for_each(add))
}

pub(crate) fn morph_path(morph: &Morph, progress: f32, to: Affine) -> Path {
    outline(to, |add| morph.for_each_cubic(progress, add))
}

fn outline(to: Affine, curves: impl FnOnce(&mut dyn FnMut(&Cubic))) -> Path {
    Path::build(|path| {
        let mut started = false;
        curves(&mut |cubic| {
            let point = |i: usize| to.apply(Point::new(cubic.0[i * 2], cubic.0[i * 2 + 1]));
            if !started {
                path.move_to(point(0));
                started = true;
            }
            path.cubic_to(point(1), point(2), point(3));
        });
        if started {
            path.close();
        }
    })
}
