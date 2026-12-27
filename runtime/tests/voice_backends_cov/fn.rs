use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn sample_valid_wav_bytes() -> Vec<u8> {
    let pcm: [u8; 8] = [0x00, 0x04, 0x00, 0xfc, 0x00, 0x02, 0x00, 0xfe];
    encode_pcm_le_to_wav_bytes(16_000, &pcm)
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn write_model_weight(models_dir: &Path, model_id: &str, bytes: &[u8]) -> PathBuf {
    let spec: BuiltInVoiceModelSpec = find_voice_model_spec(model_id).unwrap();
    let weight: PathBuf = resolve_voice_model_path(models_dir, &spec);
    fs::create_dir_all(weight.parent().unwrap()).unwrap();
    fs::write(&weight, bytes).unwrap();
    weight
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn lock_voice_cov_env() -> MutexGuard<'static, ()> {
    super::super::voice::r#fn::lock_voice_native_hooks()
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn restore_env_var(key: &str, prev: Option<&OsStr>) {
    unsafe {
        match prev {
            Some(val) => env::set_var(key, val),
            None => env::remove_var(key),
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn run_with_isolated_voice_env<F>(prefix: &str, body: F)
where
    F: FnOnce(&Path, &Path),
{
    let _guard: MutexGuard<'static, ()> = lock_voice_cov_env();
    let root: PathBuf = make_temp_dir(prefix);
    let home_dir: PathBuf = root.join("home");
    let bin_dir: PathBuf = home_dir
        .join(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_BIN_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME);
    fs::create_dir_all(&bin_dir).unwrap();
    let prev_home: Option<OsString> = env::var_os(ENV_VAR_EUV_AGENT_HOME);
    let prev_exec: Option<OsString> = env::var_os(ENV_VAR_EUV_AGENT_EXEC_DIR);
    let prev_native: Option<OsString> = env::var_os(VOICE_ENV_NATIVE_LIB_DIR);
    let prev_path: Option<OsString> = env::var_os(VOICE_ENV_PATH);
    let prev_mode: Option<OsString> = env::var_os("EUV_TEST_SHERPA_MODE");
    let prev_stt: Option<OsString> = env::var_os("EUV_TEST_SHERPA_STT");
    unsafe {
        env::set_var(ENV_VAR_EUV_AGENT_HOME, &home_dir);
        env::remove_var(ENV_VAR_EUV_AGENT_EXEC_DIR);
        env::remove_var(VOICE_ENV_NATIVE_LIB_DIR);
        env::remove_var("EUV_TEST_SHERPA_MODE");
        env::remove_var("EUV_TEST_SHERPA_STT");
        env::set_var(VOICE_ENV_PATH, "/usr/bin:/bin");
    }
    let outcome: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
        body(&root, &bin_dir);
    }));
    restore_env_var(ENV_VAR_EUV_AGENT_HOME, prev_home.as_deref());
    restore_env_var(ENV_VAR_EUV_AGENT_EXEC_DIR, prev_exec.as_deref());
    restore_env_var(VOICE_ENV_NATIVE_LIB_DIR, prev_native.as_deref());
    restore_env_var(VOICE_ENV_PATH, prev_path.as_deref());
    restore_env_var("EUV_TEST_SHERPA_MODE", prev_mode.as_deref());
    restore_env_var("EUV_TEST_SHERPA_STT", prev_stt.as_deref());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    assert!(outcome.is_ok(), "isolated voice test `{prefix}` panicked");
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn write_exec_script(bin_dir: &Path, name: &str, script: &str) -> PathBuf {
    let path: PathBuf = bin_dir.join(name);
    let _: Result<(), io::Error> = fs::remove_file(&path);
    let tmp: PathBuf = bin_dir.join(format!(".{name}.tmp"));
    fs::write(&tmp, script.as_bytes()).unwrap();
    fs::set_permissions(&tmp, Permissions::from_mode(0o755)).unwrap();
    fs::rename(&tmp, &path).unwrap();
    path
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn write_unspawnable_script(bin_dir: &Path, name: &str) {
    let _: PathBuf = write_exec_script(bin_dir, name, "#!/nonexistent/euv-agent-interp\n");
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn write_mock_os_tts_fail(bin_dir: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_SAY,
            "#!/bin/sh\necho mock-say-fail >&2\nexit 1\n",
        );
    }
    #[cfg(target_os = "linux")]
    {
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_ESPEAK_NG,
            "#!/bin/sh\necho mock-espeak-fail >&2\nexit 1\n",
        );
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _: &Path = bin_dir;
    }
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn write_mock_os_tts_ok(bin_dir: &Path, wav_fixture: &Path) {
    #[cfg(target_os = "macos")]
    {
        let script: String = format!(
            "#!/bin/sh\nif [ \"$1\" = \"-v\" ]; then cp '{}' \"$8\"; exit 0; fi\ncp '{}' \"$6\"\n",
            wav_fixture.display(),
            wav_fixture.display()
        );
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SAY, &script);
    }
    #[cfg(target_os = "linux")]
    {
        let script: String = format!("#!/bin/sh\ncp '{}' \"$6\"\n", wav_fixture.display());
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_ESPEAK_NG, &script);
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _: (&Path, &Path) = (bin_dir, wav_fixture);
    }
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn kill_and_reap(child: &mut Child) {
    let _: Result<(), io::Error> = child.kill();
    let _: Result<ExitStatus, io::Error> = child.wait();
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn write_fast_fail_script(bin_dir: &Path, name: &str, msg: &str) {
    let script: String = format!("#!/bin/sh\necho {msg} >&2\nexit 1\n");
    let path: PathBuf = write_exec_script(bin_dir, name, &script);
    prepare_runner_binary_for_exec(&path);
    let _: Result<ExitStatus, io::Error> = Command::new(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn expect_spawn_err<F>(mut attempt: F) -> String
where
    F: FnMut() -> Result<Child, String>,
{
    for _ in 0..8 {
        match attempt() {
            Ok(mut child) => kill_and_reap(&mut child),
            Err(err) => return err,
        }
    }
    panic!("expected spawned recorder to exit with error within retry budget")
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn spawn_closed_stdin_sleeper() -> Child {
    let mut child: Child = Command::new("sh")
        .arg("-c")
        .arg("exec 0<&-; printf 'ready'; exec 1>&-; exec sleep 5")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut ready: [u8; 5] = [0u8; 5];
    if let Some(mut stdout_pipe) = child.stdout.take() {
        let _: Result<(), io::Error> = stdout_pipe.read_exact(&mut ready);
    }
    child
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn compile_stub_shared_lib(src_dir: &Path, c_name: &str, out_path: &Path, source: &str) -> bool {
    let c_path: PathBuf = src_dir.join(c_name);
    fs::write(&c_path, source.as_bytes()).unwrap();
    Command::new("/usr/bin/cc")
        .arg("-shared")
        .arg("-fPIC")
        .arg("-o")
        .arg(out_path)
        .arg(&c_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status: ExitStatus| status.success())
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn assert_missing_sherpa_sidecars(models_dir: &Path) {
    let big_weight: Vec<u8> = vec![0u8; VOICE_MIN_REAL_ONNX_BYTES as usize];
    let breeze_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_BREEZE2_TW);
    let _: PathBuf = write_model_weight(models_dir, VOICE_MODEL_ID_BREEZE2_TW, &big_weight);
    let mut breeze_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        breeze_cfg.set_active_tts_model_id(VOICE_MODEL_ID_BREEZE2_TW.to_string());
    let err_tok: String = warmup_warm_sherpa_tts(&breeze_cfg, models_dir).unwrap_err();
    assert!(err_tok.contains("missing tokens.txt"));
    fs::write(breeze_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"_ 0\n").unwrap();
    let err_lex: String = warmup_warm_sherpa_tts(&breeze_cfg, models_dir).unwrap_err();
    assert!(err_lex.contains("missing lexicon.txt"));
    fs::write(breeze_dir.join(VOICE_ASSET_LEXICON_TXT), b"a b\n").unwrap();
    fs::create_dir_all(breeze_dir.join(VOICE_ASSET_ESPEAK_DATA)).unwrap();
    let err_dict: String = warmup_warm_sherpa_tts(&breeze_cfg, models_dir).unwrap_err();
    assert!(err_dict.contains("missing jieba dict dir"));
    let matcha_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_MATCHA_ZH_EN);
    let _: PathBuf = write_model_weight(models_dir, VOICE_MODEL_ID_MATCHA_ZH_EN, &big_weight);
    let mut matcha_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        matcha_cfg.set_active_tts_model_id(VOICE_MODEL_ID_MATCHA_ZH_EN.to_string());
    let err_voc: String = warmup_warm_sherpa_tts(&matcha_cfg, models_dir).unwrap_err();
    assert!(err_voc.contains("missing vocoder"));
    fs::write(matcha_dir.join(VOICE_FILE_MATCHA_VOCODER), b"voc").unwrap();
    let err_mtok: String = warmup_warm_sherpa_tts(&matcha_cfg, models_dir).unwrap_err();
    assert!(err_mtok.contains("missing tokens.txt"));
    let kokoro_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_KOKORO_V1);
    let _: PathBuf = write_model_weight(models_dir, VOICE_MODEL_ID_KOKORO_V1, &big_weight);
    let mut kokoro_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        kokoro_cfg.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string());
    let err_voices: String = warmup_warm_sherpa_tts(&kokoro_cfg, models_dir).unwrap_err();
    assert!(err_voices.contains("missing voices.bin"));
    fs::write(kokoro_dir.join(VOICE_ASSET_VOICES_BIN), b"v").unwrap();
    let err_ktok: String = warmup_warm_sherpa_tts(&kokoro_cfg, models_dir).unwrap_err();
    assert!(err_ktok.contains("missing tokens.txt"));
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
fn build_minimal_stt_table() -> SherpaCapiSttLibrary {
    unsafe extern "C" fn create_null(_: *const SherpaOnnxOfflineRecognizerConfig) -> *const c_void {
        ptr::null()
    }
    unsafe extern "C" fn destroy_noop(_: *const c_void) {}
    unsafe extern "C" fn stream_null(_: *const c_void) -> *const c_void {
        ptr::null()
    }
    unsafe extern "C" fn accept_noop(_: *const c_void, _: i32, _: *const f32, _: i32) {}
    unsafe extern "C" fn decode_noop(_: *const c_void, _: *const c_void) {}
    unsafe extern "C" fn result_null(_: *const c_void) -> *const SherpaOnnxOfflineRecognizerResult {
        ptr::null()
    }
    unsafe extern "C" fn destroy_res_noop(_: *const SherpaOnnxOfflineRecognizerResult) {}
    SherpaCapiSttLibrary {
        _handles: Vec::new(),
        create_recognizer: create_null,
        destroy_recognizer: destroy_noop,
        create_stream: stream_null,
        destroy_stream: destroy_noop,
        accept_waveform: accept_noop,
        decode_stream: decode_noop,
        get_result: result_null,
        destroy_result: destroy_res_noop,
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn parse_sherpa_stt_kokoro_sid_and_breeze2_normalization_edge_cases() {
    let from_stderr: String = parse_sherpa_stt_output(
        "{bad}\n{\"other\":1}\n{\"text\":\"   \"}\n",
        "log {\"text\":\" ok \"}",
    );
    assert_eq!(from_stderr, "ok");
    let plain_fallback: String = parse_sherpa_stt_output("  plain line  ", "{\"text\":\"\"}");
    assert_eq!(plain_fallback, "plain line");
    assert_eq!(
        resolve_kokoro_speaker_id("-1", "你好"),
        VOICE_KOKORO_SID_XIAOXIAO
    );
    assert_eq!(resolve_kokoro_speaker_id("-3", "hello"), 0);
    assert_eq!(
        resolve_kokoro_speaker_id("unknown", "你好"),
        VOICE_KOKORO_SID_XIAOXIAO
    );
    assert_eq!(resolve_kokoro_speaker_id("unknown", "hello"), 0);
    assert_eq!(resolve_kokoro_speaker_id("0", "你好"), 0);
    assert_eq!(normalize_breeze2_tw_text("......"), "…");
    assert_eq!(normalize_breeze2_tw_text("……"), "…");
    assert_eq!(normalize_breeze2_tw_text("...……"), "…");
    assert_eq!(normalize_breeze2_tw_text("好…"), "好…");
    assert_eq!(normalize_breeze2_tw_text("…"), "");
    assert_eq!(normalize_breeze2_tw_text("--——"), "—");
    assert_eq!(normalize_breeze2_tw_text("——--"), "—");
    assert_eq!(normalize_breeze2_tw_text("好—"), "好—");
    assert_eq!(normalize_breeze2_tw_text("— "), "");
    assert_eq!(normalize_breeze2_tw_text("-"), "-");
    assert_eq!(normalize_breeze2_tw_text("- "), "-");
    assert_eq!(normalize_breeze2_tw_text(".1"), "一");
    assert_eq!(normalize_breeze2_tw_text("1."), "一。");
    assert_eq!(normalize_breeze2_tw_text("a.1"), "a。一");
    assert_eq!(normalize_breeze2_tw_text("1.a"), "一。a");
    assert_eq!(normalize_breeze2_tw_text("1..2"), "一。二");
    assert_eq!(normalize_breeze2_tw_text("a..x"), "a。x");
    assert_eq!(normalize_breeze2_tw_text("a.."), "a。");
    assert_eq!(normalize_breeze2_tw_text("0.9"), "零點九");
    assert_eq!(normalize_breeze2_tw_text("  a   b  "), "a b");
    assert_eq!(normalize_breeze2_tw_text("好， 你好"), "好，你好");
    assert_eq!(normalize_breeze2_tw_text("「」"), "");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn openai_payload_multipart_url_language_and_mobile_voice_edge_cases() {
    let cfg: VoiceConfig = VoiceConfig::default();
    let mp3_payload: Value = build_openai_tts_payload(&cfg, "hi", false);
    assert_eq!(
        mp3_payload["response_format"],
        Value::String("mp3".to_string())
    );
    let mp_empty: Vec<u8> = build_openai_stt_multipart_body("bnd", b"ab", "a.wav", "whisper-1", "");
    let mp_empty_str: String = String::from_utf8(mp_empty).unwrap();
    assert!(!mp_empty_str.contains("name=\"language\""));
    let mp_auto: Vec<u8> =
        build_openai_stt_multipart_body("bnd", b"ab", "a.wav", "whisper-1", "AUTO");
    let mp_auto_str: String = String::from_utf8(mp_auto).unwrap();
    assert!(!mp_auto_str.contains("name=\"language\""));
    let mut url_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = url_cfg
        .set_api_base_url(String::new())
        .set_api_key("k".to_string());
    assert_eq!(
        resolve_voice_api_base_url(&url_cfg, Some("http://127.0.0.1:9/v1/")),
        "http://127.0.0.1:9/v1"
    );
    assert_eq!(
        resolve_voice_api_base_url(&url_cfg, None),
        VOICE_DEFAULT_API_BASE_URL
    );
    let _: &mut VoiceConfig = url_cfg
        .set_api_base_url("https://custom.example/v1/".to_string())
        .set_api_key(String::new());
    assert_eq!(
        resolve_voice_api_base_url(&url_cfg, Some("http://127.0.0.1:9/v1")),
        "https://custom.example/v1"
    );
    let _: &mut VoiceConfig = url_cfg
        .set_api_base_url(VOICE_DEFAULT_API_BASE_URL.to_string())
        .set_api_key("direct-key".to_string());
    assert_eq!(
        resolve_voice_api_base_url(&url_cfg, Some("http://127.0.0.1:9/v1")),
        VOICE_DEFAULT_API_BASE_URL
    );
    assert_eq!(detect_spoken_language_tag("\u{31F0}"), "ja");
    assert_eq!(detect_spoken_language_tag("\u{1100}"), "ko");
    assert_eq!(detect_spoken_language_tag("\u{3400}"), "zh");
    let mut mob_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = mob_cfg
        .set_active_tts_model_id(String::new())
        .set_tts_voice_name("nova".to_string());
    assert_eq!(resolve_effective_mobile_tts_voice(&mob_cfg), "nova");
    let _: &mut VoiceConfig = mob_cfg
        .set_active_tts_model_id("kokoro".to_string())
        .set_tts_voice_name("auto".to_string());
    assert_eq!(resolve_effective_mobile_tts_voice(&mob_cfg), "kokoro");
    let _: &mut VoiceConfig = mob_cfg.set_tts_voice_name("nova".to_string());
    assert_eq!(resolve_effective_mobile_tts_voice(&mob_cfg), "kokoro|nova");
    assert_eq!(
        resolve_provider_stt_model_fallback("https://api.stepfun.com/v1", "custom-asr"),
        None
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn build_sherpa_tts_and_stt_cli_args_cover_all_models_and_optional_assets() {
    let dir: PathBuf = make_temp_dir("voice-cli-args-cov");
    let out_wav: PathBuf = dir.join("out.wav");
    let r_breeze: PathBuf = dir.join("r_breeze");
    let breeze_dir: PathBuf = r_breeze.join(VOICE_MODEL_ID_BREEZE2_TW);
    fs::create_dir_all(&breeze_dir).unwrap();
    let breeze_w: PathBuf = breeze_dir.join(VOICE_FILE_BREEZE2_MODEL);
    fs::write(&breeze_w, b"w").unwrap();
    let breeze_cfg: VoiceConfig = VoiceConfig::default();
    fs::write(breeze_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"t").unwrap();
    assert!(
        build_sherpa_tts_cli_args_for_config(
            &breeze_cfg,
            &breeze_w,
            &breeze_dir,
            0,
            &out_wav,
            "hi"
        )
        .is_none()
    );
    fs::write(breeze_dir.join(VOICE_ASSET_LEXICON_TXT), b"l").unwrap();
    assert!(
        build_sherpa_tts_cli_args_for_config(
            &breeze_cfg,
            &breeze_w,
            &breeze_dir,
            2,
            &out_wav,
            "hi"
        )
        .is_none()
    );
    let r_piper: PathBuf = dir.join("r_piper");
    let piper_dir: PathBuf = r_piper.join(VOICE_MODEL_ID_PIPER_EN);
    fs::create_dir_all(&piper_dir).unwrap();
    let piper_w: PathBuf = piper_dir.join("en.onnx");
    fs::write(&piper_w, b"w").unwrap();
    let mut piper_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        piper_cfg.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_EN.to_string());
    assert!(
        build_sherpa_tts_cli_args_for_config(&piper_cfg, &piper_w, &piper_dir, 1, &out_wav, "hi")
            .is_none()
    );
    fs::write(piper_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"t").unwrap();
    let piper_args: Vec<String> =
        build_sherpa_tts_cli_args_for_config(&piper_cfg, &piper_w, &piper_dir, 1, &out_wav, "hi")
            .unwrap();
    assert!(
        !piper_args
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_VITS_LEXICON))
    );
    assert!(
        !piper_args
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_VITS_DICT_DIR))
    );
    let r_matcha: PathBuf = dir.join("r_matcha");
    let matcha_dir: PathBuf = r_matcha.join(VOICE_MODEL_ID_MATCHA_ZH_EN);
    fs::create_dir_all(&matcha_dir).unwrap();
    let matcha_w: PathBuf = matcha_dir.join("m.onnx");
    fs::write(&matcha_w, b"w").unwrap();
    let mut matcha_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        matcha_cfg.set_active_tts_model_id(VOICE_MODEL_ID_MATCHA_ZH_EN.to_string());
    let matcha_min: Vec<String> = build_sherpa_tts_cli_args_for_config(
        &matcha_cfg,
        &matcha_w,
        &matcha_dir,
        2,
        &out_wav,
        "hi",
    )
    .unwrap();
    assert!(
        matcha_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_MODEL))
    );
    assert!(
        !matcha_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_VOCODER))
    );
    fs::write(matcha_dir.join(VOICE_FILE_MATCHA_VOCODER), b"v").unwrap();
    fs::write(matcha_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"t").unwrap();
    fs::write(matcha_dir.join(VOICE_ASSET_LEXICON_TXT), b"l").unwrap();
    fs::create_dir_all(matcha_dir.join(VOICE_ASSET_ESPEAK_DATA)).unwrap();
    fs::create_dir_all(matcha_dir.join(VOICE_ASSET_DICT_DIR)).unwrap();
    let matcha_full: Vec<String> = build_sherpa_tts_cli_args_for_config(
        &matcha_cfg,
        &matcha_w,
        &matcha_dir,
        2,
        &out_wav,
        "hi",
    )
    .unwrap();
    assert!(
        matcha_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_VOCODER))
    );
    assert!(
        matcha_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_TOKENS))
    );
    assert!(
        matcha_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_LEXICON))
    );
    assert!(
        matcha_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_DATA_DIR))
    );
    assert!(
        matcha_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_MATCHA_DICT_DIR))
    );
    let r_kokoro: PathBuf = dir.join("r_kokoro");
    let kokoro_dir: PathBuf = r_kokoro.join(VOICE_MODEL_ID_KOKORO_V1);
    fs::create_dir_all(&kokoro_dir).unwrap();
    let kokoro_w: PathBuf = kokoro_dir.join("k.onnx");
    fs::write(&kokoro_w, b"w").unwrap();
    let mut kokoro_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        kokoro_cfg.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string());
    let kokoro_min: Vec<String> = build_sherpa_tts_cli_args_for_config(
        &kokoro_cfg,
        &kokoro_w,
        &kokoro_dir,
        2,
        &out_wav,
        "hi",
    )
    .unwrap();
    assert!(
        !kokoro_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_VOICES))
    );
    assert!(
        !kokoro_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_TOKENS))
    );
    assert!(
        !kokoro_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_DICT_DIR))
    );
    fs::write(kokoro_dir.join(VOICE_ASSET_VOICES_BIN), b"v").unwrap();
    fs::write(kokoro_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"t").unwrap();
    fs::write(kokoro_dir.join(VOICE_ASSET_LEXICON_US_EN), b"e").unwrap();
    fs::write(kokoro_dir.join(VOICE_ASSET_LEXICON_ZH), b"z").unwrap();
    fs::create_dir_all(kokoro_dir.join(VOICE_ASSET_ESPEAK_DATA)).unwrap();
    fs::create_dir_all(kokoro_dir.join(VOICE_ASSET_DICT_DIR)).unwrap();
    let kokoro_full: Vec<String> = build_sherpa_tts_cli_args_for_config(
        &kokoro_cfg,
        &kokoro_w,
        &kokoro_dir,
        2,
        &out_wav,
        "hi",
    )
    .unwrap();
    assert!(
        kokoro_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_VOICES))
    );
    assert!(
        kokoro_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_TOKENS))
    );
    assert!(
        kokoro_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_LEXICON))
    );
    assert!(
        kokoro_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_KOKORO_DICT_DIR))
    );
    let stt_dir: PathBuf = dir.join("stt");
    fs::create_dir_all(&stt_dir).unwrap();
    let stt_w: PathBuf = stt_dir.join("sv.onnx");
    let stt_min: Vec<String> = build_sherpa_stt_cli_args(&stt_w, &stt_dir, "auto", 0, None);
    assert_eq!(stt_min.len(), 3);
    assert!(
        !stt_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_SENSEVOICE_LANG))
    );
    assert!(
        !stt_min
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_TOKENS))
    );
    fs::write(stt_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"t").unwrap();
    let stt_full: Vec<String> =
        build_sherpa_stt_cli_args(&stt_w, &stt_dir, "zh-CN", 2, Some(&out_wav));
    assert!(
        stt_full
            .iter()
            .any(|a: &String| a == "--sense-voice-language=zh")
    );
    assert!(
        stt_full
            .iter()
            .any(|a: &String| a.starts_with(VOICE_SHERPA_ARG_TOKENS))
    );
    assert_eq!(stt_full.last().map(String::as_str), out_wav.to_str());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn decode_wav_and_avfoundation_listing_cover_invalid_and_boundary_inputs() {
    let bad_riff: [u8; 44] = [b'X'; 44];
    assert_eq!(
        decode_wav_pcm16_mono_f32(&bad_riff).unwrap_err(),
        ERR_VOICE_WAV_INVALID
    );
    let mut bad_wave: [u8; 44] = [0u8; 44];
    bad_wave[0..4].copy_from_slice(b"RIFF");
    bad_wave[8..12].copy_from_slice(b"XXXX");
    assert_eq!(
        decode_wav_pcm16_mono_f32(&bad_wave).unwrap_err(),
        ERR_VOICE_WAV_INVALID
    );
    let mut no_data: Vec<u8> = Vec::with_capacity(48);
    no_data.extend_from_slice(b"RIFF");
    no_data.extend_from_slice(&40u32.to_le_bytes());
    no_data.extend_from_slice(b"WAVEJUNK");
    no_data.extend_from_slice(&28u32.to_le_bytes());
    no_data.extend_from_slice(&[0u8; 28]);
    assert_eq!(
        decode_wav_pcm16_mono_f32(&no_data).unwrap_err(),
        ERR_VOICE_WAV_INVALID
    );
    let mut short_fmt: Vec<u8> = Vec::with_capacity(48);
    short_fmt.extend_from_slice(b"RIFF");
    short_fmt.extend_from_slice(&40u32.to_le_bytes());
    short_fmt.extend_from_slice(b"WAVEfmt ");
    short_fmt.extend_from_slice(&8u32.to_le_bytes());
    short_fmt.extend_from_slice(&[0u8; 8]);
    short_fmt.extend_from_slice(b"data");
    short_fmt.extend_from_slice(&4u32.to_le_bytes());
    short_fmt.extend_from_slice(&[0u8; 12]);
    let (default_sr, default_samples): (i32, Vec<f32>) =
        decode_wav_pcm16_mono_f32(&short_fmt).unwrap();
    assert_eq!(default_sr, 16_000);
    assert_eq!(default_samples.len(), 2);
    let mut zero_sr: Vec<u8> = sample_valid_wav_bytes();
    zero_sr[24..28].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(
        decode_wav_pcm16_mono_f32(&zero_sr).unwrap_err(),
        ERR_VOICE_WAV_INVALID
    );
    let mut empty_data: Vec<u8> = sample_valid_wav_bytes();
    empty_data[40..44].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(
        decode_wav_pcm16_mono_f32(&empty_data).unwrap_err(),
        ERR_VOICE_WAV_INVALID
    );
    let listing: &str = concat!(
        "[AVFoundation] AVFoundation audio devices:\n",
        "[0 unclosed line\n",
        "[] empty bracket\n",
        "[abc] [3] USB Microphone\n",
        "[AVFoundation] AVFoundation video devices:\n",
        "[4] Built-in Camera\n"
    );
    assert_eq!(
        parse_avfoundation_audio_device_candidates(listing)
            .1
            .into_iter()
            .next(),
        Some(":3".to_string())
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn synthesize_to_wav_validates_parent_dir_and_empty_relative_parent() {
    let dir: PathBuf = make_temp_dir("voice-synth-parent-cov");
    let blocker: PathBuf = dir.join("not_a_dir");
    fs::write(&blocker, b"file").unwrap();
    let cfg: VoiceConfig = VoiceConfig::default();
    let parent_err: String = synthesize_to_wav_in_dir_with_fallback(
        "hello",
        &cfg,
        &dir,
        &blocker.join("out.wav"),
        None,
        None,
    )
    .unwrap_err();
    assert!(parent_err.contains("create output wav dir failed"));
    let mut api_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = api_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string())
        .set_api_key(String::new());
    let rel_err: String = synthesize_to_wav_in_dir_with_fallback(
        "hello",
        &api_cfg,
        &dir,
        Path::new("rel.wav"),
        None,
        None,
    )
    .unwrap_err();
    assert_eq!(rel_err, ERR_VOICE_API_KEY_MISSING);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn openai_loopback_handles_stt_errors_bad_json_and_tts_write_failure() {
    let dir: PathBuf = make_temp_dir("voice-openai-loopback-cov");
    let wav_bytes: Vec<u8> = sample_valid_wav_bytes();
    let stt_wav: PathBuf = dir.join("in.wav");
    fs::write(&stt_wav, &wav_bytes).unwrap();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_bg: Arc<AtomicBool> = Arc::clone(&stop);
    let wav_srv: Vec<u8> = wav_bytes;
    let srv: JoinHandle<()> = spawn(move || {
        while !stop_bg.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: Result<(), io::Error> =
                        stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf: Vec<u8> = vec![0u8; 65_536];
                    let n: usize = stream.read(&mut buf).unwrap_or(0);
                    let head: Cow<'_, str> = String::from_utf8_lossy(&buf[..n]);
                    if head.starts_with("POST /err400/audio/transcriptions") {
                        let resp: &str = "HTTP/1.1 400 Bad Request\r\nContent-Length: 3\r\nConnection: close\r\n\r\nbad";
                        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    } else if head.starts_with("POST /v1/audio/transcriptions") {
                        let resp: &str = "HTTP/1.1 401 Unauthorized\r\nContent-Length: 4\r\nConnection: close\r\n\r\ndeny";
                        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    } else if head.starts_with("POST /badjson/audio/transcriptions") {
                        let resp: &str = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 8\r\nConnection: close\r\n\r\nnot-json";
                        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    } else if head.starts_with("POST /v1/audio/speech") {
                        let hdr: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            wav_srv.len()
                        );
                        let _: Result<(), io::Error> = stream.write_all(hdr.as_bytes());
                        let _: Result<(), io::Error> = stream.write_all(&wav_srv);
                    }
                    let _: Result<(), io::Error> = stream.flush();
                }
                Err(_) => sleep(Duration::from_millis(5)),
            }
        }
    });
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string())
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string())
        .set_api_key("sk-test".to_string())
        .set_api_base_url(format!("http://{addr}/err400"));
    let err_status: String =
        transcribe_audio_file_with_fallback(&stt_wav, &cfg, &dir, None, None).unwrap_err();
    assert!(err_status.contains("401"));
    let _: &mut VoiceConfig = cfg.set_api_base_url(format!("http://{addr}/badjson"));
    let err_json: String =
        transcribe_audio_file_with_fallback(&stt_wav, &cfg, &dir, None, None).unwrap_err();
    assert!(err_json.contains("parse OpenAI STT JSON failed"));
    let _: &mut VoiceConfig = cfg.set_api_base_url(format!("http://{addr}/v1"));
    let err_write: String =
        synthesize_openai_to_file_with_fallback("hi", &cfg, &dir, true, Instant::now(), None, None)
            .unwrap_err();
    assert!(err_write.contains("write OpenAI TTS audio file failed"));
    let mp3_out: PathBuf = dir.join("out.mp3");
    let mp3_res: VoiceSynthesisResult = synthesize_openai_to_file_with_fallback(
        "hi",
        &cfg,
        &mp3_out,
        false,
        Instant::now(),
        None,
        None,
    )
    .unwrap();
    assert_eq!(mp3_res.get_audio_path().as_str(), mp3_out.to_str().unwrap());
    stop.store(true, Ordering::Release);
    srv.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn native_voice_hook_registration_skips_update_while_read_locked() {
    let _hook_guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    let lock: &RwLock<NativeVoiceBridgeHooks> =
        NATIVE_VOICE_BRIDGE_HOOKS.get_or_init(|| RwLock::new(NativeVoiceBridgeHooks::default()));
    register_native_voice_bridge_hooks(None, None, None);
    register_native_voice_extended_hooks(None, None);
    let read_guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks> = safe_rwlock_read(lock);
    register_native_voice_bridge_hooks(
        Some(Arc::new(|_: &Path| -> Result<(), String> { Ok(()) })),
        Some(Arc::new(|_: &str, _: &str, _: f32| -> Result<(), String> {
            Ok(())
        })),
        Some(Arc::new(|| {})),
    );
    register_native_voice_extended_hooks(
        Some(Arc::new(|| -> bool { true })),
        Some(Arc::new(|_: &Path, _: &str| -> Result<String, String> {
            Ok(String::new())
        })),
    );
    drop(read_guard);
    #[cfg(not(target_arch = "wasm32"))]
    {
        assert!(invoke_native_playback_hook(Path::new("unused.wav")).is_none());
        assert!(!invoke_native_tts_is_speaking_hook());
        assert!(!has_native_stt_transcribe_hook());
    }
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn verify_recorder_startup_interrupt_and_cancellable_pcm_read() {
    let stderr_err: String = expect_spawn_err(|| {
        let mut stderr_child: Child = Command::new("sh")
            .arg("-c")
            .arg("echo boom >&2; exit 1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        match verify_recorder_child_started(&mut stderr_child) {
            Ok(()) => Ok(stderr_child),
            Err(err) => Err(err),
        }
    });
    assert_eq!(stderr_err, "boom");
    let null_err: String = expect_spawn_err(|| {
        let mut null_child: Child = Command::new("sh")
            .arg("-c")
            .arg("exit 1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        match verify_recorder_child_started(&mut null_child) {
            Ok(()) => Ok(null_child),
            Err(err) => Err(err),
        }
    });
    assert!(null_err.contains("exited immediately"));
    let mut alive_child: Child = Command::new("sh")
        .arg("-c")
        .arg("exec sleep 5")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert!(verify_recorder_child_started(&mut alive_child).is_ok());
    signal_recorder_interrupt(&mut alive_child);
    let _: Result<ExitStatus, io::Error> = alive_child.wait();
    run_with_isolated_voice_env("voice-sigint-fallback", |_: &Path, _: &Path| {
        let mut child: Child = Command::new("/bin/sh")
            .arg("-c")
            .arg("exec /bin/sleep 5")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        unsafe {
            env::set_var(VOICE_ENV_PATH, "/nonexistent-voice-path");
        }
        signal_recorder_interrupt(&mut child);
        let _: Result<ExitStatus, io::Error> = child.wait();
    });
    let mut short_pcm: Child = Command::new("sh")
        .arg("-c")
        .arg("printf '\\001\\000'")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut reader: BufReader<ChildStdout> = BufReader::new(short_pcm.stdout.take().unwrap());
    let stop: AtomicBool = AtomicBool::new(false);
    let samples: Vec<i16> = read_pcm_frame_from_stdout_cancellable(&mut reader, 2, &stop).unwrap();
    assert_eq!(samples, [1i16]);
    let _: Result<ExitStatus, io::Error> = short_pcm.wait();
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn synthesize_local_neural_and_pcm_cover_sherpa_kokoro_piper_and_fallbacks() {
    run_with_isolated_voice_env("voice-local-neural-cov", |root: &Path, bin_dir: &Path| {
        let models_dir: PathBuf = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();
        let fixture_wav: PathBuf = root.join("fixture.wav");
        fs::write(&fixture_wav, sample_valid_wav_bytes()).unwrap();
        write_mock_os_tts_fail(bin_dir);
        let mut unknown_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            unknown_cfg.set_active_tts_model_id("custom-unknown-tts".to_string());
        let out_wav: PathBuf = root.join("out.wav");
        let missing_w_err: String = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &unknown_cfg,
            &models_dir,
            &out_wav,
            None,
            None,
        )
        .unwrap_err();
        assert!(missing_w_err.contains("weights not installed"));
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_KOKORO_V1, b"stub");
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_PIPER_ZH, b"stub");
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_PIPER_EN, b"stub");
        let mut kokoro_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            kokoro_cfg.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string());
        let no_tts_runners: bool = resolve_voice_runner_binary(&[
            VOICE_CMD_SHERPA_TTS,
            VOICE_CMD_KOKORO_TTS,
            VOICE_CMD_PIPER,
        ])
        .is_none();
        if no_tts_runners {
            let no_runner_err: String = synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                &out_wav,
                None,
                None,
            )
            .unwrap_err();
            assert!(no_runner_err.contains("local runner"));
            write_mock_os_tts_ok(bin_dir, &fixture_wav);
            let fallback_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                &out_wav,
                None,
                None,
            )
            .unwrap();
            assert_eq!(
                fallback_res.get_backend_label().as_str(),
                VOICE_BACKEND_OS_NATIVE_FALLBACK
            );
            write_mock_os_tts_fail(bin_dir);
        }
        let sherpa_ok_script: String = format!(
            "#!/bin/sh\nout=\"\"\nfor a in \"$@\"; do\ncase \"$a\" in\n--output-filename=*) out=\"${{a#*=}}\" ;;\nesac\ndone\ncp '{}' \"$out\"\n",
            fixture_wav.display()
        );
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SHERPA_TTS, &sherpa_ok_script);
        let sherpa_out: PathBuf = root.join("sherpa.wav");
        let sherpa_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &kokoro_cfg,
            &models_dir,
            &sherpa_out,
            None,
            None,
        )
        .unwrap();
        assert_eq!(
            sherpa_res.get_backend_label().as_str(),
            VOICE_BACKEND_LOCAL_NEURAL_TTS
        );
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_SHERPA_TTS,
            "#!/bin/sh\necho sherpa-err >&2\nexit 1\n",
        );
        let sherpa_fail: String = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &kokoro_cfg,
            &models_dir,
            &sherpa_out,
            None,
            None,
        )
        .unwrap_err();
        assert!(sherpa_fail.contains("sherpa-err"));
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SHERPA_TTS, "#!/bin/sh\nexit 0\n");
        let missing_out: PathBuf = root.join("missing.wav");
        let no_file_err: String = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &kokoro_cfg,
            &models_dir,
            &missing_out,
            None,
            None,
        )
        .unwrap_err();
        assert!(no_file_err.contains("without writing WAV output"));
        let zero_script: &str = "#!/bin/sh\nout=\"\"\nfor a in \"$@\"; do\ncase \"$a\" in\n--output-filename=*) out=\"${a#*=}\" ;;\nesac\ndone\n: > \"$out\"\n";
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SHERPA_TTS, zero_script);
        let zero_out: PathBuf = root.join("zero.wav");
        let zero_err: String = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &kokoro_cfg,
            &models_dir,
            &zero_out,
            None,
            None,
        )
        .unwrap_err();
        assert!(zero_err.contains("without writing WAV output"));
        write_unspawnable_script(bin_dir, VOICE_CMD_SHERPA_TTS);
        assert!(
            synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                &sherpa_out,
                None,
                None,
            )
            .is_err()
        );
        if resolve_voice_runner_binary(&[VOICE_CMD_PIPER]).is_none() {
            let mut piper_no_tok: VoiceConfig = VoiceConfig::default();
            let _: &mut VoiceConfig =
                piper_no_tok.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_EN.to_string());
            assert!(
                synthesize_to_wav_in_dir_with_fallback(
                    "hello",
                    &piper_no_tok,
                    &models_dir,
                    &sherpa_out,
                    None,
                    None,
                )
                .is_err()
            );
        }
        let _: Result<(), io::Error> = fs::remove_file(bin_dir.join(VOICE_CMD_SHERPA_TTS));
        if resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_TTS]).is_none() {
            let kokoro_ok: String = format!("#!/bin/sh\ncp '{}' \"$4\"\n", fixture_wav.display());
            let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_KOKORO_TTS, &kokoro_ok);
            let kokoro_out: PathBuf = root.join("kokoro.wav");
            let k_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                &kokoro_out,
                None,
                None,
            )
            .unwrap();
            assert_eq!(
                k_res.get_backend_label().as_str(),
                VOICE_BACKEND_LOCAL_NEURAL_TTS
            );
            let (sr, pcm, _): (u32, Vec<u8>, u64) = synthesize_to_pcm_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                None,
                None,
            )
            .unwrap();
            assert_eq!(sr, 16_000);
            assert_eq!(pcm.len(), 8);
            let _: PathBuf =
                write_exec_script(bin_dir, VOICE_CMD_KOKORO_TTS, "#!/bin/sh\nexit 0\n");
            let pcm_read_err: String = synthesize_to_pcm_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                None,
                None,
            )
            .unwrap_err();
            assert!(pcm_read_err.contains("read synthesized wav failed"));
            let _: PathBuf = write_exec_script(
                bin_dir,
                VOICE_CMD_KOKORO_TTS,
                "#!/bin/sh\necho kokoro-err >&2\nexit 1\n",
            );
            let k_fail: String = synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &kokoro_cfg,
                &models_dir,
                &kokoro_out,
                None,
                None,
            )
            .unwrap_err();
            assert!(k_fail.contains("kokoro-err"));
            write_unspawnable_script(bin_dir, VOICE_CMD_KOKORO_TTS);
            assert!(
                synthesize_to_wav_in_dir_with_fallback(
                    "hello",
                    &kokoro_cfg,
                    &models_dir,
                    &kokoro_out,
                    None,
                    None,
                )
                .is_err()
            );
            let _: Result<(), io::Error> = fs::remove_file(bin_dir.join(VOICE_CMD_KOKORO_TTS));
            let piper_ok: String = format!(
                "#!/bin/sh\ncat >/dev/null\ncp '{}' \"$6\"\n",
                fixture_wav.display()
            );
            let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_PIPER, &piper_ok);
            let mut piper_en: VoiceConfig = VoiceConfig::default();
            let _: &mut VoiceConfig =
                piper_en.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_EN.to_string());
            let piper_out: PathBuf = root.join("piper.wav");
            let p_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &piper_en,
                &models_dir,
                &piper_out,
                None,
                None,
            )
            .unwrap();
            assert_eq!(
                p_res.get_backend_label().as_str(),
                VOICE_BACKEND_LOCAL_NEURAL_TTS
            );
            let mut piper_zh: VoiceConfig = VoiceConfig::default();
            let _: &mut VoiceConfig =
                piper_zh.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_ZH.to_string());
            assert!(
                synthesize_to_wav_in_dir_with_fallback(
                    "你好",
                    &piper_zh,
                    &models_dir,
                    &piper_out,
                    None,
                    None,
                )
                .is_ok()
            );
            let _: PathBuf = write_exec_script(
                bin_dir,
                VOICE_CMD_PIPER,
                "#!/bin/sh\ncat >/dev/null\necho piper-err >&2\nexit 1\n",
            );
            let p_fail: String = synthesize_to_wav_in_dir_with_fallback(
                "hello",
                &piper_en,
                &models_dir,
                &piper_out,
                None,
                None,
            )
            .unwrap_err();
            assert!(p_fail.contains("piper-err"));
            write_unspawnable_script(bin_dir, VOICE_CMD_PIPER);
            assert!(
                synthesize_to_wav_in_dir_with_fallback(
                    "hello",
                    &piper_en,
                    &models_dir,
                    &piper_out,
                    None,
                    None,
                )
                .is_err()
            );
        }
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn synthesize_os_native_and_direct_speech_cover_platform_branches() {
    run_with_isolated_voice_env("voice-os-native-cov", |root: &Path, bin_dir: &Path| {
        let fixture_wav: PathBuf = root.join("fixture.wav");
        fs::write(&fixture_wav, sample_valid_wav_bytes()).unwrap();
        let out_wav: PathBuf = root.join("os.wav");
        #[cfg(target_os = "macos")]
        {
            write_mock_os_tts_ok(bin_dir, &fixture_wav);
            let mut custom_cfg: VoiceConfig = VoiceConfig::default();
            let _: &mut VoiceConfig = custom_cfg
                .set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string())
                .set_tts_voice_name("CustomVoice".to_string());
            let custom_res: VoiceSynthesisResult =
                synthesize_os_native_to_wav("hi", &custom_cfg, &out_wav, false, Instant::now())
                    .unwrap();
            assert_eq!(custom_res.get_voice_name().as_str(), "CustomVoice");
            assert_eq!(
                custom_res.get_backend_label().as_str(),
                VOICE_BACKEND_OS_NATIVE_TTS
            );
            let mut skip_cfg: VoiceConfig = VoiceConfig::default();
            let _: &mut VoiceConfig = skip_cfg.set_tts_voice_name("zf_xiaoxiao".to_string());
            assert!(
                synthesize_os_native_to_wav("hi", &skip_cfg, &out_wav, false, Instant::now())
                    .is_ok()
            );
            let _: &mut VoiceConfig = skip_cfg.set_tts_voice_name("af_heart".to_string());
            assert!(
                synthesize_os_native_to_wav("hi", &skip_cfg, &out_wav, false, Instant::now())
                    .is_ok()
            );
            let _: &mut VoiceConfig =
                skip_cfg.set_tts_voice_name(VOICE_DEFAULT_TW_VOICE.to_string());
            assert!(
                synthesize_os_native_to_wav("hi", &skip_cfg, &out_wav, false, Instant::now())
                    .is_ok()
            );
            let default_only: String = format!(
                "#!/bin/sh\nif [ \"$1\" = \"-v\" ]; then exit 1; fi\ncp '{}' \"$6\"\n",
                fixture_wav.display()
            );
            let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SAY, &default_only);
            let def_res: VoiceSynthesisResult =
                synthesize_os_native_to_wav("hi", &custom_cfg, &out_wav, true, Instant::now())
                    .unwrap();
            assert_eq!(
                def_res.get_backend_label().as_str(),
                VOICE_BACKEND_OS_NATIVE_FALLBACK
            );
            let tiny_script: &str =
                "#!/bin/sh\nif [ \"$1\" = \"-v\" ]; then : > \"$8\"; else : > \"$6\"; fi\nexit 0\n";
            let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SAY, tiny_script);
            let tiny_err: String =
                synthesize_os_native_to_wav("hi", &custom_cfg, &out_wav, false, Instant::now())
                    .unwrap_err();
            assert!(tiny_err.contains("macOS say synthesis failed"));
            write_unspawnable_script(bin_dir, VOICE_CMD_SAY);
            assert!(
                synthesize_os_native_to_wav("hi", &custom_cfg, &out_wav, false, Instant::now())
                    .is_err()
            );
            let direct_fb: String =
                spawn_os_native_direct_speech("hi", &custom_cfg, true, Instant::now()).unwrap_err();
            assert_eq!(direct_fb, ERR_VOICE_OS_TTS_UNAVAILABLE);
            let direct_pri: String =
                spawn_os_native_direct_speech("hi", &custom_cfg, false, Instant::now())
                    .unwrap_err();
            assert_eq!(direct_pri, ERR_VOICE_OS_TTS_UNAVAILABLE);
        }
        #[cfg(target_os = "linux")]
        {
            let cfg: VoiceConfig = VoiceConfig::default();
            if resolve_voice_runner_binary(&[VOICE_CMD_ESPEAK_NG, VOICE_CMD_ESPEAK]).is_none() {
                let miss_err: String =
                    synthesize_os_native_to_wav("hi", &cfg, &out_wav, false, Instant::now())
                        .unwrap_err();
                assert_eq!(miss_err, ERR_VOICE_OS_TTS_UNAVAILABLE);
            }
            write_mock_os_tts_ok(bin_dir, &fixture_wav);
            assert!(
                synthesize_os_native_to_wav("hi", &cfg, &out_wav, true, Instant::now()).is_ok()
            );
            write_mock_os_tts_fail(bin_dir);
            let fail_err: String =
                synthesize_os_native_to_wav("hi", &cfg, &out_wav, false, Instant::now())
                    .unwrap_err();
            assert!(fail_err.contains("Linux espeak synthesis failed"));
            if resolve_voice_runner_binary(&[VOICE_CMD_SPD_SAY]).is_none() {
                let direct_err: String =
                    spawn_os_native_direct_speech("hi", &cfg, false, Instant::now()).unwrap_err();
                assert_eq!(direct_err, ERR_VOICE_OS_TTS_UNAVAILABLE);
            }
            let _: PathBuf =
                write_exec_script(bin_dir, VOICE_CMD_SPD_SAY, "#!/bin/sh\nexec sleep 5\n");
            let (res, mut child): (VoiceSynthesisResult, Child) =
                spawn_os_native_direct_speech("hi", &cfg, true, Instant::now()).unwrap();
            assert!(res.get_playing());
            kill_and_reap(&mut child);
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            let cfg: VoiceConfig = VoiceConfig::default();
            let _: (&Path, &Path) = (bin_dir, &out_wav);
            assert!(spawn_os_native_direct_speech("hi", &cfg, false, Instant::now()).is_err());
        }
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn transcribe_local_onnx_and_whisper_cover_success_failure_and_missing_runners() {
    run_with_isolated_voice_env("voice-local-stt-cov", |root: &Path, bin_dir: &Path| {
        let models_dir: PathBuf = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();
        let bad_native: PathBuf = root.join("bad_native");
        fs::create_dir_all(&bad_native).unwrap();
        fs::write(bad_native.join(VOICE_SHERPA_CAPI_LIB_NAMES[0]), b"bad").unwrap();
        unsafe {
            env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &bad_native);
        }
        let audio_wav: PathBuf = root.join("audio.wav");
        fs::write(&audio_wav, sample_valid_wav_bytes()).unwrap();
        let mut unknown_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            unknown_cfg.set_active_stt_model_id("custom-unknown-stt".to_string());
        let unk_err: String =
            transcribe_audio_file_with_fallback(&audio_wav, &unknown_cfg, &models_dir, None, None)
                .unwrap_err();
        assert!(unk_err.contains("weights not installed"));
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_SENSEVOICE_SMALL, b"sv");
        let mut sv_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            sv_cfg.set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string());
        let sv_spec: Option<BuiltInVoiceModelSpec> =
            find_voice_model_spec(VOICE_MODEL_ID_SENSEVOICE_SMALL);
        if resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_STT]).is_none() {
            let miss_err: String = transcribe_local_onnx(
                &audio_wav,
                &sv_cfg,
                sv_spec.as_ref(),
                &models_dir,
                Instant::now(),
                None,
                None,
            )
            .unwrap_err();
            assert!(miss_err.contains("sherpa-onnx-offline"));
        }
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_SHERPA_STT,
            "#!/bin/sh\nprintf '{\"text\":\"  hello onnx  \"}\\n'\n",
        );
        let sv_res: VoiceTranscriptionResult = transcribe_local_onnx(
            &audio_wav,
            &sv_cfg,
            sv_spec.as_ref(),
            &models_dir,
            Instant::now(),
            None,
            None,
        )
        .unwrap();
        assert_eq!(sv_res.get_text().as_str(), "hello onnx");
        assert_eq!(
            sv_res.get_backend_label().as_str(),
            VOICE_BACKEND_LOCAL_ONNX_STT
        );
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_SHERPA_STT,
            "#!/bin/sh\necho onnx-err >&2\nexit 1\n",
        );
        let sv_fail: String = transcribe_local_onnx(
            &audio_wav,
            &sv_cfg,
            sv_spec.as_ref(),
            &models_dir,
            Instant::now(),
            None,
            None,
        )
        .unwrap_err();
        assert!(sv_fail.contains("onnx-err"));
        write_unspawnable_script(bin_dir, VOICE_CMD_SHERPA_STT);
        assert!(
            transcribe_local_onnx(
                &audio_wav,
                &sv_cfg,
                sv_spec.as_ref(),
                &models_dir,
                Instant::now(),
                None,
                None,
            )
            .is_err()
        );
        let mut wh_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig = wh_cfg
            .set_active_stt_model_id(VOICE_MODEL_ID_WHISPER_TINY.to_string())
            .set_stt_language("en-US".to_string());
        let wh_miss_w: String =
            transcribe_audio_file_with_fallback(&audio_wav, &wh_cfg, &models_dir, None, None)
                .unwrap_err();
        assert!(wh_miss_w.contains("weights not installed"));
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_WHISPER_TINY, b"ggml");
        if resolve_voice_runner_binary(&[VOICE_CMD_WHISPER_CLI, VOICE_CMD_WHISPER_CPP]).is_none() {
            let wh_miss_r: String =
                transcribe_audio_file_with_fallback(&audio_wav, &wh_cfg, &models_dir, None, None)
                    .unwrap_err();
            assert!(wh_miss_r.contains("whisper-cli"));
        }
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_WHISPER_CLI,
            "#!/bin/sh\nprintf '  hello whisper  \\n'\n",
        );
        let wh_res: VoiceTranscriptionResult =
            transcribe_audio_file_with_fallback(&audio_wav, &wh_cfg, &models_dir, None, None)
                .unwrap();
        assert_eq!(wh_res.get_text().as_str(), "hello whisper");
        assert_eq!(
            wh_res.get_backend_label().as_str(),
            VOICE_BACKEND_LOCAL_WHISPER
        );
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_WHISPER_CLI,
            "#!/bin/sh\necho whisper-err >&2\nexit 1\n",
        );
        let wh_fail: String =
            transcribe_audio_file_with_fallback(&audio_wav, &wh_cfg, &models_dir, None, None)
                .unwrap_err();
        assert!(wh_fail.contains("whisper-err"));
        write_unspawnable_script(bin_dir, VOICE_CMD_WHISPER_CLI);
        assert!(
            transcribe_audio_file_with_fallback(&audio_wav, &wh_cfg, &models_dir, None, None)
                .is_err()
        );
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn spawn_mic_recorder_and_pcm_stream_cover_fallback_chain_and_errors() {
    run_with_isolated_voice_env("voice-mic-spawn-cov", |root: &Path, bin_dir: &Path| {
        let models_dir: PathBuf = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();
        let out_wav: PathBuf = root.join("mic.wav");
        let mut cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            cfg.set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string());
        let no_common: bool = resolve_voice_runner_binary(&[
            VOICE_CMD_FFMPEG,
            VOICE_CMD_REC,
            VOICE_CMD_SOX,
            VOICE_CMD_SHERPA_MIC_OFFLINE,
        ])
        .is_none();
        #[cfg(target_os = "linux")]
        let no_linux_rec: bool =
            resolve_voice_runner_binary(&[VOICE_CMD_ARECORD, VOICE_CMD_PARECORD]).is_none();
        #[cfg(not(target_os = "linux"))]
        let no_linux_rec: bool = true;
        if no_common && no_linux_rec {
            assert_eq!(
                spawn_mic_recorder(&out_wav, &cfg, &models_dir).unwrap_err(),
                ERR_VOICE_FFMPEG_MISSING
            );
            assert_eq!(
                spawn_low_latency_ffmpeg_pcm_stream().unwrap_err(),
                ERR_VOICE_FFMPEG_MISSING
            );
        }
        #[cfg(target_os = "linux")]
        {
            write_unspawnable_script(bin_dir, VOICE_CMD_ARECORD);
            write_unspawnable_script(bin_dir, VOICE_CMD_PARECORD);
        }
        write_fast_fail_script(bin_dir, VOICE_CMD_FFMPEG, "ffmpeg-boom");
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_REC, "#!/bin/sh\nexec sleep 5\n");
        let mut rec_ok: bool = false;
        for _ in 0..8 {
            let (mut rec_child, rec_kind): (Child, u8) =
                spawn_mic_recorder(&out_wav, &cfg, &models_dir).unwrap();
            kill_and_reap(&mut rec_child);
            if rec_kind == VOICE_RECORDER_KIND_SIGINT_WAV {
                rec_ok = true;
                break;
            }
        }
        assert!(rec_ok);
        write_unspawnable_script(bin_dir, VOICE_CMD_FFMPEG);
        let mut pcm_rec: Child = spawn_low_latency_ffmpeg_pcm_stream().unwrap();
        kill_and_reap(&mut pcm_rec);
        write_fast_fail_script(bin_dir, VOICE_CMD_REC, "rec-boom");
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_SOX, "#!/bin/sh\nexec sleep 5\n");
        let (mut sox_child, sox_kind): (Child, u8) =
            spawn_mic_recorder(&out_wav, &cfg, &models_dir).unwrap();
        assert_eq!(sox_kind, VOICE_RECORDER_KIND_SIGINT_WAV);
        kill_and_reap(&mut sox_child);
        let mut pcm_sox: Child = spawn_low_latency_ffmpeg_pcm_stream().unwrap();
        kill_and_reap(&mut pcm_sox);
        write_unspawnable_script(bin_dir, VOICE_CMD_REC);
        write_fast_fail_script(bin_dir, VOICE_CMD_SOX, "sox-boom");
        let pcm_sox_err: String = expect_spawn_err(spawn_low_latency_ffmpeg_pcm_stream);
        assert!(pcm_sox_err.contains("sox: sox-boom"));
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_SHERPA_MIC_OFFLINE,
            "#!/bin/sh\nexec sleep 5\n",
        );
        let mut unk_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig = unk_cfg.set_active_stt_model_id("custom-unknown-stt".to_string());
        let no_model_err: String = expect_spawn_err(|| {
            spawn_mic_recorder(&out_wav, &unk_cfg, &models_dir).map(|(c, _): (Child, u8)| c)
        });
        assert!(no_model_err.contains("microphone capture unavailable"));
        write_unspawnable_script(bin_dir, VOICE_CMD_SOX);
        let pcm_unspawn_err: String = expect_spawn_err(spawn_low_latency_ffmpeg_pcm_stream);
        assert!(!pcm_unspawn_err.is_empty());
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_SENSEVOICE_SMALL, b"sv");
        let _: PathBuf =
            write_model_weight(&models_dir, VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO, b"GGUF");
        let cohere_cfg: VoiceConfig = VoiceConfig::default();
        let cohere_mic_err: String = expect_spawn_err(|| {
            spawn_mic_recorder(&out_wav, &cohere_cfg, &models_dir).map(|(c, _): (Child, u8)| c)
        });
        assert!(cohere_mic_err.contains("microphone capture unavailable"));
        let (mut sm_child, sm_kind): (Child, u8) =
            spawn_mic_recorder(&out_wav, &cfg, &models_dir).unwrap();
        assert_eq!(sm_kind, VOICE_RECORDER_KIND_SHERPA_MIC);
        kill_and_reap(&mut sm_child);
        write_fast_fail_script(bin_dir, VOICE_CMD_SHERPA_MIC_OFFLINE, "sm-boom");
        let sm_fail: String = expect_spawn_err(|| {
            spawn_mic_recorder(&out_wav, &cfg, &models_dir).map(|(c, _): (Child, u8)| c)
        });
        assert!(sm_fail.contains("sm-boom"));
        write_unspawnable_script(bin_dir, VOICE_CMD_SHERPA_MIC_OFFLINE);
        let all_unspawn_err: String = expect_spawn_err(|| {
            spawn_mic_recorder(&out_wav, &cfg, &models_dir).map(|(c, _): (Child, u8)| c)
        });
        assert!(!all_unspawn_err.is_empty());
        #[cfg(target_os = "linux")]
        {
            let _: PathBuf =
                write_exec_script(bin_dir, VOICE_CMD_ARECORD, "#!/bin/sh\nexec sleep 5\n");
            let (mut ar_child, ar_kind): (Child, u8) =
                spawn_mic_recorder(&out_wav, &cfg, &models_dir).unwrap();
            assert_eq!(ar_kind, VOICE_RECORDER_KIND_SIGINT_WAV);
            kill_and_reap(&mut ar_child);
            let mut pcm_ar: Child = spawn_low_latency_ffmpeg_pcm_stream().unwrap();
            kill_and_reap(&mut pcm_ar);
            let _: PathBuf =
                write_exec_script(bin_dir, VOICE_CMD_PARECORD, "#!/bin/sh\nexec sleep 5\n");
            let mut pcm_pa: Child = spawn_low_latency_ffmpeg_pcm_stream().unwrap();
            kill_and_reap(&mut pcm_pa);
        }
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn spawn_ffplay_sink_and_audio_file_playback_cover_platform_paths() {
    run_with_isolated_voice_env("voice-playback-spawn-cov", |root: &Path, bin_dir: &Path| {
        if resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]).is_none() {
            assert_eq!(
                spawn_persistent_ffplay_raw_pcm_sink(16_000).unwrap_err(),
                ERR_VOICE_NO_PLAYER
            );
        }
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_FFPLAY, "#!/bin/sh\nexec sleep 5\n");
        let mut sink_child: Child = spawn_persistent_ffplay_raw_pcm_sink(4_000).unwrap();
        kill_and_reap(&mut sink_child);
        write_unspawnable_script(bin_dir, VOICE_CMD_FFPLAY);
        assert!(spawn_persistent_ffplay_raw_pcm_sink(22_050).is_err());
        let _: Result<(), io::Error> = fs::remove_file(bin_dir.join(VOICE_CMD_FFPLAY));
        let empty_wav: PathBuf = root.join("empty.wav");
        fs::write(&empty_wav, b"").unwrap();
        assert!(
            spawn_audio_file_playback(&empty_wav)
                .unwrap_err()
                .contains(ERR_VOICE_EMPTY_AUDIO_FILE)
        );
        assert!(
            spawn_audio_file_playback(root)
                .unwrap_err()
                .contains(ERR_VOICE_EMPTY_AUDIO_FILE)
        );
        let wav_path: PathBuf = root.join("sound.wav");
        fs::write(&wav_path, sample_valid_wav_bytes()).unwrap();
        #[cfg(target_os = "macos")]
        {
            let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_AFPLAY, "#!/bin/sh\nexit 0\n");
            let mut pb_child: Child = spawn_audio_file_playback(&wav_path).unwrap();
            let _: Result<ExitStatus, io::Error> = pb_child.wait();
            write_unspawnable_script(bin_dir, VOICE_CMD_AFPLAY);
            assert!(spawn_audio_file_playback(&wav_path).is_err());
        }
        #[cfg(target_os = "linux")]
        {
            let no_native: bool =
                resolve_voice_runner_binary(&[VOICE_CMD_PAPLAY, VOICE_CMD_APLAY]).is_none();
            if no_native && resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]).is_none() {
                assert_eq!(
                    spawn_audio_file_playback(&wav_path).unwrap_err(),
                    ERR_VOICE_NO_PLAYER
                );
            }
            if no_native {
                let _: PathBuf =
                    write_exec_script(bin_dir, VOICE_CMD_FFPLAY, "#!/bin/sh\nexit 0\n");
                let mut ff_child: Child = spawn_audio_file_playback(&wav_path).unwrap();
                let _: Result<ExitStatus, io::Error> = ff_child.wait();
                let _: Result<(), io::Error> = fs::remove_file(bin_dir.join(VOICE_CMD_FFPLAY));
            }
            let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_PAPLAY, "#!/bin/sh\nexit 0\n");
            let mut pa_child: Child = spawn_audio_file_playback(&wav_path).unwrap();
            let _: Result<ExitStatus, io::Error> = pa_child.wait();
            let mp3_path: PathBuf = root.join("sound.mp3");
            fs::write(&mp3_path, b"mp3data").unwrap();
            if resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]).is_none() {
                let mut mp3_child: Child = spawn_audio_file_playback(&mp3_path).unwrap();
                let _: Result<ExitStatus, io::Error> = mp3_child.wait();
            }
        }
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn persistent_raw_pcm_player_covers_warm_write_broken_pipe_and_reset() {
    run_with_isolated_voice_env("voice-pcm-player-cov", |_: &Path, bin_dir: &Path| {
        let player: PersistentRawPcmPlayer = PersistentRawPcmPlayer::default();
        assert_eq!(player.sample_rate_hz(), VOICE_DEFAULT_RAW_PCM_RATE);
        assert!(!player.is_playing());
        assert!(player.write_pcm(16_000, &[]).is_ok());
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_FFPLAY,
            "#!/bin/sh\nexec cat >/dev/null\n",
        );
        player.ensure_warm(24_000).unwrap();
        assert_eq!(player.sample_rate_hz(), 24_000);
        player.ensure_warm(24_000).unwrap();
        let pcm_half_sec: Vec<u8> = vec![0u8; 16_000];
        player.write_pcm(16_000, &pcm_half_sec).unwrap();
        assert_eq!(player.sample_rate_hz(), 16_000);
        assert!(player.is_playing());
        player.write_pcm(16_000, &pcm_half_sec).unwrap();
        player.kill_and_reset();
        assert!(!player.is_playing());
        let mut dead_in: Child = spawn_closed_stdin_sleeper();
        let dead_pipe: Option<ChildStdin> = dead_in.stdin.take();
        {
            let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> =
                safe_rwlock_write(&player.inner);
            guard.child = Some(dead_in);
            guard.stdin = dead_pipe;
            guard.sample_rate_hz = 16_000;
        }
        let small_pcm: [u8; 64] = [0u8; 64];
        player.write_pcm(16_000, &small_pcm).unwrap();
        let _: PathBuf =
            write_exec_script(bin_dir, VOICE_CMD_FFPLAY, "#!/bin/sh\nexec 0<&-\nexit 0\n");
        let mut dead_in_two: Child = spawn_closed_stdin_sleeper();
        let dead_pipe_two: Option<ChildStdin> = dead_in_two.stdin.take();
        player.kill_and_reset();
        {
            let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> =
                safe_rwlock_write(&player.inner);
            guard.child = Some(dead_in_two);
            guard.stdin = dead_pipe_two;
            guard.sample_rate_hz = 16_000;
        }
        let big_pcm: Vec<u8> = vec![0u8; 512 * 1024];
        assert!(player.write_pcm(16_000, &big_pcm).is_err());
        player.kill_and_reset();
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn persistent_piper_daemon_covers_resolve_warm_pump_send_and_broken_pipe() {
    run_with_isolated_voice_env("voice-piper-daemon-cov", |root: &Path, bin_dir: &Path| {
        let daemon: PersistentPiperDaemon = PersistentPiperDaemon::default();
        assert_eq!(daemon.sample_rate_hz(), VOICE_DEFAULT_RAW_PCM_RATE);
        assert!(daemon.send_sentence("   ").is_ok());
        assert_eq!(
            daemon.send_sentence("hi").unwrap_err(),
            ERR_VOICE_PIPER_UNAVAILABLE
        );
        let models_dir: PathBuf = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();
        let mut piper_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            piper_cfg.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_EN.to_string());
        assert!(PersistentPiperDaemon::resolve_streamable_model(&piper_cfg, &models_dir).is_none());
        let weight: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_PIPER_EN, b"stub");
        let sink: PersistentRawPcmPlayer = PersistentRawPcmPlayer::default();
        if resolve_voice_runner_binary(&[VOICE_CMD_PIPER]).is_none() {
            assert_eq!(
                daemon.ensure_warm(&weight, 1.0, sink.clone()).unwrap_err(),
                ERR_VOICE_PIPER_UNAVAILABLE
            );
        }
        write_unspawnable_script(bin_dir, VOICE_CMD_PIPER);
        assert!(daemon.ensure_warm(&weight, 1.0, sink.clone()).is_err());
        if resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]).is_none() {
            assert!(
                PersistentPiperDaemon::resolve_streamable_model(&piper_cfg, &models_dir).is_none()
            );
        }
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_FFPLAY,
            "#!/bin/sh\nexec cat >/dev/null\n",
        );
        let _: PathBuf = write_exec_script(
            bin_dir,
            VOICE_CMD_PIPER,
            "#!/bin/sh\nwhile IFS= read -r _; do printf 'ABCD'; done\n",
        );
        assert_eq!(
            PersistentPiperDaemon::resolve_streamable_model(&piper_cfg, &models_dir),
            Some(weight.clone())
        );
        sink.ensure_warm(VOICE_DEFAULT_RAW_PCM_RATE).unwrap();
        daemon.ensure_warm(&weight, 1.0, sink.clone()).unwrap();
        daemon.ensure_warm(&weight, 1.0, sink.clone()).unwrap();
        daemon.send_sentence("hello   world").unwrap();
        sleep(Duration::from_millis(60));
        daemon.ensure_warm(&weight, 1.5, sink.clone()).unwrap();
        daemon.kill_and_reset();
        sleep(Duration::from_millis(40));
        sink.kill_and_reset();
        let mut dead_in: Child = spawn_closed_stdin_sleeper();
        let dead_pipe: Option<ChildStdin> = dead_in.stdin.take();
        {
            let mut guard: RwLockWriteGuard<'_, PersistentPiperDaemonInner> =
                safe_rwlock_write(&daemon.inner);
            guard.child = Some(dead_in);
            guard.stdin = dead_pipe;
        }
        assert_eq!(
            daemon.send_sentence("broken").unwrap_err(),
            ERR_VOICE_PIPER_UNAVAILABLE
        );
        daemon.kill_and_reset();
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn sherpa_capi_discovery_stt_loader_and_table_error_paths() {
    run_with_isolated_voice_env("voice-sherpa-ffi-cov", |root: &Path, bin_dir: &Path| {
        let lib_name: &str = VOICE_SHERPA_CAPI_LIB_NAMES[0];
        let missing_dir: PathBuf = root.join("missing");
        let no_sys_sherpa: bool = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_TTS]).is_none();
        if no_sys_sherpa {
            assert!(resolve_sherpa_capi_library_in_dir(&missing_dir).is_none());
        }
        let sibling_root: PathBuf = root.join("sibling");
        let sibling_bin: PathBuf = sibling_root.join("pkg").join("bin");
        fs::create_dir_all(&sibling_bin).unwrap();
        fs::write(sibling_bin.join(VOICE_CMD_SHERPA_TTS), b"bin").unwrap();
        let sibling_lib: PathBuf = sibling_bin.join(lib_name);
        fs::write(&sibling_lib, b"lib").unwrap();
        assert_eq!(
            resolve_sherpa_capi_library_in_dir(&sibling_root),
            Some(sibling_lib)
        );
        let deep_root: PathBuf = root.join("deep");
        let deep_nested: PathBuf = deep_root
            .join("a")
            .join("b")
            .join("c")
            .join("d")
            .join("e")
            .join("f");
        fs::create_dir_all(&deep_nested).unwrap();
        fs::write(deep_root.join("other.txt"), b"x").unwrap();
        fs::write(deep_nested.join(lib_name), b"too-deep").unwrap();
        let _: Result<(), io::Error> = symlink(
            deep_root.join("dangling_target"),
            deep_root.join("dangling_link"),
        );
        if no_sys_sherpa {
            assert!(resolve_sherpa_capi_library_in_dir(&deep_root).is_none());
        }
        let rec_root: PathBuf = root.join("rec");
        let rec_sub: PathBuf = rec_root.join("sub").join("nested");
        fs::create_dir_all(&rec_sub).unwrap();
        let rec_lib: PathBuf = rec_sub.join(lib_name);
        fs::write(&rec_lib, b"lib").unwrap();
        if no_sys_sherpa {
            assert_eq!(resolve_sherpa_capi_library_in_dir(&rec_root), Some(rec_lib));
        }
        unsafe {
            env::set_var(VOICE_ENV_NATIVE_LIB_DIR, "   ");
        }
        if no_sys_sherpa {
            assert!(resolve_sherpa_capi_library().is_none());
            assert!(load_sherpa_capi_stt_library().is_err());
        }
        let empty_native: PathBuf = root.join("empty_native");
        fs::create_dir_all(&empty_native).unwrap();
        unsafe {
            env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &empty_native);
        }
        if no_sys_sherpa {
            assert!(resolve_sherpa_capi_library().is_none());
        }
        let default_lib: PathBuf = bin_dir.join("pkg").join("lib").join(lib_name);
        fs::create_dir_all(default_lib.parent().unwrap()).unwrap();
        fs::write(&default_lib, b"default-lib").unwrap();
        unsafe {
            env::remove_var(VOICE_ENV_NATIVE_LIB_DIR);
        }
        if no_sys_sherpa {
            assert_eq!(resolve_sherpa_capi_library(), Some(default_lib));
        }
        let bad_native: PathBuf = root.join("bad_native");
        fs::create_dir_all(bad_native.join("subdir")).unwrap();
        fs::write(bad_native.join("readme.txt"), b"txt").unwrap();
        let ort_ext: &str = if cfg!(target_os = "macos") {
            VOICE_EXT_DYLIB
        } else {
            VOICE_EXT_SO
        };
        let ort_name: String = format!("{VOICE_ORT_LIB_PREFIX}{ort_ext}");
        fs::write(bad_native.join(&ort_name), b"bad-ort").unwrap();
        fs::write(bad_native.join(lib_name), b"bad-capi").unwrap();
        unsafe {
            env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &bad_native);
        }
        assert!(load_sherpa_capi_stt_library().is_err());
        let src_dir: PathBuf = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        let empty_stub_dir: PathBuf = root.join("empty_stub");
        fs::create_dir_all(&empty_stub_dir).unwrap();
        let ort_ok: bool = compile_stub_shared_lib(
            &src_dir,
            "ort.c",
            &empty_stub_dir.join(&ort_name),
            "int euv_cov_ort_stub(void) { return 0; }\n",
        );
        let capi_empty_ok: bool = compile_stub_shared_lib(
            &src_dir,
            "empty.c",
            &empty_stub_dir.join(lib_name),
            "int euv_cov_empty_stub(void) { return 0; }\n",
        );
        if ort_ok && capi_empty_ok {
            unsafe {
                env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &empty_stub_dir);
            }
            let sym_err: String = load_sherpa_capi_stt_library().err().unwrap_or_default();
            assert!(sym_err.contains("dlsym missing symbol"));
        }
        let wav_path: PathBuf = root.join("stt.wav");
        fs::write(&wav_path, sample_valid_wav_bytes()).unwrap();
        let model_dir: PathBuf = root.join("models").join(VOICE_MODEL_ID_SENSEVOICE_SMALL);
        fs::create_dir_all(&model_dir).unwrap();
        let model_path: PathBuf = model_dir.join(VOICE_FILE_SENSEVOICE_SMALL);
        fs::write(&model_path, b"sv").unwrap();
        let mut cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            cfg.set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string());
        let table: SherpaCapiSttLibrary = build_minimal_stt_table();
        let no_wav_err: String = run_sherpa_capi_stt_with_table(
            &table,
            &root.join("missing.wav"),
            &model_path,
            &model_dir,
            &cfg,
            Instant::now(),
        )
        .unwrap_err();
        assert!(no_wav_err.contains("read wav for in-process STT failed"));
        let no_tok_err: String = run_sherpa_capi_stt_with_table(
            &table,
            &wav_path,
            &model_path,
            &model_dir,
            &cfg,
            Instant::now(),
        )
        .unwrap_err();
        assert_eq!(no_tok_err, ERR_VOICE_SHERPA_STT_NULL_HANDLE);
        fs::write(model_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"_ 0\n").unwrap();
        let nul_path: &Path = Path::new(OsStr::from_bytes(b"/tmp/model\0.onnx"));
        let nul_err: String = run_sherpa_capi_stt_with_table(
            &table,
            &wav_path,
            nul_path,
            &model_dir,
            &cfg,
            Instant::now(),
        )
        .unwrap_err();
        assert!(nul_err.contains("interior NUL"));
        let stt_stub_dir: PathBuf = root.join("stt_stub");
        fs::create_dir_all(&stt_stub_dir).unwrap();
        let stt_c_src: &str = concat!(
            "#include <stdlib.h>\n",
            "#include <string.h>\n",
            "struct EuvSttRes { const char *t; const float *ts; int n; const char *tok; const char *const *ta; const char *j; const char *l; const char *e; const char *ev; };\n",
            "static int euv_stt_obj = 1;\n",
            "static struct EuvSttRes euv_stt_res = { \"capi ok\", 0, 0, 0, 0, 0, 0, 0, 0 };\n",
            "void *SherpaOnnxCreateOfflineRecognizer(const void *c) { (void)c; const char *m = getenv(\"EUV_TEST_SHERPA_STT\"); return (m && strcmp(m, \"ok\") == 0) ? (void *)&euv_stt_obj : 0; }\n",
            "void SherpaOnnxDestroyOfflineRecognizer(const void *r) { (void)r; }\n",
            "void *SherpaOnnxCreateOfflineStream(const void *r) { (void)r; return (void *)&euv_stt_obj; }\n",
            "void SherpaOnnxDestroyOfflineStream(const void *s) { (void)s; }\n",
            "void SherpaOnnxAcceptWaveformOffline(const void *s, int r, const float *p, int n) { (void)s; (void)r; (void)p; (void)n; }\n",
            "void SherpaOnnxDecodeOfflineStream(const void *r, const void *s) { (void)r; (void)s; }\n",
            "const void *SherpaOnnxGetOfflineStreamResult(const void *s) { (void)s; return (const void *)&euv_stt_res; }\n",
            "void SherpaOnnxDestroyOfflineRecognizerResult(const void *r) { (void)r; }\n"
        );
        if compile_stub_shared_lib(&src_dir, "stt.c", &stt_stub_dir.join(lib_name), stt_c_src) {
            unsafe {
                env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &stt_stub_dir);
            }
            let null_rec: String = transcribe_sherpa_capi_sensevoice(
                &wav_path,
                &model_path,
                &model_dir,
                &cfg,
                Instant::now(),
            )
            .unwrap_err();
            assert_eq!(null_rec, ERR_VOICE_SHERPA_STT_NULL_HANDLE);
            unsafe {
                env::set_var("EUV_TEST_SHERPA_STT", "ok");
            }
            let sv_spec: Option<BuiltInVoiceModelSpec> =
                find_voice_model_spec(VOICE_MODEL_ID_SENSEVOICE_SMALL);
            let ok_rec: VoiceTranscriptionResult = transcribe_local_onnx(
                &wav_path,
                &cfg,
                sv_spec.as_ref(),
                &root.join("models"),
                Instant::now(),
                None,
                None,
            )
            .unwrap();
            assert_eq!(ok_rec.get_text().as_str(), "capi ok");
            assert_eq!(
                ok_rec.get_backend_label().as_str(),
                VOICE_BACKEND_LOCAL_SHERPA_CAPI_STT
            );
        }
    });
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
#[test]
fn z_warm_sherpa_capi_covers_model_validation_and_stub_lifecycle() {
    let dir_check: PathBuf = make_temp_dir("voice-warm-check");
    let cfg_default: VoiceConfig = VoiceConfig::default();
    let empty_err: String =
        synthesize_warm_sherpa_pcm("   ", &cfg_default, &dir_check).unwrap_err();
    assert_eq!(empty_err, ERR_VOICE_EMPTY_TEXT);
    let weight_as_dir: PathBuf = dir_check
        .join(VOICE_MODEL_ID_BREEZE2_TW)
        .join(VOICE_FILE_BREEZE2_MODEL);
    fs::create_dir_all(&weight_as_dir).unwrap();
    assert!(build_warm_sherpa_model_spec(&cfg_default, &dir_check).is_none());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir_check);
    let has_real_sherpa: bool = {
        let _probe_guard: MutexGuard<'static, ()> = lock_voice_cov_env();
        resolve_sherpa_capi_library().is_some()
    };
    if has_real_sherpa {
        let _guard: MutexGuard<'static, ()> = lock_voice_cov_env();
        let root: PathBuf = make_temp_dir("voice-warm-real");
        let models_dir: PathBuf = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();
        let big_weight: Vec<u8> = vec![0u8; VOICE_MIN_REAL_ONNX_BYTES as usize];
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_BREEZE2_TW, &big_weight);
        let punct_err: String =
            synthesize_warm_sherpa_pcm("「」", &cfg_default, &models_dir).unwrap_err();
        assert_eq!(punct_err, ERR_VOICE_EMPTY_TEXT);
        let outcome: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
            assert_missing_sherpa_sidecars(&models_dir);
        }));
        let _: Result<(), io::Error> = fs::remove_dir_all(&root);
        assert!(outcome.is_ok(), "real sherpa sidecar validation panicked");
        return;
    }
    run_with_isolated_voice_env("voice-warm-stub", |root: &Path, _: &Path| {
        let models_dir: PathBuf = root.join("models");
        fs::create_dir_all(&models_dir).unwrap();
        let big_weight: Vec<u8> = vec![0u8; VOICE_MIN_REAL_ONNX_BYTES as usize];
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_BREEZE2_TW, &big_weight);
        let punct_err: String =
            synthesize_warm_sherpa_pcm("「」", &cfg_default, &models_dir).unwrap_err();
        assert_eq!(punct_err, ERR_VOICE_EMPTY_TEXT);
        if resolve_sherpa_capi_library().is_none() {
            assert_eq!(
                warmup_warm_sherpa_tts(&cfg_default, &models_dir).unwrap_err(),
                ERR_VOICE_WARM_SHERPA_UNAVAILABLE
            );
        }
        let src_dir: PathBuf = root.join("src");
        let stub_dir: PathBuf = root.join("tts_stub");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&stub_dir).unwrap();
        let lib_name: &str = VOICE_SHERPA_CAPI_LIB_NAMES[0];
        let tts_c_src: &str = concat!(
            "#include <stdlib.h>\n",
            "#include <string.h>\n",
            "struct EuvAudio { const float *s; int n; int sr; };\n",
            "static int euv_slots[8];\n",
            "static int euv_idx = 0;\n",
            "static float euv_pcm[4] = { 0.25f, -0.25f, 0.25f, -0.25f };\n",
            "static struct EuvAudio euv_ok = { euv_pcm, 4, 16000 };\n",
            "static struct EuvAudio euv_bad = { euv_pcm, 0, 16000 };\n",
            "void *SherpaOnnxCreateOfflineTts(const void *c) { (void)c; const char *m = getenv(\"EUV_TEST_SHERPA_MODE\"); if (!m || strcmp(m, \"ok\") != 0) return 0; euv_idx = (euv_idx + 1) % 8; return (void *)&euv_slots[euv_idx]; }\n",
            "void SherpaOnnxDestroyOfflineTts(const void *t) { (void)t; }\n",
            "const void *SherpaOnnxOfflineTtsGenerate(const void *t, const char *txt, int sid, float spd) { (void)t; (void)sid; (void)spd; if (!txt || strcmp(txt, \"null\") == 0) return 0; if (strcmp(txt, \"bad\") == 0) return (const void *)&euv_bad; return (const void *)&euv_ok; }\n",
            "void SherpaOnnxDestroyOfflineTtsGeneratedAudio(const void *a) { (void)a; }\n"
        );
        if !compile_stub_shared_lib(&src_dir, "tts.c", &stub_dir.join(lib_name), tts_c_src) {
            return;
        }
        unsafe {
            env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &stub_dir);
        }
        assert_missing_sherpa_sidecars(&models_dir);
        let piper_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_PIPER_ZH);
        let _: PathBuf = write_model_weight(&models_dir, VOICE_MODEL_ID_PIPER_ZH, &big_weight);
        fs::write(piper_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"_ 0\n").unwrap();
        let mut piper_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            piper_cfg.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_ZH.to_string());
        let null_err: String = warmup_warm_sherpa_tts(&piper_cfg, &models_dir).unwrap_err();
        assert!(null_err.contains("returned null"));
        unsafe {
            env::set_var("EUV_TEST_SHERPA_MODE", "ok");
        }
        warmup_warm_sherpa_tts(&piper_cfg, &models_dir).unwrap();
        let matcha_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_MATCHA_ZH_EN);
        fs::write(matcha_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"_ 0\n").unwrap();
        fs::write(matcha_dir.join(VOICE_ASSET_LEXICON_TXT), b"a b\n").unwrap();
        fs::create_dir_all(matcha_dir.join(VOICE_ASSET_ESPEAK_DATA)).unwrap();
        fs::create_dir_all(matcha_dir.join(VOICE_ASSET_DICT_DIR)).unwrap();
        let mut matcha_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            matcha_cfg.set_active_tts_model_id(VOICE_MODEL_ID_MATCHA_ZH_EN.to_string());
        warmup_warm_sherpa_tts(&matcha_cfg, &models_dir).unwrap();
        warmup_warm_sherpa_tts(&matcha_cfg, &models_dir).unwrap();
        let kokoro_dir: PathBuf = models_dir.join(VOICE_MODEL_ID_KOKORO_V1);
        fs::write(kokoro_dir.join(VOICE_SHERPA_ARG_TOKENS_FILE), b"_ 0\n").unwrap();
        fs::write(kokoro_dir.join(VOICE_ASSET_LEXICON_US_EN), b"e\n").unwrap();
        fs::write(kokoro_dir.join(VOICE_ASSET_LEXICON_ZH), b"z\n").unwrap();
        fs::create_dir_all(kokoro_dir.join(VOICE_ASSET_ESPEAK_DATA)).unwrap();
        fs::create_dir_all(kokoro_dir.join(VOICE_ASSET_DICT_DIR)).unwrap();
        let mut kokoro_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            kokoro_cfg.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string());
        warmup_warm_sherpa_tts(&kokoro_cfg, &models_dir).unwrap();
        let nul_txt_err: String =
            synthesize_warm_sherpa_pcm("hello\0world", &kokoro_cfg, &models_dir).unwrap_err();
        assert!(nul_txt_err.contains("NUL"));
        let null_audio_err: String =
            synthesize_warm_sherpa_pcm("null", &kokoro_cfg, &models_dir).unwrap_err();
        assert_eq!(null_audio_err, ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO);
        let bad_audio_err: String =
            synthesize_warm_sherpa_pcm("bad", &kokoro_cfg, &models_dir).unwrap_err();
        assert_eq!(bad_audio_err, ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO);
        let pcm_out: WarmSherpaPcmOutput =
            synthesize_warm_sherpa_pcm("hello", &kokoro_cfg, &models_dir).unwrap();
        assert_eq!(pcm_out.get_sample_rate_hz(), 16_000);
        assert!(pcm_out.get_cache_hit());
        let (sr, pcm, _): (u32, Vec<u8>, u64) =
            synthesize_to_pcm_in_dir_with_fallback("hello", &kokoro_cfg, &models_dir, None, None)
                .unwrap();
        assert_eq!(sr, 16_000);
        assert_eq!(pcm.len(), 8);
        let write_err: String = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &kokoro_cfg,
            &models_dir,
            root,
            None,
            None,
        )
        .unwrap_err();
        assert!(write_err.contains("write synthesized wav failed"));
        let wav_out: PathBuf = root.join("warm.wav");
        let wav_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &kokoro_cfg,
            &models_dir,
            &wav_out,
            None,
            None,
        )
        .unwrap();
        assert_eq!(
            wav_res.get_backend_label().as_str(),
            VOICE_BACKEND_WARM_SHERPA_CAPI
        );
    });
}

#[test]
fn avfoundation_candidates_ranking_and_retry_helpers_cover_all_cases() {
    let empty_listing: &str = "[AVFoundation indev @ 0x1] AVFoundation video devices:\n[AVFoundation indev @ 0x1] [0] FaceTime HD\n[AVFoundation indev @ 0x1] AVFoundation audio devices:\n[in#0 @ 0x1] Error opening input: Input/output error\n[AVFoundation indev @ 0x1] [0] Ignored After Error";
    let (saw_empty, empty_list): (bool, Vec<String>) =
        parse_avfoundation_audio_device_candidates(empty_listing);
    assert!(saw_empty);
    assert!(empty_list.is_empty());
    assert!(build_macos_avfoundation_candidates(Some(":0"), &empty_list).is_empty());
    let (saw_none, none_list): (bool, Vec<String>) =
        parse_avfoundation_audio_device_candidates("ffmpeg generic failure");
    assert!(!saw_none);
    assert!(none_list.is_empty());
    let mixed_listing: &str = "[AVFoundation indev @ 0x1] AVFoundation audio devices:\n[0] BlackHole 2ch\n[1] iPhone Microphone\n[2] Studio Audio Interface\n[3] MacBook Pro Microphone\n[3] MacBook Pro Microphone\n[AVFoundation indev @ 0x1] AVFoundation video devices:\n[9] Capture screen 0";
    let (saw_mixed, ranked): (bool, Vec<String>) =
        parse_avfoundation_audio_device_candidates(mixed_listing);
    assert!(saw_mixed);
    assert_eq!(
        ranked,
        vec![
            ":3".to_string(),
            ":2".to_string(),
            ":0".to_string(),
            ":1".to_string(),
        ]
    );
    let tied_listing: &str =
        "AVFoundation audio devices:\n[2] USB Audio Interface\n[3] MacBook Pro Microphone";
    assert_eq!(
        parse_avfoundation_audio_device_candidates(tied_listing),
        (true, vec![":2".to_string(), ":3".to_string()])
    );
    assert_eq!(
        build_macos_avfoundation_candidates(None, &ranked),
        vec![
            VOICE_FFMPEG_INPUT_MACOS_DEFAULT.to_string(),
            ":3".to_string(),
            ":2".to_string(),
            ":0".to_string(),
            ":1".to_string(),
        ]
    );
    assert_eq!(
        build_macos_avfoundation_candidates(Some("2"), &ranked),
        vec![
            ":2".to_string(),
            VOICE_FFMPEG_INPUT_MACOS_DEFAULT.to_string(),
            ":3".to_string(),
            ":0".to_string(),
            ":1".to_string(),
        ]
    );
    assert_eq!(
        build_macos_avfoundation_candidates(Some(":99"), &ranked),
        vec![
            VOICE_FFMPEG_INPUT_MACOS_DEFAULT.to_string(),
            ":3".to_string(),
            ":2".to_string(),
            ":0".to_string(),
            ":1".to_string(),
        ]
    );
    assert!(is_avfoundation_retryable_input_error(
        "[AVFoundation indev] Invalid audio device index"
    ));
    assert!(is_avfoundation_retryable_input_error(
        "Error opening input: Input/output error"
    ));
    assert!(is_avfoundation_retryable_input_error("device not found"));
    assert!(is_avfoundation_retryable_input_error(
        "cannot open audio stream"
    ));
    assert!(is_avfoundation_retryable_input_error(
        "exited immediately with status 1"
    ));
    assert!(!is_avfoundation_retryable_input_error(
        "unsupported codec xyz"
    ));
    assert_eq!(
        format_macos_avfoundation_failure(""),
        ERR_VOICE_MACOS_NO_MIC
    );
    assert_eq!(
        format_macos_avfoundation_failure(ERR_VOICE_MACOS_NO_MIC),
        ERR_VOICE_MACOS_NO_MIC
    );
    let formatted: String = format_macos_avfoundation_failure("probe timed out");
    assert!(formatted.starts_with(ERR_VOICE_MACOS_NO_MIC));
    assert!(formatted.contains("probe timed out"));
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
#[test]
fn spawn_macos_avfoundation_ffmpeg_probes_ranks_retries_and_avoids_stale_zero() {
    run_with_isolated_voice_env("voice-macos-avf", |root: &Path, bin_dir: &Path| {
        let out_wav: PathBuf = root.join("capture.wav");
        let stale_marker: PathBuf = root.join("stale_zero_called");
        let empty_script: String = format!(
            "#!/bin/sh\ncase \" $* \" in\n  *\" -list_devices \"*)\n    printf '[AVFoundation indev] AVFoundation video devices:\\n[0] Cam\\n[AVFoundation indev] AVFoundation audio devices:\\n[in#0] Error opening input: Input/output error\\n' >&2\n    exit 1\n    ;;\nesac\nsel=''\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"-i\" ]; then sel=\"$2\"; fi\n  shift\ndone\nif [ \"$sel\" = \":0\" ]; then touch '{}'; fi\nexit 1\n",
            stale_marker.display()
        );
        let ffmpeg_bin: PathBuf = write_exec_script(bin_dir, VOICE_CMD_FFMPEG, &empty_script);
        let empty_wav_err: String =
            spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, None, Some(&out_wav)).unwrap_err();
        assert!(empty_wav_err.starts_with(ERR_VOICE_MACOS_NO_MIC));
        assert!(!stale_marker.exists());
        let empty_pref_err: String =
            spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, Some(":0"), None).unwrap_err();
        assert!(empty_pref_err.starts_with(ERR_VOICE_MACOS_NO_MIC));
        assert!(!stale_marker.exists());
        let log_path: PathBuf = root.join("invocations.log");
        let retry_script: String = format!(
            "#!/bin/sh\ncase \" $* \" in\n  *\" -list_devices \"*)\n    printf '[AVFoundation indev] AVFoundation audio devices:\\n[0] BlackHole 2ch\\n[1] iPhone Microphone\\n[2] MacBook Pro Microphone\\n' >&2\n    exit 1\n    ;;\nesac\nsel=''\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"-i\" ]; then sel=\"$2\"; fi\n  shift\ndone\nprintf '%s\\n' \"$sel\" >> '{}'\nif [ \"$sel\" = \":default\" ]; then\n  printf '[AVFoundation indev] Invalid audio device index\\n' >&2\n  exit 1\nfi\nexec sleep 5\n",
            log_path.display()
        );
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_FFMPEG, &retry_script);
        let mut child_retry: Child =
            spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, Some(":9"), None).unwrap();
        kill_and_reap(&mut child_retry);
        let retry_log: String = fs::read_to_string(&log_path).unwrap();
        let retry_lines: Vec<&str> = retry_log.lines().collect();
        assert_eq!(retry_lines, vec![":default", ":2"]);
        fs::write(&log_path, b"").unwrap();
        let mut child_pref: Child =
            spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, Some("0"), Some(&out_wav)).unwrap();
        kill_and_reap(&mut child_pref);
        let pref_log: String = fs::read_to_string(&log_path).unwrap();
        let pref_lines: Vec<&str> = pref_log.lines().collect();
        assert_eq!(pref_lines, vec![":0"]);
        fs::write(&log_path, b"").unwrap();
        let fail_all_script: String = format!(
            "#!/bin/sh\ncase \" $* \" in\n  *\" -list_devices \"*)\n    printf '[AVFoundation indev] AVFoundation audio devices:\\n[0] BlackHole 2ch\\n[1] iPhone Microphone\\n[2] MacBook Pro Microphone\\n' >&2\n    exit 1\n    ;;\nesac\nsel=''\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"-i\" ]; then sel=\"$2\"; fi\n  shift\ndone\nprintf '%s\\n' \"$sel\" >> '{}'\nprintf 'Error opening input: Input/output error\\n' >&2\nexit 1\n",
            log_path.display()
        );
        let _: PathBuf = write_exec_script(bin_dir, VOICE_CMD_FFMPEG, &fail_all_script);
        let all_fail_err: String =
            spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, None, None).unwrap_err();
        assert!(all_fail_err.starts_with(ERR_VOICE_MACOS_NO_MIC));
        assert!(all_fail_err.contains("Input/output error"));
        let all_fail_log: String = fs::read_to_string(&log_path).unwrap();
        let all_fail_lines: Vec<&str> = all_fail_log.lines().collect();
        assert_eq!(all_fail_lines, vec![":default", ":2", ":0", ":1"]);
    });
}
