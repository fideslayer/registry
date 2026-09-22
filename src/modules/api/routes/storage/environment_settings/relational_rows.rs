use sea_query::{Alias, Expr, ExprTrait, JoinType, Order, Query};

use crate::modules::api::service::{ApiError, DeploymentEnvironment, EnvironmentRef};

/// Loads and projects relational environment rows into API environments.
pub(super) fn load_relational_environments(
    db: &mut postgres::Client,
) -> Result<Vec<DeploymentEnvironment>, ApiError> {
    let rows: Vec<(String, uuid::Uuid, String, String)> = crate::modules::api::query::query_map(
        db,
        Query::select()
            .columns([
                (Alias::new("environments"), Alias::new("environment_key")),
                (Alias::new("environments"), Alias::new("system_id")),
                (Alias::new("systems"), Alias::new("name")),
                (Alias::new("environments"), Alias::new("initial_prompt")),
            ])
            .from(Alias::new("environments"))
            .join(
                JoinType::InnerJoin,
                Alias::new("systems"),
                Expr::col((Alias::new("systems"), Alias::new("id")))
                    .equals((Alias::new("environments"), Alias::new("system_id"))),
            )
            .and_where(Expr::col((Alias::new("systems"), Alias::new("deleted_at"))).is_null())
            .order_by((Alias::new("environments"), Alias::new("system_id")), Order::Asc)
            .order_by(
                (Alias::new("environments"), Alias::new("environment_key")),
                Order::Asc,
            )
            .to_owned(),
        |row| Ok((row.try_get(0)?, row.try_get(1)?, row.try_get(2)?, row.try_get(3)?)),
    )?;
    rows.into_iter()
        .map(|(key, system_id, system_name, prompt)| {
            Ok(DeploymentEnvironment {
                reference: EnvironmentRef::parse(system_id.to_string(), key)
                    .map_err(ApiError::BadRequest)?,
                system_name: Some(system_name),
                prompt,
            })
        })
        .collect()
}
