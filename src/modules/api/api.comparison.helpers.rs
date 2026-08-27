//! Comparison projections grouped by identity, verdict, changes, and evidence.

#[path = "comparison/changes.rs"]
/// Projects reviewer-visible changes between runs.
mod changes;
#[path = "comparison/evidence.rs"]
/// Projects evidence availability and evidence-bundle links.
mod evidence;
#[path = "comparison/key.rs"]
/// Builds comparable-run identities and summaries.
mod key;
#[path = "comparison/verdict.rs"]
/// Classifies comparison outcomes and release actions.
mod verdict;

pub(crate) use changes::meaningful_changes;
pub(crate) use evidence::{evidence_links, missing_evidence};
pub(crate) use key::{compatible_baseline, comparison_key, comparison_run_summary, report_question_keys};
pub(crate) use verdict::{comparison_verdict, recommended_action};
