//! Tauri commands — bridge between the webview and ui-core.

use tauri::State;
use tokio::sync::Mutex;

use vtcode_workbench_ui_core::application::reducer::{reduce, UiState};
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Shared application state, protected by a Mutex for thread-safe access.
pub struct AppState {
    pub inner: Mutex<UiState>,
}

/// Get a snapshot of the current UI state.
#[tauri::command]
pub async fn get_snapshot(state: State<'_, AppState>) -> Result<UiSnapshot, String> {
    let s = state.inner.lock().await;
    Ok(s.to_snapshot())
}

/// Dispatch a UI action and return effects as JSON.
#[tauri::command]
pub async fn dispatch_action(
    state: State<'_, AppState>,
    action: UiAction,
) -> Result<Vec<serde_json::Value>, String> {
    let mut s = state.inner.lock().await;
    let effects = reduce(&mut *s, action);
    Ok(effects
        .iter()
        .filter_map(|e| serde_json::to_value(e).ok())
        .collect())
}

/// Dispatch a UI action synchronously (fire-and-forget).
#[tauri::command]
pub async fn dispatch_action_sync(
    state: State<'_, AppState>,
    action: UiAction,
) -> Result<(), String> {
    let mut s = state.inner.lock().await;
    let _effects = reduce(&mut *s, action);
    Ok(())
}
