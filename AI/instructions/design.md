# Design

Use [Wiz UI](../../crates/wiz-ui/src/lib.rs) for the shared egui palette, input height, text fields and indeterminate scan feedback. Verify changes in each affected app. Keep app-specific workflows and layouts with the app.

### Settings

Apps with settings use the layout in [Wiz UI settings](../../crates/wiz-ui/src/settings.rs): a sidebar of pages with a search box at its top, and the selected page beside it. Name pages by the job they cover, such as **Search sources** or **Launch and startup**, and give each page keywords for the settings it holds so search finds them. Group related controls in a settings card with a short description. Record key combinations with the shortcut recorder: the user clicks the field and presses the keys, and Escape keeps the current combination. Suspend a global shortcut while recording it. Apply a change right away when it is safe to; otherwise put one clearly labelled save action below the pages and say what it saves.

Lead with the user's current task. Show progress when a scan or transfer takes time, give errors actionable context, and keep recovery actions reachable. For destructive filesystem actions, make the target and consequence clear before confirmation and describe the outcome afterward. Keep keyboard navigation, focus states, readable contrast and native scaling in the review.

Use each product's public Wiz name consistently across UI, metadata and support links. Put platform-specific install options and commands next to the correct operating system. Verify installers, portable downloads, version labels and checksum links against the actual release. Link BatchRouter attribution to [batchrouter.com](https://batchrouter.com).

## Product sites and READMEs

Use the same reading order across products. Start each README with its public name, the job it does, BatchRouter attribution, and links to the product site and downloads or source. Use these second-level headings in order.

1. **Install** gives one usable terminal command for each supported OS. Name the shell or package manager it requires, what gets installed, and how to verify the result. A developer workspace or site should explain how to obtain or run its own source.
2. **Quick start** takes the reader from installed software to one useful result with real paths and the actual executable name.
3. **Features** explains the supported jobs and links to the detailed references and format or OS limitations.
4. **Research and benchmarks** links the design question to the evidence used to make the decision. Include the input, metric, machine, comparison and raw data when available. Describe analyses, functional checks and measured benchmarks in their own terms.
5. **Build from source** gives supported toolchain versions, native prerequisites, the build command and the repository's verification command.
6. **The Wiz family** explains where this product fits and links to StartWiz, CoreWiz and BatchRouter as applicable.
7. **License** identifies the project's license and any bundled third-party notices.

Keep established anchors and detailed product guides accessible. Describe each product in its own words. ZipWiz's public executable is `zwz`; the name of the product and Git repository is ZipWiz.

Use `--wiz-font` for text and controls and `--wiz-mono` for commands and aligned numeric data. The shared stylesheet loads the bundled Inter variable font and defines a system fallback. Body text starts at 1rem with a 1.6 line height. Headings use weight 680 and a compact 1.08 line height.

Use `--wiz-width` and `--wiz-gutter` for a centered content width up to 76rem and consistent page edges. Keep each product's mark and palette. The shared palette uses blue for CoreWiz and McpWiz, warm gold for StartWiz, mint for SpaceWiz and SearchWiz, amber for CopyWiz, and aquamarine on dark teal for ZipWiz. Test the actual desktop and phone layouts, zoom, keyboard navigation and readable contrast. For applications, use screenshots from a working build.

Expose the relevant how-it-works guide, source, limitations, installation commands and study on each product site. Link benchmark summaries to settings, hardware, workload, executable versions, checks and raw receipts. When the evidence comes from a historic version, label it accordingly. Publish download and package manager links when their targets resolve and their checksums match.

## Shared public navigation

The [presentation sources](../../presentation/) define the static header, footer, stylesheet and [local Inter asset](../../presentation/fonts/SOURCE.md). The header links the product mark to its home, Wiz tools to the StartWiz catalog, and Docs and GitHub to product resources. Its highlighted action opens the product's install, download or workspace setup section. The footer connects the seven public projects and includes BatchRouter attribution, project links and the site's sitemap.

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

Commit each product's generated HTML and `assets/wiz-shell.css`, `assets/wiz-inter.woff2` and `assets/Inter-LICENSE.txt` in its owning repository. StartWiz keeps the generated files in `src/` and copies them into the published artifact during its build. Sites serve their own copies with plain HTML and CSS. Edit the CoreWiz sources when changing the shared navigation and run `--check` to detect drift.
