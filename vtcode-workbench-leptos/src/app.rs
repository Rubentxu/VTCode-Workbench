//! Main Leptos application component.
//!
//! Spike: renders a HelloWorld and a UiSnapshot JSON viewer.

use leptos::prelude::*;
use vtcode_workbench_ui_core::UiSnapshot;

/// Root application component.
#[component]
pub fn App() -> impl IntoView {
    // Create a default UiSnapshot to verify serde works in WASM
    let snapshot_json = move || {
        let snapshot = UiSnapshot::from(UiSnapshot::default());
        serde_json::to_string_pretty(&snapshot).unwrap_or_else(|e| format!("Error: {e}"))
    };

    view! {
        <header style="padding: 1rem; background: #1a1a2e; color: #e0e0e0;">
            <h1>"VTCode Workbench"</h1>
            <p>"Leptos 0.8 CSR spike — renderer-agnostic UI core"</p>
        </header>
        <main style="padding: 1rem; font-family: monospace;">
            <h2>"UiSnapshot (default)"</h2>
            <pre style="background: #0d1117; color: #c9d1d9; padding: 1rem; border-radius: 8px; overflow: auto;">
                {snapshot_json}
            </pre>
        </main>
    }
}
