# Design

Use [Wiz UI](https://github.com/BatchRouter/DesignWiz/blob/dev/crates/wiz-ui/src/lib.rs) for the shared egui palette, input height, text fields and indeterminate scan feedback. Verify changes in each affected app. Keep app-specific workflows and layouts with the app.

Lead with the user's current task. Show progress when a scan or transfer takes time, give errors actionable context, and keep recovery actions reachable. For destructive filesystem actions, make the target and consequence clear before confirmation and describe the outcome afterward. Keep keyboard navigation, focus states, readable contrast and native scaling in the review.

Use each product's public Wiz name consistently across UI, metadata and support links. Put platform-specific install options and commands next to the correct operating system. Verify installers, portable downloads, version labels and checksum links against the actual release. Link BatchRouter attribution to [batchrouter.com](https://batchrouter.com).

### App header, icons and colours

Every Wiz desktop app opens with the [shared header](https://github.com/BatchRouter/DesignWiz/blob/dev/crates/wiz-ui/src/header.rs): the product mark and name on the left, then the app's view tabs or primary actions, and its secondary actions and menus on the right. Call `wiz_ui::configure_product` with the app's `Product` at startup so the header, buttons and scan feedback use that product's palette and the sites' Inter typeface ([fonts](https://github.com/BatchRouter/DesignWiz/blob/dev/crates/wiz-ui/src/fonts.rs)). Set emphasis with `wiz_ui::fonts::weight` (regular 400, labels 600, headings 680, product name 740) rather than egui's `strong()`, which only changes colour. The header matches the site header: page background with a line below, the 32 point site mark and the product name at 18 points and weight 740. The [palette tokens](https://github.com/BatchRouter/DesignWiz/blob/dev/crates/wiz-ui/src/palette.rs) match the websites' `data-wiz-product` colours in `presentation/wiz-shell.css`, and a test fails when they drift apart.

Open every window with `wiz_ui::start::run` or `wiz_ui::start::open`. A window opened with `eframe::run_native` does not appear on a Windows without a graphics driver.

Use `wiz_ui::Button` for header and toolbar actions: **primary** for the one main action (accent fill), **secondary** for other actions, **quiet** for low-emphasis actions and menus, and **tab** for view switches. Give each button an icon and a label; icon-only buttons are for familiar controls such as Back or Close, and their label becomes the tooltip. Draw icons from the [shared set](https://github.com/BatchRouter/DesignWiz/blob/dev/crates/wiz-ui/src/icons.rs) rather than per-app drawings: one 24-unit grid, one stroke weight, outlined, with at most one part in the detail colour. Add a missing icon to the shared set.

Use the multicolor Wiz Sunset product artwork for the app header, launcher, installer, README, catalog and site favicon. Draw desktop header marks with `wiz_ui::mark` and install the matching PNG, ICO or ICNS for platform packaging. The artwork keeps its own colors when a user changes the app palette. Use the [canonical 32-unit SVG marks](https://github.com/BatchRouter/DesignWiz/tree/v0.5.0/marks) and the [DesignWiz v0.5.0 downloads](https://github.com/BatchRouter/DesignWiz/releases/tag/v0.5.0).

## Selection controls and spacing

Use the [DesignWiz gallery](https://github.com/BatchRouter/DesignWiz) to review product colours and interaction states. Desktop components are in its `crates/wiz-ui`, next to their HTML equivalents. Both take their colors and sizes from `tokens.json`.

Use `wiz_ui::checkbox` for independent choices, `radio_value` for one choice in a group and `switch` for a setting that takes effect immediately. In fixed layouts use `switch_at` with a full-width hit area. Use `wiz_ui::Slider` for a level: its track always shows the whole length. Add `unit` when the exact number matters, and `origin` for a balance that starts in the middle. Keep labels clickable, keep focus visible and check both keyboard and pointer activation. Use `wiz_ui::CONTROL_HEIGHT` for 32-point rows and `wiz_ui::metrics` for 8-point label gaps, 12-point action padding, 16-point card padding and 24-point section gaps.

## Product sites and READMEs

Use the same reading order across products. Open each product and package README with a centered 96 × 96 product mark, centered public name, and a centered one-line benefit. Give the mark empty alternative text when the adjacent heading identifies it. Follow the introduction with the shortest verified install command. Name its platform above the command. Give web projects a direct open or local run step. Put the site, BatchRouter credit and deeper guides after the first command. Keep the following sections in this reading order where applicable.

1. **Install** gives one usable terminal command for each supported OS. Name the shell or package manager it requires, what gets installed, and how to verify the result. A developer workspace or site should explain how to obtain or run its own source.
2. **Quick start** takes the reader from installed software to one useful result with real paths and the actual executable name.
3. **Features** explains the supported jobs and links to the detailed references and format or OS limitations.
4. **Research and benchmarks** links the design question to the evidence used to make the decision. Include the input, metric, machine, comparison and raw data when available. Describe analyses, functional checks and measured benchmarks in their own terms.
5. **Build from source** gives supported toolchain versions, native prerequisites, the build command and the repository's verification command.
6. **The Wiz family** explains where this product fits and links to StartWiz, CoreWiz and BatchRouter as applicable.
7. **License** identifies the project's license and any bundled third-party notices.

Keep established anchors and detailed product guides accessible. Describe each product in its own words. ZipWiz's public executable is `zwz`; the name of the product and Git repository is ZipWiz.

Use `--wiz-font` for text and controls and `--wiz-mono` for commands and aligned numeric data. The shared stylesheet loads the bundled Inter variable font and defines a system fallback. Body text starts at 1rem with a 1.6 line height. Headings use weight 680 and a compact 1.08 line height.

Use `--wiz-width` and `--wiz-gutter` for a centered content width up to 76rem and consistent page edges. Keep each product's mark and purple-free palette. The shared stylesheet defines the exact tokens. Test the actual desktop and phone layouts, zoom, keyboard navigation and readable contrast. For applications, use screenshots from a working build.

Expose the relevant how-it-works guide, source, limitations, installation commands and study on each product site. Link benchmark summaries to settings, hardware, workload, executable versions, checks and raw receipts. When the evidence comes from a historic version, label it accordingly. Publish download and package manager links when their targets resolve and their checksums match.

## Shared public navigation

The [presentation sources](../../presentation/) define the static header, footer, stylesheet and [local Inter asset](../../presentation/fonts/SOURCE.md). The header links the product mark to its home, Wiz tools to the StartWiz catalog, and Docs and GitHub to product resources. Its highlighted action opens the product's install, download or workspace setup section. The footer connects the public projects and includes BatchRouter attribution, project links and the site's sitemap.

Place the header markers directly after the page's opening body tag. Place the footer markers after its main content. Write each marker on its own line with matching indentation.

```html
<!-- wiz:header -->
<!-- /wiz:header -->
<main id="main" tabindex="-1">
  <!-- Page content -->
</main>
<!-- wiz:footer -->
<!-- /wiz:footer -->
```

Give the main landmark a unique ID and `tabindex="-1"` so the first keyboard link can focus it. Keep product section navigation and established anchors inside the page content. The sync script writes the stylesheet link before the closing head tag and resolves paths to the product home, mark, installation section and sitemap from each page. Preserve the marker blocks in each authored page. Archived research evidence stays outside the shared shell's marker blocks and is preserved byte for byte.

From CoreWiz, run the standard-library Python script and its checks. The default workspace is the `projects/` directory created by `node scripts/bootstrap.mjs`. For sibling checkouts, pass `--workspace ..`. Add one or more exact project names to synchronize only those repositories.

```sh
python scripts/sync-presentation.py
python scripts/sync-presentation.py --check
python -B -m unittest discover -s presentation -p "test_*.py"
```

Commit each product's generated HTML and `assets/wiz-shell.css`, `assets/wiz-inter.woff2` and `assets/Inter-LICENSE.txt` in its owning repository. The script also installs the canonical product marks from [presentation/marks](../../presentation/marks/) where available. StartWiz keeps the generated files in `src/` and copies them into the published artifact during its build. DocWiz uses the shared assets and generates the navigation needed by its guide search. Edit the CoreWiz sources when changing the shared navigation and run `--check` to detect drift.

## Desktop settings

Use `wiz_ui::settings::settings_view` for every desktop settings surface. Keep the sidebar on the left with short page names. Give each page a stable ID and searchable keywords for every control, including common synonyms such as “hotkey” and “shortcut”. Group related controls with `settings_card`. Use the product palette and Inter from `configure_product`.

Offer the shared palette under Appearance. `configure_product` loads the per-user ShellWiz override and refreshes it while the app runs. Palette selection changes UI colors across apps, while each app retains its own product name, mark and workflows. A missing override or the explicit default setting uses each product's palette. The preference is stored in `theme.txt` under `%LOCALAPPDATA%\ShellWiz` on Windows, `~/Library/Application Support/ShellWiz` on macOS, and `$XDG_CONFIG_HOME/shellwiz` or `~/.config/shellwiz` on Linux.

The same call follows `look.txt` beside it. It can hold the lines `light`, `contrast` and `accent rrggbb`. Without them the look is dark, with the colors of the product. Apps draw with `wiz_ui::palette(ctx)` and need nothing else for the light look: use its `danger` and `warning` instead of the constants, `strong()` for what stands out most, and no fixed colors except on pictures. Every text color has a contrast of at least 4.5 to 1 on every background, and 7 to 1 on the ordinary ones in high contrast. A test checks that for all products and for many own colors.

Read the current selection with `wiz_ui::theme::selected(ctx)`. Call `theme::write(Some(product))` to save a shared palette or `theme::write(None)` to restore app defaults. After a successful write, use `theme::apply(ctx, fallback, selected)` to update the current view immediately. Keep the previous selection and show an actionable error if saving fails. Custom drawing should use `wiz_ui::palette(ctx)` when the context is available, or `theme::current(fallback)` on the context's UI thread. Use `configure_product_local` when a test or preview needs a fixed palette.

Offer a visible Settings action and Ctrl+, (Command+, on Mac). While open, route Ctrl+F or Command+F to the settings search. Keep focus in the dialog and suspend competing application shortcuts. Keep everyday options first and put tuning controls under Advanced. Explain the effect of changes, indicate when they apply and show failures without discarding the user's choices.

Check keyboard and pointer navigation, empty results, clearing a filter, the narrowest supported window, scrolling and persistence after relaunch. Use an isolated profile for tests.

The [DesignWiz settings example](https://github.com/BatchRouter/DesignWiz#quick-start) shows how the sidebar, search and grouped cards work in HTML. Its palette picker and gallery swatches stay in sync within the preview.

## Product identity checks

Use the [icon gallery](https://batchrouter.github.io/DesignWiz/#marks) to check silhouettes at 16, 32 and 48 pixels. Publish the matching SVG locally in each project. Keep README marks at `.github/wiz-mark.svg` and link to that copy from nested package READMEs. Use the same SVG in the site header and favicon. Sync the three standalone preview sites explicitly with `python scripts/sync-presentation.py --workspace .. ShellWiz FileWiz KeyWiz`.

Import changed SVGs from the matching DesignWiz checkout. The importer also stages CoreWiz's site assets, previews and lossless 16, 32, 64, 128 and 256 pixel desktop textures. The desktop runtime picks the smallest texture that fits the mark's physical display size within the renderer's texture limit.

```sh
python scripts/sync-product-marks.py --design ../DesignWiz --browser /path/to/chromium
python scripts/sync-product-marks.py --design ../DesignWiz --browser /path/to/chromium --check
```

Install Pillow for the raster import and use the same Chromium and Pillow versions when comparing PNG bytes. The two CoreWiz preview images are rendered from the [HTML templates](../../presentation/cards/) using the imported mark and bundled Inter. Use `--svg-only` to synchronize or check the SVG copies without raster tools.

Show the desktop workflow near the top of each desktop product site. Use a clean capture with demonstration files or an explicitly labeled illustration accurate to the current controls. Keep the primary action and image accessible at 360px. Link graphs to the workload, units and source measurements. Retain unfavorable results and identify older builds.

Leave visible space between the last panel and the footer. For a closing panel outside the section layout, use `padding-block-end: clamp(2.625rem, 6vw, 5rem)` on its wrapper. Check the actual layout at 320, 360, 768 and 1400 pixels. Refresh wide and compact captures from the reviewed build with sample data. Keep full-size links and describe what the user can see in the alt text.

Run `node scripts/check-layout.mjs` with Node.js, `playwright-core` and Chromium available. Set `CHROMIUM_PATH` to an installed browser executable if needed. Pass product names to limit a run, for example `node scripts/check-layout.mjs ZipWiz SpaceWiz`. It checks the public Pages sites by default. To check a local server with the same project paths, set `WIZ_SITE_ROOT` to its root URL.

The organization homepage uses BatchRouter branding. Run `node scripts/check-layout.mjs directory` to check the two visible links to BatchRouter and StartWiz at each width. Product sites use the shared Wiz header, footer and font.
