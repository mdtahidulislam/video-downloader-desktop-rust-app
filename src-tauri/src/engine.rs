//! Access to the download engine (yt-dlp + ffmpeg).
//!
//! Everything platform-specific sits behind [`Engine`]. Desktop spawns the yt-dlp binary;
//! Android cannot run that binary and will get its own implementation that calls a
//! Kotlin plugin.

mod desktop;
mod paths;
mod process;

use std::future::Future;

use thiserror::Error;
use vd_core::{CoreError, DownloadRequest, EngineEvent, EnvironmentReport, VideoInfo};

pub use desktop::DesktopEngine;

/// The engine for the platform this build targets.
#[cfg(desktop)]
pub type PlatformEngine = DesktopEngine;

pub trait Engine {
    /// Which tools are available. Cheap enough to call at startup.
    fn environment(&self) -> EnvironmentReport;

    /// Reads a link's title and available qualities without downloading.
    fn fetch_info(&self, url: &str) -> impl Future<Output = Result<VideoInfo, EngineError>> + Send;

    /// Downloads one video or audio file, reporting progress through `on_event`.
    fn download(
        &self,
        request: &DownloadRequest,
        on_event: impl FnMut(EngineEvent) + Send,
    ) -> impl Future<Output = Result<(), EngineError>> + Send;

    /// Replaces the engine with its newest release, reporting what happened through
    /// `on_event`.
    fn update(
        &self,
        on_event: impl FnMut(EngineEvent) + Send,
    ) -> impl Future<Output = Result<(), EngineError>> + Send;
}

/// The messages are shown to the user as-is.
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("yt-dlp was not found, so nothing can be downloaded. Reinstall the app.")]
    YtDlpMissing,
    #[error("Could not start {program}: {source}")]
    Spawn {
        program: String,
        #[source]
        source: std::io::Error,
    },
    /// yt-dlp ran and reported a failure; this is its own message.
    #[error("{0}")]
    Failed(String),
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("Could not prepare the download engine: {0}")]
    Io(#[from] std::io::Error),
}
