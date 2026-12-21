# Wiz suite goal and release checklist

Updated 21 December 2026. Start here after a handoff. The [suite audit](../docs/wiz-audit.md) covers each repository. The [release ledger](../docs/ewz-coverage.md) covers each published tag. Keep the [earlier rollout record](wiz-suite.md) intact.

## Reusable goal

> Make every Wiz product easy to install, open and automate on every system it supports. Begin in CoreWiz. Read this checklist, repositories.json, the current shared instructions and each affected project's guidance. Check the real checkouts, open changes, release tags, asset digests and CI before assuming an item is still open or complete. Preserve in-flight work, user settings, signatures, historical tags and release assets. Work in each owning repository. Use reviewed promotion and release paths.
>
> Start with observable behavior. A user can download a verified installer, double-click the application to get a useful native window, or run its EWZ from a terminal with normal arguments, streams and exit codes. A TUI may remain the main interface. Document the separately supported desktop, terminal and agent operations. Keep one recognizable README structure and link only to files that actually exist. Benchmark the job users care about. Say which option was fastest only when reproducible, comparable measurements justify the claim.
>
> Develop ExeWiz toward one portable, versioned source package per application. On each supported computer, build the same reviewed input into a local native program. Keep existing precompiled installers working during this research. For the new native profile exclude bundled application executables, WebAssembly, emulation, interpreters and hidden fallback to a runtime. Start with one shared SDK contract and thin bindings. Use one sample app implemented independently in each language, one set of expected results and a separate real application to challenge the design.
>
> Exercise every supported language on native Windows, macOS and Linux, each on x64 and ARM64 where available. Record what was actually tested. A build, an extracted package, a working terminal command, a rendered desktop and a working hardware device are separate results. Treat an unavailable target as untested. Extend the test matrix when another OS or language gains an adapter.
>
> Install the latest compatible Wiz releases for the local user. Configure McpWiz with explicit trusted executables and narrow permissions. Prove real tool calls work. Keep development builds distinguishable from releases. When a task is blocked, record the specific reason, the evidence needed to clear it and the next independent task. Continue with the highest-impact unfinished work. Update this checklist with commit, run, artifact or release evidence after each milestone. Finish only when every applicable acceptance check has evidence or the owner has explicitly revised the scope.

## Resume in this order

1. Check current revisions and open reviews for [ExeWiz #17](https://github.com/BatchRouter/ExeWiz/pull/17), [McpWiz #25](https://github.com/BatchRouter/McpWiz/pull/25) and [StartWiz #81](https://github.com/BatchRouter/StartWiz/pull/81). Resolve any failed OS jobs before publishing. ExeWiz #17 includes work from #16. Check ancestry before merging either.
2. Run `python3 scripts/ewz/audit.py --repos ..` from CoreWiz for sibling clones. Use `--repos projects` for the standard nested layout. Refresh the release ledger with `--refresh` and review the diff. Recheck coverage after every publication.
3. Pick an unchecked item. Record the repository, exact candidate revision and targeted tests. Keep local, hosted and published evidence distinct. Move completed work through feature PR → dev → test → main where those branches exist, then tag the reviewed release commit using the repository version. Require the applicable checks and approvals. Never force-push or retag.
4. To reproduce an installer, use the [packaging guide](../scripts/ewz/README.md). To reproduce the source experiment, follow the [Tally lab](https://github.com/BatchRouter/ExeWiz/blob/codex/ewz-terminal/sdk/conformance/README.md). Keep a failed candidate out of download links.

## Inventory, presentation and performance

- [x] Reconcile all 20 independent repositories with the [inventory](../repositories.json). Check branch and local edits before changing each project.
- [x] Audit 136 releases, including 25 previews. Compare 77 selected payloads against publisher checksums and GitHub's asset digests. See the [tag ledger](../docs/ewz-coverage.md).
- [x] Align all 20 candidate READMEs to Install, Quick start, Features, Research and benchmarks, Build from source, The Wiz family and License. Remove missing TaskWiz downloads and correct unchecked StartWiz choices.
- [ ] Land the README changes, recheck default branches, verify site and guide parity, and anonymously open each advertised download and checksum.
- [x] Make the historical offline link generator verify that the release and all requested files are published before writing. Regression tests cover missing assets and unchanged files.
- [ ] Refresh every StartWiz pin, including the missing TaskWiz entry. Compare the website, desktop, terminal, scripts, package managers and McpWiz install plan against identical released versions and CPU coverage.
- [ ] For each product, record its primary workload and competing tools or baseline in the audit. Compare equal answers on the same fixtures, options, system, power mode and cache state. Retain raw data, versions, median, p95, sample count, peak memory and failure rates. Separate first build, cold start, warm start and useful work.
- [ ] Promote only supported speed claims to the README, website and release notes. Include the winning workload, versions, date and source. If a competitor wins, profile the bottleneck, improve the implementation and repeat.

## Installer and application acceptance

- [x] Build local EWZ candidates for the 16 native app releases plus StartWiz. Check 69 target trees, including Windows-only previews. Install 14 Linux x64 candidates in disposable profiles and run their terminal help through the foreground runner. [Packaging details](../scripts/ewz/README.md)
- [ ] Run the real desktop entry of every installer on every declared target. Verify correct icon, first useful window, keyboard navigation, scaling, dark/light themes, file picker, cancellation, close and reopen. Keep process, shell and disk tests on disposable data and accounts. Use TaskWiz demo mode.
- [ ] Verify first install, double-click association, upgrade with existing settings, damaged download, denied permission, offline behavior, rollback, clean removal and reinstall. Preserve user data and prior file associations.
- [ ] Check CLI/TUI invocation through EWZ with spaces, Unicode, redirected stdin, stdout/stderr separation, nonzero exits, Ctrl+C, working directory and repeated launches. Supply explicit commands for the three Windows GUI previews if supported. Test macOS companion access to bundled resources.
- [ ] Package the documentation and gallery as useful offline experiences. Keep source crates and reusable design resources available in their native distribution channels. Verify a meaningful desktop example for CoreWiz separately from its library API.
- [ ] Integrate packaging into each release workflow. Fail closed on missing targets, incorrect architecture, missing notices, digest mismatch, stale version or absent desktop or CLI entry. Test clean and upgrade installs from the exact published bytes. Add integrity manifests and verified publisher identity where available.
- [ ] Publish verified installers for current supported versions. For immutable historical releases use a separate indexed collection tied to the exact original tag and digest. For each historical version, record missing platforms and genuine packaging blockers. Never relabel a newer binary as an older build.
- [ ] Verify release downloads anonymously, recompute checksums, compare exact asset names, validate URLs and update the ledger. Local files and CI artifacts do not count as published installers.

## Native execution and SDK

- [x] Review existing research. Keep the [native execution paper](https://github.com/BatchRouter/ExeWiz/blob/codex/ewz-terminal/research/reports/Native%20execution%20for%20ExeWiz.md) and [qualification paper](https://github.com/BatchRouter/ExeWiz/blob/codex/ewz-terminal/research/reports/Testing%20native%20EWZ%20applications.md) with the source.
- [x] Run a single 631-byte Go fixture on [six native hosts](https://github.com/BatchRouter/ExeWiz/actions/runs/50813590065). Run [24 initial behavior checks](https://github.com/BatchRouter/ExeWiz/actions/runs/50815725874) for C, C++, Go and Rust.
- [x] Create eight source-only Tally packages. On Linux x64 verify transitions, failure paths, storage, text bytes, RGBA and PCM. Compare eight windows on an isolated display. C, C++, C#, Go, Java and Rust used native output. Python and JavaScript still used their runtimes.
- [ ] Complete the expanded six-host run. Record toolchain identity, input digest, native header and architecture, actual runtime dependencies, child exit, and any excluded combinations. Repeat through the desktop on each supported OS. Native macOS and Windows jobs need appropriate hosts. Linux containers alone cannot supply either kernel.
- [ ] Extend the common test set with independent numeric oracles, malformed text, paths, errors, concurrency and cancellation. Check image decoding, GPU device loss, input methods, accessibility, audio playback, device changes, suspend and battery on physical machines.
- [ ] Define a versioned manifest, dependency and SDK compatibility rules, target capabilities, deterministic output contract and explicit unsupported-feature errors. Decide on additional language adapters from real workloads. Split an SDK repository only for a demonstrated independent release or maintenance need.
- [ ] Build an independent application outside the fixed fixtures. Compare against a direct native build. Prove offline compiler provisioning, resource limits, restricted build permissions, verified dependency provenance, trusted cache invalidation and recovery before accepting third-party source.
- [ ] Qualify desktop signing, notarization and file-origin rules. Validate locally compiled programs on clean standard-user accounts. Document remaining restrictions per OS. Do not claim universal native support from fixture success.

## Local setup and agent access

- [x] Install the newest Linux-compatible releases for this workstation. Check all 14 command versions. Keep CoreWiz source packages, DocWiz manuals and DesignWiz resources local. FileWiz, KeyWiz and ShellWiz have Windows-only releases.
- [x] Register the tested McpWiz build in Codex separately from the released binary. Verify 14 read-only tools, 13 available Linux backends, independent hashes for all 20 README files, a content search, a dry-run install plan and rejection outside the workspace.
- [ ] Check direct discovery in a newly connected Codex client, then repeat against the promoted McpWiz release. Confirm disabled capabilities stay hidden. Test authorized writes on generated data, API allowlists against a local test endpoint, demo process listing and Windows desktop controls separately.
- [ ] Verify every app's supported operations are discoverable through typed MCP tools or documented as guide-only. Cover missing executables, unsupported OS, permission denial, cancellation, timeouts, output bounds, protocol compatibility and upgrade discovery.
- [x] Open all 14 installed Linux application windows on a private display. Verify both EWZ file types resolve to ExeWiz and opening the Rust sample through the desktop requests permission to build.
- [ ] Recheck all installed versions after upstream releases. Keep release candidates opt-in.

## Evidence required before closing an item

Record the product and version, source commit, host OS and CPU, exact command or UI action, expected and actual result, link to raw evidence, known limits, and next action for any gap. Omit credentials, user files and private process data. Preserve failures and mark replaced evidence with the newer revision. The checkboxes above describe only the stated milestone.
