#!/usr/bin/env bash
# Installs the newest release of Video Downloader on Ubuntu, Debian, Linux Mint and other
# systems that use apt:
#
#   curl -fsSL https://raw.githubusercontent.com/mdtahidulislam/video-downloader-desktop-rust-app/main/install.sh | sudo bash
#
# It downloads the .deb of the newest release from GitHub, checks it against the release's
# SHA-256 list, and installs it with apt. Run the same command again to upgrade.
# Remove the app with:  sudo apt remove video-downloader
#
# To install one particular release instead of the newest, set VD_RELEASE_URL to its
# download address, for example
#   https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/releases/download/v0.1.0
set -euo pipefail

REPO="mdtahidulislam/video-downloader-desktop-rust-app"
DEB="video-downloader-linux-amd64.deb"
APPIMAGE="video-downloader-linux-amd64.AppImage"
TMP=""

fail() {
  echo "install.sh: $*" >&2
  exit 1
}

cleanup() {
  if [ -n "$TMP" ]; then rm -rf "$TMP"; fi
}

# Everything happens in main(), which is called on the last line. When the script is piped
# into bash, nothing runs before all of it has arrived.
main() {
  local base="${VD_RELEASE_URL:-https://github.com/$REPO/releases/latest/download}"

  [ "$(uname -s)" = "Linux" ] || fail "this installer is for Linux."
  [ "$(uname -m)" = "x86_64" ] \
    || fail "only 64-bit Intel/AMD (x86_64) is built; this machine is $(uname -m)."
  command -v apt-get >/dev/null 2>&1 \
    || fail "apt was not found. On this system use the AppImage instead: $base/$APPIMAGE"
  command -v curl >/dev/null 2>&1 || fail "curl is needed. Install it with: sudo apt install curl"
  [ "$(id -u)" -eq 0 ] || fail "it has to run as root. Put 'sudo' before 'bash'."

  TMP="$(mktemp -d)"
  trap cleanup EXIT
  # apt reads the file as its own unprivileged user.
  chmod 755 "$TMP"

  echo "Downloading Video Downloader..."
  curl -fL --retry 3 --progress-bar -o "$TMP/$DEB" "$base/$DEB" \
    || fail "could not download $base/$DEB"
  curl -fsSL --retry 3 -o "$TMP/SHA256SUMS" "$base/SHA256SUMS" \
    || fail "could not download $base/SHA256SUMS"

  local expected actual
  expected="$(awk -v name="$DEB" '$2 == name { print $1 }' "$TMP/SHA256SUMS")"
  actual="$(sha256sum "$TMP/$DEB" | cut -d' ' -f1)"
  if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
    fail "the download does not match the release's checksum. Nothing was installed."
  fi
  echo "Checksum OK. Installing..."

  chmod 644 "$TMP/$DEB"
  # stdin is the script itself when it is piped in; apt must not read from it.
  apt-get install -y "$TMP/$DEB" </dev/null

  echo
  echo "Video Downloader is installed."
  echo "Start it from the applications menu, or run: video-downloader"
}

main "$@"
