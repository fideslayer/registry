use super::*;

#[test]
fn video_takes_video_types_only_and_its_own_cap() {
    for content_type in ["video/webm", "video/mp4"] {
        assert!(validate_run_artifact(request("video", "v", content_type, b"x")).is_ok());
        assert!(is_bad_request(&validate_run_artifact(request("screenshot", "v", content_type, b"x"))));
    }
    assert!(is_bad_request(&validate_run_artifact(request("video", "v", "image/png", PNG))));
    let at_cap: Vec<u8> = vec![7; MAX_RUN_VIDEO_BYTES];
    assert!(validate_run_artifact(request("video", "v", "video/webm", &at_cap)).is_ok());
    let over: Vec<u8> = vec![7; MAX_RUN_VIDEO_BYTES + 1];
    let result = validate_run_artifact(request("video", "v", "video/webm", &over));
    assert!(matches!(result, Err(ApiError::PayloadTooLarge(_))));
}
