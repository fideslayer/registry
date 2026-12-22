use axum::http::HeaderMap;

use super::{
    create::create_version,
    types::{EntityVersion, VersionedEntityType},
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::{
    load_entity_versions, load_report, require_system_action, ApiError, AppState,
};

/// Creates an explicit immutable version of the current Report state.
pub(crate) async fn create_report_version(
    state: &AppState,
    headers: &HeaderMap,
    report_id: &str,
) -> Result<EntityVersion, ApiError> {
    let report = state.with_db(|db| load_report(db, report_id)?.ok_or(ApiError::NO_REPORT))?;
    require_system_action(
        state,
        headers,
        &report.system_id,
        SystemAction::ManageReports,
    )
    .await?;
    create_version(
        state,
        VersionedEntityType::Report,
        report_id,
        serde_json::to_value(report)?,
    )
}

/// Lists explicit immutable versions for one Report after view authorization.
pub(crate) async fn list_report_versions(
    state: &AppState,
    headers: &HeaderMap,
    report_id: &str,
) -> Result<Vec<EntityVersion>, ApiError> {
    let report = state.with_db(|db| load_report(db, report_id)?.ok_or(ApiError::NO_REPORT))?;
    require_system_action(state, headers, &report.system_id, SystemAction::ViewReport).await?;
    state.with_db(|db| load_entity_versions(db, VersionedEntityType::Report, report_id))
}
