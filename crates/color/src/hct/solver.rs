use std::array::from_fn;
use std::f64::consts::PI;
use std::ops::RangeInclusive;

use super::ViewingConditions;
use super::cam16::adapted_cone_responses;
use super::critical_planes::CRITICAL_PLANES;
use crate::convert::{
    Y_FROM_LINRGB, argb_from_linrgb, argb_from_lstar, argb_from_rgb, delinearized, y_from_lstar,
};
use crate::math::{Matrix, Vec3, dot, sanitize_degrees, sign, transform};

const SCALED_DISCOUNT_FROM_LINRGB: Matrix = [
    [0.001200833568784504, 0.002389694492170889, 0.0002795742885861124],
    [0.0005891086651375999, 0.0029785502573438758, 0.0003270666104008398],
    [0.00010146692491640572, 0.0005364214359186694, 0.0032979401770712076],
];
const LINRGB_FROM_SCALED_DISCOUNT: Matrix = [
    [1373.2198709594231, -1100.4251190754821, -7.278681089101213],
    [-271.815969077903, 559.6580465940733, -32.46047482791194],
    [1.9622899599665666, -57.173814538844006, 308.7233197812385],
];

const COLORFUL_LSTAR: RangeInclusive<f64> = 0.0001..=99.9999;

pub(crate) fn solve_to_argb(hue: f64, chroma: f64, lstar: f64) -> u32 {
    if !(chroma >= 0.0001 && COLORFUL_LSTAR.contains(&lstar)) {
        return argb_from_lstar(lstar);
    }
    let hue = radians(hue);
    let y = y_from_lstar(lstar);
    find_by_j(hue, chroma, y).map_or_else(|| bisect_to_limit(y, hue), argb_from_linrgb)
}

pub(crate) fn most_colorful_argb(hue: f64, lstar: f64) -> u32 {
    if !COLORFUL_LSTAR.contains(&lstar) {
        return argb_from_lstar(lstar);
    }
    bisect_to_limit(y_from_lstar(lstar), radians(hue))
}

fn radians(hue: f64) -> f64 {
    sanitize_degrees(hue) / 180.0 * PI
}

fn find_by_j(hue: f64, chroma: f64, y: f64) -> Option<Vec3> {
    const VC: ViewingConditions = ViewingConditions::DEFAULT;
    const T_SCALE: f64 = 1.0 / VC.chroma_scale;
    const J_EXPONENT: f64 = 1.0 / VC.c / VC.z;

    let e_hue = 0.25 * ((hue + 2.0).cos() + 3.8);
    let p1 = e_hue * (50000.0 / 13.0) * VC.nc * VC.ncb;
    let sin_cos = hue.sin_cos();
    let mut j = y.sqrt() * 11.0;
    for round in 1..=5 {
        let normalized = j / 100.0;
        let t = (chroma / normalized.sqrt() * T_SCALE).powf(1.0 / 0.9);
        let p2 = VC.aw * normalized.powf(J_EXPONENT) / VC.nbb;
        let adapted = adapted_cone_responses(p1, p2, t, sin_cos);
        let linrgb =
            transform(adapted.map(inverse_chromatic_adaptation), &LINRGB_FROM_SCALED_DISCOUNT);
        if linrgb.iter().any(|&channel| channel < 0.0) {
            return None;
        }
        let found_y = dot(Y_FROM_LINRGB, linrgb);
        if found_y <= 0.0 {
            return None;
        }
        if round == 5 || (found_y - y).abs() < 0.002 {
            return linrgb.iter().all(|&channel| channel <= 100.01).then_some(linrgb);
        }
        j -= (found_y - y) * j / (2.0 * found_y);
    }
    None
}

fn bisect_to_limit(y: f64, target_hue: f64) -> u32 {
    let (sin, cos) = target_hue.sin_cos();
    let target = Direction { a: cos, b: sin };
    let (mut left, mut right) = bisect_to_segment(y, target);
    let mut channels = [0; 3];
    for (axis, channel) in channels.iter_mut().enumerate() {
        let (from, to) = (left.linrgb[axis], right.linrgb[axis]);
        if from == to {
            *channel = delinearized(from);
            continue;
        }
        let (mut left_plane, mut right_plane) = if from < to {
            (plane_below(from), plane_above(to))
        } else {
            (plane_above(from), plane_below(to))
        };
        while (right_plane - left_plane).abs() > 1 {
            let plane = if y < MAX_MONOTONIC_Y {
                let first = left_plane.min(right_plane) + 1;
                let last = left_plane.max(right_plane) - 1;
                plane_below(left.crossing(&right, axis, target)).clamp(first, last)
            } else {
                (left_plane + right_plane) / 2
            };
            let mid = left.cut(&right, axis, CRITICAL_PLANES[plane as usize]);
            if are_in_cyclic_order(left.hue, target, mid.hue) {
                (right, right_plane) = (mid, plane);
            } else {
                (left, left_plane) = (mid, plane);
            }
        }
        *channel = left_plane.max(right_plane) as u8;
    }
    let [red, green, blue] = channels;
    argb_from_rgb(red, green, blue)
}

const MAX_MONOTONIC_Y: f64 = 95.0;

fn bisect_to_segment(y: f64, target: Direction) -> (Point, Point) {
    let mut vertices = (0..12).filter_map(|n| polygon_vertex(y, n)).map(Point::new);
    let first = vertices.next().unwrap_or_else(|| Point::new([0.0; 3]));
    let (mut left, mut right) = (first, first);
    let mut uncut = true;
    for mid in vertices {
        if uncut || are_in_cyclic_order(left.hue, mid.hue, right.hue) {
            uncut = false;
            if are_in_cyclic_order(left.hue, target, mid.hue) {
                right = mid;
            } else {
                left = mid;
            }
        }
    }
    (left, right)
}

fn polygon_vertex(y: f64, n: usize) -> Option<Vec3> {
    let axis = n / 4;
    let mut vertex = [0.0; 3];
    vertex[(axis + 1) % 3] = if n & 2 == 0 { 0.0 } else { 100.0 };
    vertex[(axis + 2) % 3] = if n & 1 == 0 { 0.0 } else { 100.0 };
    let rest = y
        - vertex[0] * Y_FROM_LINRGB[0]
        - vertex[1] * Y_FROM_LINRGB[1]
        - vertex[2] * Y_FROM_LINRGB[2];
    vertex[axis] = rest / Y_FROM_LINRGB[axis];
    (0.0..=100.0).contains(&vertex[axis]).then_some(vertex)
}

#[derive(Clone, Copy)]
struct Point {
    linrgb: Vec3,
    hue: Direction,
}

impl Point {
    fn new(linrgb: Vec3) -> Self {
        let [r_a, g_a, b_a] =
            transform(linrgb, &SCALED_DISCOUNT_FROM_LINRGB).map(chromatic_adaptation);
        let a = (11.0 * r_a + -12.0 * g_a + b_a) / 11.0;
        let b = (r_a + g_a - 2.0 * b_a) / 9.0;
        Self { linrgb, hue: Direction { a, b } }
    }

    fn cut(&self, other: &Self, axis: usize, value: f64) -> Self {
        let (from, to) = (self.linrgb, other.linrgb);
        let t = (value - from[axis]) / (to[axis] - from[axis]);
        Self::new(from_fn(|i| from[i] + (to[i] - from[i]) * t))
    }

    fn crossing(&self, other: &Self, axis: usize, target: Direction) -> f64 {
        let (before, after) = (self.hue.turn_to(target), target.turn_to(other.hue));
        let (from, to) = (self.linrgb[axis], other.linrgb[axis]);
        from + (to - from) * (before / (before + after))
    }
}

#[derive(Clone, Copy)]
struct Direction {
    a: f64,
    b: f64,
}

impl Direction {
    fn turn_to(self, other: Self) -> f64 {
        self.a * other.b - self.b * other.a
    }
}

fn are_in_cyclic_order(a: Direction, b: Direction, c: Direction) -> bool {
    let b_is_near = a.turn_to(b) >= 0.0;
    let c_is_near = a.turn_to(c) >= 0.0;
    if b_is_near == c_is_near { b.turn_to(c) > 0.0 } else { b_is_near }
}

fn plane_below(channel: f64) -> i32 {
    CRITICAL_PLANES.partition_point(|&plane| plane <= channel) as i32 - 1
}

fn plane_above(channel: f64) -> i32 {
    CRITICAL_PLANES.partition_point(|&plane| plane < channel) as i32
}

fn chromatic_adaptation(component: f64) -> f64 {
    let factor = component.abs().powf(0.42);
    sign(component) * 400.0 * factor / (factor + 27.13)
}

fn inverse_chromatic_adaptation(adapted: f64) -> f64 {
    let base = (27.13 * adapted.abs() / (400.0 - adapted.abs())).max(0.0);
    sign(adapted) * base.powf(1.0 / 0.42)
}
