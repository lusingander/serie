#!/usr/bin/env bash
set -euo pipefail

# macOS follows Homebrew. Stable kitty 0.51.1 needs accelerated OpenGL,
# so use the Metal-enabled nightly on the hosted runner.
if [[ "$RUNNER_OS" == macOS ]]; then
    # A stale cask can cause Rex to update between its two sessions.
    brew update --quiet
    brew install --cask wezterm kitty@nightly ghostty rio iterm2 rex-app
    exit 0
fi

# Ghostty follows Ubuntu. Pin the other Linux x86_64 releases with their SHA-256.
wezterm=20240203-110809-5046fc22
wezterm_sha256=86358dab5794a4fb63f7c91dd68d4fdc3da58faad648a58fc77d2bd51c7b0686
kitty=0.51.1
kitty_sha256=d309be978f017dbdcccae175d281092fefe7c8bc64478fa620581604ab0b53c0
rio=0.6.1
rio_sha256=0ce976d2a1fcf2d6c314703f306ab40248f25778aec870fbfe45edeedb6a954e

cd "$RUNNER_TEMP"
download() {
    local file=$1 checksum=$2 url=$3
    curl -fsSL --retry 3 -o "$file" "$url"
    echo "$checksum  $file" | sha256sum -c
}

download wezterm.deb "$wezterm_sha256" \
    "https://github.com/wezterm/wezterm/releases/download/$wezterm/wezterm-$wezterm.Ubuntu22.04.deb"
download kitty.txz "$kitty_sha256" \
    "https://github.com/kovidgoyal/kitty/releases/download/v$kitty/kitty-$kitty-x86_64.txz"
download rio.deb "$rio_sha256" \
    "https://github.com/raphamorim/rio/releases/download/v$rio/rioterm_${rio}_amd64_x11.deb"

mkdir kitty
tar -xJf kitty.txz -C kitty
echo "$RUNNER_TEMP/kitty/bin" >> "$GITHUB_PATH"

sudo apt-get update
sudo apt-get install -y xvfb xauth xdotool imagemagick fonts-dejavu-core \
    libegl1 libegl-mesa0 libgl1-mesa-dri mesa-vulkan-drivers \
    ./wezterm.deb ghostty ./rio.deb
