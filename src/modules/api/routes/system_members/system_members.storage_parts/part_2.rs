/// Deletes one System membership row.
pub(crate) fn delete_system_member(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
) -> Result<(), ApiError> {
    run_db(|| delete_system_member_in_worker(db, system_id, user_id))
}

/// Performs the `delete_system_member_in_worker` internal operation.
fn delete_system_member_in_worker(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
) -> Result<(), ApiError> {
    let system_id = parsed_system_id(system_id)?;
    execute(
        db,
        Query::delete()
            .from_table(Alias::new(SYSTEM_MEMBERS))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .and_where(Expr::col(Alias::new("user_id")).eq(user_id))
            .to_owned(),
    )?;
    Ok(())
}

/// Counts members for a System.
pub(crate) fn count_system_members(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    run_db(|| count_system_members_in_worker(db, system_id))
}

/// Performs the `count_system_members_in_worker` internal operation.
fn count_system_members_in_worker(db: &mut Client, system_id: &str) -> Result<u64, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    let count: i64 = query_optional(
        db,
        Query::select()
            .expr(Expr::col(Alias::new("user_id")).count())
            .from(Alias::new(SYSTEM_MEMBERS))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .to_owned(),
        |row| row.try_get(0),
    )?
    .unwrap_or_default();
    u64::try_from(count)
        .map_err(|_error| ApiError::Configuration("member count was negative".to_string()))
}

/// Authorizes one user for a System action from persisted membership state.
pub(crate) fn authorize_system_member(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    run_db(|| authorize_system_member_in_worker(db, system_id, user_id, action))
}

/// Performs the `authorize_system_member_in_worker` internal operation.
fn authorize_system_member_in_worker(
    db: &mut Client,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let system_id = parsed_system_id(system_id)?;
    let role_json = query_optional(
        db,
        Query::select()
            .column(Alias::new("role"))
            .from(Alias::new(SYSTEM_MEMBERS))
            .and_where(Expr::col(Alias::new("system_id")).eq(system_id))
            .and_where(Expr::col(Alias::new("user_id")).eq(user_id))
            .to_owned(),
        |row| row.try_get::<_, String>(0),
    )?;
    let Some(role_json) = role_json else {
        return Ok(false);
    };
    let role = serde_json::from_str::<super::SystemMemberRole>(&role_json)?;
    Ok(role.allows(action))
}

/// Performs the `parsed_system_id` internal operation.
fn parsed_system_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(&normalized_system_id(value)?)
        .map_err(|_error| ApiError::BadRequest("system_id must be a UUID".to_string()))
}

/// Performs the `system_id_as_text` internal operation.
fn system_id_as_text() -> sea_query::SimpleExpr {
    Expr::col(Alias::new("system_id")).cast_as(Alias::new("text"))
}
