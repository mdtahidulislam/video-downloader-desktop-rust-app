//! The only bridge between the UI and the Rust backend.

use leptos::task::spawn_local;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    // Both exist because `app.withGlobalTauri` is true in tauri.conf.json.
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen, catch)]
    async fn listen_js(
        event: &str,
        handler: &Closure<dyn FnMut(JsValue)>,
    ) -> Result<JsValue, JsValue>;
}

/// Calls a `#[tauri::command]` and decodes its result. Argument structs must use
/// camelCase field names, which is what Tauri expects from the frontend.
pub async fn call<A, R>(command: &str, args: &A) -> Result<R, String>
where
    A: Serialize,
    R: DeserializeOwned,
{
    let args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let value = invoke(command, args).await.map_err(error_text)?;
    serde_wasm_bindgen::from_value(value).map_err(|e| e.to_string())
}

/// What Tauri hands to an event listener; only the payload matters here.
#[derive(Deserialize)]
struct Event<T> {
    payload: T,
}

/// Subscribes to a backend event for as long as the app runs.
pub fn listen<T>(event: &'static str, mut handler: impl FnMut(T) + 'static)
where
    T: DeserializeOwned + 'static,
{
    let closure = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
        if let Ok(event) = serde_wasm_bindgen::from_value::<Event<T>>(event) {
            handler(event.payload);
        }
    });
    spawn_local(async move {
        if listen_js(event, &closure).await.is_ok() {
            // JavaScript now holds the callback and nothing ever unsubscribes, so the
            // closure has to live forever.
            closure.forget();
        }
    });
}

fn error_text(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
