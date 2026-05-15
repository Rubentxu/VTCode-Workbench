//! Main Leptos application component.
//!
//! Semantic layout:
//! ```text
//! ┌──────────────────────────────────────────────────┐
//! │ Header (session info + panel toggles)            │
//! ├────────────┬──────────────────┬──────────────────┤
//! │ Sidebar    │ Timeline         │ Inspector        │
//! │ (tools +   │ (conversation)   │ (tool details)   │
//! │  diffs)    │                  │                  │
//! │            ├──────────────────┤                  │
//! │            │ Composer         │                  │
//! ├────────────┴──────────────────┴──────────────────┤
//! │ Status Bar                                       │
//! └──────────────────────────────────────────────────┘
//! ```

use leptos::prelude::*;
use leptos::ev;

use crate::components::approval::ApprovalQueue;
use crate::components::collab_avatars::CollabAvatars;
use crate::components::collab_panel::CollabPanel;
use crate::components::command_palette::CommandPalette;
use crate::components::composer::Composer;
use crate::components::file_picker::FilePicker;
use crate::components::header::Header;
use crate::components::mcp_panel::McpPanel;
use crate::components::settings_panel::SettingsPanel;
use crate::components::sidebar::Sidebar;
use crate::components::status_bar::StatusBar;
use crate::components::timeline::Timeline;
use crate::runtime::LeptosAdapter;

/// Try to connect to the WebSocket server.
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
    let adapter = StoredValue::new(LeptosAdapter::new());
    let snapshot = adapter.with_value(|a| a.snapshot_signal());

    // Track sidebar/inspector visibility in local signals
    let (sidebar_open, set_sidebar) = signal(true);
    let (inspector_open, set_inspector) = signal(false);

    let ws = StoredValue::new(try_connect_ws(adapter));

    let on_action = Callback::new(move |action| {
        adapter.update_value(|a| {
            let effects = a.dispatch(action);
            for effect in &effects {
                tracing::debug!(?effect, "Effect produced");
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
            (true, "b") => {
                ev.prevent_default();
                set_sidebar.update(|v| *v = !*v);
            }
            (true, "i") => {
                ev.prevent_default();
                set_inspector.update(|v| *v = !*v);
            }
            (true, ",") => {
                ev.prevent_default();
                on_action.run(vtcode_workbench_ui_core::UiAction::ToggleSettings);
            }
            (true, "m") => {
                ev.prevent_default();
                on_action.run(vtcode_workbench_ui_core::UiAction::ToggleMcpPanel);
            }
            (true, "c") => {
                ev.prevent_default();
                on_action.run(vtcode_workbench_ui_core::UiAction::ActivateCollab);
            }
            _ => {}
        }
    };

    // Window resize handler
    #[cfg(feature = "csr")]
    let _resize = {
        let on_action = on_action;
        window_event_listener(ev::resize, move |_| {
            let w = window().inner_width().unwrap_or_default();
            let h = window().inner_height().unwrap_or_default();
            let width = w.as_f64().unwrap_or(1024.0) as u32;
            let height = h.as_f64().unwrap_or(768.0) as u32;
            on_action.run(vtcode_workbench_ui_core::UiAction::Resize { width, height });
        })
    };

    view! {
        <div class="app-root" on:keydown=on_keydown>
            <Header
                snapshot=snapshot
                on_toggle_sidebar=Callback::new(move |()| set_sidebar.update(|v| *v = !*v))
                on_toggle_inspector=Callback::new(move |()| set_inspector.update(|v| *v = !*v))
                on_open_settings=Callback::new(move |()| on_action.run(vtcode_workbench_ui_core::UiAction::ToggleSettings))
            />
            <CollabAvatars snapshot=snapshot on_action=on_action />
            <ApprovalQueue snapshot=snapshot on_action=on_action />
            <div class="app-body">
                <Show when=move || sidebar_open.get()>
                    <div class="app-sidebar">
                        <Sidebar snapshot=snapshot />
                    </div>
                </Show>
                <div class="app-center">
                    <main class="app-main">
                        <Timeline snapshot=snapshot />
                    </main>
                    <Composer snapshot=snapshot on_action=on_action />
                </div>
                <Show when=move || inspector_open.get()>
                    <div class="app-inspector">
                        <div class="inspector-header">"Inspector"</div>
                        <div class="inspector-content">
                            <div class="inspector-placeholder">
                                "Select a tool call or message to inspect"
                            </div>
                        </div>
                    </div>
                </Show>
            </div>
            <StatusBar snapshot=snapshot />
            <CommandPalette snapshot=snapshot on_action=on_action />
            <FilePicker snapshot=snapshot on_action=on_action />
            <SettingsPanel snapshot=snapshot on_action=on_action />
            <McpPanel snapshot=snapshot on_action=on_action />
            <CollabPanel snapshot=snapshot on_action=on_action />
        </div>
    }
}
