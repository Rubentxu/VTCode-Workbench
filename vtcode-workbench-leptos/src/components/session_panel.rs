//! Session panel component — manage saved sessions for resume/fork.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Session panel — modal for saving, resuming, and forking sessions.
#[component]
pub fn SessionPanel(
    snapshot: RwSignal<UiSnapshot>,
    #[prop(into)] on_action: Callback<vtcode_workbench_ui_core::domain::action::UiAction, ()>,
) -> impl IntoView {
    let close = move |_: leptos::ev::MouseEvent| {
        on_action.run(vtcode_workbench_ui_core::UiAction::CloseOverlay);
    };

    let on_backdrop_click = move |ev: leptos::ev::MouseEvent| {
        if ev.target() == ev.current_target() {
            on_action.run(vtcode_workbench_ui_core::UiAction::CloseOverlay);
        }
    };

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            on_action.run(vtcode_workbench_ui_core::UiAction::CloseOverlay);
        }
    };

    let format_time = |iso: &str| -> String {
        iso.split('T').next().unwrap_or(iso).to_string()
    };

    view! {
        <div
            class="session-backdrop"
            on:click=on_backdrop_click
            on:keydown=on_keydown
        >
            <div class="session-modal">
                <div class="session-header">
                    <h2 class="session-title">"📋 Sessions"</h2>
                    <button class="session-close" on:click=close>"×"</button>
                </div>

                <div class="session-body">
                    {/* Session list */}
                    <div class="session-list">
                        <For each=move || snapshot.get().sessions.sessions.clone() key=|s| s.id.clone() let(session)>
                            <SessionItem
                                session=session
                                current_id=move || snapshot.get().sessions.current_id.clone()
                                format_time
                                on_load_session=move |id: String| {
                                    on_action.run(vtcode_workbench_ui_core::UiAction::LoadSession {
                                        id: vtcode_workbench_ui_core::domain::types::SessionId::from_string(id),
                                    });
                                }
                            />
                        </For>
                        <Show when=move || snapshot.get().sessions.sessions.is_empty()>
                            <div class="session-empty">"No saved sessions yet."</div>
                        </Show>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Individual session row.
#[component]
fn SessionItem(
    session: vtcode_workbench_ui_core::domain::view::SessionSummaryView,
    current_id: impl Fn() -> Option<String> + Send + Sync + 'static,
    format_time: impl Fn(&str) -> String + 'static,
    #[prop(into)] on_load_session: Callback<String, ()>,
) -> impl IntoView {
    let session_id = session.id.clone();
    let session_id2 = session.id.clone();
    let session_id3 = session.id.clone();
    let is_current = move || current_id() == Some(session_id.clone());
    let is_forked = move || !session.forked_from.is_none();

    view! {
        <div class="session-item">
            <div class="session-info">
                <div class="session-name">
                    {session.name.clone()}
                    <Show when=is_current>
                        <span class="session-badge">"current"</span>
                    </Show>
                </div>
                <div class="session-meta">
                    {session.provider.clone()} / {session.model.clone()}
                    " · "
                    {format_time(&session.last_active_at)}
                    <Show when=is_forked>
                        <span class="session-forked">" (forked)"</span>
                    </Show>
                </div>
                <div class="session-workspace">{session.workspace_name.clone()}</div>
            </div>
            <div class="session-actions">
                <button
                    class="session-btn fork"
                    title="Fork this session"
                    on:click=move |_| {
                        on_load_session.run(session_id2.clone());
                    }
                >
                    "↪ Fork"
                </button>
                <button
                    class="session-btn resume"
                    title="Resume this session"
                    on:click=move |_| {
                        on_load_session.run(session_id3.clone());
                    }
                >
                    "▶ Resume"
                </button>
            </div>
        </div>
    }
}
