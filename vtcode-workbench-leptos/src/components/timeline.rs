//! Timeline component — renders the conversation history.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::{TimelineItemType, TimelineItemView, UiSnapshot};
use crate::components::tool_call::ToolCallCard;

/// Render a single timeline item.
#[component]
pub fn TimelineItemRow(item: TimelineItemView) -> impl IntoView {
    // For tool calls, use the specialized card
    if matches!(&item.item_type, TimelineItemType::ToolCall { .. }) {
        return view! {
            <div class="timeline-item tool-msg">
                <ToolCallCard item_type=item.item_type />
                <div class="timeline-time">{item.timestamp.clone()}</div>
            </div>
        }.into_any();
    }

    let (bg_class, label) = match &item.item_type {
        TimelineItemType::UserMessage => ("user-msg", "You".to_string()),
        TimelineItemType::AssistantMessage { streaming } => {
            if *streaming {
                ("assistant-msg streaming", "Assistant ●".to_string())
            } else {
                ("assistant-msg", "Assistant".to_string())
            }
        }
        TimelineItemType::SystemMessage => ("system-msg", "System".to_string()),
        // ToolCall handled above — this is unreachable but satisfies the compiler
        TimelineItemType::ToolCall { .. } => unreachable!(),
    };

    view! {
        <div class=format!("timeline-item {bg_class}")>
            <div class="timeline-label">{label}</div>
            <div class="timeline-content">{item.content.clone()}</div>
            <div class="timeline-time">{item.timestamp.clone()}</div>
        </div>
    }.into_any()
}

/// Render the full timeline from the snapshot.
#[component]
pub fn Timeline(snapshot: RwSignal<UiSnapshot>) -> impl IntoView {
    view! {
        <div class="timeline">
            <For each=move || snapshot.get().timeline key=|item| item.id.clone() let(item)>
                <TimelineItemRow item=item />
            </For>
        </div>
    }
}
