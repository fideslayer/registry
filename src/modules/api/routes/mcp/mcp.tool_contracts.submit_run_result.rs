use serde_json::{json, Value};

/// Returns the `properties` object for the `submit_run_result` MCP tool.
pub(super) fn properties() -> Value {
    json!({
        "run_id": { "type": "string" },
        "steps": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "key": { "type": "string" },
                    "status": { "type": "string", "enum": ["passed", "failed", "skipped"] },
                    "duration_ms": { "type": "integer" },
                    "note": { "type": "string" },
                    "evidence": { "type": "array", "items": { "type": "string" } },
                    "evidence_kinds": {
                        "type": "array",
                        "items": { "type": "string", "enum": ["screenshot", "build_log", "test_summary", "text"] }
                    }
                },
                "required": ["key", "status"]
            }
        },
        "report": { "type": "string" },
        "report_answers": { "type": "object" },
        "confidence": { "type": "number" },
        "usage": {
            "type": ["object", "null"],
            "properties": {
                "tool_calls": { "type": ["integer", "null"], "minimum": 0 },
                "tokens": { "type": ["integer", "null"], "minimum": 0 },
                "tokens_in": { "type": ["integer", "null"], "minimum": 0 },
                "tokens_out": { "type": ["integer", "null"], "minimum": 0 }
            },
            "additionalProperties": false
        }
    })
}
