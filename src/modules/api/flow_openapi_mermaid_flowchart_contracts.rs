use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn flow_authoring_descriptions_recommend_horizontal_without_enforcing_direction() {
    let document = openapi_document();
    for (path, method) in [
        ("/api/v1/flows/create-after-discovery", "post"),
        ("/api/v1/flows/{flow_id}", "put"),
    ] {
        let description = document["paths"][path][method]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(!description.contains("Prefer horizontal"));
    }
    for name in [
        "CreateFlowRequest",
        "McpFlowCreateRequest",
        "UpdateFlowRequest",
    ] {
        let schema = &document["components"]["schemas"][name];
        let field = &schema["properties"]["mermaid_flowchart"];
        assert_eq!(field["oneOf"][0]["type"], "null");
        let reference = if name == "CreateFlowRequest" {
            &field["oneOf"][1]["allOf"][0]
        } else {
            &field["oneOf"][1]
        };
        assert_eq!(reference["$ref"], "#/components/schemas/MermaidFlowchart");
        assert!(field["oneOf"][1].get("description").is_none());
        let shared = &document["components"]["schemas"]["MermaidFlowchart"];
        let description = shared["description"]
            .as_str()
            .expect("MermaidFlowchart schema is missing its description");
        for expected in [
            "Prefer horizontal Mermaid flowcharts",
            "flowchart LR",
            "flowchart RL",
            "rather than TD/TB/BT",
        ] {
            assert!(description.contains(expected), "{name}: {expected}");
        }
        assert!(shared.get("pattern").is_none());
        assert!(shared.get("minLength").is_none());
        assert!(shared.get("maxLength").is_none());
        assert!(shared.get("enum").is_none());
        assert!(schema["required"]
            .as_array()
            .is_none_or(|required| !required.contains(&serde_json::json!("mermaid_flowchart"))));
    }
}
