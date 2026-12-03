# Third-party notices

Video Downloader's own code is under the MIT licence (see `LICENSE`). The installers also
contain software written by other people, which stays under its own licence. This file says
what is included, under which licence, and where its source code is.

The licence texts are in the `licenses/` folder: in the repository, and in the installed
app's resources folder, next to this file.

## Programs shipped inside the installers

These are separate programs. The app starts them as child processes and is not linked with
them.

### yt-dlp

- **What:** the official standalone executable of the [yt-dlp](https://github.com/yt-dlp/yt-dlp)
  project, as published by that project. It does the downloading.
- **Version:** the newest release at the time the installer was built. `yt-dlp --version`
  prints it. "Update downloader engine" in the app later replaces it with a newer official
  release, fetched from the yt-dlp project.
- **Licence:** yt-dlp's own code is released into the public domain (Unlicense). The
  standalone executables also contain Python and other third-party components, some of them
  under the GPL, so each executable as a whole is licensed under the **GNU General Public
  License, version 3 or later**: `licenses/GPL-3.0.txt`.
- **Components and their licences:** `LICENSES-yt-dlp.txt`, which is yt-dlp's own
  list for that release. It is installed next to the executable (`bin/` in the app's
  resources folder).
- **Source code:** <https://github.com/yt-dlp/yt-dlp/releases>. Every release there has a
  source archive, `yt-dlp.tar.gz`. The source of the third-party components inside the
  executable comes from their own projects, which that list names; it also says how to get
  it from the yt-dlp maintainers.
- **Changes:** none, with one exception. The tool that builds the Linux AppImage rewrites
  one field of the executable's header (its library search path). The `.deb`, Windows and
  macOS installers carry the file exactly as published.

### FFmpeg

This software uses code of [FFmpeg](https://ffmpeg.org) licensed under the
[LGPLv2.1](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html) and its source can be
downloaded [here](https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz).

- **What:** a minimal `ffmpeg` that can only copy streams, remux to MP4 and encode MP3. It
  merges the video and audio that yt-dlp downloads.
- **Version:** FFmpeg 9.1, built from the unmodified release archive.
- **Licence:** **GNU Lesser General Public License, version 2.1 or later**:
  `licenses/LGPL-2.1.txt`. The build does not use `--enable-gpl`, `--enable-version3` or
  `--enable-nonfree`.
- **Source code:** <https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz>
- **How it is built:** on Linux and macOS by `scripts/build-ffmpeg-mini.sh` in this
  repository, which also checks the archive's signature; on Windows by
  `source/ffmpeg-mini/build_ffmpeg_mini.sh` under MSYS2/MinGW-w64. Each script holds the
  complete configure line, and `ffmpeg -buildconf` prints it.

Linked into that `ffmpeg`:

| Library | Licence | Source code |
|---|---|---|
| LAME 3.100 (MP3 encoder) | GNU Library General Public License, version 2 or later: `licenses/LGPL-2.0.txt` | <https://sourceforge.net/projects/lame/files/lame/3.100/> (on Windows: the MSYS2 package `mingw-w64-x86_64-lame`) |
| zlib | zlib licence | <https://zlib.net> |
| GNU C Library (Linux only, linked statically) | LGPL, version 2.1 or later: `licenses/LGPL-2.1.txt` | <https://sourceware.org/glibc/>, or `apt source glibc` on the Ubuntu release the build ran on |
| MinGW-w64 runtime (Windows only) | permissive licences of the MinGW-w64 project | <https://www.mingw-w64.org> |

## Libraries built into the app itself

- **Rust libraries** (Tauri, Leptos and everything they depend on): the full list, with
  every licence text, is `licenses/rust-crates.txt`. All of them are under permissive
  licences such as MIT and Apache-2.0, except five under the Mozilla Public License 2.0
  (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`). Those five are
  used unmodified, and their source is on <https://crates.io>.
- **Tailwind CSS 4** and **daisyUI 5**, both under the MIT licence: the app's stylesheet is
  generated from them. `licenses/tailwindcss-LICENSE.txt`, `licenses/daisyui-LICENSE.txt`.

## The web view

The window is drawn by the operating system's web view, which is not part of the
installers: Microsoft Edge WebView2 on Windows, WebKit on macOS, and the system's WebKitGTK
package for the `.deb`.

The Linux **AppImage** is the exception. It carries its own copies of WebKitGTK, GTK, GLib
and the other system libraries it needs, taken unmodified from the Ubuntu release it was
built on. Most are under the LGPL. The copyright file of every one of them is inside the
AppImage under `usr/share/doc/`, and their source is in the Ubuntu archive
(`apt source <package>`).

## The earlier Windows build

The repository also holds the app's earlier Python version, `Video Downloader.exe`. It is a
PyInstaller bundle of `source/video_downloader.py` with Python and Tcl/Tk (their own
permissive licences), yt-dlp (Unlicense) and the same minimal FFmpeg and LAME described
above (LGPL).

## If a source link stops working

Open an issue at <https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/issues>
and say which version of the app you have. The maintainers will provide the source code of
the GPL- and LGPL-licensed programs that came with it.
