#!/usr/bin/env bash
# Builds a tiny, static ffmpeg.exe with ONLY what Video Downloader needs:
#   - join video + audio streams into .mp4 (stream copy, no re-encode = no quality loss)
#   - change container (.webm/.ts -> .mp4) by copying streams
#   - encode MP3 for the "Audio only (MP3)" option
# The VP8/VP9 decoders are only used to read stream info (pixel format) so a
# VP9 .webm (YouTube 1440p/4K) can be written into .mp4 with a valid header.
# Network, filters, video encoders/decoders, ffprobe, ffplay are all left out.
#
# One-time setup (MSYS2):
#   pacman -S --needed mingw-w64-x86_64-gcc mingw-w64-x86_64-lame mingw-w64-x86_64-zlib make diffutils
# Run:
#   (PowerShell)  $env:MSYSTEM='MINGW64'; C:\msys64\usr\bin\bash.exe -lc "bash '/d/shaihan/video downloader shn/source/ffmpeg-mini/build_ffmpeg_mini.sh'"
# Result: ffmpeg.exe next to this script.
set -euo pipefail

VER=9.1
OUT_DIR="$(cd "$(dirname "$0")" && pwd)"
WORK="${WORK:-$HOME/ffmpeg-build}"   # no spaces allowed in this path (ffmpeg configure limitation)

mkdir -p "$WORK"
cd "$WORK"
[ -f "ffmpeg-$VER.tar.xz" ] || curl -fLO "https://ffmpeg.org/releases/ffmpeg-$VER.tar.xz"
rm -rf "ffmpeg-$VER"
tar xf "ffmpeg-$VER.tar.xz"
cd "ffmpeg-$VER"

./configure \
  --arch=x86_64 --target-os=mingw32 \
  --enable-static --disable-shared \
  --extra-ldflags=-static --pkg-config-flags=--static \
  --disable-everything --disable-autodetect \
  --enable-small --disable-debug --disable-doc --disable-x86asm \
  --enable-w32threads \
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

make -j"$(nproc)"
strip ffmpeg.exe
cp ffmpeg.exe "$OUT_DIR/ffmpeg.exe"
ls -la "$OUT_DIR/ffmpeg.exe"
