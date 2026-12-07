use postgres::Client;
use sea_query::{Alias, Expr, ExprTrait, OnConflict, Query};

use crate::modules::api::{query::execute, service::ApiError};

use super::{storage::parsed_system_id, SystemMember};

/// `PostgreSQL` table storing System membership rows.
const SYSTEM_MEMBERS: &str = "system_members";

/// Saves or replaces one System membership row in the database worker.
pub(super) fn save_system_member_in_worker(db: &mut Client, member: &SystemMember) -> Result<(), ApiError> {
    let system_id = parsed_system_id(&member.system_id)?;
    execute(
        db,
        Query::insert()
            .into_table(Alias::new(SYSTEM_MEMBERS))
            .columns([Alias::new("system_id"), Alias::new("user_id"), Alias::new("role"), Alias::new("created_at")])
            .values_panic([
                system_id.into(),
                member.user_id.clone().into(),
                serde_json::to_string(&member.role)?.into(),
                crate::modules::api::clock::now_rfc3339().into(),
            ])
            .on_conflict(OnConflict::columns([Alias::new("system_id"), Alias::new("user_id")]).update_column(Alias::new("role")).to_owned())
            .to_owned(),
    )?;
    Ok(())
}

/// Deletes one System membership row in the database worker.
pub(super) fn delete_system_member_in_worker(db: &mut Client, system_id: &str, user_id: &str) -> Result<(), ApiError> {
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
