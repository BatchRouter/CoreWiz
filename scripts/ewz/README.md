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

## Repeat the installation check

The [six-host workflow](../../.github/workflows/ewz-check.yml) builds 16 packages once and passes those bytes to the native runners. The [21 December checksums](candidate-SHA256SUMS) identify the local and [hosted packages](https://github.com/BatchRouter/CoreWiz/actions/runs/50823907133) independently. Regenerate the list after changing pins or the packager. These are unsigned candidates and the checksum list alone cannot establish publisher identity.

For a trusted local build, put the checksum list in the package folder as `SHA256SUMS`. Run `python3 scripts/ewz/check_install.py /path/to/ewiz dist` with the ExeWiz foreground runner from revision `069b597` or later. Append product names to select a subset. The test verifies the input and installed bytes, the registered ID and version, CLI help where available, removal and the unchanged original. It uses a fresh profile for each app. Windows GUI previews get no CLI test. StartWiz has its own setup builder. Desktop behavior and upgrades need separate checks.

## Test a source build without network access

This is separate from the prebuilt installers above. Use the [PNGInfo source experiment](https://github.com/BatchRouter/ExeWiz/tree/1a766ed/research/native/pnginfo), a trusted Linux x64 build of the actual `ewiz` binary, Go 1.27.0 and Bubblewrap on a merged-/usr Linux system.

```sh
scripts/ewz/offline-png.sh /path/to/ewiz PNGInfo.ewz image.png
```

[The test](offline-png.sh) mounts a local Go installation and system tools read-only. It starts with a new home, empty compiler cache, private temporary storage and an isolated network namespace. The package digest is fixed in the script. It builds and runs only the reviewed PNG reader. The temporary build disappears on exit.

On 21 December 2026 a Linux x64 build using ExeWiz `1a766ed` produced the same SHA-256 inside the isolated environment and in a normal developer profile, `69903a9c3377d3acf409478329325ac90ae1c8f2bec8de5e7207efecd833cccb`. Both decoded a 430 × 340 Tally screenshot and reported zero nonopaque pixels. This is a result for one program and compiler. ExeWiz still needs to provide a trusted toolchain to machines without Go. The normal launcher does not use this test wrapper.

## Exercise the native test window

[Desktop qualification](../../.github/workflows/ewz-desktop.yml) checks a pinned ExeWiz revision. The three jobs use real OS runners. Linux uses Xvfb and Windows uses a pinned, process-local Mesa OpenGL library. Inspect the JSON renderer field for the actual backend. These jobs can verify framebuffer changes and desktop launch without proving physical GPU, sound or hardware input behavior.

The [headless run at 3a01367](https://github.com/BatchRouter/ExeWiz/actions/runs/50829000359) produced 46 reports and 1,046 successful case results. These results exclude permission prompts, live hardware and software updates. The [full checklist](https://github.com/BatchRouter/ExeWiz/blob/3a01367/research/reports/EWZ%20platform%20qualification.md) lists all outstanding cases. The earlier [macOS headless run](https://github.com/BatchRouter/ExeWiz/actions/runs/50828016592/job/156867648283) exposed nonblocking sockets on accepted connections. The host now explicitly sets both streams to blocking mode with deadlines.
