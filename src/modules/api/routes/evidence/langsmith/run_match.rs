use serde_json::Value;

/// Select the app path for the `LangSmith` root run matching a Registry run.
pub(super) fn matching_app_path(runs: &Value, run_id: &str) -> Option<String> {
    runs.as_array()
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
        .map(ToString::to_string)
}
