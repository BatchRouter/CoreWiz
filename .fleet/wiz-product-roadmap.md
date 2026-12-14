# Wiz product roadmap

The suite should let someone answer a question, preview the work and repeat it from a terminal or an agent. The unit of distribution is a job people search for. Related actions share the same engine, install and documentation.

## Development results · December 14, 2026

Checked items describe verified development behavior. Downloads still come from the published release channels. New tools enter the installer catalog after the distribution checks in W11.

| Workflow | Evidence | Still to check |
| --- | --- | --- |
| [SearchWiz](https://github.com/BatchRouter/SearchWiz/pull/19) | Typing `limit` in settings opened Advanced. A change from 250 to 500 survived relaunch. Windows tests cover old and new index formats, Unicode and file or folder filtering before the result cap. | Test sign-in and the Windows global shortcut in a disposable desktop session. Isolated profiles deliberately bypass the resident tray. |
| [SpaceWiz](https://github.com/BatchRouter/SpaceWiz/pull/15) | The Windows UI found automatic refresh from `refresh`. Disabling it persisted. The desktop suite passed 112 tests. Terminal checks covered real Windows and Linux terminals, resize, filtering, help and restoration on exit. | Expand cold-cache, memory and large-tree coverage. |
| [ZipWiz](https://github.com/BatchRouter/ZipWiz/pull/42) | Reproduced a toolbar collision at 879 points. Confirmed the fix in a native window. Nine desktop tests cover saved creation defaults and narrow layouts. CLI checks restored five archive formats byte for byte. | Test association changes in a disposable operating system profile. |
| [CopyWiz](https://github.com/BatchRouter/CopyWiz/pull/21) | Sync preview planned 13 files and wrote none. Verified all 13 copies and recorded zero writes on repeat. Tests include nested roots, links, same-time edits and conflicts. | Exercise interrupted transfers over remote storage. |
| [McpWiz](https://github.com/BatchRouter/McpWiz/pull/9) | Verified installed Windows releases and development clients over stdio with the Python SDK. Checked permission boundaries, optional backend detection, sync previews, limited event waits and the new search filter. | Repeat full client exercises per operating system before release. |

### Performance observations

- On a warm Linux container overlay filesystem with 50,000 one-byte files, optimized `swz` and GNU `du` 9.4 returned identical totals. Interleaved median times were 554 vs 839 ms for allocated space and 539 vs 995 ms for apparent size. Host load varied substantially. An earlier unoptimized run favored GNU on allocated size. [Method, timings and ranges](https://github.com/BatchRouter/SpaceWiz/blob/982cade/docs/benchmarks/swz.md)
- In four warm Windows comparisons, GrepWiz, ripgrep and GNU grep returned identical sets of 256 lines. On the 128 MiB directory literal case their medians were 54, 64 and 202 ms. For one large file they were 120, 177 and 62 ms. File layout changed the winner.
- HashWiz and CertUtil agreed on SHA-256 for a 256 MiB fixture in 317 and 430 ms respectively. Eight HashWiz workers processed a separate 384 MiB BLAKE3 fixture in 94 ms versus 334 ms with one worker.
- WatchWiz measured median native creation notification latency of 1.52 ms over 30 Windows trials. Polling every 250 ms gave 107.67 ms. The corresponding 95th percentiles were 53.28 ms and 262.73 ms.
- BenchWiz measured 22.40 ms median for writing and syncing 16 MiB and 4.72 ms for the immediate, cache-sensitive read. Background builds made command startup variable. Repeat on an idle host before drawing product comparisons.

### Documentation and packaging

DocWiz includes a searchable home page and thirteen tool guides. Edge checks covered 320, 390 and 1440 pixel layouts, keyboard navigation, clipboard actions and local files. The first four command installers passed fresh install, upgrade and digest rejection cases with Windows and Linux fixtures. Keep them out of the public download catalog until native macOS checks and tagged releases exist.

## What goes where

| People want to… | Product and first action | Keep together |
| --- | --- | --- |
| Find a file by name | SearchWiz · `srw search` | Indexes, exclusions, launcher, saved queries and name filters |
| Find text inside files | GrepWiz · `grepwiz` | Regex, literals, context, match counts and replacement previews. Add log following with WatchWiz events. |
| See what filled a drive | SpaceWiz · `swz` | Tree browser, folder sizes, space map, caches and cleanup previews. Open a duplicate report from HashWiz. |
| Move a project to another drive | CopyWiz · `cwz copy` and `cwz sync` | Incremental sync, tree comparison, transfer plans, verification and restart. Keep destination-only files by default. |
| Prove the copy is identical | HashWiz · `hashwiz` | BLAKE3, SHA-256, manifests, integrity checks, duplicate groups and hard-link accounting |
| Compress, split or recover files | ZipWiz · `zwz` | Archive creation, inspection, testing, split volumes, recovery and format conversion |
| See what just changed | WatchWiz · `watchwiz` | Delimited event streams, include/exclude rules, burst handling, bounded waits and polling fallback |
| Compare two approaches | BenchWiz · `benchwiz` | Command timing, file I/O, comparisons, machine-readable measurements and benchmark reports |
| Exercise a web API | [ApiWiz](https://batchrouter.github.io/ApiWiz/) · `apiwiz` | Request composition, environments, reusable collections and response inspection |
| Plan a disk layout | [DiskWiz](https://batchrouter.github.io/DiskWiz/) · `diskwiz` | Physical devices, containers, partitions, filesystems, unallocated regions and queued changes |
| Get started or automate | StartWiz, DocWiz, McpWiz | StartWiz installs. DocWiz explains. McpWiz provides bounded tools to agents. CoreWiz owns common Rust components and design rules. |

### Decisions on the rest of the shortlist

| Idea | Decision and trigger |
| --- | --- |
| TreeWiz, CleanWiz | SpaceWiz views. Reuse its scan result and existing review controls. |
| SyncWiz, folder DiffWiz | CopyWiz preview and apply, using one change plan. File-content comparison can link to GrepWiz. |
| DupWiz | HashWiz groups candidates by size, hashes and verifies byte equality. SpaceWiz shows physical space recoverable. |
| ReplaceWiz, CountWiz, basic LogWiz | GrepWiz modes. Preview replacements first. WatchWiz handles follow and rotation. |
| SplitWiz | ZipWiz volumes with per-part verification. |
| BatchWiz | Plan bulk renames alongside CopyWiz file operations. Require conflict, cycle, case-only rename and undo tests. |
| NetWiz, ProcWiz | Defer PortWiz and wider process monitoring until a concrete need arises. |
| DataWiz, JsonWiz, SortWiz | One later streaming data tool with projection, filtering and external sort. Benchmark beyond RAM first. |
| ImageWiz, ThumbWiz, MetaWiz, MediaWiz | One later media pipeline with format adapters, metadata preview and batch conversion. |
| RepoWiz, BuildWiz, EnvWiz | Start with DocWiz recipes using existing tools and BenchWiz. Extract a product if repeated workflows need state. |
| BackupWiz | Separate future product. Version history, retention, recovery and restore drills are a different guarantee from sync. |
| ServeWiz | Defer until there is an explicit sharing workflow with a clear lifetime and access model. |

## Build order and acceptance

### Wave 1 · Fix the everyday tools

- [ ] **W01** Compare `swz` against GNU du on identical files and flags. Test nested directories, links, sparse files, long and non-ASCII names, denied paths and multiple roots. Verify totals before comparing time. Record storage, cache state, sample count and peak memory.
- [x] **W02** Keep a simple summary for scripts. Add terminal browsing with expansion, back, sorting, filtering, help, resize and clean exit. Separate apparent bytes from allocated space. Explain unsupported accounting. Keep output usable when piped.
- [ ] **W03** Use each desktop app against a disposable project. Check narrow and large windows, keyboard-only flows, empty states, long paths, scaling, progress, interruption and recovery. Preserve shared Inter typography, product marks and color roles. Check that toolbar actions never overlap.
- [x] **W04** Test the installed clients through McpWiz, with a real MCP client, read-only and write-enabled roots, malformed arguments, missing tools and byte-exact restores. Keep startup and profile selection independent of personal test data.
- [x] **W05** Put incremental sync in CopyWiz. Preview new, changed, unchanged and conflicting paths. Compare source and destination identities before creating anything. Verify writes, handle failures explicitly and preserve extra files. Use the same planner for preview and execution.

### Shared desktop experience

- [x] **W05a** Use the same CoreWiz sidebar, page title, search box, cards, focus behavior and empty state in SearchWiz, SpaceWiz and ZipWiz. Use each product's accent. Open settings with Ctrl+, or Command+, and search within settings with Ctrl+F or Command+F. Support compact windows and keyboard navigation.
- [x] **W05b** Start with SearchWiz. Keep the first search simple. Make sources, index storage, startup and hotkeys easy to discover. Advanced preferences should explain what changes and persist across launches. A query like "shortcut" should take the user to the correct page.
- [x] **W05c** Check that SpaceWiz remembers scan preferences and ZipWiz respects creation defaults. Keep product data separate. Never move a real index or alter system associations during UI tests.

### Wave 2 · Four small Rust tools and a documentation home

- [ ] **W06** GrepWiz. Compare with ripgrep and GNU grep on a source tree, a large log and a tree with ignored directories. Check Unicode, CRLF, stdin, binary handling, context and replacement previews. Verify matching paths and lines independently of ordering.
- [ ] **W07** HashWiz. Measure tiny files and multi-gigabyte inputs separately. Compare the same algorithm with native SHA-256 and BLAKE3 tools. Detect manifest tampering, missing files, duplicate links and changes during reads. Keep duplicate discovery read-only.
- [ ] **W08** WatchWiz. Show create, modify, rename and remove events for a selected root. Test burst writes, atomic saves, rename pairs, polling, dropped-event handling and cancellation. Report missing events and p50/p95 delivery latency. Document OS differences.
- [x] **W09** BenchWiz. Repeat commands without a shell, preserve argument boundaries and report failures, raw timings and medians. Benchmark file I/O in newly created scratch files only. Record cache policy, flush semantics, bytes and rounds. Agent clients can interpret saved reports.
- [ ] **W10** DocWiz. Ship a searchable, keyboard-accessible guide for each product with install, verification, first result, recipes, examples, JSON schemas, error recovery, supported platforms and release links. Separate examples that need a development build. Test copied commands on clean fixtures.
- [ ] **W11** Publish each ready tool from a public Apache-2.0 repository after Windows, Linux and macOS package tests, checksum verification and a clean install. Connect the verified assets to StartWiz and DocWiz. Require an actual binary and supported version before advertising a backend to agents.

### Wave 3 · ApiWiz

- [ ] **A01** Compose HTTP requests in a native desktop client and CLI. Exercise GET and POST against a local fixture. Display status, timing, response headers, body and JSON with visible truncation.
- [ ] **A02** Save collections and resolve variables explicitly. Keep credentials out of exports and disable implicit process variable access for imported requests. Check invalid URLs, response limits, TLS validation and request timeouts.
- [ ] **A03** Exercise GUI and CLI packaging on Windows, Linux and macOS. Verify the docs against a loopback example and check the settings sidebar against the other desktop tools.

### Wave 4 · DiskWiz

The 0.1.0 scope is read-only inspection of physical disks, partition planning, JSON export and creation of new GPT image files. Plan operations do not change a physical disk. The later qualification steps below describe future work.

The desktop starts with a proportional disk map and a text table. Selecting an extent shows the physical device, stable identity, partition boundaries, volume, mount, filesystem, encryption status and supported actions. A second pane compares the current layout with the proposed layout. Users can reorder or discard pending steps before applying.

- [ ] **D01 · Inventory**. Implement a shared Rust storage graph with separate platform adapters. Windows uses storage management interfaces, Linux uses kernel block information and UDisks, macOS uses Disk Arbitration and disk utility metadata. Keep physical devices, partitions, containers, filesystems and mount points distinct. Test external drives, read-only media, empty disks and unknown formats.
- [ ] **D02 · Planner**. Simulate create, delete, format, label, mount, grow, shrink and move. Use checked integer sector arithmetic, alignment, reserved areas, minimum sizes and explicit dependencies. Detect stale plans using device identity and a layout fingerprint. Expose a reason when the installed backend cannot perform an action.
- [ ] **D03 · Image laboratory**. Exercise synthetic GPT and MBR images first, including 512-byte and 4 KiB sectors, an extended partition, unallocated gaps, damaged metadata and interrupted writes. Reopen with an independent reader. Verify boundaries and retained file hashes after every operation. Use disposable VMs for native filesystem testing.
- [ ] **D04 · Platform matrix**. Qualify each operation separately for Windows NTFS and exFAT, Linux ext4, XFS and Btrfs, and macOS APFS containers and volumes. Record supported, offline-only, read-only or unavailable per operation and platform. Native capabilities decide which buttons appear. Treat encrypted, RAID, boot, recovery and active swap volumes as inspection-only initially.
- [ ] **D05 · Controlled apply**. Keep the UI unprivileged. Use a short-lived native helper with a typed plan, explicit device and change review, and a fresh preflight immediately before applying. Stop on device changes or partial failure, persist a journal and show the last verified state. Distinguish reversible steps from permanent data loss. Validate recovery on disposable images and VMs before enabling physical writes.
- [ ] **D06 · Automation**. CLI and MCP can inspect layouts and explain a proposed plan. Keep device writes out of the agent interface. Publish a machine-readable capability table and a recovery guide with the first disk-changing release.

Platform references for qualification include [Windows Disk Management](https://learn.microsoft.com/en-us/windows-server/storage/disk-management/overview-of-disk-management), [Apple Disk Utility](https://support.apple.com/guide/disk-utility/partition-a-physical-disk-dskutl14027/mac), [UDisks partition operations](https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Partition.html) and the [GParted filesystem matrix](https://gparted.org/features.php).

## Shared engineering rules

Build engines, CLIs, native UI and MCP adapters in Rust. Reuse CoreWiz for genuinely shared controls and types. Keep thin platform packaging and browser-specific assets in their native formats. Each project must build independently from a locked checkout.

Treat normal output, JSON, streamed JSON Lines, stderr and exit codes as public interfaces. Document units, limits and partial results. A terminal control should have a keyboard equivalent and a noninteractive form. Keep paths as literal arguments and preserve spaces, Unicode and leading dashes. Agents get bounded responses, timeouts, explicit permissions and stable diagnostics.

Use the same inputs, modes, thread budgets and verification for every performance claim. Run cold and warm cases separately, rotate order and save raw results. Compare median and tail latency, memory, output size and correctness. Publish losses and ties beside wins. A faster run that missed files fails the test.

## End-to-end demos

1. **Why is this drive full?** Open SpaceWiz, drill into a folder, group duplicate candidates with HashWiz, then preview a verified CopyWiz sync to a scratch destination.
2. **Where did the build fail?** Watch a workspace, find error lines with GrepWiz, compare two build commands with BenchWiz and open the relevant DocWiz troubleshooting page.
3. **What does the local API return?** Open a saved ApiWiz request, set a loopback base URL, inspect the JSON and repeat the request in the terminal.
4. **Will this partition fit?** Choose a disposable disk image, plan a new volume in a free region, inspect the before-and-after map, apply in the image laboratory and verify preserved files.
