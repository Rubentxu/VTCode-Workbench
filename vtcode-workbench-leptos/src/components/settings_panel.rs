//! Settings panel component — visual configuration for the UI.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::state::Theme;
use vtcode_workbench_ui_core::domain::view::UiSnapshot;

/// Settings panel — modal overlay with theme, font size, and model settings.
#[component]
pub fn SettingsPanel(
    snapshot: RwSignal<UiSnapshot>,
    #[prop(into)] on_action: Callback<vtcode_workbench_ui_core::domain::action::UiAction, ()>,
) -> impl IntoView {
    let settings = move || snapshot.get().settings.clone();

    let close = move || {
        on_action.run(vtcode_workbench_ui_core::UiAction::CloseSettings);
    };

    let on_backdrop_click = move |ev: leptos::ev::MouseEvent| {
        if ev.target() == ev.current_target() {
            close();
        }
    };

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            close();
        }
    };

    let theme_is_dark = move || settings().theme == Theme::Dark;
    let theme_is_light = move || settings().theme == Theme::Light;
    let theme_is_system = move || settings().theme == Theme::System;

    view! {
        <Show when=move || settings().is_open>
            <div
                class="settings-backdrop"
                on:click=on_backdrop_click
                on:keydown=on_keydown
            >
                <div class="settings-modal">
                    <div class="settings-header">
                        <h2 class="settings-title">"⚙️ Settings"</h2>
                        <button class="settings-close" on:click=move |_| close()>"×"</button>
                    </div>

                    <div class="settings-body">
                        {/* Theme section */}
                        <section class="settings-section">
                            <h3 class="settings-section-title">"Appearance"</h3>

                            <div class="settings-field">
                                <label class="settings-label">"Theme"</label>
                                <div class="settings-theme-buttons">
                                    <button
                                        class=if theme_is_dark() { "theme-btn active" } else { "theme-btn" }
                                        on:click=move |_| {
                                            on_action.run(vtcode_workbench_ui_core::UiAction::SetTheme {
                                                theme: Theme::Dark,
                                            });
                                        }
                                    >
                                        "🌙 Dark"
                                    </button>
                                    <button
                                        class=if theme_is_light() { "theme-btn active" } else { "theme-btn" }
                                        on:click=move |_| {
                                            on_action.run(vtcode_workbench_ui_core::UiAction::SetTheme {
                                                theme: Theme::Light,
                                            });
                                        }
                                    >
                                        "☀️ Light"
                                    </button>
                                    <button
                                        class=if theme_is_system() { "theme-btn active" } else { "theme-btn" }
                                        on:click=move |_| {
                                            on_action.run(vtcode_workbench_ui_core::UiAction::SetTheme {
                                                theme: Theme::System,
                                            });
                                        }
                                    >
                                        "💻 System"
                                    </button>
                                </div>
                            </div>

                            <div class="settings-field">
                                <label class="settings-label">
                                    {"Font Size: "}
                                    <span class="settings-value">{move || settings().font_size.to_string()}</span>
                                    {"px"}
                                </label>
                                <input
                                    type="range"
                                    min="12"
                                    max="24"
                                    value={move || settings().font_size}
                                    class="settings-slider"
                                    on:input=move |ev| {
                                        let value = event_target_value(&ev).parse::<u8>().unwrap_or(14);
                                        on_action.run(vtcode_workbench_ui_core::UiAction::SetFontSize { size: value });
                                    }
                                />
                            </div>
                        </section>

                        {/* Model section */}
                        <section class="settings-section">
                            <h3 class="settings-section-title">"Model"</h3>

                            <div class="settings-field">
                                <label class="settings-label">"Provider"</label>
                                <input
                                    type="text"
                                    class="settings-input"
                                    value={move || settings().provider.clone()}
                                    placeholder="e.g., anthropic"
                                    on:input=move |ev| {
                                        let value = event_target_value(&ev);
                                        on_action.run(vtcode_workbench_ui_core::UiAction::SetProvider {
                                            provider: value,
                                        });
                                    }
                                />
                            </div>

                            <div class="settings-field">
                                <label class="settings-label">"Model"</label>
                                <input
                                    type="text"
                                    class="settings-input"
                                    value={move || settings().model.clone()}
                                    placeholder="e.g., claude-sonnet-4-20250514"
                                    on:input=move |ev| {
                                        let value = event_target_value(&ev);
                                        on_action.run(vtcode_workbench_ui_core::UiAction::SetModel {
                                            model: value,
                                        });
                                    }
                                />
                            </div>
                        </section>

                        {/* Keyboard shortcuts */}
                        <section class="settings-section">
                            <h3 class="settings-section-title">"Keyboard Shortcuts"</h3>
                            <div class="settings-shortcuts">
                                <div class="shortcut-row">
                                    <span class="shortcut-label">"Command Palette"</span>
                                    <kbd class="shortcut-key">"Ctrl+K"</kbd>
                                </div>
                                <div class="shortcut-row">
                                    <span class="shortcut-label">"Toggle Sidebar"</span>
                                    <kbd class="shortcut-key">"Ctrl+B"</kbd>
                                </div>
                                <div class="shortcut-row">
                                    <span class="shortcut-label">"Toggle Inspector"</span>
                                    <kbd class="shortcut-key">"Ctrl+I"</kbd>
                                </div>
                                <div class="shortcut-row">
                                    <span class="shortcut-label">"Settings"</span>
                                    <kbd class="shortcut-key">"Ctrl+,"</kbd>
                                </div>
                                <div class="shortcut-row">
                                    <span class="shortcut-label">"Close Modal"</span>
                                    <kbd class="shortcut-key">"Esc"</kbd>
                                </div>
                            </div>
                        </section>
                    </div>
                </div>
            </div>
        </Show>
    }
}
