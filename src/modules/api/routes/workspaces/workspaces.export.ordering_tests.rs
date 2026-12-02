use crate::modules::api::service::{
    systems_route::{PrGateApproval, System},
    DeploymentEnvironment, EnvironmentRef,
};

use super::{projection::export_systems, WorkspaceExport, WORKSPACE_TRANSFER_VERSION};

/// Exports equivalent data with reversed source order and regenerated System IDs.
fn bytes(reversed: bool) -> Vec<u8> {
    let mut systems = Vec::new();
    let mut environments = Vec::new();
    for (index, (name, prompt)) in [("same", "z"), ("same", "a"), ("Same", "x")]
        .into_iter()
        .enumerate()
    {
        let number = if reversed { 10 - index } else { index + 1 };
        let id = uuid::Uuid::from_u128(u128::try_from(number).unwrap());
        systems.push(System {
            id: id.to_string(),
            name: name.to_string(),
            workspace_id: "ignored".to_string(),
            pr_gate_approval: PrGateApproval::default(),
        });
        for key in ["zulu", "alpha"] {
            environments.push(DeploymentEnvironment {
                reference: EnvironmentRef::parse(id, key).unwrap(),
                system_name: None,
                prompt: prompt.to_string(),
            });
        }
    }
    if reversed {
        systems.reverse();
        environments.reverse();
    }
    serde_json::to_vec(&WorkspaceExport {
        version: WORKSPACE_TRANSFER_VERSION,
        systems: export_systems(systems, &[], &environments),
    })
    .unwrap()
}

#[test]
fn workspace_bytes_ignore_system_ids_and_environment_insertion_order() {
    assert_eq!(bytes(false), bytes(true));
    assert_eq!(
        String::from_utf8(bytes(false)).unwrap(),
        concat!(
            r#"{"version":"2.0.0","systems":[{"name":"Same","environments":{"alpha":{"prompt":"x"},"zulu":{"prompt":"x"}},"flows":[]},"#,
            r#"{"name":"same","environments":{"alpha":{"prompt":"a"},"zulu":{"prompt":"a"}},"flows":[]},"#,
            r#"{"name":"same","environments":{"alpha":{"prompt":"z"},"zulu":{"prompt":"z"}},"flows":[]}]}"#,
        )
    );
}

#[test]
fn empty_workspace_has_stable_exact_bytes() {
    assert_eq!(
        serde_json::to_vec(&WorkspaceExport {
            version: WORKSPACE_TRANSFER_VERSION,
            systems: export_systems(Vec::new(), &[], &[]),
        })
        .unwrap(),
        br#"{"version":"2.0.0","systems":[]}"#
    );
}
