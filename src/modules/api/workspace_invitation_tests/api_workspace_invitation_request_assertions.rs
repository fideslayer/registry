use super::workspace_invitation_test_support::ForwardedRequest;

/// Asserts the three proxied requests, their paths, JSON body and auth headers.
pub(super) fn assert_invitation_requests_forwarded(requests: &[ForwardedRequest]) {
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].0, reqwest::Method::GET);
    assert_eq!(requests[0].1, "/v1/workspaces/workspace%2Dmain/invitations");
    assert_eq!(requests[1].0, reqwest::Method::POST);
    assert_eq!(requests[1].1, "/v1/workspaces/workspace%2Dmain/invitations");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&requests[1].3).expect("create JSON"),
        serde_json::json!({"email": "owner@example.com", "role": "member"})
    );
    assert_eq!(requests[2].0, reqwest::Method::DELETE);
    assert_eq!(
        requests[2].1,
        "/v1/workspaces/workspace%2Dmain/invitations/invite%2D1"
    );
    for (_, _, headers, _) in requests {
        assert_eq!(
            headers
                .get("authorization")
                .and_then(|value| value.to_str().ok()),
            Some("Bearer caller-token")
        );
        assert_eq!(
            headers
                .get("x-auth-service-key")
                .and_then(|value| value.to_str().ok()),
            Some("registry-secret")
        );
    }
}
