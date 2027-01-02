use serde_json::{json, Value};
use utoipa::PartialSchema;

use crate::modules::api::service::EvidenceKind;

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
                        "items": EvidenceKind::schema()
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

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn evidence_kinds_match_the_database_constraint() {
        let migration = include_str!("../../../../../migrations/V34__http_exchange_evidence_kind.sql");
        let mut stored: Vec<&str> = migration
            .split_once("kind IN (")
            .and_then(|(_, rest)| rest.split_once(')'))
            .map_or_else(Vec::new, |(list, _)| list.split('\'').skip(1).step_by(2).collect());
        let properties = super::properties();
        let mut listed: Vec<&str> = properties["steps"]["items"]["properties"]["evidence_kinds"]["items"]["enum"]
            .as_array()
            .map_or_else(Vec::new, |kinds| kinds.iter().filter_map(Value::as_str).collect());
        stored.sort_unstable();
        listed.sort_unstable();
        assert_eq!(listed, stored);
    }
}
