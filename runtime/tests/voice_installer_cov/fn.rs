use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn read_http_request_head_and_body(stream: &mut TcpStream) -> (String, String) {
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut req_bytes: Vec<u8> = Vec::new();
    let mut buf: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut expected_total: Option<usize> = None;
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                req_bytes.extend_from_slice(&buf[..n]);
                if header_end.is_none()
                    && let Some(pos) = req_bytes.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
                {
                    let end_idx: usize = pos + 4;
                    header_end = Some(end_idx);
                    let head_text: String =
                        String::from_utf8_lossy(&req_bytes[..end_idx]).into_owned();
                    let content_len: usize = head_text
                        .lines()
                        .find_map(|line: &str| {
                            let (k, v): (&str, &str) = line.split_once(':')?;
                            if k.trim().eq_ignore_ascii_case("content-length") {
                                v.trim().parse::<usize>().ok()
                            } else {
                                None
                            }
                        })
                        .unwrap_or(0);
                    expected_total = Some(end_idx.saturating_add(content_len));
                }
                if let Some(total) = expected_total
                    && req_bytes.len() >= total
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let head_end_idx: usize = header_end.unwrap_or(req_bytes.len());
    let head_str: String = String::from_utf8_lossy(&req_bytes[..head_end_idx]).into_owned();
    let body_str: String = String::from_utf8_lossy(&req_bytes[head_end_idx..]).into_owned();
    (head_str, body_str)
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn_loopback_server<F>(handler: F) -> (SocketAddr, Arc<AtomicBool>, JoinHandle<()>)
where
    F: Fn(usize, &str, &str, &mut TcpStream) + Send + 'static,
{
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_srv: Arc<AtomicBool> = Arc::clone(&stop);
    let handle: JoinHandle<()> = spawn(move || {
        for req_idx in 0..256_usize {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            if stop_srv.load(Ordering::Acquire) {
                break;
            }
            let (head, body): (String, String) = read_http_request_head_and_body(&mut stream);
            let first_line: &str = head.lines().next().unwrap_or("");
            if first_line.contains("GET /__stop__ ") {
                break;
            }
            handler(req_idx, &head, &body, &mut stream);
        }
    });
    (addr, stop, handle)
}

#[cfg(not(target_arch = "wasm32"))]
fn stop_loopback_server(addr: SocketAddr, stop: &Arc<AtomicBool>, handle: JoinHandle<()>) {
    stop.store(true, Ordering::Release);
    if let Ok(mut stream) = TcpStream::connect(addr) {
        let _: Result<(), io::Error> = stream.set_write_timeout(Some(Duration::from_secs(1)));
        let _: Result<(), io::Error> =
            stream.write_all(b"GET /__stop__ HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    }
    let _: bool = handle.join().is_ok();
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_request_range_header(head: &str, total_len: usize) -> Option<(usize, usize)> {
    let last_valid: usize = total_len.saturating_sub(1);
    for line in head.lines() {
        let lower: String = line.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("range: bytes=")
            && let Some((s_str, e_str)) = rest.trim().split_once('-')
            && let (Ok(start), Ok(end)) = (s_str.parse::<usize>(), e_str.parse::<usize>())
        {
            return Some((start.min(last_valid), end.min(last_valid)));
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn write_http_raw_response(
    stream: &mut TcpStream,
    status_line: &str,
    extra_headers: &str,
    body: &[u8],
) {
    let head: String = format!(
        "HTTP/1.1 {status_line}\r\n{extra_headers}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _: Result<(), io::Error> = stream.write_all(head.as_bytes());
    let _: Result<(), io::Error> = stream.write_all(body);
    let _: Result<(), io::Error> = stream.flush();
}

#[cfg(not(target_arch = "wasm32"))]
fn write_http_chunked_response(
    stream: &mut TcpStream,
    status_line: &str,
    extra_headers: &str,
    chunks: &[&[u8]],
) {
    let head: String = format!(
        "HTTP/1.1 {status_line}\r\n{extra_headers}Transfer-Encoding: chunked\r\nConnection: close\r\n\r\n"
    );
    let _: Result<(), io::Error> = stream.write_all(head.as_bytes());
    for part in chunks.iter() {
        let size_line: String = format!("{:x}\r\n", part.len());
        let _: Result<(), io::Error> = stream.write_all(size_line.as_bytes());
        let _: Result<(), io::Error> = stream.write_all(part);
        let _: Result<(), io::Error> = stream.write_all(b"\r\n");
    }
    let _: Result<(), io::Error> = stream.write_all(b"0\r\n\r\n");
    let _: Result<(), io::Error> = stream.flush();
}

#[cfg(not(target_arch = "wasm32"))]
fn make_custom_model_spec(id: &str, url: &str, filename: &str) -> BuiltInVoiceModelSpec {
    let mut spec: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        id.to_string(),
        format!("Test {id}"),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec!["en-US".to_string()],
        "1 KB".to_string(),
        "Synthetic unit test voice model".to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = spec
        .set_download_url(url.to_string())
        .set_filename(filename.to_string());
    spec
}

#[cfg(not(target_arch = "wasm32"))]
fn make_deterministic_payload(len: usize) -> Vec<u8> {
    (0..len)
        .map(|i: usize| ((i * 31 + 17) % 251) as u8)
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn make_click_frame(len: usize, spike: i16) -> Vec<i16> {
    let mut frame: Vec<i16> = vec![0_i16; len];
    if !frame.is_empty() {
        frame[0] = spike;
    }
    for (idx, slot) in frame.iter_mut().enumerate().skip(1) {
        *slot = if idx % 2 == 1 { -1_i16 } else { 0_i16 };
    }
    frame
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn install_null_pcm_sink(engine: &VoiceEngineHandle, sample_rate_hz: u32) {
    let mut child: Child = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdin_pipe: Option<ChildStdin> = child.stdin.take();
    let sink: PersistentRawPcmPlayer = engine.pcm_player();
    let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = safe_rwlock_write(&sink.inner);
    guard.child = Some(child);
    guard.stdin = stdin_pipe;
    guard.sample_rate_hz = sample_rate_hz;
    guard.playing_until = None;
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn spawn_shell_child(script: &str, piped_stdin: bool) -> Child {
    let stdin_cfg: Stdio = if piped_stdin {
        Stdio::piped()
    } else {
        Stdio::null()
    };
    Command::new("sh")
        .arg("-c")
        .arg(script)
        .stdin(stdin_cfg)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
fn poll_until<F>(timeout_ms: u64, mut predicate: F) -> bool
where
    F: FnMut() -> bool,
{
    let deadline: Instant = Instant::now() + Duration::from_millis(timeout_ms);
    while Instant::now() < deadline {
        if predicate() {
            return true;
        }
        sleep(Duration::from_millis(10));
    }
    predicate()
}

#[cfg(not(target_arch = "wasm32"))]
fn push_stage_label(stages: &mut Vec<String>, label: &str) {
    if !label.is_empty() {
        stages.push(label.to_string());
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_sleep_runs_on_multithread_current_thread_and_blocking_contexts() {
    voice_sleep(Duration::from_millis(0));
    let ct_rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
    ct_rt.block_on(async {
        let handle: Handle = Handle::current();
        assert_eq!(handle.runtime_flavor(), RuntimeFlavor::CurrentThread);
        voice_sleep(Duration::from_millis(0));
    });
    let mt_rt: Runtime = Builder::new_multi_thread()
        .worker_threads(2)
        .enable_time()
        .build()
        .unwrap();
    mt_rt.block_on(async {
        let handle: Handle = Handle::current();
        assert_eq!(handle.runtime_flavor(), RuntimeFlavor::MultiThread);
        voice_sleep(Duration::from_millis(1));
    });
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_default_paths_and_save_config_error_branches() {
    let cfg_default: PathBuf = default_voice_config_path();
    assert!(cfg_default.ends_with(VOICE_CONFIG_FILE_NAME));
    assert!(
        cfg_default
            .to_string_lossy()
            .contains(AGENT_CONFIG_DIR_NAME)
    );
    let models_default: PathBuf = default_voice_models_dir();
    assert!(models_default.ends_with(VOICE_MODELS_SUBDIR_NAME));
    assert!(
        models_default
            .to_string_lossy()
            .contains(VOICE_MODELS_PARENT_DIR)
    );
    let bin_default: PathBuf = default_voice_bin_dir();
    assert!(bin_default.ends_with(VOICE_MODELS_SUBDIR_NAME));
    assert!(bin_default.to_string_lossy().contains(VOICE_BIN_PARENT_DIR));
    let dir: PathBuf = make_temp_dir("voice-save-cfg-cov");
    let cfg: VoiceConfig = VoiceConfig::default();
    let blocker: PathBuf = dir.join("blocker-file");
    fs::write(&blocker, b"x").unwrap();
    let parent_err: String = save_voice_config(&blocker.join("voice.json"), &cfg).unwrap_err();
    assert!(parent_err.contains("create voice config dir failed"));
    let tmp_dir_conflict: PathBuf = dir.join("blocked-tmp.tmp");
    fs::create_dir_all(&tmp_dir_conflict).unwrap();
    let write_err: String = save_voice_config(&dir.join("blocked-tmp.json"), &cfg).unwrap_err();
    assert!(write_err.contains("write temp voice config failed"));
    let dest_is_dir: PathBuf = dir.join("dest-is-dir.json");
    fs::create_dir_all(&dest_is_dir).unwrap();
    let rename_err: String = save_voice_config(&dest_is_dir, &cfg).unwrap_err();
    assert!(rename_err.contains("commit voice config failed"));
    let nested_ok: PathBuf = dir.join("sub").join("ok.json");
    save_voice_config(&nested_ok, &cfg).unwrap();
    assert!(nested_ok.is_file());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_engine_delete_model_removes_nested_and_flat_artifacts_and_validates_id() {
    let dir: PathBuf = make_temp_dir("voice-delete-model-cov");
    let handle: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    assert!(handle.delete_model("unknown-model-id").is_err());
    assert!(!handle.delete_model(VOICE_MODEL_ID_WHISPER_TINY).unwrap());
    let spec: BuiltInVoiceModelSpec = find_voice_model_spec(VOICE_MODEL_ID_WHISPER_TINY).unwrap();
    let nested_dir: PathBuf = dir.join(spec.get_id().as_str());
    fs::create_dir_all(&nested_dir).unwrap();
    fs::write(nested_dir.join(spec.get_filename().as_str()), b"weights").unwrap();
    fs::write(dir.join(spec.get_filename().as_str()), b"flat").unwrap();
    handle.refresh_runners();
    assert!(
        handle
            .status()
            .get_installed_model_ids()
            .iter()
            .any(|id: &String| id == VOICE_MODEL_ID_WHISPER_TINY)
    );
    assert!(handle.delete_model(VOICE_MODEL_ID_WHISPER_TINY).unwrap());
    assert!(!nested_dir.exists());
    assert!(!dir.join(spec.get_filename().as_str()).exists());
    assert!(
        !handle
            .status()
            .get_installed_model_ids()
            .iter()
            .any(|id: &String| id == VOICE_MODEL_ID_WHISPER_TINY)
    );
    let file_artifact: PathBuf = dir.join(spec.get_id().as_str());
    fs::write(&file_artifact, b"stray-file").unwrap();
    assert!(handle.delete_model(VOICE_MODEL_ID_WHISPER_TINY).unwrap());
    assert!(!file_artifact.exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_prepare_spoken_text_and_cjk_edge_cases() {
    assert!(text_contains_cjk("\u{3400}"));
    assert!(text_contains_cjk("\u{4E2D}"));
    assert!(text_contains_cjk("\u{F900}"));
    assert!(text_contains_cjk("\u{3002}"));
    assert!(!text_contains_cjk("plain ascii 123"));
    assert_eq!(
        prepare_spoken_response_text("Keep me <think>unclosed hidden tail"),
        "Keep me"
    );
    assert_eq!(
        prepare_spoken_response_text("Before <think>done</think>"),
        "Before"
    );
    assert_eq!(
        prepare_spoken_response_text("####### Seven"),
        "####### Seven"
    );
    assert_eq!(prepare_spoken_response_text("#hashtag"), "#hashtag");
    assert_eq!(prepare_spoken_response_text("#\tTabTitle"), "TabTitle");
    assert_eq!(prepare_spoken_response_text("#"), "");
    assert_eq!(
        prepare_spoken_response_text("2) Second item"),
        "Second item"
    );
    let inline_sample: &str = "!bang ![alt](https://example.com/i.png) snake_case _em_ a_ _b ~~del~~ http://drop.me (https://drop2.me) !";
    assert_eq!(
        prepare_spoken_response_text(inline_sample),
        "!bang alt snake_case em a b del !"
    );
    assert_eq!(
        prepare_spoken_response_text("prefix [unclosed"),
        "prefix [unclosed"
    );
    assert_eq!(prepare_spoken_response_text("prefix [end]"), "prefix [end]");
    assert_eq!(prepare_spoken_response_text("[np] next"), "[np] next");
    assert_eq!(
        prepare_spoken_response_text("[nb](no-close"),
        "[nb](no-close"
    );
    assert_eq!(
        prepare_spoken_response_text("```rust\nfn only_en() {}\n```"),
        VOICE_CODE_ONLY_FALLBACK_EN
    );
    assert_eq!(
        prepare_spoken_response_text("~~~rust\nlet a = \"中文\";\nlet b = \"再一行\";\n~~~"),
        VOICE_CODE_ONLY_FALLBACK_ZH
    );
    assert_eq!(
        prepare_spoken_response_text("<think>中文</think>\n```\nascii_code\n```"),
        VOICE_CODE_ONLY_FALLBACK_ZH
    );
    assert_eq!(
        prepare_spoken_response_text("https://only-url.example\n| --- | :---: |\n***\n-*-"),
        "--"
    );
    assert_eq!(prepare_spoken_response_text("<think>only</think>"), "");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_parse_wav_pcm_bytes_and_classify_output_device_edges() {
    assert!(parse_wav_pcm_bytes(&[0_u8; 10]).is_none());
    let mut bad_riff: Vec<u8> = vec![0_u8; 44];
    bad_riff[0..4].copy_from_slice(b"XXXX");
    bad_riff[8..12].copy_from_slice(b"WAVE");
    assert!(parse_wav_pcm_bytes(&bad_riff).is_none());
    let mut bad_wave: Vec<u8> = vec![0_u8; 44];
    bad_wave[0..4].copy_from_slice(b"RIFF");
    bad_wave[8..12].copy_from_slice(b"XXXX");
    assert!(parse_wav_pcm_bytes(&bad_wave).is_none());
    let samples: [i16; 4] = [100, -100, 200, -200];
    let valid_wav: Vec<u8> = encode_pcm_i16_to_wav_bytes(16_000, &samples);
    let (parsed_sr, parsed_pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&valid_wav).unwrap();
    assert_eq!(parsed_sr, 16_000);
    assert_eq!(parsed_pcm.len(), 8);
    let mut low_sr_wav: Vec<u8> = valid_wav.clone();
    low_sr_wav[24..28].copy_from_slice(&4_000_u32.to_le_bytes());
    let (fallback_sr, _): (u32, Vec<u8>) = parse_wav_pcm_bytes(&low_sr_wav).unwrap();
    assert_eq!(fallback_sr, VOICE_DEFAULT_RAW_PCM_RATE);
    let mut odd_chunk_wav: Vec<u8> = Vec::new();
    odd_chunk_wav.extend_from_slice(b"RIFF");
    odd_chunk_wav.extend_from_slice(&60_u32.to_le_bytes());
    odd_chunk_wav.extend_from_slice(b"WAVE");
    odd_chunk_wav.extend_from_slice(b"fmt ");
    odd_chunk_wav.extend_from_slice(&8_u32.to_le_bytes());
    odd_chunk_wav.extend_from_slice(&[0_u8; 8]);
    odd_chunk_wav.extend_from_slice(b"JUNK");
    odd_chunk_wav.extend_from_slice(&3_u32.to_le_bytes());
    odd_chunk_wav.extend_from_slice(b"abc\0");
    odd_chunk_wav.extend_from_slice(b"data");
    odd_chunk_wav.extend_from_slice(&4_u32.to_le_bytes());
    odd_chunk_wav.extend_from_slice(&[1_u8, 2_u8, 3_u8, 4_u8]);
    odd_chunk_wav.extend_from_slice(&[0_u8; 8]);
    let (odd_sr, odd_pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&odd_chunk_wav).unwrap();
    assert_eq!(odd_sr, VOICE_DEFAULT_RAW_PCM_RATE);
    assert_eq!(odd_pcm, vec![1_u8, 2_u8, 3_u8, 4_u8]);
    let mut no_data_wav: Vec<u8> = vec![0_u8; 44];
    no_data_wav[0..4].copy_from_slice(b"RIFF");
    no_data_wav[8..12].copy_from_slice(b"WAVE");
    no_data_wav[12..16].copy_from_slice(b"JUNK");
    no_data_wav[16..20].copy_from_slice(&20_u32.to_le_bytes());
    assert!(parse_wav_pcm_bytes(&no_data_wav).is_none());
    let smoothed: Vec<u8> = float_samples_to_pcm_le_bytes(&[0.0_f32; 256]);
    assert!(smoothed.len() > 512);
    assert_eq!(
        classify_audio_output_device_name(""),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        classify_audio_output_device_name("   "),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        classify_audio_output_device_name("AirPods Pro"),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        classify_audio_output_device_name("USB Audio Headset"),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        classify_audio_output_device_name("Handset Receiver"),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        classify_audio_output_device_name("Built-in Output"),
        AudioOutputRoute::Speaker
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_resolve_model_weight_and_content_range_branches() {
    assert_eq!(parse_content_range_total("bytes 0-10/*"), None);
    assert_eq!(parse_content_range_total("bytes 0-10/"), None);
    assert_eq!(parse_content_range_total("bytes 0-10/0"), None);
    assert_eq!(parse_content_range_total("bytes 0-10/nan"), None);
    assert_eq!(parse_content_range_total("invalid"), None);
    assert_eq!(parse_content_range_total("bytes 0-10/42"), Some(42));
    let dir: PathBuf = make_temp_dir("voice-weight-resolve");
    let flat_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("flat-m", "http://127.0.0.1/f.onnx", "flat.onnx");
    let flat_file: PathBuf = dir.join("flat.onnx");
    fs::write(&flat_file, b"flat-bytes").unwrap();
    assert_eq!(resolve_voice_model_path(&dir, &flat_spec), flat_file);
    let exact_sub_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("exact-sub", "http://127.0.0.1/e.onnx", "exact.onnx");
    let exact_sub_dir: PathBuf = dir.join("exact-sub").join("inner");
    fs::create_dir_all(&exact_sub_dir).unwrap();
    fs::write(exact_sub_dir.join("exact.onnx"), b"exact-bytes").unwrap();
    assert_eq!(
        resolve_voice_model_path(&dir, &exact_sub_spec),
        exact_sub_dir.join("exact.onnx")
    );
    let fallback_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("fb-onnx", "http://127.0.0.1/k.onnx", "expected.onnx");
    let fb_dir: PathBuf = dir.join("fb-onnx");
    let fb_sub: PathBuf = fb_dir.join("sub");
    fs::create_dir_all(&fb_sub).unwrap();
    fs::write(fb_dir.join("empty.onnx"), b"").unwrap();
    fs::write(fb_dir.join("vocos-22khz-univ.onnx"), b"vocoder").unwrap();
    fs::write(fb_dir.join("ignore.bin"), b"wrong-ext").unwrap();
    fs::write(fb_sub.join("expected.onnx"), b"").unwrap();
    fs::write(fb_sub.join("custom_a.onnx"), b"onnx-a").unwrap();
    fs::write(fb_sub.join("custom_b.onnx"), b"onnx-b").unwrap();
    let fb_found: PathBuf = resolve_voice_model_path(&dir, &fallback_spec);
    let fb_name: &str = fb_found.file_name().unwrap().to_str().unwrap();
    let is_custom: bool = fb_name == "custom_a.onnx" || fb_name == "custom_b.onnx";
    assert!(is_custom);
    let bin_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("fb-bin", "http://127.0.0.1/w.bin", "ggml-tiny.bin");
    let bin_dir: PathBuf = dir.join("fb-bin");
    fs::create_dir_all(&bin_dir).unwrap();
    fs::write(bin_dir.join("alt1.bin"), b"bin-1").unwrap();
    fs::write(bin_dir.join("alt2.bin"), b"bin-2").unwrap();
    let bin_found: PathBuf = resolve_voice_model_path(&dir, &bin_spec);
    assert_eq!(bin_found.extension().unwrap(), "bin");
    let int8_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("int8-m", "http://127.0.0.1/i.onnx", "want.onnx");
    let int8_dir: PathBuf = dir.join("int8-m");
    fs::create_dir_all(&int8_dir).unwrap();
    fs::write(int8_dir.join("model.int8.onnx"), b"int8").unwrap();
    assert_eq!(
        resolve_voice_model_path(&dir, &int8_spec),
        int8_dir.join("model.int8.onnx")
    );
    let deep_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("deep-m", "http://127.0.0.1/d.onnx", "d.onnx");
    let deep_dir: PathBuf = dir.join("deep-m").join("a").join("b").join("c");
    fs::create_dir_all(&deep_dir).unwrap();
    fs::write(deep_dir.join("model.onnx"), b"too-deep").unwrap();
    assert_eq!(
        resolve_voice_model_path(&dir, &deep_spec),
        dir.join("deep-m").join("d.onnx")
    );
    let empty_installed: PathBuf = dir
        .join(VOICE_MODEL_ID_WHISPER_TINY)
        .join(VOICE_FILE_WHISPER_TINY);
    fs::create_dir_all(empty_installed.parent().unwrap()).unwrap();
    fs::write(&empty_installed, b"").unwrap();
    let installed: Vec<String> = list_installed_voice_models(&dir);
    assert!(!installed.contains(&VOICE_MODEL_ID_WHISPER_TINY.to_string()));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_download_parallel_options_full_stream_and_chunked_paths() {
    let payload: Vec<u8> = make_deterministic_payload(2048);
    let payload_srv: Vec<u8> = payload.clone();
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) = spawn_loopback_server(
        move |_: usize, head: &str, _: &str, stream: &mut TcpStream| {
            let first: &str = head.lines().next().unwrap_or("");
            if first.contains("GET /chunked200 ") {
                let c1: &[u8] = &payload_srv[..200];
                let c2: &[u8] = &payload_srv[200..];
                write_http_chunked_response(stream, "200 OK", "", &[c1, c2]);
            } else if first.contains("GET /small200 ") {
                write_http_raw_response(stream, "200 OK", "", &payload_srv[..100]);
            } else if first.contains("GET /trunc200 ") {
                let resp_head: &str =
                    "HTTP/1.1 200 OK\r\nContent-Length: 2048\r\nConnection: close\r\n\r\n";
                let _: Result<(), io::Error> = stream.write_all(resp_head.as_bytes());
                let _: Result<(), io::Error> = stream.write_all(&payload_srv[..600]);
                let _: Result<(), io::Error> = stream.flush();
            } else if first.contains("GET /norange206 ") {
                write_http_raw_response(stream, "206 Partial Content", "", &payload_srv);
            } else if first.contains("GET /overflow206 ") {
                let cr: String = format!(
                    "Content-Range: bytes 0-{}/{}\r\n",
                    payload_srv.len() - 1,
                    payload_srv.len()
                );
                write_http_raw_response(stream, "206 Partial Content", &cr, &payload_srv);
            } else {
                write_http_raw_response(stream, "404 Not Found", "", b"nope");
            }
        },
    );
    let base: String = format!("http://{addr}");
    let dir: PathBuf = make_temp_dir("voice-dl-stream-cov");
    let mut cb: fn(u64, Option<u64>, &str) = |_: u64, _: Option<u64>, _: &str| {};
    let d_chunked: PathBuf = dir.join("chunked.bin");
    let r_chunked: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/chunked200"),
        &d_chunked,
        4096,
        2,
        &mut cb,
    );
    let d_small: PathBuf = dir.join("small.bin");
    let r_small: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/small200"),
        &d_small,
        4096,
        1,
        &mut cb,
    );
    let d_trunc: PathBuf = dir.join("trunc.bin");
    let r_trunc: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/trunc200"),
        &d_trunc,
        4096,
        1,
        &mut cb,
    );
    let d_norange: PathBuf = dir.join("norange.bin");
    let r_norange: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/norange206"),
        &d_norange,
        4096,
        1,
        &mut cb,
    );
    let d_overflow: PathBuf = dir.join("overflow.bin");
    let r_overflow: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/overflow206"),
        &d_overflow,
        1024,
        1,
        &mut cb,
    );
    let d_dir: PathBuf = dir.join("dest-dir.bin");
    fs::create_dir_all(&d_dir).unwrap();
    let r_dir: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/small200"),
        &d_dir,
        4096,
        1,
        &mut cb,
    );
    stop_loopback_server(addr, &stop, handle);
    assert_eq!(r_chunked.unwrap(), payload.len() as u64);
    assert_eq!(fs::read(&d_chunked).unwrap(), payload);
    assert_eq!(r_small.unwrap(), 100);
    assert_eq!(fs::read(&d_small).unwrap(), &payload[..100]);
    assert!(
        r_trunc
            .unwrap_err()
            .contains(HTTP_ERR_CONTENT_LENGTH_MISMATCH)
    );
    assert_eq!(r_norange.unwrap(), payload.len() as u64);
    assert_eq!(r_overflow.unwrap(), payload.len() as u64);
    assert!(r_dir.unwrap_err().contains("commit downloaded file failed"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_download_parallel_options_chunked_probe_and_resume_manifest() {
    let payload: Vec<u8> = make_deterministic_payload(8192);
    let payload_srv: Vec<u8> = payload.clone();
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) = spawn_loopback_server(
        move |_: usize, head: &str, _: &str, stream: &mut TcpStream| {
            let first: &str = head.lines().next().unwrap_or("");
            if first.contains("GET /chunked-probe ") {
                let (start, end): (usize, usize) =
                    parse_request_range_header(head, payload_srv.len()).unwrap_or((0, 1999));
                if start == 0 {
                    let slice: &[u8] = &payload_srv[..2048];
                    let cr: String =
                        format!("Content-Range: bytes 0-2047/{}\r\n", payload_srv.len());
                    write_http_chunked_response(stream, "206 Partial Content", &cr, &[slice]);
                } else {
                    let slice: &[u8] = &payload_srv[start..=end];
                    let cr: String = format!(
                        "Content-Range: bytes {start}-{end}/{}\r\n",
                        payload_srv.len()
                    );
                    write_http_raw_response(stream, "206 Partial Content", &cr, slice);
                }
            } else if first.contains("GET /range.bin ") {
                let (start, end): (usize, usize) =
                    parse_request_range_header(head, payload_srv.len())
                        .unwrap_or((0, payload_srv.len() - 1));
                let slice: &[u8] = &payload_srv[start..=end];
                let cr: String = format!(
                    "Content-Range: bytes {start}-{end}/{}\r\n",
                    payload_srv.len()
                );
                write_http_raw_response(stream, "206 Partial Content", &cr, slice);
            } else {
                write_http_raw_response(stream, "404 Not Found", "", b"missing");
            }
        },
    );
    let base: String = format!("http://{addr}");
    let dir: PathBuf = make_temp_dir("voice-dl-resume-cov");
    let mut cb: fn(u64, Option<u64>, &str) = |_: u64, _: Option<u64>, _: &str| {};
    let d_cp: PathBuf = dir.join("chunked-probe.bin");
    let r_cp: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/chunked-probe"),
        &d_cp,
        4096,
        2,
        &mut cb,
    );
    let range_url: String = format!("{base}/range.bin");
    let d_res: PathBuf = dir.join("resumed.bin");
    let p_res: PathBuf = dir.join(format!("resumed.bin.{VOICE_PART_EXT}"));
    let m_res: PathBuf = dir.join(format!("resumed.bin.{VOICE_PART_MANIFEST_EXT}"));
    let mut partial: Vec<u8> = vec![0_u8; 8192];
    partial[..4096].copy_from_slice(&payload[..4096]);
    fs::write(&p_res, &partial).unwrap();
    let manifest_ok: VoiceDownloadResumeManifest =
        VoiceDownloadResumeManifest::new(range_url.clone(), 8192, 4096, vec![0, 99]);
    fs::write(&m_res, to_string(&manifest_ok).unwrap()).unwrap();
    let r_res: Result<u64, String> =
        download_url_to_file_parallel_with_options(&range_url, &d_res, 4096, 2, &mut cb);
    let d_nom: PathBuf = dir.join("no-manifest.bin");
    fs::write(
        dir.join(format!("no-manifest.bin.{VOICE_PART_EXT}")),
        vec![0xff_u8; 8192],
    )
    .unwrap();
    let r_nom: Result<u64, String> =
        download_url_to_file_parallel_with_options(&range_url, &d_nom, 4096, 2, &mut cb);
    let d_badjson: PathBuf = dir.join("bad-json.bin");
    fs::write(
        dir.join(format!("bad-json.bin.{VOICE_PART_EXT}")),
        vec![0xff_u8; 8192],
    )
    .unwrap();
    fs::write(
        dir.join(format!("bad-json.bin.{VOICE_PART_MANIFEST_EXT}")),
        b"{not-json",
    )
    .unwrap();
    let r_badjson: Result<u64, String> =
        download_url_to_file_parallel_with_options(&range_url, &d_badjson, 4096, 2, &mut cb);
    let mismatches: [(&str, VoiceDownloadResumeManifest); 3] = [
        (
            "wrong-url.bin",
            VoiceDownloadResumeManifest::new(
                "http://127.0.0.1/other".to_string(),
                8192,
                4096,
                vec![0],
            ),
        ),
        (
            "wrong-total.bin",
            VoiceDownloadResumeManifest::new(range_url.clone(), 4096, 4096, vec![0]),
        ),
        (
            "wrong-chunk.bin",
            VoiceDownloadResumeManifest::new(range_url.clone(), 8192, 1024, vec![0]),
        ),
    ];
    let mut mismatch_results: Vec<(PathBuf, Result<u64, String>)> = Vec::new();
    for (fname, manifest) in mismatches.iter() {
        let dest: PathBuf = dir.join(fname);
        fs::write(
            dir.join(format!("{fname}.{VOICE_PART_EXT}")),
            vec![0xff_u8; 8192],
        )
        .unwrap();
        fs::write(
            dir.join(format!("{fname}.{VOICE_PART_MANIFEST_EXT}")),
            to_string(manifest).unwrap(),
        )
        .unwrap();
        let res: Result<u64, String> =
            download_url_to_file_parallel_with_options(&range_url, &dest, 4096, 2, &mut cb);
        mismatch_results.push((dest, res));
    }
    stop_loopback_server(addr, &stop, handle);
    assert_eq!(r_cp.unwrap(), 8192);
    assert_eq!(fs::read(&d_cp).unwrap(), payload);
    assert_eq!(r_res.unwrap(), 8192);
    assert_eq!(fs::read(&d_res).unwrap(), payload);
    assert!(!m_res.exists());
    assert_eq!(r_nom.unwrap(), 8192);
    assert_eq!(fs::read(&d_nom).unwrap(), payload);
    assert_eq!(r_badjson.unwrap(), 8192);
    assert_eq!(fs::read(&d_badjson).unwrap(), payload);
    for (dest, res) in mismatch_results {
        assert_eq!(res.unwrap(), 8192);
        assert_eq!(fs::read(&dest).unwrap(), payload);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_download_parallel_options_worker_failures_and_dir_errors() {
    let payload: Vec<u8> = make_deterministic_payload(16_384);
    let payload_srv: Vec<u8> = payload.clone();
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) = spawn_loopback_server(
        move |_: usize, head: &str, _: &str, stream: &mut TcpStream| {
            let first: &str = head.lines().next().unwrap_or("");
            let is_curl: bool = head.to_ascii_lowercase().contains("user-agent: curl");
            if first.contains("GET /short-chunk ") {
                let (start, _): (usize, usize) =
                    parse_request_range_header(head, payload_srv.len()).unwrap_or((0, 4095));
                if start == 0 {
                    write_http_raw_response(
                        stream,
                        "206 Partial Content",
                        "Content-Range: bytes 0-4095/16384\r\n",
                        &payload_srv[..4096],
                    );
                } else {
                    write_http_raw_response(
                        stream,
                        "206 Partial Content",
                        "Content-Range: bytes 4096-4105/16384\r\n",
                        &payload_srv[4096..4106],
                    );
                }
            } else if first.contains("GET /worker-404 ") {
                let (start, _): (usize, usize) =
                    parse_request_range_header(head, 8192).unwrap_or((0, 4095));
                if start == 0 {
                    write_http_raw_response(
                        stream,
                        "206 Partial Content",
                        "Content-Range: bytes 0-4095/8192\r\n",
                        &payload_srv[..4096],
                    );
                } else {
                    write_http_raw_response(stream, "404 Not Found", "", b"missing");
                }
            } else if first.contains("GET /trunc-probe ") {
                if is_curl {
                    write_http_raw_response(stream, "404 Not Found", "", b"nope");
                } else {
                    let resp: &str = "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-4095/8192\r\nContent-Length: 4096\r\nConnection: close\r\n\r\n";
                    let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    let _: Result<(), io::Error> = stream.write_all(&payload_srv[..128]);
                    let _: Result<(), io::Error> = stream.flush();
                }
            } else if first.contains("GET /bad-onnx-probe ") {
                if is_curl {
                    write_http_raw_response(stream, "404 Not Found", "", b"nope");
                } else {
                    let body: &[u8] = b"{\"error\":\"not onnx\"}";
                    let cr: String = format!(
                        "Content-Range: bytes 0-{}/{}\r\n",
                        body.len() - 1,
                        body.len()
                    );
                    write_http_raw_response(stream, "206 Partial Content", &cr, body);
                }
            } else if first.contains("GET /ok-single ") {
                let (start, end): (usize, usize) =
                    parse_request_range_header(head, 4096).unwrap_or((0, 4095));
                let slice: &[u8] = &payload_srv[start..=end];
                let cr: String = format!("Content-Range: bytes {start}-{end}/4096\r\n");
                write_http_raw_response(stream, "206 Partial Content", &cr, slice);
            } else {
                write_http_raw_response(stream, "404 Not Found", "", b"nope");
            }
        },
    );
    let base: String = format!("http://{addr}");
    let dir: PathBuf = make_temp_dir("voice-dl-err-cov");
    let mut cb: fn(u64, Option<u64>, &str) = |_: u64, _: Option<u64>, _: &str| {};
    let blocker: PathBuf = dir.join("file-parent");
    fs::write(&blocker, b"x").unwrap();
    let r_parent: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/ok-single"),
        &blocker.join("a.bin"),
        4096,
        1,
        &mut cb,
    );
    let d_short: PathBuf = dir.join("short.bin");
    let m_short: PathBuf = dir.join(format!("short.bin.{VOICE_PART_MANIFEST_EXT}"));
    let r_short: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/short-chunk"),
        &d_short,
        4096,
        2,
        &mut cb,
    );
    let d_w404: PathBuf = dir.join("w404.bin");
    let m_w404: PathBuf = dir.join(format!("w404.bin.{VOICE_PART_MANIFEST_EXT}"));
    let r_w404: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/worker-404"),
        &d_w404,
        4096,
        1,
        &mut cb,
    );
    let r_tp: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/trunc-probe"),
        &dir.join("tp.bin"),
        4096,
        1,
        &mut cb,
    );
    let r_onnx: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/bad-onnx-probe"),
        &dir.join("bad.onnx"),
        4096,
        1,
        &mut cb,
    );
    let d_rename: PathBuf = dir.join("rename-dir.bin");
    fs::create_dir_all(&d_rename).unwrap();
    let r_rename: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/ok-single"),
        &d_rename,
        4096,
        1,
        &mut cb,
    );
    stop_loopback_server(addr, &stop, handle);
    assert!(r_parent.unwrap_err().contains("create download dir failed"));
    assert!(
        r_short
            .unwrap_err()
            .contains(HTTP_ERR_CONTENT_LENGTH_MISMATCH)
    );
    assert!(m_short.is_file());
    assert!(r_w404.is_err());
    assert!(m_w404.is_file());
    assert!(r_tp.unwrap_err().contains(HTTP_ERR_CONTENT_LENGTH_MISMATCH));
    assert!(r_onnx.is_err());
    assert!(
        r_rename
            .unwrap_err()
            .contains("commit downloaded file failed")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_download_parallel_options_redirects_and_curl_fallback() {
    let _hook_guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) = spawn_loopback_server(
        move |_: usize, head: &str, _: &str, stream: &mut TcpStream| {
            let first: &str = head.lines().next().unwrap_or("");
            let is_curl: bool = head.to_ascii_lowercase().contains("user-agent: curl");
            if first.contains("GET /no-loc ") {
                if is_curl {
                    write_http_raw_response(stream, "404 Not Found", "", b"nope");
                } else {
                    write_http_raw_response(stream, "302 Found", "", b"");
                }
            } else if first.contains("GET /loop ") {
                if is_curl {
                    write_http_raw_response(stream, "404 Not Found", "", b"nope");
                } else {
                    write_http_raw_response(stream, "302 Found", "Location: /loop\r\n", b"");
                }
            } else if first.contains("GET /curl-ok ") {
                if is_curl {
                    write_http_raw_response(stream, "200 OK", "", b"curl-payload-ok");
                } else {
                    write_http_raw_response(stream, "404 Not Found", "", b"probe-miss");
                }
            } else if first.contains("GET /curl-empty ") {
                if is_curl {
                    write_http_raw_response(stream, "200 OK", "", b"");
                } else {
                    write_http_raw_response(stream, "404 Not Found", "", b"probe-miss");
                }
            } else if first.contains("GET /curl-html ") {
                if is_curl {
                    write_http_raw_response(
                        stream,
                        "200 OK",
                        "Content-Type: text/html\r\n",
                        b"<html><body>bad</body></html>",
                    );
                } else {
                    write_http_raw_response(stream, "404 Not Found", "", b"probe-miss");
                }
            } else {
                write_http_raw_response(stream, "404 Not Found", "", b"nope");
            }
        },
    );
    let base: String = format!("http://{addr}");
    let dir: PathBuf = make_temp_dir("voice-dl-curl-cov");
    let has_curl: bool = resolve_voice_runner_binary(&[VOICE_CMD_CURL]).is_some();
    let mut cb: fn(u64, Option<u64>, &str) = |_: u64, _: Option<u64>, _: &str| {};
    let r_noloc: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/no-loc"),
        &dir.join("noloc.bin"),
        4096,
        1,
        &mut cb,
    );
    let r_loop: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/loop"),
        &dir.join("loop.bin"),
        4096,
        1,
        &mut cb,
    );
    let d_cok: PathBuf = dir.join("curl-ok.bin");
    let r_cok: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/curl-ok"),
        &d_cok,
        4096,
        1,
        &mut cb,
    );
    let r_cempty: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/curl-empty"),
        &dir.join("curl-empty.bin"),
        4096,
        1,
        &mut cb,
    );
    let r_chtml: Result<u64, String> = download_url_to_file_parallel_with_options(
        &format!("{base}/curl-html"),
        &dir.join("curl-html.onnx"),
        4096,
        1,
        &mut cb,
    );
    stop_loopback_server(addr, &stop, handle);
    assert!(
        r_noloc
            .unwrap_err()
            .contains(HTTP_ERR_MISSING_REDIRECT_LOCATION)
    );
    assert!(r_loop.unwrap_err().contains(HTTP_ERR_TOO_MANY_REDIRECTS));
    if has_curl {
        assert_eq!(r_cok.unwrap(), 15);
        assert_eq!(fs::read(&d_cok).unwrap(), b"curl-payload-ok");
        assert!(r_cempty.unwrap_err().contains("downloaded empty file"));
        assert!(
            r_chtml
                .unwrap_err()
                .contains(HTTP_ERR_HTML_DISGUISED_BINARY)
        );
    } else {
        assert!(r_cok.is_err());
        assert!(r_cempty.is_err());
        assert!(r_chtml.is_err());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_extract_archive_chmod_and_prepare_runner_paths() {
    let dir: PathBuf = make_temp_dir("voice-extract-cov");
    let stage: PathBuf = dir.join("stage");
    let bin_dir: PathBuf = stage.join("pkg").join("bin");
    let lib_dir: PathBuf = stage.join("pkg").join("lib");
    fs::create_dir_all(&bin_dir).unwrap();
    fs::create_dir_all(&lib_dir).unwrap();
    fs::write(bin_dir.join("tool"), b"#!/bin/sh\necho hi\n").unwrap();
    fs::write(lib_dir.join("liba.dylib"), b"dylib").unwrap();
    fs::write(lib_dir.join("libb.so"), b"so").unwrap();
    fs::write(lib_dir.join("libc.so.1.2"), b"sover").unwrap();
    fs::write(lib_dir.join("readme.txt"), b"txt").unwrap();
    let blocker: PathBuf = dir.join("blocker");
    fs::write(&blocker, b"x").unwrap();
    let blocker_err: String =
        extract_archive_into_dir(&dir.join("any.tar.gz"), &blocker).unwrap_err();
    assert!(blocker_err.contains("create extraction dir failed"));
    let bad_gz: PathBuf = dir.join("bad.tar.gz");
    let bad_bz2: PathBuf = dir.join("bad.tar.bz2");
    let bad_zip: PathBuf = dir.join("bad.zip");
    fs::write(&bad_gz, b"not-gzip").unwrap();
    fs::write(&bad_bz2, b"not-bzip2").unwrap();
    fs::write(&bad_zip, b"not-zip").unwrap();
    assert!(extract_archive_into_dir(&bad_gz, &dir.join("out-gz")).is_err());
    assert!(extract_archive_into_dir(&bad_bz2, &dir.join("out-bz2-bad")).is_err());
    assert!(extract_archive_into_dir(&bad_zip, &dir.join("out-zip-bad")).is_err());
    let bz2_path: PathBuf = dir.join("pkg.tar.bz2");
    if let Ok(out) = Command::new("tar")
        .args(["-cjf"])
        .arg(&bz2_path)
        .arg("-C")
        .arg(&stage)
        .arg("pkg")
        .output()
        && out.status.success()
    {
        let out_bz2: PathBuf = dir.join("out-bz2");
        extract_archive_into_dir(&bz2_path, &out_bz2).unwrap();
        assert!(out_bz2.join("pkg").join("bin").join("tool").is_file());
        #[cfg(unix)]
        {
            let so_mode: u32 = fs::metadata(out_bz2.join("pkg").join("lib").join("libc.so.1.2"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(so_mode & 0o111, 0o111);
        }
    }
    let zip_path: PathBuf = dir.join("pkg.zip");
    if let Ok(out) = Command::new("zip")
        .current_dir(&stage)
        .args(["-rq"])
        .arg(&zip_path)
        .arg("pkg")
        .output()
        && out.status.success()
    {
        let out_zip: PathBuf = dir.join("out-zip");
        extract_archive_into_dir(&zip_path, &out_zip).unwrap();
        assert!(out_zip.join("pkg").join("bin").join("tool").is_file());
    }
    #[cfg(unix)]
    {
        chmod_extracted_binaries(&dir.join("does-not-exist"), 2);
        chmod_extracted_binaries(&stage, 0);
        let runner: PathBuf = bin_dir.join("tool");
        fs::set_permissions(&runner, Permissions::from_mode(0o644)).unwrap();
        prepare_runner_binary_for_exec(&runner);
        let mode_after: u32 = fs::metadata(&runner).unwrap().permissions().mode();
        assert_eq!(mode_after & VOICE_EXEC_UNIX_MODE, VOICE_EXEC_UNIX_MODE);
        prepare_runner_binary_for_exec(&runner);
        let solo_dir: PathBuf = dir.join("solo").join("bin");
        fs::create_dir_all(&solo_dir).unwrap();
        let solo_bin: PathBuf = solo_dir.join("solo");
        fs::write(&solo_bin, b"#!/bin/sh\n").unwrap();
        prepare_runner_binary_for_exec(&solo_bin);
        prepare_runner_binary_for_exec(&dir.join("missing-runner"));
    }
    #[cfg(target_os = "macos")]
    clear_macos_quarantine(Path::new("/usr/bin/true"), false);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_format_spawn_error_library_env_and_page_cache_warm() {
    let denied: io::Error = io::Error::new(ErrorKind::PermissionDenied, "denied");
    let denied_msg: String = format_runner_spawn_error("sherpa", &denied);
    assert!(denied_msg.contains("permissions") || denied_msg.contains("SELinux"));
    let missing: io::Error = io::Error::new(ErrorKind::NotFound, "missing");
    let missing_msg: String = format_runner_spawn_error("sherpa", &missing);
    assert!(missing_msg.contains("launch sherpa failed"));
    let mut root_cmd: Command = Command::new("true");
    apply_runner_library_env(&mut root_cmd, Path::new("/"));
    let dir: PathBuf = make_temp_dir("voice-lib-env-cov");
    let bin_dir: PathBuf = dir.join("pkg").join(VOICE_SUBDIR_BIN);
    let lib_dir: PathBuf = dir.join("pkg").join(VOICE_SUBDIR_LIB);
    fs::create_dir_all(&bin_dir).unwrap();
    let runner_bin: PathBuf = bin_dir.join("runner");
    let mut cmd_no_lib: Command = Command::new(&runner_bin);
    apply_runner_library_env(&mut cmd_no_lib, &runner_bin);
    fs::create_dir_all(&lib_dir).unwrap();
    let mut cmd_with_lib: Command = Command::new(&runner_bin);
    apply_runner_library_env(&mut cmd_with_lib, &runner_bin);
    #[cfg(target_os = "macos")]
    {
        let found: Option<String> =
            cmd_with_lib
                .get_envs()
                .find_map(|(k, v): (&OsStr, Option<&OsStr>)| {
                    if k == OsStr::new(VOICE_ENV_DYLD_LIBRARY_PATH) {
                        v.map(|val: &OsStr| val.to_string_lossy().into_owned())
                    } else {
                        None
                    }
                });
        let val: String = found.unwrap();
        assert!(val.contains(lib_dir.to_string_lossy().as_ref()));
        assert!(val.contains(bin_dir.to_string_lossy().as_ref()));
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let found: Option<String> =
            cmd_with_lib
                .get_envs()
                .find_map(|(k, v): (&OsStr, Option<&OsStr>)| {
                    if k == OsStr::new(VOICE_ENV_LD_LIBRARY_PATH) {
                        v.map(|val: &OsStr| val.to_string_lossy().into_owned())
                    } else {
                        None
                    }
                });
        let val: String = found.unwrap();
        assert!(val.contains(lib_dir.to_string_lossy().as_ref()));
        assert!(val.contains(bin_dir.to_string_lossy().as_ref()));
    }
    warm_file_os_page_cache(&dir.join("missing.bin"), 4096);
    warm_file_os_page_cache(&dir, 4096);
    let small: PathBuf = dir.join("small.bin");
    fs::write(&small, b"hello").unwrap();
    warm_file_os_page_cache(&small, 0);
    warm_file_os_page_cache(&small, 4096);
    let large: PathBuf = dir.join("large.bin");
    fs::write(&large, vec![7_u8; VOICE_PREWARM_CHUNK_BYTES + 16_384]).unwrap();
    warm_file_os_page_cache(&large, VOICE_PREWARM_CHUNK_BYTES + 4096);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_mirror_runner_binary_flat_nested_cached_and_error_paths() {
    assert!(is_voice_shared_library_name("libx.so"));
    assert!(is_voice_shared_library_name("libx.so.1"));
    assert!(is_voice_shared_library_name("libx.dylib"));
    assert!(is_voice_shared_library_name("x.dll"));
    assert!(!is_voice_shared_library_name("readme.md"));
    let dir: PathBuf = make_temp_dir("voice-mirror-cov");
    let exec_root: PathBuf = dir.join("exec");
    let missing: PathBuf = dir.join("nope");
    assert_eq!(
        mirror_runner_binary_for_exec_in_dir(&missing, &exec_root),
        missing
    );
    #[cfg(unix)]
    {
        let sys_sh: &Path = Path::new("/bin/sh");
        assert_eq!(
            mirror_runner_binary_for_exec_in_dir(sys_sh, &exec_root),
            sys_sh
        );
    }
    let pkg_bin: PathBuf = dir.join("pkg").join(VOICE_SUBDIR_BIN);
    let pkg_lib: PathBuf = dir.join("pkg").join(VOICE_SUBDIR_LIB).join("nested");
    fs::create_dir_all(pkg_bin.join("sub")).unwrap();
    fs::create_dir_all(&pkg_lib).unwrap();
    let runner: PathBuf = pkg_bin.join("runner");
    fs::write(&runner, b"#!/bin/sh\necho 1\n").unwrap();
    fs::write(pkg_bin.join("libside.dylib"), b"side").unwrap();
    fs::write(pkg_bin.join("note.txt"), b"note").unwrap();
    fs::write(pkg_lib.join("libnested.so.2"), b"nested").unwrap();
    assert_eq!(
        mirror_runner_binary_for_exec_in_dir(&runner, Path::new("")),
        runner
    );
    let first: PathBuf = mirror_runner_binary_for_exec_in_dir(&runner, &exec_root);
    assert!(first.starts_with(&exec_root));
    assert!(
        exec_root
            .join("pkg")
            .join("bin")
            .join("libside.dylib")
            .is_file()
    );
    assert!(
        exec_root
            .join("pkg")
            .join("lib")
            .join("nested")
            .join("libnested.so.2")
            .is_file()
    );
    let cached: PathBuf = mirror_runner_binary_for_exec_in_dir(&runner, &exec_root);
    assert_eq!(cached, first);
    fs::write(&runner, b"#!/bin/sh\necho updated-length\n").unwrap();
    let updated: PathBuf = mirror_runner_binary_for_exec_in_dir(&runner, &exec_root);
    assert_eq!(
        fs::read(&updated).unwrap(),
        b"#!/bin/sh\necho updated-length\n"
    );
    let flat_dir: PathBuf = dir.join("flat-tools");
    fs::create_dir_all(flat_dir.join("sub")).unwrap();
    let flat_runner: PathBuf = flat_dir.join("piper");
    fs::write(&flat_runner, b"#!/bin/sh\n").unwrap();
    fs::write(flat_dir.join("libort.so"), b"ort").unwrap();
    fs::write(flat_dir.join("skip.txt"), b"skip").unwrap();
    let flat_out: PathBuf = mirror_runner_binary_for_exec_in_dir(&flat_runner, &exec_root);
    assert_eq!(flat_out, exec_root.join("flat-tools").join("piper"));
    assert!(exec_root.join("flat-tools").join("libort.so").is_file());
    let blocked_exec: PathBuf = dir.join("blocked-exec");
    fs::create_dir_all(&blocked_exec).unwrap();
    fs::write(blocked_exec.join("flat-tools"), b"blocker").unwrap();
    assert_eq!(
        mirror_runner_binary_for_exec_in_dir(&flat_runner, &blocked_exec),
        flat_runner
    );
    fs::create_dir_all(blocked_exec.join("pkg")).unwrap();
    fs::write(blocked_exec.join("pkg").join("bin"), b"blocker").unwrap();
    assert_eq!(
        mirror_runner_binary_for_exec_in_dir(&runner, &blocked_exec),
        runner
    );
    let copy_err_exec: PathBuf = dir.join("copy-err-exec");
    fs::create_dir_all(copy_err_exec.join("pkg").join("bin").join("runner")).unwrap();
    assert_eq!(
        mirror_runner_binary_for_exec_in_dir(&runner, &copy_err_exec),
        runner
    );
    let _: PathBuf = mirror_runner_binary_for_exec(&runner);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_find_model_assets_dict_dir_and_runner_search_edges() {
    let dir: PathBuf = make_temp_dir("voice-assets-cov");
    let base: PathBuf = dir.join("target").join("inner");
    let outer: PathBuf = dir.join("target");
    fs::create_dir_all(&base).unwrap();
    assert!(find_model_asset_file(&base, &outer, "tokens.txt").is_none());
    fs::write(outer.join("tokens.txt"), b"outer").unwrap();
    assert_eq!(
        find_model_asset_file(&base, &outer, "tokens.txt"),
        Some(outer.join("tokens.txt"))
    );
    fs::write(base.join("tokens.txt"), b"base").unwrap();
    assert_eq!(
        find_model_asset_file(&base, &outer, "tokens.txt"),
        Some(base.join("tokens.txt"))
    );
    assert!(find_model_asset_dir(&base, &outer, "espeak-ng-data").is_none());
    fs::create_dir_all(outer.join("espeak-ng-data")).unwrap();
    assert_eq!(
        find_model_asset_dir(&base, &outer, "espeak-ng-data"),
        Some(outer.join("espeak-ng-data"))
    );
    fs::create_dir_all(base.join("espeak-ng-data")).unwrap();
    assert_eq!(
        find_model_asset_dir(&base, &outer, "espeak-ng-data"),
        Some(base.join("espeak-ng-data"))
    );
    assert!(find_model_dict_dir(&base, &outer, &dir.join("missing")).is_none());
    let models_root: PathBuf = dir.join("models");
    fs::create_dir_all(models_root.join("empty-sib").join(VOICE_ASSET_DICT_DIR)).unwrap();
    fs::write(models_root.join("stray.txt"), b"x").unwrap();
    assert!(find_model_dict_dir(&base, &outer, &models_root).is_none());
    let nested_dict: PathBuf = models_root
        .join("sib")
        .join("extracted")
        .join(VOICE_ASSET_DICT_DIR);
    fs::create_dir_all(&nested_dict).unwrap();
    fs::write(nested_dict.join(VOICE_CPPJIEBA_DICT_FILES[0]), b"dict").unwrap();
    assert_eq!(
        find_model_dict_dir(&base, &outer, &models_root),
        Some(nested_dict)
    );
    let direct_dict: PathBuf = models_root.join("direct-sib").join(VOICE_ASSET_DICT_DIR);
    fs::create_dir_all(&direct_dict).unwrap();
    fs::write(direct_dict.join(VOICE_CPPJIEBA_DICT_FILES[0]), b"dict").unwrap();
    assert!(find_model_dict_dir(&base, &outer, &models_root).is_some());
    let local_dict: PathBuf = base.join(VOICE_ASSET_DICT_DIR);
    fs::create_dir_all(&local_dict).unwrap();
    assert_eq!(
        find_model_dict_dir(&base, &outer, &models_root),
        Some(local_dict)
    );
    assert!(
        resolve_voice_runner_binary_in_dir(&dir.join("no-bin"), &["__euv_missing_bin_xyz__"])
            .is_none()
    );
    let deep_bin: PathBuf = dir.join("bins").join("a").join("b").join("c").join("d");
    fs::create_dir_all(&deep_bin).unwrap();
    fs::write(deep_bin.join("__euv_missing_bin_xyz__"), b"x").unwrap();
    assert!(
        resolve_voice_runner_binary_in_dir(&dir.join("bins"), &["__euv_missing_bin_xyz__"])
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_download_model_and_ensure_runner_short_circuits() {
    let dir: PathBuf = make_temp_dir("voice-dl-model-cov");
    let stage: PathBuf = dir.join("stage");
    fs::create_dir_all(&stage).unwrap();
    fs::write(stage.join("model.onnx"), b"onnx-archive-bytes").unwrap();
    let good_tgz: PathBuf = dir.join("good.tgz");
    let ok_tar: Output = Command::new("tar")
        .args(["-czf"])
        .arg(&good_tgz)
        .arg("-C")
        .arg(&stage)
        .arg("model.onnx")
        .output()
        .unwrap();
    assert!(ok_tar.status.success());
    let empty_stage: PathBuf = dir.join("empty-stage");
    fs::create_dir_all(&empty_stage).unwrap();
    fs::write(empty_stage.join("readme.txt"), b"no weight").unwrap();
    let empty_tgz: PathBuf = dir.join("empty.tgz");
    let empty_tar: Output = Command::new("tar")
        .args(["-czf"])
        .arg(&empty_tgz)
        .arg("-C")
        .arg(&empty_stage)
        .arg("readme.txt")
        .output()
        .unwrap();
    assert!(empty_tar.status.success());
    let good_bytes: Vec<u8> = fs::read(&good_tgz).unwrap();
    let empty_bytes: Vec<u8> = fs::read(&empty_tgz).unwrap();
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) = spawn_loopback_server(
        move |_: usize, head: &str, _: &str, stream: &mut TcpStream| {
            let first: &str = head.lines().next().unwrap_or("");
            if first.contains("GET /good.tgz ") {
                write_http_raw_response(stream, "200 OK", "", &good_bytes);
            } else if first.contains("GET /empty.tgz ") {
                write_http_raw_response(stream, "200 OK", "", &empty_bytes);
            } else if first.contains("GET /direct.onnx ") {
                write_http_raw_response(stream, "200 OK", "", b"direct-onnx-weight");
            } else {
                write_http_raw_response(stream, "404 Not Found", "", b"nope");
            }
        },
    );
    let base: String = format!("http://{addr}");
    let models_dir: PathBuf = dir.join("models");
    let mut stages: Vec<String> = Vec::new();
    let no_url: BuiltInVoiceModelSpec = make_custom_model_spec("x", "", "a.onnx");
    let no_file: BuiltInVoiceModelSpec = make_custom_model_spec("x", "http://127.0.0.1/a", "");
    assert_eq!(
        download_voice_model_with_progress(
            &no_url,
            &models_dir,
            &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
        )
        .unwrap_err(),
        ERR_VOICE_NO_DOWNLOAD_URL
    );
    assert_eq!(
        download_voice_model_with_progress(
            &no_file,
            &models_dir,
            &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
        )
        .unwrap_err(),
        ERR_VOICE_NO_DOWNLOAD_URL
    );
    let blocker: PathBuf = dir.join("models-blocker");
    fs::write(&blocker, b"x").unwrap();
    let ok_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("m-arc", &format!("{base}/good.tgz"), "model.onnx");
    assert!(
        download_voice_model_with_progress(
            &ok_spec,
            &blocker,
            &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
        )
        .unwrap_err()
        .contains("create voice model dir failed")
    );
    let r_arc: Result<PathBuf, String> = download_voice_model_with_progress(
        &ok_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    let r_arc_reuse: Result<PathBuf, String> = download_voice_model_with_progress(
        &ok_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    let empty_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("m-empty", &format!("{base}/empty.tgz"), "model.onnx");
    let r_empty: Result<PathBuf, String> = download_voice_model_with_progress(
        &empty_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    let direct_spec: BuiltInVoiceModelSpec =
        make_custom_model_spec("m-direct", &format!("{base}/direct.onnx"), "m.onnx");
    let r_direct: Result<PathBuf, String> = download_voice_model_with_progress(
        &direct_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    let r_direct_reuse: Result<PathBuf, String> = download_voice_model(&direct_spec, &models_dir);
    let matcha_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_MATCHA_ZH_EN);
    fs::create_dir_all(&matcha_dir).unwrap();
    fs::write(matcha_dir.join("matcha.onnx"), b"matcha").unwrap();
    fs::write(matcha_dir.join(VOICE_FILE_MATCHA_VOCODER), b"vocos").unwrap();
    let matcha_spec: BuiltInVoiceModelSpec = make_custom_model_spec(
        VOICE_MODEL_ID_MATCHA_ZH_EN,
        "http://127.0.0.1/m.zip?v=1",
        "matcha.onnx",
    );
    let r_matcha: Result<PathBuf, String> = download_voice_model_with_progress(
        &matcha_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    let breeze_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_BREEZE2_TW);
    fs::create_dir_all(&breeze_dir).unwrap();
    fs::write(breeze_dir.join(VOICE_FILE_BREEZE2_MODEL), b"breeze").unwrap();
    fs::write(breeze_dir.join(VOICE_ASSET_LEXICON_TXT), b"lex").unwrap();
    fs::write(breeze_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"tok").unwrap();
    fs::write(breeze_dir.join(VOICE_ASSET_DICT_DIR), b"blocker").unwrap();
    let breeze_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_BREEZE2_TW).unwrap();
    let r_breeze_err: Result<PathBuf, String> = download_voice_model_with_progress(
        &breeze_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    fs::remove_file(breeze_dir.join(VOICE_ASSET_DICT_DIR)).unwrap();
    let dict_dir: PathBuf = breeze_dir.join(VOICE_ASSET_DICT_DIR);
    fs::create_dir_all(&dict_dir).unwrap();
    for fname in VOICE_CPPJIEBA_DICT_FILES.iter() {
        fs::write(dict_dir.join(fname), b"d").unwrap();
    }
    let r_breeze_ok: Result<PathBuf, String> = download_voice_model_with_progress(
        &breeze_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, label: &str| push_stage_label(&mut stages, label),
    );
    stop_loopback_server(addr, &stop, handle);
    assert!(r_arc.unwrap().is_file());
    assert!(r_arc_reuse.unwrap().is_file());
    assert!(
        r_empty
            .unwrap_err()
            .contains("no model weight file was found")
    );
    assert!(r_direct.unwrap().is_file());
    assert!(r_direct_reuse.unwrap().is_file());
    assert!(r_matcha.unwrap().is_file());
    assert!(
        r_breeze_err
            .unwrap_err()
            .contains("create voice dict dir failed")
    );
    assert!(r_breeze_ok.unwrap().is_file());
    assert!(
        stages
            .iter()
            .any(|s: &String| s.as_str() == VOICE_STAGE_EXTRACTING)
    );
    assert!(
        stages
            .iter()
            .any(|s: &String| s.as_str() == VOICE_STAGE_REUSED_LOCAL)
    );
    let runner_dir: PathBuf = dir.join("runner-bin");
    fs::create_dir_all(&runner_dir).unwrap();
    fs::write(runner_dir.join(VOICE_CMD_SHERPA_TTS), b"#!/bin/sh\n").unwrap();
    let mut noop: fn(u64, Option<u64>, &str) = |_: u64, _: Option<u64>, _: &str| {};
    assert!(ensure_voice_runner_installed_with_progress(&runner_dir, &mut noop).is_ok());
    let bin_blocker: PathBuf = dir.join("bin-blocker");
    fs::write(&bin_blocker, b"x").unwrap();
    let _: Result<PathBuf, String> =
        ensure_voice_runner_installed_with_progress(&bin_blocker, &mut noop);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_audio_route_meter_phrase_cache_and_ordered_queue_edges() {
    assert_eq!(AudioOutputRoute::from_u8(0), AudioOutputRoute::Speaker);
    assert_eq!(AudioOutputRoute::from_u8(1), AudioOutputRoute::Earpiece);
    assert_eq!(AudioOutputRoute::from_u8(2), AudioOutputRoute::Headphones);
    assert_eq!(AudioOutputRoute::from_u8(3), AudioOutputRoute::Bluetooth);
    assert_eq!(AudioOutputRoute::from_u8(99), AudioOutputRoute::Speaker);
    assert_eq!(
        AudioOutputRoute::from_wire_str("bluetooth"),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("headphones"),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("earpiece"),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("speaker"),
        AudioOutputRoute::Speaker
    );
    assert_eq!(AudioOutputRoute::Speaker.to_u8(), 0);
    assert_eq!(AudioOutputRoute::Earpiece.to_u8(), 1);
    assert_eq!(AudioOutputRoute::Headphones.to_u8(), 2);
    assert_eq!(AudioOutputRoute::Bluetooth.to_u8(), 3);
    assert!(AudioOutputRoute::Speaker.is_speaker());
    assert!(AudioOutputRoute::Bluetooth.is_external_headset());
    let meter: VoiceAudioMeterAtomic = VoiceAudioMeterAtomic::new();
    let mic_sample: VoiceAudioMeterSample = VoiceAudioMeterSample::new(
        0.5,
        [0.2; VOICE_AUDIO_METER_BANDS],
        VoiceAudioMeterSource::Mic,
    );
    meter.publish(mic_sample);
    meter.reset_if_source(VoiceAudioMeterSource::Tts);
    assert_eq!(meter.snapshot().get_source(), VoiceAudioMeterSource::Mic);
    meter.reset_if_source(VoiceAudioMeterSource::Silent);
    assert_eq!(meter.snapshot().get_source(), VoiceAudioMeterSource::Mic);
    meter.reset_if_source(VoiceAudioMeterSource::Mic);
    assert_eq!(meter.snapshot().get_source(), VoiceAudioMeterSource::Silent);
    let tts_sample: VoiceAudioMeterSample = VoiceAudioMeterSample::new(
        0.4,
        [0.1; VOICE_AUDIO_METER_BANDS],
        VoiceAudioMeterSource::Tts,
    );
    meter.publish(tts_sample);
    meter.reset_if_source(VoiceAudioMeterSource::Tts);
    assert_eq!(meter.snapshot().get_source(), VoiceAudioMeterSource::Silent);
    let tiny_cache: VoicePhraseAudioCache = VoicePhraseAudioCache::new(0);
    assert_eq!(tiny_cache.stats(), (0, 0, 0));
    let cache: VoicePhraseAudioCache = VoicePhraseAudioCache::new(2);
    let a1: CachedPcmAudio = CachedPcmAudio::new(16_000, Arc::new(vec![1_u8, 2_u8]));
    let a2: CachedPcmAudio = CachedPcmAudio::new(24_000, Arc::new(vec![3_u8, 4_u8]));
    let long_phrase: &str = "abcdefghijklmnopqrstuvwxyz12345";
    assert!(cache.get("m", 1.0, "").is_none());
    assert!(cache.get("m", 1.0, long_phrase).is_none());
    assert!(!cache.insert("m", 1.0, "", a1.clone()));
    assert!(!cache.insert("m", 1.0, long_phrase, a1.clone()));
    assert!(cache.insert("m", 1.0, "first", a1.clone()));
    assert!(cache.insert("m", 1.0, "second", a1.clone()));
    assert!(cache.insert("m", 1.0, "first", a2.clone()));
    assert!(cache.insert("m", 1.0, "third", a1.clone()));
    assert!(cache.get("m", 1.0, "second").is_none());
    assert_eq!(
        cache.get("m", 1.0, "first").unwrap().get_sample_rate_hz(),
        24_000
    );
    assert!(cache.insert("m", f32::NAN, "nan-rate", a1.clone()));
    {
        let mut guard: RwLockWriteGuard<'_, VoicePhraseCacheInner> =
            safe_rwlock_write(&cache.inner);
        guard.lru_order.clear();
    }
    assert!(cache.get("m", 1.0, "first").is_some());
    {
        let mut guard: RwLockWriteGuard<'_, VoicePhraseCacheInner> =
            safe_rwlock_write(&cache.inner);
        guard.lru_order.clear();
    }
    assert!(cache.insert("m", 1.0, "first", a1.clone()));
    {
        let mut guard: RwLockWriteGuard<'_, VoicePhraseCacheInner> =
            safe_rwlock_write(&cache.inner);
        guard.lru_order.clear();
    }
    assert!(cache.insert("m", 1.0, "fourth", a1.clone()));
    let hits_before_clear: u64 = cache.hits();
    cache.clear();
    assert_eq!(cache.stats().2, 0);
    assert_eq!(cache.hits(), hits_before_clear);
    let mut queue: OrderedPcmPlaybackQueue = OrderedPcmPlaybackQueue::new(3);
    let stale: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(0, 2, 16_000, Arc::new(Vec::new()), 0, true, true);
    assert!(!queue.push_synthesized(stale));
    let c0: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(0, 3, 16_000, Arc::new(vec![1_u8]), 0, true, true);
    assert!(queue.push_synthesized(c0.clone()));
    assert!(queue.pop_next_ready().is_some());
    assert!(!queue.push_synthesized(c0));
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn voice_engine_refresh_states_default_local_piper_and_readiness() {
    let local: VoiceEngineHandle = VoiceEngineHandle::default_local();
    assert!(local.models_dir().ends_with(VOICE_MODELS_SUBDIR_NAME));
    let dir: PathBuf = make_temp_dir("voice-eng-state-cov");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let daemon: PersistentPiperDaemon = engine.piper_daemon();
    daemon.kill_and_reset();
    let mut api_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = api_cfg.set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    engine.update_config(api_cfg);
    assert_eq!(
        engine.active_pipeline_mode_label(),
        VOICE_PIPELINE_LABEL_API
    );
    assert!(engine.synthesize_pcm_cached("").is_err());
    assert!(engine.synthesize_pcm_cached("<think>only</think>").is_err());
    let mut kokoro_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        kokoro_cfg.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string());
    engine.update_config(kokoro_cfg);
    assert!(!engine.is_active_tts_ready());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.installed_models_loaded = true;
        guard.cached_installed_models = vec![VOICE_MODEL_ID_KOKORO_V1.to_string()];
        guard.runners_loaded = true;
        guard.cached_runners = vec![VOICE_CMD_SHERPA_TTS.to_string()];
    }
    assert!(engine.is_active_tts_ready());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.runners_loaded = false;
    }
    let _: bool = engine.is_active_tts_ready();
    let tmp_wav: PathBuf = dir.join("playback-tmp.wav");
    fs::write(&tmp_wav, b"wav").unwrap();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.playback_child = Some(spawn_shell_child("read x", true));
        guard.playback_temp_file = Some(tmp_wav.clone());
    }
    assert!(engine.is_speaking());
    engine.stop_speaking();
    assert!(!tmp_wav.exists());
    let tmp_wav2: PathBuf = dir.join("playback-tmp2.wav");
    fs::write(&tmp_wav2, b"wav2").unwrap();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.playback_child = Some(spawn_shell_child("true", false));
        guard.playback_temp_file = Some(tmp_wav2.clone());
    }
    assert!(poll_until(1500, || {
        let _: bool = engine.is_speaking();
        safe_rwlock_read(&engine.inner).playback_child.is_none()
    }));
    assert!(!tmp_wav2.exists());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.playback_child = Some(spawn_shell_child("true", false));
        guard.playback_temp_file = None;
    }
    assert!(poll_until(1500, || {
        let _: Option<bool> = engine.try_is_speaking();
        safe_rwlock_read(&engine.inner).playback_child.is_none()
    }));
    {
        let sink: PersistentRawPcmPlayer = engine.pcm_player();
        let mut sguard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> =
            safe_rwlock_write(&sink.inner);
        sguard.playing_until = Some(Instant::now() + Duration::from_secs(5));
    }
    assert!(engine.is_speaking());
    {
        let sink: PersistentRawPcmPlayer = engine.pcm_player();
        let mut sguard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> =
            safe_rwlock_write(&sink.inner);
        sguard.playing_until = None;
    }
    {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = safe_rwlock_read(&engine.inner);
        guard.speaking_async_active.store(true, Ordering::Release);
    }
    assert!(engine.is_speaking());
    {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = safe_rwlock_read(&engine.inner);
        guard.speaking_async_active.store(false, Ordering::Release);
    }
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("read x", true));
        guard.record_started_at = Some(Instant::now());
    }
    assert_eq!(engine.try_is_recording(), Some(true));
    engine.cancel_mic_recording();
    assert!(!engine.is_recording());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("true", false));
        guard.record_started_at = Some(Instant::now());
    }
    assert!(poll_until(1500, || !engine.is_recording()));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn voice_engine_warmup_prewarm_and_download_dedup_wait() {
    let dir: PathBuf = make_temp_dir("voice-prewarm-cov");
    let stt_file: PathBuf = dir
        .join(VOICE_MODEL_ID_WHISPER_TINY)
        .join(VOICE_FILE_WHISPER_TINY);
    let tts_file: PathBuf = dir
        .join(VOICE_MODEL_ID_BREEZE2_TW)
        .join(VOICE_FILE_BREEZE2_MODEL);
    fs::create_dir_all(stt_file.parent().unwrap()).unwrap();
    fs::create_dir_all(tts_file.parent().unwrap()).unwrap();
    fs::write(&stt_file, b"tiny-whisper-bytes").unwrap();
    fs::write(&tts_file, b"tiny-breeze-bytes").unwrap();
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_WHISPER_TINY.to_string())
        .set_active_tts_model_id(VOICE_MODEL_ID_BREEZE2_TW.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    install_null_pcm_sink(&engine, VOICE_DEFAULT_RAW_PCM_RATE);
    engine.warmup_tts_engine();
    engine.prewarm_for_voice_call();
    assert!(poll_until(3000, || {
        safe_rwlock_read(&engine.inner).runners_loaded
    }));
    sleep(Duration::from_millis(60));
    engine.pcm_player().kill_and_reset();
    let mut unknown_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = unknown_cfg
        .set_active_stt_model_id("nonexistent-stt".to_string())
        .set_active_tts_model_id("nonexistent-tts".to_string());
    let engine2: VoiceEngineHandle = VoiceEngineHandle::new(unknown_cfg, dir.clone());
    install_null_pcm_sink(&engine2, VOICE_DEFAULT_RAW_PCM_RATE);
    engine2.prewarm_for_voice_call();
    assert!(poll_until(3000, || {
        safe_rwlock_read(&engine2.inner).runners_loaded
    }));
    sleep(Duration::from_millis(60));
    engine2.pcm_player().kill_and_reset();
    assert_eq!(
        engine.download_model("no-such-model").unwrap_err(),
        ERR_VOICE_MODEL_NOT_FOUND
    );
    assert_eq!(
        engine.download_model(VOICE_MODEL_ID_API_TTS).unwrap_err(),
        ERR_VOICE_NO_DOWNLOAD_URL
    );
    assert!(
        engine
            .download_model(VOICE_MODEL_ID_WHISPER_TINY)
            .unwrap()
            .is_file()
    );
    let mut wait_labels: Vec<String> = Vec::new();
    assert_eq!(
        engine
            .download_model_with_progress(
                "no-such-model",
                false,
                &mut |_: u64, _: Option<u64>, label: &str| {
                    push_stage_label(&mut wait_labels, label);
                },
            )
            .unwrap_err(),
        ERR_VOICE_MODEL_NOT_FOUND
    );
    assert_eq!(
        engine
            .download_model_with_progress(
                VOICE_MODEL_ID_API_TTS,
                false,
                &mut |_: u64, _: Option<u64>, label: &str| {
                    push_stage_label(&mut wait_labels, label);
                },
            )
            .unwrap_err(),
        ERR_VOICE_NO_DOWNLOAD_URL
    );
    assert!(
        engine
            .download_model_with_progress(
                VOICE_MODEL_ID_WHISPER_TINY,
                true,
                &mut |_: u64, _: Option<u64>, label: &str| {
                    push_stage_label(&mut wait_labels, label);
                },
            )
            .unwrap()
            .is_file()
    );
    {
        let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
            safe_rwlock_write(&engine.active_downloads);
        let _: bool = set.insert(VOICE_MODEL_ID_WHISPER_TINY.to_string());
    }
    let eng_rel1: VoiceEngineHandle = engine.clone();
    let rel1: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(80));
        let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
            safe_rwlock_write(&eng_rel1.active_downloads);
        let _: bool = set.remove(VOICE_MODEL_ID_WHISPER_TINY);
    });
    let reacquired_res: PathBuf = engine
        .download_model_with_progress(
            VOICE_MODEL_ID_WHISPER_TINY,
            false,
            &mut |_: u64, _: Option<u64>, label: &str| {
                push_stage_label(&mut wait_labels, label);
            },
        )
        .unwrap();
    let _: bool = rel1.join().is_ok();
    assert!(reacquired_res.is_file());
    let flat_whisper: PathBuf = dir.join(VOICE_FILE_WHISPER_TINY);
    fs::write(&flat_whisper, b"flat-whisper").unwrap();
    {
        let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
            safe_rwlock_write(&engine.active_downloads);
        let _: bool = set.insert(VOICE_MODEL_ID_WHISPER_TINY.to_string());
    }
    let eng_rel2: VoiceEngineHandle = engine.clone();
    let rel2: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(80));
        let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
            safe_rwlock_write(&eng_rel2.active_downloads);
        let _: bool = set.remove(VOICE_MODEL_ID_WHISPER_TINY);
    });
    let flat_res: PathBuf = engine
        .download_model_with_progress(
            VOICE_MODEL_ID_WHISPER_TINY,
            false,
            &mut |_: u64, _: Option<u64>, label: &str| {
                push_stage_label(&mut wait_labels, label);
            },
        )
        .unwrap();
    let _: bool = rel2.join().is_ok();
    assert_eq!(flat_res, flat_whisper);
    assert!(
        wait_labels
            .iter()
            .any(|s: &String| s.contains("Waiting for active download"))
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_engine_speak_with_fallback_cancellation_and_errors() {
    let _hook_guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    let dir: PathBuf = make_temp_dir("voice-speak-fb-cov");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg.set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    assert_eq!(
        engine
            .speak_text_with_fallback("   ", None, None)
            .unwrap_err(),
        ERR_VOICE_EMPTY_TEXT
    );
    assert_eq!(
        engine
            .speak_text_with_fallback("hi", None, None)
            .unwrap_err(),
        ERR_VOICE_API_KEY_MISSING
    );
    assert!(engine.status().last_error_ref().is_some());
    let wav_bytes: Vec<u8> = encode_pcm_i16_to_wav_bytes(16_000, &[0_i16; 16]);
    let (req_tx, req_rx): (Sender<()>, Receiver<()>) = channel();
    let (go_tx, go_rx): (Sender<()>, Receiver<()>) = channel();
    let go_rx_lock: Arc<Mutex<Receiver<()>>> = Arc::new(Mutex::new(go_rx));
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) = spawn_loopback_server(
        move |req_idx: usize, _: &str, _: &str, stream: &mut TcpStream| {
            let _: bool = req_tx.send(()).is_ok();
            if let Ok(guard) = go_rx_lock.lock() {
                let _: bool = guard.recv_timeout(Duration::from_secs(2)).is_ok();
            }
            if req_idx == 0 {
                write_http_raw_response(
                    stream,
                    "200 OK",
                    "Content-Type: audio/wav\r\n",
                    &wav_bytes,
                );
            } else {
                write_http_raw_response(stream, "401 Unauthorized", "", b"bad-key");
            }
        },
    );
    let base: String = format!("http://{addr}/v1");
    let eng_ok: VoiceEngineHandle = engine.clone();
    let base_ok: String = base.clone();
    let t_ok: JoinHandle<Result<VoiceSynthesisResult, String>> =
        spawn(move || eng_ok.speak_text_with_fallback("hello", Some(&base_ok), Some("sk-test")));
    assert!(req_rx.recv_timeout(Duration::from_secs(2)).is_ok());
    let _: u64 = engine.advance_playback_generation();
    assert!(go_tx.send(()).is_ok());
    let ok_res: VoiceSynthesisResult = t_ok.join().unwrap().unwrap();
    assert!(!ok_res.get_playing());
    engine.set_fallback_llm_credentials(&base, "sk-stored");
    let eng_err: VoiceEngineHandle = engine.clone();
    let t_err: JoinHandle<Result<VoiceSynthesisResult, String>> =
        spawn(move || eng_err.speak_text_with_fallback("hello err", Some("  "), Some("")));
    assert!(req_rx.recv_timeout(Duration::from_secs(2)).is_ok());
    let _: u64 = engine.advance_playback_generation();
    assert!(go_tx.send(()).is_ok());
    assert!(t_err.join().unwrap().is_err());
    assert!(engine.status().last_error_ref().is_none());
    stop_loopback_server(addr, &stop, handle);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn voice_engine_mic_recording_lifecycle_and_stop_branches() {
    let _hook_guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    let dir: PathBuf = make_temp_dir("voice-mic-cov");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg.set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    assert_eq!(
        engine.stop_mic_recording_and_transcribe().unwrap_err(),
        ERR_VOICE_NOT_RECORDING
    );
    let rec_tmp: PathBuf = dir.join("cancel.wav");
    fs::write(&rec_tmp, b"wav").unwrap();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("read x", true));
        guard.record_audio_path = Some(rec_tmp.clone());
        guard.record_started_at = Some(Instant::now());
    }
    assert_eq!(
        engine.start_mic_recording().unwrap_err(),
        ERR_VOICE_ALREADY_RECORDING
    );
    engine.cancel_mic_recording();
    assert!(!rec_tmp.exists());
    engine.cancel_mic_recording();
    let mut exited_child: Child = spawn_shell_child("true", false);
    let _: ExitStatus = exited_child.wait().unwrap();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(exited_child);
        guard.record_audio_path = None;
    }
    assert_eq!(
        engine.stop_mic_recording_and_transcribe().unwrap_err(),
        ERR_VOICE_AUDIO_MISSING
    );
    let sentinel: PathBuf = dir.join("sherpa.ready");
    let sherpa_script: &str = "printf '%s\\n' '{\"text\":\"hello sherpa\"}'; : > \"$1\"; trap 'exit 0' INT; i=0; while [ $i -lt 40 ]; do sleep 0.05; i=$((i+1)); done";
    let sherpa_child: Child = Command::new("sh")
        .arg("-c")
        .arg(sherpa_script)
        .arg("_")
        .arg(&sentinel)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    assert!(poll_until(2000, || sentinel.is_file()));
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(sherpa_child);
        guard.record_audio_path = Some(dir.join("unused.wav"));
        guard.record_kind = VOICE_RECORDER_KIND_SHERPA_MIC;
        guard.record_started_at = Some(Instant::now());
    }
    let sherpa_res: VoiceTranscriptionResult = engine.stop_mic_recording_and_transcribe().unwrap();
    assert_eq!(sherpa_res.get_text().as_str(), "hello sherpa");
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("read line", true));
        guard.record_audio_path = Some(dir.join("missing.wav"));
        guard.record_kind = VOICE_RECORDER_KIND_FFMPEG;
        guard.record_started_at = Some(Instant::now());
    }
    assert!(
        engine
            .stop_mic_recording_and_transcribe()
            .unwrap_err()
            .contains("microphone recorder produced no audio")
    );
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) =
        spawn_loopback_server(move |_: usize, _: &str, _: &str, stream: &mut TcpStream| {
            write_http_raw_response(
                stream,
                "200 OK",
                "Content-Type: application/json\r\n",
                b"{\"text\":\"api ok\"}",
            );
        });
    let base: String = format!("http://{addr}/v1");
    let wav_ok: PathBuf = dir.join("rec-ok.wav");
    fs::write(&wav_ok, encode_pcm_i16_to_wav_bytes(16_000, &[0_i16; 16])).unwrap();
    engine.set_fallback_llm_credentials(&base, "sk-stt");
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("true", false));
        guard.record_audio_path = Some(wav_ok.clone());
        guard.record_kind = VOICE_RECORDER_KIND_FFMPEG;
        guard.record_started_at = Some(Instant::now());
    }
    let stt_res: Result<VoiceTranscriptionResult, String> =
        engine.stop_mic_recording_and_transcribe();
    stop_loopback_server(addr, &stop, handle);
    assert_eq!(stt_res.unwrap().get_text().as_str(), "api ok");
    assert!(!wav_ok.exists());
    let wav_err: PathBuf = dir.join("rec-err.wav");
    fs::write(&wav_err, encode_pcm_i16_to_wav_bytes(16_000, &[0_i16; 16])).unwrap();
    engine.set_fallback_llm_credentials("", "");
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("true", false));
        guard.record_audio_path = Some(wav_err.clone());
        guard.record_kind = VOICE_RECORDER_KIND_FFMPEG;
    }
    assert!(engine.stop_mic_recording_and_transcribe().is_err());
    assert!(!wav_err.exists());
    assert!(engine.status().last_error_ref().is_some());
    let has_recorder: bool = resolve_voice_runner_binary(&[
        VOICE_CMD_FFMPEG,
        VOICE_CMD_REC,
        VOICE_CMD_SOX,
        VOICE_CMD_SHERPA_MIC_OFFLINE,
    ])
    .is_some();
    if !has_recorder {
        assert!(engine.start_mic_recording().is_err());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn voice_engine_mic_recording_sigint_timeout_kills_stalled_child() {
    let _hook_guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    let dir: PathBuf = make_temp_dir("voice-mic-timeout-cov");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.record_child = Some(spawn_shell_child("trap '' INT; exec sleep 10", true));
        guard.record_audio_path = Some(dir.join("never.wav"));
        guard.record_kind = VOICE_RECORDER_KIND_FFMPEG;
        guard.record_started_at = Some(Instant::now());
    }
    let err: String = engine.stop_mic_recording_and_transcribe().unwrap_err();
    assert!(err.contains("microphone recorder produced no audio"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_vad_click_rejection_single_sample_and_empty_frames() {
    let mut vad: VoiceActivityDetector = VoiceActivityDetector::default();
    assert!(!vad.evaluate_barge_in_frame(&[]));
    assert!(!vad.evaluate_barge_in_frame(&[0_i16; 160]));
    let click: Vec<i16> = make_click_frame(200, 32_767);
    assert!(!vad.evaluate_barge_in_frame(&click));
    let mut low_zcr_spike: Vec<i16> = vec![0_i16; 200];
    low_zcr_spike[0] = 32_767;
    assert!(!vad.evaluate_barge_in_frame(&low_zcr_spike));
    vad.reset();
    let empty_out: VadFrameOutcome = vad.process_pcm_i16(&[]);
    assert_eq!(
        empty_out.get_waveform_bars().len(),
        VOICE_CALL_WAVEFORM_BARS
    );
    assert!(!empty_out.get_is_speech());
    let click_out: VadFrameOutcome = vad.process_pcm_i16(&click);
    assert!(!click_out.get_is_speech());
    let single_out: VadFrameOutcome = vad.process_pcm_i16(&[100_i16]);
    assert!(!single_out.get_is_speech());
    for _ in 0..(VOICE_VAD_PRE_ROLL_FRAMES + 2) {
        let _: VadFrameOutcome = vad.process_pcm_i16(&[10_i16; 16]);
    }
    let pre_roll: Vec<i16> = vad.take_pre_roll_samples();
    assert_eq!(pre_roll.len(), VOICE_VAD_PRE_ROLL_FRAMES * 16);
    assert!(!vad.evaluate_barge_in_frame(&[20_000_i16; 160]));
    assert!(!vad.evaluate_barge_in_frame(&[20_000_i16; 160]));
    assert!(vad.evaluate_barge_in_frame(&[20_000_i16; 160]));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_sentence_splitter_think_fence_partial_tag_and_boundaries() {
    let mut s: SentenceStreamSplitter = SentenceStreamSplitter::new();
    assert!(s.push_delta("").is_empty());
    assert!(s.push_delta("https://example.com").is_empty());
    assert!(s.flush().is_none());
    assert!(s.push_delta("<think>pending").is_empty());
    assert!(s.flush().is_none());
    assert_eq!(
        s.push_delta("Lead prose<think>hidden</think>"),
        vec!["Lead prose".to_string()]
    );
    assert!(s.is_first_chunk_emitted());
    s.clear();
    assert!(s.push_delta("   <think>hidden</think>").is_empty());
    assert!(s.push_delta("~~~rust").is_empty());
    assert!(s.push_delta("\nfn a() {}").is_empty());
    assert!(s.push_delta("\n~~~\n").is_empty());
    assert!(s.push_delta("https://drop.me ```rust\nx\n```").is_empty());
    assert!(s.push_delta("Wait <thi").is_empty());
    s.clear();
    assert!(s.push_delta("``").is_empty());
    s.clear();
    assert!(s.push_delta("https://only-url.example. ").is_empty());
    s.clear();
    assert!(s.push_delta("Version 1.2").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world.\"").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world.").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. Next").is_empty());
    s.clear();
    assert!(s.push_delta("a,b").is_empty());
    s.clear();
    assert!(s.push_delta("Hi, ").is_empty());
    s.clear();
    assert!(!s.push_delta("One two three, next").is_empty());
    s.clear();
    assert!(!s.push_delta("\u{3400}\u{F900}测试一下。").is_empty());
    s.clear();
    assert!(s.push_delta("短，").is_empty());
    s.clear();
    assert!(!s.push_delta("alpha beta gamma delta epsilon").is_empty());
    s.clear();
    assert!(s.push_delta("abcdefghijklmnopqrstuvwxyz").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(s.push_delta("短。").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(!s.push_delta("这是一段很长的中文。").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(!s.push_delta("abcdefgh\nnext").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(s.push_delta("v1234567.8").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(!s.push_delta("abcdefghi.\"").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(!s.push_delta("abcdefghi. ").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(!s.push_delta("abcdefghi.").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(s.push_delta("short, next").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    assert!(!s.push_delta("one two three four, next").is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    let long_words: String = "word ".repeat(24);
    assert!(!s.push_delta(&long_words).is_empty());
    s.clear();
    assert!(!s.push_delta("Hello world. ").is_empty());
    let long_solid: String = "a".repeat(100);
    assert!(!s.push_delta(&long_solid).is_empty());
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn voice_call_controller_state_transitions_and_submit_utterance() {
    let dir: PathBuf = make_temp_dir("voice-ctrl-cov");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string())
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    install_null_pcm_sink(&engine, VOICE_DEFAULT_RAW_PCM_RATE);
    let ctrl: VoiceCallController = VoiceCallController::new(engine.clone());
    assert!(!ctrl.push_audio_frame(&[5000_i16; 160]).get_is_speech());
    ctrl.set_thinking("ignored");
    ctrl.set_interim_transcript("ignored");
    assert!(ctrl.push_llm_delta("ignored").is_empty());
    assert!(ctrl.finish_llm_stream().is_none());
    assert_eq!(
        ctrl.interrupt_ai_speech().get_state(),
        VoiceCallState::Inactive
    );
    ctrl.worker_running.store(1, Ordering::Release);
    ctrl.playback_worker_running.store(true, Ordering::Release);
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.state = VoiceCallState::Listening;
        guard.generation_id = 1;
        guard.tts_queue.push_back(TtsQueuedChunk {
            seq: 0,
            generation_id: 99,
            text: "stale".to_string(),
            is_first_of_turn: false,
        });
        guard.tts_queue.push_back(TtsQueuedChunk {
            seq: 1,
            generation_id: 1,
            text: String::new(),
            is_first_of_turn: false,
        });
    }
    assert_eq!(ctrl.snapshot().get_queued_tts_sentences(), 0);
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.tts_queue.clear();
    }
    ctrl.set_interim_transcript("  partial words  ");
    assert_eq!(
        ctrl.snapshot().get_interim_transcript().as_str(),
        "partial words"
    );
    let _: VadFrameOutcome = ctrl.push_audio_frame(&[10_i16; 32]);
    assert_eq!(ctrl.take_vad_pre_roll().len(), 32);
    assert_eq!(ctrl.toggle_mute().get_state(), VoiceCallState::Muted);
    assert!(!ctrl.push_audio_frame(&[20_000_i16; 160]).get_is_speech());
    assert_eq!(ctrl.toggle_mute().get_state(), VoiceCallState::Listening);
    assert_eq!(ctrl.toggle_mute().get_state(), VoiceCallState::Muted);
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.state = VoiceCallState::Thinking;
    }
    let unmuted_thinking: VoiceCallSnapshot = ctrl.toggle_mute();
    assert!(!unmuted_thinking.get_muted());
    assert_eq!(unmuted_thinking.get_state(), VoiceCallState::Thinking);
    assert!(ctrl.finish_llm_stream().is_none());
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Listening);
    let _: VoiceCallSnapshot = ctrl.toggle_mute();
    assert!(ctrl.finish_llm_stream().is_none());
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Muted);
    ctrl.set_thinking("muted question");
    let intr: VoiceCallSnapshot = ctrl.interrupt_ai_speech();
    assert_eq!(intr.get_state(), VoiceCallState::Muted);
    assert_eq!(intr.get_status_hint().as_str(), VOICE_CALL_HINT_INTERRUPTED);
    let _: VoiceCallSnapshot = ctrl.toggle_mute();
    let _: VoiceCallSnapshot = ctrl.toggle_auto_barge_in();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.state = VoiceCallState::Speaking;
    }
    assert!(
        !ctrl
            .push_audio_frame(&[20_000_i16; 160])
            .get_barge_in_triggered()
    );
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.state = VoiceCallState::Listening;
        guard.vad.reset();
        guard.earcon_enabled = true;
    }
    install_null_pcm_sink(&engine, VOICE_DEFAULT_RAW_PCM_RATE);
    let _: VadFrameOutcome = ctrl.push_audio_frame(&[20_000_i16; 320]);
    let mut ended_hit: bool = false;
    for _ in 0..25 {
        if ctrl.push_audio_frame(&[0_i16; 320]).get_utterance_ended() {
            ended_hit = true;
            break;
        }
    }
    assert!(ended_hit);
    sleep(Duration::from_millis(40));
    ctrl.set_thinking("hello");
    assert!(ctrl.push_llm_delta("").is_empty());
    assert!(ctrl.push_llm_delta("short").is_empty());
    assert_eq!(ctrl.finish_llm_stream(), Some("short".to_string()));
    ctrl.set_thinking("hello2");
    assert!(!ctrl.push_llm_delta("Hello world. ").is_empty());
    assert!(ctrl.push_llm_delta("tail").is_empty());
    assert_eq!(ctrl.finish_llm_stream(), Some("tail".to_string()));
    let (addr, stop, handle): (SocketAddr, Arc<AtomicBool>, JoinHandle<()>) =
        spawn_loopback_server(move |_: usize, _: &str, _: &str, stream: &mut TcpStream| {
            write_http_raw_response(
                stream,
                "200 OK",
                "Content-Type: application/json\r\n",
                b"{\"text\":\"utterance ok\"}",
            );
        });
    engine.set_fallback_llm_credentials(&format!("http://{addr}/v1"), "sk-u");
    let wav_path: PathBuf = dir.join("utt.wav");
    fs::write(&wav_path, encode_pcm_i16_to_wav_bytes(16_000, &[0_i16; 16])).unwrap();
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.turn_speech_ended_at = None;
    }
    let utt_res: Result<VoiceTranscriptionResult, String> = ctrl.submit_utterance_wav(&wav_path);
    stop_loopback_server(addr, &stop, handle);
    assert_eq!(utt_res.unwrap().get_text().as_str(), "utterance ok");
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Thinking);
    assert!(ctrl.submit_utterance_wav(&dir.join("missing.wav")).is_err());
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Error);
    let _: VoiceCallSnapshot = ctrl.end_call();
    sleep(Duration::from_millis(40));
    engine.stop_speaking();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn voice_call_controller_tts_and_playback_worker_streaming_pipeline() {
    let dir: PathBuf = make_temp_dir("voice-worker-cov");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string())
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    install_null_pcm_sink(&engine, VOICE_DEFAULT_RAW_PCM_RATE);
    let cache: VoicePhraseAudioCache = engine.phrase_cache();
    let short_pcm: CachedPcmAudio =
        CachedPcmAudio::new(VOICE_DEFAULT_RAW_PCM_RATE, Arc::new(vec![12_u8; 882]));
    let long_pcm: CachedPcmAudio =
        CachedPcmAudio::new(VOICE_DEFAULT_RAW_PCM_RATE, Arc::new(vec![16_u8; 882 * 25]));
    assert!(cache.insert(
        VOICE_MODEL_ID_API_TTS,
        VOICE_TTS_RATE_DEFAULT,
        "hello world.",
        short_pcm.clone()
    ));
    assert!(cache.insert(
        VOICE_MODEL_ID_API_TTS,
        VOICE_TTS_RATE_DEFAULT,
        "silent one.",
        short_pcm
    ));
    assert!(cache.insert(
        VOICE_MODEL_ID_API_TTS,
        VOICE_TTS_RATE_DEFAULT,
        "long clip.",
        long_pcm
    ));
    let ctrl: VoiceCallController = VoiceCallController::new(engine.clone());
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let started: VoiceCallSnapshot = ctrl.start_call();
    assert_eq!(started.get_state(), VoiceCallState::Listening);
    assert_eq!(started.get_status_hint().as_str(), VOICE_CALL_HINT_READY);
    assert!(poll_until(3000, || {
        safe_rwlock_read(&engine.inner).runners_loaded
    }));
    sleep(Duration::from_millis(40));
    ctrl.mark_llm_request_sent();
    assert!(!ctrl.push_llm_delta("hello world. ").is_empty());
    assert!(ctrl.finish_llm_stream().is_none());
    assert!(poll_until(2000, || {
        safe_rwlock_read(&ctrl.inner).tts_first_audio_recorded
    }));
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        let gen_id: u64 = guard.generation_id;
        let next_seq: u64 = guard.next_tts_seq;
        guard.next_tts_seq = next_seq.saturating_add(1);
        let dup_first: SynthesizedPcmChunk = SynthesizedPcmChunk::new(
            next_seq,
            gen_id,
            VOICE_DEFAULT_RAW_PCM_RATE,
            Arc::new(vec![0_u8; 4]),
            0,
            true,
            true,
        );
        let _: bool = guard.playback_queue.push_synthesized(dup_first);
    }
    ctrl.playback_notify.notify_one();
    assert!(poll_until(2000, || {
        ctrl.snapshot().get_state() == VoiceCallState::Listening
    }));
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.speaker_enabled = false;
    }
    assert!(!ctrl.push_llm_delta("silent one. ").is_empty());
    assert!(ctrl.finish_llm_stream().is_none());
    assert!(poll_until(2000, || {
        ctrl.snapshot().get_state() == VoiceCallState::Listening
    }));
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.speaker_enabled = true;
    }
    assert!(!ctrl.push_llm_delta("uncached fail. ").is_empty());
    assert!(ctrl.finish_llm_stream().is_none());
    assert!(poll_until(2000, || {
        ctrl.snapshot().get_state() == VoiceCallState::Listening
    }));
    {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = safe_rwlock_read(&engine.inner);
        guard.speaking_async_active.store(true, Ordering::Release);
    }
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.state = VoiceCallState::Speaking;
        guard.llm_stream_open = false;
        guard.muted = true;
    }
    ctrl.playback_notify.notify_one();
    sleep(Duration::from_millis(60));
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Speaking);
    {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = safe_rwlock_read(&engine.inner);
        guard.speaking_async_active.store(false, Ordering::Release);
    }
    ctrl.playback_notify.notify_one();
    assert!(poll_until(2000, || {
        ctrl.snapshot().get_state() == VoiceCallState::Muted
    }));
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.muted = false;
        guard.energy_level = 0.0;
    }
    assert!(!ctrl.push_llm_delta("long clip. ").is_empty());
    assert!(poll_until(2000, || {
        ctrl.snapshot().get_energy_level() > 0.0
    }));
    {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&ctrl.inner);
        guard.generation_id = guard.generation_id.saturating_add(1);
    }
    sleep(Duration::from_millis(60));
    let _: VoiceCallSnapshot = ctrl.end_call();
    assert!(poll_until(2000, || {
        ctrl.worker_running.load(Ordering::Acquire) == 0
            && !ctrl.playback_worker_running.load(Ordering::Acquire)
    }));
    sleep(Duration::from_millis(40));
    engine.stop_speaking();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
