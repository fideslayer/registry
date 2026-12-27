/// Loads all flows ordered by creation time.
pub(crate) fn load_flows(db: &mut postgres::Client) -> Result<Vec<Flow>, ApiError> {
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(FLOWS))
            .order_by(Alias::new("created_at"), Order::Desc)
            .to_owned(),
    )
}

/// Loads one flow by identifier.
pub(crate) fn load_flow(db: &mut postgres::Client, id: &str) -> Result<Option<Flow>, ApiError> {
    load_optional_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(FLOWS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )
}

/// Loads the flows with these identifiers in one query. Unknown identifiers are left out.
pub(crate) fn load_flows_by_ids(
    db: &mut postgres::Client,
    ids: &[String],
) -> Result<Vec<Flow>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    load_json(
        db,
        Query::select()
            .column(Alias::new("data"))
            .from(Alias::new(FLOWS))
            .and_where(Expr::col(Alias::new("id")).is_in(ids.to_vec()))
            .to_owned(),
    )
}

/// Saves one flow with an upsert.
pub(crate) fn save_flow(db: &mut postgres::Client, flow: &Flow) -> Result<(), ApiError> {
    json_insert(
        db,
        Query::insert()
            .into_table(Alias::new(FLOWS))
            .columns([
                Alias::new("id"),
                Alias::new("data"),
                Alias::new("created_at"),
            ])
            .values_panic([
                flow.id.clone().into(),
                serde_json::to_string(flow)?.into(),
                flow.created_at.clone().into(),
            ])
            .on_conflict(
                OnConflict::column(Alias::new("id"))
                    .update_columns([Alias::new("data"), Alias::new("created_at")])
                    .to_owned(),
            )
            .to_owned(),
    )
}

/// Reports whether any Run, including a soft-deleted one, still references the flow.
pub(crate) fn flow_has_runs(db: &mut postgres::Client, id: &str) -> Result<bool, ApiError> {
    Ok(!crate::modules::api::query::query_map(
        db,
        Query::select()
            .column(Alias::new("id"))
            .from(Alias::new(RUNS))
            .and_where(Expr::col(Alias::new("flow_id")).eq(id))
            .limit(1)
            .to_owned(),
        |row| row.try_get::<_, String>(0),
    )?
    .is_empty())
}

/// Removes one flow by identifier and reports whether a row existed.
pub(crate) fn delete_flow(db: &mut postgres::Client, id: &str) -> Result<bool, ApiError> {
    Ok(crate::modules::api::query::execute(
        db,
        Query::delete()
            .from_table(Alias::new(FLOWS))
            .and_where(Expr::col(Alias::new("id")).eq(id))
            .to_owned(),
    )? > 0)
}
