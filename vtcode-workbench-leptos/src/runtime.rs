//! LeptosAdapter — bridges ui-core state with Leptos signals.
//!
//! Holds a `RwSignal<UiSnapshot>` and provides:
//! - `dispatch(action)` — for user actions (runs `reduce()`)
//! - `apply_event(event)` — for runtime events (runs `apply_runtime_event()`)
//!
//! Both project to `UiSnapshot` and update the signal (triggers re-render).

use leptos::prelude::*;
use vtcode_workbench_ui_core::application::reducer::{reduce, apply_runtime_event, UiState};
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::effect::UiEffect;
use vtcode_workbench_ui_core::domain::event::RuntimeEvent;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Adapter that connects the pure ui-core state machine to Leptos signals.
pub struct LeptosAdapter {
    /// The internal state (not a signal — updated imperatively then projected).
    state: UiState,
    /// The reactive snapshot that Leptos components read.
    snapshot: RwSignal<UiSnapshot>,
}

impl LeptosAdapter {
    /// Create a new adapter with default state and a fresh signal.
    pub fn new() -> Self {
        let state = UiState::default();
        let snapshot = RwSignal::new(state.to_snapshot());
        Self { state, snapshot }
    }

    /// Get the snapshot signal for wiring into components.
    pub fn snapshot_signal(&self) -> RwSignal<UiSnapshot> {
        self.snapshot
    }

    /// Dispatch a user action: reduce → project → update signal.
    ///
    /// Returns the effects produced by the reducer (for bridge forwarding).
    pub fn dispatch(&mut self, action: UiAction) -> Vec<UiEffect> {
        let effects = reduce(&mut self.state, action);
        self.project();
        effects
    }

    /// Apply a runtime event: update state → project → update signal.
    pub fn apply_event(&mut self, event: RuntimeEvent) {
        apply_runtime_event(&mut self.state, event);
        self.project();
    }

    /// Project state to snapshot and update signal.
    fn project(&self) {
        let new_snapshot = self.state.to_snapshot();
        self.snapshot.set(new_snapshot);
    }

    /// Read-only access to the current state (for testing).
    pub fn state(&self) -> &UiState {
        &self.state
    }
}

impl Default for LeptosAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vtcode_workbench_ui_core::domain::view::TimelineItemType;

    #[test]
    fn dispatch_updates_snapshot() {
        let mut adapter = LeptosAdapter::new();
        let signal = adapter.snapshot_signal();

        // Initially empty timeline
        assert!(signal.get().timeline.is_empty());

        // Dispatch a user message
        let effects = adapter.dispatch(UiAction::SubmitMessage {
            text: "Hello".to_string(),
        });

        // Timeline should have one item now
        let snap = signal.get();
        assert_eq!(snap.timeline.len(), 1);
        assert_eq!(snap.timeline[0].content, "Hello");
        assert!(matches!(
            snap.timeline[0].item_type,
            TimelineItemType::UserMessage
        ));

        // Should produce a SendMessageToAgent effect
        assert!(!effects.is_empty());
    }

    #[test]
    fn multiple_dispatches_accumulate() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SubmitMessage {
            text: "First".to_string(),
        });
        adapter.dispatch(UiAction::SubmitMessage {
            text: "Second".to_string(),
        });

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.timeline.len(), 2);
    }

    #[test]
    fn runtime_event_appends_to_timeline() {
        let mut adapter = LeptosAdapter::new();

        adapter.dispatch(UiAction::SubmitMessage {
            text: "Question".to_string(),
        });

        adapter.apply_event(RuntimeEvent::AssistantDelta {
            content: "Answer".to_string(),
        });

        let snap = adapter.snapshot_signal().get();
        assert_eq!(snap.timeline.len(), 2);

        // Second item should be assistant message
        let assistant = &snap.timeline[1];
        assert!(matches!(
            assistant.item_type,
            TimelineItemType::AssistantMessage { .. }
        ));
    }
}
