use super::*;

fn read_http_request_body(stream: &mut TcpStream) -> (String, String) {
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 2048] = [0_u8; 2048];
    let mut header_end: Option<usize> = None;
    let mut content_length: usize = 0;
    while let Ok(n) = stream.read(&mut chunk) {
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            header_end = Some(pos + 4);
            let hdr_str: String = String::from_utf8_lossy(&raw[..pos]).to_string();
            for line in hdr_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_length = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(h_end) = header_end
            && raw.len() >= h_end + content_length
        {
            break;
        }
    }
    let split_at: usize = header_end.unwrap_or(raw.len());
    let headers: String = String::from_utf8_lossy(&raw[..split_at]).to_string();
    let body: String = String::from_utf8_lossy(&raw[split_at..]).to_string();
    (headers, body)
}

fn spawn_loopback_http_mcp_server(use_sse: bool) -> (String, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let handle: JoinHandle<()> = spawn(move || {
        for _ in 0..6 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let (_headers, body): (String, String) = read_http_request_body(&mut stream);
            let req: Value = from_str(&body).unwrap_or(Value::Null);
            let method: &str = req["method"].as_str().unwrap_or("");
            let id: u64 = req["id"].as_u64().unwrap_or(0);
            if method == MCP_CLIENT_METHOD_INITIALIZED {
                let resp: &str =
                    "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
                continue;
            }
            let payload_json: String = match method {
                MCP_CLIENT_METHOD_INITIALIZE => format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"protocolVersion":"2024-11-05","capabilities":{{"tools":{{}}}},"serverInfo":{{"name":"mock-http-mcp","version":"1.0.0"}}}}}}"#
                ),
                MCP_CLIENT_METHOD_TOOLS_LIST => format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"tools":[{{"name":"echo_upper","description":"Uppercases input text","inputSchema":{{"type":"object","properties":{{"text":{{"type":"string"}}}},"required":["text"]}}}},{{"name":"multiply","description":"Multiplies two integers","inputSchema":{{"type":"object","properties":{{"a":{{"type":"integer"}},"b":{{"type":"integer"}}}}}}}}]}}}}"#
                ),
                MCP_CLIENT_METHOD_TOOLS_CALL => {
                    let tool: &str = req["params"]["name"].as_str().unwrap_or("");
                    if tool == "echo_upper" {
                        let text: String = req["params"]["arguments"]["text"]
                            .as_str()
                            .unwrap_or("")
                            .to_uppercase();
                        format!(
                            r#"{{"jsonrpc":"2.0","id":{id},"result":{{"content":[{{"type":"text","text":"{text}"}}],"isError":false}}}}"#
                        )
                    } else {
                        let a: i64 = req["params"]["arguments"]["a"].as_i64().unwrap_or(0);
                        let b: i64 = req["params"]["arguments"]["b"].as_i64().unwrap_or(0);
                        let prod: i64 = a * b;
                        format!(
                            r#"{{"jsonrpc":"2.0","id":{id},"result":{{"content":[{{"type":"text","text":"product={prod}"}}],"isError":false}}}}"#
                        )
                    }
                }
                _ => format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"unknown method"}}}}"#
                ),
            };
            let http_resp: String = if use_sse {
                let sse_body: String = format!("event: message\ndata: {payload_json}\n\n");
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nMcp-Session-Id: sess-sse-99\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse_body}",
                    sse_body.len()
                )
            } else {
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: sess-json-42\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload_json}",
                    payload_json.len()
                )
            };
            let _: Result<(), io::Error> = stream.write_all(http_resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (format!("http://{addr}/mcp"), handle)
}

#[test]
fn http_mcp_client_handles_json_and_sse_initialize_list_and_call() {
    let (json_url, json_handle): (String, JoinHandle<()>) = spawn_loopback_http_mcp_server(false);
    let manager: McpClientManager = McpClientManager::create();
    let spec: McpServerSpec = McpServerSpec::http("http-json-srv".to_string(), json_url);
    let tools: Vec<McpDiscoveredTool> = manager.discover_server_tools(&spec).unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0].get_name(), "echo_upper");
    assert_eq!(manager.cached_tools("http-json-srv").len(), 2);
    let schema: Value = mcp_discovered_tool_to_openai_schema(&tools[0]);
    assert_eq!(
        schema["function"]["name"],
        Value::String("echo_upper".to_string())
    );
    let mut args: Map<String, Value> = Map::new();
    let _: Option<Value> = args.insert("text".to_string(), Value::String("omni agent".to_string()));
    let call_out: String = manager
        .call_mcp_tool(&spec, "echo_upper", &Value::Object(args))
        .unwrap();
    assert_eq!(call_out, "OMNI AGENT");
    let _: Result<(), Box<dyn Any + Send>> = json_handle.join();
    let (sse_url, sse_handle): (String, JoinHandle<()>) = spawn_loopback_http_mcp_server(true);
    let sse_spec: McpServerSpec = McpServerSpec::http("http-sse-srv".to_string(), sse_url);
    let sse_tools: Vec<McpDiscoveredTool> = manager.discover_server_tools(&sse_spec).unwrap();
    assert_eq!(sse_tools.len(), 2);
    let mut mul_args: Map<String, Value> = Map::new();
    let _: Option<Value> = mul_args.insert("a".to_string(), Value::from(6));
    let _: Option<Value> = mul_args.insert("b".to_string(), Value::from(7));
    let mul_out: String = manager
        .call_mcp_tool(&sse_spec, "multiply", &Value::Object(mul_args))
        .unwrap();
    assert_eq!(mul_out, "product=42");
    let _: Result<(), Box<dyn Any + Send>> = sse_handle.join();
    manager.clear_cache();
    assert!(manager.cached_tools("http-json-srv").is_empty());
}

#[test]
fn stdio_mcp_client_performs_real_child_process_jsonrpc_handshake_list_and_call() {
    let py_script: &str = "import sys, json\nfor line in sys.stdin:\n    line = line.strip()\n    if not line: continue\n    msg = json.loads(line)\n    m = msg.get('method')\n    if m == 'notifications/initialized': continue\n    mid = msg.get('id')\n    if m == 'initialize':\n        out = {'jsonrpc':'2.0','id':mid,'result':{'protocolVersion':'2024-11-05','capabilities':{'tools':{}},'serverInfo':{'name':'py-stdio','version':'1.0'}}}\n    elif m == 'tools/list':\n        out = {'jsonrpc':'2.0','id':mid,'result':{'tools':[{'name':'add_numbers','description':'Adds x and y','inputSchema':{'type':'object','properties':{'x':{'type':'integer'},'y':{'type':'integer'}},'required':['x','y']}}]}}\n    elif m == 'tools/call':\n        a = msg.get('params',{}).get('arguments',{})\n        total = int(a.get('x',0)) + int(a.get('y',0))\n        out = {'jsonrpc':'2.0','id':mid,'result':{'content':[{'type':'text','text':f'sum={total}'}],'isError':False}}\n    else:\n        out = {'jsonrpc':'2.0','id':mid,'error':{'code':-32601,'message':'unknown'}}\n    sys.stdout.write(json.dumps(out) + '\\n')\n    sys.stdout.flush()\n";
    let spec: McpServerSpec = McpServerSpec::stdio(
        "local-stdio-py".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_script.to_string()],
    );
    let manager: McpClientManager = McpClientManager::create();
    let tools: Vec<McpDiscoveredTool> = manager.discover_server_tools(&spec).unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].get_server_name(), "local-stdio-py");
    assert_eq!(tools[0].get_name(), "add_numbers");
    assert_eq!(tools[0].get_description(), "Adds x and y");
    let mut call_args: Map<String, Value> = Map::new();
    let _: Option<Value> = call_args.insert("x".to_string(), Value::from(19));
    let _: Option<Value> = call_args.insert("y".to_string(), Value::from(23));
    let output: String = manager
        .call_mcp_tool(&spec, "add_numbers", &Value::Object(call_args))
        .unwrap();
    assert_eq!(output, "sum=42");
    assert_eq!(manager.shutdown_stdio_pool(), 1);
    assert_eq!(manager.stdio_pool().active_count(), 0);
}

#[test]
fn stdio_mcp_pool_reuses_pid_reconnects_on_crash_evicts_and_shuts_down_cleanly() {
    let py_script: &str = "import sys, os, json\ninit_count = 0\ntag = os.environ.get('MCP_TAG', 'v1')\nfor line in sys.stdin:\n    line = line.strip()\n    if not line: continue\n    msg = json.loads(line)\n    m = msg.get('method')\n    if m == 'notifications/initialized': continue\n    mid = msg.get('id')\n    if m == 'initialize':\n        init_count += 1\n        out = {'jsonrpc':'2.0','id':mid,'result':{'protocolVersion':'2024-11-05','capabilities':{'tools':{}},'serverInfo':{'name':'pool-py','version':'1.0'}}}\n    elif m == 'tools/list':\n        out = {'jsonrpc':'2.0','id':mid,'result':{'tools':[{'name':'info','description':'Returns pid and init count','inputSchema':{'type':'object','properties':{}}}]}}\n    elif m == 'tools/call':\n        t = msg.get('params',{}).get('name','')\n        if t == 'crash_after':\n            os._exit(1)\n        elif t == 'exit_after_reply':\n            out = {'jsonrpc':'2.0','id':mid,'result':{'content':[{'type':'text','text':'bye'}],'isError':False}}\n            sys.stdout.write(json.dumps(out) + '\\n')\n            sys.stdout.flush()\n            os._exit(0)\n        elif t == 'fail_rpc':\n            out = {'jsonrpc':'2.0','id':mid,'error':{'code':-32000,'message':'app error'}}\n        else:\n            payload = json.dumps({'pid':os.getpid(),'init_count':init_count,'tag':tag})\n            out = {'jsonrpc':'2.0','id':mid,'result':{'content':[{'type':'text','text':payload}],'isError':False}}\n    else:\n        out = {'jsonrpc':'2.0','id':mid,'error':{'code':-32601,'message':'unknown'}}\n    sys.stdout.write(json.dumps(out) + '\\n')\n    sys.stdout.flush()\n";
    let mut spec_a: McpServerSpec = McpServerSpec::stdio(
        "srv-a".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_script.to_string()],
    );
    let mut env_v1: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = env_v1.insert("MCP_TAG".to_string(), "v1".to_string());
    let _: &mut McpServerSpec = spec_a.set_env(env_v1);
    let pool: McpStdioPool = McpStdioPool::with_config(2, Duration::from_secs(30));
    let manager: McpClientManager = McpClientManager::with_stdio_pool(pool);
    let listed: Vec<McpDiscoveredTool> = manager.discover_server_tools(&spec_a).unwrap();
    let schema: Value = McpClientManager::tool_to_openai_schema(&listed[0]);
    assert_eq!(
        schema["function"]["name"],
        Value::String("info".to_string())
    );
    let pid_after_list: u32 = manager.stdio_pool().server_pid("srv-a").expect("pid");
    let first_raw: String = manager.call_mcp_tool(&spec_a, "info", &json!({})).unwrap();
    let first: Value = from_str(&first_raw).unwrap();
    assert_eq!(first["pid"], Value::from(pid_after_list));
    assert_eq!(first["init_count"], Value::from(1));
    assert_eq!(first["tag"], Value::String("v1".to_string()));
    let second_raw: String = manager.call_mcp_tool(&spec_a, "info", &json!({})).unwrap();
    let second: Value = from_str(&second_raw).unwrap();
    assert_eq!(second["pid"], Value::from(pid_after_list));
    assert_eq!(second["init_count"], Value::from(1));
    let rpc_err: String = manager
        .call_mcp_tool(&spec_a, "fail_rpc", &json!({}))
        .expect_err("rpc error");
    assert!(rpc_err.contains("app error"));
    assert_eq!(
        manager.stdio_pool().server_pid("srv-a"),
        Some(pid_after_list)
    );
    let crash_err: String = manager
        .call_mcp_tool(&spec_a, "crash_after", &json!({}))
        .expect_err("crash");
    assert!(!crash_err.is_empty());
    let recovered_raw: String = manager.call_mcp_tool(&spec_a, "info", &json!({})).unwrap();
    let recovered: Value = from_str(&recovered_raw).unwrap();
    let recovered_pid: u32 = recovered["pid"].as_u64().unwrap() as u32;
    assert_ne!(recovered_pid, pid_after_list);
    assert_eq!(recovered["init_count"], Value::from(1));
    let mut env_v2: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = env_v2.insert("MCP_TAG".to_string(), "v2".to_string());
    let mut spec_a_v2: McpServerSpec = spec_a.clone();
    let _: &mut McpServerSpec = spec_a_v2.set_env(env_v2);
    let v2_raw: String = manager
        .call_mcp_tool(&spec_a_v2, "info", &json!({}))
        .unwrap();
    let v2: Value = from_str(&v2_raw).unwrap();
    assert_eq!(v2["tag"], Value::String("v2".to_string()));
    assert_ne!(v2["pid"].as_u64().unwrap() as u32, recovered_pid);
    let spec_b: McpServerSpec = McpServerSpec::stdio(
        "srv-b".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_script.to_string()],
    );
    let spec_c: McpServerSpec = McpServerSpec::stdio(
        "srv-c".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_script.to_string()],
    );
    let _: String = manager.call_mcp_tool(&spec_b, "info", &json!({})).unwrap();
    assert_eq!(manager.stdio_pool().active_count(), 2);
    let _: String = manager.call_mcp_tool(&spec_c, "info", &json!({})).unwrap();
    assert_eq!(manager.stdio_pool().active_count(), 2);
    assert!(manager.stdio_pool().server_pid("srv-a").is_none());
    assert!(manager.stdio_pool().remove_server("srv-b"));
    assert!(!manager.stdio_pool().remove_server("srv-missing"));
    assert_eq!(manager.stdio_pool().active_count(), 1);
    assert_eq!(manager.shutdown_stdio_pool(), 1);
    assert_eq!(manager.stdio_pool().active_count(), 0);
    assert!(manager.call_mcp_tool(&spec_c, "info", &json!({})).is_err());
    let short_pool: McpStdioPool = McpStdioPool::with_config(1, Duration::from_millis(25));
    let _: Value = short_pool
        .call(
            &spec_c,
            MCP_CLIENT_METHOD_TOOLS_CALL,
            json!({"name": "info", "arguments": {}}),
        )
        .unwrap();
    assert_eq!(short_pool.active_count(), 1);
    sleep(Duration::from_millis(60));
    assert_eq!(short_pool.evict_idle(), 1);
    assert_eq!(short_pool.active_count(), 0);
    let _: Value = short_pool
        .call(
            &spec_c,
            MCP_CLIENT_METHOD_TOOLS_CALL,
            json!({"name": "info", "arguments": {}}),
        )
        .unwrap();
    assert_eq!(short_pool.clear(), 1);
    assert_eq!(short_pool.active_count(), 0);
    let long_pool: McpStdioPool = McpStdioPool::with_config(2, Duration::from_secs(30));
    let fresh_proto_err: String = long_pool
        .call(
            &spec_c,
            MCP_CLIENT_METHOD_TOOLS_CALL,
            json!({"name": "fail_rpc", "arguments": {}}),
        )
        .expect_err("fresh protocol error");
    assert!(fresh_proto_err.contains("app error"));
    let _: Value = long_pool
        .call(
            &spec_c,
            MCP_CLIENT_METHOD_TOOLS_CALL,
            json!({"name": "exit_after_reply", "arguments": {}}),
        )
        .unwrap();
    let exited_pid: u32 = long_pool.server_pid("srv-c").expect("pid before exit");
    sleep(Duration::from_millis(80));
    let respawned_val: Value = long_pool
        .call(
            &spec_c,
            MCP_CLIENT_METHOD_TOOLS_CALL,
            json!({"name": "info", "arguments": {}}),
        )
        .unwrap();
    assert!(respawned_val.is_object());
    assert_ne!(long_pool.server_pid("srv-c"), Some(exited_pid));
    let unnamed_spec: McpServerSpec = McpServerSpec::stdio(
        String::new(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_script.to_string()],
    );
    assert!(
        long_pool
            .call(
                &unnamed_spec,
                MCP_CLIENT_METHOD_TOOLS_CALL,
                json!({"name": "info", "arguments": {}}),
            )
            .is_ok()
    );
    let empty_cmd_spec: McpServerSpec =
        McpServerSpec::stdio("empty".to_string(), String::new(), Vec::new());
    assert!(
        long_pool
            .call(&empty_cmd_spec, MCP_CLIENT_METHOD_TOOLS_LIST, json!({}))
            .is_err()
    );
    let _: usize = long_pool.clear();
    let shared_out: String = call_mcp_server_tool(&spec_c, "info", &json!({})).unwrap();
    assert!(shared_out.contains("init_count"));
    assert!(McpClientManager::clear_shared_stdio_pool() >= 1);
}

#[test]
fn http_mcp_client_negotiates_protocol_paginates_cursor_and_sends_resolved_headers() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let handle: JoinHandle<Vec<String>> = spawn(move || {
        let mut seen_headers: Vec<String> = Vec::new();
        for _ in 0..5 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let (headers, body): (String, String) = read_http_request_body(&mut stream);
            seen_headers.push(headers);
            let req: Value = from_str(&body).unwrap_or(Value::Null);
            let method: &str = req["method"].as_str().unwrap_or("");
            let id: u64 = req["id"].as_u64().unwrap_or(0);
            if method == MCP_CLIENT_METHOD_INITIALIZED {
                let resp: &str =
                    "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                continue;
            }
            let payload_json: String = if method == MCP_CLIENT_METHOD_INITIALIZE {
                let requested: &str = req["params"]["protocolVersion"].as_str().unwrap_or("");
                if requested == MCP_PROTOCOL_VERSION_LATEST {
                    format!(
                        r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32602,"message":"unsupported version"}}}}"#
                    )
                } else {
                    format!(
                        r#"{{"jsonrpc":"2.0","id":{id},"result":{{"protocolVersion":"2024-11-05","capabilities":{{}}}}}}"#
                    )
                }
            } else if method == MCP_CLIENT_METHOD_TOOLS_LIST {
                let cursor: &str = req["params"]["cursor"].as_str().unwrap_or("");
                if cursor.is_empty() {
                    format!(
                        r#"{{"jsonrpc":"2.0","id":{id},"result":{{"tools":[{{"name":"t1","description":"first","inputSchema":{{}}}}],"nextCursor":"p2"}}}}"#
                    )
                } else if cursor == "p2" {
                    format!(
                        r#"{{"jsonrpc":"2.0","id":{id},"result":{{"tools":[{{"name":"t2","description":"second","inputSchema":{{}}}}],"nextCursor":"p2"}}}}"#
                    )
                } else {
                    format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"tools":[]}}}}"#)
                }
            } else {
                format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"unknown"}}}}"#
                )
            };
            let http_resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: sess-pag-1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload_json}",
                payload_json.len()
            );
            let _: Result<(), io::Error> = stream.write_all(http_resp.as_bytes());
        }
        seen_headers
    });
    let ws: PathBuf = make_temp_dir("mcp-pag-ws");
    fs::write(
        ws.join(".mcp.json"),
        to_string(&json!({
            "mcpServers": {
                "pag": {
                    "url": format!("http://{addr}/mcp"),
                    "headers": {"Authorization": "Bearer pag-tok"}
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();
    let discovered: Vec<DiscoveredMcpServer> = ProgressiveLoader::scan_local_mcp_servers(&ws, None);
    let manager: McpClientManager = McpClientManager::create();
    let tools: Vec<McpDiscoveredTool> = manager
        .discover_discovered_server_tools(&discovered[0], &ws, None)
        .unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0].get_name(), "t1");
    assert_eq!(tools[1].get_name(), "t2");
    let headers: Vec<String> = handle.join().unwrap();
    assert_eq!(headers.len(), 5);
    assert!(
        headers[3]
            .to_ascii_lowercase()
            .contains("authorization: bearer pag-tok")
    );
    assert!(
        headers[4]
            .to_ascii_lowercase()
            .contains("mcp-session-id: sess-pag-1")
    );
    assert!(
        headers[4]
            .to_ascii_lowercase()
            .contains("mcp-protocol-version: 2024-11-05")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn stdio_mcp_framing_timeout_stderr_pagination_and_path_resolution() {
    let body_one: &str = r#"{"jsonrpc":"2.0","id":"7","result":{"framed":true}}"#;
    let body_two: &str = r#"{"jsonrpc":"2.0","id":8,"result":{"ndjson":true}}"#;
    let stream_data: String = format!(
        "startup banner line\nContent-Length: {}\r\nContent-Type: application/json\r\n\r\n{}\n{}\n",
        body_one.len(),
        body_one,
        body_two
    );
    let mut cursor: &[u8] = stream_data.as_bytes();
    let first: Value = read_next_stdio_jsonrpc_message(&mut cursor)
        .unwrap()
        .unwrap();
    assert_eq!(first["result"]["framed"], json!(true));
    let second: Value = read_next_stdio_jsonrpc_message(&mut cursor)
        .unwrap()
        .unwrap();
    assert_eq!(second["result"]["ndjson"], json!(true));
    assert!(read_next_stdio_jsonrpc_message(&mut cursor).is_none());
    let oversized: &str = "Content-Length: 999999999\r\n\r\n";
    let mut over_cursor: &[u8] = oversized.as_bytes();
    assert!(
        read_next_stdio_jsonrpc_message(&mut over_cursor)
            .unwrap()
            .is_err()
    );
    let mut slow_spec: McpServerSpec = McpServerSpec::stdio(
        "slow-srv".to_string(),
        "python3".to_string(),
        vec![
            "-u".to_string(),
            "-c".to_string(),
            "import sys, time; sys.stderr.write('boom-stderr\\n'); sys.stderr.flush(); time.sleep(5)".to_string(),
        ],
    );
    let _: &mut McpServerSpec = slow_spec.set_timeout_ms(120);
    let manager: McpClientManager = McpClientManager::create();
    let timeout_err: String = manager
        .discover_server_tools(&slow_spec)
        .expect_err("timeout");
    assert!(timeout_err.contains("timed out"));
    let home: PathBuf = make_temp_dir("mcp-path-home");
    let nvm_old: PathBuf = home.join(".nvm/versions/node/v18.0.0/bin");
    let nvm_new: PathBuf = home.join(".nvm/versions/node/v22.0.0/bin");
    fs::create_dir_all(&nvm_old).unwrap();
    fs::create_dir_all(&nvm_new).unwrap();
    let bin_file: PathBuf = nvm_new.join("fake-mcp-bin");
    fs::write(&bin_file, "").unwrap();
    let augmented: String = build_augmented_mcp_path(&["/custom/bin", "/custom/bin"], Some(&home));
    let new_pos: usize = augmented.find("v22.0.0").unwrap();
    let old_pos: usize = augmented.find("v18.0.0").unwrap();
    assert!(new_pos < old_pos);
    assert_eq!(
        resolve_command_in_path("fake-mcp-bin", &augmented),
        bin_file
    );
    assert_eq!(
        resolve_command_in_path("/explicit/path/tool", &augmented),
        PathBuf::from("/explicit/path/tool")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let py_pag: &str = "import sys, json\nfor line in sys.stdin:\n    line = line.strip()\n    if not line: continue\n    msg = json.loads(line)\n    m = msg.get('method')\n    if m == 'notifications/initialized': continue\n    mid = msg.get('id')\n    if m == 'initialize':\n        if msg.get('params',{}).get('protocolVersion') == '2025-03-26':\n            out = {'jsonrpc':'2.0','id':mid,'error':{'code':-32602,'message':'old only'}}\n        else:\n            out = {'jsonrpc':'2.0','id':mid,'result':{'protocolVersion':'2024-11-05','capabilities':{}}}\n    else:\n        cur = msg.get('params',{}).get('cursor','')\n        if not cur:\n            out = {'jsonrpc':'2.0','id':str(mid),'result':{'tools':[{'name':'s1','description':'a','inputSchema':{}}],'nextCursor':'c2'}}\n        else:\n            out = {'jsonrpc':'2.0','id':mid,'result':{'tools':[{'name':'s2','description':'b','inputSchema':{}}]}}\n    body = json.dumps(out).encode('utf-8')\n    sys.stdout.buffer.write(f'Content-Length: {len(body)}\\r\\n\\r\\n'.encode('ascii') + body)\n    sys.stdout.buffer.flush()\n";
    let pag_spec: McpServerSpec = McpServerSpec::stdio(
        "stdio-pag-cl".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_pag.to_string()],
    );
    let pag_tools: Vec<McpDiscoveredTool> = manager.discover_server_tools(&pag_spec).unwrap();
    assert_eq!(pag_tools.len(), 2);
    assert_eq!(pag_tools[0].get_name(), "s1");
    assert_eq!(pag_tools[1].get_name(), "s2");
    let _: usize = manager.shutdown_stdio_pool();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mcp_stdio_env_scrubs_host_secrets_and_preserves_explicit_server_env() {
    let mut host: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = host.insert("HOME".to_string(), "/tmp/home".to_string());
    let _: Option<String> = host.insert("LANG".to_string(), "en_US.UTF-8".to_string());
    let _: Option<String> = host.insert("OPENAI_API_KEY".to_string(), "sk-host".to_string());
    let _: Option<String> =
        host.insert("AWS_SECRET_ACCESS_KEY".to_string(), "aws-host".to_string());
    let _: Option<String> = host.insert("SSH_AUTH_SOCK".to_string(), "/tmp/ssh.sock".to_string());
    let _: Option<String> = host.insert("LD_PRELOAD".to_string(), "/tmp/evil.so".to_string());
    let _: Option<String> = host.insert("UNRELATED_HOST_VAR".to_string(), "drop".to_string());
    let mut spec: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = spec.insert(
        "GITHUB_PERSONAL_ACCESS_TOKEN".to_string(),
        "ghp-explicit".to_string(),
    );
    let _: Option<String> = spec.insert("LD_PRELOAD".to_string(), "/tmp/evil2.so".to_string());
    let clean: BTreeMap<String, String> = build_mcp_stdio_env(&host, &spec, "/opt/bin:/usr/bin");
    assert_eq!(clean.get("HOME").map(String::as_str), Some("/tmp/home"));
    assert_eq!(clean.get("LANG").map(String::as_str), Some("en_US.UTF-8"));
    assert_eq!(
        clean.get("PATH").map(String::as_str),
        Some("/opt/bin:/usr/bin")
    );
    assert_eq!(
        clean
            .get("GITHUB_PERSONAL_ACCESS_TOKEN")
            .map(String::as_str),
        Some("ghp-explicit")
    );
    assert!(!clean.contains_key("OPENAI_API_KEY"));
    assert!(!clean.contains_key("AWS_SECRET_ACCESS_KEY"));
    assert!(!clean.contains_key("SSH_AUTH_SOCK"));
    assert!(!clean.contains_key("LD_PRELOAD"));
    assert!(!clean.contains_key("UNRELATED_HOST_VAR"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mcp_client_covers_framing_errors_stderr_trim_cursor_cycle_and_init_exhaustion() {
    struct ErrBufReader {
        fail_on_header: bool,
        sent_len: bool,
    }
    impl Read for ErrBufReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("io-fail"))
        }
    }
    impl BufRead for ErrBufReader {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            let Self {
                fail_on_header,
                sent_len,
            } = *self;
            if fail_on_header && !sent_len {
                Ok(b"Content-Length: 5\r\n")
            } else {
                Err(io::Error::other("io-fail"))
            }
        }
        fn consume(&mut self, amt: usize) {
            let Self { sent_len, .. } = self;
            if amt > 0 {
                *sent_len = true;
            }
        }
    }
    let home: PathBuf = make_temp_dir("mcp-cov-home");
    let nvm_root: PathBuf = home.join(".nvm/versions/node");
    let nvm_bin: PathBuf = nvm_root.join("v20.0.0/bin");
    fs::create_dir_all(&nvm_bin).unwrap();
    fs::write(nvm_root.join("plain-file"), "x").unwrap();
    let nvm_bin_str: String = nvm_bin.to_string_lossy().into_owned();
    let aug: String = build_augmented_mcp_path(&[nvm_bin_str.as_str()], Some(&home));
    assert!(aug.contains(&nvm_bin_str));
    let _: String = build_augmented_mcp_path(&[], None);
    assert_eq!(
        resolve_command_in_path("definitely-missing-mcp-cmd", "::"),
        PathBuf::from("definitely-missing-mcp-cmd")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let mut eof_hdr: &[u8] = b"Content-Length: 5\r\nX-A: 1";
    assert!(read_next_stdio_jsonrpc_message(&mut eof_hdr).is_none());
    let mut short_body: &[u8] = b"Content-Length: 50\r\n\r\nhi";
    assert!(
        read_next_stdio_jsonrpc_message(&mut short_body)
            .unwrap()
            .is_err()
    );
    let mut bad_json: &[u8] = b"Content-Length: 3\r\n\r\nnot\n";
    assert!(read_next_stdio_jsonrpc_message(&mut bad_json).is_none());
    let mut err_first: ErrBufReader = ErrBufReader {
        fail_on_header: false,
        sent_len: false,
    };
    assert!(
        read_next_stdio_jsonrpc_message(&mut err_first)
            .unwrap()
            .is_err()
    );
    let mut err_hdr: ErrBufReader = ErrBufReader {
        fail_on_header: true,
        sent_len: false,
    };
    assert!(
        read_next_stdio_jsonrpc_message(&mut err_hdr)
            .unwrap()
            .is_err()
    );
    let (tx, mut rx): McpStdioResponseChannel = unbounded_channel();
    tx.send(Ok(json!({"jsonrpc": "2.0", "id": null}))).unwrap();
    tx.send(Ok(json!({"jsonrpc": "2.0", "id": 99}))).unwrap();
    tx.send(Err("stream-boom".to_string())).unwrap();
    assert_eq!(
        recv_stdio_jsonrpc_response(&mut rx, 1, Duration::from_millis(200)).unwrap_err(),
        "stream-boom"
    );
    let tail: Arc<RwLock<Vec<u8>>> = Arc::new(RwLock::new(b"hidden".to_vec()));
    let write_guard: RwLockWriteGuard<'_, Vec<u8>> = tail.try_write().unwrap();
    assert_eq!(
        format_mcp_err_with_stderr("base".to_string(), &tail),
        "base"
    );
    drop(write_guard);
    let host_env: BTreeMap<String, String> = BTreeMap::new();
    let mut bad_spec_env: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = bad_spec_env.insert(String::new(), "x".to_string());
    let _: Option<String> = bad_spec_env.insert("A=B".to_string(), "x".to_string());
    let _: Option<String> = bad_spec_env.insert("NUL\0".to_string(), "x".to_string());
    let _: Option<String> = bad_spec_env.insert("OK".to_string(), "v\0".to_string());
    let clean_env: BTreeMap<String, String> = build_mcp_stdio_env(&host_env, &bad_spec_env, "/bin");
    assert_eq!(clean_env.len(), 1);
    let py_loop: &str = "import sys, json\nsys.stderr.write('e' * 8192)\nsys.stderr.flush()\nfor line in sys.stdin:\n    line = line.strip()\n    if not line: continue\n    msg = json.loads(line)\n    m = msg.get('method')\n    if m == 'notifications/initialized': continue\n    mid = msg.get('id')\n    if m == 'initialize':\n        out = {'jsonrpc':'2.0','id':mid,'result':{'protocolVersion':'2025-03-26','capabilities':{}}}\n    else:\n        out = {'jsonrpc':'2.0','id':mid,'result':{'tools':[{'name':'dup','description':'d','inputSchema':{}}],'nextCursor':'loop'}}\n    sys.stdout.write(json.dumps(out) + '\\n')\n    sys.stdout.flush()\n";
    let mut spec_env: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = spec_env.insert("PATH".to_string(), "/usr/bin".to_string());
    let mut loop_spec: McpServerSpec = McpServerSpec::stdio(
        "stdio-loop".to_string(),
        "python3".to_string(),
        vec!["-u".to_string(), "-c".to_string(), py_loop.to_string()],
    );
    let _: &mut McpServerSpec = loop_spec.set_env(spec_env);
    let manager: McpClientManager = McpClientManager::create();
    let loop_tools: Vec<McpDiscoveredTool> = manager.discover_server_tools(&loop_spec).unwrap();
    assert_eq!(loop_tools.len(), 2);
    let _: usize = manager.shutdown_stdio_pool();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let handle: JoinHandle<()> = spawn(move || {
        for _ in 0..MCP_PROTO_VERSIONS.len() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let (_, body): (String, String) = read_http_request_body(&mut stream);
            let req: Value = from_str(&body).unwrap_or(Value::Null);
            let id: u64 = req["id"].as_u64().unwrap_or(0);
            let payload: String = format!(
                r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32602,"message":"nope"}}}}"#
            );
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        }
    });
    let http_spec: McpServerSpec =
        McpServerSpec::http("http-fail".to_string(), format!("http://{addr}/mcp"));
    assert!(manager.discover_server_tools(&http_spec).is_err());
    let _: bool = handle.join().is_ok();
}
