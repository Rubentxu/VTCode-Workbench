//! Collaboration panel component — join/leave collaboration sessions.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::{CollabUserStatusView, CollabUserView, UiSnapshot};

/// Collaboration panel — modal for managing collaboration sessions.
#[component]
pub fn CollabPanel(
    snapshot: RwSignal<UiSnapshot>,
    #[prop(into)] on_action: Callback<vtcode_workbench_ui_core::domain::action::UiAction, ()>,
) -> impl IntoView {
    let close = move |_: leptos::ev::MouseEvent| {
        on_action.run(vtcode_workbench_ui_core::UiAction::DeactivateCollab);
    };

    let on_backdrop_click = move |ev: leptos::ev::MouseEvent| {
        if ev.target() == ev.current_target() {
            on_action.run(vtcode_workbench_ui_core::UiAction::DeactivateCollab);
        }
    };

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            on_action.run(vtcode_workbench_ui_core::UiAction::DeactivateCollab);
        }
    };

    let collab = move || snapshot.get().collab.clone();
    let is_active = move || collab().is_active;

    view! {
        <Show when=is_active>
            <div
                class="collab-backdrop"
                on:click=on_backdrop_click
                on:keydown=on_keydown
            >
                <div class="collab-modal">
                    <div class="collab-header">
                        <h2 class="collab-title">"👥 Collaboration"</h2>
                        <button class="collab-close" on:click=close>"×"</button>
                    </div>

                    <div class="collab-body">
                        {/* Session info */}
                        <div class="collab-section">
                            <h3 class="collab-section-title">"Active Users"</h3>
                            <div class="collab-user-list">
                                <Show when=move || collab().local_user.is_some()>
                                    <CollabUserRow
                                        user=move || collab().local_user.clone()
                                        is_local=true
                                    />
                                </Show>
                                <For each=move || collab().remote_users.clone() key=|u| u.id.clone() let(user)>
                                    <CollabUserRow
                                        user=move || Some(user.clone())
                                        is_local=false
                                    />
                                </For>
                                <Show when=move || collab().local_user.is_none() && !collab().has_remote_users()>
                                    <div class="collab-empty">"No users in session."</div>
                                </Show>
                            </div>
                        </div>

                        {/* Leave button */}
                        <Show when=move || collab().local_user.is_some() || collab().has_remote_users()>
                            <div class="collab-actions">
                                <button
                                    class="collab-leave-btn"
                                    on:click=move |_| {
                                        on_action.run(vtcode_workbench_ui_core::UiAction::LeaveCollabSession);
                                    }
                                >
                                    "Leave Session"
                                </button>
                            </div>
                        </Show>
                    </div>
                </div>
            </div>
        </Show>
    }
}

/// Individual user row.
#[component]
fn CollabUserRow(
    user: impl Fn() -> Option<CollabUserView> + Send + Sync + 'static,
    is_local: bool,
) -> impl IntoView {
    let user_signal = StoredValue::new(user);
    let has_user = move || user_signal.with_value(|u| u().is_some());

    view! {
        <Show when=has_user>
            <div class="collab-user-row">
                <div
                    class="collab-user-avatar"
                    style=move || {
                        let u = user_signal.with_value(|u| u());
                        u.map(|x| format!("background-color: {}", x.color)).unwrap_or_default()
                    }
                >
                    {move || user_signal.with_value(|u| u().map(|x| x.avatar.clone()).unwrap_or_default())}
                </div>
                <div class="collab-user-info">
                    <span class="collab-user-name">
                        {move || user_signal.with_value(|u| u().map(|x| x.name.clone()).unwrap_or_default())}
                        <Show when=move || is_local>
                            <span class="collab-you-badge">"(you)"</span>
                        </Show>
                    </span>
                    <Show when=move || {
                        let u = user_signal.with_value(|u| u());
                        u.as_ref().is_some_and(|x| x.cursor.is_some())
                    }>
                        <span class="collab-user-cursor">
                            {move || {
                                let u = user_signal.with_value(|u| u());
                                u.and_then(|x| {
                                    x.cursor.as_ref().map(|c| {
                                        format!("{}:{}:{}", c.file.split('/').last().unwrap_or(&c.file), c.line, c.column)
                                    })
                                }).unwrap_or_default()
                            }}
                        </span>
                    </Show>
                </div>
                <span class=move || {
                    let u = user_signal.with_value(|u| u());
                    let cls = u.as_ref().map(|x| match x.status {
                        CollabUserStatusView::Connected => "connected",
                        CollabUserStatusView::Connecting => "connecting",
                        CollabUserStatusView::Disconnected => "disconnected",
                    }).unwrap_or("disconnected");
                    format!("collab-status status-{}", cls)
                }>
                    {move || {
                        let u = user_signal.with_value(|u| u());
                        u.map(|x| match x.status {
                            CollabUserStatusView::Connected => "online",
                            CollabUserStatusView::Connecting => "joining",
                            CollabUserStatusView::Disconnected => "offline",
                        }).unwrap_or("offline").to_string()
                    }}
                </span>
            </div>
        </Show>
    }
}