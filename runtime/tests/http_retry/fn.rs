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
        env::set_var(
            "NO_PROXY",
            " , :8080, 127.0.0.1, localhost, .bypass.local:443, exact.local ",
        );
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
        env::set_var("NO_PROXY", "127.0.0.1,localhost");
        env::set_var("HTTP_PROXY", "http://127.0.0.1:1");
    }
    let proxy_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let proxy_cancel_bg: Arc<AtomicBool> = Arc::clone(&proxy_cancel);
    let proxy_cancel_thread: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(80));
        proxy_cancel_bg.store(true, Ordering::Release);
    });
    let proxy_err: String = HttpRetryPolicy::stream_get(
        "http://remote.invalid/unreachable-proxy",
        None,
        &noop,
        &proxy_cancel,
    )
    .expect_err("unreachable http proxy fails");
    let _: bool = proxy_cancel_thread.join().is_ok();
    assert!(!proxy_err.is_empty());
    unsafe {
        env::set_var("HTTP_PROXY", "http://user:pass@127.0.0.1:1");
    }
    let auth_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let auth_cancel_bg: Arc<AtomicBool> = Arc::clone(&auth_cancel);
    let auth_cancel_thread: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(80));
        auth_cancel_bg.store(true, Ordering::Release);
    });
    let auth_err: String = HttpRetryPolicy::stream_get(
        "http://remote.invalid/auth-proxy-fail",
        None,
        &noop,
        &auth_cancel,
    )
    .expect_err("unreachable authenticated proxy fails via buffered fallback");
    let _: bool = auth_cancel_thread.join().is_ok();
    assert!(!auth_err.is_empty());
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
#[test]
fn stream_http_get_resumes_range_from_dot_part_and_returns_updater_cancel_sentinel() {
    let dir: PathBuf = make_temp_dir("http-stream-range-resume");
    let full_payload: Vec<u8> =
        b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".to_vec();
    let total_len: usize = full_payload.len();
    let payload_srv: Vec<u8> = full_payload.clone();
    let seen_headers: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_srv: Arc<Mutex<Vec<(String, String)>>> = Arc::clone(&seen_headers);
    let cancel_gate: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let gate_srv: Arc<AtomicBool> = Arc::clone(&cancel_gate);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..16 {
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
            if path == "/quit" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                break;
            }
            let range_hdr: String = raw
                .lines()
                .find(|l: &&str| l.to_ascii_lowercase().starts_with("range:"))
                .map(|l: &str| {
                    l.split_once(':')
                        .map(|(_, v): (&str, &str)| v.trim())
                        .unwrap_or("")
                })
                .unwrap_or("")
                .to_string();
            let accept_enc: String = raw
                .lines()
                .find(|l: &&str| l.to_ascii_lowercase().starts_with("accept-encoding:"))
                .map(|l: &str| {
                    l.split_once(':')
                        .map(|(_, v): (&str, &str)| v.trim())
                        .unwrap_or("")
                })
                .unwrap_or("")
                .to_string();
            if let Ok(mut guard) = seen_srv.lock() {
                guard.push((range_hdr.clone(), accept_enc));
            }
            if path == "/cancel-then-resume" {
                if let Some(start_str) = range_hdr
                    .strip_prefix("bytes=")
                    .and_then(|s: &str| s.strip_suffix('-'))
                    && let Ok(start) = start_str.parse::<usize>()
                    && start < payload_srv.len()
                {
                    let rem: &[u8] = &payload_srv[start..];
                    let end_idx: usize = payload_srv.len() - 1;
                    let head: String = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end_idx}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload_srv.len(),
                        rem.len()
                    );
                    let _: io::Result<()> = stream.write_all(head.as_bytes());
                    let _: io::Result<()> = stream.write_all(rem);
                } else {
                    let head: String = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload_srv.len()
                    );
                    let _: io::Result<()> = stream.write_all(head.as_bytes());
                    let _: io::Result<()> = stream.write_all(&payload_srv[..16]);
                    let _: io::Result<()> = stream.flush();
                    for _ in 0..200 {
                        if gate_srv.load(Ordering::Acquire) {
                            break;
                        }
                        sleep(Duration::from_millis(5));
                    }
                }
            } else if path == "/ignore-range-200" {
                let head: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload_srv.len()
                );
                let _: io::Result<()> = stream.write_all(head.as_bytes());
                let _: io::Result<()> = stream.write_all(&payload_srv);
            } else if path == "/stale-416" {
                if !range_hdr.is_empty() {
                    let resp: String = format!(
                        "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        payload_srv.len()
                    );
                    let _: io::Result<()> = stream.write_all(resp.as_bytes());
                } else {
                    let head: String = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload_srv.len()
                    );
                    let _: io::Result<()> = stream.write_all(head.as_bytes());
                    let _: io::Result<()> = stream.write_all(&payload_srv);
                }
            }
            let _: io::Result<()> = stream.flush();
        }
    });
    let dest: PathBuf = dir.join("guest.wasm");
    let part_path: PathBuf = dir.join("guest.wasm.part");
    let gate_cb: Arc<AtomicBool> = Arc::clone(&cancel_gate);
    let cancel_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/cancel-then-resume"),
        Some(&dest),
        &move |done: u64, _total: u64| {
            if done >= 16 {
                gate_cb.store(true, Ordering::Release);
            }
        },
        cancel_gate.as_ref(),
    )
    .expect_err("midstream cancel must fail with sentinel");
    assert_eq!(cancel_err, "download cancelled");
    assert!(!dest.exists());
    assert!(part_path.is_file());
    assert_eq!(fs::read(&part_path).unwrap(), &full_payload[..16]);
    let resume_cancel: AtomicBool = AtomicBool::new(false);
    let resume_progress: Arc<Mutex<Vec<(u64, u64)>>> = Arc::new(Mutex::new(Vec::new()));
    let prog_clone: Arc<Mutex<Vec<(u64, u64)>>> = Arc::clone(&resume_progress);
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/cancel-then-resume"),
        Some(&dest),
        &move |done: u64, total: u64| {
            if let Ok(mut guard) = prog_clone.lock() {
                guard.push((done, total));
            }
        },
        &resume_cancel,
    )
    .expect("resumed 206 download must succeed");
    assert!(!part_path.exists());
    assert_eq!(fs::read(&dest).unwrap(), full_payload);
    let prog_events: Vec<(u64, u64)> = resume_progress
        .lock()
        .map(|g: MutexGuard<'_, Vec<(u64, u64)>>| g.clone())
        .unwrap_or_default();
    assert!(
        prog_events
            .iter()
            .any(|(d, t): &(u64, u64)| *d >= 16 && *t == total_len as u64)
    );
    assert_eq!(
        prog_events.last().copied(),
        Some((total_len as u64, total_len as u64))
    );
    let dest_200: PathBuf = dir.join("fallback-200.wasm");
    let part_200: PathBuf = dir.join("fallback-200.wasm.part");
    fs::write(&part_200, b"STALE_PREFIX").unwrap();
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/ignore-range-200"),
        Some(&dest_200),
        &noop,
        &resume_cancel,
    )
    .expect("200 fallback must truncate stale part");
    assert_eq!(fs::read(&dest_200).unwrap(), full_payload);
    assert!(!part_200.exists());
    let dest_416: PathBuf = dir.join("recover-416.wasm");
    let part_416: PathBuf = dir.join("recover-416.wasm.part");
    fs::write(&part_416, vec![b'Z'; total_len + 32]).unwrap();
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/stale-416"),
        Some(&dest_416),
        &noop,
        &resume_cancel,
    )
    .expect("416 must wipe stale part and retry from byte 0");
    assert_eq!(fs::read(&dest_416).unwrap(), full_payload);
    assert!(!part_416.exists());
    let hdrs: Vec<(String, String)> = seen_headers
        .lock()
        .map(|g: MutexGuard<'_, Vec<(String, String)>>| g.clone())
        .unwrap_or_default();
    assert!(
        hdrs.iter()
            .any(|(r, enc): &(String, String)| r == "bytes=16-" && enc == "identity")
    );
    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &resume_cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn stream_http_get_retries_transient_503_and_midstream_drop_preserving_part_file() {
    let dir: PathBuf = make_temp_dir("http-stream-transient-retry");
    let full_payload: Vec<u8> = b"RETRY_HEADER_BYTES_AND_RESUMED_TAIL_PAYLOAD_DATA".to_vec();
    let payload_srv: Vec<u8> = full_payload.clone();
    let attempts: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let attempts_srv: Arc<AtomicU64> = Arc::clone(&attempts);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..8 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let raw: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            let path: &str = raw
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
            let range_hdr: String = raw
                .lines()
                .find(|l: &&str| l.to_ascii_lowercase().starts_with("range:"))
                .map(|l: &str| {
                    l.split_once(':')
                        .map(|(_, v): (&str, &str)| v.trim())
                        .unwrap_or("")
                })
                .unwrap_or("")
                .to_string();
            let cur: u64 = attempts_srv.fetch_add(1, Ordering::AcqRel);
            if cur == 0 {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbusy",
                );
            } else if cur == 1 {
                let head: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload_srv.len()
                );
                let _: io::Result<()> = stream.write_all(head.as_bytes());
                let _: io::Result<()> = stream.write_all(&payload_srv[..18]);
            } else {
                let start: usize = range_hdr
                    .strip_prefix("bytes=")
                    .and_then(|s: &str| s.strip_suffix('-'))
                    .and_then(|s: &str| s.parse::<usize>().ok())
                    .unwrap_or(0);
                assert_eq!(start, 18);
                let rem: &[u8] = &payload_srv[start..];
                let end_idx: usize = payload_srv.len() - 1;
                let head: String = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end_idx}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload_srv.len(),
                    rem.len()
                );
                let _: io::Result<()> = stream.write_all(head.as_bytes());
                let _: io::Result<()> = stream.write_all(rem);
            }
            let _: io::Result<()> = stream.flush();
        }
    });
    let dest: PathBuf = dir.join("retried.wasm");
    let cancel: AtomicBool = AtomicBool::new(false);
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    HttpRetryPolicy::stream_get(&format!("http://{addr}/flaky"), Some(&dest), &noop, &cancel)
        .expect("503 + midstream drop should auto-retry and resume from byte 18");
    assert_eq!(attempts.load(Ordering::Acquire), 3);
    assert_eq!(fs::read(&dest).unwrap(), full_payload);
    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}
#[test]
fn stream_http_get_content_range_chunked_cancel_and_error_branches() {
    let dir: PathBuf = make_temp_dir("http-stream-range-err-cov");
    let noop: fn(u64, u64) = |_: u64, _: u64| {};

    let pre_cancel: AtomicBool = AtomicBool::new(true);
    let pre_err: String =
        HttpRetryPolicy::stream_get("http://127.0.0.1:1/never", None, &noop, &pre_cancel)
            .expect_err("pre-cancelled must fail");
    assert_eq!(pre_err, HTTP_ERR_DOWNLOAD_CANCELLED);

    let bad_range_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let bad_range_hits_srv: Arc<AtomicU64> = Arc::clone(&bad_range_hits);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind cov srv");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..32 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let raw: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            let path: &str = raw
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
            if path == "/chunked-file" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n",
                );
            } else if path == "/range-star" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 4-9/*\r\nContent-Length: 6\r\nConnection: close\r\n\r\n567890",
                );
            } else if path == "/range-bad-prefix" {
                let hit: u64 = bad_range_hits_srv.fetch_add(1, Ordering::AcqRel);
                if hit == 0 {
                    let _: io::Result<()> = stream.write_all(
                        b"HTTP/1.1 206 Partial Content\r\nContent-Range: items 4-9/10\r\nContent-Length: 6\r\nConnection: close\r\n\r\n567890",
                    );
                } else {
                    let _: io::Result<()> = stream.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123456789",
                    );
                }
            } else if path == "/range-end-lt-start" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 8-4/10\r\nContent-Length: 2\r\nConnection: close\r\n\r\nab",
                );
            } else if path == "/range-end-ge-total" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 4-10/10\r\nContent-Length: 6\r\nConnection: close\r\n\r\n567890",
                );
            } else if path == "/range-len-mismatch" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 4-9/10\r\nContent-Length: 3\r\nConnection: close\r\n\r\n567",
                );
            } else if path == "/missing-loc" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if path == "/loop-redir" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 302 Found\r\nLocation: /loop-redir\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if path == "/retry-after-cancel" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 5\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbusy",
                );
            } else if path == "/slow-cancel-file" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2048\r\nConnection: close\r\n\r\n01234567",
                );
                let _: io::Result<()> = stream.flush();
                sleep(Duration::from_millis(350));
            } else if path == "/small-ok" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ntest",
                );
            }
            let _: io::Result<()> = stream.flush();
        }
    });

    let cancel: AtomicBool = AtomicBool::new(false);
    let chunked_dest: PathBuf = dir.join("chunked.bin");
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/chunked-file"),
        Some(&chunked_dest),
        &noop,
        &cancel,
    )
    .expect("chunked download to disk succeeds");
    assert_eq!(fs::read(&chunked_dest).unwrap(), b"hello world");

    let star_dest: PathBuf = dir.join("star.bin");
    let star_part: PathBuf = dir.join("star.bin.part");
    fs::write(&star_part, b"1234").expect("seed part");
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/range-star"),
        Some(&star_dest),
        &noop,
        &cancel,
    )
    .expect("206 with wildcard total succeeds");
    assert_eq!(fs::read(&star_dest).unwrap(), b"1234567890");

    let bad_prefix_dest: PathBuf = dir.join("bad-prefix.bin");
    let bad_prefix_part: PathBuf = dir.join("bad-prefix.bin.part");
    fs::write(&bad_prefix_part, b"1234").expect("seed bad-prefix part");
    HttpRetryPolicy::stream_get(
        &format!("http://{addr}/range-bad-prefix"),
        Some(&bad_prefix_dest),
        &noop,
        &cancel,
    )
    .expect("invalid range prefix resets part and retries full 200");
    assert_eq!(fs::read(&bad_prefix_dest).unwrap(), b"0123456789");

    for bad_path in [
        "/range-end-lt-start",
        "/range-end-ge-total",
        "/range-len-mismatch",
    ] {
        let dest_i: PathBuf = dir.join(format!("{}.bin", bad_path.trim_start_matches('/')));
        let part_i: PathBuf = dir.join(format!("{}.bin.part", bad_path.trim_start_matches('/')));
        fs::write(&part_i, b"1234").expect("seed part");
        let err: String = HttpRetryPolicy::stream_get(
            &format!("http://{addr}{bad_path}"),
            Some(&dest_i),
            &noop,
            &cancel,
        )
        .expect_err("invalid 206 range rejected");
        assert!(!err.is_empty());
    }

    let missing_loc_err: String =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/missing-loc"), None, &noop, &cancel)
            .expect_err("302 without Location fails");
    assert_eq!(missing_loc_err, HTTP_ERR_MISSING_REDIRECT_LOCATION);

    let loop_err: String =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/loop-redir"), None, &noop, &cancel)
            .expect_err("redirect loop fails");
    assert_eq!(loop_err, HTTP_ERR_TOO_MANY_REDIRECTS);

    let dir_target: PathBuf = dir.join("existing-dir-target");
    fs::create_dir_all(&dir_target).expect("create dir target");
    assert!(
        HttpRetryPolicy::stream_get(
            &format!("http://{addr}/small-ok"),
            Some(&dir_target),
            &noop,
            &cancel
        )
        .is_err()
    );

    let retry_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let retry_cancel_bg: Arc<AtomicBool> = Arc::clone(&retry_cancel);
    let cancel_thread_1: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(60));
        retry_cancel_bg.store(true, Ordering::Release);
    });
    let retry_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/retry-after-cancel"),
        None,
        &noop,
        &retry_cancel,
    )
    .expect_err("cancel during Retry-After sleep");
    let _: bool = cancel_thread_1.join().is_ok();
    assert_eq!(retry_err, HTTP_ERR_DOWNLOAD_CANCELLED);

    let mid_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mid_cancel_bg: Arc<AtomicBool> = Arc::clone(&mid_cancel);
    let cancel_thread_2: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(50));
        mid_cancel_bg.store(true, Ordering::Release);
    });
    let slow_dest: PathBuf = dir.join("slow-cancel.bin");
    let mid_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/slow-cancel-file"),
        Some(&slow_dest),
        &noop,
        &mid_cancel,
    )
    .expect_err("cancel mid-stream file download");
    let _: bool = cancel_thread_2.join().is_ok();
    assert_eq!(mid_err, HTTP_ERR_DOWNLOAD_CANCELLED);

    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn stream_http_get_part_dir_chunked_mismatch_redirect_eof_and_proxy_errors() {
    let dir: PathBuf = make_temp_dir("http-stream-extra-cov");
    let noop: fn(u64, u64) = |_: u64, _: u64| {};
    let cancel: AtomicBool = AtomicBool::new(false);

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind extra cov srv");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    let srv_addr: SocketAddr = addr;
    let srv: JoinHandle<()> = spawn(move || {
        for _ in 0..32 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let raw: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            let path: &str = raw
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
            if path == "/chunked-mem" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\nrust\r\n0\r\n\r\n",
                );
            } else if path == "/proto-rel" {
                let resp: String = format!(
                    "HTTP/1.1 302 Found\r\nLocation: //{srv_addr}/final-ok\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _: io::Result<()> = stream.write_all(resp.as_bytes());
            } else if path == "/final-ok" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
            } else if path == "/range-chunked-short" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 4-9/10\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\n567\r\n0\r\n\r\n",
                );
            } else if path == "/eof-head" {
                drop(stream);
                continue;
            } else if path == "/slow-head-cancel" {
                sleep(Duration::from_millis(350));
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
            } else if path == "/trunc-file" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\n12345",
                );
            } else if path == "/bad-chunked" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\nZZZZ\r\n",
                );
            } else if path == "/small-ok" {
                let _: io::Result<()> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ntest",
                );
            }
            let _: io::Result<()> = stream.flush();
        }
    });

    let mem_chunked: Vec<u8> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/chunked-mem"), None, &noop, &cancel)
            .expect("in-memory chunked get succeeds");
    assert_eq!(mem_chunked, b"rust");

    let redir_bytes: Vec<u8> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/proto-rel"), None, &noop, &cancel)
            .expect("protocol-relative redirect succeeds");
    assert_eq!(redir_bytes, b"ok");

    let part_is_dir_dest: PathBuf = dir.join("part-dir.bin");
    let part_is_dir_part: PathBuf = dir.join("part-dir.bin.part");
    fs::create_dir_all(&part_is_dir_part).expect("create .part as directory");
    let open_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/small-ok"),
        Some(&part_is_dir_dest),
        &noop,
        &cancel,
    )
    .expect_err("directory .part fails open");
    assert!(open_err.contains("open temp download file failed"));

    let short_dest: PathBuf = dir.join("chunked-short.bin");
    let short_part: PathBuf = dir.join("chunked-short.bin.part");
    fs::write(&short_part, b"1234").expect("seed short part");
    let short_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let short_cancel_bg: Arc<AtomicBool> = Arc::clone(&short_cancel);
    let short_cancel_thread: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(200));
        short_cancel_bg.store(true, Ordering::Release);
    });
    let short_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/range-chunked-short"),
        Some(&short_dest),
        &noop,
        &short_cancel,
    )
    .expect_err("short chunked 206 fails total length check");
    let _: bool = short_cancel_thread.join().is_ok();
    assert!(!short_err.is_empty());

    let trunc_dest: PathBuf = dir.join("trunc.bin");
    let trunc_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let trunc_cancel_bg: Arc<AtomicBool> = Arc::clone(&trunc_cancel);
    let trunc_cancel_thread: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(120));
        trunc_cancel_bg.store(true, Ordering::Release);
    });
    let trunc_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/trunc-file"),
        Some(&trunc_dest),
        &noop,
        &trunc_cancel,
    )
    .expect_err("truncated file download fails");
    let _: bool = trunc_cancel_thread.join().is_ok();
    assert!(!trunc_err.is_empty());

    let eof_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let eof_cancel_bg: Arc<AtomicBool> = Arc::clone(&eof_cancel);
    let eof_cancel_thread: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(120));
        eof_cancel_bg.store(true, Ordering::Release);
    });
    let eof_err: String =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/eof-head"), None, &noop, &eof_cancel)
            .expect_err("eof before status line fails");
    let _: bool = eof_cancel_thread.join().is_ok();
    assert!(!eof_err.is_empty());

    let head_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let head_cancel_bg: Arc<AtomicBool> = Arc::clone(&head_cancel);
    let head_cancel_thread: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(60));
        head_cancel_bg.store(true, Ordering::Release);
    });
    let head_cancel_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/slow-head-cancel"),
        None,
        &noop,
        &head_cancel,
    )
    .expect_err("cancel while awaiting response headers fails");
    let _: bool = head_cancel_thread.join().is_ok();
    assert_eq!(head_cancel_err, HTTP_ERR_DOWNLOAD_CANCELLED);

    let bad_chunk_dest: PathBuf = dir.join("bad-chunked.bin");
    let bad_chunk_file_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/bad-chunked"),
        Some(&bad_chunk_dest),
        &noop,
        &cancel,
    )
    .expect_err("invalid chunked file body fails");
    assert!(bad_chunk_file_err.contains("read streaming HTTP body failed"));

    let bad_chunk_mem_err: String =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/bad-chunked"), None, &noop, &cancel)
            .expect_err("invalid chunked in-memory body fails");
    assert!(bad_chunk_mem_err.contains("read streaming HTTP body failed"));

    let cb_cancel: AtomicBool = AtomicBool::new(false);
    let cb_dest: PathBuf = dir.join("cb-cancel.bin");
    let cb_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/trunc-file"),
        Some(&cb_dest),
        &|done: u64, _total: u64| {
            if done > 0 {
                cb_cancel.store(true, Ordering::Release);
            }
        },
        &cb_cancel,
    )
    .expect_err("progress callback cancel stops file stream");
    assert_eq!(cb_err, HTTP_ERR_DOWNLOAD_CANCELLED);

    let blocker_file: PathBuf = dir.join("not-a-dir");
    fs::write(&blocker_file, b"x").expect("write parent blocker file");
    let bad_parent_dest: PathBuf = blocker_file.join("nested.bin");
    let parent_err: String = HttpRetryPolicy::stream_get(
        &format!("http://{addr}/small-ok"),
        Some(&bad_parent_dest),
        &noop,
        &cancel,
    )
    .expect_err("file parent cannot create download dir");
    assert!(parent_err.contains("create download parent dir failed"));

    let _: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(&format!("http://{addr}/quit"), None, &noop, &cancel);
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn parse_stream_content_range_handles_multibyte_utf8_without_panicking() {
    assert_eq!(
        parse_stream_content_range("bytes 0-9/10"),
        Some((0, Some(10)))
    );
    assert_eq!(parse_stream_content_range("BYTES 4-9/*"), Some((4, None)));
    assert_eq!(parse_stream_content_range("a你好世界"), None);
    assert_eq!(parse_stream_content_range("😀bytes 0-1/2"), None);
    assert_eq!(parse_stream_content_range("字节 0-10/20"), None);
}
