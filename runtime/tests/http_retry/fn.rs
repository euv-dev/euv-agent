use super::*;

#[test]
fn http_retry_classifies_retryable_vs_non_retryable_statuses_and_transport_errors() {
    for code in [408u16, 429, 500, 502, 503, 504] {
        assert!(is_retryable_http_status(code));
        assert_eq!(
            HttpRetryPolicy::classify_failure(Some(code), ""),
            HttpRetryDisposition::Retryable
        );
    }
    for code in [400u16, 401, 403, 404, 422] {
        assert!(!is_retryable_http_status(code));
        assert_eq!(
            HttpRetryPolicy::classify_failure(Some(code), ""),
            HttpRetryDisposition::NonRetryable
        );
    }
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "connection reset by peer"),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "broken pipe during write"),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "unexpected EOF while reading response"),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "DNS temporarily unavailable"),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(
            None,
            "write LLM request failed: Resource temporarily unavailable (os error 35)"
        ),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(
            None,
            "write LLM request failed: A non-blocking socket operation could not be completed immediately. (os error 10035)"
        ),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "write LLM request failed: operation would block"),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(
            None,
            "write LLM request failed: LLM request write timed out"
        ),
        HttpRetryDisposition::Retryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "Upstream HTTP 401: invalid API key"),
        HttpRetryDisposition::NonRetryable
    );
    assert_eq!(
        HttpRetryPolicy::classify_failure(None, "invalid JSON payload schema"),
        HttpRetryDisposition::NonRetryable
    );
}

#[test]
fn http_retry_parses_retry_after_header_and_computes_deterministic_capped_backoff() {
    assert_eq!(HttpRetryPolicy::parse_retry_after_secs("5", 30), Some(5));
    assert_eq!(
        HttpRetryPolicy::parse_retry_after_secs("  120 ", 30),
        Some(30)
    );
    assert_eq!(HttpRetryPolicy::parse_retry_after_secs("0", 30), Some(1));
    assert_eq!(HttpRetryPolicy::parse_retry_after_secs("1.2", 30), Some(2));
    assert_eq!(
        HttpRetryPolicy::parse_retry_after_secs("not-a-number", 30),
        None
    );
    assert_eq!(HttpRetryPolicy::parse_retry_after_secs("", 30), None);

    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    assert_eq!(policy.compute_backoff_ms(0, Some(7)), 7_000);
    assert_eq!(policy.compute_backoff_ms(0, Some(99)), 30_000);
    let b0: u64 = policy.compute_backoff_ms(0, None);
    let b0_repeat: u64 = policy.compute_backoff_ms(0, None);
    let b1: u64 = policy.compute_backoff_ms(1, None);
    assert_eq!(b0, b0_repeat);
    assert!(b0 >= HTTP_RETRY_BASE_BACKOFF_MS);
    assert!(b1 > b0);
    assert!(policy.compute_backoff_ms(10, None) <= HTTP_RETRY_MAX_BACKOFF_MS);
}

#[test]
fn http_retry_short_circuits_immediately_when_cancelled() {
    let cancel: AtomicBool = AtomicBool::new(true);
    let started: Instant = Instant::now();
    let aborted: bool = sleep_with_cancel_polling(5_000, 50, &cancel);
    assert!(aborted);
    assert!(started.elapsed() < Duration::from_millis(200));

    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let mut called: usize = 0;
    let res: Result<HttpResponse, String> =
        send_http_with_retry(&policy, &cancel, "https://example.invalid/api", || {
            called = called.saturating_add(1);
            let client: HttpClient = HttpClient::builder().timeout(100).build();
            client.get("http://127.0.0.1:1/unreachable").send()
        });
    assert!(res.is_err());
    assert_eq!(called, 0);
}

#[test]
fn http_retry_extracts_structured_error_bodies_and_rejects_html_disguised_binaries() {
    let openai_err: &str =
        r#"{"error":{"message":"Rate limit exceeded for gpt-5","type":"rate_limit_error"}}"#;
    assert_eq!(
        extract_structured_http_error(openai_err, 200),
        "Rate limit exceeded for gpt-5"
    );
    let fastapi_err: &str = r#"{"detail":"Missing bearer token"}"#;
    assert_eq!(
        extract_structured_http_error(fastapi_err, 200),
        "Missing bearer token"
    );
    let msg_err: &str = r#"{"message":"Gateway overloaded"}"#;
    assert_eq!(
        extract_structured_http_error(msg_err, 200),
        "Gateway overloaded"
    );
    let html_err: &str =
        "<!DOCTYPE html><html><head><title>502 Bad Gateway</title></head><body>oops</body></html>";
    assert!(looks_like_html_document(html_err.as_bytes()));
    assert!(extract_structured_http_error(html_err, 200).contains("HTML error page"));

    assert!(validate_binary_download_payload(b"", None, BinaryAssetKind::AnyBinary).is_err());
    assert!(
        validate_binary_download_payload(html_err.as_bytes(), None, BinaryAssetKind::TarBz2)
            .is_err()
    );
    assert!(
        validate_binary_download_payload(b"BZh91AY&SY", Some(10), BinaryAssetKind::TarBz2).is_ok()
    );
    assert!(
        validate_binary_download_payload(b"BZh91AY&SY", Some(99), BinaryAssetKind::TarBz2).is_err()
    );
    assert!(
        validate_binary_download_payload(b"NOT_BZ2_DATA", None, BinaryAssetKind::TarBz2).is_err()
    );
    assert!(
        validate_binary_download_payload(
            &[0x1f, 0x8b, 0x08, 0x00],
            Some(4),
            BinaryAssetKind::TarGz
        )
        .is_ok()
    );
    assert!(
        validate_binary_download_payload(
            &[0x50, 0x4b, 0x03, 0x04, 0x14],
            Some(5),
            BinaryAssetKind::Zip
        )
        .is_ok()
    );
    assert!(
        validate_binary_download_payload(
            b"RIFF\x24\x00\x00\x00WAVEfmt ",
            Some(16),
            BinaryAssetKind::Wav
        )
        .is_ok()
    );
    assert!(
        validate_binary_download_payload(b"{\"error\":\"not found\"}", None, BinaryAssetKind::Onnx)
            .is_err()
    );
    assert!(
        validate_binary_download_payload(
            &[0x08, 0x07, 0x12, 0x04, 0x6f, 0x6e],
            Some(6),
            BinaryAssetKind::Onnx
        )
        .is_ok()
    );
    assert!(
        validate_binary_download_payload(b"GGUF\x03\x00\x00\x00", Some(8), BinaryAssetKind::Gguf)
            .is_ok()
    );
    assert!(validate_binary_download_payload(b"GG", None, BinaryAssetKind::Gguf).is_err());
    assert!(validate_binary_download_payload(b"NOT_GGUF", None, BinaryAssetKind::Gguf).is_err());
    assert!(
        validate_binary_download_payload(html_err.as_bytes(), None, BinaryAssetKind::Gguf).is_err()
    );
}

#[test]
fn http_retry_loopback_retries_429_and_503_and_fast_fails_401() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv: JoinHandle<()> = spawn(move || {
        for (status_line, extra_hdr, body) in [
            (
                "HTTP/1.1 429 Too Many Requests",
                "Retry-After: 0\r\n",
                r#"{"error":{"message":"Slow down please"}}"#,
            ),
            (
                "HTTP/1.1 503 Service Unavailable",
                "",
                r#"{"detail":"Temporary outage"}"#,
            ),
            ("HTTP/1.1 200 OK", "", r#"{"ok":true}"#),
            (
                "HTTP/1.1 401 Unauthorized",
                "",
                r#"{"error":{"message":"Invalid token"}}"#,
            ),
        ] {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf: [u8; 1024] = [0; 1024];
                let _: Result<usize, io::Error> = stream.read(&mut req_buf);
                let raw_resp: String = format!(
                    "{status_line}\r\n{extra_hdr}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(raw_resp.as_bytes());
            }
        }
    });
    let url: String = format!("http://{addr}/test");
    let client: HttpClient = HttpClient::builder().timeout(5_000).build();
    let mut policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let _: &mut HttpRetryPolicy = policy
        .set_base_backoff_ms(20)
        .set_max_backoff_ms(100)
        .set_retry_after_cap_secs(1);
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut attempts_ok: usize = 0;
    let ok_resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
        attempts_ok = attempts_ok.saturating_add(1);
        client.get(&url).send()
    })
    .expect("should succeed after 429 and 503 retries");
    assert_eq!(attempts_ok, 3);
    assert_eq!(ok_resp.get_status_code(), 200);
    assert_eq!(ok_resp.text(), r#"{"ok":true}"#);

    let mut attempts_401: usize = 0;
    let err_401: String = send_http_with_retry(&policy, &cancel, &url, || {
        attempts_401 = attempts_401.saturating_add(1);
        client.get(&url).send()
    })
    .expect_err("401 must fast-fail immediately");
    assert_eq!(attempts_401, 1);
    assert!(err_401.contains("401"));
    assert!(err_401.contains("Invalid token"));
    srv.join().expect("join loopback");
}

#[test]
fn stream_http_get_covers_redirects_errors_truncation_and_midstream_cancel() {
    let dir: PathBuf = make_temp_dir("http-stream-edges");
    let cancel_gate: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let gate_srv: Arc<AtomicBool> = Arc::clone(&cancel_gate);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..32 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 1024] = [0u8; 1024];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let req_line: String = String::from_utf8_lossy(&buf[..n])
                .lines()
                .next()
                .unwrap_or("")
                .to_string();
            let path: &str = req_line.split_whitespace().nth(1).unwrap_or("/");
            if path == "/quit" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                break;
            }
            if path == "/missing-loc" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if path == "/loop" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 308 Permanent Redirect\r\nLocation: /loop\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if path == "/redir-chunk" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /chunk-file\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if path == "/chunk-file" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\nabcd\r\n3\r\nefg\r\n0\r\n\r\n",
                );
            } else if path == "/not-found" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnope",
                );
            } else if path == "/trunc" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nshort",
                );
            } else if path == "/cancel-mid" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 16\r\nConnection: close\r\n\r\n12345678",
                );
                let _: io::Result<()> = stream.flush();
                for _ in 0..200 {
                    if gate_srv.load(Ordering::Acquire) {
                        break;
                    }
                    sleep(Duration::from_millis(5));
                }
                let _: io::Result<()> = stream.write_all(b"abcdefgh");
            } else if path == "/ok-hi" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi",
                );
            }
            let _: io::Result<()> = stream.flush();
        }
    });
    let cancel: AtomicBool = AtomicBool::new(false);
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    assert!(
        HttpRetryPolicy::stream_get(&format!("http://{addr}/missing-loc"), None, &noop, &cancel)
            .is_err()
    );
    assert!(
        HttpRetryPolicy::stream_get(&format!("http://{addr}/loop"), None, &noop, &cancel).is_err()
    );
    let nested: PathBuf = dir.join("nested").join("sub").join("out.bin");
    let out: Vec<u8> = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/redir-chunk"),
        Some(&nested),
        &noop,
        &cancel,
    )
    .expect("redirected chunked file download");
    assert!(out.is_empty());
    assert_eq!(fs::read(&nested).unwrap(), b"abcdefg");
    let err_404: String =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/not-found"), None, &noop, &cancel)
            .unwrap_err();
    assert!(err_404.contains("404") && err_404.contains("nope"));
    assert!(
        HttpRetryPolicy::stream_get(&format!("http://{addr}/trunc"), None, &noop, &cancel).is_err()
    );
    assert!(
        HttpRetryPolicy::stream_get(&format!("http://{addr}/eof"), None, &noop, &cancel).is_err()
    );
    let mid_cancel: Arc<AtomicBool> = Arc::clone(&cancel_gate);
    let mid_dest: PathBuf = dir.join("mid.bin");
    assert!(
        HttpRetryPolicy::stream_get(
            &format!("http://{addr}/cancel-mid"),
            Some(&mid_dest),
            &|_: u64, _: u64| {
                mid_cancel.store(true, Ordering::Release);
            },
            cancel_gate.as_ref(),
        )
        .is_err()
    );
    assert!(!mid_dest.exists());
    let dir_target: PathBuf = dir.join("as-dir");
    fs::create_dir_all(&dir_target).unwrap();
    assert!(
        HttpRetryPolicy::stream_get(
            &format!("http://{addr}/ok-hi"),
            Some(&dir_target),
            &noop,
            &cancel,
        )
        .is_err()
    );
    let blocker_file: PathBuf = dir.join("blocker");
    fs::write(&blocker_file, b"x").unwrap();
    let bad_child: PathBuf = blocker_file.join("child.bin");
    assert!(
        HttpRetryPolicy::stream_get(
            &format!("http://{addr}/ok-hi"),
            Some(&bad_child),
            &noop,
            &cancel,
        )
        .is_err()
    );
    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn stream_http_get_sends_updater_headers_updates_accept_across_redirects_and_handles_protocol_rel()
{
    assert_eq!(
        select_stream_get_accept(
            "https://api.github.com/repos/euv-dev/euv-agent/releases/latest",
            false
        ),
        HTTP_ACCEPT_GITHUB_JSON
    );
    assert_eq!(
        select_stream_get_accept(
            "https://api.github.com/repos/euv-dev/euv-agent/releases?per_page=20",
            false
        ),
        HTTP_ACCEPT_GITHUB_JSON
    );
    assert_eq!(
        select_stream_get_accept("https://example.invalid/releases?per_page=20", false),
        HTTP_ACCEPT_GITHUB_JSON
    );
    assert_eq!(
        select_stream_get_accept("https://example.invalid/releases", false),
        HTTP_ACCEPT_GITHUB_JSON
    );
    assert_eq!(
        select_stream_get_accept("https://example.invalid/releases/latest", false),
        HTTP_ACCEPT_GITHUB_JSON
    );
    assert_eq!(
        select_stream_get_accept("https://example.invalid/releases-notes/v1", false),
        HTTP_ACCEPT_ANY
    );
    assert_eq!(
        select_stream_get_accept(
            "https://github.com/euv-dev/euv-agent/releases/download/v1.0.0/SHA256SUMS.txt",
            false
        ),
        HTTP_ACCEPT_ANY
    );
    assert_eq!(
        select_stream_get_accept(
            "https://github.com/euv-dev/euv-agent/releases/download/v1.0.0/euv-agent.apk",
            true
        ),
        HTTP_ACCEPT_ANY
    );
    assert_eq!(
        select_stream_get_accept(
            "https://api.github.com/repos/euv-dev/euv-agent/releases/assets/42",
            true
        ),
        HTTP_ACCEPT_GITHUB_ASSET
    );
    assert_eq!(
        select_stream_get_accept(
            "https://api.github.com/repos/euv-dev/euv-agent/releases/assets/42",
            false
        ),
        HTTP_ACCEPT_GITHUB_JSON
    );
    assert_eq!(
        select_stream_get_accept("https://example.invalid/plain", false),
        HTTP_ACCEPT_ANY
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let recorded: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded_srv: Arc<Mutex<Vec<(String, String)>>> = Arc::clone(&recorded);
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..8 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let raw: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            let path: String = raw
                .lines()
                .next()
                .unwrap_or("")
                .split_whitespace()
                .nth(1)
                .unwrap_or("/")
                .to_string();
            let lower: String = raw.to_ascii_lowercase();
            assert!(lower.contains("user-agent: euv-updater/1.0"));
            let accept_hdr: String = raw
                .lines()
                .find(|l: &&str| l.to_ascii_lowercase().starts_with("accept:"))
                .map(|l: &str| {
                    l.split_once(':')
                        .map(|(_, v): (&str, &str)| v.trim())
                        .unwrap_or("")
                })
                .unwrap_or("")
                .to_string();
            if let Ok(mut guard) = recorded_srv.lock() {
                guard.push((path.clone(), accept_hdr));
            }
            if path == "/quit" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                break;
            }
            if path == "/repos/euv-dev/euv-agent/releases/latest" {
                let resp: String = format!(
                    "HTTP/1.1 302 Found\r\nLocation: //{addr}/blob\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _: io::Result<()> = stream.write_all(resp.as_bytes());
            } else if path == "/blob" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ndata",
                );
            }
            let _: io::Result<()> = stream.flush();
        }
    });
    let cancel: AtomicBool = AtomicBool::new(false);
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    let body: Vec<u8> = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/repos/euv-dev/euv-agent/releases/latest"),
        None,
        &noop,
        &cancel,
    )
    .expect("protocol-relative redirect succeeds");
    assert_eq!(body, b"data");
    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let seen: Vec<(String, String)> = recorded
        .lock()
        .map(|g: MutexGuard<'_, Vec<(String, String)>>| g.clone())
        .unwrap_or_default();
    assert!(seen.iter().any(|(p, a): &(String, String)| {
        p == "/repos/euv-dev/euv-agent/releases/latest" && a == HTTP_ACCEPT_GITHUB_JSON
    }));
    assert!(
        seen.iter()
            .any(|(p, a): &(String, String)| p == "/blob" && a == HTTP_ACCEPT_ANY)
    );
}

#[test]
fn stream_http_get_emits_initial_intermediate_and_final_progress_and_proxy_tunnel_validates() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let req: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            if req.starts_with("CONNECT ") {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 0\r\n\r\n",
                );
                let _: io::Result<()> = stream.flush();
                continue;
            }
            let path: &str = req
                .lines()
                .next()
                .unwrap_or("")
                .split_whitespace()
                .nth(1)
                .unwrap_or("/");
            if path == "/quit" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                break;
            }
            let chunk_a: Vec<u8> = vec![b'A'; 20_000];
            let chunk_b: Vec<u8> = vec![b'B'; 20_000];
            let total: usize = chunk_a.len() + chunk_b.len();
            let head: String =
                format!("HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n");
            let _: io::Result<()> = stream.write_all(head.as_bytes());
            let _: io::Result<()> = stream.write_all(&chunk_a);
            let _: io::Result<()> = stream.flush();
            sleep(Duration::from_millis(15));
            let _: io::Result<()> = stream.write_all(&chunk_b);
            let _: io::Result<()> = stream.flush();
        }
    });
    let cancel: AtomicBool = AtomicBool::new(false);
    let progress_log: Arc<Mutex<Vec<(u64, u64)>>> = Arc::new(Mutex::new(Vec::new()));
    let log_cb: Arc<Mutex<Vec<(u64, u64)>>> = Arc::clone(&progress_log);
    let on_prog = move |done: u64, total: u64| {
        if let Ok(mut guard) = log_cb.lock() {
            guard.push((done, total));
        }
    };
    let dir: PathBuf = make_temp_dir("http-stream-prog");
    let dest: PathBuf = dir.join("guest.wasm");
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/guest.wasm"),
        Some(&dest),
        &on_prog,
        &cancel,
    )
    .expect("streamed download succeeds");
    let events: Vec<(u64, u64)> = progress_log
        .lock()
        .map(|g: MutexGuard<'_, Vec<(u64, u64)>>| g.clone())
        .unwrap_or_default();
    assert!(events.len() >= 3);
    assert_eq!(events[0], (0, 40_000));
    assert!(
        events
            .iter()
            .any(|(d, t): &(u64, u64)| *d > 0 && *d < 40_000 && *t == 40_000)
    );
    assert_eq!(events.last().copied(), Some((40_000, 40_000)));
    let proxy_spec: ParsedStreamUrl =
        parse_stream_http_url(&format!("http://{addr}")).expect("parse proxy");
    let https_target: ParsedStreamUrl = parse_stream_http_url(
        "https://github.com/euv-dev/euv-agent/releases/download/v0.10.0/a.wasm",
    )
    .expect("parse target");
    let connect_err: String = connect_live_http_stream_via_http_proxy(
        &https_target,
        &proxy_spec,
        Duration::from_secs(2),
        &cancel,
    )
    .err()
    .expect("non-2xx CONNECT must error");
    assert!(connect_err.contains("407"));
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn proxy_tunnel_no_proxy_and_buffered_fallback_coverage() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind proxy test srv");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..20 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let req: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            if req.starts_with("CONNECT eof.example:443") {
                continue;
            }
            if req.starts_with("CONNECT big.example:443") {
                let junk: String = "X".repeat(PROXY_CONNECT_MAX_HEAD_BYTES + 16);
                let _: io::Result<()> = stream.write_all(junk.as_bytes());
                let _: io::Result<()> = stream.flush();
                continue;
            }
            if req.starts_with("CONNECT slow.example:443") {
                sleep(Duration::from_millis(260));
                continue;
            }
            if req.starts_with("CONNECT [::1]:443")
                || req.starts_with("CONNECT [[::1]]:443")
                || req.starts_with("CONNECT tunnel-ok.example:443")
            {
                let _: io::Result<()> =
                    stream.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n");
                let _: io::Result<()> = stream.flush();
                continue;
            }
            let path: &str = req
                .lines()
                .next()
                .unwrap_or("")
                .split_whitespace()
                .nth(1)
                .unwrap_or("/");
            if path.ends_with("/quit") {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                break;
            }
            if path.ends_with("/err404") {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfail",
                );
                let _: io::Result<()> = stream.flush();
                continue;
            }
            let _: io::Result<()> = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
            );
            let _: io::Result<()> = stream.flush();
        }
    });
    let cancel: AtomicBool = AtomicBool::new(false);
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    let dir: PathBuf = make_temp_dir("http-proxy-cov");
    let mem_bytes: Vec<u8> =
        buffered_proxy_http_get(&format!("http://{addr}/mem"), None, &noop, &cancel)
            .expect("buffered mem get");
    assert_eq!(mem_bytes, b"hello");
    let dest: PathBuf = dir.join("buffered.bin");
    let file_bytes: Vec<u8> =
        buffered_proxy_http_get(&format!("http://{addr}/file"), Some(&dest), &noop, &cancel)
            .expect("buffered file get");
    assert!(file_bytes.is_empty());
    assert_eq!(fs::read(&dest).unwrap(), b"hello");
    assert!(
        buffered_proxy_http_get(&format!("http://{addr}/err404"), None, &noop, &cancel).is_err()
    );
    let proxy_spec: ParsedStreamUrl =
        parse_stream_http_url(&format!("http://{addr}")).expect("proxy spec");
    let plain_target: ParsedStreamUrl =
        parse_stream_http_url("http://example.invalid/item").expect("plain target");
    assert!(
        connect_live_http_stream_via_http_proxy(
            &plain_target,
            &proxy_spec,
            Duration::from_secs(2),
            &cancel
        )
        .is_ok()
    );
    let eof_target: ParsedStreamUrl =
        parse_stream_http_url("https://eof.example/a").expect("eof target");
    assert!(
        connect_live_http_stream_via_http_proxy(
            &eof_target,
            &proxy_spec,
            Duration::from_secs(2),
            &cancel
        )
        .is_err()
    );
    let big_target: ParsedStreamUrl =
        parse_stream_http_url("https://big.example/a").expect("big target");
    assert!(
        connect_live_http_stream_via_http_proxy(
            &big_target,
            &proxy_spec,
            Duration::from_secs(2),
            &cancel
        )
        .is_err()
    );
    let slow_target: ParsedStreamUrl =
        parse_stream_http_url("https://slow.example/a").expect("slow target");
    assert!(
        connect_live_http_stream_via_http_proxy(
            &slow_target,
            &proxy_spec,
            Duration::from_millis(80),
            &cancel
        )
        .is_err()
    );
    let v6_target: ParsedStreamUrl = parse_stream_http_url("https://[::1]/a").expect("ipv6 target");
    let _: Result<LiveHttpStream, String> = connect_live_http_stream_via_http_proxy(
        &v6_target,
        &proxy_spec,
        Duration::from_secs(2),
        &cancel,
    );
    let ok_tls_target: ParsedStreamUrl =
        parse_stream_http_url("https://tunnel-ok.example/a").expect("tls target");
    assert!(
        connect_live_http_stream_via_http_proxy(
            &ok_tls_target,
            &proxy_spec,
            Duration::from_secs(2),
            &cancel
        )
        .is_ok()
    );
    let pre_cancel: AtomicBool = AtomicBool::new(true);
    assert!(
        connect_live_http_stream_via_http_proxy(
            &eof_target,
            &proxy_spec,
            Duration::from_secs(2),
            &pre_cancel
        )
        .is_err()
    );
    let saved_http: Option<String> = env::var("HTTP_PROXY").ok();
    let saved_https: Option<String> = env::var("HTTPS_PROXY").ok();
    let saved_no: Option<String> = env::var("NO_PROXY").ok();
    unsafe {
        env::set_var("HTTP_PROXY", format!("http://{addr}"));
        env::set_var("HTTPS_PROXY", format!("http://{addr}"));
        env::set_var("NO_PROXY", " , :8080, .bypass.local:443, exact.local ");
    }
    let bypass_sub: ParsedStreamUrl =
        parse_stream_http_url("https://api.bypass.local/x").expect("sub");
    let bypass_exact: ParsedStreamUrl =
        parse_stream_http_url("http://exact.local/x").expect("exact");
    let proxied_http: ParsedStreamUrl =
        parse_stream_http_url("http://remote.invalid/x").expect("remote http");
    let proxied_https: ParsedStreamUrl =
        parse_stream_http_url("https://remote.invalid/x").expect("remote https");
    assert_eq!(resolve_http_proxy_url_for_target(&bypass_sub), None);
    assert_eq!(resolve_http_proxy_url_for_target(&bypass_exact), None);
    assert!(resolve_http_proxy_url_for_target(&proxied_http).is_some());
    assert!(resolve_http_proxy_url_for_target(&proxied_https).is_some());
    let proxied_out: Vec<u8> =
        stream_http_get("http://remote.invalid/via-proxy", None, &noop, &cancel)
            .expect("stream through http proxy with absolute uri");
    assert_eq!(proxied_out, b"hello");
    unsafe {
        env::set_var("NO_PROXY", "*");
    }
    assert_eq!(resolve_http_proxy_url_for_target(&proxied_http), None);
    unsafe {
        env::remove_var("NO_PROXY");
        env::set_var("HTTP_PROXY", format!("http://user:pass@{addr}"));
    }
    let _: Result<Vec<u8>, String> = stream_http_get(
        &format!("http://{addr}/auth-fallback"),
        None,
        &noop,
        &cancel,
    );
    unsafe {
        match saved_http {
            Some(v) => env::set_var("HTTP_PROXY", v),
            None => env::remove_var("HTTP_PROXY"),
        }
        match saved_https {
            Some(v) => env::set_var("HTTPS_PROXY", v),
            None => env::remove_var("HTTPS_PROXY"),
        }
        match saved_no {
            Some(v) => env::set_var("NO_PROXY", v),
            None => env::remove_var("NO_PROXY"),
        }
    }
    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}
