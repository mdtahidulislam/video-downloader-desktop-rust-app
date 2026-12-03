use serde::{Deserialize, Serialize};

/// Which external tools the backend could find at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentReport {
    pub ytdlp_found: bool,
    /// Without ffmpeg, video and audio streams cannot be merged, so 1080p and above fail.
    pub ffmpeg_found: bool,
}
