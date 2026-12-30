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

For a specific version, use the [installer collection guide](https://github.com/BatchRouter/ExeWiz/blob/dev/scripts/ewz/README.md#build-a-versioned-installer-collection) in ExeWiz. It covers 136 releases across 20 projects. The [release ledger](https://github.com/BatchRouter/ExeWiz/blob/dev/docs/ewz-coverage.md) shows which installers are already public.

[Website](https://batchrouter.github.io/CoreWiz/) · [Downloads](https://batchrouter.github.io/StartWiz/#downloads) · [Docs](https://github.com/BatchRouter/CoreWiz/tree/dev/AI/instructions) · [Contribute](CONTRIBUTING.md)

![CoreWiz layout with Rust libraries under crates and independent app checkouts under projects.](docs/media/readme.png)

The Cargo workspace builds two libraries in `crates/`, `wiz-mounts` (mount handling) and `wiz-base` (desktop helpers). The shared controls, `wiz-ui`, are in [DesignWiz](https://github.com/BatchRouter/DesignWiz#build-a-desktop-app). Bootstrap places apps such as CopyWiz and ZipWiz in independent Git checkouts under `projects/`. [Repository inventory](repositories.json)

## Quick start

Run `node scripts/bootstrap.mjs TaskWiz` to check out the process monitor in `projects/TaskWiz`. After installing it, run `twz` in an interactive terminal or `twz desktop` to open a window. The `taskwiz` binary accepts the same commands. [TaskWiz command reference](https://batchrouter.github.io/DocWiz/taskwiz/)

The [inventory](repositories.json) includes preview projects and apps with their own websites. To work on the terminal, notes and file menus, run `node scripts/bootstrap.mjs TermWiz NoteWiz ContextWiz`.

To see shared controls update as you edit them, check out DesignWiz with `node scripts/bootstrap.mjs DesignWiz` and run `python3 scripts/live.py DesignWiz --from projects`. See [live mode](AI/instructions/live.md) for Windows commands, safe sample data and how to restart a window.

From the CoreWiz checkout, pass product names to clone just the checkouts you need. If the bootstrap already ran, it reuses the existing checkouts.

```sh
node scripts/bootstrap.mjs CopyWiz ZipWiz
git -C projects/CopyWiz rev-parse --abbrev-ref HEAD
```

A fresh CopyWiz checkout prints `dev`. The [CopyWiz source build guide](https://github.com/BatchRouter/CopyWiz#build-from-source) has the next steps for compiling that app. Run `node scripts/bootstrap.mjs --update` to fast-forward clean `dev` checkouts tracking `origin/dev`. Bootstrap reports any checkouts that need attention.

<a id="use-the-shared-crates"></a>

## Features

CoreWiz 0.4.3 fixes a Windows file move in `wiz_base::save::rename_new`. A NUL in either path now returns `InvalidInput` and leaves both names untouched. Earlier Windows builds could move the file using just the text before the NUL. The 0.4.0 Rust API is unchanged. Pin both libraries to the same reviewed CoreWiz tag when building an app.

```toml
[dependencies]
wiz-base = { git = "https://github.com/BatchRouter/CoreWiz.git", tag = "v0.4.3" }
wiz-mounts = { git = "https://github.com/BatchRouter/CoreWiz.git", tag = "v0.4.3" }
```

The window, colors, buttons and settings pages of the Wiz apps come from `wiz-ui` in [DesignWiz](https://github.com/BatchRouter/DesignWiz#build-a-desktop-app). It was in this repository until December 2026. An app that asks for an older CoreWiz revision still builds. To update it, take `wiz-ui` and the changed `winit` from DesignWiz.

Open the [native mount field inspector](examples/desktop/README.md) to try `wiz-mounts` in a window or run the same check from a terminal. The example accepts sample text without connecting to a share.

Use `wiz_mounts::decode_mount_field` for byte-preserving decoding of Linux mountinfo fields. Use `is_network_linux_mount` with the raw Linux source field or `is_network_filesystem` with a Unix filesystem type.

Use `wiz_base` for helpers that several apps need: `size::size` for byte counts, `reveal::folder` and `reveal::file` for the system's file manager, `folders::base` for settings folders, `save::replace` and `save::create` for files that are written whole, `save::through_link_with` for a file that a link may point at, `save::persist_new` and `save::rename_new` to give a new name without replacing anything, `json_text::escape_controls` for JSON and `terminal::escape` and `terminal::quoted` for text printed to a terminal, and `windows_apps` for the Windows shell. It has no GUI dependency. Take it from a Git revision; releases do not attach its source package yet.

Each [GitHub release](https://github.com/BatchRouter/CoreWiz/releases) includes the mounting library source archive, the offline viewer and checksums. For 0.4.3, compare `wiz-mounts-0.4.3.crate` and `CoreWiz-Setup.ewz` with `SHA256SUMS` before opening them.

The workspace also carries instructions for product websites, README structure, accessibility, packaging and release verification. [Suite design guidance](AI/instructions/design.md) · [Development and releases](AI/instructions/README.md)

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
| [TermWiz](https://batchrouter.github.io/TermWiz/) | Run shells in tabs and split panes |
| [NoteWiz](https://batchrouter.github.io/NoteWiz/) | Write Markdown notes offline and follow links between them |
| [ContextWiz](https://batchrouter.github.io/ContextWiz/) | Design and test file menus for compatible apps |

[Installer catalog](https://batchrouter.github.io/StartWiz/) · [Wiz manuals](https://batchrouter.github.io/DocWiz/) · [BatchRouter](https://batchrouter.com)

## License

CoreWiz is licensed under Apache License 2.0. [License](LICENSE) · [Wiz Mounts notice](crates/wiz-mounts/NOTICE) · [Wiz Base notice](crates/wiz-base/NOTICE)

The developer site bundles Inter under the [SIL Open Font License 1.1](presentation/fonts/Inter-LICENSE.txt).
