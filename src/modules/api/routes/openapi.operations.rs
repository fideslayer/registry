use super::RestOperation;

/// Returns all mounted REST operations that must appear in `OpenAPI`.
#[must_use]
pub fn documented_rest_operations() -> Vec<RestOperation> {
    let mut operations = root_rest_operations();
    operations.extend(product_rest_operations("/api/v1"));
    operations
}

/// Builds root-level REST operations that are not mounted under an API prefix.
fn root_rest_operations() -> Vec<RestOperation> {
    vec![
        RestOperation {
            method: "get",
            path: "/health".to_string(),
            summary: "Check product API health",
            tag: "health",
        },
        RestOperation {
            method: "post",
            path: "/mcp".to_string(),
            summary: "Call product MCP JSON-RPC endpoint",
            tag: "mcp",
        },
        RestOperation {
            method: "get",
            path: "/artifacts/{path}".to_string(),
            summary: "Download a recorded run artifact",
            tag: "artifacts",
        },
    ]
}

/// Builds canonical versioned product REST operations.
fn product_rest_operations(prefix: &'static str) -> Vec<RestOperation> {
    product_operation_templates()
        .into_iter()
        .map(|(method, path, summary, tag)| RestOperation {
            method,
            path: format!("{prefix}{path}"),
            summary,
            tag,
        })
        .collect()
}

/// Returns product route templates before API prefixes are applied.
#[expect(
    clippy::too_many_lines,
    reason = "complete REST route inventory is easier to audit as one table"
)]
const fn product_operation_templates(
) -> [(&'static str, &'static str, &'static str, &'static str); 50] {
    [
        (
            "get",
            "/workspaces",
            "List authorized Workspaces",
            "workspaces",
        ),
        ("post", "/workspaces", "Create a Workspace", "workspaces"),
        (
            "get",
            "/workspaces/{workspace_id}",
            "Read an authorized Workspace",
            "workspaces",
        ),
        (
            "patch",
            "/workspaces/{workspace_id}",
            "Update an authorized Workspace",
            "workspaces",
        ),
        (
            "post",
            "/workspaces/{workspace_id}/archive",
            "Archive an authorized Workspace",
            "workspaces",
        ),
        ("get", "/systems", "List authorized Systems", "systems"),
        ("post", "/systems", "Create a System", "systems"),
        (
            "get",
            "/systems/{system_id}",
            "Read an authorized System",
            "systems",
        ),
        (
            "put",
            "/systems/{system_id}",
            "Update an authorized System",
            "systems",
        ),
        (
            "delete",
            "/systems/{system_id}",
            "Delete an authorized System",
            "systems",
        ),
        ("get", "/flows", "List flows", "flows"),
        ("post", "/flows", "Create a flow", "flows"),
        (
            "get",
            "/reports",
            "List System-owned report templates",
            "reports",
        ),
        (
            "post",
            "/reports",
            "Create a System-owned report template",
            "reports",
        ),
        (
            "get",
            "/reports/{report_id}",
            "Read an authorized report template",
            "reports",
        ),
        (
            "put",
            "/reports/{report_id}",
            "Update an authorized report template",
            "reports",
        ),
        (
            "delete",
            "/reports/{report_id}",
            "Soft-delete an authorized report template",
            "reports",
        ),
        (
            "get",
            "/flows/{flow_id}",
            "Read an authorized Flow",
            "flows",
        ),
        (
            "put",
            "/flows/{flow_id}",
            "Update an authorized Flow",
            "flows",
        ),
        (
            "get",
            "/validations",
            "List legacy Release Check aliases",
            "validations",
        ),
        (
            "post",
            "/validations",
            "Create a legacy Release Check alias",
            "validations",
        ),
        ("get", "/validations", "List validations", "validations"),
        ("post", "/validations", "Create a validation", "validations"),
        (
            "post",
            "/validations/start",
            "Start a grouped validation",
            "validations",
        ),
        (
            "get",
            "/settings/environments",
            "Get environment settings",
            "settings",
        ),
        (
            "put",
            "/settings/environments",
            "Update environment settings",
            "settings",
        ),
        (
            "get",
            "/token-attribute-profile",
            "Get the signed-in user's User Custom Agent capability profile",
            "token-access",
        ),
        (
            "put",
            "/token-attribute-profile",
            "Update the signed-in user's User Custom Agent capability profile",
            "token-access",
        ),
        (
            "get",
            "/systems/{system_id}/members",
            "List system members",
            "systems",
        ),
        (
            "get",
            "/systems/{system_id}/schedules",
            "List system schedules",
            "schedules",
        ),
        (
            "post",
            "/systems/{system_id}/schedules",
            "Create a system schedule",
            "schedules",
        ),
        (
            "put",
            "/systems/{system_id}/members/{user_id}",
            "Upsert a system member",
            "systems",
        ),
        (
            "delete",
            "/systems/{system_id}/members/{user_id}",
            "Remove a system member",
            "systems",
        ),
        ("get", "/schedules", "List schedules", "schedules"),
        ("post", "/schedules", "Create a schedule", "schedules"),
        (
            "post",
            "/schedules/{schedule_id}/pause",
            "Pause a schedule",
            "schedules",
        ),
        (
            "post",
            "/schedules/{schedule_id}/resume",
            "Resume a schedule",
            "schedules",
        ),
        ("get", "/runs", "List runs", "runs"),
        ("post", "/runs", "Create a Run", "runs"),
        ("get", "/runs/{run_id}", "Read a Run", "runs"),
        (
            "put",
            "/runs/{run_id}",
            "Update a Run's human review",
            "runs",
        ),
        ("delete", "/runs/{run_id}", "Soft-delete a Run", "runs"),
        (
            "post",
            "/runs/{run_id}/execute",
            "Execute a ready Run with an explicit local configuration",
            "runs",
        ),
        (
            "post",
            "/runs/start",
            "Start a grouped validation through the legacy run alias",
            "runs",
        ),
        (
            "post",
            "/runs/{flow_id}/start",
            "Start a single flow run",
            "runs",
        ),
        (
            "get",
            "/runs/{run_id}/evidence",
            "Get run evidence",
            "evidence",
        ),
        ("post", "/runs/{run_id}/stop", "Stop a run", "runs"),
        ("post", "/runs/{run_id}/review", "Review a run", "reviews"),
        ("post", "/runs/{run_id}/archive", "Archive a run", "runs"),
        (
            "post",
            "/runs/{run_id}/unarchive",
            "Unarchive a run",
            "runs",
        ),
    ]
}
