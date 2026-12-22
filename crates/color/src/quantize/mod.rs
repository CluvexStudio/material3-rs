mod java_random;
mod pixel_counts;
mod wsmeans;
mod wu;

pub use wsmeans::wsmeans;
pub use wu::wu;

pub fn celebi(pixels: &[u32], max_colors: usize) -> Vec<(u32, u32)> {
    wsmeans(pixels, &wu(pixels, max_colors), max_colors)
}
