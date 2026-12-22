pub(crate) const DISTANCE_EPSILON: f32 = 1e-4;

pub(crate) const PROGRESS_EPSILON: f32 = 1e-6;

pub(crate) const RELAXED_EPSILON: f32 = 5e-3;

pub(crate) fn sin(x: f32) -> f32 {
    f64::from(x).sin() as f32
}

pub(crate) fn cos(x: f32) -> f32 {
    f64::from(x).cos() as f32
}

pub(crate) fn tan(x: f32) -> f32 {
    f64::from(x).tan() as f32
}

pub(crate) fn atan2(y: f32, x: f32) -> f32 {
    f64::from(y).atan2(f64::from(x)) as f32
}

pub(crate) fn min(a: f32, b: f32) -> f32 {
    if a < b || a.is_nan() || (a == b && a.is_sign_negative()) { a } else { b }
}

pub(crate) fn max(a: f32, b: f32) -> f32 {
    if a > b || a.is_nan() || (a == b && a.is_sign_positive()) { a } else { b }
}

pub(crate) fn lerp(start: f32, stop: f32, t: f32) -> f32 {
    (1.0 - t) * start + t * stop
}

pub(crate) fn wrap(progress: f32) -> f32 {
    (progress.fract() + 1.0).fract()
}
