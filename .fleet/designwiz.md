# DesignWiz in CoreWiz

The shared library belongs to CoreWiz. The web package and an interactive gallery sit alongside its presentation assets. The Windows consumer is the local ShellWiz prototype. Existing application revisions remain pinned.

- [x] Inventory and ownership. The coordinator checked the upstream dev branch at a357711 and assigned separate Rust, HTML and consumer work.
- [x] Desktop controls. The surfaces worker wrote the selection module. The coordinator integrated it into wiz-ui with spacing tokens. Tests cover disabled, pointer, keyboard, accessibility and narrow states.
- [x] Web styles. The personalization worker supplied the gallery and CSS. The coordinator verified all 14 palettes, keyboard controls, reset, form validation and width at 360, 820 and 1280 pixels in Chrome.
- [x] Verification. Formatting, strict Clippy and 24 workspace tests passed. The two integration tests use the shared website and DesignWiz stylesheets. All 18 library tests passed from the unpacked wiz-ui archive. npm test and npm pack passed. The archives are local.
- [x] Consumer. The Windows worker integrated Setup and KeyWiz. The coordinator adopted the controls in FileWiz and ShellWiz and verified 94 release tests and actual Windows renders. The SpaceWiz development checklist tracks the Windows build and distribution separately.
