//! Headless postamble — replaces ANSI-formatted terminal output with structured logging.
//!
//! Instead of printing ANSI-formatted output to the terminal, this module emits
//! `tracing::info!` structured log events.

use std::time::Duration;

use vtcode_core::core::telemetry::TelemetryStats;
use vtcode_core::ui::tui::InlineHeaderContext;

/// Data for exit summary display.
pub struct ExitSummaryData {
    /// Total session duration.
    pub total_session_time: Duration,
    /// Code changes made during the session.
    pub code_changes: Option<CodeChangeDelta>,
    /// Telemetry statistics.
    pub telemetry: TelemetryStats,
    /// Header context for the session.
    pub header_context: Option<InlineHeaderContext>,
    /// Resume identifier for the session.
    pub resume_identifier: Option<String>,
    /// Budget limit (max, actual) in USD.
    pub budget_limit: Option<(f64, f64)>,
}

/// Code change statistics.
#[derive(Debug, Clone, Default)]
pub struct CodeChangeDelta {
    /// Lines added.
    pub additions: u64,
    /// Lines deleted.
    pub deletions: u64,
}

impl CodeChangeDelta {
    pub fn new(additions: u64, deletions: u64) -> Self {
        Self { additions, deletions }
    }
}

/// Emit exit summary as structured log events.
///
/// In headless mode, this logs the session summary instead of printing to terminal.
pub fn emit_exit_summary(data: ExitSummaryData) {
    let (prompt, completion, cache_read, cache_creation) =
        aggregate_tokens(&data.telemetry.model_usage);
    let diff = data.code_changes.as_ref().map(|c| c.clone()).unwrap_or_default();
    let models = sorted_models(&data.telemetry.model_usage);

    // Log the main session summary
    tracing::info!(
        session_time_ms = data.total_session_time.as_millis() as u64,
        code_additions = diff.additions,
        code_deletions = diff.deletions,
        total_cost_usd = data.budget_limit.map(|(_, actual)| actual),
        resume_id = ?data.resume_identifier,
        "vtcode session ended"
    );

    // Log header context if available
    if let Some(ctx) = &data.header_context {
        tracing::info!(
            app_name = %ctx.app_name,
            provider = %ctx.provider,
            model = %ctx.model,
            version = %ctx.version,
            workspace_trust = %ctx.workspace_trust,
            "session header context"
        );
    }

    // Log aggregated token usage
    tracing::info!(
        total_prompt_tokens = prompt,
        total_completion_tokens = completion,
        cache_read_tokens = cache_read,
        cache_creation_tokens = cache_creation,
        "session token usage"
    );

    // Log per-model breakdown
    for (model, stats) in models {
        tracing::info!(
            model = %model,
            prompt_tokens = stats.prompt_tokens,
            completion_tokens = stats.completion_tokens,
            cache_read_tokens = stats.cache_read_tokens,
            cache_creation_tokens = stats.cache_creation_tokens,
            api_time_ms = stats.api_time.as_millis() as u64,
            "model usage"
        );
    }

    // Log budget limit if present
    if let Some((max_budget_usd, actual_cost_usd)) = data.budget_limit {
        tracing::info!(
            budget_max = max_budget_usd,
            budget_actual = actual_cost_usd,
            "session budget"
        );
    }
}

fn aggregate_tokens(
    usage: &hashbrown::HashMap<String, vtcode_core::core::telemetry::ModelUsageStats>,
) -> (u64, u64, u64, u64) {
    usage.values().fold((0, 0, 0, 0), |(p, c, r, w), s| {
        (
            p + s.prompt_tokens,
            c + s.completion_tokens,
            r + s.cache_read_tokens,
            w + s.cache_creation_tokens,
        )
    })
}

fn sorted_models(
    usage: &hashbrown::HashMap<String, vtcode_core::core::telemetry::ModelUsageStats>,
) -> Vec<(String, &vtcode_core::core::telemetry::ModelUsageStats)> {
    let mut models: Vec<_> = usage.iter().map(|(k, v)| (k.clone(), v)).collect();
    models.sort_by_key(|(_, stats)| std::cmp::Reverse(stats.api_time));
    models
}
