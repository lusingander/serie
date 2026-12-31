"""Terminal launch options for the screenshot workflow."""

import sys

MACOS = sys.platform == "darwin"


def wezterm():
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


def kitty():
    gui = "/Applications/kitty.app/Contents/MacOS/kitty" if MACOS else "kitty"
    return [
        gui, "--config", "NONE",
        "-o", "remember_window_size=no",
        "-o", "initial_window_width=110c",
        "-o", "initial_window_height=30c",
        "-o", "macos_quit_when_last_window_closed=yes",
        "-o", "update_check_interval=0",
    ]


def ghostty():
    gui = "/Applications/Ghostty.app/Contents/MacOS/ghostty" if MACOS else "ghostty"
    return [
        gui, "--config-default-files=false",
        "--window-width=110", "--window-height=30",
        "--window-save-state=never",
        "--shell-integration=none",
        "--auto-update=off",
        "--quit-after-last-window-closed=true",
        "-e",
    ]


CASES = {
    "wezterm": (wezterm, "auto"),
    "kitty": (kitty, "auto"),
    "kitty-unicode": (kitty, "kitty-unicode"),
    "ghostty": (ghostty, "auto"),
    "ghostty-unicode": (ghostty, "kitty-unicode"),
}

if __name__ == "__main__":
    print(*CASES)
