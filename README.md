# CoreWiz

CoreWiz is the Rust library and development workspace for the Wiz desktop tools from [BatchRouter](https://batchrouter.com). SpaceWiz and SearchWiz share its desktop controls and mount handling.

## Wiz projects

| Project | Purpose |
| --- | --- |
| [SearchWiz](https://github.com/BatchRouter/SearchWiz) | Index and search local file names |
| [CopyWiz](https://github.com/BatchRouter/CopyWiz) | Copy and verify large file transfers |
| [SpaceWiz](https://github.com/BatchRouter/SpaceWiz) | Explore disk usage and review cleanup |
| [ZipWiz](https://github.com/BatchRouter/ZipWiz) | Create, inspect, verify, and extract lossless archives |
| [StartWiz](https://github.com/BatchRouter/StartWiz) | Browse the Wiz tools and their installers |

## Set up the workspace

Use Git and Node.js 22 or later. The root Cargo workspace builds the shared Rust crates under `crates/`. Each app remains a separate Git checkout with its own build and release steps under `projects/`.

```sh
git clone https://github.com/BatchRouter/CoreWiz.git
cd CoreWiz
node scripts/bootstrap.mjs
```

Pass one or more project names to clone a subset. Run `node scripts/bootstrap.mjs --update` to also fast-forward clean `dev` checkouts that track `origin/dev` and have no local commits. The default run leaves existing checkouts as found. Both modes report conflicting folders and origins, and can be run again after a failed clone. See [the repository inventory](repositories.json) for canonical GitHub paths.

## Use the shared crates

Add the crates you need at a reviewed CoreWiz revision. Both crates below are version 0.1.0.

```toml
[dependencies]
wiz-ui = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "e28436fcc2e226fb1561e2c6e492fb004a4aa8f3" }
wiz-mounts = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "e28436fcc2e226fb1561e2c6e492fb004a4aa8f3" }
```

Call `wiz_ui::configure` once when creating the app's egui context. Use the shared palette and `CONTROL_HEIGHT` for built-in widgets, `text_edit` for single-line input, and `activity_bar` when a scan has no known total.

Use `wiz_mounts::decode_mount_field` for byte-preserving decoding of Linux mountinfo fields. Use `is_network_linux_mount` with the raw Linux source field or `is_network_filesystem` with a Unix filesystem type.

Each [GitHub release](https://github.com/BatchRouter/CoreWiz/releases) supplies both Cargo source packages and a `SHA256SUMS` manifest. Cargo consumers can use the Git revision directly.

## Work on CoreWiz

Use Rust 1.92 or later with rustfmt and Clippy. Run these checks from the workspace root.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo package --locked --workspace
node --test scripts/bootstrap.test.mjs
```

Open development PRs against `dev`. See the [Wiz suite Fleet checklist](.fleet/wiz-suite.md) for migration and release progress. Follow the [shared design, development and release instructions](AI/instructions/README.md) for cross-project work and promotion to `main`.

CoreWiz is licensed under [Apache License 2.0](LICENSE). See the [Wiz UI notice](crates/wiz-ui/NOTICE) and [Wiz Mounts notice](crates/wiz-mounts/NOTICE) for source attribution.
