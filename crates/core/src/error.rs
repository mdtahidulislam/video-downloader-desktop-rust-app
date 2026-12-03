use thiserror::Error;

/// Errors raised by the pure rules in this crate. The messages are shown to the user.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CoreError {
    #[error("Paste a video link first")]
    EmptyUrl,
    #[error("Could not read the video information: {0}")]
    InvalidInfo(String),
}
