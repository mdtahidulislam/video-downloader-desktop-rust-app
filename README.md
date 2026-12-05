# Video Downloader

A small desktop app that downloads video or audio from YouTube, Facebook and the many
other sites that [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports. Paste a link, pick a
quality, press Download.

Video and audio are saved exactly as the site serves them, with no re-encoding, so quality
never drops. The one exception is the MP3 option, which converts the audio to MP3.

## Get the installer

There is no download page yet. The installers are built by GitHub Actions:

1. Sign in to GitHub. Build files cannot be downloaded without an account.
2. Open [Build installers](https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/actions/workflows/build.yml)
   and click the newest run that has a green tick.
3. At the bottom of that page, under **Artifacts**, download the one for your system:

   | Your system | Artifact | What is inside |
   |---|---|---|
   | Linux, 64-bit (x86_64) | `video-downloader-linux-x64` | a `.deb` and an `.AppImage` |
   | Windows 10 or 11, 64-bit | `video-downloader-windows-x64` | a setup `.exe` |

4. Unzip it.

GitHub deletes these files 14 days after a run. If the newest run has none left, ask the
maintainer to start a new one (the **Run workflow** button on that page). On Linux you can
also [build the app yourself](#build-it-yourself-linux).

Every installer already contains yt-dlp and ffmpeg. Nothing else has to be downloaded.

File names carry the version number, so yours may differ from the ones shown below.

## Install on Linux

The installers are built on Ubuntu 22.04, so they run on Ubuntu 22.04 or newer and on
other distributions of about that age or newer. Pick one of the two files:

| File | Use it on | Size |
|---|---|---|
| `.deb` | Ubuntu, Debian, Linux Mint and other Debian-based systems | about 45 MB |
| `.AppImage` | any other distribution, or when you do not want to install anything | about 125 MB |

### With the `.deb`

Open a terminal in the folder that holds the file and run:

```bash
sudo apt install "./Video Downloader_0.1.0_amd64.deb"
```

`apt` also installs the two system libraries the app needs (WebKitGTK and GTK 3).

Start the app from the applications menu (**Video Downloader**), or from a terminal:

```bash
video-downloader
```

### With the `.AppImage`

Nothing is installed. Make the file executable once, then run it:

```bash
chmod +x "Video Downloader_0.1.0_amd64.AppImage"
./"Video Downloader_0.1.0_amd64.AppImage"
```

If it stops with an error that mentions FUSE, start it this way instead:

```bash
./"Video Downloader_0.1.0_amd64.AppImage" --appimage-extract-and-run
```

### Uninstall on Linux

For the `.deb`:

```bash
sudo apt remove video-downloader
```

For the `.AppImage`, delete the file.

Either way, the app's own data stays behind. To remove it too:

```bash
rm -r ~/.local/share/com.tahidul.videodownloader
```

Your downloaded videos are not in that folder and are not touched.

## Install on Windows

> **Not tried on a real PC yet.** The Windows installer is built automatically and the
> app's tests pass on Windows, but nobody has installed it on a real computer so far. If
> something does not work, please
> [open an issue](https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/issues).

You need 64-bit Windows 10 or Windows 11.

1. Double-click `Video Downloader_0.1.0_x64-setup.exe`.
2. Windows may show a blue box that says **Windows protected your PC**. It appears because
   the installer is not signed with a paid certificate. Click **More info**, then
   **Run anyway**.
3. Follow the installer. It installs for your own user account, so it does not ask for an
   administrator password.
4. Start **Video Downloader** from the Start menu.

The window is drawn by Microsoft Edge WebView2. Windows 11 always has it and an up-to-date
Windows 10 has it too. If it is missing, the installer downloads it, which needs an
internet connection.

### Uninstall on Windows

Open **Settings**, then **Apps**, then **Installed apps** (on Windows 10 it is called
**Apps & features**). Find **Video Downloader** and choose **Uninstall**.

The uninstaller has a box, **Delete the application data**. Tick it if you also want the
app's own data removed (the folder `%APPDATA%\com.tahidul.videodownloader`). Your
downloaded videos are not in that folder and are not touched.

## The first start, and keeping it working

On its first start the app copies its downloader engine (yt-dlp) into its own data folder:

| System | Folder |
|---|---|
| Linux | `~/.local/share/com.tahidul.videodownloader/engine/` |
| Windows | `%APPDATA%\com.tahidul.videodownloader\engine\` |

Sites change often, and an old engine then stops working. When a download fails, press
**Update downloader engine** in the app and try again. That fetches the newest yt-dlp; the
app itself does not need to be reinstalled.

## Build it yourself (Linux)

This always works, with no GitHub account, but it takes a while and needs developer tools.

1. Install the system packages:

   ```bash
   sudo apt update && sudo apt install -y build-essential pkg-config curl wget file gnupg xz-utils zlib1g-dev libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
   ```

2. Install [Rust](https://rustup.rs), [Node.js](https://nodejs.org) (the project is built
   with version 24) and [pnpm](https://pnpm.io).

3. Get the code and build:

   ```bash
   git clone https://github.com/mdtahidulislam/video-downloader-desktop-rust-app.git
   cd video-downloader-desktop-rust-app
   rustup target add wasm32-unknown-unknown
   cargo install trunk --locked
   cargo install tauri-cli --version "^2" --locked
   pnpm install --dir ui
   scripts/build-ffmpeg-mini.sh
   scripts/fetch-binaries.sh
   cargo tauri build
   ```

The installers appear in `target/release/bundle/deb/` and `target/release/bundle/appimage/`.
Install one of them as described above.

If the build stops with a strange compiler crash on a machine with little memory, run the
last command again as `cargo tauri build -- -j 2`.

## macOS

The same GitHub Actions run also builds macOS disk images (`video-downloader-macos-arm64`
for Apple Silicon, `video-downloader-macos-x64` for Intel). Nobody has opened those on a
real Mac yet, so treat them as untested.

## Licence

The app's own code is under the MIT licence: see [LICENSE](LICENSE). The installers also
contain yt-dlp (GPLv3 or later) and FFmpeg (LGPL 2.1 or later); see
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
