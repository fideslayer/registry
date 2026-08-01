use super::{
    load_environment_settings, save_environment_settings, ApiError, AppState, Arc,
    EnvironmentSettings, Json, State,
};
use crate::modules::api::service::flows_route_service::access_policy::{
    can_access_system, SystemAccessPolicy, SystemAction, SystemPrincipal,
};

/// Loads predefined system environment settings.
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(load_environment_settings(&db)?))
}

/// Replaces predefined system environment settings.
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    let normalized = validate_environment_settings(settings)?;
    let db = state.lock_db()?;
    save_environment_settings(&db, &normalized)?;
    Ok(Json(normalized))
}

/// Validates and normalizes environment settings before persistence.
pub(crate) fn validate_environment_settings(
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let mut errors = Vec::new();
    let mut environments = std::collections::BTreeMap::new();

    for (key, environment) in settings.environments {
        let key = key.trim().to_string();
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
        if initial_prompt.is_empty() {
            errors.push("initial_prompt is required".to_string());
        }
        if key.is_empty() || initial_prompt.is_empty() {
            continue;
        }
        let environment = super::FlowEnvironment {
            system_name,
            site_url,
            initial_prompt,
            runtime: super::EnvironmentRuntime::Kubernetes,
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
