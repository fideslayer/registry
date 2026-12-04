use sea_query::{Alias, Expr, ExprTrait, OnConflict, Order, Query};

use crate::modules::api::service::{ApiError, Report};

use super::{json_insert, load_json, load_optional_json, REPORTS};

/// Parses the persisted Report System identifier as a native UUID.
fn report_system_uuid(report: &Report) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(&report.system_id)
        .map_err(|_error| ApiError::BadRequest("system_id must be a UUID".to_string()))
}

/// Loads active report templates in newest-first order.
pub(crate) fn load_reports(db: &mut postgres::Client) -> Result<Vec<Report>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(REPORTS))
            .and_where(Expr::col(Alias::new("deleted_at")).is_null())
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Loads one active report template by identifier.
pub(crate) fn load_report(db: &mut postgres::Client, id: &str) -> Result<Option<Report>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(REPORTS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .and_where(Expr::col(Alias::new("deleted_at")).is_null())
            .to_owned(),
    )
}

/// Saves a report template and its searchable ownership/audit projection.
pub(crate) fn save_report(db: &mut postgres::Client, report: &Report) -> Result<(), ApiError> {
    let system_id = report_system_uuid(report)?;
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(REPORTS))
            .columns([
                Alias::new("id"),
                Alias::new("system_id"),
                Alias::new("data"),
                Alias::new("created_at"),
                Alias::new("updated_at"),
                Alias::new("deleted_at"),
            ])
            .values_panic([
                report.id.clone().into(),
                system_id.into(),
                serde_json::to_string(report)?.into(),
                report.created_at.clone().into(),
                report.updated_at.clone().into(),
                report.deleted_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([
                        Alias::new("system_id"),
                        Alias::new("data"),
                        Alias::new("created_at"),
                        Alias::new("updated_at"),
                        Alias::new("deleted_at"),
                    ])
                    .to_owned(),
            )
            .to_owned(),
    )
}
