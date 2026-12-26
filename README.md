<p align="center">
  <img src=".github/wiz-mark.svg" width="96" height="96" alt="">
</p>

<h1 align="center">CoreWiz</h1>

<p align="center">Set up one workspace for the Wiz suite, its shared Rust crates, and reproducible research.</p>

<a id="set-up-the-workspace"></a>

## Install

Use Git and Node.js 22 or later. Run this line from the parent directory where you want the checkout. It works in PowerShell 7, Bash and zsh on Windows, Linux and macOS.

```sh
git clone https://github.com/BatchRouter/CoreWiz.git && node CoreWiz/scripts/bootstrap.mjs
```

In Windows PowerShell 5.1, run the two commands on separate lines. Run the second after the clone succeeds.

```powershell
git clone https://github.com/BatchRouter/CoreWiz.git
node CoreWiz/scripts/bootstrap.mjs
```

Find the installer for each app in [StartWiz](https://batchrouter.github.io/StartWiz/) and its commands and examples in [DocWiz](https://batchrouter.github.io/DocWiz/).

For a specific version, use the [installer collection guide](scripts/ewz/README.md#build-a-versioned-installer-collection). It covers 136 releases across 20 projects. The [release ledger](docs/ewz-coverage.md) shows which installers are already public.

[Website](https://batchrouter.github.io/CoreWiz/) · [Downloads](https://batchrouter.github.io/StartWiz/#downloads) · [Docs](https://github.com/BatchRouter/CoreWiz/tree/dev/AI/instructions) · [Contribute](CONTRIBUTING.md)

![CoreWiz layout with Rust libraries under crates and independent app checkouts under projects.](docs/media/readme.png)

The Cargo workspace builds three libraries in `crates/`, `wiz-ui` (shared controls), `wiz-mounts` (mount handling) and `wiz-base` (desktop helpers). Bootstrap places apps such as CopyWiz and ZipWiz in independent Git checkouts under `projects/`. [Repository inventory](repositories.json)

## Quick start

Run `node scripts/bootstrap.mjs TaskWiz` to check out the process monitor in `projects/TaskWiz`. After installing it, run `twz` in an interactive terminal or `twz desktop` to open a window. The `taskwiz` binary accepts the same commands. [TaskWiz command reference](https://batchrouter.github.io/DocWiz/taskwiz/)

The workspace also includes eight preview projects. Run `node scripts/bootstrap.mjs ShellWiz FileWiz KeyWiz DesignWiz ExeWiz StoreWiz BootWiz SortWiz` to check out their independent repositories. Preview projects join the public website navigation once their sites and discovery metadata are ready.

From the CoreWiz checkout, pass product names to clone just the checkouts you need. If the bootstrap already ran, it reuses the existing checkouts.

```sh
node scripts/bootstrap.mjs CopyWiz ZipWiz
git -C projects/CopyWiz rev-parse --abbrev-ref HEAD
```

A fresh CopyWiz checkout prints `dev`. The [CopyWiz source build guide](https://github.com/BatchRouter/CopyWiz#build-from-source) has the next steps for compiling that app. Run `node scripts/bootstrap.mjs --update` to fast-forward clean `dev` checkouts tracking `origin/dev`. Bootstrap reports any checkouts that need attention.

<a id="use-the-shared-crates"></a>

## Features

Add the crates you need at a reviewed CoreWiz revision. The pinned source includes the shared Wiz icons, live ShellWiz colors and selection controls. [Source packages and checksums](https://github.com/BatchRouter/CoreWiz/releases)

```toml
[dependencies]
wiz-ui = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "644f46b7a3f4a6aa39bbd5dde27a706d24b1649c" }
wiz-mounts = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "644f46b7a3f4a6aa39bbd5dde27a706d24b1649c" }
```

Call `wiz_ui::configure_product` when creating an app's egui context. Use the shared product palette, header, buttons and searchable settings view to keep controls consistent across apps. Use `text_edit` for single-line input and `activity_bar` when a scan has no known total. To replace the system title bar, create the window with `wiz_ui::frameless` and call `window()` on the app's `Header`; the header then moves and resizes the window and holds its buttons. It also shows whether the window is in use: the name, mark and buttons are quieter while another window has the focus, and the line around the window loses its trace of the accent color. Paint a line of your own with `wiz_ui::window::outline`.

Open the window with `wiz_ui::start::run` from the `window` feature. It takes what `eframe::run_native` takes and draws with OpenGL. A Windows without a graphics driver has no usable OpenGL, so there it draws with DirectX 12, which Windows can do on the processor. Animations and the blinking text cursor are off there, because each new picture takes long. If that fails too, a message tells the person to install the driver. An app that reports errors itself calls `wiz_ui::start::open`, which returns the same text without the message.

Try the [DesignWiz gallery](https://github.com/BatchRouter/DesignWiz) to compare controls across the 18 product palettes. The shared header uses the [Sunset product artwork from DesignWiz](https://batchrouter.github.io/DesignWiz/#wiz-sunset). In 0.2.0, `configure_product` follows the signed-in user's [ShellWiz](https://github.com/BatchRouter/ShellWiz) color preference. Apps use their own palettes when the user chooses app colors or has never opened ShellWiz. See the [settings and theme guide](AI/instructions/design.md#desktop-settings) for custom painting and isolated tests.

Open the [native mount field inspector](examples/desktop/README.md) to try both libraries in one window or run the same check from a terminal. The example accepts sample text without connecting to a share.

The [gallery](examples/gallery/README.md) shows the shared controls and movements in one window. `wiz_ui::motion` has helpers for showing and hiding, opening by height, moving, changing color and pressing. They all stop when the person turns animations off.

Use `wiz_mounts::decode_mount_field` for byte-preserving decoding of Linux mountinfo fields. Use `is_network_linux_mount` with the raw Linux source field or `is_network_filesystem` with a Unix filesystem type.

Use `wiz_base` for helpers that several apps need: `size::size` for byte counts, `reveal::folder` and `reveal::file` for the system's file manager, `folders::base` for settings folders, `save::replace` and `save::create` for files that are written whole, `json_text::escape_controls` for JSON printed to a terminal, and `windows_apps` for the Windows shell. It has no GUI dependency. Take it from a Git revision; releases do not attach its source package yet.

Each [GitHub release](https://github.com/BatchRouter/CoreWiz/releases) supplies the `wiz-ui` and `wiz-mounts` source packages and a `SHA256SUMS` manifest. Cargo consumers can use the Git revision directly.

The workspace also carries instructions for product websites, README structure, accessibility, packaging and release verification. [Suite design guidance](AI/instructions/design.md) · [Development and releases](AI/instructions/README.md)

CoreWiz 0.4.0 adds `Product::StoreWiz`, `Product::TaskWiz`, `Product::BootWiz`, `Product::SortWiz` and `Product::LoginWiz`. Update exhaustive matches on `wiz_ui::Product` to handle the new variants.

## Research and benchmarks

CopyWiz investigated how allocation, concurrency and storage affect file copies. The study collects original engineering notes and historical Windows measurements. In three cold-source-cache rounds on a Ryzen 5 3600 with Windows 11, the historical CopyWiz build took 28.44 s from SSD to HDD for the 18,573-file tree, compared with 42.19 s for robocopy `/MT:8`. On the NVMe route, the same profiles took 3.55 s and 2.89 s. The medians measure time to process exit. [File-copy study](research/copywiz/README.md) · [Technical report (PDF)](research/copywiz/copywiz-file-copy-study.pdf) · [Published medians](research/copywiz/windows-baseline.csv)

ZipWiz compared existing compressors and file layouts. The study includes Rust experiments, fixture identities, settings and raw benchmark records used to choose which ideas to implement. [Compression study](research/zipwiz/README.md) · [Benchmark method](research/zipwiz/benchmark.md) · [Experimental results](research/zipwiz/combinations/) · [Product plan](research/zipwiz/product-plan.md)

The suite migration record also describes the measured SearchWiz index-size and indexing-time results, including the machine, fixture and comparison used. [Suite verification](.fleet/wiz-suite.md)

<a id="work-on-corewiz"></a>

## Build from source

Use Rust 1.92 or later with rustfmt and Clippy. Run these checks from the workspace root.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo package --locked --workspace
node --test scripts/bootstrap.test.mjs
```

Open development PRs against `dev`. See the [Wiz suite Fleet checklist](.fleet/wiz-suite.md) for migration and release progress. Follow the [shared design, development and release instructions](AI/instructions/README.md) for cross-project work and promotion to `main`.

<a id="wiz-projects"></a>

## The Wiz family

| Project | Purpose |
| --- | --- |
| [SearchWiz](https://batchrouter.github.io/SearchWiz/) | Index and search local file names |
| [CopyWiz](https://batchrouter.github.io/CopyWiz/) | Copy and verify large file transfers |
| [SpaceWiz](https://batchrouter.github.io/SpaceWiz/) | Explore disk usage and review cleanup |
| [ZipWiz](https://batchrouter.github.io/ZipWiz/) | Create, inspect, verify, and extract lossless archives |
| [McpWiz](https://batchrouter.github.io/McpWiz/) | Look up Wiz guides, check available tools, and inspect a selected workspace from an MCP client |
| [StartWiz](https://batchrouter.github.io/StartWiz/) | Browse the Wiz tools and their installers |
| [DiskWiz](https://batchrouter.github.io/DiskWiz/) | Inspect disk inventories and plan GPT layouts in new image files |
| [ApiWiz](https://batchrouter.github.io/ApiWiz/) | Build HTTP requests, inspect responses and run request collections |
| [GrepWiz](https://batchrouter.github.io/GrepWiz/) | Search file contents with literal text and regular expressions |
| [HashWiz](https://batchrouter.github.io/HashWiz/) | Generate digests, verify manifests and find identical files |
| [WatchWiz](https://batchrouter.github.io/WatchWiz/) | Observe filesystem changes with notifications or polling |
| [BenchWiz](https://batchrouter.github.io/BenchWiz/) | Measure repeated commands and sequential file I/O |
| [TaskWiz](https://batchrouter.github.io/TaskWiz/) | Monitor processes, CPU, memory and I/O from the desktop or terminal |
| [DocWiz](https://batchrouter.github.io/DocWiz/) | Find usage guides and command references for the Wiz tools |
| [DesignWiz](https://batchrouter.github.io/DesignWiz/) | Try the shared web colors, icons, controls and settings |
| [FileWiz](https://batchrouter.github.io/FileWiz/) | Browse and preview files in a tabbed Windows file manager |
| [KeyWiz](https://batchrouter.github.io/KeyWiz/) | Set keyboard shortcuts for ShellWiz actions on Windows |
| [ShellWiz](https://batchrouter.github.io/ShellWiz/) | Customize the Windows taskbar and window layouts |
| [ExeWiz](https://batchrouter.github.io/ExeWiz/) | Package, run and install apps and games from an .ewz file |
| [StoreWiz](https://batchrouter.github.io/StoreWiz/) | Find, install and update apps from a public library of .ewz packages |
| [SortWiz](https://batchrouter.github.io/SortWiz/) | Sort a folder of files into folders by what is in them |
| [BootWiz](https://batchrouter.github.io/BootWiz/) | Write Linux and Windows images to USB sticks and memory cards |

[Installer catalog](https://batchrouter.github.io/StartWiz/) · [Wiz manuals](https://batchrouter.github.io/DocWiz/) · [BatchRouter](https://batchrouter.com)

## License

CoreWiz is licensed under Apache License 2.0. [License](LICENSE) · [Wiz UI notice](crates/wiz-ui/NOTICE) · [Wiz Mounts notice](crates/wiz-mounts/NOTICE) · [Wiz Base notice](crates/wiz-base/NOTICE)

The developer site bundles Inter under the [SIL Open Font License 1.1](site/assets/Inter-LICENSE.txt).
