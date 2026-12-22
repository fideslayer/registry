use serde_json::Value;

use super::super::AppState;

/// Fetch the `LangSmith` session identifier for a project.
pub(super) async fn fetch_session_id(
    state: &AppState,
    project: &str,
    api_key: &str,
) -> Result<Option<String>, reqwest::Error> {
    let session_url = format!("{}/sessions", state.settings.langsmith_api_url);
    let sessions: Value = state
        .client
        .get(session_url)
        .query(&[("name", project)])
        .header("x-api-key", api_key)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(sessions
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
        .map(ToString::to_string))
}
