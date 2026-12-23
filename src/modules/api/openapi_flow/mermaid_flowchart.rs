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
        // The order of `oneOf` members carries no meaning, so find each one by its type.
        let members = field["oneOf"].as_array().expect("oneOf is missing");
        assert_eq!(members.len(), 2, "{name}");
        let null = members.iter().position(|member| member["type"] == "null");
        let value = &members[1 - null.expect("oneOf has no null member")];
        let reference = if name == "CreateFlowRequest" {
            &value["allOf"][0]
        } else {
            value
        };
        assert_eq!(reference["$ref"], "#/components/schemas/MermaidFlowchart");
        assert!(value.get("description").is_none());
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
        for key in ["pattern", "minLength", "maxLength", "enum"] {
            assert!(shared.get(key).is_none());
        }
        assert!(schema["required"]
            .as_array()
            .is_none_or(|required| !required.contains(&serde_json::json!("mermaid_flowchart"))));
    }
}
