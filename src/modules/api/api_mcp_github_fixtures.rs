use super::system_delete_test_support::{fixture, SYSTEM_ID};

const GITHUB_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

type GithubColumns = (Option<String>, Option<String>, Option<i64>, Option<String>);

fn github_flow() -> Flow {
    Flow {
        system_id: Some(SYSTEM_ID.to_string()),
        id: "mcp-github-flow".to_string(),
        name: "Checkout".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    }
}

fn github_args(head_sha: &str) -> Value {
    serde_json::json!({
        "flow_id": "mcp-github-flow",
        "github": {
            "repository_id": "123",
            "repository": "owner/name",
            "pr_number": 7,
            "head_sha": head_sha,
        }
    })
}
