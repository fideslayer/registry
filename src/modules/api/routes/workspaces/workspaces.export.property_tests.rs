use super::{WorkspaceExport, WorkspaceExportSystem, WORKSPACE_TRANSFER_VERSION};

/// Builds nested schema objects and map keys resembling priority properties.
fn document() -> WorkspaceExport {
    WorkspaceExport {
        version: WORKSPACE_TRANSFER_VERSION,
        systems: vec![serde_json::from_str::<WorkspaceExportSystem>(
            r#"{"flows":[{"instructions":" keep\n ","mermaid_flowchart":"flowchart LR\n A-->B","name":"Flow"},{"instructions":"","name":"Empty"}],"environments":{"zulu":{"prompt":"z"},"name":{"prompt":"n"},"environments":{"prompt":"e"},"alpha":{"prompt":"a"}},"name":"System"}"#,
        ).unwrap()],
    }
}

#[test]
fn equal_system_names_compare_environments_before_flows() {
    let mut left = document().systems.remove(0);
    let mut right = left.clone();
    left.environments.get_mut("alpha").unwrap().prompt = "a".to_string();
    right.environments.get_mut("alpha").unwrap().prompt = "z".to_string();
    left.flows[0].instructions = "z".to_string();
    right.flows[0].instructions = "a".to_string();
    assert!(left < right);
}

#[test]
fn compact_export_properties_follow_priority_then_lexical_order() {
    assert_eq!(serde_json::to_vec(&document()).unwrap(), concat!(
        r#"{"version":"2.0.0","systems":[{"name":"System","environments":{"alpha":{"prompt":"a"},"environments":{"prompt":"e"},"name":{"prompt":"n"},"zulu":{"prompt":"z"}},"flows":["#,
        r#"{"name":"Flow","instructions":" keep\n ","mermaid_flowchart":"flowchart LR\n A-->B"},{"name":"Empty","instructions":""}]}]}"#,
    ).as_bytes());
}

#[test]
fn pretty_export_properties_follow_priority_then_lexical_order() {
    assert_eq!(serde_json::to_vec_pretty(&document()).unwrap(), br#"{
  "version": "2.0.0",
  "systems": [
    {
      "name": "System",
      "environments": {
        "alpha": {
          "prompt": "a"
        },
        "environments": {
          "prompt": "e"
        },
        "name": {
          "prompt": "n"
        },
        "zulu": {
          "prompt": "z"
        }
      },
      "flows": [
        {
          "name": "Flow",
          "instructions": " keep\n ",
          "mermaid_flowchart": "flowchart LR\n A-->B"
        },
        {
          "name": "Empty",
          "instructions": ""
        }
      ]
    }
  ]
}"#);
}
