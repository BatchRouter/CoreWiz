# Design

Use [Wiz UI](../../crates/wiz-ui/src/lib.rs) for the shared egui palette, input height, text fields and indeterminate scan feedback. Verify changes in each affected app. Keep app-specific workflows and layouts with the app.

Lead with the user's current task. Show progress when a scan or transfer takes time, give errors actionable context, and keep recovery actions reachable. For destructive filesystem actions, make the target and consequence clear before confirmation and describe the outcome afterward. Keep keyboard navigation, focus states, readable contrast and native scaling in the review.

Use each product's public Wiz name consistently across UI, metadata and support links. Put platform-specific install options and commands next to the correct operating system. Verify installers, portable downloads, version labels and checksum links against the actual release. Link BatchRouter attribution to [batchrouter.com](https://batchrouter.com).
