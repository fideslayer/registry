use super::super::{MeaningfulChange, Run};
use super::key::report_question_keys;

/// Projects status, score, and report-answer differences for reviewers.
pub(crate) fn meaningful_changes(baseline: &Run, current: &Run) -> Vec<MeaningfulChange> {
    let mut changes = Vec::new();
    if baseline.status != current.status {
        changes.push(MeaningfulChange {
            change_type: "status".to_string(),
            label: "Run status changed".to_string(),
            baseline: Some(format!("{:?}", baseline.status).to_ascii_lowercase()),
            current: Some(format!("{:?}", current.status).to_ascii_lowercase()),
        });
    }
    if baseline.agent_result != current.agent_result {
        changes.push(MeaningfulChange {
            change_type: "agent_result".to_string(),
            label: "Agent score changed".to_string(),
            baseline: baseline.agent_result.map(|value| format!("{value:.2}")),
            current: current.agent_result.map(|value| format!("{value:.2}")),
        });
    }
    if baseline.report_answers != current.report_answers {
        changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report answers changed".to_string(),
            baseline: report_question_keys(baseline.report_answers.as_ref()).map(|keys| keys.join(", ")),
            current: report_question_keys(current.report_answers.as_ref()).map(|keys| keys.join(", ")),
        });
    }
    changes
}
