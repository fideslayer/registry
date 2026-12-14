use serde_json::json;

use super::McpTool;

#[path = "mcp.tool_contracts.submit_run_result.rs"]
/// Builds the `submit_run_result` MCP tool properties.
mod submit_run_result;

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
        "update_system" => vec!["system_id", "name"],
        "get_system" | "get_system_github_repository" | "unlink_system_github_repository" => vec!["system_id"],
        "link_system_github_repository" => vec!["system_id", "repository_id", "repository"],
        "list_system_members" => vec!["system_id"],
        "upsert_system_member" => vec!["system_id", "user_id", "role"],
        "remove_system_member" => vec!["system_id", "user_id"],
        "record_review_decision" => vec!["run_id", "decision"],
        "submit_run_result" => vec!["run_id", "steps"],
        _ => Vec::new(),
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
        "list_systems" => json!({ "workspace_id": { "type": "string" } }),
        "update_system" => json!({
            "system_id": { "type": "string" },
            "name": { "type": "string" },
            "pr_gate_enforcement": { "type": "boolean", "description": "false approves every pull request without a run." },
            "pr_gate_approval": { "type": "string", "enum": ["agent_result"] },
            "approval_scope": { "type": "string", "enum": ["head_commit", "pull_request"] }
        }),
        "get_system" | "get_system_github_repository" | "unlink_system_github_repository" => json!({ "system_id": { "type": "string" } }),
        "link_system_github_repository" => json!({
            "system_id": { "type": "string" },
            "repository_id": { "type": "string", "pattern": "^[1-9][0-9]{0,19}$" },
            "repository": { "type": "string", "pattern": "^[A-Za-z0-9-]{1,39}/[A-Za-z0-9._-]{1,100}$" }
        }),

        "upsert_system_member" => json!({
            "system_id": { "type": "string" },
            "user_id": { "type": "string" },
            "role": { "type": "string", "enum": ["owner", "manager", "viewer"] }
        }),
        "remove_system_member" => json!({
            "system_id": { "type": "string" },
            "user_id": { "type": "string" }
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
