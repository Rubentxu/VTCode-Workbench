//! Sidebar component — shows running tools and file changes.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;
use crate::components::diff_viewer::DiffViewer;
use crate::components::tool_call::ToolRunDetail;

/// Sidebar panel showing running tools and file diffs.
#[component]
pub fn Sidebar(snapshot: RwSignal<UiSnapshot>) -> impl IntoView {
    let running_tools = move || snapshot.get().running_tools.clone();
    let diff_count = move || snapshot.get().diffs.len();

    view! {
        <div class="sidebar">
            <div class="sidebar-section">
                <div class="sidebar-section-header">
                    <span>"⚙️ Running Tools"</span>
                    <span class="sidebar-count">
                        {move || { let n = running_tools().len(); if n > 0 { format!("{n}") } else { "—".to_string() } }}
                    </span>
                </div>
                <div class="sidebar-section-content">
                    <For each=running_tools key=|t| t.id.clone() let(tool)>
                        <ToolRunDetail tool=tool />
                    </For>
                    <Show when=move || snapshot.get().running_tools.is_empty()>
                        <div class="sidebar-empty">"No running tools"</div>
                    </Show>
                </div>
            </div>

            <div class="sidebar-section">
                <div class="sidebar-section-header">
                    <span>"📝 Changes"</span>
                    <span class="sidebar-count">
                        {move || { let n = diff_count(); if n > 0 { format!("{n}") } else { "—".to_string() } }}
                    </span>
                </div>
                <div class="sidebar-section-content">
                    <DiffViewer snapshot=snapshot />
                </div>
            </div>
        </div>
    }
}
