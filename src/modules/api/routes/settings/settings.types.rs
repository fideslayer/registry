use std::collections::BTreeMap;

/// Workspace-owned environment prompt library, keyed by a stable environment name.
///
/// Each value is the literal instruction supplied to an agent when a Run selects
/// that environment. System identity, runtime placement, and authorization policy
/// deliberately do not belong to this product contract.
pub(crate) type EnvironmentSettings = BTreeMap<String, String>;
