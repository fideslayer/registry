/// Content type for operation for the product API server.
fn content_type_for(path: &Path) -> Option<&'static str> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => Some("text/html; charset=utf-8"),
        Some("json") => Some("application/json"),
        Some("jsonl") => Some("application/x-ndjson"),
        Some("zip") => Some("application/zip"),
        Some("log" | "txt") => Some("text/plain; charset=utf-8"),
        Some("png") => Some("image/png"),
        Some("jpg" | "jpeg") => Some("image/jpeg"),
        Some("webm") => Some("video/webm"),
        _ => None,
    }
}
