use serde_json::{json, Value};

/// Lists the required arguments of the System-family MCP tools.
pub(super) fn required(name: &str) -> Vec<&'static str> {
    match name {
        "get_system" | "get_system_github_repository" | "unlink_system_github_repository"
        | "list_system_members" | "delete_system" => vec!["system_id"],
        "update_system" => vec!["system_id", "name"],
        "create_system" => vec!["name", "workspace_id"],
        "get_pr_validation" => vec!["system_id"],
        "get_not_applicable" => vec!["system_id", "pr_number", "sha"],
        "record_not_applicable" => vec!["system_id", "pr_number", "head_sha", "reason"],
        "link_system_github_repository" => vec!["system_id", "repository_id", "repository"],
        "upsert_system_member" => vec!["system_id", "user_id", "role"],
        "remove_system_member" => vec!["system_id", "user_id"],
        _ => Vec::new(),
    }
}

/// Lists the argument properties of the System-family MCP tools.
pub(super) fn properties(name: &str) -> Value {
    match name {
        "list_systems" => json!({ "workspace_id": { "type": "string" } }),
        "get_pr_validation" => json!({ "system_id": { "type": "string" }, "sha": { "type": "string" } }),
        "get_not_applicable" => json!({
            "system_id": { "type": "string" },
            "pr_number": { "type": "integer", "minimum": 1 },
            "sha": { "type": "string", "pattern": "^[0-9a-f]{40}$" }
        }),
        "record_not_applicable" => json!({
            "system_id": { "type": "string" },
            "pr_number": { "type": "integer", "minimum": 1 },
            "head_sha": { "type": "string", "pattern": "^[0-9a-f]{40}$" },
            "reason": { "type": "string" }
        }),
        "create_system" => json!({
            "name": { "type": "string" },
            "workspace_id": { "type": "string" },
            "approval_scope": { "type": "string", "enum": ["head_commit", "pull_request"] }
        }),
        "get_system" | "get_system_github_repository" | "unlink_system_github_repository"
        | "list_system_members" | "delete_system" => json!({ "system_id": { "type": "string" } }),
        "remove_system_member" => json!({
            "system_id": { "type": "string" },
            "user_id": { "type": "string" }
        }),
        "update_system" => json!({
            "system_id": { "type": "string" },
            "name": { "type": "string" },
            "pr_gate_enforcement": { "type": "boolean", "description": "false approves every pull request without a run." },
            "pr_gate_approval": { "type": "string", "enum": ["agent_result"] },
            "approval_scope": { "type": "string", "enum": ["head_commit", "pull_request"] }
        }),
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
        _ => json!({}),
    }
}
