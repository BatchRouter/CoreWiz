# Development

CoreWiz owns code used by multiple Wiz applications, the workspace bootstrap, and shared instructions. Keep app-specific storage, indexing, cleanup, copy behavior, and installer logic in the owning projects. Extract shared code when it has multiple actual consumers and a clear compatibility contract. Prefer a small public API that preserves the behavior of existing callers.

Use [Wiz Mounts](../../crates/wiz-mounts/src/lib.rs) for byte-preserving Linux mount field decoding and Unix network filesystem classification. Keep mount enumeration, root selection, platform flags and crawl boundaries in the owning app.

Use [Wiz Base](../../crates/wiz-base/src/lib.rs) for byte count text, the system's file manager, settings folders, whole-file saving, terminal-safe JSON and the Windows shell.

Use [repositories.json](../../repositories.json) for canonical repository names. Start with `node scripts/bootstrap.mjs` to clone missing projects. Pass `--update` only when a fast-forward of clean tracking `dev` checkouts is intended. Inspect `git status --short --branch` and the configured remote before editing each checkout. Use separate worktrees when changing an occupied branch.

Start McpWiz with `--root` pointing to the project folder. Use `wiz_status` to see which tools are ready, and `wiz_guide` to find instructions and public links for the Wiz projects. The default connection enables read-only workspace tasks. Configure the native tools you need and use a separate connection for write, approved HTTP or Windows desktop operations when needed. [McpWiz client setup](https://batchrouter.github.io/McpWiz/#connect) · [Tool reference](https://github.com/BatchRouter/McpWiz/blob/main/docs/tools.md)

Start a [live preview](live.md) from the exact checkout before editing an app window. Use disposable data, check the changed interaction in the rebuilt window and leave it available with the restart command. For shared UI work, open the DesignWiz gallery and a consuming app. For a website, build the local page with the DesignWiz revision pinned in the selected BuildWiz Pages workflow. Refresh it after each edit. Keep the affected manuals, product help and development notes current with the change.

Develop against the current official `dev`. Keep commits scoped to the owning repository. For a change across the library and its consumers, review and commit CoreWiz first, make the reviewed revision reachable on GitHub, and update each application's Git dependency and lockfile. Run that application's normal entry points and its locked native tests.

Build CoreWiz on stable Rust. Keep `Cargo.lock` updated and review changes exposed to consumers. Run formatting, Clippy, tests and a package verification as documented in [the README](../../README.md). Native CI checks Windows, Linux and both macOS architectures.

Use reproducible fixtures for storage changes and measurements. Test clean installations and upgrades for renamed apps, file paths, startup integrations, and data formats. Preserve existing settings and data across supported upgrades and check recovery after interrupted operations.

## Public Wiz source boundary

The Wiz suite is a public open-source project published by BatchRouter. Keep its repositories, libraries, documentation, websites, research, benchmark inputs and release packages within the Wiz project. Shared source belongs here when it is cleared for public Wiz use. Use the public BatchRouter name and homepage for publisher attribution.

For a new report or release, trace the material to the public Wiz revision, public external source, or synthetic fixture it came from. Keep private BatchRouter application code, operational data, internal tools, credentials and workspace content out of the public tree and artifacts. Bootstrap and document only the Wiz projects listed in the suite inventory.
