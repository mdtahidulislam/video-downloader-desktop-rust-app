//! Runs yt-dlp as a child process and turns its output into results and events.

use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use vd_core::{EngineEvent, VideoInfo, parse_progress_line};

use super::EngineError;

/// yt-dlp can print dozens of progress lines per second; the UI does not need more than
/// this many updates.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// Reads a link's metadata. `args` come from `vd_core::info_args`.
pub async fn fetch_info(program: &Path, args: &[String]) -> Result<VideoInfo, EngineError> {
    let mut json = String::new();
    run(program, args, |line| json.push_str(line)).await?;
    Ok(VideoInfo::from_json(&json)?)
}

/// Runs a download. `args` come from `vd_core::download_args`.
pub async fn download(
    program: &Path,
    args: &[String],
    mut on_event: impl FnMut(EngineEvent) + Send,
) -> Result<(), EngineError> {
    let mut last_progress: Option<Instant> = None;
    run(program, args, |line| {
        let Some(progress) = parse_progress_line(line) else {
            on_event(EngineEvent::Log {
                line: line.to_string(),
            });
            return;
        };
        let event = EngineEvent::from(progress);
        if matches!(event, EngineEvent::Progress { .. }) {
            let now = Instant::now();
            if last_progress.is_some_and(|last| now.duration_since(last) < PROGRESS_INTERVAL) {
                return;
            }
            last_progress = Some(now);
        }
        on_event(event);
    })
    .await
}

/// Runs yt-dlp and reports every output line as a log event (used for the engine update).
pub async fn run_logged(
    program: &Path,
    args: &[String],
    mut on_event: impl FnMut(EngineEvent) + Send,
) -> Result<(), EngineError> {
    run(program, args, |line| {
        on_event(EngineEvent::Log {
            line: line.to_string(),
        })
    })
    .await
}

/// Runs the program to completion, handing each non-empty stdout line to `on_stdout`.
/// On a non-zero exit the error carries what the program printed to stderr.
async fn run(
    program: &Path,
    args: &[String],
    on_stdout: impl FnMut(&str) + Send,
) -> Result<(), EngineError> {
    let spawn_error = |source| EngineError::Spawn {
        program: program.display().to_string(),
        source,
    };

    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // If the app quits mid-download, do not leave yt-dlp running.
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW: without it a console window flashes up for every yt-dlp run.
        command.creation_flags(0x0800_0000);
    }

    let mut child = command.spawn().map_err(spawn_error)?;
    // Both pipes were requested just above, so they are always present.
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");

    // Both pipes must be drained at the same time, or a full stderr pipe would stall yt-dlp.
    let mut errors = Vec::new();
    tokio::join!(
        for_each_line(stdout, on_stdout),
        for_each_line(stderr, |line| errors.push(line.to_string())),
    );

    let status = child.wait().await.map_err(spawn_error)?;
    if status.success() {
        Ok(())
    } else {
        Err(EngineError::Failed(failure_text(&errors, status)))
    }
}

/// Calls `on_line` for each non-empty line, without its line ending. Bytes that are not
/// valid UTF-8 are replaced rather than ending the read, so odd titles cannot break a run.
async fn for_each_line(reader: impl AsyncRead + Unpin, mut on_line: impl FnMut(&str)) {
    let mut reader = BufReader::new(reader);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let line = String::from_utf8_lossy(&buffer);
                let line = line.trim_end_matches(['\r', '\n']);
                if !line.trim().is_empty() {
                    on_line(line);
                }
            }
        }
    }
}

/// The message to show for a failed run: yt-dlp's own `ERROR:` lines when it printed any,
/// otherwise everything it wrote to stderr, otherwise the exit status.
fn failure_text(stderr_lines: &[String], status: ExitStatus) -> String {
    let errors: Vec<&str> = stderr_lines
        .iter()
        .filter_map(|line| line.trim().strip_prefix("ERROR:"))
        .map(str::trim)
        .collect();
    if !errors.is_empty() {
        errors.join("\n")
    } else if !stderr_lines.is_empty() {
        stderr_lines.join("\n")
    } else {
        format!("The download engine stopped unexpectedly ({status}).")
    }
}

// The tests use `/bin/sh -c <script>` as a stand-in for yt-dlp, so they need a Unix shell.
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn sh(script: &str) -> (&'static Path, Vec<String>) {
        (
            Path::new("/bin/sh"),
            vec!["-c".to_string(), script.to_string()],
        )
    }

    #[tokio::test]
    async fn download_turns_output_into_events() {
        let (program, args) = sh(concat!(
            "echo 'VDP|downloading|50|200|NA|10'\n",
            "echo\n",
            "echo '[Merger] Merging formats'\n",
            "echo 'VDP|finished|200|200|NA|NA'\n",
        ));
        let mut events = Vec::new();
        download(program, &args, |event| events.push(event))
            .await
            .unwrap();
        assert_eq!(
            events,
            [
                EngineEvent::Progress {
                    percent: Some(25.0),
                    speed: Some(10.0)
                },
                EngineEvent::Log {
                    line: "[Merger] Merging formats".to_string()
                },
                EngineEvent::Processing,
            ]
        );
    }

    #[tokio::test]
    async fn a_failed_run_reports_the_engine_error_lines() {
        let (program, args) = sh(concat!(
            "echo 'WARNING: something minor' >&2\n",
            "echo 'ERROR: [generic] Unsupported URL: https://example.com' >&2\n",
            "exit 1\n",
        ));
        let error = download(program, &args, |_| {}).await.unwrap_err();
        assert_eq!(
            error.to_string(),
            "[generic] Unsupported URL: https://example.com"
        );
    }

    #[tokio::test]
    async fn a_failed_run_without_error_lines_reports_all_of_stderr() {
        let (program, args) = sh("echo 'something broke' >&2; exit 3");
        let error = run_logged(program, &args, |_| {}).await.unwrap_err();
        assert_eq!(error.to_string(), "something broke");
    }

    #[tokio::test]
    async fn a_silent_failure_reports_the_exit_status() {
        let (program, args) = sh("exit 7");
        let error = run_logged(program, &args, |_| {}).await.unwrap_err();
        assert!(error.to_string().contains("exit status: 7"), "{error}");
    }

    #[tokio::test]
    async fn a_missing_program_is_a_spawn_error() {
        let error = run_logged(Path::new("/nonexistent/yt-dlp"), &[], |_| {})
            .await
            .unwrap_err();
        assert!(matches!(error, EngineError::Spawn { .. }), "{error}");
    }

    #[tokio::test]
    async fn fetch_info_parses_the_printed_json() {
        let (program, args) = sh(
            r#"echo '{"title": "Clip", "formats": [{"vcodec": "avc1", "height": 720}, {"vcodec": "none", "height": null}]}'"#,
        );
        let info = fetch_info(program, &args).await.unwrap();
        assert_eq!(info.title, "Clip");
        assert_eq!(info.heights, [720]);
    }

    #[tokio::test]
    async fn output_that_is_not_utf8_does_not_stop_the_run() {
        let (program, args) = sh(r"printf 'bad \377 byte\n'; echo after");
        let mut lines = Vec::new();
        run_logged(program, &args, |event| lines.push(event))
            .await
            .unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[1],
            EngineEvent::Log {
                line: "after".to_string()
            }
        );
    }
}

/// Smoke tests against a real yt-dlp binary and the real network. They are ignored by
/// default; run them one at a time so the site is not hit in parallel:
///
/// ```text
/// VD_YTDLP=/path/to/yt-dlp cargo test -p video-downloader -- --ignored --nocapture --test-threads=1
/// ```
///
/// `VD_TEST_URL` picks another link and `VD_FFMPEG_DIR` an ffmpeg folder (otherwise yt-dlp
/// looks for ffmpeg on `PATH` itself).
#[cfg(test)]
mod real_engine {
    use std::path::PathBuf;

    use vd_core::{DownloadRequest, Quality, download_args, info_args};

    use super::*;

    /// A 19-second public clip, small enough to download in every format.
    const DEFAULT_URL: &str = "https://www.youtube.com/watch?v=jNQXAC9IVRw";
    const WHY_IGNORED: &str = "needs the network and VD_YTDLP=<path to a real yt-dlp>";

    fn ytdlp() -> PathBuf {
        PathBuf::from(std::env::var_os("VD_YTDLP").expect(WHY_IGNORED))
    }

    fn url() -> String {
        std::env::var("VD_TEST_URL").unwrap_or_else(|_| DEFAULT_URL.to_string())
    }

    /// Downloads the test link into an empty folder and returns the file names left there.
    async fn download_as(quality: Quality) -> Vec<String> {
        let dir = std::env::temp_dir().join(format!(
            "vd-real-{}-{}",
            std::process::id(),
            quality.label().replace(|c: char| !c.is_alphanumeric(), "")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let request = DownloadRequest {
            url: url(),
            quality,
            out_dir: dir.to_string_lossy().into_owned(),
        };
        let ffmpeg_dir = std::env::var("VD_FFMPEG_DIR").ok();
        let args = download_args(&request, ffmpeg_dir.as_deref()).unwrap();

        let mut events = Vec::new();
        download(&ytdlp(), &args, |event| events.push(event))
            .await
            .unwrap();

        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let size = entry.metadata().unwrap().len();
                let name = entry.file_name().to_string_lossy().into_owned();
                println!("{}: {name} ({size} bytes)", quality.label());
                assert!(size > 0, "{name} is empty");
                name
            })
            .collect();
        files.sort();

        let saw_percent = events.iter().any(|event| {
            matches!(
                event,
                EngineEvent::Progress {
                    percent: Some(_),
                    ..
                }
            )
        });
        assert!(saw_percent, "no progress with a percentage: {events:?}");
        assert!(
            events.contains(&EngineEvent::Processing),
            "no 'finished' progress line: {events:?}"
        );

        std::fs::remove_dir_all(&dir).unwrap();
        files
    }

    /// Exactly one file is left (no stray `.part`, `.webm` or separate audio file), and it
    /// has the expected ending.
    fn assert_single_file(files: &[String], ending: &str) {
        assert_eq!(files.len(), 1, "expected one finished file: {files:?}");
        assert!(
            files[0].ends_with(ending),
            "{files:?} should end with {ending}"
        );
    }

    #[tokio::test]
    #[ignore = "needs the network and VD_YTDLP=<path to a real yt-dlp>"]
    async fn reads_real_metadata() {
        let info = fetch_info(&ytdlp(), &info_args(&url()).unwrap())
            .await
            .unwrap();
        println!("{info:?}");
        assert!(!info.title.is_empty());
        assert!(!info.heights.is_empty());
    }

    #[tokio::test]
    #[ignore = "needs the network and VD_YTDLP=<path to a real yt-dlp>"]
    async fn downloads_best_video_as_mp4() {
        assert_single_file(&download_as(Quality::Best).await, "p].mp4");
    }

    #[tokio::test]
    #[ignore = "needs the network and VD_YTDLP=<path to a real yt-dlp>"]
    async fn downloads_a_capped_height_as_mp4() {
        assert_single_file(&download_as(Quality::Height(144)).await, " [144p].mp4");
    }

    #[tokio::test]
    #[ignore = "needs the network and VD_YTDLP=<path to a real yt-dlp>"]
    async fn downloads_audio_as_m4a() {
        assert_single_file(&download_as(Quality::AudioM4a).await, ".m4a");
    }

    #[tokio::test]
    #[ignore = "needs the network and VD_YTDLP=<path to a real yt-dlp>"]
    async fn downloads_audio_as_mp3() {
        assert_single_file(&download_as(Quality::AudioMp3).await, ".mp3");
    }

    #[tokio::test]
    #[ignore = "needs the network and VD_YTDLP=<path to a real yt-dlp>"]
    async fn a_bad_link_fails_with_the_engine_message() {
        let args = info_args("https://www.youtube.com/watch?v=00000000000").unwrap();
        let error = fetch_info(&ytdlp(), &args).await.unwrap_err();
        println!("{error}");
        assert!(matches!(error, EngineError::Failed(_)), "{error:?}");
        assert!(!error.to_string().starts_with("ERROR:"));
    }
}
