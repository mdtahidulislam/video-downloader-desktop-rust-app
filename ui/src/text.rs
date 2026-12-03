//! Every piece of text the UI itself produces, in one place so another language can be
//! added later. (Error details from the engine arrive already worded.)

pub const APP_TITLE: &str = "Video Downloader";

pub const URL_LABEL: &str = "Video link (YouTube, Facebook and more)";
pub const URL_PLACEHOLDER: &str = "Paste a link here";
pub const CHECK_QUALITY: &str = "Check quality";

pub const QUALITY_LABEL: &str = "Quality";
pub const SAVE_TO_LABEL: &str = "Save to";
pub const BROWSE: &str = "Browse";

pub const DOWNLOAD: &str = "Download";
pub const UPDATE_ENGINE: &str = "Update downloader engine";

pub const STATUS_READY: &str = "Ready";
pub const STATUS_CHECKING: &str = "Checking...";
pub const STATUS_FAILED_TO_READ: &str = "Failed to read link";
pub const STATUS_DOWNLOADING: &str = "Downloading...";
pub const STATUS_PROCESSING: &str = "Processing (merging audio + video)...";
pub const STATUS_DONE: &str = "Done";
pub const STATUS_FAILED: &str = "Failed";
pub const STATUS_UPDATING: &str = "Updating downloader engine...";
pub const STATUS_UPDATED: &str = "Downloader engine is up to date";
pub const STATUS_UPDATE_FAILED: &str = "Engine update failed";
pub const STATUS_NO_FOLDER: &str = "Choose a folder to save to first";

pub const LOG_AVAILABLE: &str = "Available:";
pub const LOG_NO_VIDEO_HEIGHTS: &str = "No video qualities reported (audio only?)";
pub const LOG_DONE: &str = "Done!";
pub const LOG_ERROR: &str = "Error:";
pub const LOG_TIP_UPDATE: &str = "Tip: press \"Update downloader engine\" and try again.";
pub const LOG_NO_YTDLP: &str =
    "WARNING: the download engine (yt-dlp) was not found. Downloads will not work.";
pub const LOG_NO_FFMPEG: &str =
    "WARNING: ffmpeg was not found. 1080p and higher need ffmpeg to merge video and audio.";
