# Video Downloader

A small GUI app that downloads video or audio from YouTube, Facebook and the other ~1800 sites yt-dlp supports. It is being **rewritten from Python (Tkinter) to Rust** so one codebase can ship on Windows, Ubuntu, macOS and, later, Android.

## Working with the user

- Reply to the user in **Bengali**. Code, identifiers, comments, commit messages and this file stay in English.
- The user is the sole decision-maker on scope. Anything under "Out of scope" below needs their yes first.
- **This is a hobby project (said by the user on 2026-12-05).** It lives on GitHub and the user and the people around them use it themselves; there is no plan to publish it anywhere else for now. Do not start or propose release preparation (app naming or identifier, code signing, store rules, release checklists) unless the user brings it up, and do not turn a small choice into research: take the simple default and say so briefly.
- **Installing has to be one command (asked by the user on 2026-12-05):** they do not want to build anything or fetch files by hand. That is why the installers are published as GitHub releases and `install.sh` exists (see "Releases"). Releases on the project's own GitHub page are wanted; app stores and other outlets are still not.

## Current state (2026-12-03)

- The Rust app builds and runs on this machine: `cargo tauri dev` opens the window, the UI (WASM) reaches the backend, 34 unit tests pass, clippy and rustfmt are clean, and `trunk build --release` works (about 225 KB of WASM, 40 KB of CSS).
- Roadmap steps 1-4 are written: `crates/core` (rules), the desktop engine in `src-tauri/src/engine/` (spawns yt-dlp, streams events), and the full single-screen UI wired to it.
- **Proven against a real yt-dlp (2026.11.23) and the real network:** six `real_engine` tests (metadata, Best and capped-height MP4, M4A, MP3 at 320 kbps, bad link) and an end-to-end run through the real window (`scripts/e2e-smoke.js`: check quality, video download, MP3 download, engine update). The output files were checked with ffprobe (H.264 + AAC in MP4; MP3 at 320 kbps).
- Not exercised yet: any site other than YouTube.
- **Linux installers build locally** with `cargo tauri build`: a `.deb` (about 43 MB, uses the system's WebKitGTK) and an `.AppImage` (about 124 MB, carries its own WebKitGTK). Both bundle yt-dlp (41 MB) and the mini ffmpeg (4.7 MB). Each was launched once with an empty data folder and copied the bundled yt-dlp into place correctly. The `.deb` has not been installed with `dpkg -i` (needs sudo), so the installed layout under `/usr` is untested.
- **CI builds installers for all four desktop targets** (first green run on 2026-12-03, see "CI"): Windows NSIS `.exe`, macOS `.dmg` for Apple Silicon and for Intel, Linux `.deb` and `.AppImage`. The Windows and macOS installers have **not been installed or opened by anyone yet**, so the app has never actually run on those systems.
- **One-command install on Linux is written but not live yet.** `install.sh` and the release job in CI were added on 2026-12-05 and tested here with stand-ins (see "Releases"). **No release exists yet**: until the first version tag is pushed, the download addresses in `README.md` and `install.sh` answer 404. The release job itself has never run on GitHub, and nobody has run the real `curl ... | sudo bash` (it needs the sudo password).
- The mini ffmpeg was tested with the real-engine tests (merge, MP3) and, offline, with generated clips for the VP9-to-MP4 merge and remux that 1440p/4K need. A real 1440p/4K download has still not been done.
- `source/video_downloader.py` is the **behavioural reference** for the rewrite. Do not delete or "clean up" `source/` or `Video Downloader.exe` until the Rust app reaches parity and the user says so.
- Git: the user created the repository and its GitHub remote (`origin`, branch `main`). `main` holds the Rust rewrite (merged as pull request 1). Commit or push only when asked, and put new work on a branch from `main`. `origin` is an HTTPS URL with no stored credentials on this machine, so `git push origin` fails here; pushing to the SSH URL (`git@github.com:mdtahidulislam/video-downloader-desktop-rust-app.git`) works.
- Dev machine: Ubuntu 26.04 x86_64, 4 cores, ~11 GB RAM. Installed: Rust 1.100 (rustup, with `wasm32-unknown-unknown`), Trunk 0.22, Tauri CLI 2.13, cargo-about 0.9.3, the Tauri system packages, Node 24, pnpm 12. ffmpeg 8 (apt). yt-dlp is not on `PATH`; the official `yt-dlp_linux` binary sits where the app looks first, `~/.local/share/com.tahidul.videodownloader/engine/yt-dlp` (the app put it there itself on its first run). Two other identifiers were tried on 2026-12-05 and dropped; their folders, `~/.local/share/app.nirjhor.downloader` and `~/.local/share/app.framefall.downloader` (43 MB each), are leftovers nothing uses; delete them only if the user says so. **Not installed:** deno, JDK, Android SDK/NDK. `~/.cargo/bin` is not on `PATH` in non-interactive shells, so scripts and tool-run commands need `export PATH="$HOME/.cargo/bin:$PATH"` first.
- Memory is tight on this machine: a full parallel build once crashed rustc (SIGSEGV) under swap pressure and passed on retry. If a build dies oddly, rerun it with `-j 2` before suspecting the code.

## Setup

For a fresh machine. System packages (needs the user's sudo password, so the user runs it):

```
sudo apt update && sudo apt install -y build-essential pkg-config curl wget file libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Then, without sudo:

```
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
cargo install cargo-about --locked --features cli   # only for scripts/build-notices.sh (after a dependency change)
pnpm install --dir ui
scripts/build-ffmpeg-mini.sh     # once: builds src-tauri/binaries/ffmpeg from verified source (proven on Linux here and on macOS in CI)
scripts/fetch-binaries.sh        # official yt-dlp for this platform, checksum-verified
```

The two scripts fill `src-tauri/binaries/`, which is git-ignored. Everything in that folder is bundled into the installer as `<resources>/bin/`. A desktop **release** build refuses to start without them (`src-tauri/build.rs`); debug builds do not need them.

## Target platforms

| Platform | Phase | Package |
|---|---|---|
| Windows 10/11 x64 | 1 | NSIS installer `.exe` |
| Ubuntu 22.04+ x64 | 1 | `.deb` and `.AppImage` |
| macOS 13+ (Apple Silicon and Intel) | 1 | `.dmg` |
| Android (arm64 first) | 2 (on hold) | `.apk` / `.aab` |

Every design choice in phase 1 must keep phase 2 possible: responsive layout, no desktop-only assumptions in shared code, engine access behind a trait.

**macOS 13 is the minimum (decided by the user on 2026-12-03).** The Content Security Policy needs `'wasm-unsafe-eval'`, which the macOS webview (the system's WebKit) only knows from Safari 16: macOS 11 has Safari 14, macOS 12 has Safari 15, macOS 13 has Safari 16. On 11 and 12 the policy would probably stop the WASM from starting and leave an empty window; that was read from documentation, not tried on a Mac. The version is set in three places that must agree: `bundle.macOS.minimumSystemVersion` in `src-tauri/tauri.conf.json`, the default in `scripts/build-ffmpeg-mini.sh`, and `MACOSX_DEPLOYMENT_TARGET` in `.github/workflows/build.yml`.

## Tech stack (decided)

| Layer | Choice | Notes |
|---|---|---|
| App framework | **Tauri 2** | Chosen because it officially supports all four targets and has a Kotlin plugin system, which Android needs (see "Download engine"). |
| UI | **Leptos**, client-side rendering, compiled to WASM | The user chose a 100% Rust UI. No JavaScript or TypeScript application code. |
| UI build | **Trunk** | Target `wasm32-unknown-unknown`. |
| Styling | **Tailwind CSS 4 + DaisyUI 5** | DaisyUI is the design system: use its component classes and themes instead of hand-rolled CSS. Node/pnpm is a build-time tool for CSS only: Trunk's `post_build` hook runs `ui/build-css.mjs`, which writes `app.css` into the build output. Tailwind reads class names from `ui/src/**/*.rs` only. |
| Async runtime | tokio (Tauri's runtime) | |
| Serialization | serde, serde_json | |
| Errors | thiserror in library crates, anyhow at the app edge | Errors crossing to the UI must be serializable and human-readable. |
| Logging | tracing | |
| Tauri plugins | dialog (folder picker), opener (show file in folder) | Add other plugins only when a requirement needs them. |
| Download engine | **yt-dlp** (external), **ffmpeg** (external) | Not reimplemented in Rust. See below. |

Resolved on 2026-12-03: Tauri 2.13, Leptos 0.8.23, tauri-plugin-dialog 2.9. **Stay on stable lines:** Tauri 3 (alpha) and Leptos 0.9 (rc) exist and `cargo search` lists them first; do not move to them without the user's say-so. Check crates.io for current versions instead of trusting remembered version numbers. `tauri-plugin-opener` is not added yet; add it when "show in folder" is actually built.

## Download engine

There is no Rust library that matches yt-dlp's site coverage, and sites break old extractors constantly, so yt-dlp stays the engine and must stay updatable without reinstalling the app.

**Desktop (Windows, Linux, macOS)**

- Ship the official standalone yt-dlp release binary for each OS and spawn it as a child process from Rust.
- The app must work right after install with no extra downloads, so a yt-dlp binary is bundled. On first run it is copied into the app data directory, because install locations are read-only. The app always runs the copy in the data directory.
- "Update downloader engine" updates that copy in place (`yt-dlp -U`). The Python `.exe` build could not do this; fixing it is a goal of the rewrite.
- ffmpeg is a minimal static build per OS made with the same configure flags as `source/ffmpeg-mini/build_ffmpeg_mini.sh` (stream copy, remux to mp4, MP3 encode only). `scripts/build-ffmpeg-mini.sh` builds the Linux one (static, about 4.7 MB, ffmpeg 9.1 + a private LAME build); the Windows binary is the one already in `source/ffmpeg-mini/`; the same script has a macOS branch (not static there, since macOS has no static system libraries), which CI builds on both Apple Silicon and Intel. Keep the configure flags identical across platforms. Lookup order: bundled ffmpeg, then `ffmpeg` on `PATH`. If none is found, warn the user that 1080p+ needs ffmpeg to merge video and audio.

**Android (phase 2)**

- Standalone yt-dlp binaries do not run on Android. The plan is the `youtubedl-android` library (bundles Python, yt-dlp and ffmpeg) wrapped in a Tauri mobile plugin written in Kotlin.
- Downloads there need scoped storage / MediaStore, a foreground service for long downloads, and notification permission.

**Rules for spawning yt-dlp**

- Pass arguments as an argv list, never through a shell. Put `--` before the URL so a URL starting with `-` cannot be read as an option.
- On Windows, spawn with `CREATE_NO_WINDOW` so no console window flashes.
- Read metadata with `-J --no-playlist`. Read progress with `--newline` and a `--progress-template` that emits one machine-parsable line per update; never scrape the human-readable progress text.
- Force UTF-8 output so non-ASCII titles (Bengali, etc.) survive on Windows.

## Functional requirements (parity with the Python app)

The Rust app must do everything below. Behaviour details come from `source/video_downloader.py`.

1. **URL input** with a "Check quality" action. An empty URL shows a warning and does nothing.
2. **Check quality** fetches metadata without downloading, shows the video title, logs the available heights, and replaces the quality list with: `Best available`, each real height descending (`2160p`, `1080p`, ...), then the two audio options. On failure: log the error, status `Failed to read link`.
3. **Quality list before any check:** `Best available`, `2160p`, `1440p`, `1080p`, `720p`, `480p`, `Audio only (M4A - original quality)`, `Audio only (MP3)`. Default is `Best available`.
4. **Save to** folder, default the user's Downloads folder, changeable with a native folder picker.
5. **Download** button, disabled while a download runs. Single video only (`--no-playlist`).
6. **Progress bar** (0-100%), a **status line**, and a **log pane**. Status values: `Ready`, `Checking...`, `Downloading... <percent> <speed>`, `Processing (merging audio + video)...`, `Done`, `Failed`, `Failed to read link`.
7. On a download error, log it plus a tip to update the engine and retry.
8. **Update downloader engine** button (see "Download engine").
9. Startup check: warn in the log if yt-dlp or ffmpeg is missing.

**Quality never drops:** streams are only copied or remuxed, never re-encoded. The single exception is the MP3 option.

### Format selection (must match exactly)

| Choice | yt-dlp format selector | Post-processing | Output template |
|---|---|---|---|
| Best available | `bestvideo[ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/bestvideo[ext=mp4]+bestaudio[ext=m4a]/bestvideo+bestaudio/best[ext=mp4]/best` | merge to mp4, remux to mp4 | `%(title).150B [%(height)sp].%(ext)s` |
| `<H>p` | `bestvideo[height<=H][ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/bestvideo[height<=H][ext=mp4]+bestaudio[ext=m4a]/bestvideo[height<=H]+bestaudio/best[height<=H][ext=mp4]/best[height<=H]/best` | merge to mp4, remux to mp4 | `%(title).150B [%(height)sp].%(ext)s` |
| Audio M4A | `bestaudio[ext=m4a]/bestaudio` | none (keep original stream) | `%(title).150B.%(ext)s` |
| Audio MP3 | `bestaudio/best` | extract audio, mp3, 320 kbps | `%(title).150B.%(ext)s` |

The Python code sets these through the yt-dlp Python API (`merge_output_format`, `FFmpegVideoRemuxer`, `FFmpegExtractAudio`). The Rust app uses the CLI, so map them to the equivalent flags and confirm each against `yt-dlp --help` when implementing.

## Non-functional requirements

- UI never freezes: all engine work is async and reports progress through Tauri events or channels.
- Responsive layout that works from a phone-width window up to desktop. The old fixed 680x520 window is not a requirement.
- Small installers matter to the user (the Python build stripped yt-dlp test data and used a mini ffmpeg). Avoid heavy dependencies, and do not bundle a full ffmpeg.
- UI text is English and lives in one module so another language can be added later.
- Tauri capabilities are minimal: grant only the permissions the app uses.

## Out of scope unless the user asks

Playlists, download queue, cancel/pause, download history, settings persistence, subtitles, browser-cookie login, in-app auto-update of the app itself, iOS.

## Layout

```
CLAUDE.md
README.md               for users: how to install on Linux (one command) and Windows, how to build it
install.sh              what the one command runs: downloads the newest release's .deb, checks it, installs it with apt
LICENSE                 MIT: the licence of the project's own code
THIRD-PARTY-NOTICES.md  what else the installers contain, under which licence, where its source is
licenses/               licence texts that ship in the installers (rust-crates.txt is generated)
about.toml, about.hbs   settings and layout for `cargo about` (see "Licences")
Cargo.toml              workspace root; `ui` is a member but not a default member
crates/core/            `vd-core`: pure Rust, WASM-safe: quality model, format selectors,
                        yt-dlp argument builder, metadata + progress parsers, shared types
src-tauri/              `video-downloader`: Tauri app: commands, events, Engine trait,
                        desktop engine (process spawn), engine updater, bundling config
  src/e2e.rs            debug-only hook that lets a script drive the real window
ui/                     `vd-ui`: Leptos CSR frontend
  src/app.rs            the single screen
  src/tauri.rs          the only bridge to backend commands (`call`)
  src/text.rs           every user-visible string
  input.css             Tailwind + DaisyUI entry
  build-css.mjs         CSS build hook (tooling, not app code)
scripts/e2e-smoke.js    end-to-end check that runs inside the real window
scripts/fetch-binaries.sh, build-ffmpeg-mini.sh    fill src-tauri/binaries/ (see "Setup")
scripts/build-notices.sh    regenerates licenses/rust-crates.txt (see "Licences")
scripts/make-release.sh     turns CI's build artifacts into the files and text of a GitHub release (see "Releases")
source/                 legacy Python app (reference only)
```

- `README.md` and `install.sh` name things that can change: the release file names (set in `scripts/make-release.sh`), the `.deb` package name (`video-downloader`), the data folders (from the identifier) and the repository's address. Change them together. The README's Windows section was written from Tauri's installer defaults (per-user install, WebView2 fetched if missing, a "Delete the application data" box in the uninstaller) and says that nobody has tried the installer on a real PC; remove that note once someone has.
- `crates/core` holds every rule that can be a pure function, with unit tests. It must compile for both native and `wasm32-unknown-unknown`, so no tokio, process or filesystem code there.
- Engine access goes through one `Engine` trait (`src-tauri/src/engine.rs`): `DesktopEngine` spawns yt-dlp, the Android implementation will call the Kotlin plugin. `PlatformEngine` is the alias commands use; it only exists for desktop so far.
- The UI talks to the backend only through typed Tauri commands (`ui/src/tauri.rs::call`) and one event stream, `engine-event`, carrying `EngineEvent`. Request, response and event types live in `crates/core`.
- A download command resolves when the download ends; progress and log lines arrive as events meanwhile. Events and the command result are not ordered relative to each other, so the UI ignores progress events once the command has returned.
- yt-dlp lookup order: copy in the app data directory, else bundled copy (`<resources>/bin/`, copied into the data directory on first use), else `PATH`. ffmpeg: bundled, else `PATH`.

## Content Security Policy

Set in `src-tauri/tauri.conf.json` (`app.security.csp`). The page may load scripts, styles, images and data only from the app itself; nothing from the network.

- `script-src 'self' 'wasm-unsafe-eval'`: the second word is what lets the WASM module start. At build time Tauri adds the hashes of the inline scripts in `index.html` (Trunk writes one to start the WASM), so those run and no other inline script does. No `'unsafe-inline'`, no `'unsafe-eval'`.
- `connect-src 'self' ipc: http://ipc.localhost`: `'self'` covers the fetch of the `.wasm` file; the other two are Tauri's command channel (`ipc:` on Linux and macOS, `http://ipc.localhost` on Windows). Tauri does not add them by itself; without them commands fall back to a slower channel and log a warning.
- `img-src 'self' data:`: DaisyUI draws its button texture from a `data:` image inside the CSS.
- `style-src 'self'`: only `app.css`. An inline `style="..."` attribute or a `<style>` element would be blocked, so keep styling in Tailwind/DaisyUI classes.
- **Not applied under `cargo tauri dev`**, where the page comes from Trunk's dev server instead of the app. Only a build applies it, so after changing what the UI loads, run the e2e check against a build (see "Commands"). The check fails if the page breaks the policy.
- Verified on Linux (WebKitGTK) on 2026-12-03: the e2e check passes with the policy applied and no violations; an inline script, an inline style, and a fetch and an image from another host were each blocked. **Not verified on Windows or macOS.** It is also why macOS 13 is the minimum (see "Target platforms").

## Licences

The project is open source. Its own code is under the **MIT** licence (`LICENSE`; copyright line "Video Downloader contributors"; both chosen by the user on 2026-12-03). The installers also carry other people's software under its own licences. `THIRD-PARTY-NOTICES.md` is the readable account of that and has to stay true: update it when a bundled program, its version or its build changes.

- **The yt-dlp binary is GPLv3+ as a whole.** yt-dlp's own code is Unlicense, but its standalone executables bundle GPL components. The app only starts it as a separate process and is not linked with it, which is why the app itself can be MIT. `scripts/fetch-binaries.sh` fetches yt-dlp's own licence list for the same release into `src-tauri/binaries/LICENSES-yt-dlp.txt`, and a release build refuses to start without it (`src-tauri/build.rs`). The file's name must not start with `yt-dlp`: CI runs the binary as `yt-dlp*`.
- **ffmpeg is LGPL 2.1+**, with LAME (LGPL 2+) linked in. Keep it that way: never add `--enable-gpl`, `--enable-version3` or `--enable-nonfree` to the configure flags, and never link a GPL library into it (x264 and the like).
- **Rust libraries:** `licenses/rust-crates.txt` holds every library's licence text. It is generated by `scripts/build-notices.sh` (`cargo about`) and committed. Rerun the script after every change to `Cargo.lock` and commit the result; CI fails otherwise (`scripts/build-notices.sh --check`, a checksum comparison that needs no extra tool). `about.toml` lists the licences a dependency may use, and the script stops on any other: read the licence before adding it to that list, and never accept a library that is only under the GPL or AGPL, because the MIT app is linked with its libraries.
- **CSS:** Tailwind CSS and daisyUI are MIT; copies of their licence files are in `licenses/`. Refresh them from `ui/node_modules/` on a major upgrade.
- **In every installer** (`bundle.resources` in `tauri.conf.json`): `LICENSE`, `THIRD-PARTY-NOTICES.md` and `licenses/` go to `<resources>/licenses/`, and yt-dlp's list sits next to the binary in `<resources>/bin/`. Verified in the `.deb` on 2026-12-03; the Windows and macOS installers are built the same way but nobody has looked inside them.
- Nothing in the UI points at these files (there is no About screen). Adding one is a feature, so it needs the user's yes.
- **Releases carry the notice and the source.** Whoever hands out the binaries is responsible for their source, even if the upstream links die, and the notices file promises to provide it. So `scripts/make-release.sh` writes into every release's text that the installers contain yt-dlp (GPLv3+) and FFmpeg with LAME (LGPL 2.1+), links `THIRD-PARTY-NOTICES.md`, and attaches the matching source: `ffmpeg-<version>.tar.xz`, `lame-<version>.tar.gz` (both versions read from `scripts/build-ffmpeg-mini.sh`) and `yt-dlp-<version>.tar.gz` (the version the bundled binary reports). Do not publish installers any other way without doing the same.
- **Android (on hold):** `youtubedl-android` is GPL-3.0 and would be linked into the app, so the Android build as a whole would have to be distributed under GPL-3.0. MIT code may be combined that way; the notices would need an Android section.
- This was set up from the licence texts and each project's own statements. It has not been reviewed by a lawyer.

## Roadmap

1. Install the toolchain, scaffold the Tauri 2 + Leptos workspace. *(done)*
2. `crates/core` with tests (selectors, argument builder, progress parser). *(done)*
3. Desktop engine and Tauri commands. *(done; verified against real yt-dlp)*
4. Leptos UI to full parity. *(done; verified end to end in the real window)*
5. Bundled binaries, first-run copy, engine update. *(done on Linux)*
6. Packaging: Linux locally *(done: .deb and .AppImage)*; Windows and macOS on CI *(installers build; not yet installed or run on a real machine: see "CI")*.
7. Android. *(on hold: the user's decision on 2026-12-03; do not start it until they say so)*

## Commands (proven on this machine unless marked otherwise)

Run from the repository root.

```
cargo tauri dev                                            run the desktop app (starts `trunk serve` in ui/)
cargo tauri build -- -j 2                                  build installers into target/release/bundle/ (about 7 min here)
cargo test                                                 tests (core + backend)
cargo clippy --all-targets -- -D warnings                  lint core + backend
cargo clippy -p vd-ui --target wasm32-unknown-unknown -- -D warnings      lint the UI
cargo fmt --all                                            format
cd ui && trunk build --release                             UI only, optimised
cargo tauri android dev                                    phase 2 (not tried yet)
```

Checks that need the network and a real yt-dlp (not part of `cargo test`):

```
VD_YTDLP="$HOME/.local/share/com.tahidul.videodownloader/engine/yt-dlp" cargo test -p video-downloader -- --ignored --nocapture --test-threads=1
VD_E2E_SCRIPT="$PWD/scripts/e2e-smoke.js" cargo tauri dev      # prints `e2e: ...` lines, ending in E2E PASSED or E2E FAILED
```

Nothing outside the app can click in the native window, so the second command is how to verify UI + IPC + engine together. The hook exists in debug builds only. After a change to the UI flow, run it rather than assuming.

The Content Security Policy is not applied under `cargo tauri dev`. To run the same check with it applied (see "Content Security Policy"):

```
cargo tauri build --debug --no-bundle -- -j 2
VD_E2E_SCRIPT="$PWD/scripts/e2e-smoke.js" target/debug/video-downloader
```

Neither run closes the window when it ends; stop it after the last `e2e:` line. When driving `cargo tauri dev` from a script, start it with `setsid` and stop it with `kill -- -<pid>`, taking the pid from `pgrep -x cargo-tauri`: `pgrep -f` also matches the shell that runs the script, and killing that group kills the script instead of the app. Each run saves into a new folder under `/tmp/vd-e2e-smoke/`.

Plain `cargo` commands skip `vd-ui` on purpose (it only targets WASM); name it with `-p vd-ui --target wasm32-unknown-unknown`.

## CI

`.github/workflows/build.yml` builds the installers on four GitHub-hosted runners: Linux x64 (`ubuntu-22.04`, on purpose, so the result also runs on newer releases), Windows x64, macOS Apple Silicon and macOS Intel. It runs on version tags (`v*`), on pull requests that touch build inputs, and by hand from the Actions tab. Installers are uploaded as run artifacts (kept 14 days, sign-in needed to download). Only a version tag publishes anything: see "Releases".

- **First green run: 2026-12-03** (run 47054827849, commit `37cdc2e`): all four jobs passed, in 8 to 16 minutes each. It proved that the code compiles and `cargo test` passes on Windows and on both macOS architectures, that the macOS branch of `scripts/build-ffmpeg-mini.sh` builds a working ffmpeg on Apple Silicon and Intel, that the Windows branch of `scripts/fetch-binaries.sh` works under Git Bash, that the bundled yt-dlp and ffmpeg start on every runner, and that every installer builds. Zipped artifact sizes: Windows 25 MB, macOS 39 MB each, Linux 160 MB (`.deb` and `.AppImage` together).
- **Still unproven on Windows and macOS:** nobody has installed or opened those installers, so the window, the first-run engine copy, a real download and the engine update have never run there. The spawn tests in `engine/process.rs` are Unix-only (they use `/bin/sh`), so the `cfg(windows)` spawn code (`CREATE_NO_WINDOW`) has been compiled but never executed.
- Each job also runs `cargo test`, which is the only place the code is compiled for Windows and macOS.
- Tool versions are pinned to the ones used locally (Trunk 0.22.2, Tauri CLI 2.13.0, pnpm from `packageManager` in `ui/package.json`). When upgrading one locally, change it in the workflow too.
- `ui/pnpm-lock.yaml` records the pnpm version. After changing `packageManager`, run a plain `pnpm install` in `ui/`, or the `--frozen-lockfile` install in CI fails.
- `.gitattributes` keeps `*.sh` as LF. Without it a Windows checkout converts them to CRLF and Git Bash cannot run them.
- The repository is public, so Actions minutes are free. There is no `gh` CLI on the dev machine. Run, job and step results can be read without signing in from the public REST API (`https://api.github.com/repos/<owner>/<repo>/actions/runs/<id>/jobs`); step logs and artifact downloads answer 403/401 there and need a signed-in browser.
- The Linux job runs `scripts/build-notices.sh --check`, which fails when `Cargo.lock` has changed since `licenses/rust-crates.txt` was generated (see "Licences"). cargo-about itself is not installed in CI.
- macOS builds are ad-hoc signed (`bundle.macOS.signingIdentity: "-"`), which lets them start on Apple Silicon but does not satisfy Gatekeeper for a downloaded app. See "Code signing" under open items.

## Releases

A release is how people get the app without building it. Pushing a version tag makes one; nothing else does.

- **To release:** set the new version in `src-tauri/tauri.conf.json` (and `[workspace.package]` in `Cargo.toml`), merge that to `main`, then tag that commit `v<version>` and push the tag (over the SSH URL, like any push from this machine). The tag starts the four builds; when all have passed, the `release` job publishes the release. Pushing a tag publishes to the public, so do it only when the user says so.
- **What the `release` job does:** downloads the four build artifacts, runs `scripts/make-release.sh <tag> dist release`, and creates the release with `gh` (the job alone has `contents: write`). The script refuses a tag that does not equal `v` + the version in `tauri.conf.json`. A rerun for a tag that already has a release replaces its files.
- **File names are fixed and carry no version**, so the newest release always has the same addresses under `https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/releases/latest/download/`: `video-downloader-linux-amd64.deb`, `video-downloader-linux-amd64.AppImage`, `video-downloader-windows-x64-setup.exe`, `video-downloader-macos-arm64.dmg`, `video-downloader-macos-x64.dmg`, plus `SHA256SUMS` and the three source archives (see "Licences").
- **`install.sh`** (repository root) is what `curl -fsSL https://raw.githubusercontent.com/mdtahidulislam/video-downloader-desktop-rust-app/main/install.sh | sudo bash` runs. It is always read from `main`, so a change to it is live as soon as it is merged. It needs x86_64, apt, curl and root; it downloads the `.deb` and `SHA256SUMS` of the newest release, compares the checksum, and runs `apt-get install`. `VD_RELEASE_URL` points it at another release (or, for testing, a `file://` folder).
- **Tested on 2026-12-05, on this machine only:** `make-release.sh` against a folder laid out like the downloaded artifacts (the real `.deb` and AppImage, stand-ins for the Windows and macOS files): names, checksums, the three source downloads and the release text came out right, and a wrong tag was refused. `install.sh` piped into bash with stand-ins for root and `apt-get` and a `file://` release: it installed (apt simulated), refused to run without root, refused a tampered download, and removed its temporary folder.
- **Not tested:** the `release` job on GitHub (the artifact folder layout after `actions/download-artifact@v8` and the `gh release` calls are written from their documentation), and the real one-line command with sudo. Check both when the first tag is pushed.

## Conventions

- `cargo fmt` and clippy with `-D warnings` must pass before work is called done.
- No `unwrap()` / `expect()` outside tests, except on invariants explained in a comment.
- Comments in English (the legacy code mixes in romanised Bengali; do not carry that over).

## Open items (not decided or not verified)

- **Builds for other OSes.** Tauri builds each OS on that OS. From this Ubuntu machine only the Linux and Android builds are local; Windows and macOS installers come from CI (see "CI"). They build, but have not been tried on a real Windows or macOS machine.
- **Code signing.** Unsigned builds trigger SmartScreen on Windows and Gatekeeper on macOS. macOS notarization needs a paid Apple Developer account. The user asked what it means (2026-12-03) and has not decided; until they do, builds stay unsigned.
- **Identifier: `com.tahidul.videodownloader` (settled: leave it).** On 2026-12-05 the user first asked for a nicer, unique name; two were tried (`app.nirjhor.downloader`, which they disliked, and `app.framefall.downloader`), and then the user said to skip the whole matter because the app is not being published anywhere. So the original identifier stays and the question is closed; do not raise it again. If the app is ever published, remember that the identifier names the data folder and the Android package, so it should be chosen before the first public release. The visible name is "Video Downloader".
- **The icon is a placeholder.** The stock Tauri icons are in use. The user has no icon yet (said on 2026-12-03), so they stay until the user supplies one.
- **JavaScript runtime for YouTube (set aside by the user on 2026-12-03: do not work on it until they bring it up).** yt-dlp now wants an external JS runtime (deno by default) for YouTube and warns that extraction without one is deprecated and may miss formats. Today every height still arrives without one, but that can stop at any yt-dlp or YouTube change. Options: bundle deno (large: tens of MB; measure before deciding), bundle a small runtime such as QuickJS (slower), or use a runtime found on the user's machine. Node is deliberately not enabled by default in yt-dlp, so do not pass `--js-runtimes node` without the user's decision. Needs a decision before release; it also affects installer size.
- **AppImage notes.** The AppImage bundler adds a `RUNPATH` to the bundled yt-dlp, so that copy no longer matches the official checksum; it still runs, and the first engine update replaces it with the official file. On start the AppImage prints `GStreamer element appsink not found`; that only affects media playback inside the window, which this app does not do.
- **Engine version after an app upgrade (decided: do nothing).** The app keeps using the yt-dlp copy in its data directory even when a later installer ships a newer one. That is accepted: a stale engine shows up as a failed download, and the app then tells the user to press "Update downloader engine", which fetches the newest release anyway.
- **Opening the dev server in a plain browser** (`http://localhost:1420`) logs errors because `window.__TAURI__` only exists inside the Tauri window. To exercise the UI in a browser, define a mock `window.__TAURI__` first.
- **macOS Gatekeeper and the updated yt-dlp copy** in the data directory: confirm it still runs after an in-place update.
