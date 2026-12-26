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
];

/// Mutating MCP tools enabled only with explicit auth configuration.
pub(crate) const MUTATING_TOOLS: &[(&str, &str, bool)] = &[
    (
        "create_run_for_flow",
        "Create a Run for a Flow by flow_id. Pass github {repository_id, repository, pr_number, head_sha, pr_title?} so the FidesLayer PR check can find this run.",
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
        "Submit the per-step result of a local_agent Run by run_id. Plan the artifacts first (set_run_plan `artifacts`; for a UI flow, a video of the whole flow). Then upload each file with POST /api/v1/runs/{run_id}/artifacts (JSON: kind screenshot|video|build_log|test_summary, name = the planned title, content_type, data_base64; video is video/webm or video/mp4 up to 23 MiB, other files 5 MiB), cite the returned url in the planned step's evidence and list its kind in that step's evidence_kinds. A result that lacks a planned artifact is refused. Optional usage: {tool_calls, tokens} self-reported counts, zero or more; send it so the run shows its usage.",
        true,
    ),
    (
        "retry_run",
        "Start a retry run for the same flow as an existing run.",
        true,
    ),
];
