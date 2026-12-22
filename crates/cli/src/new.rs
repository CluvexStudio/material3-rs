use std::path::Path;

use crate::Result;

const MANIFEST: &str = r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2024"

[package.metadata.material]
id = "org.example.{identifier}"
name = "{title}"

[dependencies]
material3 = {framework}

[profile.dev.package."*"]
opt-level = 3

[profile.release]
codegen-units = 1
lto = true
opt-level = "s"
panic = "abort"
strip = true

[profile.release.package]
harfrust = { opt-level = 3 }
icu_segmenter = { opt-level = 3 }
material3-render = { opt-level = 3 }
material3-ui = { opt-level = 3 }
parley = { opt-level = 3 }
parley_engine = { opt-level = 3 }
skrifa = { opt-level = 3 }
"#;

const LIB: &str = r#"use material3::prelude::*;

pub fn main() -> Result<(), Error> {
    App::new("{title}").run(app)
}

material3::android_main!(main);

fn app(ui: &mut Ui<'_>) {
    let count = ui.remember(|| 0);
    Column::new().padding(24.0).spaced(16.0).show(ui, |ui| {
        Text::new(format!("{} clicks", count.get())).style(TypeKey::HeadlineMedium).show(ui);
        Button::filled("Click").on_click(move || count.set(count.peek() + 1)).show(ui);
    });
}
"#;

const MAIN: &str = r#"fn main() -> Result<(), material3::Error> {
    {identifier}::main()
}
"#;

pub fn create(path: &Path) -> Result {
    let name = path.file_name().and_then(|name| name.to_str()).ok_or("the path has no name")?;
    let valid = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
    if !name.chars().all(valid) || !name.starts_with(|c: char| c.is_ascii_lowercase()) {
        return Err(format!(
            "{name:?} cannot be the name of a package: use lower case letters, digits, - and _"
        ));
    }
    if path.exists() {
        return Err(format!("{} exists already", path.display()));
    }
    let mut title = name.replace(['-', '_'], " ");
    title[..1].make_ascii_uppercase();
    let fill = |template: &str| {
        template
            .replace("{name}", name)
            .replace("{identifier}", &name.replace('-', "_"))
            .replace("{title}", &title)
            .replace("{framework}", &framework())
    };
    let write = |file: &str, content: &str| {
        let file = path.join(file);
        std::fs::write(&file, fill(content))
            .map_err(|e| format!("cannot write {}: {e}", file.display()))
    };
    std::fs::create_dir_all(path.join("src"))
        .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    write("Cargo.toml", MANIFEST)?;
    write("src/lib.rs", LIB)?;
    write("src/main.rs", MAIN)?;
    write(".gitignore", "/target\n")?;
    println!("Created {title}. Start it with `cargo run` in {}.", path.display());
    Ok(())
}

fn framework() -> String {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).with_file_name("material3");
    if directory.join("Cargo.toml").exists() {
        format!("{{ path = {:?} }}", directory.display().to_string())
    } else {
        format!("{:?}", env!("CARGO_PKG_VERSION"))
    }
}
