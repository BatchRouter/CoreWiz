#!/usr/bin/env python3
"""Runs a Wiz app from its code and updates its window when the code changes.

    live.py SortWiz        run one app until you close its window
    live.py SortWiz ~/Pictures
                           the same, and open this folder in it
    live.py DesignWiz      open the native gallery of shared controls
    live.py --install      add desktop previews to the Linux menu

It takes the checkout with the newest work, builds outside of it and changes
nothing in it. All apps share one build folder. A change in DesignWiz, such as a
button or a color, shows in every app that is open.
"""

import argparse
import itertools
import json
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

# These start in the terminal and open their window with this word.
WORD = {"ApiWiz", "BenchWiz", "GrepWiz", "HashWiz", "McpWiz", "TaskWiz", "WatchWiz"}
# A desktop session, sign-in screen or installer must not restart on a save.
SEPARATE = {"shellwiz", "loginwiz", "startwiz"}
# Without this a window is slow to draw. The rest is quicker to build as it is.
DRAWING = "epaint egui emath ecolor skrifa read-fonts font-types vello_cpu vello_common fearless_simd kurbo".split()
CACHE = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache") / "wiz-live"
DATA = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share")
UI = "crates/wiz-ui"


def say(text):
    print(time.strftime("%T"), text, flush=True)


def tell(app, text):
    """For the person who looks at the window and not at the log."""
    say(text)
    if shutil.which("notify-send"):
        subprocess.run(["notify-send", "--app-name", f"{app} Live", f"{app} Live", text], check=False)


def git(folder, *arguments):
    done = subprocess.run(["git", "-C", folder, *arguments], capture_output=True, text=True)
    return done.stdout if done.returncode == 0 else ""


def files(folder):
    names = git(folder, "ls-files", "-co", "--exclude-standard", "-z").split("\0")
    return [Path(folder, name) for name in names if name]


def times(paths):
    """Changes when one of these files is saved or removed."""
    seen = {}
    for path in paths:
        try:
            about = path.stat()
            seen[path] = (about.st_mtime_ns, about.st_size)
        except OSError:
            pass
    return seen


def state(folders):
    """Changes when a file is saved, added or removed."""
    return times(path for folder in folders for path in files(folder))


def newest(root, app):
    """The checkout somebody worked in last."""

    def age(folder):
        changed = [line[3:] for line in git(folder, "status", "--porcelain").splitlines()]
        times = [(folder / name).stat().st_mtime for name in changed if (folder / name).exists()]
        return max([float(git(folder, "log", "-1", "--format=%ct") or 0), *times])

    found = [root / app, *root.glob(f".worktrees/{app}-*")]
    return max((folder for folder in found if (folder / ".git").exists()), key=age, default=None)


def program(app, folder):
    """The manifest, the package, the program and the words that open the window."""
    if app.lower() in SEPARATE:
        return None
    manifests = (folder / "Cargo.toml", folder / "desktop/Cargo.toml")
    if app == "DesignWiz":
        manifests = (folder / "examples/gallery/Cargo.toml",)
    for manifest in manifests:
        if not manifest.exists():
            continue
        told = subprocess.run(
            ["cargo", "metadata", "--no-deps", "--format-version=1", "--manifest-path", manifest],
            capture_output=True, text=True,
        )
        for package in json.loads(told.stdout or '{"packages": []}')["packages"]:
            if not any(needs["name"] == "eframe" for needs in package["dependencies"]):
                continue
            programs = {each["name"] for each in package["targets"] if "bin" in each["kind"]}
            if not programs:
                continue
            default = package["default_run"]
            if app in WORD:
                if default in programs:
                    return manifest, package["name"], default, ["desktop"]
                continue
            names = (app.lower(), f"{app.lower()}-desktop")
            named = next((name for name in sorted(programs) if name.lower() in names), None)
            target = named or default or (next(iter(programs)) if len(programs) == 1 else None)
            if target in programs:
                return manifest, package["name"], target, []
    return None


class Screen:
    """Puts the new window where the old one was. Without the library, or on
    Wayland, the system chooses the place."""

    def __init__(self):
        self.wnck = None
        if os.environ.get("DISPLAY"):
            try:
                import gi

                gi.require_version("Gtk", "3.0")
                gi.require_version("Wnck", "3.0")
                from gi.repository import Gtk, Wnck

                Gtk.init([])
                self.gtk, self.wnck = Gtk, Wnck
            except (ImportError, ValueError):
                pass

    def look(self):
        screen = self.wnck.Screen.get_default()
        while self.gtk.events_pending():
            self.gtk.main_iteration()
        screen.force_update()
        return screen

    def window(self, process):
        if not self.wnck or not process:
            return None
        return next((each for each in self.look().get_windows() if each.get_pid() == process.pid), None)

    def active(self):
        return self.look().get_active_window() if self.wnck else None

    def place(self, new, old, active):
        kind = self.wnck.WindowMoveResizeMask
        if old.is_maximized():
            new.maximize()
        else:
            x, y, width, height = old.get_client_window_geometry()
            new.set_geometry(self.wnck.WindowGravity.STATIC, kind.X | kind.Y | kind.WIDTH | kind.HEIGHT, x, y, width, height)
        if old.is_minimized():
            new.minimize()
        elif active and active.get_xid() != old.get_xid():
            # Whoever is typing somewhere else goes on typing there.
            active.activate(self.gtk.get_current_event_time())
        self.look()

    def close(self, window):
        window.close(self.gtk.get_current_event_time())
        self.look()


class Live:
    def __init__(self, app, folder, design, arguments):
        self.app, self.folder = app, folder
        # The gallery already has a path dependency on its own UI, even in a worktree.
        self.design = None if app == "DesignWiz" else design
        found = program(app, folder)
        if not found:
            sys.exit(f"{app} has no window to show.")
        self.manifest, self.package, self.name, words = found
        self.words = words + arguments
        self.home = CACHE / "run" / app
        shutil.rmtree(self.home, ignore_errors=True)
        self.number = 0
        self.now = None
        self.file = None
        self.screen = Screen()

    def build(self):
        """The new program, or None when there is none."""
        command = ["nice", "-n", "5"] if shutil.which("nice") else []
        command += [
            "cargo", "build", "--locked", "-j", str(max(2, (os.cpu_count() or 4) // 2)),
            "--manifest-path", self.manifest, "--target-dir", CACHE / "target",
            "--package", self.package, "--bin", self.name, "--message-format", "short", "--profile", "live",
            "--config", 'profile.live.inherits="dev"', "--config", "profile.live.debug=0",
        ]
        for part in DRAWING:
            command += ["--config", f"profile.live.package.{part}.opt-level=2"]
        if self.design:
            command += ["--config", f"paths={json.dumps([str(self.design / UI)])}"]
        done = subprocess.run(command, capture_output=True, text=True, cwd=self.folder)
        if done.returncode:
            print(done.stderr, file=sys.stderr, flush=True)
            problem = next((line for line in done.stderr.splitlines() if "error" in line), "")
            if self.design and not self.file:
                say("It does not fit the DesignWiz in this folder. Using the one it asks for.")
                self.design = None
                return self.build()
            tell(self.app, f"The change does not build. {problem[:200]}")
            return None
        made = CACHE / "target/live" / (self.name + ".exe" * (os.name == "nt"))
        if self.file and self.file.read_bytes() == made.read_bytes():
            say("Nothing changed.")
            return None
        self.number += 1
        # The window belongs to the app with this file name, so it stays.
        file = self.home / str(self.number) / made.name
        file.parent.mkdir(parents=True)
        shutil.copy2(made, file)
        return file

    def start(self, file):
        clean = {key: value for key, value in os.environ.items() if key != "DESKTOP_STARTUP_ID"}
        return subprocess.Popen([file, *self.words], cwd=Path.home(), env=clean)

    def swap(self, file):
        old, before, active = self.screen.window(self.now), self.now, self.screen.active()
        new = self.start(file)
        if before and before.poll() is None:
            # Without the library nothing tells when the new window is there.
            for _ in range(80 if self.screen.wnck else 20):
                time.sleep(0.1)
                shown = self.screen.window(new)
                if shown or new.poll() is not None:
                    break
            if new.poll() == 0:
                # Only one of this app can be open, so the old one goes first.
                self.close(before, old)
                new = self.start(file)
            elif new.poll() is not None:
                return tell(self.app, "The new version stopped at the start. The last one stays open.")
            else:
                if shown and old:
                    self.screen.place(shown, old, active)
                self.close(before, old)
        if self.file:
            shutil.rmtree(self.file.parent, ignore_errors=True)
        self.now, self.file = new, file
        say("Updated.")

    def close(self, process, window):
        """Asks like the button in the corner does, so nothing unsaved is lost."""
        if window:
            self.screen.close(window)
            try:
                process.wait(5)
            except subprocess.TimeoutExpired:
                # It asks something, or it is finishing its work.
                tell(self.app, "The old window is still open. Close it when it is done.")
        else:
            process.terminate()
            process.wait()

    def run(self):
        watched = [self.folder] + [self.design] * bool(self.design)
        say(f"Building {self.folder}. The first time takes a few minutes.")
        seen = state(watched)
        file = self.build()
        if not file:
            sys.exit(1)
        self.swap(file)
        say("Running. Save a file to update it.")
        for turn in itertools.count(1):
            time.sleep(0.5)
            if self.now and self.now.poll() is not None:
                if self.now.returncode == 0:
                    return say("Closed.")
                tell(self.app, "It crashed. It opens again after the next change.")
                self.now = None
            # Asking git for new files costs more than looking at the known ones.
            now = times(seen) if turn % 6 else state(watched)
            if now == seen:
                continue
            # Wait until an editor or a checkout has written everything.
            while time.sleep(0.4) or (later := state(watched)) != now:
                now = later
            seen = now
            say("Building the change.")
            if file := self.build():
                self.swap(file)


def previews(root, core):
    """Only add known desktop apps from the workspace to the menu."""
    inventory = json.loads((core / "repositories.json").read_text(encoding="utf-8"))
    apps = inventory["projects"] + inventory.get("previewProjects", [])
    for app in sorted(each["name"] for each in apps):
        if (checkout := newest(root, app)) and program(app, checkout):
            yield app


def install(root):
    script = Path.home() / ".local/bin/wiz-live"
    script.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(__file__, script)
    script.chmod(0o755)
    menu = DATA / "applications"
    menu.mkdir(parents=True, exist_ok=True)
    core = newest(root, "CoreWiz") or Path(__file__).resolve().parents[1]
    marks = core / "site/assets"
    for app in previews(root, core):
        unit = f"wiz-live-{app.lower()}"
        entry = [
            "[Desktop Entry]", "Type=Application", f"Name={app} Live",
            f"Comment=Runs {app} from the code and updates it when the code changes",
            f'Exec=systemd-run --user --quiet --collect --unit={unit} "{script}" --from "{root}" {app}',
            f"Icon={marks / f'{app.lower()}.svg'}", "Terminal=false", "Categories=Development;", "",
        ]
        (menu / f"com.batchrouter.WizSuite.{app}Live.desktop").write_text("\n".join(entry))
        print(f"{app} Live")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("app", nargs="?", help="such as SortWiz")
    parser.add_argument("arguments", nargs="*", help="what the app gets, such as a folder")
    parser.add_argument("--from", dest="root", type=Path, default=Path.home() / "repos", help="the folder with all checkouts")
    parser.add_argument("--folder", type=Path, help="use this checkout")
    parser.add_argument("--install", action="store_true", help="add desktop previews to the Linux menu")
    choice = parser.parse_args()
    os.environ["PATH"] += f"{os.pathsep}{Path.home() / '.cargo/bin'}"
    if choice.install:
        return install(choice.root)
    if not choice.app:
        parser.error("which app?")
    if choice.app.lower() in SEPARATE:
        parser.error(f"{choice.app} needs an isolated preview. See AI/instructions/live.md.")
    folder = choice.folder or newest(choice.root, choice.app)
    if not folder:
        sys.exit(f"There is no {choice.app} in {choice.root}.")
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
    design = newest(choice.root, "DesignWiz")
    live = Live(choice.app, folder.resolve(), design if design and (design / UI).exists() else None, choice.arguments)
    try:
        live.run()
    except KeyboardInterrupt:
        pass
    finally:
        if live.now and live.now.poll() is None:
            live.close(live.now, live.screen.window(live.now))


if __name__ == "__main__":
    main()
