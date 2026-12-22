use std::time::Duration;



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
