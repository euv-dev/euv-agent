use super::*;

/// Computes the 20-byte RFC 3174 SHA-1 digest required for RFC 6455 `Sec-WebSocket-Accept` validation.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice to hash.
///
/// # Returns
///
/// - `[u8; 20]` - 160-bit SHA-1 digest.
#[must_use]
pub(crate) fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;
    let bit_len: u64 = (data.len() as u64).wrapping_mul(8);
    let mut msg: Vec<u8> = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w: [u32; 80] = [0u32; 80];
        for (slot, block) in w.iter_mut().take(16).zip(chunk.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*block);
        }
        for i in 16..80usize {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let mut a: u32 = h0;
        let mut b: u32 = h1;
        let mut c: u32 = h2;
        let mut d: u32 = h3;
        let mut e: u32 = h4;
        for (idx, word) in w.iter().copied().enumerate() {
            let (f, k): (u32, u32) = match idx {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp: u32 = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }
    let mut out: [u8; 20] = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

/// Encodes raw bytes into RFC 4648 padded standard base64 text.
///
/// # Arguments
///
/// - `&[u8]` - Raw input bytes.
///
/// # Returns
///
/// - `String` - Padded standard base64 ASCII string.
#[must_use]
pub(crate) fn base64_std_encode(input: &[u8]) -> String {
    let mut out: String = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut idx: usize = 0;
    while idx + 3 <= input.len() {
        let v: u32 = (u32::from(input[idx]) << 16)
            | (u32::from(input[idx + 1]) << 8)
            | u32::from(input[idx + 2]);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 18) & 0x3F) as usize] as char);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 12) & 0x3F) as usize] as char);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 6) & 0x3F) as usize] as char);
        out.push(WS_BASE64_STD_ALPHABET[(v & 0x3F) as usize] as char);
        idx += 3;
    }
    let rem: usize = input.len() - idx;
    if rem == 1 {
        let v: u32 = u32::from(input[idx]) << 16;
        out.push(WS_BASE64_STD_ALPHABET[((v >> 18) & 0x3F) as usize] as char);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 12) & 0x3F) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem == 2 {
        let v: u32 = (u32::from(input[idx]) << 16) | (u32::from(input[idx + 1]) << 8);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 18) & 0x3F) as usize] as char);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 12) & 0x3F) as usize] as char);
        out.push(WS_BASE64_STD_ALPHABET[((v >> 6) & 0x3F) as usize] as char);
        out.push('=');
    }
    out
}

/// Computes the expected RFC 6455 `Sec-WebSocket-Accept` header value for a client `Sec-WebSocket-Key`.
///
/// # Arguments
///
/// - `&str` - Client base64-encoded `Sec-WebSocket-Key`.
///
/// # Returns
///
/// - `String` - Base64-encoded SHA-1 accept digest.
#[must_use]
pub(crate) fn compute_ws_accept_key(client_key: &str) -> String {
    let combined: String = format!("{}{WS_HANDSHAKE_GUID}", client_key.trim());
    let digest: [u8; 20] = sha1_digest(combined.as_bytes());
    base64_std_encode(&digest)
}

/// Loads persisted distributed signaling network profiles from `path`, returning an empty store when absent.
///
/// # Arguments
///
/// - `&Path` - Path to `signal_networks.json`.
///
/// # Returns
///
/// - `SignalNetworkStore` - Loaded signaling network store.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_signal_networks(path: &Path) -> SignalNetworkStore {
    let Ok(raw) = fs::read_to_string(path) else {
        return SignalNetworkStore::default();
    };
    from_str::<SignalNetworkStore>(&raw).unwrap_or_default()
}

/// Returns an empty signaling network store on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored store path on WebAssembly.
///
/// # Returns
///
/// - `SignalNetworkStore` - Empty store.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_signal_networks(_path: &Path) -> SignalNetworkStore {
    SignalNetworkStore::default()
}

/// Atomically persists `store` to `path` with owner-only `0o600` permissions on Unix targets.
///
/// # Arguments
///
/// - `&Path` - Destination `signal_networks.json` file path.
/// - `&SignalNetworkStore` - Signaling network store to serialize.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable atomic rename or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_signal_networks(path: &Path, store: &SignalNetworkStore) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create signaling store dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize signaling store failed: {err}"))?;
    let file_name: String = path
        .file_name()
        .map(|s: &OsStr| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| SIGNAL_NETWORKS_FILE_NAME.to_string());
    let tmp_path: PathBuf = path.with_file_name(format!("{file_name}{SIGNAL_STORE_TMP_SUFFIX}"));
    {
        let mut file: File = File::create(&tmp_path)
            .map_err(|err: io::Error| format!("create signaling store temp file failed: {err}"))?;
        file.write_all(json_text.as_bytes())
            .map_err(|err: io::Error| format!("write signaling store temp file failed: {err}"))?;
        file.sync_all()
            .map_err(|err: io::Error| format!("sync signaling store temp file failed: {err}"))?;
    }
    #[cfg(unix)]
    {
        let perms: Permissions = Permissions::from_mode(SIGNAL_STORE_UNIX_MODE);
        let _: io::Result<()> = fs::set_permissions(&tmp_path, perms);
    }
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit signaling store failed: {err}"))?;
    Ok(())
}

/// No-op signaling store save stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored path.
/// - `&SignalNetworkStore` - Ignored store.
///
/// # Returns
///
/// - `Result<(), String>` - Always `Ok(())`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_signal_networks(
    _path: &Path,
    _store: &SignalNetworkStore,
) -> Result<(), String> {
    Ok(())
}

/// Generates 16 mixed pseudo-random bytes for RFC 6455 handshake keys and masking nonces.
///
/// # Returns
///
/// - `[u8; 16]` - 16-byte nonce.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn generate_ws_nonce_16() -> [u8; 16] {
    let seq: u64 = WS_NONCE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    let pid: u32 = process::id();
    let mut seed: [u8; 28] = [0u8; 28];
    seed[0..8].copy_from_slice(&seq.to_le_bytes());
    seed[8..24].copy_from_slice(&nanos.to_le_bytes());
    seed[24..28].copy_from_slice(&pid.to_le_bytes());
    let digest: [u8; 20] = sha1_digest(&seed);
    let mut out: [u8; 16] = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

/// Generates a fast per-frame 4-byte RFC 6455 masking key via lock-free SplitMix64 without per-frame syscalls or heap allocations.
///
/// # Returns
///
/// - `[u8; 4]` - 4-byte WebSocket frame masking key.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn next_ws_mask_key() -> [u8; 4] {
    let mut cur: u64 = WS_MASK_PRNG_STATE.load(Ordering::Relaxed);
    if cur == 0 {
        let nanos: u64 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d: Duration| d.as_nanos() as u64)
            .unwrap_or(0x517c_c1b7_2722_0a95);
        let init_seed: u64 =
            (nanos ^ (u64::from(process::id()) << 32) ^ 0x9e37_79b9_7f4a_7c15).max(1);
        let _: Result<u64, u64> =
            WS_MASK_PRNG_STATE.compare_exchange(0, init_seed, Ordering::Relaxed, Ordering::Relaxed);
    }
    cur = WS_MASK_PRNG_STATE.fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed);
    let mut z: u64 = cur.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z as u32).to_ne_bytes()
}

/// Applies an RFC 6455 4-byte XOR mask to `buf` in-place using 64-bit word operations followed by a short tail loop.
///
/// # Arguments
///
/// - `&mut [u8]` - Payload bytes to mask or unmask in-place.
/// - `[u8; 4]` - 4-byte WebSocket masking key.
#[cfg(not(target_arch = "wasm32"))]
fn apply_ws_mask_in_place(buf: &mut [u8], mask: [u8; 4]) {
    let mask64: u64 = u64::from_ne_bytes([
        mask[0], mask[1], mask[2], mask[3], mask[0], mask[1], mask[2], mask[3],
    ]);
    let (chunks, remainder): (&mut [[u8; 8]], &mut [u8]) = buf.as_chunks_mut::<8>();
    for chunk in chunks.iter_mut() {
        let masked: u64 = u64::from_ne_bytes(*chunk) ^ mask64;
        *chunk = masked.to_ne_bytes();
    }
    for (idx, byte) in remainder.iter_mut().enumerate() {
        *byte ^= mask[idx & 3];
    }
}

/// Parses a `ws://` or `wss://` URL into concrete transport dial parameters.
///
/// # Arguments
///
/// - `&str` - Complete WebSocket URL.
///
/// # Returns
///
/// - `Result<ParsedWsUrl, String>` - Parsed host, port, TLS flag, and path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parse_ws_url(ws_url: &str) -> Result<ParsedWsUrl, String> {
    let trimmed: &str = ws_url.trim();
    let lowered: String = trimmed.to_ascii_lowercase();
    let (is_tls, rest): (bool, &str) = if lowered.starts_with(WS_SCHEME_TLS) {
        (true, &trimmed[WS_SCHEME_TLS.len()..])
    } else if lowered.starts_with(WS_SCHEME_PLAIN) {
        (false, &trimmed[WS_SCHEME_PLAIN.len()..])
    } else {
        return Err(ERR_WS_INVALID_URL.to_string());
    };
    let (authority, path): (&str, String) = match rest.split_once('/') {
        Some((auth, tail)) => (auth, format!("/{tail}")),
        None => (rest, "/".to_string()),
    };
    let default_port: u16 = if is_tls {
        WS_DEFAULT_TLS_PORT
    } else {
        WS_DEFAULT_PLAIN_PORT
    };
    let (host, port): (String, u16) = if let Some(bracketed) = authority.strip_prefix('[') {
        let Some((ipv6, after)) = bracketed.split_once(']') else {
            return Err(ERR_WS_INVALID_URL.to_string());
        };
        let parsed_port: u16 = if let Some(port_str) = after.strip_prefix(':') {
            port_str
                .parse::<u16>()
                .map_err(|_| ERR_WS_INVALID_URL.to_string())?
        } else if after.is_empty() {
            default_port
        } else {
            return Err(ERR_WS_INVALID_URL.to_string());
        };
        (ipv6.to_string(), parsed_port)
    } else if let Some((h, port_str)) = authority.rsplit_once(':') {
        let parsed_port: u16 = port_str
            .parse::<u16>()
            .map_err(|_| ERR_WS_INVALID_URL.to_string())?;
        (h.to_string(), parsed_port)
    } else {
        (authority.to_string(), default_port)
    };
    if host.trim().is_empty() {
        return Err(ERR_WS_INVALID_URL.to_string());
    }
    Ok(ParsedWsUrl {
        is_tls,
        host,
        port,
        path,
    })
}

/// Dials a plain TCP or rustls TLS WebSocket connection and verifies the HTTP 101 RFC 6455 handshake.
///
/// # Arguments
///
/// - `&str` - Complete `ws://` or `wss://` signaling endpoint URL.
///
/// # Returns
///
/// - `Result<(SignalWsStream, Vec<u8>), String>` - Connected WebSocket stream plus any trailing post-header bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn dial_ws_stream(ws_url: &str) -> Result<(SignalWsStream, Vec<u8>), String> {
    let parsed: ParsedWsUrl = parse_ws_url(ws_url)?;
    let addr_spec: String = if parsed.host.contains(':') {
        format!("[{}]:{}", parsed.host, parsed.port)
    } else {
        format!("{}:{}", parsed.host, parsed.port)
    };
    let addrs: Vec<SocketAddr> = addr_spec
        .to_socket_addrs()
        .map_err(|err: io::Error| format!("resolve signaling host failed: {err}"))?
        .collect();
    if addrs.is_empty() {
        return Err(ERR_WS_INVALID_URL.to_string());
    }
    let timeout_dur: Duration = Duration::from_secs(SIGNAL_CONNECT_TIMEOUT_SECS);
    let mut tcp_opt: Option<TcpStream> = None;
    let mut last_err: Option<io::Error> = None;
    for candidate in addrs.into_iter() {
        match TcpStream::connect_timeout(&candidate, timeout_dur) {
            Ok(sock) => {
                tcp_opt = Some(sock);
                break;
            }
            Err(err) => last_err = Some(err),
        }
    }
    let Some(tcp) = tcp_opt else {
        let detail: String = last_err
            .map(|e: io::Error| e.to_string())
            .unwrap_or_else(|| ERR_WS_HANDSHAKE_FAILED.to_string());
        return Err(format!("connect signaling TCP failed: {detail}"));
    };
    let _: io::Result<()> = tcp.set_nodelay(true);
    let _: io::Result<()> = tcp.set_read_timeout(Some(timeout_dur));
    let _: io::Result<()> = tcp.set_write_timeout(Some(timeout_dur));
    let mut stream: SignalWsStream = if parsed.is_tls {
        let tls_cfg: Arc<ClientConfig> = shared_default_tls_config()
            .map_err(|err: http_request::Error| format!("init signaling TLS failed: {err}"))?;
        let server_name: ServerName<'static> = ServerName::try_from(parsed.host.clone())
            .map_err(|_| ERR_WS_INVALID_URL.to_string())?;
        let conn: ClientConnection = ClientConnection::new(tls_cfg, server_name)
            .map_err(|err: http_request::Error| format!("init signaling TLS failed: {err}"))?;
        SignalWsStream::Tls(Box::new(StreamOwned::new(conn, tcp)))
    } else {
        SignalWsStream::Plain(tcp)
    };
    let nonce: [u8; 16] = generate_ws_nonce_16();
    let ws_key: String = base64_std_encode(&nonce);
    let expected_accept: String = compute_ws_accept_key(&ws_key);
    let host_header: String = if (parsed.is_tls && parsed.port == WS_DEFAULT_TLS_PORT)
        || (!parsed.is_tls && parsed.port == WS_DEFAULT_PLAIN_PORT)
    {
        parsed.host.clone()
    } else {
        format!("{}:{}", parsed.host, parsed.port)
    };
    let upgrade_req: String = format!(
        "GET {} HTTP/1.1\r\nHost: {host_header}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {ws_key}\r\nSec-WebSocket-Version: 13\r\n\r\n",
        parsed.path
    );
    stream
        .write_all(upgrade_req.as_bytes())
        .map_err(|err: io::Error| format!("write WS handshake failed: {err}"))?;
    stream
        .flush()
        .map_err(|err: io::Error| format!("flush WS handshake failed: {err}"))?;
    let mut resp_buf: Vec<u8> = Vec::with_capacity(512);
    let mut chunk: [u8; 256] = [0u8; 256];
    let header_end: usize = loop {
        if let Some(pos) = resp_buf.windows(4).position(|w: &[u8]| w == b"\r\n\r\n") {
            break pos + 4;
        }
        if resp_buf.len() > 16_384 {
            return Err(ERR_WS_HANDSHAKE_FAILED.to_string());
        }
        let n: usize = stream
            .read(&mut chunk)
            .map_err(|err: io::Error| format!("read WS handshake failed: {err}"))?;
        if n == 0 {
            return Err(ERR_WS_HANDSHAKE_FAILED.to_string());
        }
        resp_buf.extend_from_slice(&chunk[..n]);
    };
    let head_str: String = String::from_utf8_lossy(&resp_buf[..header_end]).into_owned();
    let mut lines: Lines<'_> = head_str.lines();
    let status_line: &str = lines.next().unwrap_or("");
    if !status_line.contains(WS_HTTP_101_TOKEN) {
        return Err(format!("{ERR_WS_HANDSHAKE_FAILED}: {status_line}"));
    }
    let mut accept_ok: bool = false;
    for line in lines {
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case(WS_HDR_ACCEPT_LOWER)
            && v.trim() == expected_accept
        {
            accept_ok = true;
            break;
        }
    }
    if !accept_ok {
        return Err(ERR_WS_BAD_ACCEPT.to_string());
    }
    let leftover: Vec<u8> = resp_buf[header_end..].to_vec();
    stream.set_read_timeout(Some(Duration::from_millis(SIGNAL_WS_POLL_SLICE_MS)));
    Ok((stream, leftover))
}

/// Writes one masked RFC 6455 client-to-server WebSocket frame.
///
/// # Arguments
///
/// - `&mut SignalWsStream` - Connected native WebSocket stream.
/// - `u8` - RFC 6455 opcode (`0x1` text, `0x8` close, `0xA` pong).
/// - `&[u8]` - Frame payload bytes.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_ws_frame(
    stream: &mut SignalWsStream,
    opcode: u8,
    payload: &[u8],
) -> io::Result<()> {
    let mask: [u8; 4] = next_ws_mask_key();
    let mut frame: Vec<u8> = Vec::with_capacity(payload.len() + 14);
    frame.push(0x80 | (opcode & 0x0F));
    if payload.len() < 126 {
        frame.push(0x80 | (payload.len() as u8));
    } else if payload.len() <= usize::from(u16::MAX) {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    let payload_start: usize = frame.len();
    frame.extend_from_slice(payload);
    apply_ws_mask_in_place(&mut frame[payload_start..], mask);
    stream.write_all(&frame)?;
    stream.flush()
}

/// Ensures at least `needed` bytes reside in `buf`, honoring cooperative `shutdown` and a frame-read deadline so half-open TCP links never spin indefinitely.
///
/// # Arguments
///
/// - `&mut SignalWsStream` - Connected native WebSocket stream.
/// - `&mut WsRxBuffer` - Persistent cursor-indexed inbound byte buffer.
/// - `usize` - Minimum required byte count.
/// - `bool` - When `true`, a timeout with an empty buffer yields `Ok(false)` instead of looping.
/// - `&AtomicBool` - Cooperative shutdown flag checked before and between read slices.
/// - `Instant` - Absolute deadline bounding partial frame assembly.
///
/// # Returns
///
/// - `io::Result<bool>` - `Ok(true)` when `needed` bytes are ready, `Ok(false)` on idle poll timeout.
#[cfg(not(target_arch = "wasm32"))]
fn ensure_ws_bytes(
    stream: &mut SignalWsStream,
    buf: &mut WsRxBuffer,
    needed: usize,
    allow_idle_timeout: bool,
    shutdown: &AtomicBool,
    deadline: Instant,
) -> io::Result<bool> {
    let mut chunk: [u8; 4096] = [0u8; 4096];
    while buf.len() < needed {
        if shutdown.load(Ordering::Acquire) {
            return Err(io::Error::new(ErrorKind::Interrupted, ERR_WS_SHUTDOWN));
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Err(io::Error::from(ErrorKind::UnexpectedEof)),
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(err)
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut =>
            {
                if shutdown.load(Ordering::Acquire) {
                    return Err(io::Error::new(ErrorKind::Interrupted, ERR_WS_SHUTDOWN));
                }
                if allow_idle_timeout && buf.is_empty() {
                    return Ok(false);
                }
                if Instant::now() >= deadline {
                    return Err(io::Error::new(ErrorKind::TimedOut, ERR_WS_FRAME_TIMEOUT));
                }
            }
            Err(err) => return Err(err),
        }
    }
    Ok(true)
}

/// Decodes an RFC 6455 close control frame payload into an optional 16-bit close status code and human-readable disconnect reason.
///
/// # Arguments
///
/// - `&[u8]` - Raw close frame payload bytes.
///
/// # Returns
///
/// - `(Option<u16>, String)` - Optional close code and formatted disconnect reason string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn decode_ws_close_reason(payload: &[u8]) -> (Option<u16>, String) {
    if payload.len() >= 2 {
        let code: u16 = u16::from_be_bytes([payload[0], payload[1]]);
        let reason_text: &str = from_utf8(&payload[2..]).unwrap_or("").trim();
        let formatted: String = if reason_text.is_empty() {
            format!("close {code}")
        } else {
            format!("close {code}: {reason_text}")
        };
        return (Some(code), formatted);
    }
    (None, SIGNAL_REASON_CLIENT_DISCONNECT.to_string())
}

/// Reads the next complete RFC 6455 frame from `stream`, returning `Ok(None)` when no frame arrived during the poll slice.
///
/// # Arguments
///
/// - `&mut SignalWsStream` - Connected native WebSocket stream.
/// - `&mut WsRxBuffer` - Persistent cursor-indexed inbound byte buffer preserving partial frames.
/// - `&AtomicBool` - Cooperative shutdown flag bounding partial frame reads.
///
/// # Returns
///
/// - `io::Result<Option<(bool, u8, Vec<u8>)>>` - `(fin, opcode, payload)` or `None` on idle timeout.
#[cfg(not(target_arch = "wasm32"))]
fn read_ws_frame(
    stream: &mut SignalWsStream,
    buf: &mut WsRxBuffer,
    shutdown: &AtomicBool,
) -> io::Result<Option<(bool, u8, Vec<u8>)>> {
    let deadline: Instant = Instant::now() + Duration::from_secs(SIGNAL_FRAME_READ_TIMEOUT_SECS);
    if !ensure_ws_bytes(stream, buf, 2, true, shutdown, deadline)? {
        return Ok(None);
    }
    let header_head: [u8; 2] = [buf.unread()[0], buf.unread()[1]];
    let fin: bool = (header_head[0] & 0x80) != 0;
    let opcode: u8 = header_head[0] & 0x0F;
    let masked: bool = (header_head[1] & 0x80) != 0;
    let len_code: u8 = header_head[1] & 0x7F;
    let mut header_len: usize = 2;
    let payload_len: usize = if len_code < 126 {
        usize::from(len_code)
    } else if len_code == 126 {
        let _: bool = ensure_ws_bytes(stream, buf, 4, false, shutdown, deadline)?;
        header_len = 4;
        let view: &[u8] = buf.unread();
        usize::from(u16::from_be_bytes([view[2], view[3]]))
    } else {
        let _: bool = ensure_ws_bytes(stream, buf, 10, false, shutdown, deadline)?;
        header_len = 10;
        let view: &[u8] = buf.unread();
        let len_u64: u64 = u64::from_be_bytes([
            view[2], view[3], view[4], view[5], view[6], view[7], view[8], view[9],
        ]);
        usize::try_from(len_u64)
            .map_err(|_| io::Error::new(ErrorKind::InvalidData, ERR_WS_FRAME_TOO_LARGE))?
    };
    if payload_len > SIGNAL_MAX_FRAME_BYTES {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            ERR_WS_FRAME_TOO_LARGE,
        ));
    }
    let mask_offset: usize = header_len;
    if masked {
        header_len += 4;
    }
    let total_len: usize = header_len.saturating_add(payload_len);
    let _: bool = ensure_ws_bytes(stream, buf, total_len, false, shutdown, deadline)?;
    let view: &[u8] = buf.unread();
    let mut payload: Vec<u8> = view[header_len..total_len].to_vec();
    if masked {
        let mask: [u8; 4] = [
            view[mask_offset],
            view[mask_offset + 1],
            view[mask_offset + 2],
            view[mask_offset + 3],
        ];
        apply_ws_mask_in_place(&mut payload, mask);
    }
    buf.consume(total_len);
    Ok(Some((fin, opcode, payload)))
}

/// Applies an inbound [`SignalServerMessage`] to the shared snapshot and emits typed [`SignalClientEvent`]s.
///
/// # Arguments
///
/// - `&Arc<Mutex<SignalSessionSnapshot>>` - Shared session state lock.
/// - `&Sender<SignalClientEvent>` - Event channel read by the UI thread.
/// - `SignalServerMessage` - Decoded server signaling message.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn handle_inbound_signal_message(
    state: &Arc<Mutex<SignalSessionSnapshot>>,
    event_tx: &Sender<SignalClientEvent>,
    msg: SignalServerMessage,
) {
    match msg {
        SignalServerMessage::NetworkCreated {
            network_id,
            node_id,
            node_secret,
            role,
            invite,
            topology,
        } => {
            if let Ok(mut guard) = state.lock() {
                let net_name: String = topology.try_get_network_name().clone().unwrap_or_default();
                let _: &mut SignalSessionSnapshot = guard
                    .set_network_id(network_id.clone())
                    .set_network_name(net_name)
                    .set_topology_mode(topology.get_topology_mode())
                    .set_node_id(node_id.clone())
                    .set_node_secret(node_secret.clone())
                    .set_role(role)
                    .set_last_join_code(invite.get_join_code().clone())
                    .set_last_join_secret(invite.get_join_secret().clone())
                    .set_connected(true)
                    .set_topology(Some(topology.clone()))
                    .set_last_error(String::new());
            }
            let _: bool = event_tx
                .send(SignalClientEvent::Connected {
                    network_id,
                    node_id,
                    node_secret,
                    role,
                    invite: Some(invite),
                    topology,
                })
                .is_ok();
        }
        SignalServerMessage::NetworkJoined {
            network_id,
            node_id,
            node_secret,
            role,
            topology,
        } => {
            if let Ok(mut guard) = state.lock() {
                let net_name: String = topology.try_get_network_name().clone().unwrap_or_default();
                let _: &mut SignalSessionSnapshot = guard
                    .set_network_id(network_id.clone())
                    .set_network_name(net_name)
                    .set_topology_mode(topology.get_topology_mode())
                    .set_node_id(node_id.clone())
                    .set_node_secret(node_secret.clone())
                    .set_role(role)
                    .set_connected(true)
                    .set_topology(Some(topology.clone()))
                    .set_last_error(String::new());
            }
            let _: bool = event_tx
                .send(SignalClientEvent::Connected {
                    network_id,
                    node_id,
                    node_secret,
                    role,
                    invite: None,
                    topology,
                })
                .is_ok();
        }
        SignalServerMessage::Authenticated {
            network_id,
            node_id,
            role,
            topology,
        } => {
            let saved_secret: String = state
                .lock()
                .map(|g: MutexGuard<'_, SignalSessionSnapshot>| g.get_node_secret().clone())
                .unwrap_or_default();
            if let Ok(mut guard) = state.lock() {
                let net_name: String = topology.try_get_network_name().clone().unwrap_or_default();
                let _: &mut SignalSessionSnapshot = guard
                    .set_network_id(network_id.clone())
                    .set_network_name(net_name)
                    .set_topology_mode(topology.get_topology_mode())
                    .set_node_id(node_id.clone())
                    .set_role(role)
                    .set_connected(true)
                    .set_topology(Some(topology.clone()))
                    .set_last_error(String::new());
            }
            let _: bool = event_tx
                .send(SignalClientEvent::Connected {
                    network_id,
                    node_id,
                    node_secret: saved_secret,
                    role,
                    invite: None,
                    topology,
                })
                .is_ok();
        }
        SignalServerMessage::TopologySnapshot { topology }
        | SignalServerMessage::TopologyUpdated { topology } => {
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot = guard
                    .set_topology_mode(topology.get_topology_mode())
                    .set_topology(Some(topology.clone()));
            }
            let _: bool = event_tx
                .send(SignalClientEvent::TopologyUpdated(topology))
                .is_ok();
        }
        SignalServerMessage::NodeJoined { epoch, node, .. } => {
            let _: bool = event_tx
                .send(SignalClientEvent::NodeJoined { epoch, node })
                .is_ok();
        }
        SignalServerMessage::NodeLeft {
            epoch,
            node_id,
            reason,
            ..
        } => {
            let _: bool = event_tx
                .send(SignalClientEvent::NodeLeft {
                    epoch,
                    node_id,
                    reason,
                })
                .is_ok();
        }
        SignalServerMessage::InviteCreated { invite, .. } => {
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot = guard
                    .set_last_join_code(invite.get_join_code().clone())
                    .set_last_join_secret(invite.get_join_secret().clone());
            }
            let _: bool = event_tx
                .send(SignalClientEvent::InviteCreated(invite))
                .is_ok();
        }
        SignalServerMessage::Relay {
            network_id,
            seq,
            scope,
            from_node_id,
            from_role,
            from_device_id,
            server_ts_ms,
            ttl,
            hop_path,
            msg_id,
            correlation_id,
            payload,
            ..
        } => {
            let _: bool = event_tx
                .send(SignalClientEvent::RelayReceived {
                    network_id,
                    seq,
                    scope,
                    from_node_id,
                    from_role,
                    from_device_id,
                    server_ts_ms,
                    ttl,
                    hop_path,
                    msg_id,
                    correlation_id,
                    payload,
                })
                .is_ok();
        }
        SignalServerMessage::NetworkClosed { network_id, reason } => {
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot = guard.set_connected(false);
            }
            let _: bool = event_tx
                .send(SignalClientEvent::NetworkClosed { network_id, reason })
                .is_ok();
        }
        SignalServerMessage::Error { code, message, .. } => {
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot =
                    guard.set_last_error(format!("{code}: {message}"));
            }
            let _: bool = event_tx
                .send(SignalClientEvent::Error { code, message })
                .is_ok();
        }
        SignalServerMessage::NodeOnline {
            epoch,
            node_id,
            role,
            ..
        }
        | SignalServerMessage::NodeReconnected {
            epoch,
            node_id,
            role,
            ..
        } => {
            if let Ok(mut guard) = state.lock()
                && let Some(topo) = guard.get_mut_topology().as_mut()
            {
                let next_epoch: u64 = topo.get_epoch().max(epoch);
                let _: &mut SignalTopologySnapshot = topo.set_epoch(next_epoch);
                if let Some(node) = topo
                    .get_mut_nodes()
                    .iter_mut()
                    .find(|n: &&mut SignalNodeInfo| n.get_node_id().as_str() == node_id.as_str())
                {
                    let _: &mut SignalNodeInfo = node.set_online(true).set_role(role);
                }
            }
            let _: bool = event_tx
                .send(SignalClientEvent::NodePresenceChanged {
                    epoch,
                    node_id,
                    role,
                    online: true,
                })
                .is_ok();
        }
        SignalServerMessage::NodeOffline {
            epoch,
            node_id,
            role,
            ..
        } => {
            if let Ok(mut guard) = state.lock()
                && let Some(topo) = guard.get_mut_topology().as_mut()
            {
                let next_epoch: u64 = topo.get_epoch().max(epoch);
                let _: &mut SignalTopologySnapshot = topo.set_epoch(next_epoch);
                if let Some(node) = topo
                    .get_mut_nodes()
                    .iter_mut()
                    .find(|n: &&mut SignalNodeInfo| n.get_node_id().as_str() == node_id.as_str())
                {
                    let _: &mut SignalNodeInfo = node.set_online(false).set_role(role);
                }
            }
            let _: bool = event_tx
                .send(SignalClientEvent::NodePresenceChanged {
                    epoch,
                    node_id,
                    role,
                    online: false,
                })
                .is_ok();
        }
        SignalServerMessage::NodeUpdated { epoch, node, .. } => {
            if let Ok(mut guard) = state.lock()
                && let Some(topo) = guard.get_mut_topology().as_mut()
            {
                let next_epoch: u64 = topo.get_epoch().max(epoch);
                let _: &mut SignalTopologySnapshot = topo.set_epoch(next_epoch);
                if let Some(existing) =
                    topo.get_mut_nodes()
                        .iter_mut()
                        .find(|n: &&mut SignalNodeInfo| {
                            n.get_node_id().as_str() == node.get_node_id().as_str()
                        })
                {
                    *existing = node.clone();
                } else {
                    topo.get_mut_nodes().push(node.clone());
                }
            }
            let _: bool = event_tx
                .send(SignalClientEvent::NodeUpdated { epoch, node })
                .is_ok();
        }
        SignalServerMessage::Offer { .. }
        | SignalServerMessage::Answer { .. }
        | SignalServerMessage::IceCandidate { .. }
        | SignalServerMessage::Ack { .. }
        | SignalServerMessage::Pong { .. } => {}
    }
}

/// Runs the dedicated background native WebSocket pump for [`SignalMeshSession`].
///
/// # Arguments
///
/// - `String` - Complete `ws://` or `wss://` endpoint URL.
/// - `SignalClientMessage` - First-frame handshake message (`CreateNetwork`, `JoinNetwork`, or `Auth`).
/// - `Receiver<SignalClientMessage>` - Outbound command channel from the UI/runtime thread.
/// - `Sender<SignalClientEvent>` - Inbound event channel toward the UI/runtime thread.
/// - `Arc<Mutex<SignalSessionSnapshot>>` - Shared session state snapshot.
/// - `Arc<AtomicBool>` - Cooperative shutdown flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_signal_ws_worker(
    ws_url: String,
    handshake: SignalClientMessage,
    cmd_rx: Receiver<SignalClientMessage>,
    event_tx: Sender<SignalClientEvent>,
    state: Arc<Mutex<SignalSessionSnapshot>>,
    shutdown: Arc<AtomicBool>,
) {
    let (mut stream, rx_initial): (SignalWsStream, Vec<u8>) = match dial_ws_stream(&ws_url) {
        Ok(pair) => pair,
        Err(err) => {
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot =
                    guard.set_connected(false).set_last_error(err.clone());
            }
            let _: bool = event_tx.send(SignalClientEvent::Disconnected(err)).is_ok();
            return;
        }
    };
    let mut rx_buf: WsRxBuffer = WsRxBuffer::from_vec(rx_initial);
    if shutdown.load(Ordering::Acquire) {
        let _: io::Result<()> = write_ws_frame(&mut stream, WS_OPCODE_CLOSE, &[]);
        if let Ok(mut guard) = state.lock() {
            let _: &mut SignalSessionSnapshot = guard.set_connected(false);
        }
        return;
    }
    let handshake_bytes: Vec<u8> = match to_vec(&handshake) {
        Ok(bytes) => bytes,
        Err(err) => {
            let msg: String = format!("serialize signaling handshake failed: {err}");
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot =
                    guard.set_connected(false).set_last_error(msg.clone());
            }
            let _: bool = event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
            return;
        }
    };
    if let Err(err) = write_ws_frame(&mut stream, WS_OPCODE_TEXT, &handshake_bytes) {
        let msg: String = format!("send signaling handshake failed: {err}");
        if let Ok(mut guard) = state.lock() {
            let _: &mut SignalSessionSnapshot =
                guard.set_connected(false).set_last_error(msg.clone());
        }
        let _: bool = event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
        return;
    }
    let mut frag_buf: Vec<u8> = Vec::new();
    let mut in_frag: bool = false;
    let mut last_ping: Instant = Instant::now();
    let mut awaiting_pong_since: Option<Instant> = None;
    let ping_interval: Duration = Duration::from_secs(SIGNAL_CLIENT_PING_INTERVAL_SECS);
    let pong_timeout: Duration = Duration::from_secs(SIGNAL_CLIENT_PONG_TIMEOUT_SECS);
    while !shutdown.load(Ordering::Acquire) {
        while let Ok(cmd) = cmd_rx.try_recv() {
            if let Ok(bytes) = to_vec(&cmd)
                && let Err(err) = write_ws_frame(&mut stream, WS_OPCODE_TEXT, &bytes)
            {
                let msg: String = format!("send signaling frame failed: {err}");
                if let Ok(mut guard) = state.lock() {
                    let _: &mut SignalSessionSnapshot =
                        guard.set_connected(false).set_last_error(msg.clone());
                }
                let _: bool = event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
                return;
            }
        }
        if awaiting_pong_since.is_some_and(|since: Instant| since.elapsed() >= pong_timeout) {
            let msg: String = ERR_WS_HEARTBEAT_TIMEOUT.to_string();
            if let Ok(mut guard) = state.lock() {
                let _: &mut SignalSessionSnapshot =
                    guard.set_connected(false).set_last_error(msg.clone());
            }
            let _: bool = event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
            return;
        }
        if last_ping.elapsed() >= ping_interval {
            last_ping = Instant::now();
            let ping_msg: SignalClientMessage = SignalClientMessage::Ping {
                ts: Some(current_runtime_epoch_secs().saturating_mul(1_000)),
            };
            if let Ok(bytes) = to_vec(&ping_msg) {
                if let Err(err) = write_ws_frame(&mut stream, WS_OPCODE_TEXT, &bytes) {
                    let msg: String = format!("send signaling heartbeat failed: {err}");
                    if let Ok(mut guard) = state.lock() {
                        let _: &mut SignalSessionSnapshot =
                            guard.set_connected(false).set_last_error(msg.clone());
                    }
                    let _: bool = event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
                    return;
                }
                let _: &mut Instant = awaiting_pong_since.get_or_insert_with(Instant::now);
            }
        }
        match read_ws_frame(&mut stream, &mut rx_buf, &shutdown) {
            Ok(None) => {}
            Ok(Some((fin, opcode, payload))) => {
                awaiting_pong_since = None;
                match opcode {
                    WS_OPCODE_PING => {
                        if let Err(err) = write_ws_frame(&mut stream, WS_OPCODE_PONG, &payload) {
                            let msg: String = format!("send signaling pong failed: {err}");
                            if let Ok(mut guard) = state.lock() {
                                let _: &mut SignalSessionSnapshot =
                                    guard.set_connected(false).set_last_error(msg.clone());
                            }
                            let _: bool =
                                event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
                            return;
                        }
                    }
                    WS_OPCODE_PONG => {}
                    WS_OPCODE_CLOSE => {
                        let (close_code, close_reason): (Option<u16>, String) =
                            decode_ws_close_reason(&payload);
                        let _: io::Result<()> = write_ws_frame(&mut stream, WS_OPCODE_CLOSE, &[]);
                        if let Ok(mut guard) = state.lock() {
                            let _: &mut SignalSessionSnapshot = guard.set_connected(false);
                            if close_code.is_some_and(|c: u16| c != 1000)
                                && guard.get_last_error().is_empty()
                            {
                                let _: &mut SignalSessionSnapshot =
                                    guard.set_last_error(close_reason.clone());
                            }
                        }
                        let _: bool = event_tx
                            .send(SignalClientEvent::Disconnected(close_reason))
                            .is_ok();
                        return;
                    }
                    WS_OPCODE_TEXT => {
                        if fin && !in_frag {
                            if let Ok(parsed) = from_slice::<SignalServerMessage>(&payload) {
                                handle_inbound_signal_message(&state, &event_tx, parsed);
                            }
                        } else {
                            frag_buf.clear();
                            frag_buf.extend_from_slice(&payload);
                            in_frag = true;
                            if fin {
                                in_frag = false;
                                if let Ok(parsed) = from_slice::<SignalServerMessage>(&frag_buf) {
                                    handle_inbound_signal_message(&state, &event_tx, parsed);
                                }
                                frag_buf.clear();
                            }
                        }
                    }
                    WS_OPCODE_CONT if in_frag => {
                        if frag_buf.len().saturating_add(payload.len()) <= SIGNAL_MAX_FRAME_BYTES {
                            frag_buf.extend_from_slice(&payload);
                            if fin {
                                in_frag = false;
                                if let Ok(parsed) = from_slice::<SignalServerMessage>(&frag_buf) {
                                    handle_inbound_signal_message(&state, &event_tx, parsed);
                                }
                                frag_buf.clear();
                            }
                        } else {
                            frag_buf.clear();
                            in_frag = false;
                        }
                    }
                    _ => {}
                }
            }
            Err(err)
                if shutdown.load(Ordering::Acquire) && err.kind() == ErrorKind::Interrupted =>
            {
                break;
            }
            Err(err) => {
                let msg: String = format!("signaling socket closed: {err}");
                if let Ok(mut guard) = state.lock() {
                    let _: &mut SignalSessionSnapshot =
                        guard.set_connected(false).set_last_error(msg.clone());
                }
                let _: bool = event_tx.send(SignalClientEvent::Disconnected(msg)).is_ok();
                return;
            }
        }
    }
    while let Ok(cmd) = cmd_rx.try_recv() {
        if let Ok(bytes) = to_vec(&cmd) {
            let _: io::Result<()> = write_ws_frame(&mut stream, WS_OPCODE_TEXT, &bytes);
        }
    }
    let _: io::Result<()> = write_ws_frame(&mut stream, WS_OPCODE_CLOSE, &[]);
    if let Ok(mut guard) = state.lock() {
        let _: &mut SignalSessionSnapshot = guard.set_connected(false);
    }
}

/// Executes an HTTP GET or POST JSON request against a signaling REST endpoint using `http_request`.
///
/// # Arguments
///
/// - `&str` - HTTP method (`"GET"`, `"POST"`, `"DELETE"`).
/// - `&str` - Complete HTTP/HTTPS target URL.
/// - `Option<&str>` - Optional bearer node secret token.
/// - `Option<&[u8]>` - Optional JSON request body bytes.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Raw UTF-8 JSON response body bytes on 2xx or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn send_signal_http_request(
    method: &str,
    url: &str,
    bearer_token: Option<&str>,
    body: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    let client: HttpClient = HttpClient::builder()
        .timeout(SIGNAL_HTTP_TIMEOUT_MS)
        .connect_timeout(SIGNAL_HTTP_CONNECT_TIMEOUT_MS)
        .keep_alive(false)
        .decode(true)
        .build();
    let mut req: RequestBuilder = match method {
        "POST" => {
            let mut b: RequestBuilder = client.post(url);
            if let Some(payload) = body {
                let _: &mut RequestBuilder = b.body(payload.to_vec());
            }
            b
        }
        "DELETE" => client.delete(url),
        _ => client.get(url),
    };
    let _: &mut RequestBuilder = req.header(HDR_CONTENT_TYPE, MIME_APPLICATION_JSON);
    if let Some(tok) = bearer_token.filter(|t: &&str| !t.trim().is_empty()) {
        let auth_val: String = format!("Bearer {}", tok.trim());
        let _: &mut RequestBuilder = req.header(HDR_AUTHORIZATION, auth_val.as_str());
    }
    let resp: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("signaling HTTP {method} {url} failed: {err:?}"))?;
    let status: u16 = u16::try_from(resp.get_status_code()).unwrap_or(500);
    let bytes: Vec<u8> = resp.get_body().clone();
    if !(200..300).contains(&status) {
        let detail: String = String::from_utf8_lossy(&bytes).into_owned();
        return Err(format!("signaling HTTP {status}: {detail}"));
    }
    Ok(bytes)
}
