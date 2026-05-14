//! WebSocket-based RuntimeBridge for the browser.
//!
//! Connects to the VTCode web server via WebSocket and:
//! - Receives `IncomingMessage` → translates → calls `apply_event`
//! - Sends `OutgoingMessage` when effects are produced
//!
//! Only available in CSR mode (browser).

use leptos::prelude::*;
use vtcode_workbench_ui_core::infrastructure::protocol::{translate_incoming, OutgoingMessage};
use crate::runtime::LeptosAdapter;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

/// Connect to the WebSocket server and wire incoming messages to the adapter.
///
/// Returns the WebSocket instance for sending outgoing messages.
/// The connection lives for the lifetime of the page.
pub fn connect_ws(
    adapter: StoredValue<LeptosAdapter>,
    url: &str,
) -> Option<web_sys::WebSocket> {
    let ws = web_sys::WebSocket::new(url).ok()?;
    let url_owned = url.to_string();

    // On open
    let onopen = Closure::<dyn Fn()>::new(move || {
        tracing::info!("WebSocket connected to {url_owned}");
    });
    ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
    onopen.forget();

    // On message: IncomingMessage → translate → apply_event
    let onmessage = Closure::<dyn Fn(web_sys::MessageEvent)>::new(move |ev: web_sys::MessageEvent| {
        let data = ev.data();
        let text = data.as_string().unwrap_or_default();

        match serde_json::from_str::<
            vtcode_workbench_ui_core::infrastructure::protocol::IncomingMessage,
        >(&text)
        {
            Ok(incoming) => {
                if let Some(runtime_event) = translate_incoming(incoming) {
                    adapter.update_value(|a| a.apply_event(runtime_event));
                }
            }
            Err(e) => {
                tracing::warn!("Failed to parse WS message: {e}");
            }
        }
    });
    ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();

    // On error
    let onerror = Closure::<dyn Fn(web_sys::ErrorEvent)>::new(move |ev: web_sys::ErrorEvent| {
        tracing::error!("WebSocket error: {}", ev.message());
    });
    ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    onerror.forget();

    Some(ws)
}

/// Send an `OutgoingMessage` through the WebSocket.
pub fn send_ws_message(ws: &web_sys::WebSocket, msg: &OutgoingMessage) {
    match serde_json::to_string(msg) {
        Ok(json) => {
            if let Err(e) = ws.send_with_str(&json) {
                tracing::error!("WS send error: {e:?}");
            }
        }
        Err(e) => {
            tracing::error!("Failed to serialize outgoing message: {e}");
        }
    }
}
