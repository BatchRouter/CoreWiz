# Changed libraries

## winit

A copy of [winit](https://github.com/rust-windowing/winit) 0.30.13 from [crates.io](https://crates.io/crates/winit/0.30.13) without its documents, examples and tests. The Apache 2.0 license is in [winit/LICENSE](winit/LICENSE).

There is one change, in `src/platform_impl/linux/x11/window.rs`. When the scale of the screen changes on Linux with X11, a window now keeps the new scale. The original forgets it until the window is moved, so the window gets the new size and its content keeps the old one. Moving the window then changes its size a second time. The newest winit still has the problem.

An app uses the copy with this in its `Cargo.toml`, with the same `rev` as for `wiz-ui`:

```toml
[patch.crates-io]
winit = { git = "https://github.com/BatchRouter/CoreWiz", rev = "..." }
```

Remove the copy when a winit release has the fix and egui uses that release.
