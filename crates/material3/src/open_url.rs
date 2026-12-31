use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static IS_RUNNING: AtomicBool = AtomicBool::new(false);

pub(crate) fn start() {
    IS_RUNNING.store(true, Relaxed);
}

/// Opens an address in the browser, or in another application that is responsible for it.
///
/// Files, and texts that are not an address, are not opened. Without a running [`App`](crate::App),
/// this does nothing.
#[doc(alias = "LocalUriHandler")]
pub fn open_url(url: &str) {
    if !is_address(url) {
        eprintln!("cannot open {url:?}, which is not an address");
    } else if IS_RUNNING.load(Relaxed)
        && let Err(error) = open(url)
    {
        eprintln!("cannot open {url}: {error}");
    }
}

fn is_address(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once(':') else { return false };
    scheme.len() > 1
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        && !scheme.eq_ignore_ascii_case("file")
        && !rest.is_empty()
        && !rest.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"')
}

#[cfg(target_os = "android")]
fn open(url: &str) -> std::io::Result<()> {
    let opened = crate::android::open(url);
    opened.then_some(()).ok_or_else(|| std::io::Error::other("there is no application for it"))
}

#[cfg(not(target_os = "android"))]
fn open(url: &str) -> std::io::Result<()> {
    use std::process::{Command, Stdio};

    let mut command = if cfg!(target_os = "windows") {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let nothing = Stdio::null;
    let mut child =
        command.arg(url).stdin(nothing()).stdout(nothing()).stderr(nothing()).spawn()?;
    std::thread::Builder::new().name("open".into()).spawn(move || _ = child.wait())?;
    Ok(())
}
