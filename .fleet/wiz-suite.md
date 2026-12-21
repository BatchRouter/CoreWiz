# Wiz suite migration and release

For current work, start with the [Wiz suite goal and release checklist](wiz-goal.md). It tracks the SDK, installers, desktop tests, MCP access and publication evidence.

## Scope and ownership

Fleet maintains this checklist. Linkek is the BatchRouter organization administrator. The three existing public product repos have history and releases. Transfer each in place and preserve its GitHub repository ID, Git refs and assets. Preserve the active index and storage configuration through updates. SpaceWiz, SearchWiz, CoreWiz and StartWiz use Apache-2.0 as approved by Linkek. CopyWiz retains its existing MIT OR Apache-2.0 grant. Retain all third-party notices. BatchRouter attribution links to https://batchrouter.com. Use Windows, Linux and macOS native installation and script entry points, plus portable options appropriate to each platform. CoreWiz is a Rust library and workspace, StartWiz is the browser-based installer catalog.

## Delivery checklist

- [x] W01 Inventory. Verified SpaceWiz, CopyWiz and FindWiz have historic releases, the destination organization has admin access, and all three repositories list Linkek as the sole author on main. Isolated fresh product checkouts under projects/.
- [x] W02 Transferred the original GitHub repository objects. CopyWiz #1493887412 retained 2 releases / 24 assets, SpaceWiz #1491704857 retained 9 / 69 and SearchWiz #1492518154 retained 5 / 61. All previous head and tag refs, release/asset IDs, filenames, sizes and digests matched. Old personal URLs resolve to those IDs. New and previous product checkout remotes point to BatchRouter. Renamed the original local FindWiz clone to SearchWiz and repaired its linked worktree. Pages API confirms the new org URLs.
- [x] W03 CoreWiz workspace and shared Rust. core / Sol high. Provide workspace manifest and repeatable checkout command modeled on BatchRouter's separate projects. Extract wiz-ui, expose reusable APIs, retain notices, document design and contribution guidance, and verify locked standalone builds. Publish v0.1.0 and pin both consumers to reviewed source. Library extraction, bootstrap and design guidance are implemented. The repaired Windows capitalization fixture passed in native CI, as did macOS and Linux. A clean checkout cloned all four dev repositories, a repeat was idempotent and --update fast-forwarded clean clones. The tagged CoreWiz release published both source packages, their embedded exact source revision and their verified checksum manifest.
- [x] W03b The released wiz-mounts crate shares Linux mount escape decoding and Unix filesystem classification. SpaceWiz and SearchWiz pin both shared CoreWiz crates to e28436fcc2e226fb1561e2c6e492fb004a4aa8f3. Tests covered all 512 three-digit octal inputs, non-UTF8 names, network types and product-specific selection behavior.
- [x] W04 Renamed FindWiz to SearchWiz in the repository, current source, apps, commands, desktop launchers, installers and website. Compatibility aliases, identifiers and existing index locations preserve upgrades. The official 0.2.2 installers and the new native packages passed real upgrade checks on all four targets. Windows and Linux fixture indexes also kept their store ID, roots, shortcuts and results offline, and watched creates, renames and deletions. [Native upgrade verification](https://github.com/BatchRouter/SearchWiz/actions/runs/49005574342)
- [x] W05 Index optimization. index / Sol high. Benchmark released implementation on deterministic path-heavy fixtures, compare alternatives including compact representations, implement the measured improvement with versioned migration, failure recovery, unchanged directory and repeated-query correctness. Report on-disk bytes, build and query times and trade-offs. A 500,001-entry engine fixture demonstrated 260,624,384 → 137,359,360 bytes. The compact SQLite approach preserves live updates and selective lookup performance, unlike the measured static packed prototype. Committed 79f1d48. Three real-filesystem crawls per version of a 12,000-file fixture gave median 1.317 → 0.333 seconds, identical ordered results and 5,619,712 → 2,277,376 bytes. Automatic safe same-folder reclaim and explicit compact both reduced a 638,976-byte v2 fixture to 368,640 bytes. Reproduction and trade-offs are in [the performance report](https://github.com/BatchRouter/SearchWiz/blob/79f1d48/docs/performance.md). W10 also tests larger real-file runs with independent released binaries.
- [x] W06 SpaceWiz 0.5.0 consumes both shared crates, links to BatchRouter and StartWiz, and ships Apache-2.0 and third-party notices. The isolated 0.4.1 shell upgrade, 125 Windows tests, Linux mount fixtures, both native macOS targets, the installer matrix, and public release checks passed.
- [x] W07 CopyWiz 0.3.0 links to BatchRouter and StartWiz and retains its MIT OR Apache-2.0 licensing. The native suite tested six release architectures/platform combinations, Windows setup and ZIP, Linux DEB and RPM, Mac PKG and DMG, both scripts, universal binary slices and the complete 22-file release.
- [x] W08 StartWiz 0.1.0 is live on GitHub Pages. Its three product cards offer version-pinned native installers, portable downloads and scripts. Its builds, keyboard, mobile, no-JavaScript and accessibility checks passed. The portal's product links match released assets and checksums, and its own archive matches the deployed site.
- [x] W09 Maintainer controls. Planner. Verified Linkek alone is a member/maintainer of wiz-maintainers. Verified all five have dev as default, stable main, review-required PRs, a PR-only team bypass, branch history protection, team-only v* creation and immutable release tags. CODEOWNERS names Linkek. Verified dev and main enforce identical GitHub Actions checks with no bypass: CoreWiz 5, SpaceWiz 6, SearchWiz 6, CopyWiz 17 and StartWiz 1. GitHub reported zero CODEOWNERS errors in each repo. Five reviewed integrations exercised the sole-maintainer PR route. Existing BatchRouter organization owners retain administration.
- [x] W10 Native package checks and isolated old-to-new upgrade fixtures passed. Anonymous QA streamed the entire five-repository asset set, compared bytes against the checksum manifests and GitHub digests, and verified the deployed websites. The package source, version tags and stable branch commits matched.
- [x] W11 Published five annotated semantic releases from main. All 53 attached files were downloaded and verified. Each release has main as its target and an immutable version tag. See the release records below.
- [x] W12 All five original releases and 53 public files passed verification. The old personal product URLs still resolve to the public BatchRouter repositories with their original repository IDs.

## Dependencies and release acceptance

| Deliverable | Inputs | Per-repository acceptance |
| --- | --- | --- |
| CoreWiz 0.1.0 | Original SpaceWiz UI and each consumer's drive classification | Bootstrap a clean workspace, run it again and preserve dirty or divergent checkouts. Run Rust 1.92 checks, stable Clippy and tests on Windows, Linux and both Macs. Open the two Cargo source packages and check their version, NOTICE, LICENSE and source revision against the release. |
| SpaceWiz 0.5.0 | Both reviewed CoreWiz crates | Compile the scanner independently of the desktop. Run volume and scanner differential fixtures, launch packaged desktops, check shell upgrade from 0.4.1 and inspect native uninstall registrations and package payloads. Validate all 13 files against SHA256SUMS.txt. |
| SearchWiz 0.3.0 | CoreWiz, rename, old-release fixtures, measured index engine | Test old and new storage layouts on default and custom paths, including Unicode, inaccessible source, read-only search before upgrade, store identity, atomic rollback, low-space deferral and watchers. Verify desktop, CLI, aliases, startup, native upgrade, mounted images and shell installers. Validate all 13 files against SHA256SUMS. |
| CopyWiz 0.3.0 | Existing copier, CLI alias and native packaging | Native lint, tests and packaging across Windows x64/ARM64, Linux x64/ARM64 and both Macs. Install/remove DEB and RPM, exercise setup and portable archives, verify universal Mach-O slices and a mounted installer image. Validate all 22 files against SHA256SUMS. |
| StartWiz 0.1.0 | Three published product releases and manifests | Run npm test, build and verify:downloads. Compare the portal links with 45 released product payloads and their three manifests. Test keyboard operation, touch, no-JavaScript downloads, narrow layouts and accessible contrast. Validate the public site's files against its tagged archive. |

### GitHub promotion sequence

1. Open a candidate PR against dev. Require the exact check contexts from GitHub Actions that passed on that repository. Give the check ruleset no bypass.
2. Confirm Linkek can merge a passing self-authored PR using the maintainer team's PR-only review exception. Verify that dev and main still prohibit deletion and force pushes.
3. Promote dev to main through a second PR. Verify the commit and manifest version before pushing an annotated vX.Y.Z tag. The tag workflow verifies main ancestry before publishing. Retain all historical tags and release assets.
4. Verify the deployed product homepage, maker attribution, product navigation, installer scripts, canonical metadata and all checksums signed out. Keep StartWiz production deployment behind verified product downloads.
5. Confirm old personal GitHub repository URLs still resolve to the original repository IDs.

### Independent fixtures

- The Windows NTFS end-to-end comparison used 30,720 real files in 680 nested directories, six runs per version in alternating order and separate profiles on a warm filesystem cache. Both versions indexed 31,400 entries with zero skips and returned identical results for six queries. Median process wall time was 2.285 s for FindWiz and 0.793 s for SearchWiz. The settled folders used 20,906,121 and 11,313,289 bytes respectively. Fixtures and legacy upgrades used disposable storage.
- The portal and all three product sites passed local wide and mobile browser checks, keyboard and no-JavaScript checks where applicable, plus automated WCAG 2.1 AA scans. Public deployment checks are tracked separately in W10.

## Published releases

| Release | Commit on main | Verified assets | Tagged build |
| --- | --- | ---: | --- |
| [CoreWiz v0.1.0](https://github.com/BatchRouter/CoreWiz/releases/tag/v0.1.0) | `05c02c6a4c5b` | 3 | [GitHub Actions](https://github.com/BatchRouter/CoreWiz/actions/runs/49006812535) |
| [CopyWiz v0.3.0](https://github.com/BatchRouter/CopyWiz/releases/tag/v0.3.0) | `6fa410358d7e` | 22 | [GitHub Actions](https://github.com/BatchRouter/CopyWiz/actions/runs/49008420612) |
| [SpaceWiz v0.5.0](https://github.com/BatchRouter/SpaceWiz/releases/tag/v0.5.0) | `7cf7a68bc030` | 13 | [GitHub Actions](https://github.com/BatchRouter/SpaceWiz/actions/runs/49008723678) |
| [SearchWiz v0.3.0](https://github.com/BatchRouter/SearchWiz/releases/tag/v0.3.0) | `c94093008c93` | 13 | [GitHub Actions](https://github.com/BatchRouter/SearchWiz/actions/runs/49008803789) |
| [StartWiz v0.1.0](https://github.com/BatchRouter/StartWiz/releases/tag/v0.1.0) | `06e3c4a65f96` | 2 | [GitHub Actions](https://github.com/BatchRouter/StartWiz/actions/runs/49011042140) |

The installer portal is [StartWiz](https://batchrouter.github.io/StartWiz/). Releases are publicly downloadable. Windows installers are unsigned and the macOS downloads ship without Apple notarization.
