# Build an offline installer

Use Python 3.11 or later and a verified ExeWiz 0.5.1 kit. The script runs from CoreWiz and reads [the pinned inputs](releases.json). Each product retains its upstream version, resources and notices. The setup files carry existing native binaries. The separate [source-only research](https://github.com/BatchRouter/ExeWiz/pull/17) uses a different experiment.

```sh
python3 scripts/ewz/audit.py --repos ..
python3 scripts/ewz/package_apps.py --ewiz /path/to/ewiz --output dist TaskWiz
ewiz inspect dist/TaskWiz-Setup.ewz
ewiz test dist/TaskWiz-Setup.ewz --json
```

Omit the product names to build all 16 pinned products. Supply `--cache /path/to/archives` to read verified archives from `PRODUCT/vVERSION/FILENAME` offline. The packer checks size and digest before extraction, restricts paths, materializes local aliases, preserves existing app bundles and creates a minimal bundle for flat Mac archives. ShellWiz opens in preview mode. ExeWiz excludes four nested demo packages from its launcher kit. Use a standalone ExeWiz kit for first installation.

Each desktop entry launches with no arguments. Where an upstream CLI exists, a copy appears beside the desktop entry as `ewz-cli` or `ewz-cli.exe`. The [new terminal runner](https://github.com/BatchRouter/ExeWiz/pull/17) uses that path. Try `ewiz TaskWiz-Setup.ewz -- list --demo --json` with that build. The current public 0.5.1 runner supports `ewiz install` and desktop launch. An installation requires explicit approval. Use disposable profiles in tests.

StartWiz owns its [setup builder](https://github.com/BatchRouter/StartWiz/pull/81) and bundles the matching terminal picker from its release staging folder. The three non-application projects retain their crate, npm, gallery and manual distributions. See the [product audit](../../docs/wiz-audit.md).

## Before publication

Refresh the pins using the upstream tag, byte length, release digest and published checksum list. Review any disagreement. Validate each target with the actual runner, including signed app bundles, packaged helper discovery, standard streams, launch consent, upgrade and removal. Rebuild the checksum manifest from final bytes. A successful extraction test cannot qualify a desktop for publication. Never replace an existing release file with a different build under the same name.
