use serde_json::json;

use super::McpTool;

#[path = "mcp.tool_contracts.submit_run_result.rs"]
/// Builds the `submit_run_result` MCP tool properties.
mod submit_run_result;

#[path = "systems/mcp.tool_contracts.systems.rs"]
/// Builds the System-family MCP tool arguments.
mod systems;

/// Builds one MCP tool descriptor with the arguments used by its dispatcher.
pub(crate) fn mcp_tool_contract(
    name: &'static str,
    description: &'static str,
    mutating: bool,
) -> McpTool {
    McpTool {
        name,
        description,
        input_schema: input_schema(name),
        mutating,
    }
}

/// Builds the JSON Schema for one `FidesLayer` MCP tool.
fn input_schema(name: &str) -> serde_json::Value {
    let required = match name {
        "get_run_report" | "get_run_status" | "list_run_evidence" | "stop_run" | "retry_run" => {
            vec!["run_id"]
        }
        "get_flow" | "create_run_for_flow" => vec!["flow_id"],
        "record_review_decision" => vec!["run_id", "decision"],
        "submit_run_result" => vec!["run_id", "steps"],
        "get_environment_settings" | "update_environment_settings" | "get_not_applicable_setting" => vec!["workspace_id"],
        "put_not_applicable_setting" => vec!["workspace_id", "allow_not_applicable_validation"],
        _ => systems::required(name),
    };
    let properties = match name {
        "get_flow" => json!({ "flow_id": { "type": "string" } }),
        "create_run_for_flow" => json!({
            "flow_id": { "type": "string" },
            "github": {
                "type": "object",
                "description": "Optional GitHub pull request context recorded on the Run.",
                "properties": {
                    "repository_id": { "type": "string", "description": "Numeric GitHub repository id.", "pattern": "^[1-9][0-9]{0,19}$" },
                    "repository": { "type": "string", "description": "Repository in owner/name form.", "pattern": "^[A-Za-z0-9-]{1,39}/[A-Za-z0-9._-]{1,100}$" },
                    "pr_number": { "type": "integer", "minimum": 1, "maximum": i64::MAX },
                    "head_sha": { "type": "string", "pattern": "^[0-9a-f]{40}$" }
                },
                "required": ["repository_id", "repository", "pr_number", "head_sha"]
            }
        }),
        "get_run_report" | "get_run_status" | "list_run_evidence" | "stop_run" | "retry_run" => {
            json!({ "run_id": { "type": "string" } })
        }
        "record_review_decision" => json!({
            "run_id": { "type": "string" },
            "decision": { "type": "string", "enum": ["pass", "block", "exception"] },
            "note": { "type": "string" }
        }),
        "submit_run_result" => submit_run_result::properties(),
        "get_environment_settings" | "get_not_applicable_setting" => json!({ "workspace_id": { "type": "string" } }),
        "put_not_applicable_setting" => json!({
            "workspace_id": { "type": "string" },
            "allow_not_applicable_validation": { "type": "boolean" }
        }),
        "update_environment_settings" => json!({
            "workspace_id": { "type": "string" },
            "environments": { "type": "array", "description": "Environment entries: reference {system_id, key}, system_name, prompt." }
        }),
        _ => systems::properties(name),
    };
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}
