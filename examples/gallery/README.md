# CoreWiz gallery

One window with every control of `wiz-ui` in every state, and every kind of movement, in each palette. Use it while changing `wiz-ui`.

```sh
cd examples/gallery
cargo run --release
```

It needs the same Linux packages as the [desktop example](../desktop/README.md). The switch for animations and the palette only count for this window.

`cargo run --release -- tile` opens one page. The names are the ones in the list on the left.

`cargo run --release -- --pictures <folder>` saves one PNG of each page into the folder and leaves. Picture tests use this; run it on a private screen.

The fixed states (under the pointer, pressed, focused) are drawn by `src/states.rs`, which gives each sample its own `egui::Context` with made-up input.
