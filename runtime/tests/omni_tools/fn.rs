use super::*;

fn spawn_loopback_web_server() -> (String, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let handle: JoinHandle<()> = spawn(move || {
        for _ in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buf: [u8; 4096] = [0_u8; 4096];
            let read_n: usize = stream.read(&mut buf).unwrap_or(0);
            let req_text: String = String::from_utf8_lossy(&buf[..read_n]).to_string();
            let first_line: &str = req_text.lines().next().unwrap_or("");
            let path: &str = first_line.split_whitespace().nth(1).unwrap_or("/");
            let response: String = if path == "/redirect" {
                "HTTP/1.1 302 Found\r\nLocation: /article\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
            } else if path == "/article" {
                let html: &str = "<!DOCTYPE html><html><head><title>Omni Guide &amp; Docs</title><style>.x{color:red}</style><script>var secret = 1;</script></head><body><noscript>nojs</noscript><h1>Welcome Agent</h1><p>Visit <a href=\"https://example.com/ref\">Reference</a> today.</p><ul><li>Fast</li><li>Reliable</li></ul></body></html>";
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
                    html.len()
                )
            } else if path.starts_with("/search") {
                let html: &str = "<html><body><div class=\"result\"><a class=\"result__a\" href=\"/l/?uddg=https%3A%2F%2Fwww.rust-lang.org%2Flearn\">Learn Rust</a><a class=\"result__snippet\">Fast &amp; memory-safe systems language.</a></div><div class=\"result\"><a class=\"result__a\" href=\"https://docs.rs/tokio\">Tokio Docs</a><div class=\"result__snippet\">Async runtime for Rust.</div></div></body></html>";
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
                    html.len()
                )
            } else {
                "HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found"
                    .to_string()
            };
            let _: Result<(), io::Error> = stream.write_all(response.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (format!("http://{addr}"), handle)
}

fn build_minimal_png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    bytes.extend_from_slice(&13_u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes
}

#[test]
fn web_fetch_follows_302_redirect_strips_scripts_and_web_search_parses_loopback_html() {
    let (base_url, handle): (String, JoinHandle<()>) = spawn_loopback_web_server();
    let fetch_res: WebFetchResult =
        execute_web_fetch(&format!("{base_url}/redirect"), 16_000).unwrap();
    assert_eq!(fetch_res.get_status_code(), 200);
    assert_eq!(fetch_res.get_redirect_count(), 1);
    assert_eq!(fetch_res.get_url(), &format!("{base_url}/article"));
    assert_eq!(fetch_res.get_title(), "Omni Guide & Docs");
    assert!(!fetch_res.get_truncated());
    assert!(fetch_res.get_markdown().contains("# Welcome Agent"));
    assert!(
        fetch_res
            .get_markdown()
            .contains("[Reference](https://example.com/ref)")
    );
    assert!(fetch_res.get_markdown().contains("- Fast"));
    assert!(!fetch_res.get_markdown().contains("secret"));
    assert!(!fetch_res.get_markdown().contains("color:red"));
    assert!(!fetch_res.get_markdown().contains("nojs"));
    let truncated_res: WebFetchResult =
        execute_web_fetch(&format!("{base_url}/article"), 20).unwrap();
    assert!(truncated_res.get_truncated());
    assert_eq!(truncated_res.get_markdown().chars().count(), 20);
    let search_hits: Vec<WebSearchHit> =
        execute_web_search("rust async", 5, Some(&format!("{base_url}/search"))).unwrap();
    assert_eq!(search_hits.len(), 2);
    assert_eq!(search_hits[0].get_title(), "Learn Rust");
    assert_eq!(search_hits[0].get_url(), "https://www.rust-lang.org/learn");
    assert_eq!(
        search_hits[0].get_snippet(),
        "Fast & memory-safe systems language."
    );
    assert_eq!(search_hits[1].get_title(), "Tokio Docs");
    assert_eq!(search_hits[1].get_url(), "https://docs.rs/tokio");
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    assert!(execute_web_fetch("file:///etc/passwd", 100).is_err());
    assert!(execute_web_search("   ", 5, None).is_err());
}

#[test]
fn git_tools_workspace_file_ops_and_image_inspection_work_end_to_end() {
    let repo: PathBuf = make_temp_dir("omni-git");
    init_sample_git_repo(&repo);
    let mut git_pol: SandboxPolicy = SandboxPolicy::read_only(repo.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = git_pol.set_require_os_isolation(false);
    }
    let git_sb: SandboxEngine = SandboxEngine::new(git_pol);
    let clean_status: GitStatusSnapshot = execute_git_status_with_sandbox(&git_sb, &repo).unwrap();
    assert!(clean_status.get_clean());
    assert!(!clean_status.get_branch().is_empty());
    let logs: Vec<GitLogEntry> = execute_git_log_with_sandbox(&git_sb, &repo, 5).unwrap();
    assert!(!logs.is_empty());
    assert!(!logs[0].get_commit_hash().is_empty());
    assert!(!logs[0].get_subject().is_empty());
    let readme_path: PathBuf = repo.join("README.md");
    fs::write(&readme_path, "# Updated Repo\nAdded line\n").unwrap();
    fs::write(repo.join("notes.txt"), "hello world").unwrap();
    let dirty_status: GitStatusSnapshot = execute_git_status_with_sandbox(&git_sb, &repo).unwrap();
    assert!(!dirty_status.get_clean());
    assert!(
        dirty_status
            .get_entries()
            .iter()
            .any(|e: &GitStatusEntry| e.get_path() == "notes.txt")
    );
    let diff_text: String =
        execute_git_diff_with_sandbox(&git_sb, &repo, Some("README.md"), false).unwrap();
    assert!(diff_text.contains("Added line"));
    assert!(execute_git_diff_with_sandbox(&git_sb, &repo, Some("../outside.txt"), false).is_err());
    let moved: String = execute_move_file(&repo, "notes.txt", "archive/notes_v2.txt").unwrap();
    assert_eq!(moved, "archive/notes_v2.txt");
    assert!(!repo.join("notes.txt").exists());
    assert!(repo.join("archive/notes_v2.txt").exists());
    assert!(execute_move_file(&repo, "archive/notes_v2.txt", "../escape.txt").is_err());
    assert!(execute_move_file(&repo, ".git/HEAD", "stolen.txt").is_err());
    let deleted: String = execute_delete_file(&repo, "archive/notes_v2.txt").unwrap();
    assert_eq!(deleted, "archive/notes_v2.txt");
    assert!(!repo.join("archive/notes_v2.txt").exists());
    assert!(execute_delete_file(&repo, "archive").is_err());
    assert!(execute_delete_file(&repo, "../escape.txt").is_err());
    assert!(execute_delete_file(&repo, ".git/HEAD").is_err());
    let png_bytes: Vec<u8> = build_minimal_png_bytes(640, 480);
    fs::write(repo.join("sample.png"), &png_bytes).unwrap();
    let img: ImageInspectionResult = execute_inspect_image(&repo, "sample.png", true).unwrap();
    assert_eq!(img.get_format(), ImageFormatKind::Png);
    assert_eq!(img.get_mime_type(), IMAGE_MIME_PNG);
    assert_eq!(img.get_width(), 640);
    assert_eq!(img.get_height(), 480);
    assert_eq!(img.get_byte_size(), png_bytes.len() as u64);
    assert!(img.get_data_uri().starts_with("data:image/png;base64,"));
    let gif_bytes: [u8; 10] = [b'G', b'I', b'F', b'8', b'9', b'a', 120, 0, 80, 0];
    let gif_res: ImageInspectionResult =
        inspect_image_bytes("anim.gif", &gif_bytes, false).unwrap();
    assert_eq!(gif_res.get_format(), ImageFormatKind::Gif);
    assert_eq!(gif_res.get_width(), 120);
    assert_eq!(gif_res.get_height(), 80);
    assert!(gif_res.get_data_uri().is_empty());
    let jpeg_bytes: [u8; 15] = [
        0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x04, 0x38, 0x07, 0x80, 0x01, 0x01, 0x11, 0x00,
    ];
    let jpeg_res: ImageInspectionResult =
        inspect_image_bytes("photo.jpg", &jpeg_bytes, false).unwrap();
    assert_eq!(jpeg_res.get_format(), ImageFormatKind::Jpeg);
    assert_eq!(jpeg_res.get_width(), 1920);
    assert_eq!(jpeg_res.get_height(), 1080);
    let mut webp_bytes: Vec<u8> = Vec::new();
    webp_bytes.extend_from_slice(b"RIFF");
    webp_bytes.extend_from_slice(&22_u32.to_le_bytes());
    webp_bytes.extend_from_slice(b"WEBPVP8X");
    webp_bytes.extend_from_slice(&10_u32.to_le_bytes());
    webp_bytes.extend_from_slice(&[0, 0, 0, 0]);
    webp_bytes.extend_from_slice(&[0x2B, 0x01, 0x00]);
    webp_bytes.extend_from_slice(&[0xC7, 0x00, 0x00]);
    let webp_res: ImageInspectionResult =
        inspect_image_bytes("banner.webp", &webp_bytes, false).unwrap();
    assert_eq!(webp_res.get_format(), ImageFormatKind::Webp);
    assert_eq!(webp_res.get_width(), 300);
    assert_eq!(webp_res.get_height(), 200);
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}

#[test]
fn omni_memory_store_persists_atomically_and_ranks_bm25_relevance() {
    let dir: PathBuf = make_temp_dir("omni-memory");
    let mem_path: PathBuf = dir.join("memory.json");
    let store: OmniMemoryStore = OmniMemoryStore::open(mem_path.clone());
    let first: OmniMemoryEntry = store
        .save_memory(
            "kv_cache_rule",
            "Keep system prompts static and append tools monotonically for high KV cache hit rates.",
            vec!["performance".to_string(), "kv-cache".to_string()],
        )
        .unwrap();
    let _: OmniMemoryEntry = store
        .save_memory(
            "ui_tokens",
            "Always derive colors from ThemeTokens for Light and Dark mode parity.",
            vec!["ui".to_string(), "theme".to_string()],
        )
        .unwrap();
    let _: OmniMemoryEntry = store
        .save_memory(
            "git_hygiene",
            "Never force push main and verify remote ref after push.",
            vec!["git".to_string()],
        )
        .unwrap();
    let updated: OmniMemoryEntry = store
        .save_memory(
            "kv_cache_rule",
            "Keep system prompts static, use Anthropic 3-point cache_control, and append tools monotonically for KV cache hit rate.",
            vec!["Performance".to_string(), "kv-cache".to_string(), "kv-cache".to_string()],
        )
        .unwrap();
    assert_eq!(updated.get_id(), first.get_id());
    assert_eq!(updated.get_tags().len(), 2);
    drop(store);
    let reloaded: OmniMemoryStore = OmniMemoryStore::open(mem_path.clone());
    assert_eq!(reloaded.list_memories().len(), 3);
    let hits: Vec<OmniMemorySearchHit> =
        recall_relevant_memories(&reloaded, "Anthropic kv cache hit rate", 3);
    assert!(!hits.is_empty());
    assert_eq!(hits[0].get_entry().get_key(), "kv_cache_rule");
    assert!(hits[0].get_score() > 0.0);
    let deleted_ok: bool = reloaded.delete_memory("ui_tokens").unwrap();
    assert!(deleted_ok);
    let deleted_missing: bool = reloaded.delete_memory("nonexistent").unwrap();
    assert!(!deleted_missing);
    let reloaded_after_delete: OmniMemoryStore = OmniMemoryStore::open(mem_path);
    assert_eq!(reloaded_after_delete.list_memories().len(), 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn omni_tool_schemas_dispatcher_permissions_and_conversation_export_work() {
    let schemas: Vec<Value> = build_omni_tool_schemas();
    assert_eq!(schemas.len(), 27);
    for schema in schemas.iter() {
        let name: &str = schema["function"]["name"].as_str().unwrap();
        assert!(is_omni_tool_name(name));
    }
    let repo: PathBuf = make_temp_dir("omni-dispatch");
    init_sample_git_repo(&repo);
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(repo.join(".euv-agent/memory.json"));
    let ro_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = ro_engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        ro_engine.set_sandbox_policy(pol);
    }
    let (status_out, status_mutated, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &ro_engine,
            &mem_store,
            TOOL_GIT_STATUS,
            &Value::Object(Map::new()),
        )
        .unwrap();
    assert!(!status_mutated);
    let status_val: Value = from_str(&status_out).unwrap();
    assert_eq!(status_val["clean"], Value::Bool(true));
    let mut del_args: Map<String, Value> = Map::new();
    let _: Option<Value> =
        del_args.insert("path".to_string(), Value::String("README.md".to_string()));
    let (denied_out, denied_mutated, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &ro_engine,
            &mem_store,
            TOOL_DELETE_FILE,
            &Value::Object(del_args),
        )
        .unwrap();
    assert!(!denied_mutated);
    let denied_val: Value = from_str(&denied_out).unwrap();
    assert_eq!(denied_val["ok"], Value::Bool(false));
    assert_eq!(
        denied_val["code"],
        Value::String("permission_denied".to_string())
    );
    assert!(repo.join("README.md").exists());
    assert!(
        try_execute_omni_tool(
            &ro_engine,
            &mem_store,
            "read_file",
            &Value::Object(Map::new())
        )
        .is_none()
    );
    let mut msg1: AgentMessageRecord = AgentMessageRecord::new(
        "m1".to_string(),
        "user".to_string(),
        "Alice".to_string(),
        "2026-12-08 10:00:00".to_string(),
        "Explain BM25".to_string(),
        Vec::new(),
        "dev-mac".to_string(),
    );
    let mut msg2: AgentMessageRecord = AgentMessageRecord::new(
        "m2".to_string(),
        "assistant".to_string(),
        "Omni".to_string(),
        "2026-12-08 10:00:02".to_string(),
        "BM25 ranks documents by term frequency and inverse document frequency.".to_string(),
        Vec::new(),
        "dev-mac".to_string(),
    );
    let _: &mut AgentMessageRecord = msg1.set_reasoning_content(String::new());
    let _: &mut AgentMessageRecord =
        msg2.set_reasoning_content("Recall Okapi BM25 formula.".to_string());
    let messages: Vec<AgentMessageRecord> = vec![msg1, msg2];
    let md: String = export_conversation_to_markdown("Search Notes", &messages);
    assert!(md.contains("# Search Notes"));
    assert!(md.contains("## Alice (user)"));
    assert!(md.contains("<summary>Thinking</summary>"));
    assert!(md.contains("Recall Okapi BM25 formula."));
    let json_text: String = export_conversation_to_json("Search Notes", &messages).unwrap();
    let exported: Value = from_str(&json_text).unwrap();
    assert_eq!(exported["title"], Value::String("Search Notes".to_string()));
    assert_eq!(exported["message_count"], Value::from(2));
    assert_eq!(exported["messages"].as_array().unwrap().len(), 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}

#[test]
fn glob_files_http_request_call_and_speak_text_omni_tools_work_with_guards() {
    let ws: PathBuf = make_temp_dir("omni-euv-powers");
    fs::create_dir_all(ws.join("src/nested")).unwrap();
    fs::create_dir_all(ws.join("target/debug")).unwrap();
    fs::write(ws.join("src/lib.rs"), "pub fn a() {}").unwrap();
    fs::write(ws.join("src/nested/fn.rs"), "pub fn b() {}").unwrap();
    fs::write(ws.join("src/notes.md"), "# notes").unwrap();
    fs::write(ws.join("target/debug/skip.rs"), "skip").unwrap();
    let rs_hits: Vec<String> = execute_glob_files(&ws, "**/*.rs", None, 50).unwrap();
    assert_eq!(
        rs_hits,
        vec!["src/lib.rs".to_string(), "src/nested/fn.rs".to_string()]
    );
    let single_hits: Vec<String> = execute_glob_files(&ws, "src/???.rs", None, 50).unwrap();
    assert_eq!(single_hits, vec!["src/lib.rs".to_string()]);
    assert!(execute_glob_files(&ws, "*.rs", Some("../outside"), 10).is_err());
    assert!(execute_glob_files(&ws, "   ", None, 10).is_err());

    assert!(validate_http_request_call_url("file:///etc/passwd").is_err());
    assert!(validate_http_request_call_url("ftp://example.com/a").is_err());
    assert!(validate_http_request_call_url("http://169.254.169.254/latest/meta-data").is_err());
    assert!(
        validate_http_request_call_url("http://metadata.google.internal/computeMetadata").is_err()
    );
    assert!(validate_http_request_call_url("http://10.0.0.5/secret").is_err());
    assert!(validate_http_request_call_url("http://192.168.1.1/admin").is_err());
    assert!(validate_http_request_call_url("http://172.16.0.9/internal").is_err());
    assert!(validate_http_request_call_url("http://0.0.0.0:8080/x").is_err());

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        for _ in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buf: [u8; 4096] = [0_u8; 4096];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let req_str: String = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line: &str = req_str.lines().next().unwrap_or("");
            let method: &str = first_line.split_whitespace().next().unwrap_or("GET");
            let has_header: bool = req_str.to_ascii_lowercase().contains("x-demo-key: ok-42");
            let body_json: String =
                format!("{{\"method\":\"{method}\",\"header_ok\":{has_header}}}");
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body_json}",
                body_json.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let base: String = format!("http://{addr}/api/item");
    let mut hdrs: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = hdrs.insert("X-Demo-Key".to_string(), "ok-42".to_string());
    for method_name in ["GET", "POST", "PUT", "DELETE"] {
        let body_opt: Option<Value> = if method_name == "POST" || method_name == "PUT" {
            Some(from_str::<Value>(r#"{"hello":"world"}"#).unwrap())
        } else {
            None
        };
        let res: Value = execute_http_request_call(
            method_name,
            &base,
            &hdrs,
            body_opt.as_ref(),
            PermissionMode::AutoSafe,
        )
        .unwrap();
        assert_eq!(res["ok"], Value::Bool(true));
        assert_eq!(res["status"], Value::from(200));
        let parsed_body: Value = from_str(res["body"].as_str().unwrap()).unwrap();
        assert_eq!(
            parsed_body["method"],
            Value::String(method_name.to_string())
        );
        assert_eq!(parsed_body["header_ok"], Value::Bool(true));
    }
    let _: Result<(), Box<dyn Any + Send>> = srv_handle.join();
    assert!(
        execute_http_request_call("POST", &base, &hdrs, None, PermissionMode::PlanReadOnly)
            .is_err()
    );

    let schemas: Vec<Value> = build_agent_tool_schemas();
    let names: Vec<String> = schemas
        .iter()
        .filter_map(|s: &Value| s["function"]["name"].as_str().map(str::to_string))
        .collect();
    for expected in [
        TOOL_GLOB_FILES,
        TOOL_HTTP_REQUEST_CALL,
        TOOL_SPEAK_TEXT,
        TOOL_CLIENT_SET_LOCALE,
        TOOL_CLIENT_EXPORT_THREAD,
    ] {
        assert!(
            names.iter().any(|n: &String| n == expected),
            "missing tool schema `{expected}`"
        );
    }

    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(ws.join("mem.json"));
    let (glob_json, mutated, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_GLOB_FILES,
            &from_str::<Value>(r#"{"pattern":"**/*.rs"}"#).unwrap(),
        )
        .unwrap();
    assert!(!mutated);
    let glob_val: Value = from_str(&glob_json).unwrap();
    assert_eq!(glob_val["ok"], Value::Bool(true));
    assert_eq!(glob_val["count"], Value::from(2));

    let (empty_speak_json, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_SPEAK_TEXT,
            &from_str::<Value>(r#"{"text":"   "}"#).unwrap(),
        )
        .unwrap();
    let empty_speak_val: Value = from_str(&empty_speak_json).unwrap();
    assert_eq!(empty_speak_val["ok"], Value::Bool(false));

    let captured: Arc<RwLock<Vec<ClientControlAction>>> = Arc::new(RwLock::new(Vec::new()));
    let captured_cb: Arc<RwLock<Vec<ClientControlAction>>> = Arc::clone(&captured);
    let handler: ClientControlHandler = Arc::new(
        move |action: ClientControlAction| -> Result<Value, String> {
            captured_cb.blocking_write().push(action);
            Ok(from_str::<Value>(r#"{"spoken":true,"model_id":"local-breeze2-vits-tw"}"#).unwrap())
        },
    );
    let speak_call: LlmToolCall = LlmToolCall::new(
        "call-speak-1".to_string(),
        TOOL_SPEAK_TEXT.to_string(),
        r#"{"text":"Hello Taiwanese Breeze2"}"#.to_string(),
    );
    fn no_plugin(_: &PluginToolCallRequest) -> Option<PluginToolCallResult> {
        None
    }
    let mut no_plugin_fn: fn(&PluginToolCallRequest) -> Option<PluginToolCallResult> = no_plugin;
    let (speak_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        execute_agent_tool_call_with_client_control(
            &engine,
            &speak_call,
            &mut no_plugin_fn,
            Some(&handler),
        );
    let speak_val: Value = from_str(&speak_out).unwrap();
    assert_eq!(speak_val["ok"], Value::Bool(true));
    assert_eq!(
        captured.blocking_read().first(),
        Some(&ClientControlAction::VoiceSpeak {
            text: "Hello Taiwanese Breeze2".to_string()
        })
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn bm25_tokenizer_emits_cjk_unigrams_bigrams_and_ranks_mixed_queries() {
    let tokens: Vec<String> = tokenize_for_bm25("查询GitHub仓库_list");
    assert!(tokens.iter().any(|t: &String| t == "查"));
    assert!(tokens.iter().any(|t: &String| t == "询"));
    assert!(tokens.iter().any(|t: &String| t == "查询"));
    assert!(tokens.iter().any(|t: &String| t == "github"));
    assert!(tokens.iter().any(|t: &String| t == "仓"));
    assert!(tokens.iter().any(|t: &String| t == "库"));
    assert!(tokens.iter().any(|t: &String| t == "仓库"));
    assert!(tokens.iter().any(|t: &String| t == "list"));
    let single_cjk: Vec<String> = tokenize_for_bm25("读");
    assert_eq!(single_cjk, vec!["读".to_string()]);
    assert!(tokenize_for_bm25("   ___   ").is_empty());
    assert!(score_weighted_texts_bm25(&[], "github").is_empty());
    let docs: Vec<Vec<(&str, f64)>> = vec![
        vec![("查询GitHub代码仓库列表", 2.0), ("ignored", 0.0)],
        vec![("发送桌面通知提醒", 2.0), ("notification", 1.0)],
        vec![("天气预报查询", 1.0), ("weather", 1.0)],
    ];
    assert!(score_weighted_texts_bm25(&docs, "   ").is_empty());
    let mut hits: Vec<(usize, f64)> = score_weighted_texts_bm25(&docs, "查询GitHub仓库");
    hits.sort_by(|a: &(usize, f64), b: &(usize, f64)| b.1.total_cmp(&a.1));
    assert!(!hits.is_empty());
    assert_eq!(hits[0].0, 0);
    let mut cn_hits: Vec<(usize, f64)> = score_weighted_texts_bm25(&docs, "桌面通知");
    cn_hits.sort_by(|a: &(usize, f64), b: &(usize, f64)| b.1.total_cmp(&a.1));
    assert!(!cn_hits.is_empty());
    assert_eq!(cn_hits[0].0, 1);
}

#[cfg(unix)]
#[test]
fn omni_tools_block_nested_symlink_move_delete_hardlink_and_glob_escape() {
    let base: PathBuf = make_temp_dir("omni-sec");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(ws.join("ok.txt"), "inside").unwrap();
    fs::write(outside.join("secret.txt"), "outside").unwrap();
    symlink(&outside, ws.join("escape_link")).unwrap();
    assert!(execute_move_file(&ws, "ok.txt", "escape_link/a/b.txt").is_err());
    assert!(execute_delete_file(&ws, "escape_link/secret.txt").is_err());
    assert!(!outside.join("a/b.txt").exists());
    assert!(outside.join("secret.txt").is_file());
    let matches: Vec<String> = execute_glob_files(&ws, "**/*.txt", None, 50).unwrap();
    assert!(matches.iter().any(|m: &String| m == "ok.txt"));
    assert!(!matches.iter().any(|m: &String| m.contains("secret.txt")));
    let hard_victim: PathBuf = outside.join("victim.txt");
    fs::write(&hard_victim, "v").unwrap();
    fs::hard_link(&hard_victim, ws.join("alias.txt")).unwrap();
    assert!(execute_move_file(&ws, "alias.txt", "moved.txt").is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn omni_tools_sandbox_denials_git_failures_and_inspect_image_errors() {
    let base: PathBuf = make_temp_dir("omni-sb-cov");
    let repo: PathBuf = base.join("repo");
    let non_git: PathBuf = base.join("non-git");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&non_git).unwrap();
    init_sample_git_repo(&repo);
    fs::write(repo.join(".env"), "SECRET=1\n").unwrap();
    fs::write(repo.join("locked.txt"), "locked\n").unwrap();
    let mut deny_git_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    deny_git_pol
        .get_mut_denied_commands()
        .push("git".to_string());
    let deny_git_sb: SandboxEngine = SandboxEngine::new(deny_git_pol);
    let mut ok_non_git_pol: SandboxPolicy = SandboxPolicy::workspace_write(non_git.clone());
    let mut ok_repo_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = ok_non_git_pol.set_require_os_isolation(false);
        let _: &mut SandboxPolicy = ok_repo_pol.set_require_os_isolation(false);
    }
    let ok_non_git_sb: SandboxEngine = SandboxEngine::new(ok_non_git_pol);
    let ok_repo_sb: SandboxEngine = SandboxEngine::new(ok_repo_pol);
    assert!(
        execute_git_status_with_sandbox(&deny_git_sb, &repo)
            .unwrap_err()
            .contains("sandbox denied")
    );
    assert!(execute_git_status_with_sandbox(&ok_non_git_sb, &non_git).is_err());
    assert!(
        execute_git_diff_with_sandbox(&ok_repo_sb, &repo, Some(".env"), false)
            .unwrap_err()
            .contains("sandbox denied")
    );
    assert!(
        execute_git_diff_with_sandbox(&deny_git_sb, &repo, None, true)
            .unwrap_err()
            .contains("sandbox denied")
    );
    assert!(execute_git_diff_with_sandbox(&ok_non_git_sb, &non_git, None, false).is_err());
    assert!(
        execute_git_log_with_sandbox(&deny_git_sb, &repo, 5)
            .unwrap_err()
            .contains("sandbox denied")
    );
    assert!(execute_git_log_with_sandbox(&ok_non_git_sb, &non_git, 5).is_err());
    assert!(execute_delete_file(&repo, "bad\0name").is_err());
    assert!(execute_delete_file(Path::new("/tmp/bad\0root"), "a.txt").is_err());
    #[cfg(unix)]
    {
        symlink(repo.join(".git"), repo.join("git-alias")).unwrap();
        assert!(execute_delete_file(&repo, "git-alias/HEAD").is_err());
    }
    let ro_sb: SandboxEngine = SandboxEngine::new(SandboxPolicy::read_only(repo.clone()));
    assert!(
        execute_delete_file_with_sandbox(&ro_sb, &repo, "README.md")
            .unwrap_err()
            .contains("sandbox denied")
    );
    assert!(
        execute_move_file_with_sandbox(&ro_sb, &repo, "README.md", "moved.md")
            .unwrap_err()
            .contains("sandbox denied")
    );
    let mut deny_dst_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    deny_dst_pol
        .get_mut_denied_paths()
        .push(repo.join("locked.txt"));
    let deny_dst_sb: SandboxEngine = SandboxEngine::new(deny_dst_pol);
    assert!(
        execute_move_file_with_sandbox(&deny_dst_sb, &repo, "README.md", "locked.txt")
            .unwrap_err()
            .contains("sandbox denied")
    );
    assert!(
        execute_glob_files(Path::new("/tmp/bad\0root"), "*", None, 10)
            .unwrap()
            .is_empty()
    );
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(repo.join(".euv-agent/memory.json"));
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let (denied_img, denied_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_INSPECT_IMAGE,
            &json!({"path": ".env"}),
        )
        .unwrap();
    assert!(!denied_mut);
    assert!(denied_img.contains("sandbox denied"));
    let (missing_img, missing_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_INSPECT_IMAGE,
            &json!({"path": "missing.png"}),
        )
        .unwrap();
    assert!(!missing_mut);
    let parsed_missing: Value = from_str(&missing_img).unwrap();
    assert_eq!(
        parsed_missing.get("ok").and_then(Value::as_bool),
        Some(false)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn omni_tools_parity_new_ten_tools_and_plan_readonly_guards_work() {
    let repo: PathBuf = make_temp_dir("omni-parity-10");
    init_sample_git_repo(&repo);
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("Library/Noise")).unwrap();
    fs::write(repo.join("Library/Noise/ignored.rs"), "fn nope() {}\n").unwrap();
    fs::write(
        repo.join("src/sample.rs"),
        "pub struct Demo {}\npub fn alpha() -> i32 { 1 }\npub fn beta() -> i32 { 2 }\n",
    )
    .unwrap();
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(repo.join(".euv-agent/memory.json"));
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let ro_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol.clone());
        ro_engine.set_sandbox_policy(pol);
    }
    let (dir_ro, dir_ro_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &ro_engine,
            &mem_store,
            TOOL_CREATE_DIRECTORY,
            &json!({"path": "nested/dir"}),
        )
        .unwrap();
    assert!(!dir_ro_mut);
    assert!(dir_ro.contains(OMNI_ERR_CODE_DENIED));
    let (dir_ok, dir_ok_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_CREATE_DIRECTORY,
            &json!({"path": "nested/dir"}),
        )
        .unwrap();
    assert!(dir_ok_mut);
    assert!(dir_ok.contains("\"ok\":true"));
    assert!(repo.join("nested/dir").is_dir());
    let (copy_ok, copy_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_COPY_FILE,
        &json!({"from": "src/sample.rs", "to": "nested/dir/sample_copy.rs"}),
    )
    .unwrap();
    assert!(copy_mut);
    assert!(copy_ok.contains("\"ok\":true"));
    let (copy_dup, copy_dup_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_COPY_FILE,
            &json!({"from": "src/sample.rs", "to": "nested/dir/sample_copy.rs", "overwrite": false}),
        )
        .unwrap();
    assert!(!copy_dup_mut);
    assert!(copy_dup.contains("\"ok\":false"));
    let (copy_over, copy_over_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_COPY_FILE,
            &json!({"from": "src/sample.rs", "to": "nested/dir/sample_copy.rs", "overwrite": true}),
        )
        .unwrap();
    assert!(copy_over_mut);
    assert!(copy_over.contains("\"ok\":true"));
    let (me_fail, me_fail_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_MULTI_EDIT_FILE,
            &json!({
                "path": "src/sample.rs",
                "edits": [
                    {"old_text": "1", "new_text": "10"},
                    {"old_text": "NONEXISTENT_TOKEN", "new_text": "20"}
                ]
            }),
        )
        .unwrap();
    assert!(!me_fail_mut);
    assert!(me_fail.contains("\"ok\":false"));
    assert!(
        fs::read_to_string(repo.join("src/sample.rs"))
            .unwrap()
            .contains("{ 1 }")
    );
    let (me_ok, me_ok_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MULTI_EDIT_FILE,
        &json!({
            "path": "src/sample.rs",
            "edits": [
                {"old_text": "{ 1 }", "new_text": "{ 10 }"},
                {"old_text": "{ 2 }", "new_text": "{ 20 }"}
            ]
        }),
    )
    .unwrap();
    assert!(me_ok_mut);
    assert!(me_ok.contains("\"applied_edits\":2"));
    let after_me: String = fs::read_to_string(repo.join("src/sample.rs")).unwrap();
    assert!(after_me.contains("{ 10 }") && after_me.contains("{ 20 }"));
    let codex_patch: &str = "*** Begin Patch\n*** Add File: src/added.rs\n+pub fn gamma() -> i32 { 30 }\n*** Update File: src/sample.rs\n@@\n pub struct Demo {}\n-pub fn alpha() -> i32 { 10 }\n+pub fn alpha() -> i32 { 100 }\n*** Delete File: nested/dir/sample_copy.rs\n*** End Patch\n";
    let (patch_ro, patch_ro_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &ro_engine,
            &mem_store,
            TOOL_APPLY_PATCH,
            &json!({"patch": codex_patch}),
        )
        .unwrap();
    assert!(!patch_ro_mut);
    assert!(patch_ro.contains(OMNI_ERR_CODE_DENIED));
    let (patch_ok, patch_ok_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_APPLY_PATCH,
            &json!({"patch": codex_patch}),
        )
        .unwrap();
    assert!(patch_ok_mut);
    let patch_val: Value = from_str(&patch_ok).unwrap();
    assert_eq!(patch_val["ok"].as_bool(), Some(true));
    assert!(repo.join("src/added.rs").is_file());
    assert!(!repo.join("nested/dir/sample_copy.rs").exists());
    assert!(
        fs::read_to_string(repo.join("src/sample.rs"))
            .unwrap()
            .contains("{ 100 }")
    );
    let unified_patch: &str = "--- a/src/added.rs\n+++ b/src/added.rs\n@@ -1,1 +1,1 @@\n-pub fn gamma() -> i32 { 30 }\n+pub fn gamma() -> i32 { 300 }\n";
    let (up_ok, up_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_APPLY_PATCH,
        &json!({"patch": unified_patch}),
    )
    .unwrap();
    assert!(up_mut);
    assert!(up_ok.contains("\"ok\":true"));
    assert!(
        fs::read_to_string(repo.join("src/added.rs"))
            .unwrap()
            .contains("{ 300 }")
    );
    let (br_out, br_mut, br_apr): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_BATCH_READ_FILES,
            &json!({
                "files": [
                    {"path": "src/sample.rs", "start_line": 1, "end_line": 2},
                    {"path": "src/added.rs"},
                    {"path": "src/missing.rs"}
                ]
            }),
        )
        .unwrap();
    assert!(!br_mut);
    assert!(br_apr.is_none());
    let br_val: Value = from_str(&br_out).unwrap();
    assert_eq!(br_val["ok"].as_bool(), Some(true));
    assert_eq!(br_val["files"].as_array().unwrap().len(), 3);
    assert_eq!(br_val["files"][0]["ok"].as_bool(), Some(true));
    assert_eq!(br_val["files"][2]["ok"].as_bool(), Some(false));
    let (br_esc_out, _, br_esc_apr): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_BATCH_READ_FILES,
            &json!({
                "files": [
                    {"path": "src/sample.rs", "start_line": 1, "end_line": 2},
                    {"path": "../escape.txt"}
                ]
            }),
        )
        .unwrap();
    assert!(br_esc_apr.is_some());
    let br_esc_val: Value = from_str(&br_esc_out).unwrap();
    assert_eq!(br_esc_val["ok"].as_bool(), Some(false));
    let (outline_out, outline_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_FILE_OUTLINE,
            &json!({"path": "src/sample.rs"}),
        )
        .unwrap();
    assert!(!outline_mut);
    let outline_val: Value = from_str(&outline_out).unwrap();
    assert_eq!(outline_val["count"].as_u64(), Some(3));
    let (stat_out, stat_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_FILE_STAT,
            &json!({"path": "src/sample.rs"}),
        )
        .unwrap();
    assert!(!stat_mut);
    let stat_val: Value = from_str(&stat_out).unwrap();
    assert_eq!(stat_val["exists"].as_bool(), Some(true));
    assert_eq!(stat_val["language"].as_str(), Some(LANG_RUST));
    let (branch_out, branch_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_GIT_BRANCH, &json!({})).unwrap();
    assert!(!branch_mut);
    let branch_val: Value = from_str(&branch_out).unwrap();
    assert_eq!(branch_val["ok"].as_bool(), Some(true));
    assert!(!branch_val["branches"].as_array().unwrap().is_empty());
    let (show_bad, show_bad_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_GIT_SHOW,
            &json!({"rev": "--stat"}),
        )
        .unwrap();
    assert!(!show_bad_mut);
    assert!(show_bad.contains("\"ok\":false"));
    let (show_ok, show_ok_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_GIT_SHOW, &json!({"rev": "HEAD"})).unwrap();
    assert!(!show_ok_mut);
    assert!(show_ok.contains("\"ok\":true"));
    let (ask_bad, ask_bad_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_ASK_USER_QUESTION,
            &json!({"question": "Pick one", "options": ["Only one"]}),
        )
        .unwrap();
    assert!(!ask_bad_mut);
    assert!(ask_bad.contains("\"ok\":false"));
    let (ask_ok, ask_ok_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_ASK_USER_QUESTION,
            &json!({"question": "Choose backend", "options": ["SQLite", "Postgres"], "multi_select": false}),
        )
        .unwrap();
    assert!(!ask_ok_mut);
    let ask_val: Value = from_str(&ask_ok).unwrap();
    assert_eq!(ask_val["awaiting_user_input"].as_bool(), Some(true));
    assert_eq!(ask_val["options"].as_array().unwrap().len(), 2);
    let (glob_out, glob_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_GLOB_FILES,
            &json!({"pattern": "**/*.rs"}),
        )
        .unwrap();
    assert!(!glob_mut);
    assert!(glob_out.contains("src/sample.rs"));
    assert!(!glob_out.contains("Library/Noise/ignored.rs"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}

#[test]
fn omni_tools_parity_error_branches_sandbox_denials_and_edge_cases() {
    let repo: PathBuf = make_temp_dir("omni-parity-edges");
    init_sample_git_repo(&repo);
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::write(repo.join("src/dup.txt"), "dup\ndup\nkeep\n").unwrap();
    fs::write(repo.join("src/big.txt"), "A".repeat(40_000)).unwrap();
    fs::write(repo.join("src/del.txt"), "bye\n").unwrap();
    let _: Output = Command::new("git")
        .args(["add", "."])
        .current_dir(&repo)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["commit", "-m", "add big file"])
        .current_dir(&repo)
        .output()
        .unwrap();
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(repo.join(".euv-agent/memory.json"));
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let ro_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    let ro_sb: SandboxEngine = SandboxEngine::new(SandboxPolicy::read_only(repo.clone()));
    let mut deny_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    deny_pol
        .get_mut_denied_paths()
        .push(repo.join("src/dup.txt"));
    let deny_sb: SandboxEngine = SandboxEngine::new(deny_pol);
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol.clone());
        ro_engine.set_sandbox_policy(pol);
    }
    let (me_ro, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &ro_engine,
        &mem_store,
        TOOL_MULTI_EDIT_FILE,
        &json!({"path": "src/dup.txt", "edits": [{"old_text": "keep", "new_text": "k"}]}),
    )
    .unwrap();
    assert!(me_ro.contains(OMNI_ERR_CODE_DENIED));
    assert!(execute_multi_edit_file_with_sandbox(&ro_sb, &repo, "src/dup.txt", &[]).is_err());
    assert!(
        execute_multi_edit_file_with_sandbox(
            &ro_sb,
            &repo,
            "src/dup.txt",
            &[json!({"old_text": "keep", "new_text": "k"})]
        )
        .is_err()
    );
    let (me_empty_old, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MULTI_EDIT_FILE,
        &json!({"path": "src/dup.txt", "edits": [{"old_text": "", "new_text": "x"}]}),
    )
    .unwrap();
    assert!(me_empty_old.contains("\"ok\":false"));
    let (me_missing, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MULTI_EDIT_FILE,
        &json!({"path": "src/no_file.txt", "edits": [{"old_text": "a", "new_text": "b"}]}),
    )
    .unwrap();
    assert!(me_missing.contains("\"ok\":false"));
    let (me_ambig, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MULTI_EDIT_FILE,
        &json!({"path": "src/dup.txt", "edits": [{"old_text": "dup", "new_text": "one"}]}),
    )
    .unwrap();
    assert!(me_ambig.contains("\"ok\":false"));
    let (me_all, me_all_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MULTI_EDIT_FILE,
        &json!({"path": "src/dup.txt", "edits": [{"old_text": "dup", "new_text": "one", "replace_all": true}]}),
    )
    .unwrap();
    assert!(me_all_mut);
    assert!(me_all.contains("\"total_replacements\":2"));
    assert!(execute_apply_patch_with_sandbox(&ro_sb, &repo, "   ").is_err());
    assert!(execute_apply_patch_with_sandbox(&ro_sb, &repo, "plain text").is_err());
    assert!(
        execute_apply_patch_with_sandbox(
            &ro_sb,
            &repo,
            "*** Begin Patch\n*** Add File: src/x.txt\n+hi\n*** End Patch\n"
        )
        .is_err()
    );
    let bad_hunk_patch: &str =
        "*** Begin Patch\n*** Update File: src/dup.txt\n@@\n-MISSING\n+NEW\n*** End Patch\n";
    let (ph_err, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_APPLY_PATCH,
        &json!({"patch": bad_hunk_patch}),
    )
    .unwrap();
    assert!(ph_err.contains("\"ok\":false"));
    let missing_upd_patch: &str =
        "*** Begin Patch\n*** Update File: src/absent.txt\n@@\n-a\n+b\n*** End Patch\n";
    let (pm_err, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_APPLY_PATCH,
        &json!({"patch": missing_upd_patch}),
    )
    .unwrap();
    assert!(pm_err.contains("\"ok\":false"));
    let del_dir_patch: &str = "*** Begin Patch\n*** Delete File: src\n*** End Patch\n";
    let (pd_err, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_APPLY_PATCH,
        &json!({"patch": del_dir_patch}),
    )
    .unwrap();
    assert!(pd_err.contains("\"ok\":false"));
    let unified_add_del: &str = "--- /dev/null\n+++ b/src/u_new.txt\n@@ -0,0 +1,2 @@\n+line1\n+line2\n\\ No newline at end of file\n--- a/src/del.txt\n+++ /dev/null\n@@ -1,1 +0,0 @@\n-bye\n";
    let (uad_ok, uad_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_APPLY_PATCH,
        &json!({"patch": unified_add_del}),
    )
    .unwrap();
    assert!(uad_mut);
    assert!(uad_ok.contains("\"ok\":true"));
    assert!(repo.join("src/u_new.txt").is_file());
    assert!(!repo.join("src/del.txt").exists());
    let abs_inside_patch: String = format!(
        "*** Begin Patch\n*** Update File: {}\n@@\n-line1\n+line1_abs\n*** End Patch\n",
        repo.join("src/u_new.txt").display()
    );
    let (abs_ok, abs_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_APPLY_PATCH,
        &json!({"patch": abs_inside_patch}),
    )
    .unwrap();
    assert!(abs_mut);
    assert!(abs_ok.contains("\"ok\":true"));
    assert!(
        fs::read_to_string(repo.join("src/u_new.txt"))
            .unwrap()
            .contains("line1_abs")
    );
    let abs_outside_patch: &str =
        "*** Begin Patch\n*** Add File: /etc/euv_agent_forbidden.txt\n+nope\n*** End Patch\n";
    let (abs_out_err, abs_out_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_APPLY_PATCH,
            &json!({"patch": abs_outside_patch}),
        )
        .unwrap();
    assert!(!abs_out_mut);
    assert!(abs_out_err.contains("\"ok\":false"));
    let (br_empty, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_BATCH_READ_FILES,
        &json!({"files": []}),
    )
    .unwrap();
    assert!(br_empty.contains("\"ok\":false"));
    let br_deny: Value = execute_batch_read_files_with_sandbox(
        &deny_sb,
        &repo,
        &[
            json!({"path": "src/dup.txt"}),
            json!({"path": "src/missing.txt"}),
            json!({"path": "src/big.txt"}),
            json!({"path": "src/big.txt"}),
            json!({"path": "src/u_new.txt", "start_line": 99}),
        ],
    )
    .unwrap();
    assert_eq!(br_deny["truncated"].as_bool(), Some(true));
    assert_eq!(br_deny["files"][0]["ok"].as_bool(), Some(false));
    assert_eq!(br_deny["files"][1]["ok"].as_bool(), Some(false));
    assert!(execute_file_outline_with_sandbox(&deny_sb, &repo, "src/dup.txt", 10).is_err());
    assert!(execute_file_stat_with_sandbox(&deny_sb, &repo, "src/dup.txt").is_err());
    assert!(execute_create_directory_with_sandbox(&ro_sb, &repo, "new_dir").is_err());
    let (copy_ro, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &ro_engine,
        &mem_store,
        TOOL_COPY_FILE,
        &json!({"from": "src/dup.txt", "to": "src/c.txt"}),
    )
    .unwrap();
    assert!(copy_ro.contains(OMNI_ERR_CODE_DENIED));
    assert!(
        execute_copy_file_with_sandbox(&deny_sb, &repo, "src/dup.txt", "src/c.txt", false).is_err()
    );
    assert!(
        execute_copy_file_with_sandbox(&ro_sb, &repo, "src/u_new.txt", "src/c.txt", false).is_err()
    );
    let (copy_missing, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_COPY_FILE,
        &json!({"from": "src/nope.txt", "to": "src/c.txt"}),
    )
    .unwrap();
    assert!(copy_missing.contains("\"ok\":false"));
    let (copy_dir, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_COPY_FILE,
        &json!({"from": "src", "to": "src/c.txt"}),
    )
    .unwrap();
    assert!(copy_dir.contains("\"ok\":false"));
    let (show_trunc, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_GIT_SHOW, &json!({"rev": ""})).unwrap();
    let show_val: Value = from_str(&show_trunc).unwrap();
    assert_eq!(show_val["ok"].as_bool(), Some(true));
    assert_eq!(show_val["truncated"].as_bool(), Some(true));
    let non_git: PathBuf = make_temp_dir("omni-non-git");
    let non_git_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        non_git.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = non_git_engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        non_git_engine.set_sandbox_policy(pol);
    }
    let (br_err, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&non_git_engine, &mem_store, TOOL_GIT_BRANCH, &json!({})).unwrap();
    assert!(br_err.contains("\"ok\":false"));
    let (sh_err, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &non_git_engine,
        &mem_store,
        TOOL_GIT_SHOW,
        &json!({"rev": "HEAD"}),
    )
    .unwrap();
    assert!(sh_err.contains("\"ok\":false"));
    let (ask_empty_q, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_ASK_USER_QUESTION,
        &json!({"question": "   ", "options": ["A", "B"]}),
    )
    .unwrap();
    assert!(ask_empty_q.contains("\"ok\":false"));
    let (glob_cap, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_GLOB_FILES,
        &json!({"pattern": "**/*", "max_results": 1}),
    )
    .unwrap();
    assert!(glob_cap.contains("\"truncated\":true"));
    let (glob_esc, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_GLOB_FILES,
        &json!({"pattern": "*", "path": "../escape"}),
    )
    .unwrap();
    assert!(glob_esc.contains("\"ok\":false"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&non_git);
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}

#[cfg(target_os = "linux")]
fn write_linux_clipboard_stub(dir: &Path, name: &str, script: &str) {
    fs::create_dir_all(dir).unwrap();
    let tmp: PathBuf = dir.join(format!(".{name}.tmp"));
    let target: PathBuf = dir.join(name);
    fs::write(&tmp, script).unwrap();
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)).unwrap();
    fs::rename(&tmp, &target).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn linux_clipboard_read_and_write_fallbacks_cover_wl_xclip_xsel_and_errors() {
    let _guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    let root: PathBuf = make_temp_dir("linux-clip-fallbacks");
    let prev_path: Option<OsString> = env::var_os(VOICE_ENV_PATH);
    let outcome: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
        let wl_dir: PathBuf = root.join("case-wl");
        let wl_capture: PathBuf = root.join("wl-captured.txt");
        write_linux_clipboard_stub(
            &wl_dir,
            CMD_WL_PASTE,
            "#!/bin/sh\nprintf '%s' 'from-wl-paste'\nexit 0\n",
        );
        write_linux_clipboard_stub(
            &wl_dir,
            CMD_WL_COPY,
            &format!(
                "#!/bin/sh\nIFS= read -r line || true\nprintf '%s' \"$line\" > '{}'\nexit 0\n",
                wl_capture.display()
            ),
        );
        unsafe {
            env::set_var(VOICE_ENV_PATH, &wl_dir);
        }
        assert_eq!(clipboard_read().unwrap(), "from-wl-paste");
        clipboard_write("hello-wl").unwrap();
        assert_eq!(fs::read_to_string(&wl_capture).unwrap(), "hello-wl");
        let xclip_dir: PathBuf = root.join("case-xclip");
        let xclip_capture: PathBuf = root.join("xclip-captured.txt");
        write_linux_clipboard_stub(&xclip_dir, CMD_WL_PASTE, "#!/bin/sh\nexit 1\n");
        write_linux_clipboard_stub(&xclip_dir, CMD_WL_COPY, "#!/bin/sh\nexit 1\n");
        write_linux_clipboard_stub(
            &xclip_dir,
            CMD_XCLIP,
            &format!(
                "#!/bin/sh\nif [ \"$3\" = \"-o\" ]; then\n  printf '%s' 'from-xclip'\n  exit 0\nfi\nIFS= read -r line || true\nprintf '%s' \"$line\" > '{}'\nexit 0\n",
                xclip_capture.display()
            ),
        );
        unsafe {
            env::set_var(VOICE_ENV_PATH, &xclip_dir);
        }
        assert_eq!(clipboard_read().unwrap(), "from-xclip");
        clipboard_write("hello-xclip").unwrap();
        assert_eq!(fs::read_to_string(&xclip_capture).unwrap(), "hello-xclip");
        let xsel_ok_dir: PathBuf = root.join("case-xsel-ok");
        let xsel_capture: PathBuf = root.join("xsel-captured.txt");
        write_linux_clipboard_stub(&xsel_ok_dir, CMD_XCLIP, "#!/bin/sh\nexit 1\n");
        write_linux_clipboard_stub(
            &xsel_ok_dir,
            CMD_XSEL,
            &format!(
                "#!/bin/sh\nif [ \"$2\" = \"--output\" ]; then\n  printf '%s' 'from-xsel'\n  exit 0\nfi\nIFS= read -r line || true\nprintf '%s' \"$line\" > '{}'\nexit 0\n",
                xsel_capture.display()
            ),
        );
        unsafe {
            env::set_var(VOICE_ENV_PATH, &xsel_ok_dir);
        }
        assert_eq!(clipboard_read().unwrap(), "from-xsel");
        clipboard_write("hello-xsel").unwrap();
        assert_eq!(fs::read_to_string(&xsel_capture).unwrap(), "hello-xsel");
        let xsel_err_dir: PathBuf = root.join("case-xsel-err");
        write_linux_clipboard_stub(
            &xsel_err_dir,
            CMD_XSEL,
            "#!/bin/sh\nIFS= read -r _ || true\nprintf '%s\\n' 'no x11 display' >&2\nexit 1\n",
        );
        unsafe {
            env::set_var(VOICE_ENV_PATH, &xsel_err_dir);
        }
        let read_err: String = clipboard_read().unwrap_err();
        assert!(read_err.contains("xsel exited with error: no x11 display"));
        let write_err: String = clipboard_write("hello-fail").unwrap_err();
        assert!(write_err.contains("xsel exited with error: no x11 display"));
        let empty_dir: PathBuf = root.join("case-empty");
        fs::create_dir_all(&empty_dir).unwrap();
        unsafe {
            env::set_var(VOICE_ENV_PATH, &empty_dir);
        }
        let missing_read: String = clipboard_read().unwrap_err();
        assert!(missing_read.contains("wl-paste/xclip/xsel"));
        let missing_write: String = clipboard_write("hello-missing").unwrap_err();
        assert!(missing_write.contains("wl-copy/xclip/xsel"));
    }));
    unsafe {
        match prev_path {
            Some(val) => env::set_var(VOICE_ENV_PATH, val),
            None => env::remove_var(VOICE_ENV_PATH),
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    assert!(outcome.is_ok(), "linux clipboard fallback test panicked");
}

#[test]
fn omni_http_tools_enforce_sandbox_network_policy_for_all_modes() {
    let repo: PathBuf = make_temp_dir("omni-net-policy");
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(repo.join("memory.json"));
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let (base_url, handle): (String, JoinHandle<()>) = spawn_loopback_web_server();
    let mut deny_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    let _: &mut SandboxPolicy = deny_pol.set_network(SandboxNetworkPolicy::DenyAll);
    engine.set_sandbox_policy(deny_pol);
    let (ws_deny, ws_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_WEB_SEARCH,
        &json!({"query": "rust"}),
    )
    .unwrap();
    assert!(!ws_mut);
    assert!(ws_deny.contains("network egress is denied by sandbox policy"));
    let (wf_deny, wf_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_WEB_FETCH,
        &json!({"url": format!("{base_url}/article")}),
    )
    .unwrap();
    assert!(!wf_mut);
    assert!(wf_deny.contains("network egress is denied by sandbox policy"));
    let (hr_deny, hr_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_HTTP_REQUEST_CALL,
        &json!({"method": "GET", "url": format!("{base_url}/article")}),
    )
    .unwrap();
    assert!(!hr_mut);
    assert!(hr_deny.contains("network egress is denied by sandbox policy"));
    let mut loopback_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    let _: &mut SandboxPolicy = loopback_pol.set_network(SandboxNetworkPolicy::LoopbackOnly);
    engine.set_sandbox_policy(loopback_pol);
    let (ws_ext_deny, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_WEB_SEARCH,
        &json!({"query": "rust"}),
    )
    .unwrap();
    assert!(ws_ext_deny.contains("html.duckduckgo.com"));
    let (wf_ext_deny, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_WEB_FETCH,
        &json!({"url": "https://example.com/page"}),
    )
    .unwrap();
    assert!(wf_ext_deny.contains("example.com"));
    let (wf_bad_url, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_WEB_FETCH, &json!({"url": ""})).unwrap();
    assert!(wf_bad_url.contains("target URL host could not be verified"));
    let (hr_ext_deny, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_HTTP_REQUEST_CALL,
        &json!({"method": "GET", "url": "https://example.com/api"}),
    )
    .unwrap();
    assert!(hr_ext_deny.contains("example.com"));
    let (wf_ok, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_WEB_FETCH,
        &json!({"url": format!("{base_url}/redirect")}),
    )
    .unwrap();
    let wf_val: Value = from_str::<Value>(&wf_ok).unwrap();
    assert_eq!(wf_val["status_code"], json!(200));
    let (ws_ok, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_WEB_SEARCH,
        &json!({"query": "rust", "endpoint": format!("{base_url}/search")}),
    )
    .unwrap();
    let ws_val: Value = from_str::<Value>(&ws_ok).unwrap();
    assert_eq!(ws_val["ok"], json!(true));
    let (hr_ok, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_HTTP_REQUEST_CALL,
        &json!({"method": "GET", "url": format!("{base_url}/article")}),
    )
    .unwrap();
    let hr_val: Value = from_str::<Value>(&hr_ok).unwrap();
    assert_eq!(hr_val["ok"], json!(true));
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    let mut allow_hosts_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    let _: &mut SandboxPolicy =
        allow_hosts_pol.set_network(SandboxNetworkPolicy::AllowHosts(vec![
            "allowed.example.test".to_string(),
            "*.sub.test".to_string(),
        ]));
    let allow_hosts_sb: SandboxEngine = SandboxEngine::new(allow_hosts_pol);
    assert!(
        check_omni_network_egress(
            &allow_hosts_sb,
            TOOL_WEB_FETCH,
            "https://allowed.example.test/v1"
        )
        .is_ok()
    );
    assert!(
        check_omni_network_egress(
            &allow_hosts_sb,
            TOOL_HTTP_REQUEST_CALL,
            "https://api.sub.test/v1"
        )
        .is_ok()
    );
    assert!(
        check_omni_network_egress(
            &allow_hosts_sb,
            TOOL_WEB_FETCH,
            "https://blocked.example.test/v1"
        )
        .is_err()
    );
    assert!(
        check_omni_network_egress(
            &allow_hosts_sb,
            TOOL_WEB_SEARCH,
            DEFAULT_WEB_SEARCH_ENDPOINT
        )
        .is_err()
    );
    let mut restricted_pol: SandboxPolicy =
        SandboxPolicy::restricted(repo.clone(), vec!["echo".to_string()]);
    let _: &mut SandboxPolicy = restricted_pol.set_network(SandboxNetworkPolicy::AllowAll);
    let restricted_sb: SandboxEngine = SandboxEngine::new(restricted_pol);
    assert!(
        check_omni_network_egress(&restricted_sb, TOOL_WEB_FETCH, "http://127.0.0.1:8080/x")
            .is_err()
    );
    let mut allow_all_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    let _: &mut SandboxPolicy = allow_all_pol.set_network(SandboxNetworkPolicy::AllowAll);
    let allow_all_sb: SandboxEngine = SandboxEngine::new(allow_all_pol);
    assert!(
        check_omni_network_egress(&allow_all_sb, TOOL_WEB_FETCH, "https://any.example.test/x")
            .is_ok()
    );
    let (ws_err, ws_err_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_WEB_SEARCH, &json!({"query": ""})).unwrap();
    assert!(!ws_err_mut);
    assert!(ws_err.contains("\"ok\":false"));
    let (wf_err, wf_err_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_WEB_FETCH, &json!({"url": ""})).unwrap();
    assert!(!wf_err_mut);
    assert!(wf_err.contains("\"ok\":false"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}

#[test]
fn parse_git_status_porcelain_output_handles_non_ascii_lines_without_panicking() {
    let raw: &str = "## main\n今天天气真好\n?? 中文文件.txt\n M src/lib.rs\n";
    let snap: GitStatusSnapshot = parse_git_status_porcelain_output(raw);
    assert_eq!(snap.get_branch(), "main");
    assert!(!snap.get_clean());
    assert_eq!(snap.get_entries().len(), 2);
    assert_eq!(snap.get_entries()[0].get_path(), "中文文件.txt");
    assert_eq!(snap.get_entries()[1].get_path(), "src/lib.rs");
}
