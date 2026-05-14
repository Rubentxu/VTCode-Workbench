//! Tool call card component — renders tool invocation with status.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::{TimelineItemType, ToolRunView};

/// A compact card showing a tool call within the timeline.
#[component]
pub fn ToolCallCard(item_type: TimelineItemType) -> impl IntoView {
    let (tool_name, status) = match &item_type {
        TimelineItemType::ToolCall { tool_name, status } => (tool_name.clone(), status.clone()),
        _ => ("unknown".to_string(), "unknown".to_string()),
    };

    let status_class = match status.as_str() {
        "pending" => "tool-pending",
        "running" => "tool-running",
        "completed" => "tool-completed",
        "failed" => "tool-failed",
        _ => "tool-unknown",
    };

    let icon = match status.as_str() {
        "pending" => "⏳",
        "running" => "⚙️",
        "completed" => "✅",
        "failed" => "❌",
        _ => "🔧",
    };

    view! {
        <div class=format!("tool-call-card {status_class}")>
            <div class="tool-call-header">
                <span class="tool-icon">{icon}</span>
                <span class="tool-name">{tool_name}</span>
                <span class=format!("tool-status {status_class}")>{status}</span>
            </div>
        </div>
    }
}

/// A detailed tool run view (for the sidebar or expanded view).
#[component]
pub fn ToolRunDetail(tool: ToolRunView) -> impl IntoView {
    let (is_expanded, set_expanded) = signal(false);

    let status_class = match tool.status.as_str() {
        "pending" => "tool-pending",
        "running" => "tool-running",
        "completed" => "tool-completed",
        "failed" => "tool-failed",
        _ => "tool-unknown",
    };

    let elapsed_text = tool
        .elapsed_ms
        .map(|ms| format!("{:.1}s", ms as f64 / 1000.0))
        .unwrap_or_default();

    view! {
        <div class=format!("tool-run-detail {status_class}")>
            <div class="tool-run-header" on:click=move |_| set_expanded.update(|v| *v = !*v)>
                <span class="tool-run-name">{tool.tool_name.clone()}</span>
                <span class="tool-run-elapsed">{elapsed_text}</span>
                <span class=format!("tool-run-status {status_class}")>{tool.status.clone()}</span>
            </div>
            {move || {
                if is_expanded.get() {
                    view! {
                        <div class="tool-run-output">
                            {tool.output.clone().unwrap_or_else(|| "No output yet".to_string())}
                        </div>
                    }.into_any()
                } else {
                    view! { <div /> }.into_any()
                }
            }}
        </div>
    }
}
