//! Debug builds only: lets an automated check drive the real window.
//!
//! Nothing outside the app can click in a native window, so when `VD_E2E_SCRIPT` names a
//! JavaScript file, that file is run inside the window after each page load. The script
//! drives the UI through the DOM and reports by emitting `e2e-log` events, which are
//! printed to stderr with an `e2e:` prefix. See `scripts/e2e-smoke.js`.
//!
//! Release builds do not contain this module.

use std::path::PathBuf;

use tauri::webview::PageLoadEvent;
use tauri::{Builder, Listener, Runtime};

const SCRIPT_VAR: &str = "VD_E2E_SCRIPT";
const LOG_EVENT: &str = "e2e-log";

/// Adds the hook when `VD_E2E_SCRIPT` is set; otherwise returns the builder untouched.
///
/// This uses the builder's `setup` slot. If the app ever needs its own `setup`, merge the
/// two, because a second `setup` call replaces the first.
pub fn install<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    let Some(script_path) = std::env::var_os(SCRIPT_VAR).map(PathBuf::from) else {
        return builder;
    };
    builder
        .setup(|app| {
            app.listen(LOG_EVENT, |event| eprintln!("e2e: {}", event.payload()));
            Ok(())
        })
        .on_page_load(move |webview, payload| {
            if !matches!(payload.event(), PageLoadEvent::Finished) {
                return;
            }
            match std::fs::read_to_string(&script_path) {
                Ok(script) => {
                    if let Err(e) = webview.eval(script) {
                        eprintln!("e2e: could not run the script: {e}");
                    }
                }
                Err(e) => eprintln!("e2e: could not read {}: {e}", script_path.display()),
            }
        })
}
