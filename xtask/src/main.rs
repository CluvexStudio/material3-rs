mod bridge;
mod icons;
mod locales;
mod tokens;

use std::path::{Path, PathBuf};

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = root.parent().expect("xtask lives inside the workspace");
    let result = match std::env::args().nth(1).as_deref() {
        Some("tokens") => tokens::generate(root),
        Some("icons") => match std::env::args_os().nth(2) {
            Some(font) => {
                icons::generate(Path::new(&font), &root.join("crates/icons/src/generated.rs"))
            }
            None => Err("the path of MaterialSymbolsRounded[...].ttf is missing".into()),
        },
        Some("locales") => match std::env::args_os().nth(2) {
            Some(cldr) => locales::generate(root, Path::new(&cldr)),
            None => Err("the path of the directory with the CLDR packages is missing".into()),
        },
        Some("bridge") => bridge::compile(root),
        other => Err(format!(
            "unknown command {other:?}\n\n\
             usage: cargo xtask tokens           regenerate crates/tokens from upstream/androidx\n       \
             cargo xtask icons <font>     regenerate crates/icons from Material Symbols\n       \
             cargo xtask locales <cldr>   regenerate crates/locale from Android and Unicode CLDR\n       \
             cargo xtask bridge           compile the Java class in crates/material3/android"
        )),
    };
    if let Err(message) = result {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

fn android_sdk() -> PathBuf {
    let usual = std::env::home_dir().unwrap_or_default().join("Android/Sdk");
    std::env::var_os("ANDROID_HOME").map_or(usual, PathBuf::from)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
