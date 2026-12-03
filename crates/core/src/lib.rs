//! Rules shared by the backend and the UI.
//!
//! Everything here is a pure function or a plain data type, so it compiles for both
//! native targets and `wasm32-unknown-unknown`. No process, filesystem or async code
//! belongs in this crate.

mod args;
mod environment;
mod error;
mod event;
mod info;
mod progress;
mod quality;

pub use args::{DownloadRequest, clean_url, download_args, info_args, update_args};
pub use environment::EnvironmentReport;
pub use error::CoreError;
pub use event::{ENGINE_EVENT, EngineEvent};
pub use info::VideoInfo;
pub use progress::{
    DownloadPhase, PROGRESS_TEMPLATE, Progress, format_percent, format_speed, parse_progress_line,
};
pub use quality::{DEFAULT_HEIGHTS, LABEL_AUDIO_M4A, LABEL_AUDIO_MP3, LABEL_BEST, Quality};
