//! Collaboration avatars component — shows connected users in the header.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Collaboration avatars — row of user avatars for presence.
#[component]
pub fn CollabAvatars(
    snapshot: RwSignal<UiSnapshot>,
    #[prop(into)] on_action: Callback<vtcode_workbench_ui_core::domain::action::UiAction, ()>,
) -> impl IntoView {
    let collab = move || snapshot.get().collab.clone();
    let is_active = move || collab().is_active;
    let total_users = move || {
        let c = collab();
        (c.local_user.is_some() as usize) + c.remote_users.len()
    };

    view! {
        <Show when=is_active>
            <div class="collab-avatars" title={move || format!("{} user(s) in session", total_users())}>
                {/* Local user avatar */}
                <Show when=move || collab().local_user.is_some()>
                    <UserAvatarMini user=move || collab().local_user.clone() is_local=true />
                </Show>

                {/* Remote user avatars */}
                <For each=move || collab().remote_users.clone() key=|u| u.id.clone() let(user)>
                    <UserAvatarMini user=move || Some(user.clone()) is_local=false />
                </For>
            </div>
        </Show>
    }
}

/// Individual user avatar (mini).
#[component]
fn UserAvatarMini(
    user: impl Fn() -> Option<vtcode_workbench_ui_core::domain::view::CollabUserView> + Send + Sync + 'static,
    is_local: bool,
) -> impl IntoView {
    let user_signal = StoredValue::new(user);
    let has_user = move || user_signal.with_value(|u| u().is_some());

    view! {
        <Show when=has_user>
            <div
                class="collab-avatar"
                style=move || {
                    let c = user_signal.with_value(|u| u().map(|u| u.color.clone()).unwrap_or_default());
                    format!("background-color: {}", c)
                }
            >
                {move || user_signal.with_value(|u| u().map(|u| u.avatar.clone()).unwrap_or_default())}
            </div>
        </Show>
    }
}