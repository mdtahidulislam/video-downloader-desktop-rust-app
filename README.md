# Video Downloader

A small desktop app that downloads video or audio from YouTube, Facebook and the many
other sites that [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports. Paste a link, pick a
quality, press Download.

Video and audio are saved exactly as the site serves them, with no re-encoding, so quality
never drops. The one exception is the MP3 option, which converts the audio to MP3.

Every installer already contains yt-dlp and ffmpeg. Nothing else has to be downloaded. All
of them are on the [newest release](https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/releases/latest)
page.

## Install on Linux

### Ubuntu, Debian, Linux Mint: one command

Open a terminal and run:

```bash
curl -fsSL https://raw.githubusercontent.com/mdtahidulislam/video-downloader-desktop-rust-app/main/install.sh | sudo bash
```

It asks for your password, downloads the newest version from GitHub, checks the download
and installs it. When it has finished, start **Video Downloader** from the applications
menu, or run `video-downloader` in a terminal.

- To upgrade later, run the same command again.
- If the terminal says `curl: command not found`, run `sudo apt install curl` first.
- You need a 64-bit (x86_64) system with Ubuntu 22.04 or newer, or another distribution of
  about that age or newer.

To remove the app:

```bash
sudo apt remove video-downloader
```

### Other distributions: the AppImage

Nothing is installed; it is a single file that you run. Download it, make it executable
once, then start it:

```bash
curl -fL -o video-downloader.AppImage https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/releases/latest/download/video-downloader-linux-amd64.AppImage
chmod +x video-downloader.AppImage
./video-downloader.AppImage
```

If it stops with an error that mentions FUSE, start it this way instead:

```bash
./video-downloader.AppImage --appimage-extract-and-run
```

To remove it, delete the file.

### Removing the app's own data

Uninstalling leaves the app's data folder behind. To remove it too:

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

1. Download [video-downloader-windows-x64-setup.exe](https://github.com/mdtahidulislam/video-downloader-desktop-rust-app/releases/latest/download/video-downloader-windows-x64-setup.exe)
   and double-click it.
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

## macOS

The release page also has macOS disk images (`video-downloader-macos-arm64.dmg` for Apple
Silicon, `video-downloader-macos-x64.dmg` for Intel). Nobody has opened those on a real Mac
yet, so treat them as untested.

## Build it yourself (Linux)

You do not need this to use the app. It is for changing the code.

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

If the build stops with a strange compiler crash on a machine with little memory, run the
last command again as `cargo tauri build -- -j 2`.

## Licence

The app's own code is under the MIT licence: see [LICENSE](LICENSE). The installers also
contain yt-dlp (GPLv3 or later) and FFmpeg (LGPL 2.1 or later); see
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
