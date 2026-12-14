# DesignWiz

Open `presentation/designwiz/index.html` in a CoreWiz checkout to try the controls in all 14 product palettes. CoreWiz owns the desktop controls in `crates/wiz-ui` and the dependency-free web package in `presentation/designwiz`. The two packages share the same spacing scale and product colours.

## Use the Rust components

For local development, point the app's Cargo dependency at `crates/wiz-ui` in this checkout, or unpack the local `.crate` and point the dependency at the extracted directory. When the changes are available upstream, pin the app to a reviewed revision of CoreWiz. Call `wiz_ui::configure_product` once when creating the app's egui context. Keep the values below in the app's state.

```rust
fn preferences(ui: &mut egui::Ui, include_hidden: &mut bool, left: &mut bool, date: &mut bool) {
    wiz_ui::checkbox(ui, include_hidden, "Include hidden items");
    ui.horizontal(|ui| {
        wiz_ui::radio_value(ui, left, true, "Left");
        wiz_ui::radio_value(ui, left, false, "Center");
    });
    if wiz_ui::switch(ui, date, "Show date").changed() {
        // Apply the new setting here.
    }
}
```

Checkboxes accept independent choices. Radios share a single value within each group. Switches apply immediately. Each control accepts clicks on its label and exposes its state to assistive technology. Use `switch_at` for a trailing switch in a fixed row. Give repeated labels distinct UI ID scopes.

Use 18-point marks and 34 × 18 switches in rows at least 32 points high. Leave 8 points between a mark and its label, 16 inside a card and 24 between sections. Use the `wiz_ui::metrics` constants and let the renderer scale logical sizes for the display.

## Use the stylesheet

Load `@batchrouter/designwiz/designwiz.css` through your bundler, or serve `designwiz.css` directly and link to it from HTML. Place the theme class and product key on the root of your application or a containing element.

```html
<section class="wiz-chrome" data-wiz-product="spacewiz">
  <div class="wiz-panel">
    <label class="wiz-choice">
      <input type="checkbox" class="wiz-check" checked>
      Show folder sizes
    </label>
    <button class="wiz-button wiz-button--primary">Apply</button>
  </div>
</section>
```

- **Palettes** use `--wiz-chrome-*` tokens. With no product key, `wiz-chrome` uses CoreWiz. Product keys are lowercase names such as `spacewiz` and `docwiz`.
- **Controls** use `wiz-check`, `wiz-radio`, `wiz-switch`, `wiz-field` and `wiz-button`. Add `role="switch"` to switches, and label all controls.
- **Mixed state** uses the native checkbox `indeterminate` DOM property. Checking the demo's **All folders** control updates its children.
- **Layout and type** use `--wiz-space-1` through `--wiz-space-9`, `--wiz-type-*` and `--wiz-control-height`.
- **Fonts** use an Inter-first system stack. The repo preview loads local Inter. The CSS package does not embed a font.

## Build local packages

From CoreWiz, run `cargo test --locked --workspace` and `cargo package --locked -p wiz-ui`. Cargo places the verified archive in the package folder under its configured target directory.

From `presentation/designwiz`, run `npm test` and `npm pack --ignore-scripts`. Install the resulting tarball into a web project with `npm install ./batchrouter-designwiz-0.1.0.tgz`. The gallery stays in CoreWiz. The npm package ships the stylesheet, this guide and the license files.
