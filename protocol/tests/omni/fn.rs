use super::*;

#[test]
fn omni_protocol_types_round_trip_json_cleanly() {
    let fetch: WebFetchResult = WebFetchResult::new(
        "https://example.com/docs".to_string(),
        200,
        "text/html".to_string(),
        "Docs".to_string(),
        "# Docs\nHello".to_string(),
        false,
        1,
    );
    let fetch_json: String = to_string(&fetch).unwrap();
    let fetch_back: WebFetchResult = from_str(&fetch_json).unwrap();
    assert_eq!(fetch, fetch_back);
    assert_eq!(fetch_back.get_redirect_count(), 1);
    let hit: WebSearchHit = WebSearchHit::new(
        "Rust Book".to_string(),
        "https://doc.rust-lang.org/book/".to_string(),
        "Learn Rust".to_string(),
    );
    let hit_json: String = to_string(&hit).unwrap();
    let hit_back: WebSearchHit = from_str(&hit_json).unwrap();
    assert_eq!(hit, hit_back);
    let status: GitStatusSnapshot = GitStatusSnapshot::new(
        "main".to_string(),
        false,
        vec![GitStatusEntry::new(
            "M".to_string(),
            " ".to_string(),
            "src/lib.rs".to_string(),
        )],
    );
    let status_back: GitStatusSnapshot = from_str(&to_string(&status).unwrap()).unwrap();
    assert_eq!(status, status_back);
    let img: ImageInspectionResult = ImageInspectionResult::new(
        "assets/logo.png".to_string(),
        ImageFormatKind::Png,
        ImageFormatKind::Png.mime_type().to_string(),
        320,
        240,
        1024,
    );
    assert_eq!(img.get_mime_type(), IMAGE_MIME_PNG);
    assert_eq!(ImageFormatKind::Webp.mime_type(), IMAGE_MIME_WEBP);
    assert_eq!(ImageFormatKind::Jpeg.extension(), "jpg");
    assert_eq!(ImageFormatKind::Gif.extension(), "gif");
    assert_eq!(
        ConversationExportFormat::from_label("MD"),
        Some(ConversationExportFormat::Markdown)
    );
    assert_eq!(
        ConversationExportFormat::from_label("json"),
        Some(ConversationExportFormat::Json)
    );
    assert_eq!(ConversationExportFormat::from_label("xml"), None);
}

#[test]
fn mcp_server_spec_and_memory_entry_helpers_behave_deterministically() {
    let mut discovered: DiscoveredMcpServer = DiscoveredMcpServer::new(
        "docs-mcp".to_string(),
        RuleScope::WorkspaceRoot,
        "sse".to_string(),
        "http://127.0.0.1:9001/mcp".to_string(),
        "/tmp/mcp.json".to_string(),
    );
    let _: &mut DiscoveredMcpServer = discovered.set_args(vec!["--port".to_string()]);
    let spec: McpServerSpec = McpServerSpec::from_discovered(&discovered);
    assert_eq!(spec.get_transport(), McpTransportKind::Http);
    assert_eq!(spec.get_transport().as_label(), MCP_TRANSPORT_HTTP_LABEL);
    assert_eq!(spec.effective_timeout_ms(), DEFAULT_MCP_CLIENT_TIMEOUT_MS);
    let stdio_spec: McpServerSpec = McpServerSpec::stdio(
        "local-py".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "server.py".to_string()],
    );
    assert_eq!(stdio_spec.get_transport(), McpTransportKind::Stdio);
    assert_eq!(stdio_spec.get_args().len(), 2);
    let mem: OmniMemoryEntry = OmniMemoryEntry::new(
        "mem-1".to_string(),
        "rust_style".to_string(),
        "Use explicit types".to_string(),
        vec!["rust".to_string()],
        "2026-12-08 00:00:00".to_string(),
        "2026-12-08 00:00:00".to_string(),
    );
    assert!(mem.matches_id_or_key("mem-1"));
    assert!(mem.matches_id_or_key("RUST_STYLE"));
    assert!(!mem.matches_id_or_key(""));
    assert!(!mem.matches_id_or_key("other"));
    assert_eq!(
        McpTransportKind::from_label_or_target("streamable-http", ""),
        McpTransportKind::Http
    );
    assert_eq!(
        McpTransportKind::from_label_or_target("streamableHttp", ""),
        McpTransportKind::Http
    );
    assert_eq!(
        McpTransportKind::from_label_or_target("remote", ""),
        McpTransportKind::Http
    );
}
