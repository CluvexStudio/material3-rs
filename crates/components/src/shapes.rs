use std::rc::Rc;

use material3_shapes::{Cubic, MaterialShape, Morph, RoundedPolygon};
use material3_ui::{Affine, Path, Point, Rect, Shape, Size};

pub trait ToShape {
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

#[derive(Clone)]
pub struct ShapeMorph(Rc<Morph>);

impl ShapeMorph {
    pub fn new(from: &RoundedPolygon, to: &RoundedPolygon) -> Self {
        Self(Rc::new(Morph::new(from, to)))
    }

    pub fn shape(&self, progress: f32) -> Shape {
        let morph = self.0.clone();
        Shape::path(move |size, _| morph_path(&morph, progress, stretch(size)))
    }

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
