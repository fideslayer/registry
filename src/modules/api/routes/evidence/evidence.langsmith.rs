use serde_json::Value;

use super::AppState;

#[path = "evidence.langsmith.root_runs.rs"]
/// Provides `LangSmith` root-run queries.
mod root_runs;
#[path = "evidence.langsmith.run_match.rs"]
/// Provides `LangSmith` root-run matching.
mod run_match;
#[path = "evidence.langsmith.session.rs"]
/// Provides `LangSmith` session lookups.
mod session;
#[cfg(test)]
#[path = "evidence.langsmith.tests.rs"]
mod tests;
#[path = "evidence.langsmith.url.rs"]
/// Provides `LangSmith` URL construction.
mod url;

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
    langsmith["url"] = Value::String(url::langsmith_app_url(base_url, &app_path));
    Some(langsmith)
}

/// Fetch langsmith trace app path operation for the product API server.
async fn fetch_langsmith_trace_app_path(
    state: &AppState,
    project: &str,
    run_id: &str,
) -> Result<Option<String>, reqwest::Error> {
    let Some(api_key) = state.settings.langsmith_api_key.as_deref() else {
        return Ok(None);
    };
    let Some(session_id) = session::fetch_session_id(state, project, api_key).await? else {
        return Ok(None);
    };
    let runs = root_runs::fetch_root_runs(state, &session_id, api_key).await?;
    Ok(run_match::matching_app_path(&runs, run_id))
}

/// Is langsmith trace url operation for the product API server.
pub(crate) fn is_langsmith_trace_url(url: &str) -> bool {
    url.contains("/r/") || url.contains("/traces/")
}
