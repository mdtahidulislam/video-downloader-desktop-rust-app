#!/usr/bin/env bash
# Builds the tiny ffmpeg that Video Downloader ships on Linux and macOS, and puts it in
# src-tauri/binaries/ffmpeg. On Linux it is fully static, so it runs on any distribution.
# macOS has no static system libraries, so there it links only the libraries every Mac has.
#
# It contains ONLY what the app needs:
#   - join video + audio streams into .mp4 (stream copy, no re-encode = no quality loss)
#   - change container (.webm/.ts -> .mp4) by copying streams
#   - encode MP3 for the "Audio only (MP3)" option
# Network, filters, video encoders/decoders, ffprobe and ffplay are all left out.
#
# The configure flags must stay the same as the Windows build in
# source/ffmpeg-mini/build_ffmpeg_mini.sh, so every platform behaves alike.
#
# Needs: a C compiler, make, curl, xz, gpg (and zlib1g-dev on Linux). Nothing is installed
# system-wide and no sudo is needed. Both source archives are verified before use: ffmpeg against its release
# signing key, LAME (the MP3 encoder) against a pinned SHA-256.
#
# Run:  scripts/build-ffmpeg-mini.sh
set -euo pipefail

VER="${FFMPEG_VERSION:-9.1}"
# FFmpeg's release signing key. The source archive is rejected unless it is signed by it.
SIGNING_KEY="FCF986EA15E6E293A5644F10B4322F04D67658D8"
LAME_VER="3.100"
LAME_SHA256="ddfe36cab873794038ae2c1210557ad34857a4b6bdc515785d1da9e175b1da1e"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/src-tauri/binaries/ffmpeg"
# ffmpeg's configure cannot handle spaces in paths, so the build happens outside the repo.
WORK="${WORK:-$HOME/.cache/vd-ffmpeg-build}"

case "$(uname -s)" in
  Linux)
    STATIC="-static"
    JOBS="$(nproc)"
    ;;
  Darwin)
    STATIC=""
    JOBS="$(sysctl -n hw.ncpu)"
    # Oldest macOS the binary must run on. Keep it equal to `minimumSystemVersion` in
    # src-tauri/tauri.conf.json (13.0: the first macOS whose webview accepts the app's
    # Content Security Policy).
    export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-13.0}"
    ;;
  *) echo "This script builds ffmpeg for Linux and macOS only." >&2; exit 1 ;;
esac
case "$WORK" in
  *" "*) echo "WORK ($WORK) must not contain spaces." >&2; exit 1 ;;
esac

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

mkdir -p "$WORK"
cd "$WORK"

# --- source, verified against the FFmpeg release key ------------------------------------
ARCHIVE="ffmpeg-$VER.tar.xz"
[ -f "$ARCHIVE" ] || curl -fL --retry 3 -o "$ARCHIVE" "https://ffmpeg.org/releases/$ARCHIVE"
[ -f "$ARCHIVE.asc" ] || curl -fL --retry 3 -o "$ARCHIVE.asc" "https://ffmpeg.org/releases/$ARCHIVE.asc"

export GNUPGHOME="$WORK/gnupg"
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
if ! gpg --batch --list-keys "$SIGNING_KEY" >/dev/null 2>&1; then
  curl -fL --retry 3 https://ffmpeg.org/ffmpeg-devel.asc | gpg --batch --import
fi
# VALIDSIG <fingerprint> ... is only printed for a good signature; the fingerprint is the
# pinned one above, not whatever key happened to be imported.
if ! gpg --batch --status-fd 1 --verify "$ARCHIVE.asc" "$ARCHIVE" 2>/dev/null \
    | grep -q "^\[GNUPG:\] VALIDSIG $SIGNING_KEY "; then
  echo "Signature check FAILED for $ARCHIVE. Not building." >&2
  exit 1
fi
echo "Signature OK: $ARCHIVE"

# --- libmp3lame, built from source without its decoder ----------------------------------
# The distribution's static libmp3lame drags in libmpg123 for decoding, which ffmpeg never
# uses (it only encodes MP3). A private build with the decoder off has no dependencies.
LAME_ARCHIVE="lame-$LAME_VER.tar.gz"
LAME_PREFIX="$WORK/lame-prefix"
if [ ! -f "$LAME_PREFIX/lib/libmp3lame.a" ]; then
  [ -f "$LAME_ARCHIVE" ] || curl -fL --retry 3 -o "$LAME_ARCHIVE" \
    "https://downloads.sourceforge.net/project/lame/lame/$LAME_VER/$LAME_ARCHIVE"
  if [ "$(sha256 "$LAME_ARCHIVE")" != "$LAME_SHA256" ]; then
    echo "Checksum check FAILED for $LAME_ARCHIVE. Not building." >&2
    exit 1
  fi
  echo "Checksum OK: $LAME_ARCHIVE"
  rm -rf "lame-$LAME_VER"
  tar xf "$LAME_ARCHIVE"
  (
    cd "lame-$LAME_VER"
    # -std=gnu17: LAME is old C; pin the standard so a compiler that defaults to C23
    # (gcc 15 and later) cannot trip over it.
    ./configure --prefix="$LAME_PREFIX" --enable-static --disable-shared \
      --disable-frontend --disable-decoder CFLAGS="-O2 -std=gnu17" >/dev/null
    make -j"$JOBS" >/dev/null
    make install >/dev/null
  )
fi

# --- build -------------------------------------------------------------------------------
rm -rf "ffmpeg-$VER"
tar xf "$ARCHIVE"
cd "ffmpeg-$VER"

./configure \
  --enable-static --disable-shared \
  --extra-cflags="-I$LAME_PREFIX/include" \
  --extra-ldflags="$STATIC -L$LAME_PREFIX/lib" --pkg-config-flags=--static \
  --disable-everything --disable-autodetect \
  --enable-small --disable-debug --disable-doc --disable-x86asm \
  --enable-pthreads \
  --disable-network --disable-ffplay --disable-ffprobe \
  --disable-avdevice --disable-swscale \
  --enable-zlib --enable-libmp3lame \
  --enable-protocol=file,pipe \
  --enable-demuxer=mov,matroska,mpegts,flv,mp3,aac,ogg,wav \
  --enable-muxer=mp4,mov,ipod,mp3,matroska,webm \
  --enable-parser=h264,hevc,aac,aac_latm,vp8,vp9,av1,opus,vorbis,mpegaudio \
  --enable-bsf=aac_adtstoasc,h264_mp4toannexb,hevc_mp4toannexb,vp9_superframe,vp9_superframe_split,av1_frame_merge,av1_frame_split,extract_extradata,setts,null \
  --enable-decoder=aac,aac_latm,opus,vorbis,mp3,mp3float,vp8,vp9 \
  --enable-encoder=libmp3lame,mov_text \
  --enable-filter=abuffer,abuffersink,aformat,anull,aresample,acopy,buffer,buffersink,format,null,copy

make -j"$JOBS"
strip ffmpeg
if [ "$(uname -s)" = "Darwin" ]; then
  # Stripping breaks the ad-hoc signature the linker adds, and Apple Silicon refuses to
  # run unsigned code.
  codesign --force --sign - ffmpeg
fi

mkdir -p "$(dirname "$OUT")"
install -m 755 ffmpeg "$OUT"
ls -la "$OUT"
"$OUT" -hide_banner -version | head -1
