# CoreWiz mount field inspector

Try the shared desktop controls and mount decoder together. The window updates as you type. It only works on the two fields you provide. It never mounts a drive or contacts a share.

Use stable Rust from the CoreWiz checkout. On Linux, install the development packages for a native egui window, including a C linker, pkg-config, X11 or Wayland, xkbcommon and OpenGL. The example has its own Cargo lockfile so users of the two source crates can build them without a desktop stack.

```sh
cd examples/desktop
cargo test --locked
cargo run --locked --release
```

Open the built `target/release/corewiz-mounts` executable directly to return to the window. Windows uses the `.exe` suffix. With a custom `CARGO_TARGET_DIR`, look in its `release` directory.

Change the filesystem from `cifs` to `ext4`. The network rule no longer matches. Choose **Reset example** to restore the original fields. Press Escape to close.

## Check the same input from a terminal

In a POSIX shell or PowerShell, run this from the example directory.

```sh
cargo run --locked --release -- --inspect cifs '//studio/Project\040files'
```

The expected output is

```text
Network mount
"//studio/Project files"
```

The classifier reads the original Linux mountinfo source field. The display decodes each octal escape once. It quotes text, escapes control characters and shows the full byte sequence in hexadecimal if the result is invalid UTF-8. A missing match leaves the mount type unresolved. Invalid arguments exit with code 2.

This development example is separate from the published source packages and the offline source viewer.

## Check the Linux accessibility dependencies

The example has its own lockfile. Use `--locked` to build it with the reviewed D-Bus fixes, including `zbus` 5.19.2 and `zvariant` 5.15.2. From this directory, check the Linux dependency paths after an update. Both should include `accesskit_unix`.

```sh
cargo tree --locked --target x86_64-unknown-linux-gnu -i zbus
cargo tree --locked --target x86_64-unknown-linux-gnu -i zvariant
```
