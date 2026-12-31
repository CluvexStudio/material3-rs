![material3: Material 3 Expressive for Rust](https://github.com/CluvexStudio/material3-rs/raw/main/assets/hero.png)

[Material 3 Expressive](https://m3.material.io) for Rust. One code base runs on Android and Linux, and also builds for
Windows and macOS.

```rust,no_run
use material3::prelude::*;

fn main() -> Result<(), Error> {
    App::new("Counter").run(|ui| {
        let count = ui.remember(|| 0);
        Column::new().padding(24.0).spaced(16.0).show(ui, |ui| {
            Text::new(format!("{} clicks", count.get())).style(TypeKey::HeadlineMedium).show(ui);
            Button::filled("Click").on_click(move || count.set(count.peek() + 1)).show(ui);
        });
    })
}
```

All components are there, from buttons to date pickers and adaptive panes. They work with touch, mouse, keyboard and
screen readers, in 84 languages and in both writing directions. Layout, text, input and animation are written in Rust
too, and so is the renderer, which calls OpenGL ES directly on Android and Linux.

If you know Jetpack Compose, you know how to use this. Its names even work in the search of the
[documentation](https://docs.rs/material3), so `LazyColumn` leads to `LazyList`.

## Getting started

```sh
cargo install cargo-material
cargo material new hello
cd hello
cargo run              # on this computer
cargo material run     # on an Android device or emulator
```

Android builds need the SDK with its NDK, which Android Studio can install, and
`rustup target add aarch64-linux-android`. There is no Gradle, and no Java to write.

## Gallery

![Five pages of the gallery: time pickers, sliders, carousels, icons and progress](https://github.com/CluvexStudio/material3-rs/raw/main/assets/gallery.png)

`examples/gallery` shows every component next to its code, and all 4,304 icons:

```sh
git clone https://github.com/CluvexStudio/material3-rs
cd material3-rs
cargo run --release -p gallery
```

## License

Material 3 Expressive is Google's design. The components, colours, shapes and icons are ported from Google's code:
Compose Material 3, Material Color Utilities and Material Symbols. All of it is under the Apache License 2.0, and so
is this project. [NOTICE](https://github.com/CluvexStudio/material3-rs/blob/main/NOTICE) says what comes from where, also for the fonts and the language data.

This project is not made or endorsed by Google.
