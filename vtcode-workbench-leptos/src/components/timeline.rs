//! Timeline component — renders the conversation history.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::{TimelineItemType, TimelineItemView, UiSnapshot};

/// Render a single timeline item.
#[component]
pub fn TimelineItem(item: TimelineItemView) -> impl IntoView {
    let bg_class: &str = match &item.item_type {
        TimelineItemType::UserMessage => "user-msg",
        TimelineItemType::AssistantMessage { streaming } => {
            if *streaming { "assistant-msg streaming" } else { "assistant-msg" }
        }
        TimelineItemType::ToolCall { .. } => "tool-msg",
        TimelineItemType::SystemMessage => "system-msg",
    };
    let label: String = match &item.item_type {
        TimelineItemType::UserMessage => "You".to_string(),
        TimelineItemType::AssistantMessage { streaming } => {
            if *streaming { "Assistant ●".to_string() } else { "Assistant".to_string() }
        }
        TimelineItemType::ToolCall { tool_name, status } => {
            format!("🔧 {tool_name} ({status})")
        }
        TimelineItemType::SystemMessage => "System".to_string(),
    };

    view! {
        <div class=format!("timeline-item {bg_class}")>
            <div class="timeline-label">{label}</div>
            <div class="timeline-content">{item.content.clone()}</div>
            <div class="timeline-time">{item.timestamp.clone()}</div>
        </div>
    }
}

/// Render the full timeline from the snapshot.
#[component]
pub fn Timeline(snapshot: RwSignal<UiSnapshot>) -> impl IntoView {
    view! {
        <div class="timeline">
            <For each=move || snapshot.get().timeline key=|item| item.id.clone() let(item)>
                <TimelineItem item=item />
            </For>
        </div>
    }
}
