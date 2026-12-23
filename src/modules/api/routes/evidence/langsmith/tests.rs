use super::is_langsmith_trace_url;

#[test]
fn recognizes_both_supported_trace_url_shapes() {
    assert!(is_langsmith_trace_url("https://smith.langchain.com/r/trace-id"));
    assert!(is_langsmith_trace_url(
        "https://smith.langchain.com/traces/trace-id"
    ));
}

#[test]
fn rejects_project_urls_without_a_trace_path() {
    assert!(!is_langsmith_trace_url("https://smith.langchain.com/o/default"));
}
