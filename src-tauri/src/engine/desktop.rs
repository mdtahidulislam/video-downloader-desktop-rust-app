use tauri::AppHandle;
use vd_core::{
    DownloadRequest, EngineEvent, EnvironmentReport, VideoInfo, download_args, info_args,
    update_args,
};

use super::{Engine, EngineError, paths, process};

/// Runs the yt-dlp binary as a child process (Windows, Linux, macOS).
pub struct DesktopEngine {
    app: AppHandle,
}

impl DesktopEngine {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl Engine for DesktopEngine {
    fn environment(&self) -> EnvironmentReport {
        EnvironmentReport {
            ytdlp_found: paths::ytdlp(&self.app).is_ok(),
            ffmpeg_found: paths::ffmpeg_dir(&self.app).is_some(),
        }
    }

    async fn fetch_info(&self, url: &str) -> Result<VideoInfo, EngineError> {
        let args = info_args(url)?;
        let ytdlp = paths::ytdlp(&self.app)?;
        process::fetch_info(&ytdlp, &args).await
    }

    async fn download(
        &self,
        request: &DownloadRequest,
        on_event: impl FnMut(EngineEvent) + Send,
    ) -> Result<(), EngineError> {
        let ffmpeg_dir = paths::ffmpeg_dir(&self.app);
        let ffmpeg_dir = ffmpeg_dir.as_deref().map(|dir| dir.to_string_lossy());
        let args = download_args(request, ffmpeg_dir.as_deref())?;
        let ytdlp = paths::ytdlp(&self.app)?;
        process::download(&ytdlp, &args, on_event).await
    }

    async fn update(&self, on_event: impl FnMut(EngineEvent) + Send) -> Result<(), EngineError> {
        let ytdlp = paths::ytdlp(&self.app)?;
        process::run_logged(&ytdlp, &update_args(), on_event).await
    }
}
