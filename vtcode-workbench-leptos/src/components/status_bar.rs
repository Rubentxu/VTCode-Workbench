//! Status bar component — shows status items.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Status bar at the bottom of the app.
#[component]
pub fn StatusBar(snapshot: RwSignal<UiSnapshot>) -> impl IntoView {
    view! {
        <footer class="status-bar">
            <div class="status-items">
                <For each=move || snapshot.get().status_bar.items key=|item| item.label.clone() let(item)>
                    <span class=format!("status-item tone-{}", item.tone)>
                        {format!("{}: {}", item.label, item.value)}
                    </span>
                </For>
            </div>
            {move || snapshot.get().status_bar.message.map(|msg| {
                view! { <span class="status-message">{msg}</span> }
            })}
        </footer>
    }
}
