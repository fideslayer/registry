#[path = "../routes/evidence/adapter_status/fields.rs"]
/// Provides adapter-status field decoding behavior.
mod evidence_adapter_status_fields;
#[path = "../routes/evidence/adapter_status/adapter_status.rs"]
/// Provides adapter-status route behavior.
mod evidence_adapter_status;
#[path = "../routes/evidence/adapter_status/legacy_snapshot.rs"]
/// Builds adapter-status responses for legacy container runtime snapshots.
mod evidence_adapter_status_legacy_snapshot;
#[path = "../routes/evidence/artifacts/artifacts.rs"]
/// Provides evidence-artifact behavior.
mod evidence_artifacts;
#[path = "../routes/evidence/artifacts/contracts.rs"]
/// Provides durable evidence-artifact contracts.
mod evidence_artifact_contracts;
#[path = "../routes/evidence/langsmith/langsmith.rs"]
/// Provides evidence `LangSmith` integration behavior.
mod evidence_langsmith;
#[path = "../routes/evidence/progress/progress.rs"]
/// Provides Run-progress behavior.
mod evidence_progress;
#[path = "../routes/evidence/progress/item.rs"]
/// Builds completed and pending Run-progress items.
mod evidence_progress_item;
#[path = "../routes/evidence/progress/presentation.rs"]
/// Provides Run-progress presentation behavior.
mod evidence_progress_presentation;
#[path = "../routes/evidence/progress/proofs.rs"]
/// Provides Run-progress proof derivation behavior.
mod evidence_progress_proofs;
#[path = "../routes/evidence/progress/states.rs"]
/// Provides Run-progress completion-state projection behavior.
mod evidence_progress_states;
#[path = "../routes/evidence/report/report.rs"]
/// Provides evidence report behavior.
mod evidence_report;
#[path = "../routes/evidence/report_text/report_text.rs"]
/// Provides evidence report text behavior.
mod evidence_report_text;
#[path = "../routes/evidence/evidence.controller.rs"]
/// Provides evidence route behavior.
mod evidence_route;
#[path = "../routes/evidence/evidence.run_actors.rs"]
/// Reads the started-by and reviewed-by actors of a Run.
mod evidence_run_actors;
#[path = "../routes/evidence/service/service.rs"]
/// Provides evidence service behavior.
mod evidence_service;
#[path = "../routes/evidence/service/authorization.rs"]
/// Loads evidence Flows and authorizes report access.
mod evidence_service_authorization;
#[path = "../routes/evidence/service/api_only_metric.rs"]
/// Counts API-only evidence Flows once per Flow.
mod evidence_api_only_metric;
#[path = "../routes/evidence/trace/trace.rs"]
/// Provides evidence trace behavior.
mod evidence_trace;
#[path = "../routes/evidence/evidence.manager.rs"]
/// Provides evidence-manager response contracts.
mod evidence_manager;
#[path = "../routes/evidence/evidence.types.rs"]
/// Provides evidence route type behavior.
mod evidence_types;
