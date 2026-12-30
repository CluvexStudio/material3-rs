# material3-locale

What user interface components have to know about 84 languages: labels, names of months and days, formats of
dates, and digits.

The labels are the translations that Google ships with Compose. Everything else comes from the Unicode CLDR.
Only languages that a program mentions become a part of it.

```rust
use material3_locale::{FA, Label};

assert_eq!(FA.label(Label::Cancel), "لغو");
assert!(FA.rtl);
```

Part of [material3](https://crates.io/crates/material3), a user interface library with all components of
Material 3 Expressive.
