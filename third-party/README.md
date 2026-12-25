# Changed libraries

## winit

A copy of [winit](https://github.com/rust-windowing/winit) 0.30.13 from [crates.io](https://crates.io/crates/winit/0.30.13) without its documents, examples and tests. The Apache 2.0 license is in [winit/LICENSE](winit/LICENSE).

There are two changes to winit 0.30.13.

In `src/platform_impl/linux/x11/window.rs`: when the scale of the screen changes on Linux with X11, a window now keeps the new scale. The original forgets it until the window is moved, so the window gets the new size and its content keeps the old one. Moving the window then changes its size a second time. The main branch of winit still did this on 25 December 2026.

In `src/platform_impl/linux/wayland/event_loop/mod.rs`: when a window closes on Linux with Wayland, the news that is still waiting for it goes away with it. The original looks for the closed window and the program ends. This happens when an app closes one window and opens another at the same moment. The main branch of winit already skips closed windows, but no stable release has that yet.

An app uses the copy with this in its `Cargo.toml`, with the same `rev` as for `wiz-ui`:

```toml
[patch.crates-io]
winit = { git = "https://github.com/BatchRouter/CoreWiz", rev = "..." }
```

Remove the copy when a winit release has the fixes and egui uses that release.
