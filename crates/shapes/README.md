# material3-shapes

Rounded polygons that turn into each other, and the 35 shapes of Material 3 Expressive, without any
dependencies.

A `RoundedPolygon` is a closed outline of cubic Bézier curves that knows which of them form its corners.
A `Morph` uses this to turn one polygon smoothly into another:

```rust
use material3_shapes::{MaterialShape, Morph};

let morph = Morph::new(MaterialShape::Cookie9Sided.polygon(), MaterialShape::Heart.polygon());
let mut path = String::new();
morph.for_each_cubic(0.3, |cubic| {
    let [x0, y0, x1, y1, x2, y2, x3, y3] = cubic.0;
    if path.is_empty() {
        path = format!("M {x0} {y0}");
    }
    path += &format!(" C {x1} {y1} {x2} {y2} {x3} {y3}");
});
path += " Z";
```

This is a port of `androidx.graphics.shapes` and of `MaterialShapes` from Compose Material 3.

Part of [material3](https://crates.io/crates/material3), a user interface library with all components of
Material 3 Expressive.
