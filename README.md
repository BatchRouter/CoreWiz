# CoreWiz

CoreWiz is the Rust library and development workspace for the Wiz suite from [BatchRouter](https://batchrouter.com). It supplies desktop controls, mount handling, shared design guidance and the research behind CopyWiz and ZipWiz.

[Developer website](https://batchrouter.github.io/CoreWiz/) Â· [Source packages](https://github.com/BatchRouter/CoreWiz/releases) Â· [Get the apps](https://batchrouter.github.io/StartWiz/)

<a id="set-up-the-workspace"></a>

## Install

To install a Wiz application, choose it in [StartWiz](https://batchrouter.github.io/StartWiz/). For the development workspace, use Git and Node.js 22 or later. Run this line from the parent directory where you want the checkout. It works in PowerShell 7, Bash and zsh on Windows, Linux and macOS.

```sh
git clone https://github.com/BatchRouter/CoreWiz.git && node CoreWiz/scripts/bootstrap.mjs
```

The root Cargo workspace builds the shared Rust crates in `crates/`. Bootstrap clones each application under `projects/` with its own Git history and release process. [Repository inventory](repositories.json)

## Quick start

From the CoreWiz checkout, pass product names to clone a subset, or ask bootstrap to update eligible checkouts.

```sh
node scripts/bootstrap.mjs CopyWiz ZipWiz
node scripts/bootstrap.mjs --update
```

Update mode fast-forwards clean `dev` checkouts tracking `origin/dev` and reports any that need attention. You can run the command again after a failed clone.

<a id="use-the-shared-crates"></a>

## Features

Add the crates you need at a reviewed CoreWiz revision. Both crates below are version 0.1.0.

```toml
[dependencies]
wiz-ui = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "e28436fcc2e226fb1561e2c6e492fb004a4aa8f3" }
wiz-mounts = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "e28436fcc2e226fb1561e2c6e492fb004a4aa8f3" }
```

Call `wiz_ui::configure` once when creating the app's egui context. Use the shared palette and `CONTROL_HEIGHT` for built-in widgets, `text_edit` for single-line input, and `activity_bar` when a scan has no known total.

Use `wiz_mounts::decode_mount_field` for byte-preserving decoding of Linux mountinfo fields. Use `is_network_linux_mount` with the raw Linux source field or `is_network_filesystem` with a Unix filesystem type.

Each [GitHub release](https://github.com/BatchRouter/CoreWiz/releases) supplies both Cargo source packages and a `SHA256SUMS` manifest. Cargo consumers can use the Git revision directly.

The workspace also carries instructions for product websites, README structure, accessibility, packaging and release verification. [Suite design guidance](AI/instructions/design.md) Â· [Development and releases](AI/instructions/README.md)

## Research and benchmarks

CopyWiz investigated how allocation, concurrency and storage affect file copies. The study collects original engineering notes and historical Windows measurements. With the same 18,573-file tree, CopyWiz had the lower median time to process exit on SSD to HDD, and robocopy had the lower median on NVMe. [File-copy study](research/copywiz/README.md) Â· [Technical report (PDF)](research/copywiz/copywiz-file-copy-study.pdf) Â· [Published medians](research/copywiz/windows-baseline.csv)

ZipWiz compared existing compressors and file layouts. The study includes Rust experiments, fixture identities, settings and raw benchmark records used to choose which ideas to implement. [Compression study](research/zipwiz/README.md) Â· [Benchmark method](research/zipwiz/benchmark.md) Â· [Experimental results](research/zipwiz/combinations/) Â· [Product plan](research/zipwiz/product-plan.md)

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
| [SearchWiz](https://github.com/BatchRouter/SearchWiz) | Index and search local file names |
| [CopyWiz](https://github.com/BatchRouter/CopyWiz) | Copy and verify large file transfers |
| [SpaceWiz](https://github.com/BatchRouter/SpaceWiz) | Explore disk usage and review cleanup |
| [ZipWiz](https://github.com/BatchRouter/ZipWiz) | Create, inspect, verify, and extract lossless archives |
| [McpWiz](https://github.com/BatchRouter/McpWiz) | Use the Wiz command-line tools from an MCP client in a selected folder |
| [StartWiz](https://github.com/BatchRouter/StartWiz) | Browse the Wiz tools and their installers |

[Installer portal](https://batchrouter.github.io/StartWiz/) Â· [BatchRouter](https://batchrouter.com)

## License

CoreWiz is licensed under Apache License 2.0. [License](LICENSE) Â· [Wiz UI notice](crates/wiz-ui/NOTICE) Â· [Wiz Mounts notice](crates/wiz-mounts/NOTICE)
