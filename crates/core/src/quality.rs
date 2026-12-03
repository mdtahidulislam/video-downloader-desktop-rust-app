use serde::{Deserialize, Serialize};

pub const LABEL_BEST: &str = "Best available";
pub const LABEL_AUDIO_M4A: &str = "Audio only (M4A - original quality)";
pub const LABEL_AUDIO_MP3: &str = "Audio only (MP3)";

/// Heights offered before a link has been checked.
pub const DEFAULT_HEIGHTS: [u32; 5] = [2160, 1440, 1080, 720, 480];

/// What the user picks in the quality list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Quality {
    Best,
    /// Video no taller than this many pixels, e.g. `Height(1080)` for "1080p".
    Height(u32),
    AudioM4a,
    AudioMp3,
}

impl Quality {
    /// Text shown in the quality list.
    pub fn label(self) -> String {
        match self {
            Quality::Best => LABEL_BEST.to_string(),
            Quality::Height(h) => format!("{h}p"),
            Quality::AudioM4a => LABEL_AUDIO_M4A.to_string(),
            Quality::AudioMp3 => LABEL_AUDIO_MP3.to_string(),
        }
    }

    /// Inverse of [`Quality::label`].
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            LABEL_BEST => Some(Quality::Best),
            LABEL_AUDIO_M4A => Some(Quality::AudioM4a),
            LABEL_AUDIO_MP3 => Some(Quality::AudioMp3),
            other => other
                .strip_suffix('p')
                .and_then(|h| h.parse::<u32>().ok())
                .filter(|h| *h > 0)
                .map(Quality::Height),
        }
    }

    pub fn is_audio(self) -> bool {
        matches!(self, Quality::AudioM4a | Quality::AudioMp3)
    }

    /// yt-dlp `-f` selector. Each selector prefers H.264 + AAC in MP4 (plays everywhere),
    /// then falls back step by step so a download never fails just because the preferred
    /// codec is missing. These strings are carried over unchanged from the Python app.
    pub fn format_selector(self) -> String {
        match self {
            Quality::AudioM4a => "bestaudio[ext=m4a]/bestaudio".to_string(),
            Quality::AudioMp3 => "bestaudio/best".to_string(),
            Quality::Best => concat!(
                "bestvideo[ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/",
                "bestvideo[ext=mp4]+bestaudio[ext=m4a]/",
                "bestvideo+bestaudio/best[ext=mp4]/best",
            )
            .to_string(),
            Quality::Height(h) => format!(
                "bestvideo[height<={h}][ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/\
                 bestvideo[height<={h}][ext=mp4]+bestaudio[ext=m4a]/\
                 bestvideo[height<={h}]+bestaudio/\
                 best[height<={h}][ext=mp4]/best[height<={h}]/best"
            ),
        }
    }

    /// yt-dlp `-o` file name template. `.150B` caps the title at 150 bytes so the file
    /// name stays valid on every filesystem.
    pub fn output_template(self) -> &'static str {
        if self.is_audio() {
            "%(title).150B.%(ext)s"
        } else {
            "%(title).150B [%(height)sp].%(ext)s"
        }
    }

    /// The list shown before any link has been checked.
    pub fn default_list() -> Vec<Quality> {
        Self::list_for_heights(&DEFAULT_HEIGHTS)
    }

    /// The list shown after a link has been checked: Best, each real height from tallest
    /// to shortest, then the audio options.
    pub fn list_for_heights(heights: &[u32]) -> Vec<Quality> {
        let mut sorted: Vec<u32> = heights.iter().copied().filter(|h| *h > 0).collect();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        sorted.dedup();

        let mut list = Vec::with_capacity(sorted.len() + 3);
        list.push(Quality::Best);
        list.extend(sorted.into_iter().map(Quality::Height));
        list.push(Quality::AudioM4a);
        list.push(Quality::AudioMp3);
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_list_matches_the_python_app() {
        let labels: Vec<String> = Quality::default_list()
            .into_iter()
            .map(Quality::label)
            .collect();
        assert_eq!(
            labels,
            [
                "Best available",
                "2160p",
                "1440p",
                "1080p",
                "720p",
                "480p",
                "Audio only (M4A - original quality)",
                "Audio only (MP3)",
            ]
        );
    }

    #[test]
    fn checked_list_is_sorted_and_deduplicated() {
        let list = Quality::list_for_heights(&[720, 1080, 720, 0, 360]);
        assert_eq!(
            list,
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
    fn list_without_video_heights_still_offers_best_and_audio() {
        assert_eq!(
            Quality::list_for_heights(&[]),
            [Quality::Best, Quality::AudioM4a, Quality::AudioMp3]
        );
    }

    #[test]
    fn labels_round_trip() {
        for q in Quality::default_list() {
            assert_eq!(Quality::from_label(&q.label()), Some(q));
        }
        assert_eq!(Quality::from_label("0p"), None);
        assert_eq!(Quality::from_label("p"), None);
        assert_eq!(Quality::from_label("1080"), None);
        assert_eq!(Quality::from_label("something else"), None);
    }

    #[test]
    fn selectors_match_the_python_app() {
        assert_eq!(
            Quality::AudioM4a.format_selector(),
            "bestaudio[ext=m4a]/bestaudio"
        );
        assert_eq!(Quality::AudioMp3.format_selector(), "bestaudio/best");
        assert_eq!(
            Quality::Best.format_selector(),
            "bestvideo[ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/\
             bestvideo[ext=mp4]+bestaudio[ext=m4a]/\
             bestvideo+bestaudio/best[ext=mp4]/best"
        );
        assert_eq!(
            Quality::Height(1080).format_selector(),
            "bestvideo[height<=1080][ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/\
             bestvideo[height<=1080][ext=mp4]+bestaudio[ext=m4a]/\
             bestvideo[height<=1080]+bestaudio/\
             best[height<=1080][ext=mp4]/best[height<=1080]/best"
        );
    }

    #[test]
    fn output_templates_match_the_python_app() {
        assert_eq!(
            Quality::Best.output_template(),
            "%(title).150B [%(height)sp].%(ext)s"
        );
        assert_eq!(
            Quality::Height(720).output_template(),
            "%(title).150B [%(height)sp].%(ext)s"
        );
        assert_eq!(Quality::AudioM4a.output_template(), "%(title).150B.%(ext)s");
        assert_eq!(Quality::AudioMp3.output_template(), "%(title).150B.%(ext)s");
    }
}
