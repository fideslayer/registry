use serde_json::Value;

use super::super::AppState;

/// Fetch root `LangSmith` runs for a session, newest first.
pub(super) async fn fetch_root_runs(
    state: &AppState,
    session_id: &str,
    api_key: &str,
) -> Result<Value, reqwest::Error> {
    let runs_url = format!("{}/runs/query", state.settings.langsmith_api_url);
    let body = serde_json::json!({
        "session": [session_id],
        "is_root": true,
        "select": ["app_path", "id", "trace_id", "start_time", "extra"],
        "limit": 20,
        "order": "desc"
    });
    state
        .client
        .post(runs_url)
        .header("x-api-key", api_key)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}
