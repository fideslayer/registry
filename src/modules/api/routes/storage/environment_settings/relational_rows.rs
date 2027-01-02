use sea_query::{Alias, Expr, ExprTrait, JoinType, Order, Query};

use crate::modules::api::service::{ApiError, DeploymentEnvironment, EnvironmentRef};

/// The serde error for a stored environment key that does not parse. It holds no key content.
fn stored_key_error() -> ApiError {
    ApiError::Serde(<serde_json::Error as serde::de::Error>::custom("stored environment key"))
}

/// Loads and projects relational environment rows into API environments.
pub(super) fn load_relational_environments(
    db: &mut postgres::Client,
    workspace_id: &str,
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
            .and_where(Expr::col((Alias::new("systems"), Alias::new("workspace_id"))).eq(workspace_id))
            .and_where(Expr::col((Alias::new("systems"), Alias::new("deleted_at"))).is_null())
            .order_by((Alias::new("environments"), Alias::new("system_id")), Order::Asc)
            .order_by(
                (Alias::new("environments"), Alias::new("environment_key")),
                Order::Asc,
            )
            .to_owned(),
        |row| Ok((row.try_get(0)?, row.try_get(1)?, row.try_get(2)?, row.try_get(3)?)),
    )?;
    let mut environments = rows
        .into_iter()
        .map(|(key, system_id, system_name, prompt)| {
            Ok(DeploymentEnvironment {
                reference: EnvironmentRef::parse(system_id.to_string(), key)
                    .map_err(|_stored_error| stored_key_error())?,
                system_name: Some(system_name),
                prompt,
            })
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    environments.extend(load_shared_environments(db, workspace_id)?);
    Ok(environments)
}

/// Loads one workspace's shared default environments, which carry no owning System.
fn load_shared_environments(
    db: &mut postgres::Client,
    workspace_id: &str,
) -> Result<Vec<DeploymentEnvironment>, ApiError> {
    let rows: Vec<(String, String)> = crate::modules::api::query::query_map(
        db,
        Query::select()
            .columns([Alias::new("environment_key"), Alias::new("initial_prompt")])
            .from(Alias::new("shared_environments"))
            .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
            .order_by(Alias::new("environment_key"), Order::Asc)
            .to_owned(),
        |row| Ok((row.try_get(0)?, row.try_get(1)?)),
    )?;
    rows.into_iter()
        .map(|(key, prompt)| {
            Ok(DeploymentEnvironment {
                reference: EnvironmentRef::parse_scoped(None, key)
                    .map_err(|_stored_error| stored_key_error())?,
                system_name: None,
                prompt,
            })
        })
        .collect()
}
