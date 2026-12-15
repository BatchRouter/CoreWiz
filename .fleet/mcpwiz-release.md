# McpWiz releases

## McpWiz 0.2.0

The [0.2.0 release](https://github.com/BatchRouter/McpWiz/releases/tag/v0.2.0) connects MCP clients to the public Wiz catalog. [Client setup](https://github.com/BatchRouter/McpWiz/blob/v0.2.0/docs/clients.md) and [tool reference](https://github.com/BatchRouter/McpWiz/blob/v0.2.0/docs/tools.md) describe all 21 operations and their permissions.

- [x] M08 Matched `wiz_status` and `wiz_guide` to all 18 public projects. The [SDK tests](https://github.com/BatchRouter/McpWiz/tree/v0.2.0/tests/e2e) exercise 11 published CLIs, workspace boundaries, write permissions and approved local GETs. The three Windows desktop launchers were also verified on a separate desktop.
- [x] M09 The [promotion](https://github.com/BatchRouter/McpWiz/pull/15) and [release](https://github.com/BatchRouter/McpWiz/actions/runs/49465489206) passed six native builds and six bundle installation checks. All nine public assets matched their digests. The registry bundle matched the published SHA-256. A default connection lists 13 operations, increasing to 17 with writes enabled. Network and desktop actions require separate configuration.
- [x] M10 Checked the [McpWiz site](https://batchrouter.github.io/McpWiz/), all 20 pages in [DocWiz 0.1.2](https://github.com/BatchRouter/DocWiz/releases/tag/v0.1.2) online and offline, and the [StartWiz 0.2.1](https://github.com/BatchRouter/StartWiz/releases/tag/v0.2.1) catalog and launchers. An isolated Linux installation selected McpWiz and GrepWiz together, then found a known line through the MCP server.

## McpWiz 0.1.0

Build a local Rust MCP server for using the public Wiz suite from an AI client. Publish source, versioned binaries and a documentation website under BatchRouter. Keep inputs, dependencies and examples within public Wiz, publicly licensed sources and synthetic fixtures.

- [x] M01 Establish the Apache-2.0 product, dev/main, maintainer controls, version tags and workspace inventory. The public Apache-2.0 repository uses dev as its default branch. The five suite rulesets protect dev, main, and release tags. The workspace inventory includes McpWiz.
- [x] M02 Implement the stdio server, capability discovery, configuration, process limits and workspace policy. Protocol worker mcp_protocol (Sol high). Verify with a real MCP client and process tests.
- [x] M03 Map real public SearchWiz, CopyWiz, SpaceWiz and ZipWiz commands to typed operations. Adapter worker mcp_adapters (Sol high). Return actionable unavailable-tool errors, support paths with spaces, and verify real search, copy, scan and archive workflows.
- [x] M04 Provide reproducible Windows, Linux and macOS binaries, SHA-256 manifests, simple installation, tagged publishing and hosted native CI. Distribution worker mcp_distribution (Sol high). Exercise actual release packages and a clean install.
- [x] M05 Publish a suite-styled website, README, practical client connection guides and an accurate tool and trust reference. Docs worker mcp_docs (Sol high). Verify links, desktop and phone layouts, and examples with the shipped executable.
- [x] M06 Register McpWiz in CoreWiz and StartWiz, with a working public installer route. Suite worker mcp_suite (Sol high) and Fleet. Verify workspace discovery and the deployed catalog.
- [x] M07 Verification worker mcp_qa (Sol high) and Fleet independently verify tool behavior, limits, real backends and third-party client interoperability. Review the release diff, promote through dev/main and publish the exact reviewed version. Verify public artifacts, SHA-256 and live website.

## Verification

- A clean CoreWiz bootstrap cloned the public McpWiz development branch. Running it again recognized the checkout, and all five bootstrap tests passed.
- The official Python MCP client exercised the four published Windows x64 and Linux x64 backends with synthetic inputs. Read-only and write-enabled clients, scoped filename search, folder totals, Unicode file copies, and archive restoration passed. The fixture's original SearchWiz index stayed intact.

- Rust checks passed on Windows and Linux, including process cancellation, bounded output, link rejection and atomic new destinations. The default read-only connection advertises five tools. Enabling writes adds verified copying, archive creation with three presets, and extraction.

- The [six-target release candidate](https://github.com/BatchRouter/McpWiz/actions/runs/49054632605) passed native package checks. The official MCP Python client ran all four published backends on Windows x64, Linux x64 and both macOS architectures. Windows ARM64 and Linux ARM64 ran the native package and stdio tests. A clean Linux container also compiled the source with the declared minimum Rust 1.88.

The [stable promotion](https://github.com/BatchRouter/McpWiz/pull/2) passed its required checks. Protected tag [v0.1.0](https://github.com/BatchRouter/McpWiz/tree/v0.1.0) points to stable commit `3e7bea28eda4caed9dd277e7dd30ada763bdd0c0` with the reviewed source tree.

- The [tagged release job](https://github.com/BatchRouter/McpWiz/actions/runs/49055983000) published six native archives, the POSIX installer and the SHA-256 manifest. Anonymous downloads verified all eight GitHub digests, all seven entries in the manifest, and the platform headers in all six executables (11,155,366 bytes of downloads). The published Linux installer completed a fresh stdio session, and the tagged Cargo installation on Windows reported version 0.1.0.

- A Microsoft Defender custom scan (engine 1.1.26110.6, definitions 1.465.67.0) of the two published Windows ZIPs and their extracted executables reported no threats. The Windows ZIP SHA-256 values were `c87ea19e5ca8980896d2a0fd020c43b5546ba6225733bcf4c8ce00b75048d8eb` (x64) and `30d0872402b75d1218b8265f2ecfeafe636fa1a159680ef0642e0b0951c5dd29` (ARM64). Both executables are unsigned. [Publisher checksums](https://github.com/BatchRouter/McpWiz/releases/download/v0.1.0/SHA256SUMS)

- The [McpWiz website](https://batchrouter.github.io/McpWiz/) and [StartWiz catalog entry](https://batchrouter.github.io/StartWiz/#product-mcp) are live. All five product site files matched the reviewed release after the published manifest enabled its Scoop button. The product Pages environment allows deployments from main. [Product deployment](https://github.com/BatchRouter/McpWiz/actions/runs/49056640710) · [Catalog deployment](https://github.com/BatchRouter/StartWiz/actions/runs/49056618149)

- Isolated Windows x64 tests installed McpWiz through the literal public Scoop URL, then installed the server and four published backends with the documented stable-manifest recipe. The official MCP client started the installed server through its Scoop shim, discovered all four backends on PATH, counted the 40-byte fixture and found its filename. Uninstall removed the packages and shims. [Install guide](https://github.com/BatchRouter/McpWiz/blob/v0.1.0/docs/install.md) · [Verified manifest](https://github.com/BatchRouter/StartWiz/blob/14751cd06a11819612f47cb61d5ee4f7e8582092/bucket/mcpwiz.json)
