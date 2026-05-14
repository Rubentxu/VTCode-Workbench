//! Main Leptos application component.
//!
//! Wires together:
//! - `LeptosAdapter` (state management)
//! - `<Header />` (session info)
//! - `<Timeline />` (conversation)
//! - `<Composer />` (input)
//! - `<ApprovalQueue />` (pending approvals)
//! - `<CommandPalette />` (slash commands)
//! - `<FilePicker />` (file mentions)
//! - `<DiffViewer />` (file changes)
//! - `<StatusBar />` (status)
//! - Optional WebSocket connection to VTCode web server

use leptos::prelude::*;

use crate::components::approval::ApprovalQueue;
use crate::components::command_palette::CommandPalette;
use crate::components::composer::Composer;
use crate::components::diff_viewer::DiffViewer;
use crate::components::file_picker::FilePicker;
use crate::components::header::Header;
use crate::components::status_bar::StatusBar;
use crate::components::timeline::Timeline;
use crate::runtime::LeptosAdapter;

/// Try to connect to the WebSocket server.
/// Returns None if connection fails (local-only mode).
#[cfg(feature = "csr")]
fn try_connect_ws(adapter: StoredValue<LeptosAdapter>) -> Option<web_sys::WebSocket> {
    let ws_url = format!(
        "ws://{}/ws",
        window().location().host().unwrap_or_else(|_| "127.0.0.1:3000".to_string())
    );
    crate::ws_client::connect_ws(adapter, &ws_url)
}

#[cfg(not(feature = "csr"))]
fn try_connect_ws(_adapter: StoredValue<LeptosAdapter>) -> Option<()> {
    None
}

/// Root application component.
#[component]
pub fn App() -> impl IntoView {
    // Create the adapter that holds the state machine + signal
    let adapter = StoredValue::new(LeptosAdapter::new());
    let snapshot = adapter.with_value(|a| a.snapshot_signal());

    // Try to connect to WebSocket server
    let ws = StoredValue::new(try_connect_ws(adapter));

    // Wire actions: dispatch through adapter, optionally forward to WS
    let on_action = Callback::new(move |action| {
        adapter.update_value(|a| {
            let effects = a.dispatch(action);
            for effect in &effects {
                tracing::debug!(?effect, "Effect produced");

                // Forward to WebSocket if connected
                #[cfg(feature = "csr")]
                {
                    use vtcode_workbench_ui_core::infrastructure::protocol::translate_outgoing;
                    if let Some(outgoing) = translate_outgoing(effect.clone()) {
                        ws.with_value(|ws_opt| {
                            if let Some(ws) = ws_opt {
                                crate::ws_client::send_ws_message(ws, &outgoing);
                            }
                        });
                    }
                }
            }
        });
    });

    // Global keyboard shortcuts
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        let ctrl = ev.ctrl_key() || ev.meta_key();
        match (ctrl, ev.key().as_str()) {
            (true, "k") => {
                ev.prevent_default();
                on_action.run(vtcode_workbench_ui_core::UiAction::OpenCommandPalette);
            }
            _ => {}
        }
    };

    // Show diffs only when there are changes
    let has_diffs = move || !snapshot.get().diffs.is_empty();

    view! {
        <div class="app-root" on:keydown=on_keydown>
            <Header snapshot=snapshot />
            <ApprovalQueue snapshot=snapshot on_action=on_action />
            <main class="app-main">
                <Timeline snapshot=snapshot />
                <Show when=has_diffs>
                    <div class="diff-section">
                        <DiffViewer snapshot=snapshot />
                    </div>
                </Show>
            </main>
            <Composer snapshot=snapshot on_action=on_action />
            <StatusBar snapshot=snapshot />
            <CommandPalette snapshot=snapshot on_action=on_action />
            <FilePicker snapshot=snapshot on_action=on_action />
        </div>
    }
}
