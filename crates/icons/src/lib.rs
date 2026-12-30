#![doc = include_str!("../README.md")]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconData {
    pub path: &'static str,
    pub view_box: [f32; 4],
    pub mirrored: bool,
}

impl IconData {
    pub const fn new(path: &'static str, width: f32, height: f32) -> Self {
        Self { path, view_box: [0.0, 0.0, width, height], mirrored: false }
    }

    pub const fn symbol(path: &'static str) -> Self {
        Self { path, view_box: [0.0, -960.0, 960.0, 960.0], mirrored: false }
    }

    pub const fn mirrored(mut self) -> Self {
        self.mirrored = true;
        self
    }
}

#[rustfmt::skip]
mod generated;

pub use generated::*;
