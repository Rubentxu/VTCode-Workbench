//! Header component — displays session info.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Header showing provider, model, workspace, and editing mode.
#[component]
pub fn Header(snapshot: RwSignal<UiSnapshot>) -> impl IntoView {
    view! {
        <header class="app-header">
            <div class="header-left">
                <h1 class="app-title">"VTCode Workbench"</h1>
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
            </div>
        </header>
    }
}
