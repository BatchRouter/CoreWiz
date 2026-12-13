# McpWiz 0.1.0

Build a local Rust MCP server for using the public Wiz suite from an AI client. Publish source, versioned binaries and a documentation website under BatchRouter. Keep inputs, dependencies and examples within public Wiz, publicly licensed sources and synthetic fixtures.

- [x] M01 Establish the Apache-2.0 product, dev/main, maintainer controls, version tags and workspace inventory. The public Apache-2.0 repository uses dev as its default branch. The five suite rulesets protect dev, main, and release tags. The workspace inventory includes McpWiz.
- [ ] M02 Implement the stdio server, capability discovery, configuration, process limits and workspace policy. Protocol worker mcp_protocol (Sol high). Verify with a real MCP client and process tests.
- [ ] M03 Map real public SearchWiz, CopyWiz, SpaceWiz and ZipWiz commands to typed operations. Adapter worker mcp_adapters (Sol high). Return actionable unavailable-tool errors, support paths with spaces, and verify real search, copy, scan and archive workflows.
- [ ] M04 Provide reproducible Windows, Linux and macOS binaries, SHA-256 manifests, simple installation, tagged publishing and hosted native CI. Distribution worker mcp_distribution (Sol high). Exercise actual release packages and a clean install.
- [ ] M05 Publish a suite-styled website, README, practical client connection guides and an accurate tool and trust reference. Docs worker mcp_docs (Sol high). Verify links, desktop and phone layouts, and examples with the shipped executable.
- [ ] M06 Register McpWiz in CoreWiz and StartWiz, with a working public installer route. Suite worker mcp_suite (Sol high) and Fleet. Verify workspace discovery and the deployed catalog.
- [ ] M07 Verification worker mcp_qa (Sol high) and Fleet independently verify tool behavior, limits, real backends and third-party client interoperability. Review the release diff, promote through dev/main and publish the exact reviewed version. Verify public artifacts, SHA-256 and live website.
