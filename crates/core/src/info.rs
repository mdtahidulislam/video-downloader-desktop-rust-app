use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{CoreError, Quality};

/// What "Check quality" learns about a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoInfo {
    pub title: String,
    /// Distinct video heights the site offers, tallest first.
    pub heights: Vec<u32>,
}

impl VideoInfo {
    /// Reads the JSON that `yt-dlp --dump-single-json` prints.
    pub fn from_json(json: &str) -> Result<Self, CoreError> {
        let root: Value =
            serde_json::from_str(json).map_err(|e| CoreError::InvalidInfo(e.to_string()))?;
        if !root.is_object() {
            return Err(CoreError::InvalidInfo("expected a JSON object".to_string()));
        }

        let title = root
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        let mut heights: Vec<u32> = root
            .get("formats")
            .and_then(Value::as_array)
            .map(|formats| formats.iter().filter_map(video_height).collect())
            .unwrap_or_default();
        heights.sort_unstable_by(|a, b| b.cmp(a));
        heights.dedup();

        Ok(Self { title, heights })
    }

    /// The quality list to show for this video.
    pub fn qualities(&self) -> Vec<Quality> {
        Quality::list_for_heights(&self.heights)
    }
}

/// Height of a format that carries video. Audio-only formats report `vcodec: "none"`.
fn video_height(format: &Value) -> Option<u32> {
    if format.get("vcodec").and_then(Value::as_str) == Some("none") {
        return None;
    }
    let height = format.get("height")?;
    let height = height
        .as_u64()
        .or_else(|| height.as_f64().map(|h| h.round() as u64))?;
    u32::try_from(height).ok().filter(|h| *h > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_title_and_distinct_video_heights() {
        let json = r#"{
            "title": "বাংলা ভিডিও",
            "formats": [
                {"format_id": "140", "vcodec": "none", "acodec": "mp4a.40.2", "height": null},
                {"format_id": "136", "vcodec": "avc1.4d401f", "height": 720},
                {"format_id": "247", "vcodec": "vp9", "height": 720},
                {"format_id": "137", "vcodec": "avc1.640028", "height": 1080},
                {"format_id": "sb0", "vcodec": "none", "height": 90},
                {"format_id": "18", "height": 360.0}
            ]
        }"#;
        let info = VideoInfo::from_json(json).unwrap();
        assert_eq!(info.title, "বাংলা ভিডিও");
        assert_eq!(info.heights, [1080, 720, 360]);
        assert_eq!(
            info.qualities(),
            [
                Quality::Best,
                Quality::Height(1080),
                Quality::Height(720),
                Quality::Height(360),
                Quality::AudioM4a,
                Quality::AudioMp3,
            ]
        );
    }

    #[test]
    fn missing_fields_are_tolerated() {
        let info = VideoInfo::from_json("{}").unwrap();
        assert_eq!(info.title, "");
        assert!(info.heights.is_empty());
    }

    #[test]
    fn rejects_output_that_is_not_json() {
        assert!(matches!(
            VideoInfo::from_json("ERROR: Unsupported URL"),
            Err(CoreError::InvalidInfo(_))
        ));
        assert!(matches!(
            VideoInfo::from_json("[]"),
            Err(CoreError::InvalidInfo(_))
        ));
    }
}
