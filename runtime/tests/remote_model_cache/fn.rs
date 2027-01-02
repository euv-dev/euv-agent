use super::*;

#[test]
fn bridge_models_endpoint_supports_auth_etag_304_catalog_bump_and_sanitization() {
    let pc_ws: PathBuf = make_temp_dir("bridge-remote-models");
    let pc_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut server: PeerBridgeServer =
        PeerBridgeServer::start("127.0.0.1:0", "models-auth-token".to_string(), pc_engine).unwrap();
    let mut p1: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "pc-openai".to_string(),
        "PC OpenAI".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-host-secret-never-expose".to_string(),
        "gpt-5.4".to_string(),
    );
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = headers.insert(
        "Authorization".to_string(),
        "Bearer sk-host-header-secret".to_string(),
    );
    let _: &mut ModelProviderProfile = p1.set_custom_headers(headers).set_context_window(256_000);
    let p2: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "pc-ollama".to_string(),
        "Local Ollama".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:11434/v1".to_string(),
        String::new(),
        "qwen3-coder".to_string(),
    );
    server.set_remote_model_catalog("pc-openai".to_string(), vec![p1.clone(), p2]);
    let bad_client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), "wrong-token".to_string());
    assert!(bad_client.fetch_remote_models(None).is_err());
    let client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), "models-auth-token".to_string());
    let first: RemoteModelCatalogResponse = client.fetch_remote_models(None).unwrap().unwrap();
    assert_eq!(first.get_catalog_version(), 1);
    assert_eq!(first.get_active_profile_id(), "pc-openai");
    assert_eq!(first.get_models().len(), 2);
    assert!(first.get_models()[0].get_is_active());
    assert!(first.get_models()[0].get_has_api_key());
    assert!(!first.get_models()[1].get_is_active());
    assert!(!first.get_models()[1].get_has_api_key());
    let first_json: String = to_string(&first).unwrap();
    assert!(!first_json.contains("sk-host-secret-never-expose"));
    assert!(!first_json.contains("sk-host-header-secret"));
    assert!(!first_json.contains("api.openai.com"));
    let unchanged: Option<RemoteModelCatalogResponse> = client
        .fetch_remote_models(Some(first.get_catalog_version()))
        .unwrap();
    assert!(unchanged.is_none());
    let raw_http: HttpClient = HttpClient::builder().timeout(3_000).build();
    let models_url: String = format!("{}{}", server.endpoint_url(), PAIR_MODELS_HTTP_PATH);
    let mut inm_req: RequestBuilder = raw_http.get(&models_url);
    let _: &mut RequestBuilder = inm_req
        .header("Authorization", "Bearer models-auth-token")
        .header("If-None-Match", "\"1\"");
    let inm_resp: HttpResponse = inm_req.send().unwrap();
    assert_eq!(inm_resp.get_status_code(), 304);
    let claim: RemotePairClaimResponse = client.claim_pairing().unwrap();
    assert_eq!(claim.get_remote_model_catalog_version(), 1);
    assert_eq!(claim.get_active_profile_id(), "pc-openai");
    assert_eq!(claim.get_remote_models().len(), 2);
    let state: RemoteHostStateSnapshot = client.fetch_remote_state().unwrap();
    assert_eq!(state.get_remote_model_catalog_version(), 1);
    assert_eq!(state.get_active_profile_id(), "pc-openai");
    assert_eq!(state.get_remote_models().len(), 2);
    let p3: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "pc-claude".to_string(),
        "PC Claude".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant-host-secret".to_string(),
        "claude-sonnet-4-6".to_string(),
    );
    server.set_remote_model_catalog("pc-claude".to_string(), vec![p1, p3]);
    let updated: RemoteModelCatalogResponse = client
        .fetch_remote_models(Some(first.get_catalog_version()))
        .unwrap()
        .unwrap();
    assert_eq!(updated.get_catalog_version(), 2);
    assert_eq!(updated.get_active_profile_id(), "pc-claude");
    assert_eq!(updated.get_models().len(), 2);
    assert!(updated.get_models()[1].get_is_active());
    server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
}

#[test]
fn remote_model_catalog_cache_tracks_ttl_unchanged_refresh_and_peer_invalidation() {
    let mut cache: RemoteModelCatalogCache =
        RemoteModelCatalogCache::with_ttl(Duration::from_millis(35));
    assert!(cache.get("pc-1").is_none());
    assert!(cache.needs_refresh("pc-1"));
    let cat1: RemoteModelCatalogResponse = RemoteModelCatalogResponse::new(
        3,
        "p-a".to_string(),
        vec![RemoteModelCatalogEntry::new(
            "p-a".to_string(),
            "Model A".to_string(),
            "gpt-5".to_string(),
            ProviderWireApi::OpenAiChat,
            128_000,
            true,
            true,
        )],
        1_700_000_000_000,
    );
    let cat2: RemoteModelCatalogResponse =
        RemoteModelCatalogResponse::new(1, "p-b".to_string(), Vec::new(), 1_700_000_000_001);
    cache.upsert("pc-1".to_string(), cat1.clone());
    cache.upsert("pc-2".to_string(), cat2.clone());
    assert_eq!(cache.get("pc-1"), Some(&cat1));
    assert!(!cache.needs_refresh("pc-1"));
    assert!(!cache.needs_refresh("pc-2"));
    sleep(Duration::from_millis(50));
    assert!(cache.needs_refresh("pc-1"));
    assert_eq!(cache.get("pc-1"), Some(&cat1));
    cache.mark_unchanged("pc-1");
    assert!(!cache.needs_refresh("pc-1"));
    cache.invalidate_peer("pc-1");
    assert!(cache.get("pc-1").is_none());
    assert!(cache.needs_refresh("pc-1"));
    assert_eq!(cache.get("pc-2"), Some(&cat2));
    cache.clear();
    assert!(cache.get("pc-2").is_none());
    let default_cache: RemoteModelCatalogCache = RemoteModelCatalogCache::default();
    assert!(default_cache.needs_refresh("pc-any"));
}

#[test]
fn peer_bridge_client_fetch_remote_models_handles_401_400_and_malformed_json() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind mock bridge");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    let replies: Vec<&'static str> = vec![
        "HTTP/1.1 401 Unauthorized\r\nContent-Length: 4\r\nConnection: close\r\n\r\nauth",
        "HTTP/1.1 400 Bad Request\r\nContent-Length: 3\r\nConnection: close\r\n\r\nbad",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot-valid",
    ];
    let handle: JoinHandle<()> = spawn(move || {
        for raw in replies.into_iter() {
            if let Ok((mut stream, _)) = listener.accept() {
                let _: String = drain_http_request(&mut stream);
                let _: Result<(), io::Error> = stream.write_all(raw.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            }
        }
    });
    let client: PeerBridgeClient =
        PeerBridgeClient::new(format!("http://{addr}"), "tok".to_string());
    let err_401: String = client.fetch_remote_models(None).unwrap_err();
    assert!(!err_401.is_empty());
    let err_400: String = client.fetch_remote_models(None).unwrap_err();
    assert!(err_400.contains("400"));
    let err_json: String = client.fetch_remote_models(None).unwrap_err();
    assert!(err_json.contains("decode remote models"));
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
}
