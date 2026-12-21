# Wiz product audit

21 December 2026 • [Goal and checklist](../.fleet/wiz-goal.md) • [All 136 releases](ewz-coverage.md) • [Packaging instructions](../scripts/ewz/README.md)

All 20 candidate READMEs share seven top-level sections. Of the 17 native apps, 14 ship Linux x64 builds and three ship Windows previews only. The other three projects distribute libraries, design resources or documentation. StartWiz alone has an EWZ attached to its current release. The other 16 installers below are local candidates.

## What was measured

The release audit compared 77 selected assets with both the published SHA-256 files and GitHub asset digests. The selection covers 63 native archives, eight StartWiz assets, two CoreWiz crates, three DesignWiz packages and one DocWiz ZIP. It excludes alternate installers and duplicate archive formats. The latest published version includes previews where indicated.

ExeWiz 0.5.1 packed and extraction-tested 69 target trees. On Linux Mint 22.3 x64 all 14 native releases reported the expected CLI version and opened a named window on a private Xvfb display. TaskWiz used simulated processes. Separately, each of the 14 candidate packages installed in a disposable profile and returned help through the [foreground runner](https://github.com/BatchRouter/ExeWiz/actions/runs/50815725070). A window title establishes that the window opened. It says nothing about whether every action works.

The package column counts verified target trees. Four targets means Windows and Linux x64 plus both Macs. Six adds Windows and Linux ARM64. One means Windows x64 only. Each desktop app needs a clean-user launch and the workload below on each target before release. The last column names a test to run, without asserting a speed ranking.

| Product and release | Linux command | Package | Priority workload and remaining risk |
| --- | --- | --- | --- |
| [ApiWiz](https://github.com/BatchRouter/ApiWiz/releases/tag/v0.2.0) 0.2.0 | awz | 4 | Compare response bytes and latency with curl on the same local server. Check collection variables and redaction. |
| [BenchWiz](https://github.com/BatchRouter/BenchWiz/releases/tag/v0.2.0) 0.2.0 | bwiz | 4 | Measure timing overhead with an empty command. Compare cached reads and synced writes separately. |
| [CopyWiz](https://github.com/BatchRouter/CopyWiz/releases/tag/v0.5.0) 0.5.0 | cwz | 6 | Compare identical small-file and large-file trees against platform copy tools. Verify bytes, metadata, cancellation and resume. |
| [CoreWiz](https://github.com/BatchRouter/CoreWiz/releases/tag/v0.3.0) 0.3.0 | Rust crates | Library | Source packages for wiz-ui and wiz-mounts. Build consumers at the pinned revision and measure frame cost and mount discovery separately. |
| [DesignWiz](https://github.com/BatchRouter/DesignWiz/releases/tag/v0.6.0) 0.6.0 | Offline gallery | Resources | The 263-icon check and CoreWiz parity tests passed. Measure local gallery first render and verify offline fonts. |
| [DiskWiz](https://github.com/BatchRouter/DiskWiz/releases/tag/v0.2.0) 0.2.0 | dwz | 4 | Check deterministic GPT offsets and time to plan with disposable images. Never use a real drive as a write fixture. |
| [DocWiz](https://github.com/BatchRouter/DocWiz/releases/tag/v0.2.1) 0.2.1 | Offline guide | Resources | Check saved links and offline navigation. Measure time to locate an example. Reconcile install instructions with published assets. |
| [ExeWiz](https://github.com/BatchRouter/ExeWiz/releases/tag/v0.5.1) 0.5.1 | ewiz | 6 | Keep a standalone bootstrap kit. Measure verify, extract, build and first interaction separately. Terminal exec and the source lab require newer code. |
| [FileWiz](https://github.com/BatchRouter/FileWiz/releases/tag/v0.1.3) 0.1.3 preview | Windows only | 1 | Compare first useful directory view with Explorer. Verify Unicode renames, undo and metadata in a disposable tree. |
| [GrepWiz](https://github.com/BatchRouter/GrepWiz/releases/tag/v0.2.0) 0.2.0 | gwz | 4 | Compare matching lines with ripgrep at identical ignore, encoding and case settings. Verify replacement preview. |
| [HashWiz](https://github.com/BatchRouter/HashWiz/releases/tag/v0.2.0) 0.2.0 | hwz | 4 | Verify identical checksums before comparing the same algorithm with system tools. Report threads and file sizes. |
| [KeyWiz](https://github.com/BatchRouter/KeyWiz/releases/tag/v0.1.3) 0.1.3 preview | Windows only | 1 | Measure editor launch and shortcut validation in an isolated profile. Verify rollback and shortcut conflicts. |
| [McpWiz](https://github.com/BatchRouter/McpWiz/releases/tag/v0.3.0) 0.3.0 | mwz | 6 | Compare direct commands with MCP round trips. Recheck the new tool schemas against promoted binaries. |
| [SearchWiz](https://github.com/BatchRouter/SearchWiz/releases/tag/v0.4.4) 0.4.4 | srw | 4 | Compare cold indexing, incremental updates, query latency and database size with the prior release. Verify old indexes survive upgrades. |
| [ShellWiz](https://github.com/BatchRouter/ShellWiz/releases/tag/v0.1.13) 0.1.13 preview | Windows only | 1 | Installer uses ShellWiz-Preview.exe. Measure first usable taskbar and crash recovery on a disposable account. Leave the login shell alone. |
| [SpaceWiz](https://github.com/BatchRouter/SpaceWiz/releases/tag/v0.6.4) 0.6.4 | swz | 4 | Match apparent-size semantics with du. Verify hard links, mounts, denied directories and cancellation before ranking. |
| [StartWiz](https://github.com/BatchRouter/StartWiz/releases/tag/v0.2.14) 0.2.14 | startwiz | 6 | Existing setup ships only the desktop. The candidate adds the picker. Time catalog loading separately from downloads. TaskWiz is absent and some pins lag. |
| [TaskWiz](https://github.com/BatchRouter/TaskWiz/releases/tag/v0.1.0) 0.1.0 | twz | 4 | Use demo processes for automation. On a disposable host measure sample interval, CPU overhead and process identity checks. |
| [WatchWiz](https://github.com/BatchRouter/WatchWiz/releases/tag/v0.2.0) 0.2.0 | wwz | 4 | Compare event latency and losses against polling for controlled create, rename and delete bursts. |
| [ZipWiz](https://github.com/BatchRouter/ZipWiz/releases/tag/v0.3.7) 0.3.7 | zwz | 6 | Verify round trips, macOS helper discovery, extraction boundaries and archive size. Compare time and size separately with 7-Zip. |

## Agent and release gaps

The [McpWiz candidate](https://github.com/BatchRouter/McpWiz/pull/25) passed native and bundle installation checks. A local stdio client found 14 read-only tools and all 13 compatible command backends. It checked the 20 README digests against Python, searched the conformance sources, planned a ZipWiz installation and rejected an outside path. The default profile cannot modify files, inspect live processes, open Windows desktops or contact arbitrary APIs. A separate disposable test enabled TaskWiz with simulated data. CoreWiz, DesignWiz and DocWiz supply guidance and resources.

The [ExeWiz source experiment](https://github.com/BatchRouter/ExeWiz/pull/17) is independent of the installer candidates. They use the existing native payload format. A source-only Tally package contains a manifest, source and SDK helper. Current samples require development tools and are restricted to reviewed fixtures.

README changes are tracked in [BenchWiz #19](https://github.com/BatchRouter/BenchWiz/pull/19), [DesignWiz #28](https://github.com/BatchRouter/DesignWiz/pull/28), [FileWiz #21](https://github.com/BatchRouter/FileWiz/pull/21), [KeyWiz #21](https://github.com/BatchRouter/KeyWiz/pull/21), [ShellWiz #41](https://github.com/BatchRouter/ShellWiz/pull/41), [StartWiz #81](https://github.com/BatchRouter/StartWiz/pull/81), [TaskWiz #5](https://github.com/BatchRouter/TaskWiz/pull/5) and the ExeWiz PR above. Verify the default branches again after review.
