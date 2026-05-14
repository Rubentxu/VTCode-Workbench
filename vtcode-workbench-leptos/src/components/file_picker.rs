//! File picker component — modal overlay for selecting files to mention.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::action::UiAction;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// File picker overlay.
///
/// Shown when `snapshot.file_picker` is `Some`. Provides:
/// - Search input filtering files
/// - List of file suggestions
/// - Click or Enter to mention file in composer
#[component]
pub fn FilePicker(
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
                if let Some(picker) = &snap.file_picker {
                    if let Some(selected) = picker.suggestions.get(picker.selected_index) {
                        let path = std::path::PathBuf::from(&selected.path);
                        on_action.run(UiAction::MentionFile { path });
                    }
                }
            }
            _ => {}
        }
    };

    view! {
        <Show when=move || snapshot.get().file_picker.is_some()>
            <div class="palette-backdrop" on:click=move |_| on_action.run(UiAction::CloseOverlay)>
                <div class="palette-modal file-picker-modal" on:click=move |ev: leptos::ev::MouseEvent| ev.stop_propagation()>
                    <div class="palette-header">
                        <span class="palette-icon">"📁"</span>
                        <input
                            class="palette-input"
                            type="text"
                            placeholder="Search files..."
                            on:keydown=handle_keydown
                        />
                    </div>
                    <div class="palette-list">
                        {move || {
                            let snap = snapshot.get();
                            match &snap.file_picker {
                                Some(picker) => {
                                    picker.suggestions.iter().enumerate().map(|(i, file)| {
                                        let is_selected = i == picker.selected_index;
                                        let selected_class = if is_selected { "palette-item selected" } else { "palette-item" };
                                        let path = std::path::PathBuf::from(&file.path);
                                        let display = file.display_name.clone();
                                        let relative = file.relative_path.clone();
                                        let on_action = on_action;
                                        view! {
                                            <div
                                                class=selected_class
                                                on:click=move |_| on_action.run(UiAction::MentionFile {
                                                    path: path.clone(),
                                                })
                                            >
                                                <div class="file-item-name">{display}</div>
                                                <div class="file-item-path">{relative}</div>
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
