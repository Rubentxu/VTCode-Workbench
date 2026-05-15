use serde_json::Value;

// Headless stub for PlanContent - in headless mode, plans are handled differently
// This is a placeholder that allows compilation

/// Stub type for plan content (headless mode).
/// In headless mode, plan handling is simplified.
#[derive(Debug, Clone)]
pub struct PlanContent {
    pub title: String,
    pub phases: Vec<PlanPhase>,
}

#[derive(Debug, Clone)]
pub struct PlanPhase {
    pub title: String,
    pub steps: Vec<PlanStep>,
}

#[derive(Debug, Clone)]
pub struct PlanStep {
    pub description: String,
    pub status: String,
}

/// Parses a plan content structure from a JSON value.
pub(crate) fn parse_plan_content_from_json(json: &Value) -> PlanContent {
    let title = json
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Implementation Plan")
        .to_string();

    let phases: Vec<PlanPhase> = json
        .get("phases")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|phase| {
                    let phase_title = phase.get("title")?.as_str()?.to_string();
                    let steps: Vec<PlanStep> = phase
                        .get("steps")
                        .and_then(|v| v.as_array())
                        .map(|step_arr| {
                            step_arr
                                .iter()
                                .filter_map(|step| {
                                    Some(PlanStep {
                                        description: step.get("description")?.as_str()?.to_string(),
                                        status: step.get("status")?.as_str()?.unwrap_or("pending").to_string(),
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();

                    Some(PlanPhase { title: phase_title, steps })
                })
                .collect()
        })
        .unwrap_or_default();

    PlanContent { title, phases }
}
