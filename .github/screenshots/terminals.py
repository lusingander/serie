"""Terminal launch options for the screenshot workflow."""

from pathlib import Path
import plistlib
import shlex
import subprocess
import sys
import time

MACOS = sys.platform == "darwin"


def terminal_version(executable):
    if executable.endswith(("/iTerm2", "/Rex")):
        with (Path(executable).parents[1] / "Info.plist").open("rb") as f:
            info = plistlib.load(f)
        version = info["CFBundleShortVersionString"]
        build = info["CFBundleVersion"]
        suffix = f" ({build})" if build != version else ""
        return f"{Path(executable).name} {version}{suffix}"

    binary = executable.removesuffix("-gui")
    version = subprocess.check_output([binary, "--version"], text=True, timeout=10).splitlines()[0]
    if not MACOS and binary == "ghostty":
        # The Ubuntu build reports a placeholder revision such as 1.3.0-dev+0000000.
        package = subprocess.check_output(["dpkg-query", "-W", "-f=${Version}", "ghostty"], text=True)
        version += f" (Ubuntu {package})"
    return version


def wezterm(_home, driver):
    gui = "/Applications/WezTerm.app/Contents/MacOS/wezterm-gui" if MACOS else "wezterm-gui"
    return [
        gui, "--skip-config",
        # The macOS runner has no accelerated OpenGL pixel format.
        "--config", 'front_end="WebGpu"' if MACOS else 'front_end="OpenGL"',
        "--config", "initial_cols=110",
        "--config", "initial_rows=30",
        "--config", "check_for_updates=false",
        "--config", "quit_when_all_windows_are_closed=true",
        "start", "--always-new-process", "--", *driver,
    ]


def kitty(_home, driver):
    gui = "/Applications/kitty.app/Contents/MacOS/kitty" if MACOS else "kitty"
    return [
        gui, "--config", "NONE",
        "-o", "remember_window_size=no",
        "-o", "initial_window_width=110c",
        "-o", "initial_window_height=30c",
        "-o", "macos_quit_when_last_window_closed=yes",
        "-o", "update_check_interval=0", *driver,
    ]


def ghostty(_home, driver):
    gui = "/Applications/Ghostty.app/Contents/MacOS/ghostty" if MACOS else "ghostty"
    return [
        gui, "--config-default-files=false",
        "--window-width=110", "--window-height=30",
        "--window-save-state=never",
        "--shell-integration=none",
        "--auto-update=off",
        "--quit-after-last-window-closed=true",
        "-e", *driver,
    ]


def rio(home, driver):
    gui = "/Applications/rio.app/Contents/MacOS/rio" if MACOS else "rio"
    config = home / ".config/rio/config.toml"
    config.parent.mkdir(parents=True)
    config.write_text("[window]\ncolumns = 110\nrows = 30\n")
    return [gui, "-e", *driver]


def iterm2(_home, driver):
    # iTerm2 passes --command to the login shell as a single command string.
    return [
        "/Applications/iTerm.app/Contents/MacOS/iTerm2",
        "-SUEnableAutomaticChecks", "NO",
        "-OpenNoWindowsAtStartup", "YES",
        "-QuitWhenAllWindowsClosed", "YES",
        # iTerm2 shares this prompt for inline display and downloads. Answer Yes
        # just for the process displaying the generated fixture, without defaults write.
        "-NoSyncSuppressDownloadConfirmation", "YES",
        "-NoSyncSuppressDownloadConfirmation_selection", "0",
        "--command=" + shlex.join(map(str, driver)),
    ]


def rex(_home, _driver):
    return ["/Applications/Rex.app/Contents/MacOS/Rex", "-SUEnableAutomaticChecks", "NO"]


def run_in_rex(app, env, driver):
    # The GUI can connect more than once before creating its first session.
    # A fresh runtime has no other sessions. Open a focused tab in this one.
    cli = ["rex", "--autostart=false", "--timeout", "2s"]
    deadline = time.monotonic() + 30
    error = ""
    while app.poll() is None and time.monotonic() < deadline:
        sessions = subprocess.run(
            [*cli, "ls", "-q", "--short=false"],
            env=env, text=True, capture_output=True, timeout=5,
        )
        if sessions.returncode == 0 and sessions.stdout.strip():
            session, = sessions.stdout.splitlines()
            subprocess.run([
                *cli, "run", "-s", session, "--shell=none",
                "--env", "SERIE_CONFIG_FILE", "--env", "TZ", "--", *driver,
            ], env=env, check=True, timeout=10)
            break
        error = sessions.stderr.strip()
        time.sleep(0.5)
    else:
        if app.poll() is not None:
            raise RuntimeError(f"Rex exited with status {app.returncode} before opening a session")
        raise RuntimeError(f"No Rex session appeared: {error}")

    # Server focus and the tab displayed by the Mac client can differ. Select
    # the newly appended tab in the GUI before the driver starts Serie.
    time.sleep(0.5)
    clients = subprocess.check_output(
        [*cli, "client", "ls", "-s", session, "-q", "--short=false"],
        env=env, text=True, timeout=5,
    )
    for client in clients.splitlines():
        result = subprocess.run(
            [*cli, "-C", client, "do", "client.tab.goto", "index=-1"],
            env=env, timeout=5,
        )
        if result.returncode == 0:
            return
    raise RuntimeError("Could not select the Serie tab in the Rex GUI")


CASES = {
    "wezterm": (wezterm, "auto"),
    "kitty": (kitty, "auto"),
    "kitty-unicode": (kitty, "kitty-unicode"),
    "ghostty": (ghostty, "auto"),
    "ghostty-unicode": (ghostty, "kitty-unicode"),
    "rio": (rio, "auto"),
}

if MACOS:
    CASES["iterm2"] = (iterm2, "auto")
    CASES["rex"] = (rex, "auto")
    CASES["rex-unicode"] = (rex, "kitty-unicode")

if __name__ == "__main__":
    print(*CASES)
