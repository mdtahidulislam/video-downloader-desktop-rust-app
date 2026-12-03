use serde::{Deserialize, Serialize};

use crate::{DownloadPhase, Progress};

/// Name of the Tauri event that carries [`EngineEvent`]s from the backend to the UI.
pub const ENGINE_EVENT: &str = "engine-event";

/// What the backend streams to the UI while a download runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EngineEvent {
    /// Bytes are arriving. `percent` is `None` while the total size is unknown.
    Progress {
        percent: Option<f64>,
        speed: Option<f64>,
    },
    /// A stream finished downloading; merging / remuxing is next.
    Processing,
    /// A line of engine output for the log pane.
    Log { line: String },
}

impl From<Progress> for EngineEvent {
    fn from(progress: Progress) -> Self {
        match progress.phase {
            DownloadPhase::Downloading => EngineEvent::Progress {
                percent: progress.percent(),
                speed: progress.speed,
            },
            DownloadPhase::Finished => EngineEvent::Processing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_progress_line;

    #[test]
    fn progress_lines_become_events() {
        let downloading = parse_progress_line("VDP|downloading|50|200|NA|10").unwrap();
        assert_eq!(
            EngineEvent::from(downloading),
            EngineEvent::Progress {
                percent: Some(25.0),
                speed: Some(10.0)
            }
        );

        let finished = parse_progress_line("VDP|finished|200|200|NA|NA").unwrap();
        assert_eq!(EngineEvent::from(finished), EngineEvent::Processing);
    }

    #[test]
    fn events_serialize_with_a_type_tag() {
        let json = serde_json::to_string(&EngineEvent::Log { line: "hi".into() }).unwrap();
        assert_eq!(json, r#"{"type":"log","line":"hi"}"#);
        assert_eq!(
            serde_json::to_string(&EngineEvent::Processing).unwrap(),
            r#"{"type":"processing"}"#
        );
    }
}
