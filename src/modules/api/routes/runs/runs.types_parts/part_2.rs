#[derive(Debug, Clone, Serialize, Deserialize)]
/// Stored run data used by the product API server.
pub struct StoredRun {
    #[serde(flatten)]
    /// Run value for this API data type.
    pub(crate) run: Run,
    /// Manager current value for this API data type.
    pub(crate) manager_current: Option<Value>,
    /// Manager last result value for this API data type.
    pub(crate) manager_last_result: Option<Value>,
    /// Manager langsmith value for this API data type.
    pub(crate) manager_langsmith: Option<Value>,
    #[serde(default)]
    /// Adapter-owned trace identifier for the run.
    pub(crate) trace_id: Option<String>,
    #[serde(default)]
    /// W3C traceparent propagated from the adapter into the harness.
    pub(crate) traceparent: Option<String>,
    #[serde(default)]
    /// Harness job identifier correlated by the adapter.
    pub(crate) harness_job_id: Option<String>,
    #[serde(default)]
    /// Merged child-agent results reported by the runtime harness.
    pub(crate) child_results: Option<Value>,
}

/// Deserialize agent result operation for the product API server.
fn deserialize_agent_result<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.and_then(|value| match value {
        Value::Number(number) => number
            .as_f64()
            .filter(|score| (0.0..=1.0).contains(score) && score.is_finite()),
        Value::String(status) if status == "pass" => Some(1.0),
        Value::String(status) if status == "failed" => Some(0.0),
        _ => None,
    }))
}
