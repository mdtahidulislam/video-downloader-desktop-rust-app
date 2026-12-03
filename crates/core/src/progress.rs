//! Machine-readable download progress.
//!
//! yt-dlp is told to print one line per update in a format only this module reads, so the
//! app never has to scrape the human-readable progress bar (which changes between versions
//! and locales).

const PREFIX: &str = "VDP|";

/// Value for yt-dlp's `--progress-template`. Missing numbers are printed as `NA`.
pub const PROGRESS_TEMPLATE: &str = "download:VDP|%(progress.status)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadPhase {
    Downloading,
    /// One stream is fully downloaded. Video and audio are separate streams, so this can
    /// happen twice per download; merging and remuxing follow.
    Finished,
}

/// One progress update parsed from a yt-dlp output line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub phase: DownloadPhase,
    pub downloaded_bytes: f64,
    /// Exact size when the site reports it, otherwise yt-dlp's estimate.
    pub total_bytes: Option<f64>,
    /// Bytes per second.
    pub speed: Option<f64>,
}

impl Progress {
    /// 0-100, or `None` while the total size is unknown.
    pub fn percent(&self) -> Option<f64> {
        let total = self.total_bytes.filter(|t| *t > 0.0)?;
        Some((self.downloaded_bytes * 100.0 / total).clamp(0.0, 100.0))
    }
}

/// Parses a line produced by [`PROGRESS_TEMPLATE`]. Returns `None` for every other line,
/// which the caller should treat as ordinary log output.
pub fn parse_progress_line(line: &str) -> Option<Progress> {
    let rest = line.trim().strip_prefix(PREFIX)?;
    let mut fields = rest.split('|');

    let phase = match fields.next()? {
        "downloading" => DownloadPhase::Downloading,
        "finished" => DownloadPhase::Finished,
        _ => return None,
    };
    let downloaded_bytes = number(fields.next()?).unwrap_or(0.0);
    let total_exact = number(fields.next()?);
    let total_estimate = number(fields.next()?);
    let speed = number(fields.next()?);

    Some(Progress {
        phase,
        downloaded_bytes,
        total_bytes: total_exact.or(total_estimate),
        speed,
    })
}

/// A finite, non-negative number, or `None` for `NA` and anything unparsable.
fn number(field: &str) -> Option<f64> {
    field
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.0)
}

/// `45.3%`
pub fn format_percent(percent: f64) -> String {
    format!("{percent:.1}%")
}

/// `1.23MiB/s`, in the binary units yt-dlp itself uses.
pub fn format_speed(bytes_per_second: f64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes_per_second.max(0.0);
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.2}{}/s", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_and_parser_agree_on_the_prefix() {
        assert!(PROGRESS_TEMPLATE.starts_with(&format!("download:{PREFIX}")));
    }

    #[test]
    fn parses_a_downloading_line_with_exact_total() {
        let p = parse_progress_line("VDP|downloading|1048576|4194304|NA|524288.0").unwrap();
        assert_eq!(p.phase, DownloadPhase::Downloading);
        assert_eq!(p.downloaded_bytes, 1_048_576.0);
        assert_eq!(p.total_bytes, Some(4_194_304.0));
        assert_eq!(p.speed, Some(524_288.0));
        assert_eq!(p.percent(), Some(25.0));
    }

    #[test]
    fn falls_back_to_the_estimated_total() {
        let p = parse_progress_line("VDP|downloading|500|NA|2000.0|NA\r\n").unwrap();
        assert_eq!(p.total_bytes, Some(2000.0));
        assert_eq!(p.speed, None);
        assert_eq!(p.percent(), Some(25.0));
    }

    #[test]
    fn percent_is_unknown_without_a_total_and_never_exceeds_100() {
        let unknown = parse_progress_line("VDP|downloading|500|NA|NA|NA").unwrap();
        assert_eq!(unknown.percent(), None);

        let over = parse_progress_line("VDP|downloading|300|NA|200|NA").unwrap();
        assert_eq!(over.percent(), Some(100.0));
    }

    #[test]
    fn parses_a_finished_line() {
        let p = parse_progress_line("VDP|finished|4194304|4194304|NA|NA").unwrap();
        assert_eq!(p.phase, DownloadPhase::Finished);
        assert_eq!(p.percent(), Some(100.0));
    }

    #[test]
    fn other_lines_are_not_progress() {
        assert_eq!(
            parse_progress_line("[Merger] Merging formats into \"a.mp4\""),
            None
        );
        assert_eq!(parse_progress_line("ERROR: Unsupported URL"), None);
        assert_eq!(parse_progress_line("VDP|error|0|NA|NA|NA"), None);
        assert_eq!(parse_progress_line("VDP|downloading|1"), None);
        assert_eq!(parse_progress_line(""), None);
    }

    #[test]
    fn formats_speed_and_percent() {
        assert_eq!(format_speed(512.0), "512.00B/s");
        assert_eq!(format_speed(1536.0), "1.50KiB/s");
        assert_eq!(format_speed(1_289_748.0), "1.23MiB/s");
        assert_eq!(format_speed(-5.0), "0.00B/s");
        assert_eq!(format_percent(45.25), "45.2%");
        assert_eq!(format_percent(100.0), "100.0%");
    }
}
