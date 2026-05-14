//! Diff viewer component — renders file diffs with expand/collapse.

use leptos::prelude::*;
use vtcode_workbench_ui_core::domain::view::{DiffHunkView, DiffLineView, FileDiffView, UiSnapshot};

/// Render the full diff panel showing all file changes.
#[component]
pub fn DiffViewer(snapshot: RwSignal<UiSnapshot>) -> impl IntoView {
    view! {
        <div class="diff-viewer">
            <div class="diff-header-bar">
                <span class="diff-title">"Changes"</span>
                <span class="diff-count">
                    {move || {
                        let n = snapshot.get().diffs.len();
                        if n > 0 { format!("({n} files)") } else { String::new() }
                    }}
                </span>
            </div>
            <For each=move || snapshot.get().diffs key=|d| d.path.clone() let(diff)>
                <DiffFile diff=diff />
            </For>
        </div>
    }
}

/// A single file diff with expand/collapse.
#[component]
pub fn DiffFile(diff: FileDiffView) -> impl IntoView {
    let (expanded, set_expanded) = signal(diff.is_expanded);
    // Store hunks to avoid moving diff in closures
    let hunks = StoredValue::new(diff.hunks.clone());

    let change_icon = match diff.change_type.as_str() {
        "Added" => "🟢",
        "Deleted" => "🔴",
        "Modified" => "🟡",
        "Renamed" => "🔄",
        _ => "📝",
    };

    let change_class = match diff.change_type.as_str() {
        "Added" => "change-added",
        "Deleted" => "change-deleted",
        "Modified" => "change-modified",
        _ => "change-default",
    };

    let path = diff.path.clone();
    let change_type = diff.change_type.clone();
    let has_hunks = !diff.hunks.is_empty();

    view! {
        <div class="diff-file">
            <div class="diff-file-header" on:click=move |_| set_expanded.update(|v| *v = !*v)>
                <span class="diff-toggle">{move || if expanded.get() { "▾" } else { "▸" }}</span>
                <span class="diff-change-icon">{change_icon}</span>
                <span class=format!("diff-file-path {change_class}")>{path}</span>
                <span class="diff-change-type">{change_type}</span>
            </div>
            <Show when=move || expanded.get()>
                <div class="diff-file-content">
                    {move || {
                        if has_hunks {
                            hunks.with_value(|hunks| {
                                hunks.iter().map(|hunk| {
                                    view! {
                                        <DiffHunk hunk=hunk.clone() />
                                    }.into_any()
                                }).collect::<Vec<_>>()
                            })
                        } else {
                            vec![view! { <div class="diff-no-hunks">"No diff hunks available"</div> }.into_any()]
                        }
                    }}
                </div>
            </Show>
        </div>
    }
}

/// A single diff hunk with line numbers and colored lines.
#[component]
pub fn DiffHunk(hunk: DiffHunkView) -> impl IntoView {
    let lines = StoredValue::new(hunk.lines.clone());

    view! {
        <div class="diff-hunk">
            <div class="diff-hunk-header">
                {format!("@@ -{},+{} @@", hunk.old_start, hunk.new_start)}
            </div>
            {lines.with_value(|ls| {
                ls.iter().map(|line| {
                    view! { <DiffLine line=line.clone() /> }
                }).collect::<Vec<_>>()
            })}
        </div>
    }
}

/// A single diff line with coloring.
#[component]
pub fn DiffLine(line: DiffLineView) -> impl IntoView {
    let (line_class, prefix) = match line.line_type.as_str() {
        "Added" => ("diff-line-added", "+"),
        "Removed" => ("diff-line-removed", "-"),
        _ => ("diff-line-context", " "),
    };

    let old_num = line.old_line.map(|n| n.to_string()).unwrap_or_default();
    let new_num = line.new_line.map(|n| n.to_string()).unwrap_or_default();
    let content = line.content.clone();

    view! {
        <div class=format!("diff-line {line_class}")>
            <span class="diff-line-num diff-old-num">{old_num}</span>
            <span class="diff-line-num diff-new-num">{new_num}</span>
            <span class="diff-line-prefix">{prefix}</span>
            <span class="diff-line-content">{content}</span>
        </div>
    }
}
