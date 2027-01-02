use super::orphans_support::Harness;
use reqwest::StatusCode;
use serde_json::Value;

impl Harness {
    /// Gives the Workspace one System row.
    pub(super) fn add(&self, workspace: &str) {
        let id = uuid::Uuid::new_v4();
        self.state.with_db(|db| {
            db.execute("INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, 'S', $2, 'now')", &[&id, &workspace])?;
            Ok(())
        }).expect("seed");
    }

    /// How many System rows the Workspace has.
    pub(super) fn rows(&self, workspace: &str) -> i64 {
        self.state
            .with_db(|db| {
                Ok(db
                    .query_one(
                        "SELECT COUNT(*) FROM systems WHERE workspace_id = $1",
                        &[&workspace],
                    )?
                    .get(0))
            })
            .expect("count")
    }

    /// Posts to the cleanup route with an optional key and body.
    pub(super) async fn call(&self, key: Option<&str>, body: Option<&str>) -> (StatusCode, Value) {
        let mut request =
            reqwest::Client::new().post(format!("{}/admin/orphaned-workspaces", self.base));
        if let Some(key) = key {
            request = request.header("x-mcp-api-key", key);
        }
        if let Some(body) = body {
            request = request
                .header("content-type", "application/json")
                .body(body.to_string());
        }
        let response = request.send().await.unwrap();
        (
            response.status(),
            response.json().await.unwrap_or(Value::Null),
        )
    }
}
