use std::f32::consts::{PI, TAU};

use crate::math::{self, cos, lerp};
use crate::point::Point;
use crate::polygon::RoundedPolygon;
use crate::rounding::{CornerRounding, Rounding};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PillStar {
    pub width: f32,
    pub height: f32,
    pub num_vertices_per_radius: usize,
    pub inner_radius_ratio: f32,
    pub vertex_spacing: f32,
    pub start_location: f32,
    pub center: Point,
}

impl Default for PillStar {
    fn default() -> Self {
        Self {
            width: 2.0,
            height: 1.0,
            num_vertices_per_radius: 8,
            inner_radius_ratio: 0.5,
            vertex_spacing: 0.5,
            start_location: 0.0,
            center: Point::ZERO,
        }
    }
}

impl RoundedPolygon {
    #[track_caller]
    pub fn regular<'a>(
        num_vertices: usize,
        radius: f32,
        center: Point,
        rounding: impl Into<Rounding<'a>>,
    ) -> Self {
        let vertices: Vec<Point> = (0..num_vertices)
            .map(|i| Point::on_circle(radius, PI / num_vertices as f32 * 2.0 * i as f32) + center)
            .collect();
        Self::from_vertices(&vertices, Some(center), rounding)
    }

    #[track_caller]
    pub fn circle(num_vertices: usize, radius: f32, center: Point) -> Self {
        assert!(num_vertices >= 3, "a circle must have at least 3 vertices");
        let polygon_radius = radius / cos(PI / num_vertices as f32);
        Self::regular(num_vertices, polygon_radius, center, CornerRounding::new(radius, 0.0))
    }

    #[track_caller]
    pub fn rectangle<'a>(
        width: f32,
        height: f32,
        center: Point,
        rounding: impl Into<Rounding<'a>>,
    ) -> Self {
        let left = center.x - width / 2.0;
        let top = center.y - height / 2.0;
        let right = center.x + width / 2.0;
        let bottom = center.y + height / 2.0;
        let vertices = [
            Point::new(right, bottom),
            Point::new(left, bottom),
            Point::new(left, top),
            Point::new(right, top),
        ];
        Self::from_vertices(&vertices, Some(center), rounding)
    }

    #[track_caller]
    pub fn star<'a>(
        num_vertices_per_radius: usize,
        radius: f32,
        inner_radius: f32,
        center: Point,
        rounding: impl Into<Rounding<'a>>,
    ) -> Self {
        assert!(radius > 0.0 && inner_radius > 0.0, "the radii of a star must be greater than 0");
        assert!(
            inner_radius < radius,
            "the inner radius of a star must be less than its outer radius"
        );
        let step = PI / num_vertices_per_radius as f32;
        let vertices: Vec<Point> = (0..num_vertices_per_radius)
            .flat_map(|i| {
                [
                    Point::on_circle(radius, step * 2.0 * i as f32) + center,
                    Point::on_circle(inner_radius, step * (2 * i + 1) as f32) + center,
                ]
            })
            .collect();
        Self::from_vertices(&vertices, Some(center), rounding)
    }

    #[track_caller]
    pub fn pill(width: f32, height: f32, smoothing: f32, center: Point) -> Self {
        assert_positive_size(width, height);
        let half = Point::new(width / 2.0, height / 2.0);
        let vertices = [half, Point::new(-half.x, half.y), -half, Point::new(half.x, -half.y)]
            .map(|vertex| vertex + center);
        let rounding = CornerRounding::new(math::min(half.x, half.y), smoothing);
        Self::from_vertices(&vertices, Some(center), rounding)
    }

    #[track_caller]
    pub fn pill_star<'a>(shape: &PillStar, rounding: impl Into<Rounding<'a>>) -> Self {
        assert_positive_size(shape.width, shape.height);
        assert!(
            shape.inner_radius_ratio > 0.0 && shape.inner_radius_ratio <= 1.0,
            "the inner radius ratio must be greater than 0 and at most 1"
        );
        Self::from_vertices(&shape.vertices(), Some(shape.center), rounding)
    }
}

#[track_caller]
fn assert_positive_size(width: f32, height: f32) {
    assert!(width > 0.0 && height > 0.0, "the width and height of a pill must be greater than 0");
}

impl PillStar {
    fn vertices(&self) -> Vec<Point> {
        let cap_radius = self.width.min(self.height);
        let vertical = (self.height - self.width).max(0.0);
        let horizontal = (self.width - self.height).max(0.0);
        let half = Point::new(horizontal / 2.0, vertical / 2.0);
        let circle = TAU * cap_radius * lerp(self.inner_radius_ratio, 1.0, self.vertex_spacing);
        let perimeter = 2.0 * horizontal + 2.0 * vertical + circle;

        let mut sections = [0.0; 11];
        let lengths = [
            vertical / 2.0,
            circle / 4.0,
            horizontal,
            circle / 4.0,
            vertical,
            circle / 4.0,
            horizontal,
            circle / 4.0,
            vertical / 2.0,
        ];
        for (i, length) in lengths.into_iter().enumerate() {
            sections[i + 1] = sections[i] + length;
        }
        sections[10] = perimeter;

        let count = self.num_vertices_per_radius * 2;
        let mut vertices = Vec::with_capacity(count);
        let mut distance = self.start_location * perimeter;
        let mut section = 0;
        let mut start = 0.0;
        let mut end = sections[1];
        for i in 0..count {
            let position = distance % perimeter;
            if position < start {
                section = 0;
            }
            while position >= sections[(section + 1) % sections.len()] {
                section = (section + 1) % sections.len();
                start = sections[section];
                end = sections[(section + 1) % sections.len()];
            }
            let t = (position - start) / (end - start);

            let radius =
                if i.is_multiple_of(2) { cap_radius } else { cap_radius * self.inner_radius_ratio };
            let quarter = t * PI / 2.0;
            let vertex = match section {
                0 => Point::new(radius, t * half.y),
                1 => Point::on_circle(radius, quarter) + half,
                2 => Point::new(half.x - t * horizontal, radius),
                3 => Point::on_circle(radius, PI / 2.0 + quarter) + Point::new(-half.x, half.y),
                4 => Point::new(-radius, half.y - t * vertical),
                5 => Point::on_circle(radius, PI + quarter) - half,
                6 => Point::new(-half.x + t * horizontal, -radius),
                7 => Point::on_circle(radius, PI * 1.5 + quarter) + Point::new(half.x, -half.y),
                _ => Point::new(radius, -half.y + t * half.y),
            };
            vertices.push(vertex + self.center);
            distance += perimeter / count as f32;
        }
        vertices
    }
}
