//! Builds the yt-dlp command lines.
//!
//! The Python app configured yt-dlp through its Python API; these are the equivalent CLI
//! flags. Arguments are returned as a list and must be passed to the process as-is, never
//! through a shell.

use serde::{Deserialize, Serialize};

use crate::{CoreError, PROGRESS_TEMPLATE, Quality};

/// Everything needed to start one download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub url: String,
    pub quality: Quality,
    /// Absolute path of the folder to save into.
    pub out_dir: String,
}

/// Trims the link and rejects an empty one.
pub fn clean_url(url: &str) -> Result<&str, CoreError> {
    let url = url.trim();
    if url.is_empty() {
        Err(CoreError::EmptyUrl)
    } else {
        Ok(url)
    }
}

/// Flags every invocation shares: no warnings, and UTF-8 output so non-ASCII titles
/// survive on Windows, where the console code page would otherwise mangle them.
fn common_args() -> Vec<String> {
    strings(&["--no-warnings", "--encoding", "utf-8", "--no-playlist"])
}

/// Arguments that make yt-dlp print the link's metadata as JSON without downloading.
pub fn info_args(url: &str) -> Result<Vec<String>, CoreError> {
    let url = clean_url(url)?;
    let mut args = common_args();
    args.push("--dump-single-json".to_string());
    push_url(&mut args, url);
    Ok(args)
}

/// Arguments for a download. `ffmpeg_dir` is the folder holding the ffmpeg binary, if one
/// was found.
pub fn download_args(
    request: &DownloadRequest,
    ffmpeg_dir: Option<&str>,
) -> Result<Vec<String>, CoreError> {
    let url = clean_url(&request.url)?;
    let quality = request.quality;

    let mut args = common_args();
    // Quiet except for our own progress lines, one per line.
    args.extend(strings(&["--quiet", "--progress", "--newline"]));
    args.extend([
        "--progress-template".to_string(),
        PROGRESS_TEMPLATE.to_string(),
    ]);
    args.extend(["--format".to_string(), quality.format_selector()]);
    // The folder goes in `--paths`, not in the template, so a `%` in a folder name is
    // never read as a template field.
    args.extend(["--paths".to_string(), format!("home:{}", request.out_dir)]);
    args.extend([
        "--output".to_string(),
        quality.output_template().to_string(),
    ]);
    args.extend(strings(&["--merge-output-format", "mp4"]));

    match quality {
        // Keep the original audio stream untouched.
        Quality::AudioM4a => {}
        // The one case that re-encodes.
        Quality::AudioMp3 => args.extend(strings(&[
            "--extract-audio",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "320K",
        ])),
        // Container change only (e.g. .webm -> .mp4); streams are copied, not re-encoded.
        Quality::Best | Quality::Height(_) => args.extend(strings(&["--remux-video", "mp4"])),
    }

    if let Some(dir) = ffmpeg_dir {
        args.extend(["--ffmpeg-location".to_string(), dir.to_string()]);
    }

    push_url(&mut args, url);
    Ok(args)
}

/// Arguments that make a standalone yt-dlp binary replace itself with the newest release.
pub fn update_args() -> Vec<String> {
    strings(&["--update"])
}

/// `--` ends option parsing, so a link starting with `-` can never be read as a flag.
fn push_url(args: &mut Vec<String>, url: &str) {
    args.push("--".to_string());
    args.push(url.to_string());
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "https://example.com/watch?v=abc";

    fn request(quality: Quality) -> DownloadRequest {
        DownloadRequest {
            url: format!("  {URL}\n"),
            quality,
            out_dir: "/home/user/Downloads".to_string(),
        }
    }

    /// The value that follows `flag`.
    fn value_of<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        let at = args.iter().position(|a| a == flag)?;
        args.get(at + 1).map(String::as_str)
    }

    fn has(args: &[String], flag: &str) -> bool {
        args.iter().any(|a| a == flag)
    }

    #[test]
    fn empty_links_are_rejected() {
        assert_eq!(clean_url("   "), Err(CoreError::EmptyUrl));
        assert_eq!(info_args(""), Err(CoreError::EmptyUrl));
        let mut req = request(Quality::Best);
        req.url = "\t".to_string();
        assert_eq!(download_args(&req, None), Err(CoreError::EmptyUrl));
    }

    #[test]
    fn info_args_dump_json_for_a_single_video() {
        let args = info_args(&format!(" {URL} ")).unwrap();
        assert!(has(&args, "--dump-single-json"));
        assert!(has(&args, "--no-playlist"));
        assert_eq!(&args[args.len() - 2..], ["--", URL]);
    }

    #[test]
    fn the_link_is_always_last_and_guarded() {
        let mut req = request(Quality::Best);
        req.url = "--exec=evil".to_string();
        let args = download_args(&req, None).unwrap();
        assert_eq!(&args[args.len() - 2..], ["--", "--exec=evil"]);
        // Nothing before the guard is the link.
        assert!(!args[..args.len() - 2].iter().any(|a| a == "--exec=evil"));
    }

    #[test]
    fn video_download_merges_and_remuxes_to_mp4() {
        let args = download_args(&request(Quality::Height(1080)), Some("/opt/ffmpeg")).unwrap();
        assert_eq!(
            value_of(&args, "--format"),
            Some(Quality::Height(1080).format_selector().as_str())
        );
        assert_eq!(
            value_of(&args, "--paths"),
            Some("home:/home/user/Downloads")
        );
        assert_eq!(
            value_of(&args, "--output"),
            Some("%(title).150B [%(height)sp].%(ext)s")
        );
        assert_eq!(value_of(&args, "--merge-output-format"), Some("mp4"));
        assert_eq!(value_of(&args, "--remux-video"), Some("mp4"));
        assert_eq!(value_of(&args, "--ffmpeg-location"), Some("/opt/ffmpeg"));
        assert_eq!(
            value_of(&args, "--progress-template"),
            Some(PROGRESS_TEMPLATE)
        );
        assert!(has(&args, "--no-playlist"));
        assert!(has(&args, "--newline"));
        assert!(!has(&args, "--extract-audio"));
        assert_eq!(&args[args.len() - 2..], ["--", URL]);
    }

    #[test]
    fn m4a_keeps_the_original_stream() {
        let args = download_args(&request(Quality::AudioM4a), None).unwrap();
        assert_eq!(
            value_of(&args, "--format"),
            Some("bestaudio[ext=m4a]/bestaudio")
        );
        assert_eq!(value_of(&args, "--output"), Some("%(title).150B.%(ext)s"));
        assert!(!has(&args, "--extract-audio"));
        assert!(!has(&args, "--remux-video"));
        assert!(!has(&args, "--ffmpeg-location"));
    }

    #[test]
    fn mp3_is_encoded_at_320_kbps() {
        let args = download_args(&request(Quality::AudioMp3), None).unwrap();
        assert_eq!(value_of(&args, "--format"), Some("bestaudio/best"));
        assert!(has(&args, "--extract-audio"));
        assert_eq!(value_of(&args, "--audio-format"), Some("mp3"));
        assert_eq!(value_of(&args, "--audio-quality"), Some("320K"));
        assert!(!has(&args, "--remux-video"));
    }

    #[test]
    fn a_percent_sign_in_the_folder_never_reaches_the_template() {
        let mut req = request(Quality::Best);
        req.out_dir = "/data/100% done".to_string();
        let args = download_args(&req, None).unwrap();
        assert_eq!(value_of(&args, "--paths"), Some("home:/data/100% done"));
        assert_eq!(
            value_of(&args, "--output"),
            Some("%(title).150B [%(height)sp].%(ext)s")
        );
    }
}
