# Design

Use [Wiz UI](../../crates/wiz-ui/src/lib.rs) for the shared egui palette, input height, text fields and indeterminate scan feedback. Verify changes in each affected app. Keep app-specific workflows and layouts with the app.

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

Use the CopyWiz and SpaceWiz websites for the suite's type scale and navigation. The shared font stack is `Inter, ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`. Inter can be locally installed. Use the same fallbacks without requiring a third-party font service. Body text starts at 1rem with 1.6 line height. Headings use weight 680 and a compact 1.08 line height. Use monospace for commands and aligned numeric data.

Use a centered content width up to 76rem, a product mark and name in the header, visible keyboard focus, a direct route to installation and clear links to the suite and source. Derive backgrounds, interactive accents and icons from the product. CopyWiz uses amber, SpaceWiz and SearchWiz use their mint controls, and ZipWiz uses aquamarine `#57dcca` on dark teal. Test the actual desktop and phone layouts, zoom, keyboard navigation and readable contrast. For applications, use screenshots from a working build.

Expose the relevant how-it-works guide, source, limitations, installation commands and study on each product site. Link benchmark summaries to settings, hardware, workload, executable versions, checks and raw receipts. When the evidence comes from a historic version, label it accordingly. Publish download and package manager links when their targets resolve and their checksums match.
