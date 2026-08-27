/// Builds the JSON Schema for one `FidesLayer` MCP tool.
fn input_schema(name: &str) -> serde_json::Value {
    let required = match name {
        "get_run_report" | "get_run_status" | "list_run_evidence" | "stop_run" | "retry_run" => {
            vec!["run_id"]
        }
        "get_flow" | "create_run_for_flow" => vec!["flow_id"],
        "record_review_decision" => vec!["run_id", "decision"],
        _ => Vec::new(),
    };
    let properties = match name {
        "get_flow" | "create_run_for_flow" => json!({ "flow_id": { "type": "string" } }),
        "get_run_report" | "get_run_status" | "list_run_evidence" | "stop_run" | "retry_run" => {
            json!({ "run_id": { "type": "string" } })
        }
        "record_review_decision" => json!({
            "run_id": { "type": "string" },
            "decision": { "type": "string", "enum": ["pass", "block", "exception"] },
            "note": { "type": "string" }
        }),
        _ => json!({}),
    };
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}

/// Returns enabled centralized MCP tool names.
#[cfg(test)]
pub(crate) fn mcp_tool_names(settings: &Settings) -> Vec<&'static str> {
    mcp_tools(settings)
        .into_iter()
        .map(|tool| tool.name)
        .collect()
}

/// Returns whether an enabled MCP tool mutates product state.
pub(crate) fn mcp_tool_is_mutating(settings: &Settings, tool_name: &str) -> Option<bool> {
    mcp_tools(settings)
        .into_iter()
        .find(|tool| tool.name == tool_name)
        .map(|tool| tool.mutating)
}
