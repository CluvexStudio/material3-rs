mod java_random;
mod pixel_counts;
mod wsmeans;
mod wu;

pub use wsmeans::wsmeans;
pub use wu::wu;

/// Reduces `pixels` to at most `max_colors` colors, each with the number of pixels that it stands
/// for.
///
/// This is [`wsmeans`] starting with the result of [`wu`], which is both fast and exact.
pub fn celebi(pixels: &[u32], max_colors: usize) -> Vec<(u32, u32)> {
    wsmeans(pixels, &wu(pixels, max_colors), max_colors)
}
