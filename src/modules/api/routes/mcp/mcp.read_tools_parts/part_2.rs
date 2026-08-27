/// Reads a report after requiring the stronger report action.
fn get_run_report_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    get_run_tool(state, args, principal, SystemAction::ViewReport)
}

/// Lists evidence only after requiring access to the owning System.
fn list_run_evidence_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let stored = state.with_db_mapped(
        |db| {
            let stored = load_run(db, run_id)
                .map_err(|error| api_error(&error))?
                .ok_or_else(|| mcp_error(-32004, "run not found"))?;
            let flow = flow_for_run(db, &stored.run.flow_id)?;
            require_access(db, &flow, principal, SystemAction::ViewSystem)?;
            Ok(stored)
        },
        |error| api_error(&error),
    )?;
    Ok(serde_json::json!({
        "run_id": run_id,
        "artifact_manifest": artifact_manifest(&stored, &[], None)
    }))
}

/// Resolves a run's owning flow without revealing a broken mapping.
fn flow_for_run(db: &mut postgres::Client, flow_id: &str) -> Result<Flow, McpError> {
    load_flow(db, flow_id)
        .map_err(|error| api_error(&error))?
        .ok_or_else(forbidden)
}

/// Enforces a verified gateway principal only when MCP auth is enabled.
fn require_access(
    db: &mut postgres::Client,
    flow: &Flow,
    principal: Option<&GatewayPrincipal>,
    action: SystemAction,
) -> Result<(), McpError> {
    principal.map_or(Ok(()), |principal| {
        require_flow_access(db, flow, principal, action)
    })
}

/// Extracts a required string argument from MCP arguments.
fn arg_str<'json>(args: &'json Value, key: &str) -> Result<&'json str, McpError> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| mcp_error(-32602, &format!("{key} is required")))
}

/// Converts storage failures into MCP responses.
fn api_error(error: &ApiError) -> McpError {
    mcp_error(-32099, &error.to_string())
}

/// Returns a generic authorization failure for missing resource mappings.
fn forbidden() -> McpError {
    mcp_error(-32000, "MCP authorization failed")
}
