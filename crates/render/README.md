# material3-render

The renderer of [material3](https://crates.io/crates/material3), which is what applications should use.

A `Scene` records drawing commands as a flat list of instanced quads. The graphics card draws it with one
small program, and `cpu` does the same without any graphics driver.

Android and Linux have OpenGL ES, which the module `gl` calls directly. That needs the least memory and no
other library. On Windows and macOS, the module `gpu` reaches Direct3D and Metal through `wgpu`.
