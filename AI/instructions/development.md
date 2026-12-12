# Development

CoreWiz owns code used by multiple Wiz applications, the workspace bootstrap, and shared instructions. Keep app-specific storage, indexing, cleanup, copy behavior, and installer logic in the owning projects. Extract shared code when it has multiple actual consumers and a clear compatibility contract. Prefer a small public API that preserves the behavior of existing callers.

Use [Wiz Mounts](../../crates/wiz-mounts/src/lib.rs) for byte-preserving Linux mount field decoding and Unix network filesystem classification. Keep mount enumeration, root selection, platform flags and crawl boundaries in the owning app.

Use [repositories.json](../../repositories.json) for canonical repository names. Start with `node scripts/bootstrap.mjs` to clone missing projects. Pass `--update` only when a fast-forward of clean tracking `dev` checkouts is intended. Inspect `git status --short --branch` and the configured remote before editing each checkout. Use separate worktrees when changing an occupied branch.

Develop against the current official `dev`. Keep commits scoped to the owning repository. For a change across the library and its consumers, review and commit CoreWiz first, make the reviewed revision reachable on GitHub, and update each application's Git dependency and lockfile. Run that application's normal entry points and its locked native tests.

Build CoreWiz on stable Rust. Keep `Cargo.lock` updated and review changes exposed to consumers. Run formatting, Clippy, tests and a package verification as documented in [the README](../../README.md). Native CI checks Windows, Linux and both macOS architectures.

Use reproducible fixtures for storage changes and measurements. Test clean installations and upgrades for renamed apps, file paths, startup integrations, and data formats. Preserve existing settings and data across supported upgrades and check recovery after interrupted operations.
