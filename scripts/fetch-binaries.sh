#!/usr/bin/env bash
# Puts the engine binaries the installer ships into src-tauri/binaries/:
#   - yt-dlp: the official release binary for this platform, checked against the release's
#     SHA-256 list. The newest release by default; pin one with YTDLP_VERSION=2026.11.23.
#     Its licence list (LICENSES-yt-dlp.txt) is fetched for the same release.
#   - ffmpeg: on Windows, the mini build that is already in the repository. On Linux it has
#     to be built once with scripts/build-ffmpeg-mini.sh (this script says so if missing).
#
# Run before `cargo tauri build`.
#
# Run:  scripts/fetch-binaries.sh
set -euo pipefail

VERSION="${YTDLP_VERSION:-latest}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="$ROOT/src-tauri/binaries"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)          ASSET="yt-dlp_linux";         YTDLP="yt-dlp";     FFMPEG="ffmpeg" ;;
  Linux-aarch64)         ASSET="yt-dlp_linux_aarch64"; YTDLP="yt-dlp";     FFMPEG="ffmpeg" ;;
  Darwin-*)              ASSET="yt-dlp_macos";         YTDLP="yt-dlp";     FFMPEG="ffmpeg" ;;
  MINGW*|MSYS*|CYGWIN*)  ASSET="yt-dlp.exe";           YTDLP="yt-dlp.exe"; FFMPEG="ffmpeg.exe" ;;
  *) echo "No yt-dlp binary is known for $(uname -s)-$(uname -m)." >&2; exit 1 ;;
esac

if [ "$VERSION" = "latest" ]; then
  BASE="https://github.com/yt-dlp/yt-dlp/releases/latest/download"
else
  BASE="https://github.com/yt-dlp/yt-dlp/releases/download/$VERSION"
fi

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

mkdir -p "$OUT_DIR"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# --- yt-dlp ------------------------------------------------------------------------------
curl -fsSL --retry 3 -o "$TMP/SHA2-256SUMS" "$BASE/SHA2-256SUMS"
EXPECTED="$(awk -v name="$ASSET" '$2 == name { print $1 }' "$TMP/SHA2-256SUMS")"
if [ -z "$EXPECTED" ]; then
  echo "The release's checksum list has no entry for $ASSET." >&2
  exit 1
fi

if [ -f "$OUT_DIR/$YTDLP" ] && [ "$(sha256 "$OUT_DIR/$YTDLP")" = "$EXPECTED" ]; then
  echo "yt-dlp is already the $VERSION release."
else
  echo "Downloading $ASSET ($VERSION)..."
  curl -fL --retry 3 --progress-bar -o "$TMP/$ASSET" "$BASE/$ASSET"
  if [ "$(sha256 "$TMP/$ASSET")" != "$EXPECTED" ]; then
    echo "Checksum mismatch for $ASSET. Not installing it." >&2
    exit 1
  fi
  install -m 755 "$TMP/$ASSET" "$OUT_DIR/$YTDLP"
  echo "Checksum OK."
fi

# --- yt-dlp's licence list ---------------------------------------------------------------
# The standalone yt-dlp binaries carry third-party code and are GPLv3+ as a whole (see
# THIRD-PARTY-NOTICES.md). The list of those licences, as published for the very release
# that was just fetched, has to ship next to the binary. (Its name must not start with
# "yt-dlp": CI runs the binary as `yt-dlp*`.)
# (A Windows program ends its lines with CR LF; the CR must not end up in the URL.)
YTDLP_TAG="$("$OUT_DIR/$YTDLP" --version | tr -d '\r')"
curl -fsSL --retry 3 -o "$TMP/licences.txt" \
  "https://raw.githubusercontent.com/yt-dlp/yt-dlp/$YTDLP_TAG/THIRD_PARTY_LICENSES.txt"
install -m 644 "$TMP/licences.txt" "$OUT_DIR/LICENSES-yt-dlp.txt"
echo "Licence list of yt-dlp $YTDLP_TAG fetched."

# --- ffmpeg ------------------------------------------------------------------------------
if [ ! -f "$OUT_DIR/$FFMPEG" ] && [ "$FFMPEG" = "ffmpeg.exe" ]; then
  cp "$ROOT/source/ffmpeg-mini/ffmpeg.exe" "$OUT_DIR/ffmpeg.exe"
fi
if [ ! -f "$OUT_DIR/$FFMPEG" ]; then
  echo "ffmpeg is missing from $OUT_DIR. Build it with scripts/build-ffmpeg-mini.sh." >&2
  exit 1
fi

ls -la "$OUT_DIR"
