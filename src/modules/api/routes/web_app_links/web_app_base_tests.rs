use super::{path_segment, web_app_base};

#[test]
fn web_app_base_rejects_a_query_or_fragment() {
    assert_eq!(web_app_base(Some("https://app.example.com/?x=1")), None);
    assert_eq!(web_app_base(Some("https://app.example.com/#frag")), None);
}

#[test]
fn web_app_base_rejects_credentials() {
    assert_eq!(web_app_base(Some("https://user:pass@app.example.com")), None);
}

#[test]
fn web_app_base_accepts_http_on_localhost_only() {
    assert_eq!(web_app_base(Some("http://localhost:5173")), Some("http://localhost:5173".to_string()));
    assert_eq!(web_app_base(Some("http://127.0.0.1:5173")), Some("http://127.0.0.1:5173".to_string()));
    assert_eq!(web_app_base(Some("http://[::1]:5173")), Some("http://[::1]:5173".to_string()));
    assert_eq!(web_app_base(Some("http://app.example.com")), None);
}

#[test]
fn path_segment_keeps_uuid_characters_and_encodes_the_rest() {
    assert_eq!(path_segment("0b1c-4d_e.f~9"), "0b1c-4d_e.f~9");
    assert_eq!(path_segment("a/b?c#d"), "a%2Fb%3Fc%23d");
}
