# ZipWiz research and delivery plan

Plan a Rust, lossless, cross-platform BatchRouter archiver with the extension `.zwz`. Compare archive bytes, time, memory and restore behavior on the same inputs before choosing defaults. This research phase produces the proposal and test protocol.

The owner confirmed ZipWiz and `.zwz` after reviewing the existing archive software. Use a distinct signature, content-based recognition, and opt-in associations.

## Research checklist

- [x] R01 Compression methods and literature. Sol high investigator `zw_codecs` compared mainstream codecs, structured transforms, deduplication, extreme-density methods and recent adaptive policies. Primary sources and decisions are in the [research brief](../research/zipwiz/README.md).
- [x] R02 Benchmark design and competing tools. Sol high investigator `zw_bench` produced a randomized Windows pilot with 64 verified restores and an archive-versus-kernel test design. The planner also verified a pinned public-source layout experiment.
- [x] R03 Archive engineering and product delivery. Sol high investigator `zw_format` verified the competing extension, frame and seek-table specifications, Rust backend choices, and filesystem fidelity constraints.
- [x] R04 Planner synthesis and independent challenge. Sol high investigator `zw_format` reproduced the 27-cell source layout probe on the pinned input and identified distinctions between frame bytes and archive bytes, flat and paged index validation, and archive verification and source equivalence. The final plan incorporates those corrections.

## Second research round · combination benchmark

- [x] R05 Planner and corpus investigator researched content ordering, channel-aware prediction, fixed record transposition, bounded sample selection and post-deduplication delta coding. The [experiment protocol](../research/zipwiz/combinations/protocol.md) links findings to actual treatments or deferred ideas.
- [x] R06 Sol high codec investigator completed 80 registered lossless configurations, including a planner-authored content selector. Native release built, eight library tests passed and the runner checked real CLI round trips.
- [x] R07 Sol high corpus investigator independently rebuilt eight development workloads. Both manifests matched on 1,122 files and 80,845,293 bytes. Two additional transfer workloads use a frozen list of 11 recipes.
- [x] R08 Sol high runner investigator and planner executed the complete 80-recipe Rust screen, seven-round finalist confirmation, eleven fixed recipes on two fresh real-world datasets and all 80 on 100 MB enwik8. Raw archive sizes, timings, file counts and stable output digests are retained. The screen and finalist runs passed independent sample-order and median replay.
- [x] R09 Independent replay checked sample order, medians, input identities and size comparisons. The two filesystem runs verified 472 archive restores across 118 tool/workload cells. The [complete study](../research/zipwiz/combinations/README.md) records competitors that won, tradeoffs, raw samples, fixture provenance and replay instructions.
- [x] R10 Researched format capabilities, backend licensing and operation-specific limits. The owner selected study and plan first. The [CLI and desktop product plan](../research/zipwiz/product-plan.md) and [format matrix](../research/zipwiz/combinations/product-compatibility.md) describe phased implementation and usability, interoperability and release gates.

- [x] R11 Implemented and measured two additional Rust binaries for 16-byte measurement records and BF16 weights. Tested the recent Poppins/DietGPU layout against independent ordinary byte planes. All 80 main configurations also passed separate-process CLI round trips. Validated the file-table size experiment on four trees and compared 72 Blosc2 settings/workload pairs. The product plan translates the results into distinct engineering tasks with acceptance gates.

## Engineering sequence after the research

The product name and extension are ZipWiz and `.zwz`. Implementation items below remain open for the product. The [CLI and desktop plan](../research/zipwiz/product-plan.md) adds operation-specific format acceptance and user workflows. The [research brief](../research/zipwiz/README.md) records the source evidence, and the [benchmark protocol](../research/zipwiz/benchmark.md) defines fixtures, sweeps and promotion criteria. Keep each future worker in its own scope. The planner owns this checklist.

- [ ] Z01 / benchmark owner — First. ZipWiz `bench/` and fixture manifests.
  - Implement Rust harness, stock-tool adapters and result schema. Pin versions/licensing, partition projects, seal the curl and Nushell holdouts, fix the comparator selection, statistical stopping rule and thresholds. Reproduce both research pilots, independently verify hashes, and publish at least one ZIP/7z/tar.zst measurement from the same real tree with raw trial records.
- [ ] Z02 / format owner — In parallel with Z01. `spec/`, `crates/zipwiz-format/`, `fixtures/wire/`.
  - Define a provisional byte-level wire format, integer/length limits, version negotiation, signature distinct from existing ZwZ, directory/path rules, exactly how a pipe sees file boundaries, and a complete capped flat index. Provide annotated hex vectors and test an independent reader against them. Probe explicit foreign-format rejection on the same suffix.
- [ ] Z03 / codec owner — Z02 record interfaces. `crates/zipwiz-codecs/`.
  - Implement Stored/Zstd adapters, CPU portable decode, same-block raw fallback, bounded Zstd window and allocation, digest over decoded bytes. Pin and audit actual dependency versions. Round-trip empty, unaligned, random, already-compressed, max-size and large inputs. Cross-decode pinned Zstd vectors with Rust and reference implementations.
- [ ] Z04 / I/O owner — Z02 + Z03. `crates/zipwiz-archive/`.
  - Build ordered bounded workers, streaming create/extract, tail lookup, byte caps and spool cleanup. Add per-file baseline then switchable small-file grouping. Verify pipes and seekable files on identical inputs. Record bytes read and decoded for selected members; account for full index, memory, frame boundary overhead and CPU.
- [ ] Z05 / CLI and filesystem owner — Z04. `crates/zipwiz-cli/`, `crates/zipwiz-fs/`, CLI integration fixtures.
  - Create/list/select/extract/verify, progress, machine output, explicit overwrite policy, portable/strict metadata behavior. Require byte-exact file manifests, deterministic archive ordering for a fixed build/profile, and clean recovery after interruption, input changes or disk full. Validate safely confined paths on every supported filesystem.
- [ ] Z06 / research owner — Z01/Z04/Z05; frozen development splits. `bench/experiments/` and encoder policy module only.
  - Run layout × ordering, per-file versus grouped, capped sampling vs fixed Zstd and offline oracle. Charge all costs, publish gains and losses. Test cold/hot and single/multiworker. Stop adding complexity when a simpler candidate matches the frontier within uncertainty. Retain the baseline mode.
- [ ] Z07 / specialist experiments — After Z06; serial feature branches with a distinct codec/transform scope each.
  - Test small-record dictionaries, file dedup vs long-window Zstd, then CDC, typed transforms and optional faster/denser codecs. Freeze acceptance per family before holdout. Require exact decode and an attributable ablation for each proposal. A losing experiment is a completed measurement; it receives no stable wire ID.
- [ ] Z08 / independent verification — Z05; use separate compatibility and qualification fixtures and a held-back harness.
  - Verify archived file bytes against independent manifests, verify metadata on supported targets, malformed/truncated-input handling within resource caps, one-byte corruption signaling, reproducible-mode semantics, and reader compatibility across versions/architectures. Run real restores under NTFS, APFS and Linux filesystems and document unsupported features.
- [ ] Z09 / performance decision — Z06 and Z08; Z07 only if a candidate qualifies. No encoder tuning on holdout.
  - Run the preselected branch on both sealed trees against each frozen comparator; produce full archive bytes, memory, encode, restore and selective-extraction charts with uncertainty and artifacts. Document which of fast/balanced/dense meets which budget. If no claim survives, keep experimental status; revise the hypothesis on new development data.
- [ ] Z10 / desktop and distribution — CLI contracts stable after Z05; release depends on Z08/Z09. Separate `desktop/`, packaging and site scope.
  - Integrate shared Wiz UI. Exercise drag/drop, keyboard, progress and selective restore. Build native and portable packages, cross-OS compatibility and upgrade matrix across Windows/Linux/macOS x64 and ARM64, and verify scripts/checksums. Publish supported platform versions and a tested installation method for each.
- [ ] Z11 / maintainer and launch — Z08–Z10. ZipWiz governance/release; separate CoreWiz inventory and StartWiz catalog PRs after public downloads exist.
  - Public BatchRouter repo, Apache-2.0 plus notices, protected dev/main and release tags, code-owner review, native CI, versioned spec + golden archives. Test the tag from main and anonymous download/install/restore. Launch GitHub Pages with BatchRouter attribution, format ID guidance, benchmarks and StartWiz integration.

### Milestone decisions

- **First working prototype** = Z01–Z05. A user can create an experimental archive on one OS, restore it on another and verify against the source. Store/Zstd and two alternative layouts are sufficient for this milestone.
- **First performance decision** = Z06, Z08 and the held-out comparison in Z09. Select a default only after measuring complete archive bytes and the cost of reading one file. Report negative findings. Assign Z07 branches individually to investigate a specific measured weakness.
- **First public stable format** requires a written reader contract, self-contained files, recovery/failure semantics, compatibility vectors, a justified performance or access advantage and a maintained reader on every advertised platform. An experimental preview must be labeled separately. Freeze the format major version separately from application releases.
