//! Command palette component — modal overlay with search and slash commands.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::types::SuggestionId;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Command palette overlay.
///
/// Shown when `snapshot.command_palette` is `Some`. Provides:
/// - Search input with keyboard navigation
/// - List of slash commands / actions
/// - Enter to select, Escape to close
#[component]
pub fn CommandPalette(
    snapshot: RwSignal<UiSnapshot>,
    on_action: Callback<UiAction>,
) -> impl IntoView {
    let handle_keydown = move |ev: leptos::ev::KeyboardEvent| {
        match ev.key().as_str() {
            "Escape" => {
                ev.prevent_default();
                on_action.run(UiAction::CloseOverlay);
            }
            "Enter" => {
                ev.prevent_default();
                let snap = snapshot.get();
                if let Some(palette) = &snap.command_palette {
                    if let Some(selected) = palette.suggestions.get(palette.selected_index) {
                        on_action.run(UiAction::SelectSuggestion {
                            id: SuggestionId::from_string(selected.id.clone()),
                        });
                    }
                }
            }
            _ => {}
        }
    };

    view! {
        <Show when=move || snapshot.get().command_palette.is_some()>
            <div class="palette-backdrop" on:click=move |_| on_action.run(UiAction::CloseOverlay)>
                <div class="palette-modal" on:click=move |ev: leptos::ev::MouseEvent| ev.stop_propagation()>
                    <div class="palette-header">
                        <span class="palette-icon">"⌘"</span>
                        <input
                            class="palette-input"
                            type="text"
                            placeholder="Type a command..."
                            on:keydown=handle_keydown
                        />
                    </div>
                    <div class="palette-list">
                        {move || {
                            let snap = snapshot.get();
                            match &snap.command_palette {
                                Some(palette) => {
                                    palette.suggestions.iter().enumerate().map(|(i, suggestion)| {
                                        let is_selected = i == palette.selected_index;
                                        let selected_class = if is_selected { "palette-item selected" } else { "palette-item" };
                                        let id = suggestion.id.clone();
                                        let on_action = on_action;
                                        view! {
                                            <div
                                                class=selected_class
                                                on:click=move |_| on_action.run(UiAction::SelectSuggestion {
                                                    id: SuggestionId::from_string(id.clone()),
                                                })
                                            >
                                                <div class="palette-item-label">{suggestion.label.clone()}</div>
                                                <div class="palette-item-desc">{suggestion.description.clone()}</div>
                                                <span class="palette-item-type">{suggestion.command_type.clone()}</span>
                                            </div>
                                        }
                                    }).collect::<Vec<_>>()
                                }
                                None => vec![],
                            }
                        }}
                    </div>
                    <div class="palette-footer">
                        <span class="palette-hint">"↑↓ Navigate  ↵ Select  Esc Close"</span>
                    </div>
                </div>
            </div>
        </Show>
    }
}
