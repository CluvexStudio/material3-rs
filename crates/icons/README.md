# material3-icons

All 4,300 [Material Symbols](https://fonts.google.com/icons) as paths, plain and filled, without any
dependencies.

Every icon is a constant, so a program only contains those that it uses. The names are those of the website:

```rust
use material3_icons::{ARROW_BACK, filled};

assert!(ARROW_BACK.mirrored);
assert_eq!(filled::FAVORITE.view_box, [0.0, -960.0, 960.0, 960.0]);
```

`path` is written like in SVG. Icons that are `mirrored` point to the other side where people read from
right to left.

Part of [material3](https://crates.io/crates/material3), a user interface library with all components of
Material 3 Expressive.
