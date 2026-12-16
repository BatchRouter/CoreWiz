# Website navigation icons

These SVGs are unchanged Wiz Sunset assets from [DesignWiz v0.5.1](https://github.com/BatchRouter/DesignWiz/tree/v0.5.1/icons/svg), published under Apache-2.0. The presentation sync places their artwork next to visible labels and removes it from the accessibility tree.

Use the navigation-only sync to update existing public headers, the DesignWiz masthead and DocWiz's source templates. The default scope is the full public site list. Limit a run to any combination of listed projects. The directory uses the repository name `batchrouter.github.io`.

```sh
python scripts/sync-presentation.py --workspace .. --navigation-only --check
python scripts/sync-presentation.py --workspace .. --navigation-only ExeWiz BenchWiz TaskWiz CopyWiz HashWiz GrepWiz ApiWiz DiskWiz McpWiz WatchWiz
```

When the selection includes DocWiz, rebuild its generated site with `cargo run --locked` from the DocWiz checkout. StartWiz publishes its usual generated output from the modified `src/` pages.

## App downloads

Keep online setup first. Each product's offline file launches its desktop through ExeWiz. StartWiz builds these packages from the SHA-256 and length pins in its own repository. A single package contains the supported native builds, so Windows-only tools remain Windows-only.

When publishing a release, verify both the new package and its checksum before updating links. Run these commands from CoreWiz with the app checkouts in the parent folder. Preview changes first. Check mode reports any pending differences with exit code 1.

```sh
python scripts/sync-offline-links.py --workspace .. --check --diff DiskWiz
python scripts/sync-offline-links.py --workspace .. --apply DiskWiz
python scripts/sync-offline-links.py --workspace .. --check DiskWiz
```

Omit the project name to include every desktop app and the public directory. The TaskWiz site keeps its offline bundle and checksums together in its Install section. The directory check validates all online and offline links together. Keep each product's changes in its own repository.
