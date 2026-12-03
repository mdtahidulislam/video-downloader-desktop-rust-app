use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Serialize;
use vd_core::{
    DownloadRequest, ENGINE_EVENT, EngineEvent, EnvironmentReport, Quality, VideoInfo, clean_url,
    format_percent, format_speed,
};

use crate::{tauri, text};

/// Oldest lines are dropped beyond this, so a long session cannot grow the log forever.
const MAX_LOG_LINES: usize = 500;

#[derive(Serialize)]
struct NoArgs {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PickFolderArgs {
    start_dir: Option<String>,
}

#[derive(Serialize)]
struct UrlArgs {
    url: String,
}

#[derive(Serialize)]
struct DownloadArgs {
    request: DownloadRequest,
}

#[component]
pub fn App() -> impl IntoView {
    let url = RwSignal::new(String::new());
    let video_title = RwSignal::new(String::new());
    let qualities = RwSignal::new(Quality::default_list());
    let quality = RwSignal::new(Quality::Best);
    let out_dir = RwSignal::new(String::new());
    let percent = RwSignal::new(0.0_f64);
    let status = RwSignal::new(text::STATUS_READY.to_string());
    let log = RwSignal::new(Vec::<String>::new());
    // True while any engine job runs; the action buttons are disabled meanwhile.
    let busy = RwSignal::new(false);
    // True only while a download runs, so stray progress events cannot overwrite the
    // status after it has finished.
    let downloading = RwSignal::new(false);

    let write_log = move |line: String| {
        log.update(|lines| {
            lines.push(line);
            if lines.len() > MAX_LOG_LINES {
                let extra = lines.len() - MAX_LOG_LINES;
                lines.drain(..extra);
            }
        });
    };
    let set_status = move |message: &str| status.set(message.to_string());

    // Keep the newest log line in view.
    let log_pane = NodeRef::<html::Pre>::new();
    Effect::new(move |_| {
        log.track();
        // Wait a frame so the new line is in the DOM before measuring.
        request_animation_frame(move || {
            if let Some(pane) = log_pane.get_untracked() {
                pane.set_scroll_top(pane.scroll_height());
            }
        });
    });

    // Startup: default folder, tool check, and the engine event stream.
    spawn_local(async move {
        match tauri::call::<_, String>("default_download_dir", &NoArgs {}).await {
            Ok(dir) => out_dir.set(dir),
            Err(e) => write_log(format!("{} {e}", text::LOG_ERROR)),
        }
        if let Ok(report) =
            tauri::call::<_, EnvironmentReport>("check_environment", &NoArgs {}).await
        {
            if !report.ytdlp_found {
                write_log(text::LOG_NO_YTDLP.to_string());
            }
            if !report.ffmpeg_found {
                write_log(text::LOG_NO_FFMPEG.to_string());
            }
        }
    });

    tauri::listen::<EngineEvent>(ENGINE_EVENT, move |event| match event {
        EngineEvent::Progress {
            percent: done,
            speed,
        } => {
            if !downloading.get_untracked() {
                return;
            }
            let mut line = text::STATUS_DOWNLOADING.to_string();
            if let Some(done) = done {
                percent.set(done);
                line.push(' ');
                line.push_str(&format_percent(done));
            }
            if let Some(speed) = speed {
                line.push_str("  ");
                line.push_str(&format_speed(speed));
            }
            status.set(line);
        }
        EngineEvent::Processing => {
            if downloading.get_untracked() {
                // The last progress lines of a stream can be dropped by the backend's rate
                // limit, so fill the bar here rather than leave it short of the end.
                percent.set(100.0);
                set_status(text::STATUS_PROCESSING);
            }
        }
        EngineEvent::Log { line } => write_log(line),
    });

    let browse = move |_| {
        spawn_local(async move {
            let current = out_dir.get_untracked();
            let args = PickFolderArgs {
                start_dir: (!current.is_empty()).then_some(current),
            };
            match tauri::call::<_, Option<String>>("pick_folder", &args).await {
                Ok(Some(dir)) => out_dir.set(dir),
                Ok(None) => {}
                Err(e) => write_log(format!("{} {e}", text::LOG_ERROR)),
            }
        });
    };

    let check_quality = move |_| {
        let link = match clean_url(&url.get_untracked()) {
            Ok(link) => link.to_string(),
            Err(e) => {
                status.set(e.to_string());
                return;
            }
        };
        busy.set(true);
        set_status(text::STATUS_CHECKING);
        spawn_local(async move {
            match tauri::call::<_, VideoInfo>("fetch_info", &UrlArgs { url: link }).await {
                Ok(info) => {
                    let list = info.qualities();
                    if !list.contains(&quality.get_untracked()) {
                        quality.set(Quality::Best);
                    }
                    qualities.set(list);
                    if info.heights.is_empty() {
                        write_log(text::LOG_NO_VIDEO_HEIGHTS.to_string());
                    } else {
                        let heights: Vec<String> =
                            info.heights.iter().map(|h| format!("{h}p")).collect();
                        write_log(format!("{} {}", text::LOG_AVAILABLE, heights.join(", ")));
                    }
                    video_title.set(info.title);
                    set_status(text::STATUS_READY);
                }
                Err(e) => {
                    write_log(format!("{} {e}", text::LOG_ERROR));
                    set_status(text::STATUS_FAILED_TO_READ);
                }
            }
            busy.set(false);
        });
    };

    let download = move |_| {
        let link = match clean_url(&url.get_untracked()) {
            Ok(link) => link.to_string(),
            Err(e) => {
                status.set(e.to_string());
                return;
            }
        };
        let folder = out_dir.get_untracked().trim().to_string();
        if folder.is_empty() {
            set_status(text::STATUS_NO_FOLDER);
            return;
        }
        let request = DownloadRequest {
            url: link,
            quality: quality.get_untracked(),
            out_dir: folder,
        };
        busy.set(true);
        downloading.set(true);
        percent.set(0.0);
        set_status(text::STATUS_DOWNLOADING);
        spawn_local(async move {
            let result = tauri::call::<_, ()>("start_download", &DownloadArgs { request }).await;
            downloading.set(false);
            match result {
                Ok(()) => {
                    percent.set(100.0);
                    write_log(text::LOG_DONE.to_string());
                    set_status(text::STATUS_DONE);
                }
                Err(e) => {
                    write_log(format!("{} {e}", text::LOG_ERROR));
                    write_log(text::LOG_TIP_UPDATE.to_string());
                    set_status(text::STATUS_FAILED);
                }
            }
            busy.set(false);
        });
    };

    let update_engine = move |_| {
        busy.set(true);
        set_status(text::STATUS_UPDATING);
        spawn_local(async move {
            match tauri::call::<_, ()>("update_engine", &NoArgs {}).await {
                Ok(()) => set_status(text::STATUS_UPDATED),
                Err(e) => {
                    write_log(format!("{} {e}", text::LOG_ERROR));
                    set_status(text::STATUS_UPDATE_FAILED);
                }
            }
            busy.set(false);
        });
    };

    view! {
        <main class="mx-auto flex h-screen max-w-2xl flex-col gap-3 p-4">
            <h1 class="text-xl font-semibold">{text::APP_TITLE}</h1>

            <fieldset class="fieldset">
                <legend class="fieldset-legend">{text::URL_LABEL}</legend>
                <div class="join w-full">
                    <input
                        type="url"
                        class="input join-item grow"
                        placeholder=text::URL_PLACEHOLDER
                        prop:value=move || url.get()
                        on:input=move |ev| url.set(event_target_value(&ev))
                    />
                    <button
                        class="btn btn-neutral join-item"
                        disabled=move || busy.get()
                        on:click=check_quality
                    >
                        {text::CHECK_QUALITY}
                    </button>
                </div>
                <p class="label min-h-5 whitespace-normal">{move || video_title.get()}</p>
            </fieldset>

            <fieldset class="fieldset">
                <legend class="fieldset-legend">{text::QUALITY_LABEL}</legend>
                <select
                    class="select w-full"
                    disabled=move || busy.get()
                    on:change=move |ev| {
                        if let Some(picked) = Quality::from_label(&event_target_value(&ev)) {
                            quality.set(picked);
                        }
                    }
                >
                    <For
                        each=move || qualities.get()
                        key=|q| *q
                        children=move |q| {
                            view! {
                                <option value=q.label() prop:selected=move || quality.get() == q>
                                    {q.label()}
                                </option>
                            }
                        }
                    />
                </select>
            </fieldset>

            <fieldset class="fieldset">
                <legend class="fieldset-legend">{text::SAVE_TO_LABEL}</legend>
                <div class="join w-full">
                    <input
                        type="text"
                        class="input join-item grow"
                        prop:value=move || out_dir.get()
                        on:input=move |ev| out_dir.set(event_target_value(&ev))
                    />
                    <button class="btn join-item" on:click=browse>
                        {text::BROWSE}
                    </button>
                </div>
            </fieldset>

            <div class="flex flex-wrap gap-2">
                <button class="btn btn-primary" disabled=move || busy.get() on:click=download>
                    {text::DOWNLOAD}
                </button>
                <button class="btn" disabled=move || busy.get() on:click=update_engine>
                    {text::UPDATE_ENGINE}
                </button>
            </div>

            <progress
                class="progress progress-primary w-full"
                max="100"
                value=move || percent.get().to_string()
            ></progress>
            <p class="text-sm">{move || status.get()}</p>

            <pre
                node_ref=log_pane
                class="bg-neutral text-neutral-content rounded-box min-h-32 grow overflow-auto p-3 text-xs whitespace-pre-wrap"
            >
                {move || log.get().join("\n")}
            </pre>
        </main>
    }
}
