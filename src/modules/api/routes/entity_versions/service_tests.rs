use super::{EntityVersion, VersionedEntityType};

#[test]
fn explicit_entity_versions_serialize_the_current_entity_snapshot() {
    let version = EntityVersion {
        id: "00000000-0000-0000-0000-000000000001".to_string(),
        entity_type: VersionedEntityType::Flow,
        entity_id: "flow-1".to_string(),
        version: 1,
        data: serde_json::json!({"id": "flow-1", "instructions": "Verify checkout."}),
        created_at: "2026-08-26T00:00:00Z".to_string(),
    };

    assert_eq!(
        serde_json::to_value(version).expect("version JSON"),
        serde_json::json!({
            "id": "00000000-0000-0000-0000-000000000001",
            "entity_type": "flow",
            "entity_id": "flow-1",
            "version": 1,
            "data": {"id": "flow-1", "instructions": "Verify checkout."},
            "created_at": "2026-08-26T00:00:00Z"
        })
    );
}
