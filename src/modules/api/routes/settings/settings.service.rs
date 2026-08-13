use std::collections::BTreeMap;

use axum::http::HeaderMap;

use super::{
    can_view_system, load_environment_settings, normalized_system_id, require_system_action,
    save_environment_settings, ApiError, AppState, EnvironmentSettings, FlowEnvironment,
};
use crate::modules::api::service::flows_route_service::access_policy::{
    can_access_system, SystemAccessPolicy, SystemAction, SystemPrincipal,
};

/// Lists environment settings visible to the request principal.
pub(crate) async fn visible_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<EnvironmentSettings, ApiError> {
    let settings = {
        let mut db = state.lock_db()?;
        load_environment_settings(&mut db)?
    };
    let mut environments = BTreeMap::new();
    for (key, environment) in settings.environments {
        let system_id = environment_system_id(&key, environment.system_id.as_deref())?;
        if can_view_system(state, headers, &system_id).await? {
            environments.insert(key, environment);
        }
    }
    Ok(EnvironmentSettings { environments })
}

/// Validates, authorizes, and persists replacement environment settings.
pub(crate) async fn replace_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let normalized = validate_environment_settings(settings)?;
    for (key, environment) in &normalized.environments {
        let system_id = environment_system_id(key, environment.system_id.as_deref())?;
        require_system_action(state, headers, &system_id, SystemAction::ManageEnvironments).await?;
    }
    let mut db = state.lock_db()?;
    save_environment_settings(&mut db, &normalized)?;
    Ok(normalized)
}

fn environment_system_id(key: &str, system_id: Option<&str>) -> Result<String, ApiError> {
    normalized_system_id(system_id.unwrap_or(key))
}

/// Validates and normalizes environment settings before persistence.
pub(crate) fn validate_environment_settings(
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let mut errors = Vec::new();
    let mut environments = BTreeMap::new();
    for (key, environment) in settings.environments {
        let key = key.trim().to_string();
        let system_id = environment
            .system_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(normalized_system_id)
            .transpose()?;
        let system_name = environment
            .system_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string);
        let initial_prompt = environment.initial_prompt.trim().to_string();
        let site_url = environment
            .site_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string);
        if key.is_empty() {
            errors.push("environment key is required".to_string());
        }
        if system_id.is_none() {
            errors.push(format!("environment '{key}' requires system_id"));
        }
        if initial_prompt.is_empty() {
            errors.push("initial_prompt is required".to_string());
        }
        if key.is_empty() || initial_prompt.is_empty() {
            continue;
        }
        let environment = FlowEnvironment {
            system_id,
            system_name,
            site_url,
            initial_prompt,
            runtime: environment.runtime,
            access_policy: environment
                .access_policy
                .or_else(|| Some(SystemAccessPolicy::default_for_workspace("default"))),
        };
        let admin = SystemPrincipal::new(
            "policy-validator",
            environment
                .access_policy
                .as_ref()
                .map_or("default", |policy| policy.workspace_id.as_str()),
            [("system_role", "admin")],
        );
        if !can_access_system(&environment, SystemAction::ManageAccess, &admin) {
            errors.push(format!(
                "environment key '{key}' must leave admin manage-access enabled"
            ));
            continue;
        }
        if environments.insert(key.clone(), environment).is_some() {
            errors.push(format!(
                "environment key '{key}' is duplicated after trimming"
            ));
        }
    }
    if errors.is_empty() {
        Ok(EnvironmentSettings { environments })
    } else {
        Err(ApiError::BadRequest(errors.join("; ")))
    }
}
