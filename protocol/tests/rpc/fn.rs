use super::*;

#[test]
fn rpc_requests_and_responses_roundtrip_json_cleanly() {
    let req: AgentRpcRequest = AgentRpcRequest::GitClone {
        url: "https://example.com/repo.git".to_string(),
        target_dir: Some("repo".to_string()),
        origin_device: "ios-mobile-1".to_string(),
    };
    let encoded: String = serde_json::to_string(&req).unwrap();
    let decoded: AgentRpcRequest = serde_json::from_str(&encoded).unwrap();
    assert_eq!(req, decoded);
    let resp: AgentRpcResponse = AgentRpcResponse::Pong {
        timestamp: "2026-12-06T22:45:00Z".to_string(),
    };
    let resp_json: String = serde_json::to_string(&resp).unwrap();
    let resp_decoded: AgentRpcResponse = serde_json::from_str(&resp_json).unwrap();
    assert_eq!(resp, resp_decoded);
    assert!(DevicePlatform::Ios.is_mobile());
    assert!(DevicePlatform::Android.is_mobile());
    assert!(!DevicePlatform::MacOs.is_mobile());
}
