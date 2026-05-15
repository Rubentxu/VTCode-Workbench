//! Header component — displays session info and panel toggles.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Header showing provider, model, workspace, editing mode, and panel toggles.
#[component]
pub fn Header(
    snapshot: RwSignal<UiSnapshot>,
    #[prop(into)] on_toggle_sidebar: Callback<(), ()>,
    #[prop(into)] on_toggle_inspector: Callback<(), ()>,
    #[prop(into)] on_open_settings: Callback<(), ()>,
) -> impl IntoView {
    view! {
        <header class="app-header">
            <div class="header-left">
                <h1 class="app-title">"VTCode Workbench"</h1>
                <button
                    class="panel-toggle"
                    title="Toggle Sidebar (Ctrl+B)"
                    on:click=move |_| on_toggle_sidebar.run(())
                >
                    "☰"
                </button>
            </div>
            <div class="header-center">
                <span class="session-info">
                    {move || {
                        let snap = snapshot.get();
                        let session = &snap.session;
                        format!("{} / {} — {}", session.provider, session.model, session.workspace_name)
                    }}
                </span>
            </div>
            <div class="header-right">
                <span class="editing-mode">
                    {move || snapshot.get().session.editing_mode.clone()}
                </span>
                {move || if snapshot.get().session.is_running {
                    view! { <span class="status-badge running">"● Running"</span> }.into_any()
                } else {
                    view! { <span class="status-badge idle">"○ Idle"</span> }.into_any()
                }}
                <button
                    class="panel-toggle"
                    title="Toggle Inspector (Ctrl+I)"
                    on:click=move |_| on_toggle_inspector.run(())
                >
                    "🔍"
                </button>
                <button
                    class="panel-toggle"
                    title="Settings"
                    on:click=move |_| on_open_settings.run(())
                >
                    "⚙️"
                </button>
            </div>
        </header>
    }
}
