"""Launch a fresh terminal and capture each stage from outside its GUI process."""

import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
MACOS = sys.platform == "darwin"


def terminal_command(terminal):
    if terminal == "wezterm":
        gui = "/Applications/WezTerm.app/Contents/MacOS/wezterm-gui" if MACOS else "wezterm-gui"
        return [
            gui, "--skip-config",
            # The macOS runner has no accelerated OpenGL pixel format.
            "--config", 'front_end="WebGpu"' if MACOS else 'front_end="OpenGL"',
            "--config", "initial_cols=110",
            "--config", "initial_rows=30",
            "--config", "check_for_updates=false",
            "--config", "quit_when_all_windows_are_closed=true",
            "start", "--always-new-process", "--",
        ]
    gui = "/Applications/kitty.app/Contents/MacOS/kitty" if MACOS else "kitty"
    return [
        gui, "--config", "NONE",
        "-o", "remember_window_size=no",
        "-o", "initial_window_width=110c",
        "-o", "initial_window_height=30c",
        "-o", "macos_quit_when_last_window_closed=yes",
        "-o", "update_check_interval=0",
    ]


def capture_window(window, path):
    if MACOS:
        subprocess.run(["screencapture", "-x", "-o", f"-l{window}", path], check=True, timeout=10)
        return

    # Under Xvfb a mapped window can still be a solid color before its first frame.
    # Retry reading the window without sending any additional input to Serie.
    for attempt in range(4):
        if attempt:
            print(f"Empty frame for {path}, retrying", flush=True)
            time.sleep(1)
        subprocess.run(["import", "-window", window, path], check=True, timeout=10)
        colors = subprocess.check_output(["identify", "-format", "%k", path], timeout=5)
        if int(colors) > 1:
            return
    raise RuntimeError(f"Empty terminal screenshot: {path}")


def capture(app, directory, output):
    window = None
    for name in ("01-start", "02-scroll", "03-detail", "04-help", "05-back", "06-exit", "done"):
        marker = directory / name
        deadline = time.monotonic() + 45
        while not marker.exists():
            if app.poll() is not None:
                raise RuntimeError(f"Terminal exited before {name}")
            if time.monotonic() > deadline:
                raise TimeoutError(f"Waiting for {name}")
            time.sleep(0.05)
        if name == "done":
            break

        # A quiet PTY can precede the rendering of a full screen of images.
        time.sleep(2.5 if name in ("01-start", "05-back") else 0.5)
        path = output / f"{name}.png"
        if window is None:
            if MACOS:
                lookup = ["swift", HERE / "window.swift", str(app.pid)]
            else:
                lookup = ["xdotool", "search", "--onlyvisible", "--pid", str(app.pid)]
            window = subprocess.check_output(lookup, text=True, timeout=20).splitlines()[0]
        capture_window(window, path)
        print(f"Saved {path} ({path.stat().st_size} bytes)", flush=True)
        marker.unlink()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", choices=["wezterm", "kitty", "kitty-unicode"])
    parser.add_argument("repository", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    protocol = "kitty-unicode" if args.case == "kitty-unicode" else "auto"
    command = terminal_command(args.case)
    version = subprocess.check_output([command[0].removesuffix("-gui"), "--version"], text=True)
    print(version.strip(), flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        directory = Path(tmp)
        command.extend([
            sys.executable, HERE / "drive.py", directory,
            Path("target/debug/serie").resolve(), "-C", args.repository.resolve(), "-p", protocol,
        ])
        env = dict(os.environ, SERIE_CONFIG_FILE="/dev/null", TZ="UTC")
        with subprocess.Popen(command, env=env) as app:
            try:
                capture(app, directory, args.output)
                if app.wait(timeout=10):
                    raise RuntimeError(f"Terminal exited with status {app.returncode}")
            finally:
                if app.poll() is None:
                    app.terminate()
                log = directory / "session.log"
                if log.exists():
                    print(log.read_text())
                    (args.output / "session.log").write_text(version + log.read_text())


if __name__ == "__main__":
    main()
