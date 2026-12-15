/// Read-only MCP tools enabled by default.
pub(super) const READONLY_TOOLS: &[(&str, &str, bool)] = &[
    ("list_flows", "List configured QA flows.", false),
    ("get_flow", "Read one configured QA flow by flow_id.", false),
    ("get_run_status", "Read one run status by run_id.", false),
    ("get_run_report", "Read one run Report by run_id.", false),
    (
        "list_run_evidence",
        "List one run Evidence Bundle artifacts by run_id.",
        false,
    ),
    ("list_systems", "List Systems visible to the caller, optionally by workspace_id.", false),
    ("get_system", "Read one System by system_id.", false),
    ("get_system_github_repository", "Read the GitHub repository linked to a System by system_id.", false),
];

/// Mutating MCP tools enabled only with explicit auth configuration.
pub(crate) const MUTATING_TOOLS: &[(&str, &str, bool)] = &[
    (
        "create_run_for_flow",
        "Create a Run for a Flow by flow_id. Pass github {repository_id, repository, pr_number, head_sha} so the FidesLayer PR check can find this run.",
        true,
    ),
    (
        "record_review_decision",
        "Record a pass, block, or exception review decision for a run.",
        true,
    ),
    ("stop_run", "Stop a running run by run_id.", true),
    (
        "submit_run_result",
        "Submit the per-step result of a local_agent Run by run_id.",
        true,
    ),
    ("link_system_github_repository", "Link a GitHub repository to a System: repository_id and repository (owner/name).", true),
    ("unlink_system_github_repository", "Remove the GitHub repository link of a System by system_id.", true),
    ("list_system_members", "List members of a System by system_id.", false),
    ("upsert_system_member", "Add or change one member of a System: system_id, user_id, role (owner, manager, viewer).", true),
    ("remove_system_member", "Remove one member of a System: system_id, user_id.", true),
    ("get_environment_settings", "Read the environment settings of a workspace: workspace_id.", false),
    ("update_environment_settings", "Replace the environment settings of a workspace: workspace_id and environments.", true),
    ("create_system", "Create a System in a workspace: name, workspace_id, optional approval_scope.", true),
    ("delete_system", "Soft-delete one System by system_id.", true),
    ("get_not_applicable_setting", "Read the workspace not-applicable validation switch: workspace_id.", false),
    ("put_not_applicable_setting", "Turn the workspace not-applicable validation switch on or off (owners only): workspace_id, allow_not_applicable_validation.", true),
    ("get_pr_validation", "Read the PR gate verdict for a System and commit: system_id, optional sha.", false),
    ("get_not_applicable", "Read the recorded not-applicable reason: system_id, pr_number, sha.", false),
    ("record_not_applicable", "Record a not-applicable reason for a PR commit: system_id, pr_number, head_sha, reason (owners turn the workspace switch on first).", true),
    (
        "update_system",
        "Update one System by system_id: name, PR gate enforcement, PR gate rule, and approval scope.",
        true,
    ),
    (
        "retry_run",
        "Start a retry run for the same flow as an existing run.",
        true,
    ),
];
