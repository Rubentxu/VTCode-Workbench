//! Approval queue component — approve/reject pending tool calls.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::types::ToolCallId;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Render the approval queue as an overlay/banner.
///
/// Shows when there are pending approvals. Each item has approve/reject buttons.
#[component]
pub fn ApprovalQueue(
    snapshot: RwSignal<UiSnapshot>,
    on_action: Callback<UiAction>,
) -> impl IntoView {
    let approvals = move || snapshot.get().approvals.clone();

    view! {
        <Show when=move || !approvals().is_empty()>
            <div class="approval-queue">
                <div class="approval-header">
                    <span class="approval-icon">"⚠️"</span>
                    <span class="approval-title">
                        {move || format!("{} pending approval(s)", approvals().len())}
                    </span>
                </div>
                <For each=approvals key=|a| a.id.clone() let(approval)>
                    <div class="approval-item">
                        <div class="approval-info">
                            <span class="approval-tool-name">{approval.tool_name.clone()}</span>
                            <span class="approval-reason">{approval.reason.clone()}</span>
                        </div>
                        <div class="approval-actions">
                            <button
                                class="approve-btn"
                                on:click={
                                    let id = approval.id.clone();
                                    let on_action = on_action;
                                    move |_| on_action.run(UiAction::AcceptToolCall {
                                        id: ToolCallId::from_string(id.clone()),
                                    })
                                }
                            >
                                "Approve"
                            </button>
                            <button
                                class="reject-btn"
                                on:click={
                                    let id = approval.id.clone();
                                    let on_action = on_action;
                                    move |_| on_action.run(UiAction::RejectToolCall {
                                        id: ToolCallId::from_string(id.clone()),
                                    })
                                }
                            >
                                "Reject"
                            </button>
                        </div>
                    </div>
                </For>
            </div>
        </Show>
    }
}
