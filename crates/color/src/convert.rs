use crate::linearized::LINEARIZED;
use crate::math::{Matrix, Vec3, dot, transform};

const SRGB_TO_XYZ: Matrix =
    [[0.41233895, 0.35762064, 0.18051042], Y_FROM_LINRGB, [0.01932141, 0.11916382, 0.95034478]];
const XYZ_TO_SRGB: Matrix = [
    [3.2413774792388685, -1.5376652402851851, -0.49885366846268053],
    [-0.9691452513005321, 1.8758853451067872, 0.04156585616912061],
    [0.05562093689691305, -0.20395524564742123, 1.0571799111220335],
];
pub(crate) const Y_FROM_LINRGB: Vec3 = [0.2126, 0.7152, 0.0722];

/// The white of daylight (D65) in XYZ.
pub const WHITE_POINT_D65: [f64; 3] = [95.047, 100.0, 108.883];

/// Returns the opaque ARGB color with these components.
pub const fn argb_from_rgb(red: u8, green: u8, blue: u8) -> u32 {
    u32::from_be_bytes([255, red, green, blue])
}

/// Returns the alpha component of an ARGB color.
pub const fn alpha_from_argb(argb: u32) -> u8 {
    argb.to_be_bytes()[0]
}

/// Returns the red component of an ARGB color.
pub const fn red_from_argb(argb: u32) -> u8 {
    argb.to_be_bytes()[1]
}

/// Returns the green component of an ARGB color.
pub const fn green_from_argb(argb: u32) -> u8 {
    argb.to_be_bytes()[2]
}

/// Returns the blue component of an ARGB color.
pub const fn blue_from_argb(argb: u32) -> u8 {
    argb.to_be_bytes()[3]
}

/// Converts linear RGB, with components from 0.0 to 100.0, to ARGB.
pub fn argb_from_linrgb(linrgb: [f64; 3]) -> u32 {
    let [red, green, blue] = linrgb.map(delinearized);
    argb_from_rgb(red, green, blue)
}

/// Converts ARGB to linear RGB, with components from 0.0 to 100.0.
pub fn linrgb_from_argb(argb: u32) -> [f64; 3] {
    let [_, red, green, blue] = argb.to_be_bytes();
    [linearized(red), linearized(green), linearized(blue)]
}

/// Converts XYZ to ARGB. Colors outside of sRGB are clipped.
pub fn argb_from_xyz(xyz: [f64; 3]) -> u32 {
    argb_from_linrgb(transform(xyz, &XYZ_TO_SRGB))
}

/// Converts ARGB to XYZ.
pub fn xyz_from_argb(argb: u32) -> [f64; 3] {
    transform(linrgb_from_argb(argb), &SRGB_TO_XYZ)
}

/// Converts L\*a\*b\* to ARGB. Colors outside of sRGB are clipped.
pub fn argb_from_lab([l, a, b]: [f64; 3]) -> u32 {
    let fy = (l + 16.0) / 116.0;
    let fx = a / 500.0 + fy;
    let fz = fy - b / 200.0;
    let [white_x, white_y, white_z] = WHITE_POINT_D65;
    argb_from_xyz([lab_invf(fx) * white_x, lab_invf(fy) * white_y, lab_invf(fz) * white_z])
}

/// Converts ARGB to L\*a\*b\*.
pub fn lab_from_argb(argb: u32) -> [f64; 3] {
    let [x, y, z] = xyz_from_argb(argb);
    let [white_x, white_y, white_z] = WHITE_POINT_D65;
    let [fx, fy, fz] = [lab_f(x / white_x), lab_f(y / white_y), lab_f(z / white_z)];
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Returns the gray with the lightness L\*, from 0.0 (black) to 100.0 (white), as ARGB.
pub fn argb_from_lstar(lstar: f64) -> u32 {
    let component = delinearized(y_from_lstar(lstar));
    argb_from_rgb(component, component, component)
}

/// Returns the lightness L\* of an ARGB color, from 0.0 to 100.0.
pub fn lstar_from_argb(argb: u32) -> f64 {
    lstar_from_y(dot(linrgb_from_argb(argb), Y_FROM_LINRGB))
}

/// Converts the lightness L\* to the luminance Y. Both go from 0.0 to 100.0.
pub fn y_from_lstar(lstar: f64) -> f64 {
    100.0 * lab_invf((lstar + 16.0) / 116.0)
}

/// Converts the luminance Y to the lightness L\*. Both go from 0.0 to 100.0.
pub fn lstar_from_y(y: f64) -> f64 {
    lab_f(y / 100.0) * 116.0 - 16.0
}

/// Converts a component of sRGB to a linear one from 0.0 to 100.0.
pub fn linearized(component: u8) -> f64 {
    LINEARIZED[usize::from(component)]
}

/// Converts a linear component from 0.0 to 100.0 to one of sRGB.
pub fn delinearized(component: f64) -> u8 {
    true_delinearized(component).round() as u8
}

pub(crate) fn true_delinearized(component: f64) -> f64 {
    let normalized = component / 100.0;
    let delinearized = if normalized <= 0.0031308 {
        normalized * 12.92
    } else {
        1.055 * normalized.powf(1.0 / 2.4) - 0.055
    };
    delinearized * 255.0
}

const LAB_EPSILON: f64 = 216.0 / 24389.0;
const LAB_KAPPA: f64 = 24389.0 / 27.0;

fn lab_f(t: f64) -> f64 {
    if t > LAB_EPSILON { t.powf(1.0 / 3.0) } else { (LAB_KAPPA * t + 16.0) / 116.0 }
}

fn lab_invf(ft: f64) -> f64 {
    let cubed = ft * ft * ft;
    if cubed > LAB_EPSILON { cubed } else { (116.0 * ft - 16.0) / LAB_KAPPA }
}
