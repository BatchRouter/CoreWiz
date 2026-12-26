<p align="center">
  <img src="../../.github/wiz-mark.svg" width="96" height="96" alt="">
</p>

<h1 align="center">Live mode</h1>

<p align="center">See a change in the app's window a moment after you save it.</p>

[CoreWiz](../../README.md) / [Shared Wiz instructions](README.md) / Live mode

[`scripts/live.py`](../../scripts/live.py) runs a Wiz desktop app from its code. When a file changes, it builds the app, opens the new window where the old one was, and closes the old one. It needs Python 3.10 or later, Git and Rust.

## Start it

Run it with the name of the app. `--from` is the folder that has the app checkouts, and is `~/repos` when you leave it out.

```sh
python3 scripts/live.py SortWiz --from projects
```

Words after the name go to the app. This opens a folder in SortWiz after every change:

```sh
python3 scripts/live.py SortWiz ~/Pictures --from projects
```

On Linux you can also put all apps in the menu, such as "SortWiz Live". Run this again after you change the script, because the menu uses a copy in `~/.local/bin/wiz-live`.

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
- An app with unsaved work can ask before its old window closes. Both windows are open until you answer.
- If several checkouts of an app exist, such as worktrees next to each other, it takes the one with the newest work. `--folder` chooses one yourself.
- It does not write in the checkouts. It uses `--locked`, so run `cargo check` once after you change `Cargo.toml`.

## Change shared controls

Live mode builds the app with the `wiz-ui` from your DesignWiz checkout, not with the revision in the app's `Cargo.toml`. A new color or button shows in every live app that is open. If the app does not build with that `wiz-ui`, live mode says so and uses the revision that the app asks for.

A change that looks right in live mode is not in the app yet. Merge it in DesignWiz first, and then update `rev` in the app.

## When an AI writes the code

1. Start live mode for the app before the first change, so that the person can follow along.
2. Save complete steps. Each saved step that builds appears on the screen.
3. Read the log after a change. "Updated." means that the new window is open.
4. Leave the window open at the end, and say how to start it again.
5. Run the project's own checks as well. Live mode only shows that the code builds and that the window opens.

Do not start live mode for ExeWiz installers, disk writes or other work that changes the computer with test data in it.

## A new app

Nothing has to be added to the app. Live mode finds the package that uses `eframe` in `Cargo.toml` or `desktop/Cargo.toml`. If the window opens with a word, as in `twz desktop`, add the app to `WORD` in the script.

ShellWiz is the desktop itself and has [a script of its own](https://github.com/BatchRouter/ShellWiz/blob/dev/scripts/live.sh). DocWiz and DesignWiz are web pages. Use `npm run dev` or open the page in a browser.

## Limits

The window keeps its place on Linux with X11 and the `Wnck` library. On Wayland, macOS and Windows the system decides where the new window goes. Live mode has been used on Linux only so far.
