//! # vtcode-workbench-desktop
//!
//! Tauri desktop host for VTCode Workbench.
//!
//! Embeds the Leptos WASM UI in a native webview and runs the VTCode agent
//! runtime in-process via Tauri commands.

use tauri::{Emitter, Manager};

mod commands;

/// Run the Tauri desktop application.
pub fn run() -> anyhow::Result<()> {
    tauri::Builder::default()
        .manage(commands::AppState {
            inner: tokio::sync::Mutex::new(
                vtcode_workbench_ui_core::application::reducer::UiState::default(),
            ),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::dispatch_action,
            commands::dispatch_action_sync,
        ])
        .setup(|app| {
            // Window resize → emit event to frontend
            let window = app.get_webview_window("main").expect("main window");
            let handle = app.handle().clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::Resized(physical_size) = event {
                    let _ = handle.emit(
                        "window-resized",
                        serde_json::json!({
                            "width": physical_size.width,
                            "height": physical_size.height,
                        }),
                    );
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .map_err(|e| anyhow::anyhow!("Tauri error: {}", e))
}
