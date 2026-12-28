<p align="center">
  <img src="../../.github/wiz-mark.svg" width="96" height="96" alt="">
</p>

<h1 align="center">Live mode</h1>

<p align="center">See a change in the app's window a moment after you save it.</p>

[CoreWiz](../../README.md) / [Shared Wiz instructions](README.md) / Live mode

[`scripts/live.py`](../../scripts/live.py) runs a Wiz desktop app from its code. When a file changes, it builds the app, opens the new window where the old one was, and closes the old one. It needs Python 3.10 or later, Git and Rust.

## Start it

Run it with the name of the app. `--from` is the folder that has the app checkouts, and is `~/repos` when you leave it out.

Use a disposable profile and sample files. On Windows and other desktops without X11 window control, live mode can stop the old process without a save prompt. Save work elsewhere first. Only run one watcher per app in a cache. Set a separate `XDG_CACHE_HOME` for another session, including on Windows.

```sh
python3 scripts/live.py SortWiz --from projects
```

Words after the name go to the app. This opens a folder in SortWiz after every change:

```sh
python3 scripts/live.py SortWiz ~/Pictures --from projects
```

For ContextWiz, use its project name to open the editor. For NoteWiz, pass an absolute path to an existing test vault. TermWiz starts a real shell, so use a test account with harmless startup scripts. Run each command from CoreWiz after checking out the projects.

```sh
python3 scripts/live.py ContextWiz --from projects
python3 scripts/live.py NoteWiz /tmp/example-vault --from projects
python3 scripts/live.py TermWiz --from projects
```

On Windows, use `py -3` in place of `python3` and a Windows path for the vault. To choose a worktree explicitly, run `py -3 scripts/live.py ContextWiz --from projects --folder projects/ContextWiz`.

On Linux you can also add desktop apps from the [workspace inventory](../../repositories.json) to the menu, such as "SortWiz Live". Only use trusted checkouts. Run this again after you change the script because the menu uses a copy in `~/.local/bin/wiz-live`.

```sh
python3 scripts/live.py --install --from ~/repos
```

An app that was started from the menu writes its messages here:

```sh
journalctl --user -fu wiz-live-sortwiz
```

Close the window to end live mode.

## What to expect

- The first build takes several minutes. All apps share one build folder, `~/.cache/wiz-live`, so the second app is quicker. After that only the changed code is built.
- The app starts again with each change, so it forgets what it does not save. Give it a folder or file as a word to get back to the same place.
- When a change does not build, the old window stays and a notification shows the first error. When a new version stops at the start, the old one stays too.
- On X11 with Wnck, an app can ask before its old window closes. Both windows stay open until you answer.
- If several checkouts of an app exist, such as worktrees next to each other, it takes the one with the newest work. `--folder` chooses one yourself.
- It does not write in the checkouts. It uses `--locked`, so run `cargo check` once after you change `Cargo.toml`.

## Change shared controls

Start the native DesignWiz gallery to see the components side by side. Save a change in `crates/wiz-ui` and check the new window. Pass a page such as `tile` after the project name to return to it after every build.

```sh
python3 scripts/live.py DesignWiz --from projects
```

The gallery uses its own manifest in `examples/gallery` and the controls in that same checkout. For the HTML version, open DesignWiz's `index.html` in a browser and refresh it after each change.

Live mode builds the app with the `wiz-ui` from your DesignWiz checkout, not with the revision in the app's `Cargo.toml`. A new color or button shows in every live app that is open. If the app does not build with that `wiz-ui`, live mode says so and uses the revision that the app asks for.

A change that looks right in live mode is not in the app yet. Merge it in DesignWiz first, and then update `rev` in the app.

## When an AI writes the code

1. Start live mode for the app before the first change, so that the person can follow along.
2. Save complete steps. Each saved step that builds appears on the screen.
3. Check for "Updated." in the log after a change, then look at the new window and try the changed control. A build failure can leave an older window on screen.
4. Leave the window open at the end, and say how to start it again.
5. Run the project's own checks as well. Live mode only shows that the code builds and that the window opens.

Do not start live mode for ExeWiz installers, disk writes or other work that changes the computer with test data in it.

## A new app

Give every app a safe way to preview its first window. Live mode looks for an executable with `eframe` in `Cargo.toml` or `desktop/Cargo.toml`. Set `default-run` when there are several executables with unrelated names. If the window opens with a word, as in `twz desktop`, add the app to `WORD` in the script. Document the command in the app's README. Test a launch, a visible change, recovery from a build error and closing the window.

Live mode skips ShellWiz, LoginWiz and the legacy StartWiz setup program. For ShellWiz use `shellwiz --preview` in an isolated profile. Its [Linux script](https://github.com/BatchRouter/ShellWiz/blob/dev/scripts/live.sh) controls the panel, so run it in a separate session. Test sign-in changes in a disposable virtual machine. For StartWiz run `npm run build` and serve `dist/` locally. For DocWiz run `cargo run --locked` and serve `site/` locally.

## Limits

The window keeps its place on Linux with X11 and the `Wnck` library. On Wayland, macOS and Windows the system decides where the new window goes. To test the watcher without opening a desktop window, run `python3 scripts/test_live.py` from CoreWiz.
