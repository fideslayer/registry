use super::*;

#[test]
fn slash_references_must_match_selected_names() {
    let selected = vec![McpFlowSelection {
        id: "1".into(),
        name: "login".into(),
    }];
    assert!(validate_slash_references("run /login now", &selected).is_ok());
    assert!(validate_slash_references("run /missing now", &selected).is_err());
}

#[test]
fn directives_support_explicit_flow_and_report_names() {
    let selected = vec![McpFlowSelection {
        id: "1".into(),
        name: "login by email".into(),
    }];

    assert!(validate_slash_references(
        "/flow: login by email\n/report: Checkout evidence",
        &selected
    )
    .is_ok());
    assert!(validate_slash_references("/flow: missing", &selected).is_err());
}

#[test]
fn standalone_flow_may_have_no_selected_flows() {
    assert!(selected_flows_are_in_catalog(&[], &[]));
}

fn test_claims() -> Claims {
    Claims {
        version: TOKEN_VERSION.to_string(),
        issued_at: 100,
        expires_at: 160,
        principal: "user-1".to_string(),
        workspace: "workspace-1".to_string(),
        catalog: "flows".to_string(),
        source: "registry.list_flows".to_string(),
        target: "registry.create_flow_after_discovery".to_string(),
        flows: flow_catalog_hash(&[McpFlowSelection {
            id: "flow-1".to_string(),
            name: "login".to_string(),
        }]),
    }
}

#[test]
fn signed_capability_round_trips_without_storage() {
    let token = encode_token("secret", &test_claims()).expect("token encodes");
    let claims = verify_encoded_token("secret", &token, 120).expect("token verifies");
    assert_eq!(claims.principal, "user-1");
    assert_eq!(claims.flows.len(), 64);
}

#[test]
fn signed_capability_rejects_tampering_and_expiry() {
    let token = encode_token("secret", &test_claims()).expect("token encodes");
    let (body, signature) = token.split_once('.').expect("token format");
    let tampered = format!("{body}0.{signature}");
    assert!(verify_encoded_token("secret", &tampered, 120).is_err());
    assert!(verify_encoded_token("secret", &token, 160).is_err());
}

#[test]
fn create_after_discovery_retains_typed_success_response() {
    let document = crate::modules::api::routes::openapi::openapi_document();
    let responses = &document["paths"]["/api/v1/flows/create-after-discovery"]["post"]
        ["responses"];
    assert!(responses.get("200").is_some());
    let response = &responses["200"];
    assert_eq!(
        response["description"],
        "Created flow after MCP read-before-mutation validation"
    );
    assert_eq!(
        response["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Flow"
    );
}
