//! MCP panel component — manage MCP server connections and tools.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::{McpServerStatusView, UiSnapshot};

/// MCP panel — modal for managing MCP server connections.
#[component]
pub fn McpPanel(
    snapshot: RwSignal<UiSnapshot>,
    #[prop(into)] on_action: Callback<vtcode_workbench_ui_core::domain::action::UiAction, ()>,
) -> impl IntoView {
    let close = move |_: leptos::ev::MouseEvent| {
        on_action.run(vtcode_workbench_ui_core::UiAction::CloseMcpPanel);
    };

    let on_backdrop_click = move |ev: leptos::ev::MouseEvent| {
        if ev.target() == ev.current_target() {
            on_action.run(vtcode_workbench_ui_core::UiAction::CloseMcpPanel);
        }
    };

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            on_action.run(vtcode_workbench_ui_core::UiAction::CloseMcpPanel);
        }
    };

    let servers = move || snapshot.get().mcp.servers.clone();

    view! {
        <div
            class="mcp-backdrop"
            on:click=on_backdrop_click
            on:keydown=on_keydown
        >
            <div class="mcp-modal">
                <div class="mcp-header">
                    <h2 class="mcp-title">"🔌 MCP Servers"</h2>
                    <button class="mcp-close" on:click=close>"×"</button>
                </div>

                <div class="mcp-body">
                    <Show
                        when=move || !servers().is_empty()
                        fallback=|| view! { <div class="mcp-empty">"No MCP servers configured."</div> }
                    >
                        <div class="mcp-server-list">
                            <For each=move || servers().clone() key=|s| s.name.clone() let(server)>
                                <McpServerItem
                                    server=server
                                    on_toggle_tool=move |args: (String, String, bool)| {
                                        let (server, tool, enabled) = args;
                                        on_action.run(vtcode_workbench_ui_core::UiAction::SetMcpToolEnabled {
                                            server,
                                            tool,
                                            enabled,
                                        });
                                    }
                                    on_disconnect=move |name: String| {
                                        on_action.run(vtcode_workbench_ui_core::UiAction::DisconnectMcpServer {
                                            name,
                                        });
                                    }
                                />
                            </For>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}

/// Individual MCP server with its tools.
#[component]
fn McpServerItem(
    server: vtcode_workbench_ui_core::domain::view::McpServerView,
    #[prop(into)] on_toggle_tool: Callback<(String, String, bool), ()>,
    #[prop(into)] on_disconnect: Callback<String, ()>,
) -> impl IntoView {
    let _server_name = server.name.clone();
    let server_name2 = server.name.clone();
    let tools = server.tools.clone();

    let tools_signal = StoredValue::new(tools.clone());
    let server_name_signal = StoredValue::new(server.name.clone());
    let server_status = server.status.clone();

    let status_class = {
        let status = server_status.clone();
        move || match status {
            McpServerStatusView::Connected => "status-connected".to_string(),
            McpServerStatusView::Connecting => "status-connecting".to_string(),
            McpServerStatusView::Disconnected => "status-disconnected".to_string(),
            McpServerStatusView::Error { .. } => "status-error".to_string(),
        }
    };

    let status_label = {
        let status = server_status.clone();
        move || match &status {
            McpServerStatusView::Connected => "connected".to_string(),
            McpServerStatusView::Connecting => "connecting...".to_string(),
            McpServerStatusView::Disconnected => "disconnected".to_string(),
            McpServerStatusView::Error { message } => format!("error: {}", message),
        }
    };

    view! {
        <div class="mcp-server-item">
            <div class="mcp-server-header">
                <div class="mcp-server-info">
                    <span class="mcp-server-name">{server.name.clone()}</span>
                    <span class=move || format!("mcp-status {}", status_class())>
                        {status_label()}
                    </span>
                </div>
                <button
                    class="mcp-disconnect"
                    title="Disconnect server"
                    on:click=move |_| {
                        on_disconnect.run(server_name2.clone());
                    }
                >
                    "Disconnect"
                </button>
            </div>

            <div class="mcp-tools">
                <Show
                    when=move || !tools_signal.with_value(|t| t.is_empty())
                    fallback=|| view! { <div class="mcp-no-tools">"No tools available."</div> }
                >
                    <For each=move || tools_signal.with_value(|t| t.clone()) key=|t| t.name.clone() let(tool)>
                        <McpToolItem
                            tool=tool
                            server_name=server_name_signal.with_value(|n| n.clone())
                            on_toggle=move |args: (String, String, bool)| {
                                on_toggle_tool.run(args);
                            }
                        />
                    </For>
                </Show>
            </div>
        </div>
    }
}

/// Individual MCP tool with enable/disable toggle.
#[component]
fn McpToolItem(
    tool: vtcode_workbench_ui_core::domain::view::McpToolView,
    server_name: String,
    #[prop(into)] on_toggle: Callback<(String, String, bool), ()>,
) -> impl IntoView {
    let tool_name2 = tool.name.clone();
    let srv2 = server_name.clone();

    view! {
        <div class="mcp-tool-item">
            <div class="mcp-tool-info">
                <span class="mcp-tool-name">{tool.name.clone()}</span>
                <span class="mcp-tool-provider">{tool.provider.clone()}</span>
            </div>
            <div class="mcp-tool-desc">{tool.description.clone()}</div>
            <div class="mcp-tool-actions">
                <label class="mcp-toggle">
                    <input
                        type="checkbox"
                        checked=tool.enabled
                        on:change=move |ev: leptos::ev::Event| {
                            let checked = event_target_checked(&ev);
                            on_toggle.run((srv2.clone(), tool_name2.clone(), checked));
                        }
                    />
                    <span class="mcp-toggle-label">
                        {if tool.enabled { "enabled" } else { "disabled" }}
                    </span>
                </label>
            </div>
        </div>
    }
}
