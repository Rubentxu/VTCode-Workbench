//! Main Leptos application component.
//!
//! Wires together:
//! - `LeptosAdapter` (state management)
//! - `<Header />` (session info)
//! - `<Timeline />` (conversation)
//! - `<Composer />` (input)
//! - `<StatusBar />` (status)

use leptos::prelude::*;

use crate::components::composer::Composer;
use crate::components::header::Header;
use crate::components::status_bar::StatusBar;
use crate::components::timeline::Timeline;
use crate::runtime::LeptosAdapter;

/// Root application component.
#[component]
pub fn App() -> impl IntoView {
    // Create the adapter that holds the state machine + signal
    let adapter = StoredValue::new(LeptosAdapter::new());
    let snapshot = adapter.with_value(|a| a.snapshot_signal());

    // Wire actions: dispatch through adapter (uses update_value for &mut access)
    let on_action = Callback::new(move |action| {
        adapter.update_value(|a| {
            let effects = a.dispatch(action);
            // In a real app: forward effects to RuntimeBridge
            for effect in &effects {
                tracing::debug!(?effect, "Effect produced (spike: not forwarded)");
            }
        });
    });

    view! {
        <div class="app-root">
            <Header snapshot=snapshot />
            <main class="app-main">
                <Timeline snapshot=snapshot />
            </main>
            <Composer snapshot=snapshot on_action=on_action />
            <StatusBar snapshot=snapshot />
        </div>
    }
}
