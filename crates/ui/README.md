# material3-ui

The toolkit below [material3](https://crates.io/crates/material3), which is what applications should use:
composition, layout, input, animation and text.

An interface is a function of state that is called again when the state changes. Its calls are matched with a
tree that stays, so only differences cost anything, and values that are only needed for layout or drawing do
not call the function at all.

This package knows nothing about any design system or about windows: a `Root` takes events and produces a
`Scene`.
