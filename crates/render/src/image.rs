use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::geom::Size;

/// A picture in memory.
///
/// A clone shares the pixels. Two pictures are equal if one is a clone of the other.
#[doc(alias = "ImageBitmap")]
#[derive(Clone)]
pub struct Image(Arc<ImageData>);

struct ImageData {
    id: u64,
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Image {
    /// Creates a picture from its pixels, with 4 bytes (RGBA) for each.
    ///
    /// Returns `None` if a side is 0, or if the number of bytes does not match.
    pub fn from_rgba8(width: u32, height: u32, mut pixels: Vec<u8>) -> Option<Self> {
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let alpha = pixel[3] as u16;
            if alpha != 255 {
                for channel in &mut pixel[..3] {
                    *channel = ((*channel as u16 * alpha + 127) / 255) as u8;
                }
            }
        }
        Self::from_premultiplied(width, height, pixels)
    }

    pub(crate) fn from_premultiplied(width: u32, height: u32, mut pixels: Vec<u8>) -> Option<Self> {
        if width == 0 || height == 0 || pixels.len() != width as usize * height as usize * 4 {
            return None;
        }
        add_levels(&mut pixels, width as usize, height as usize);
        Some(Self::with_levels(width, height, pixels))
    }

    fn with_levels(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        Self(Arc::new(ImageData { id, width, height, pixels }))
    }

    /// Returns the pixels with 4 bytes (RGBA) for each.
    pub fn to_rgba8(&self) -> Vec<u8> {
        let end = self.0.width as usize * self.0.height as usize * 4;
        let mut pixels = self.0.pixels[..end].to_vec();
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let alpha = pixel[3] as u16;
            if alpha != 0 && alpha != 255 {
                for channel in &mut pixel[..3] {
                    *channel = ((*channel as u16 * 255 + alpha / 2) / alpha).min(255) as u8;
                }
            }
        }
        pixels
    }

    /// Returns the width and height in pixels.
    pub fn size(&self) -> Size {
        Size::new(self.0.width as f32, self.0.height as f32)
    }

    /// Returns the picture halved as often as its longer side stays at least `side` pixels long.
    ///
    /// This saves memory if a large picture is only shown in a small size.
    pub fn shrink(&self, side: u32) -> Self {
        let level = |level| self.dimensions(level).0.max(self.dimensions(level).1);
        let last = (1..self.levels()).take_while(|&i| level(i) >= side).last();
        let Some(last) = last else { return self.clone() };
        let (width, height) = self.dimensions(last);
        Self::with_levels(width, height, self.pixels_from(last).to_vec())
    }

    pub(crate) fn id(&self) -> u64 {
        self.0.id
    }

    pub(crate) fn levels(&self) -> u32 {
        self.0.width.max(self.0.height).ilog2() + 1
    }

    pub(crate) fn dimensions(&self, level: u32) -> (u32, u32) {
        ((self.0.width >> level).max(1), (self.0.height >> level).max(1))
    }

    pub(crate) fn pixels_from(&self, level: u32) -> &[u8] {
        let size = |(width, height): (u32, u32)| width as usize * height as usize * 4;
        &self.0.pixels[(0..level).map(|i| size(self.dimensions(i))).sum()..]
    }
}

impl PartialEq for Image {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Image({}x{})", self.0.width, self.0.height)
    }
}

fn add_levels(pixels: &mut Vec<u8>, mut width: usize, mut height: usize) {
    pixels.reserve_exact(pixels.len() / 3 + 4 * (width + height));
    let mut start = 0;
    while width > 1 || height > 1 {
        let end = pixels.len();
        let (right, below) = (usize::from(width > 1), if height > 1 { width } else { 0 });
        for y in 0..(height / 2).max(1) {
            for x in 0..(width / 2).max(1) {
                let at = y * 2 * width + x * 2;
                let four = [at, at + right, at + below, at + below + right];
                let four = four.map(|at| {
                    let at = start + at * 4;
                    u32::from_le_bytes([pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]])
                });
                pixels.extend(average(four).to_le_bytes());
            }
        }
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
        start = end;
    }
}

fn average(four: [u32; 4]) -> u32 {
    const HALF: u32 = 0x00ff_00ff;
    let sum = |shift: u32| four.iter().map(|p| p >> shift & HALF).sum::<u32>() + 0x0002_0002;
    (sum(0) >> 2 & HALF) | (sum(8) >> 2 & HALF) << 8
}
