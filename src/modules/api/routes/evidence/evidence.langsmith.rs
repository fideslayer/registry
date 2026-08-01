use serde_json::Value;

use super::AppState;

/// Enrich langsmith trace url operation for the product API server.
pub(crate) async fn enrich_langsmith_trace_url(
    state: &AppState,
    langsmith: Option<Value>,
    run_id: &str,
) -> Option<Value> {
    let mut langsmith = langsmith?;
    let has_trace_url = langsmith
        .get("url")
        .and_then(Value::as_str)
        .is_some_and(is_langsmith_trace_url);
    if has_trace_url {
        return Some(langsmith);
    }

    let project = langsmith.get("project")?.as_str()?;
    let Some(app_path) = fetch_langsmith_trace_app_path(state, project, run_id)
        .await
        .ok()
        .flatten()
    else {
        return Some(langsmith);
    };
    let base_url = langsmith
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .unwrap_or("https://smith.langchain.com/");
    langsmith["url"] = Value::String(langsmith_app_url(base_url, &app_path));
    Some(langsmith)
}

/// Fetch langsmith trace app path operation for the product API server.
async fn fetch_langsmith_trace_app_path(
    state: &AppState,
    project: &str,
    run_id: &str,
) -> Result<Option<String>, reqwest::Error> {
    let Some(api_key) = &state.settings.langsmith_api_key else {
        return Ok(None);
    };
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
    let Some(session_id) = sessions
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
    else {
        return Ok(None);
    };

    let runs_url = format!("{}/runs/query", state.settings.langsmith_api_url);
    let body = serde_json::json!({
        "session": [session_id],
        "is_root": true,
        "select": ["app_path", "id", "trace_id", "start_time", "extra"],
        "limit": 20,
        "order": "desc"
    });
    let runs: Value = state
        .client
        .post(runs_url)
        .header("x-api-key", api_key)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(runs
        .as_array()
        .or_else(|| runs.get("runs").and_then(Value::as_array))
        .and_then(|items| {
            items.iter().find(|item| {
                item.get("extra")
                    .and_then(|extra| extra.get("metadata"))
                    .and_then(|metadata| metadata.get("fideslayer_run_id"))
                    .and_then(Value::as_str)
                    == Some(run_id)
            })
        })
        .and_then(|item| item.get("app_path"))
        .and_then(Value::as_str)
        .map(ToString::to_string))
}

/// Langsmith app url operation for the product API server.
fn langsmith_app_url(base_url: &str, app_path: &str) -> String {
    if app_path.starts_with("http://") || app_path.starts_with("https://") {
        return app_path.to_string();
    }
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        app_path.trim_start_matches('/')
    )
}

/// Is langsmith trace url operation for the product API server.
pub(crate) fn is_langsmith_trace_url(url: &str) -> bool {
    url.contains("/r/") || url.contains("/traces/")
}
