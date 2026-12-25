use std::time::Duration;

#[cfg(not(any(not(unix), target_vendor = "apple", feature = "wgpu")))]
mod gl;
#[cfg(any(not(unix), target_vendor = "apple", feature = "wgpu"))]
mod wgpu;

#[cfg(not(any(not(unix), target_vendor = "apple", feature = "wgpu")))]
pub use gl::{Gpu, Search, search};
#[cfg(any(not(unix), target_vendor = "apple", feature = "wgpu"))]
pub use wgpu::{Gpu, Search, search};

const PAUSE: Duration = Duration::from_millis(8);
const LONG_PAUSE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Shown,
    #[cfg_attr(any(not(unix), target_vendor = "apple", feature = "wgpu"), expect(dead_code))]
    Same,
    Retry(Duration),
    Hidden,
}
