# material3-tokens

The design tokens of Material 3 Expressive as constants.

They are generated from the source code of Compose Material 3, so sizes, colour roles, shapes, type and
motion are the same as there. Lengths are `dp` and `sp` as `f32`, colours are `0xAARRGGBB`, and the radii of
corners are `[top_start, top_end, bottom_end, bottom_start]`, where infinity means completely round.

```rust
use material3_tokens::button_small;

assert_eq!(button_small::CONTAINER_HEIGHT, 40.0);
```

Part of [material3](https://crates.io/crates/material3), a user interface library with all components of
Material 3 Expressive.
