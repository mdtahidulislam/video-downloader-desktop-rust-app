#[cfg(debug_assertions)]
mod e2e;
mod engine;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use vd_core::{DownloadRequest, ENGINE_EVENT, EngineEvent, EnvironmentReport, VideoInfo};

use engine::{Engine, PlatformEngine};

// Every command that touches the engine is `async`, so it runs off the main thread and the
// window stays responsive while yt-dlp works.

/// The folder downloads go to until the user picks another one.
#[tauri::command]
fn default_download_dir(app: AppHandle) -> Result<String, String> {
    app.path()
        .download_dir()
        .map(|dir| dir.to_string_lossy().into_owned())
        .map_err(|e| e.to_string())
}

/// Opens the native folder picker. Returns `None` when the user cancels.
#[tauri::command]
async fn pick_folder(app: AppHandle, start_dir: Option<String>) -> Option<String> {
    let mut dialog = app.dialog().file();
    if let Some(dir) = start_dir.filter(|dir| !dir.is_empty()) {
        dialog = dialog.set_directory(dir);
    }
    dialog
        .blocking_pick_folder()
        .map(|folder| folder.to_string())
}

/// Reports which engine tools are available, for the startup warnings.
#[tauri::command]
async fn check_environment(app: AppHandle) -> EnvironmentReport {
    let report = PlatformEngine::new(app).environment();
    // In `cargo tauri dev` this line also shows that the UI reached the backend.
    #[cfg(debug_assertions)]
    eprintln!("engine check: {report:?}");
    report
}

/// "Check quality": reads the title and available qualities without downloading.
#[tauri::command]
async fn fetch_info(app: AppHandle, url: String) -> Result<VideoInfo, String> {
    PlatformEngine::new(app)
        .fetch_info(&url)
        .await
        .map_err(|e| e.to_string())
}

/// Downloads one file. Resolves when the download has finished or failed; progress and
/// log lines arrive meanwhile as [`ENGINE_EVENT`] events.
#[tauri::command]
async fn start_download(app: AppHandle, request: DownloadRequest) -> Result<(), String> {
    let events = app.clone();
    PlatformEngine::new(app)
        .download(&request, move |event| emit(&events, event))
        .await
        .map_err(|e| e.to_string())
}

/// Replaces yt-dlp with its newest release. Its output arrives as log events.
#[tauri::command]
async fn update_engine(app: AppHandle) -> Result<(), String> {
    let events = app.clone();
    PlatformEngine::new(app)
        .update(move |event| emit(&events, event))
        .await
        .map_err(|e| e.to_string())
}

fn emit(app: &AppHandle, event: EngineEvent) {
    // A failed emit only means the window is gone; there is nobody left to tell.
    let _ = app.emit(ENGINE_EVENT, event);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            default_download_dir,
            pick_folder,
            check_environment,
            fetch_info,
            start_download,
            update_engine,
        ]);
    #[cfg(debug_assertions)]
    let builder = e2e::install(builder);
    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
