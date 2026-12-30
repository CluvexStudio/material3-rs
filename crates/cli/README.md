# cargo-material

`cargo material` creates applications with [material3](https://crates.io/crates/material3) and packs them for
Android, without Gradle or a project for Android Studio.

```sh
cargo install cargo-material
cargo material new hello
cd hello
cargo run                          # on this computer
cargo material run                 # on an Android device or emulator
cargo material apk --release       # an APK to publish
```

For Android, install the SDK with its NDK, for example with Android Studio, and
`rustup target add aarch64-linux-android`. `cargo material help` tells how to set the icon, how to sign an
application, and so on.
