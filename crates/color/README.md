# material3-color

Google's HCT colour science and the dynamic colour schemes of Material 3, without any dependencies.

A `DynamicScheme` has a colour for each `Role` in a user interface. They all follow from a source
colour, which may be one that `extract_seed_colors` finds in a picture:

```rust
use material3_color::{DynamicScheme, Hct, Platform, Role, SpecVersion, Variant};

let source = Hct::from_argb(0xff6750a4);
let (is_dark, contrast_level) = (false, 0.0);
let scheme = DynamicScheme::new(
    source,
    Variant::Expressive,
    is_dark,
    contrast_level,
    Platform::Phone,
    SpecVersion::Spec2025,
);
assert_eq!(scheme.color(Role::Primary), 0xff6850a5);
assert_eq!(scheme.color(Role::OnPrimary), 0xfffdf7ff);
```

Colours are ARGB numbers, which the constructors of schemes and palettes take as opaque.

This is a port of the Kotlin version of Google's Material Color Utilities.

Part of [material3](https://crates.io/crates/material3), a user interface library with all components of
Material 3 Expressive.
