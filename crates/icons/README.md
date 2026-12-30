# material3-icons

All 4,304 [Material Symbols](https://fonts.google.com/icons) in three styles, with any weight and fill, and
without any dependencies.

Every icon is a constant, so a program only contains those that it uses. The names are those of the website:

```rust
use material3_icons::{ARROW_BACK, HOME, outlined, sharp};

let icons = [HOME, outlined::HOME.weight(300.0), sharp::HOME.filled(), HOME.fill(0.5)];
assert!(icons.iter().all(|icon| icon.view_box() == [0.0, -960.0, 960.0, 960.0]));
assert!(ARROW_BACK.is_mirrored());
assert!(sharp::ADD.path().starts_with("M440-440L200-440L200-520"));
```

Weights go from 100 to 700, the fill from 0 to 1, and everything in between is possible, too. `path` returns
the outline as written in SVG, `trace` draws it with a `Pen` without the text in between. Icons for which
`is_mirrored` is true point to the other side where people read from right to left.

Part of [material3](https://crates.io/crates/material3), a user interface library with all components of
Material 3 Expressive.
