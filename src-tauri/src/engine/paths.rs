//! Where the yt-dlp and ffmpeg binaries live.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use super::EngineError;

const YTDLP: &str = if cfg!(windows) {
    "yt-dlp.exe"
} else {
    "yt-dlp"
};
const FFMPEG: &str = if cfg!(windows) {
    "ffmpeg.exe"
} else {
    "ffmpeg"
};

/// Folder inside the app's bundled resources that holds the shipped binaries.
const BUNDLED_DIR: &str = "bin";
/// Folder inside the app's data directory that holds the updatable yt-dlp.
const ENGINE_DIR: &str = "engine";

/// The yt-dlp binary to run.
///
/// The app runs a copy in its data directory, because the install location is read-only
/// and yt-dlp has to be able to replace itself when the user updates the engine. That
/// copy is made from the bundled binary the first time it is needed. A yt-dlp on `PATH`
/// is the last resort, which also covers development builds that bundle nothing.
///
/// This touches the filesystem (and copies ~35 MB once), so call it off the main thread.
pub fn ytdlp(app: &AppHandle) -> Result<PathBuf, EngineError> {
    if let Ok(data_dir) = app.path().app_data_dir() {
        let installed = data_dir.join(ENGINE_DIR).join(YTDLP);
        if installed.is_file() {
            return Ok(installed);
        }
        if let Some(bundled) = bundled(app, YTDLP) {
            install(&bundled, &installed)?;
            return Ok(installed);
        }
    }
    find_on_path(YTDLP, std::env::var_os("PATH").as_deref()).ok_or(EngineError::YtDlpMissing)
}

/// The folder that holds ffmpeg: the bundled one if present, otherwise the first on `PATH`.
pub fn ffmpeg_dir(app: &AppHandle) -> Option<PathBuf> {
    let ffmpeg = bundled(app, FFMPEG)
        .or_else(|| find_on_path(FFMPEG, std::env::var_os("PATH").as_deref()))?;
    ffmpeg.parent().map(Path::to_path_buf)
}

fn bundled(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let path = app.path().resource_dir().ok()?.join(BUNDLED_DIR).join(name);
    path.is_file().then_some(path)
}

/// Copies an executable into place. The copy goes to a temporary name first so an
/// interrupted copy can never be mistaken for a complete binary.
fn install(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let partial = to.with_extension("partial");
    std::fs::copy(from, &partial)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755))?;
    }
    std::fs::rename(&partial, to)
}

fn find_on_path(name: &str, path_var: Option<&OsStr>) -> Option<PathBuf> {
    std::env::split_paths(path_var?)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty folder under the system temp directory.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vd-paths-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_the_first_match_on_path() {
        let root = temp_dir("find");
        let (empty, first, second) = (root.join("empty"), root.join("first"), root.join("second"));
        for dir in [&empty, &first, &second] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(first.join("tool"), b"1").unwrap();
        std::fs::write(second.join("tool"), b"2").unwrap();

        let path_var = std::env::join_paths([&empty, &first, &second]).unwrap();
        assert_eq!(
            find_on_path("tool", Some(&path_var)),
            Some(first.join("tool"))
        );
        assert_eq!(find_on_path("missing", Some(&path_var)), None);
        assert_eq!(find_on_path("tool", None), None);

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn install_copies_and_leaves_no_partial_file() {
        let root = temp_dir("install");
        let source = root.join("source-binary");
        let target = root.join("engine").join("yt-dlp");
        std::fs::write(&source, b"binary").unwrap();

        install(&source, &target).unwrap();

        assert_eq!(std::fs::read(&target).unwrap(), b"binary");
        assert!(!target.with_extension("partial").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&target).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "the copy must be executable");
        }

        std::fs::remove_dir_all(root).unwrap();
    }
}
