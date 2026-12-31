"""Run inside the GUI terminal. Forward Serie's PTY output without interpreting images."""

import errno
import os
from pathlib import Path
import pty
import select
import sys
import termios
import time
import tty


def write(fd, data):
    while data:
        data = data[os.write(fd, data):]


def redraw(master, key=b"", *, until=None, pause=0.2):
    """Wait for output to settle, forwarding terminal replies such as cursor position."""
    write(master, key)
    output = bytearray()
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        ready, _, _ = select.select([master, 0], [], [], pause)
        if not ready and output and (until is None or until(output)):
            return output
        if 0 in ready:
            write(master, os.read(0, 4096))
        if master in ready:
            try:
                data = os.read(master, 65536)
            except OSError as error:
                # Linux reports the closed slave as EIO. macOS returns EOF.
                if error.errno != errno.EIO:
                    raise
                data = b""
            if not data:
                if until and until(output):
                    return output
                raise RuntimeError(f"Unexpected PTY closure: {output[-200:]!r}")
            write(1, data)
            output.extend(data)
    raise TimeoutError(f"No settled output after {key!r}: {output[-200:]!r}")


def capture(directory, name):
    # The external process removes this marker after it has taken the screenshot.
    marker = directory / name
    marker.touch()
    deadline = time.monotonic() + 30
    while marker.exists():
        if time.monotonic() > deadline:
            raise TimeoutError(f"Waiting for screenshot {name}")
        time.sleep(0.05)


def drive(directory, command):
    # Give the GUI time to map its window and apply the initial resize before
    # Serie sends any images. Resizing afterwards can discard their placements.
    time.sleep(1.5)
    rows, cols = termios.tcgetwinsize(0)
    print(f"{cols}x{rows} TERM={os.getenv('TERM')} TERM_PROGRAM={os.getenv('TERM_PROGRAM')}")
    pid, master = pty.fork()
    if pid == 0:
        termios.tcsetwinsize(0, (rows, cols))
        os.execv("/bin/sh", ["sh", "-c", """
            before=$(stty -g)
            echo "Before running Serie"
            "$@"
            status=$?
            if [ "$before" = "$(stty -g)" ]; then tty=restored; else tty=changed; fi
            echo "After running Serie (exit=$status, tty=$tty)"
            exit "$status"
        """, "sh", *command])

    saved = termios.tcgetattr(0)
    try:
        tty.setraw(0)
        # A slow first render may pause after entering the alternate screen.
        first = redraw(master, until=lambda data: b"\x1b[?1049h" in data and (
            b"\x1b]1337;File=" in data or b"\x1b_Ga=T" in data
        ))
        print("Inline images:", first.count(b"\x1b]1337;File="))
        print("Kitty images:", first.count(b"\x1b_Ga=T"))
        print("Unicode placeholders:", first.count(chr(0x10EEEE).encode()))
        capture(directory, "01-start")

        # Give the terminal all intermediate frames, including changes in graph width.
        for _ in range(22):
            redraw(master, b"\x05", pause=0.06)  # Ctrl+E
        capture(directory, "02-scroll")
        redraw(master, b"\r")
        capture(directory, "03-detail")
        redraw(master, b"\r")
        redraw(master, b"?")
        capture(directory, "04-help")
        redraw(master, b"?")
        capture(directory, "05-back")

        last = redraw(master, b"q", until=lambda data: b"After running Serie" in data)
        capture(directory, "06-exit")
        _, status = os.waitpid(pid, 0)
        if status or b"\x1b[?1049l" not in last or b"exit=0, tty=restored" not in last:
            raise RuntimeError(f"Serie did not restore the terminal: {last[-200:]!r}")
        (directory / "done").touch()
    finally:
        os.close(master)
        termios.tcsetattr(0, termios.TCSANOW, saved)


if __name__ == "__main__":
    directory = Path(sys.argv[1])
    sys.stdout = sys.stderr = (directory / "session.log").open("w", buffering=1)
    drive(directory, sys.argv[2:])
