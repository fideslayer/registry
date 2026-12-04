use crate::modules::api::service::mcp_precondition::McpFlowSelection;
use sha2::{Digest, Sha256};

/// Hashes the discovered Flow catalog without embedding it in the capability.
pub(super) fn flow_catalog_hash(flows: &[McpFlowSelection]) -> String {
    let mut canonical = flows.to_vec();
    canonical.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.name.cmp(&right.name))
    });
    let body = serde_json::to_vec(&canonical).expect("Flow selections are serializable");
    hex::encode(Sha256::digest(body))
}
