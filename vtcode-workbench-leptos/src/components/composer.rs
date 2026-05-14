//! Composer component — input area for sending messages.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Composer with a textarea and submit button.
///
/// On submit, calls the `on_action` callback with `SubmitMessage`.
#[component]
pub fn Composer(
    snapshot: RwSignal<UiSnapshot>,
    on_action: Callback<UiAction>,
) -> impl IntoView {
    let (text, set_text) = signal(String::new());

    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let msg = text.get();
        if !msg.trim().is_empty() {
            on_action.run(UiAction::SubmitMessage { text: msg });
            set_text.set(String::new());
        }
    };

    let is_running = move || snapshot.get().session.is_running;

    view! {
        <form class="composer" on:submit=handle_submit>
            <textarea
                class="composer-input"
                placeholder=move || snapshot.get().composer.placeholder.clone()
                prop:value=text
                on:input=move |ev| set_text.set(event_target_value(&ev))
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    // Enter without Shift submits
                    if ev.key() == "Enter" && !ev.shift_key() {
                        ev.prevent_default();
                        let msg = text.get();
                        if !msg.trim().is_empty() {
                            on_action.run(UiAction::SubmitMessage { text: msg });
                            set_text.set(String::new());
                        }
                    }
                }
            />
            <div class="composer-actions">
                <button type="submit" class="send-btn" disabled=is_running>
                    "Send"
                </button>
                {move || if is_running() {
                    view! { <button type="button" class="cancel-btn"
                        on:click=move |_| on_action.run(UiAction::CancelCurrentRun)>
                        "Cancel"
                    </button> }.into_any()
                } else {
                    view! { <div /> }.into_any()
                }}
            </div>
        </form>
    }
}
