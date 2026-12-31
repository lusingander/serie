"""Launch a fresh terminal and capture each stage from outside its GUI process."""

import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from terminals import CASES, MACOS, rex, run_in_rex, terminal_version

HERE = Path(__file__).resolve().parent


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
    parser.add_argument("case", choices=CASES)
    parser.add_argument("repository", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        directory = Path(tmp)
        launch, protocol = CASES[args.case]
        driver = [
            sys.executable, HERE / "drive.py", directory,
            Path("target/debug/serie").resolve(), "-C", args.repository.resolve(), "-p", protocol,
        ]
        command = launch(directory, driver)
        version = terminal_version(command[0])
        print(version, flush=True)
        if summary := os.getenv("GITHUB_STEP_SUMMARY"):
            with open(summary, "a") as f:
                f.write(f"| {args.case} | {version} | `{protocol}` |\n")

        env = dict(
            os.environ, HOME=tmp, XDG_CONFIG_HOME=directory / ".config",
            SERIE_CONFIG_FILE="/dev/null", TZ="UTC",
        )
        if launch is rex:
            # The default socket under ~/Library/Application Support exceeds
            # the 103-byte macOS limit with the runner's temporary home.
            env["REX_RUNTIME_DIR"] = tmp
        with subprocess.Popen(command, env=env) as app:
            try:
                if launch is rex:
                    run_in_rex(app, env, driver)
                capture(app, directory, args.output)
                # Rex keeps its workspace open after the driver exits.
                if launch is not rex and app.wait(timeout=10):
                    raise RuntimeError(f"Terminal exited with status {app.returncode}")
            except Exception:
                if app.poll() is None and not (args.output / "01-start.png").exists():
                    lookup = ["swift", HERE / "window.swift", str(app.pid)]
                    found = subprocess.run(lookup, capture_output=True, text=True, timeout=20)
                    if found.stdout.strip():
                        capture_window(found.stdout.strip(), args.output / "startup.png")
                raise
            finally:
                if app.poll() is None:
                    app.terminate()
                log = directory / "session.log"
                if log.exists():
                    print(log.read_text())
                    (args.output / "session.log").write_text(version + "\n" + log.read_text())


if __name__ == "__main__":
    main()
