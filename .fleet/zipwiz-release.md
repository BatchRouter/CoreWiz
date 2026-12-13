# ZipWiz first public release

The deliverable is the installable archiver, desktop, CLI, OS integrations, site and independently reproducible evidence for BatchRouter/ZipWiz. The owner selected Quick, Standard and Maximum, with Standard as the default. Passwords, volumes, editing, repair and recovery all belong in the release. Publish capabilities per format and substantiate each benchmark claim with a settings-matched result.

- [x] P01 Native engine. Implement self-contained versioned ZWZ, authenticated integrity, password protection, three actual compression levels, bounds and independent filename/data round trips. Test actual shipped output against the research hypothesis.
- [x] P02 Format adapters. Implement common interchange reads and writes, content recognition, accurate installed-backend capability reporting, listing, testing and selected extraction. Exercise independent tools on real files.
- [x] P03 Shared operations. Multi-input discovery, safe staging, transactional edits, password-handling, member selection, estimates from actual sampled input, and machine-readable capability discovery.
- [x] P04 Desktop. A distinctive keyboard-accessible archive browser with create, inspect, test, extract, edit, volume/recovery workflows and a Quick / Standard / Maximum slider showing estimated bytes and time.
- [x] P05 CLI. Small headless Rust binary with sensible defaults, stable argument contracts, help and advanced controls. Verify via terminal subprocesses.
- [x] P06 Volumes and recovery. Produce/assemble checked parts, generate redundant repair information, restore damaged data to a new file, verify the result and explain recovery limits.
- [x] P07 Platform distribution. Windows, Linux and macOS native app and standalone CLI packages, installer/uninstaller, Explorer, Linux file manager and Finder selections; verify actual downloadable assets.
- [x] P08 Public identity and research. Apache-2.0, sole maintainer release authority, research evidence in repo/site, BatchRouter attribution, accurate format charts and installation directions, StartWiz listing and CoreWiz inventory.
- [x] P09 Release verification. Native builds, CLI and GUI workflows, fixture comparisons, extraction containment, packaging smoke tests and public pages. Review PRs into dev/main, tag the exact tested version, verify anonymous release downloads and checksums.
- [x] P10 Compact desktop design. Use WinRAR's archive workflow as a reference. Give common actions labeled, original icons, align sortable file columns, distinguish file types, and keep the breadcrumb, search, selection and keyboard focus usable in small windows. Test on a real archive and update the release website with native screenshots. Push source and assets to the product branch as each part is verified.

The owner selected the medium toolbar shown in their reference. Ship Small, Medium and Large icon settings, default to Medium and restore the saved choice on restart. The archive table should retain compact rows at every toolbar size. Show an archive member’s modification time when the format supplies an unambiguous date.

## Verification record

- The Windows and Linux test suites checked native archive names, bytes and timestamps. Linux also checked Unix modes. An independent age reader decrypted a native envelope, and all four public reference archives restored through both CLIs. The production benchmark is tracked separately.
- Stock 7-Zip and Python archive readers checked edited ZIP, 7z and TAR files. The Windows CLI restored a selected Unicode subtree, retained timestamps on edited and untouched members, and rejected overwrite and rename collisions without changing the original archive. The interoperability suite covers plain RAR5, CAB, ISO, CPIO, AR, WIM and XAR reads.
- The Windows desktop opened a generated archive in its file browser. The desktop and CLI share edit, restore and recovery operations, including password entry and the Quick, Standard and Maximum presets. A real desktop capture is included on the product site.
- The recovery suite tested reconstruction with one damaged unit per eight, failure beyond that limit, and writing verified output to a separate file. The CLI process tests covered a missing split volume and repair of a damaged archive.

[Product release pull request](https://github.com/BatchRouter/ZipWiz/pull/1) · [Native package checks](https://github.com/BatchRouter/ZipWiz/actions/workflows/native-release.yml)

## Suite presentation and installation

- [x] P11 Publish the ZipWiz CLI as `zwz`. Index owns the Rust executable, help, contract tests and usage docs. UpgradeQA owns native installers, CI and package tests. MatrixCodec owns benchmark tooling and records the relationship between the historical timed executable and the shipped command. Accept after actual native packages install and run `zwz`.
- [x] P12 Apply the Wiz type scale and product palette to the ZipWiz site, app and README. ReleaseQA owns site typography, content and navigation. ZwFormat owns the non-purple app colors, icon assets and native captures. Fleet owns the README. Check real renders, narrow screens and research links.
- [x] P13 Make the six suite READMEs and sites consistent. Fleet owns the CoreWiz design guide and Index owns the developer site, MatrixCorpus owns CopyWiz, Search owns SearchWiz, MatrixRun owns SpaceWiz and ZwBench owns StartWiz. Preserve product-specific guides and distinguish measured results from design rationale. Verify reviewed changes on GitHub and the public sites.
- [x] P14 Publish one-command installation instructions per supported OS. ZwCodecs owns verified Windows package manifests in StartWiz. Product maintainers document available prebuilt and source routes and prerequisites. Test commands against the release assets and prevent links to unpublished packages.
- [x] P15 Publish the CopyWiz research collection in CoreWiz and link it from the copier and suite sites. Inventory the four original research notes, the Windows study and design findings and verify bibliography against primary publications. Keep product results, platform documentation and external literature clearly attributed. Preserve published medians and link methods and known data limitations. Accept when reviewed source, site and downloadable data resolve publicly.

### Suite verification record

- On Windows, the pinned Cargo installation from the public revision `1e02b0714e8d450ca97a6040712682d359471355` installed `zwz.exe`. The installed executable identified itself as `zwz 0.1.0` and restored all four public reference archives. The Linux native packaging smoke test found `zwz` in the DEB, RPM and portable tarballs.
- The desktop and product artwork use aquamarine on dark teal. Actual Windows captures at 1110×710 and 490×430 show the archive browser and the create dialog. The compact browser shows full sizes. Checked 1,540 icon scale cases and four native desktop tests.
- The timed benchmark retained all 192 trials, including the curl Maximum restore timeout. A second Windows GNU candidate independently reproduced all twelve native archive lengths and hashes and restored the expected paths, bytes and times. The separate final check below used the publicly downloaded executable.
- The CoreWiz setup command cloned all five registered projects in a fresh Windows directory. Running bootstrap again recognized each checkout. All five bootstrap contract tests passed.

- The [first native ZipWiz release-candidate run](https://github.com/BatchRouter/ZipWiz/actions/runs/49039912937) passed every platform gate, both Windows Defender checks and the universal macOS disk image. The verified MSVC candidate produced the same twelve native archives as the timed build. The independent score calculation from the individual trial rows reproduced the public top five, including ZipWiz Standard in third place.
- The [StartWiz Windows package catalog](https://github.com/BatchRouter/StartWiz/tree/main/bucket) published the release manifests for CopyWiz, SearchWiz and SpaceWiz. On Windows x64, Scoop installed all three from their public URLs. The expected CLI shims and shortcuts were verified, then Scoop uninstalled each app.

## Published ZipWiz 0.1.0

- The protected version tag points to reviewed main commit `f76e93b78f04fb14e734e209ebb4b8c3153d1693`. Both promotion reviews passed the required native checks. All six tagged platform builds and the universal macOS image passed. [GitHub release](https://github.com/BatchRouter/ZipWiz/releases/tag/v0.1.0) · [Tagged workflow](https://github.com/BatchRouter/ZipWiz/actions/runs/49043101023)
- Anonymous downloads verified all 23 assets (191,723,426 bytes) against GitHub's file digests and all 22 entries in SHA256SUMS. The two clean Defender receipts matched the six public Windows archives and installers. Windows binaries are unsigned. The macOS application is ad-hoc signed and unnotarized.
- The publicly downloadable Windows x64 `zwz.exe` reproduced all 12 reference benchmark archives with identical lengths and SHA-256 digests, then restored matching contents and timestamps. The original measurements remain attributed to the timed executable. [Final identity receipt](https://github.com/BatchRouter/ZipWiz/blob/fe10a9c59b8c522f58601afdd86feb0292349681/evidence/performance-final-identity.json) · [Performance report](https://github.com/BatchRouter/ZipWiz/blob/fe10a9c59b8c522f58601afdd86feb0292349681/docs/performance.md)
- The public StartWiz catalog lists the 23 versioned downloads and its verified Scoop manifest. Windows x64 installed and removed the public portable app and CLI through Scoop and round-tripped an archive. [StartWiz](https://batchrouter.github.io/StartWiz/) · [Catalog promotion](https://github.com/BatchRouter/StartWiz/pull/9)

- Both published Unix install commands installed the desktop app and CLI in a disposable Ubuntu container and on a hosted Mac. Each round-tripped a sample archive and removed the managed files. The hosted Mac also checked Finder Quick Actions. The Linux and macOS release guide offers a checksum-first command. [macOS public installer smoke](https://github.com/BatchRouter/ZipWiz/actions/runs/49044443482) · [Tested command and source](https://github.com/BatchRouter/ZipWiz/pull/3)
- The public evidence and package audit covered the four downloadable Linux formats, Windows portable and installer distributions, and macOS images. The release includes the Wiz app, its public dependency and licensed third-party components. The CopyWiz research uses the public project notes, published aggregate measurements and external literature.

- An anonymous audit fetched the README from both `dev` and `main` for CoreWiz, StartWiz, SpaceWiz, SearchWiz, CopyWiz and ZipWiz. All twelve documents have the same seven top-level sections. All six Pages sites returned HTTP 200, loaded the shared font stack and included linked publisher attribution.

## Published CopyWiz research

The [CopyWiz research page](https://batchrouter.github.io/CopyWiz/research.html) and [suite research index](https://batchrouter.github.io/CoreWiz/#research) link to the [public collection](https://github.com/BatchRouter/CoreWiz/tree/main/research/copywiz). It includes four original engineering notes, six external papers, a two-page technical report, and 18 historical Windows benchmark medians. The report identifies the storage routes, timing definitions and incomplete runs. The historical per-run samples were unavailable.

Anonymous downloads of the [PDF](https://raw.githubusercontent.com/BatchRouter/CoreWiz/main/research/copywiz/copywiz-file-copy-study.pdf) and [CSV](https://raw.githubusercontent.com/BatchRouter/CoreWiz/main/research/copywiz/windows-baseline.csv) matched the reviewed files. Their SHA-256 digests are 4e372e4c5b75b7c55fabb19dab3899af2ea012b6b0f358042e989b55323660a2 and 5e85c94a7a3daa798fcd0fa8f0ae7dde71c53ce057d405479cf3109a25740023, respectively. [CoreWiz publication](https://github.com/BatchRouter/CoreWiz/pull/9) · [CopyWiz publication](https://github.com/BatchRouter/CopyWiz/pull/7)
