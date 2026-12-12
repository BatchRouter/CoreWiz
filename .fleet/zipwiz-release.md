# ZipWiz first public release

The deliverable is the installable archiver, desktop, CLI, OS integrations, site and independently reproducible evidence for BatchRouter/ZipWiz. The owner selected Quick, Standard and Maximum, with Standard as the default. Passwords, volumes, editing, repair and recovery all belong in the release. Publish capabilities per format and substantiate each benchmark claim with a settings-matched result.

- [ ] P01 Native engine. Implement self-contained versioned ZWZ, authenticated integrity, password protection, three actual compression levels, bounds and independent filename/data round trips. Test actual shipped output against the research hypothesis.
- [x] P02 Format adapters. Implement common interchange reads and writes, content recognition, accurate installed-backend capability reporting, listing, testing and selected extraction. Exercise independent tools on real files.
- [x] P03 Shared operations. Multi-input discovery, safe staging, transactional edits, password-handling, member selection, estimates from actual sampled input, and machine-readable capability discovery.
- [x] P04 Desktop. A distinctive keyboard-accessible archive browser with create, inspect, test, extract, edit, volume/recovery workflows and a Quick / Standard / Maximum slider showing estimated bytes and time.
- [x] P05 CLI. Small headless Rust binary with sensible defaults, stable argument contracts, help and advanced controls. Verify via terminal subprocesses.
- [x] P06 Volumes and recovery. Produce/assemble checked parts, generate redundant repair information, restore damaged data to a new file, verify the result and explain recovery limits.
- [ ] P07 Platform distribution. Windows, Linux and macOS native app and standalone CLI packages, installer/uninstaller, Explorer, Linux file manager and Finder selections; verify actual downloadable assets.
- [ ] P08 Public identity and research. Apache-2.0, sole maintainer release authority, research evidence in repo/site, BatchRouter attribution, accurate format charts and installation directions, StartWiz listing and CoreWiz inventory.
- [ ] P09 Release verification. Native builds, CLI and GUI workflows, fixture comparisons, extraction containment, packaging smoke tests and public pages. Review PRs into dev/main, tag the exact tested version, verify anonymous release downloads and checksums.
- [ ] P10 Compact desktop design. Use WinRAR's archive workflow as a reference. Give common actions labeled, original icons, align sortable file columns, distinguish file types, and keep the breadcrumb, search, selection and keyboard focus usable in small windows. Test on a real archive and update the release website with native screenshots. Push source and assets to the product branch as each part is verified.

The owner selected the medium toolbar shown in their reference. Ship Small, Medium and Large icon settings, default to Medium and restore the saved choice on restart. The archive table should retain compact rows at every toolbar size. Show an archive member’s modification time when the format supplies an unambiguous date.

## Verification record

- The Windows and Linux test suites checked native archive names, bytes and timestamps. Linux also checked Unix modes. An independent age reader decrypted a native envelope, and all four public reference archives restored through both CLIs. The production benchmark is tracked separately.
- Stock 7-Zip and Python archive readers checked edited ZIP, 7z and TAR files. The Windows CLI restored a selected Unicode subtree, retained timestamps on edited and untouched members, and rejected overwrite and rename collisions without changing the original archive. The interoperability suite covers plain RAR5, CAB, ISO, CPIO, AR, WIM and XAR reads.
- The Windows desktop opened a generated archive in its file browser. The desktop and CLI share edit, restore and recovery operations, including password entry and the Quick, Standard and Maximum presets. A real desktop capture is included on the product site.
- The recovery suite tested reconstruction with one damaged unit per eight, failure beyond that limit, and writing verified output to a separate file. The CLI process tests covered a missing split volume and repair of a damaged archive.

[Product release pull request](https://github.com/BatchRouter/ZipWiz/pull/1) · [Native package checks](https://github.com/BatchRouter/ZipWiz/actions/workflows/native-release.yml)
