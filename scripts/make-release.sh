#!/usr/bin/env bash
# Prepares the files of a GitHub release from the installers that CI built.
#
#   scripts/make-release.sh <tag> <folder with the downloaded build artifacts> <output folder>
#
# CI runs it for a version tag (.github/workflows/build.yml) and then publishes
# <output>/files/* as the release, with <output>/notes.md as its text. It:
#   - refuses a tag that is not "v" + the version in src-tauri/tauri.conf.json;
#   - gives the installers fixed names without a version number, so the newest release
#     always has the same download addresses (install.sh and the README rely on them);
#   - fetches the source code of the GPL and LGPL programs inside the installers (ffmpeg,
#     LAME, yt-dlp). Whoever hands out those programs has to offer their source from the
#     same place: see THIRD-PARTY-NOTICES.md;
#   - writes SHA256SUMS for all of it.
#
# Needs: curl, dpkg-deb, sha256sum. Runs on Linux only (it starts the Linux yt-dlp to ask
# for its version).
set -euo pipefail

USAGE="usage: make-release.sh <tag> <artifacts folder> <output folder>"
TAG="${1:?$USAGE}"
DIST="${2:?$USAGE}"
OUT="${3:?$USAGE}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
REPO="${GITHUB_REPOSITORY:-mdtahidulislam/video-downloader-desktop-rust-app}"

fail() {
  echo "make-release.sh: $*" >&2
  exit 1
}

# one <folder> <file name pattern>: prints the single file of that name under the folder.
one() {
  local found
  found="$(find "$1" -type f -name "$2")"
  if [ -z "$found" ] || [ "$(printf '%s\n' "$found" | wc -l)" -ne 1 ]; then
    fail "expected exactly one $2 under $1, found: ${found:-none}"
  fi
  printf '%s\n' "$found"
}

VERSION="$(sed -n 's/^  "version": "\(.*\)",$/\1/p' "$ROOT/src-tauri/tauri.conf.json")"
[ -n "$VERSION" ] || fail "could not read the version from src-tauri/tauri.conf.json."
[ "$TAG" = "v$VERSION" ] \
  || fail "the tag is $TAG but tauri.conf.json says version $VERSION. They have to agree."

[ ! -e "$OUT" ] || fail "$OUT already exists."
FILES="$OUT/files"
mkdir -p "$FILES"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# --- installers, under fixed names -------------------------------------------------------
# take <artifact> <file name pattern> <name in the release>
take() {
  local src
  src="$(one "$DIST/video-downloader-$1" "$2")"
  cp "$src" "$FILES/$3"
  echo "$3  <-  $src"
}
take linux-x64   '*.deb'      video-downloader-linux-amd64.deb
take linux-x64   '*.AppImage' video-downloader-linux-amd64.AppImage
take windows-x64 '*.exe'      video-downloader-windows-x64-setup.exe
take macos-arm64 '*.dmg'      video-downloader-macos-arm64.dmg
take macos-x64   '*.dmg'      video-downloader-macos-x64.dmg

# --- source code of the bundled GPL/LGPL programs ----------------------------------------
# The versions are the ones the build script pins, so the two cannot drift apart.
BUILD_SCRIPT="$ROOT/scripts/build-ffmpeg-mini.sh"
FFMPEG_VER="$(sed -n 's/^VER="${FFMPEG_VERSION:-\(.*\)}"$/\1/p' "$BUILD_SCRIPT")"
LAME_VER="$(sed -n 's/^LAME_VER="\(.*\)"$/\1/p' "$BUILD_SCRIPT")"
LAME_SHA256="$(sed -n 's/^LAME_SHA256="\(.*\)"$/\1/p' "$BUILD_SCRIPT")"
[ -n "$FFMPEG_VER" ] && [ -n "$LAME_VER" ] && [ -n "$LAME_SHA256" ] \
  || fail "could not read the ffmpeg and LAME versions from scripts/build-ffmpeg-mini.sh."

curl -fL --retry 3 -sS -o "$FILES/ffmpeg-$FFMPEG_VER.tar.xz" \
  "https://ffmpeg.org/releases/ffmpeg-$FFMPEG_VER.tar.xz"
curl -fL --retry 3 -sS -o "$FILES/lame-$LAME_VER.tar.gz" \
  "https://downloads.sourceforge.net/project/lame/lame/$LAME_VER/lame-$LAME_VER.tar.gz"
[ "$(sha256sum "$FILES/lame-$LAME_VER.tar.gz" | cut -d' ' -f1)" = "$LAME_SHA256" ] \
  || fail "checksum mismatch for lame-$LAME_VER.tar.gz."

# yt-dlp: the version is whatever the build put into the installer, so ask that binary.
# (Each platform's build fetches the newest yt-dlp on its own. They run within minutes of
# each other, so the Linux one stands for all of them.)
dpkg-deb -x "$FILES/video-downloader-linux-amd64.deb" "$WORK/deb"
YTDLP_BIN="$(one "$WORK/deb" yt-dlp)"
YTDLP_VER="$("$YTDLP_BIN" --version)"
[ -n "$YTDLP_VER" ] || fail "the bundled yt-dlp did not report a version."
curl -fL --retry 3 -sS -o "$FILES/yt-dlp-$YTDLP_VER.tar.gz" \
  "https://github.com/yt-dlp/yt-dlp/releases/download/$YTDLP_VER/yt-dlp.tar.gz"

# --- checksums ---------------------------------------------------------------------------
(cd "$FILES" && sha256sum -- * > "$WORK/SHA256SUMS")
mv "$WORK/SHA256SUMS" "$FILES/SHA256SUMS"

# --- the release text --------------------------------------------------------------------
sed -e "s|@REPO@|$REPO|g" -e "s|@TAG@|$TAG|g" -e "s|@YTDLP@|$YTDLP_VER|g" \
  -e "s|@FFMPEG@|$FFMPEG_VER|g" -e "s|@LAME@|$LAME_VER|g" > "$OUT/notes.md" <<'EOF'
## Install

On Ubuntu, Debian and Linux Mint, one command installs it:

```bash
curl -fsSL https://raw.githubusercontent.com/@REPO@/main/install.sh | sudo bash
```

On other systems, download the file for your system and open it:

| System | File |
|---|---|
| Ubuntu, Debian, Linux Mint | `video-downloader-linux-amd64.deb` (the command above installs this one) |
| Other Linux distributions | `video-downloader-linux-amd64.AppImage` |
| Windows 10 and 11 | `video-downloader-windows-x64-setup.exe` |
| macOS 13 or newer, Apple Silicon | `video-downloader-macos-arm64.dmg` |
| macOS 13 or newer, Intel | `video-downloader-macos-x64.dmg` |

The Windows and macOS installers have not been tried on a real machine yet. Step-by-step
instructions are in the [README](https://github.com/@REPO@/blob/@TAG@/README.md).

## Third-party software

The installers contain **yt-dlp @YTDLP@** (GNU GPL, version 3 or later) and
**FFmpeg @FFMPEG@** with **LAME @LAME@** (GNU LGPL, version 2.1 or later). They are separate
programs and stay under their own licences: see
[THIRD-PARTY-NOTICES.md](https://github.com/@REPO@/blob/@TAG@/THIRD-PARTY-NOTICES.md).
Their source code is attached to this release: `ffmpeg-@FFMPEG@.tar.xz`,
`lame-@LAME@.tar.gz` and `yt-dlp-@YTDLP@.tar.gz`.
EOF

echo
echo "Release $TAG is ready in $OUT:"
ls -la "$FILES"
