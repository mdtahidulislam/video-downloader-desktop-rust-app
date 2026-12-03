use std::path::Path;

fn main() {
    // `bundle.resources` in tauri.conf.json points at this folder, and Tauri refuses to build
    // when it does not exist. It is git-ignored, so a fresh clone has to get it from here.
    std::fs::create_dir_all("binaries").expect("could not create src-tauri/binaries");
    require_bundled_engine();
    tauri_build::build()
}

/// Fails a desktop release build when the engine files are not in `binaries/`.
///
/// Everything in that folder is bundled into the installer (`bundle.resources` in
/// tauri.conf.json). Without yt-dlp and ffmpeg the installer would build fine and then be
/// unable to download anything, and without yt-dlp's licence list it would hand out a
/// GPL-licensed binary without its licences, so it is better to stop here. Debug builds are
/// let through: in development the app falls back to a yt-dlp in its data folder or on
/// `PATH`.
fn require_bundled_engine() {
    println!("cargo:rerun-if-changed=binaries");
    println!("cargo:rerun-if-env-changed=VD_ALLOW_MISSING_ENGINE");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let is_release = std::env::var("PROFILE").as_deref() == Ok("release");
    let is_mobile = matches!(target_os.as_str(), "android" | "ios");
    if !is_release || is_mobile || std::env::var_os("VD_ALLOW_MISSING_ENGINE").is_some() {
        return;
    }

    // Written by scripts/fetch-binaries.sh together with the yt-dlp binary.
    let licences = "LICENSES-yt-dlp.txt";
    let names = if target_os == "windows" {
        ["yt-dlp.exe", "ffmpeg.exe", licences]
    } else {
        ["yt-dlp", "ffmpeg", licences]
    };
    let missing: Vec<&str> = names
        .into_iter()
        .filter(|name| !Path::new("binaries").join(name).is_file())
        .collect();
    if !missing.is_empty() {
        panic!(
            "\n\nsrc-tauri/binaries/ is missing {}.\n\
             Run scripts/build-ffmpeg-mini.sh (Linux and macOS) and scripts/fetch-binaries.sh first,\n\
             or set VD_ALLOW_MISSING_ENGINE=1 to build without a bundled engine.\n\n",
            missing.join(", ")
        );
    }
}
