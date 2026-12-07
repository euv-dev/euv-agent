use super::*;

#[test]
fn builtin_voice_catalog_contains_unique_tts_and_stt_models() {
    let catalog: Vec<BuiltInVoiceModelSpec> = builtin_voice_model_catalog();
    assert!(catalog.len() >= 9);
    let mut seen: HashSet<String> = HashSet::new();
    let mut tts_count: usize = 0;
    let mut stt_count: usize = 0;
    let mut os_tts_builtin: usize = 0;
    let mut os_stt_builtin: usize = 0;
    for spec in catalog.iter() {
        assert!(seen.insert(spec.get_id().clone()));
        assert!(!spec.get_name().is_empty());
        assert!(!spec.get_description().is_empty());
        assert!(!spec.get_languages().is_empty());
        match spec.get_kind() {
            VoiceModelKind::Tts => {
                tts_count += 1;
                if spec.get_is_os_builtin() {
                    os_tts_builtin += 1;
                }
            }
            VoiceModelKind::Stt => {
                stt_count += 1;
                if spec.get_is_os_builtin() {
                    os_stt_builtin += 1;
                }
            }
        }
    }
    assert!(tts_count >= 4);
    assert!(stt_count >= 5);
    assert!(os_tts_builtin >= 2);
    assert!(os_stt_builtin >= 1);
    assert!(find_voice_model_spec(VOICE_MODEL_ID_OS_TTS_ZH).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_APPLE_STT).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_WHISPER_TINY).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_KOKORO_82M).is_some());
    let dir: PathBuf = make_temp_dir("voice-models");
    let before: Vec<String> = list_installed_voice_models(&dir);
    assert!(before.contains(&VOICE_MODEL_ID_OS_TTS_ZH.to_string()));
    assert!(before.contains(&VOICE_MODEL_ID_APPLE_STT.to_string()));
    assert!(!before.contains(&VOICE_MODEL_ID_WHISPER_TINY.to_string()));
    let tiny_spec: BuiltInVoiceModelSpec =
        find_voice_model_spec(VOICE_MODEL_ID_WHISPER_TINY).unwrap();
    fs::write(dir.join(tiny_spec.get_filename()), b"ggml-stub").unwrap();
    let after: Vec<String> = list_installed_voice_models(&dir);
    assert!(after.contains(&VOICE_MODEL_ID_WHISPER_TINY.to_string()));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_config_persists_atomically_and_sanitizes_bounds() {
    let dir: PathBuf = make_temp_dir("voice-cfg");
    let cfg_path: PathBuf = dir.join(VOICE_CONFIG_FILE_NAME);
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_OS_TTS_EN.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_WHISPER_BASE.to_string())
        .set_tts_voice_name(VOICE_DEFAULT_EN_VOICE.to_string())
        .set_tts_rate(3.75)
        .set_stt_language("en-US".to_string())
        .set_auto_speak_replies(true)
        .set_auto_submit_dictation(true);
    save_voice_config(&cfg_path, &cfg).unwrap();
    let loaded: VoiceConfig = load_voice_config(&cfg_path);
    assert_eq!(
        loaded.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_OS_TTS_EN
    );
    assert_eq!(
        loaded.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_WHISPER_BASE
    );
    assert_eq!(loaded.get_tts_voice_name().as_str(), VOICE_DEFAULT_EN_VOICE);
    assert!((loaded.get_tts_rate() - VOICE_TTS_RATE_MAX).abs() < f32::EPSILON);
    assert!(loaded.get_auto_speak_replies());
    assert!(loaded.get_auto_submit_dictation());
    let handle: VoiceEngineHandle = VoiceEngineHandle::new(loaded.clone(), dir.clone());
    let snap: VoiceEngineStatus = handle.status();
    assert!(!snap.get_is_speaking());
    assert!(!snap.get_is_recording());
    assert_eq!(
        snap.get_active_tts_model().as_str(),
        VOICE_MODEL_ID_OS_TTS_EN
    );
    assert_eq!(
        snap.get_active_stt_model().as_str(),
        VOICE_MODEL_ID_WHISPER_BASE
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn openai_tts_payload_and_stt_multipart_builders_produce_valid_wire_bodies() {
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_tts_voice_name("nova".to_string())
        .set_tts_rate(1.25)
        .set_api_tts_model("tts-1-hd".to_string());
    let payload: Value = build_openai_tts_payload(&cfg, "hello voice", true);
    assert_eq!(payload["model"], Value::String("tts-1-hd".to_string()));
    assert_eq!(payload["input"], Value::String("hello voice".to_string()));
    assert_eq!(payload["voice"], Value::String("nova".to_string()));
    assert_eq!(payload["response_format"], Value::String("wav".to_string()));
    assert!((payload["speed"].as_f64().unwrap() - 1.25).abs() < 1e-6);
    let raw_audio: &[u8] = b"RIFF\x24\x00\x00\x00WAVE";
    let body_zh: Vec<u8> = build_openai_stt_multipart_body(
        "test-boundary-1",
        raw_audio,
        "clip.wav",
        "whisper-1",
        "zh-CN",
    );
    let body_zh_str: String = String::from_utf8_lossy(&body_zh).into_owned();
    assert!(body_zh_str.contains("--test-boundary-1\r\n"));
    assert!(body_zh_str.contains("name=\"model\"\r\n\r\nwhisper-1\r\n"));
    assert!(body_zh_str.contains("name=\"language\"\r\n\r\nzh\r\n"));
    assert!(body_zh_str.contains("name=\"file\"; filename=\"clip.wav\""));
    assert!(body_zh_str.contains("RIFF"));
    assert!(body_zh_str.ends_with("--test-boundary-1--\r\n"));
    let body_auto: Vec<u8> = build_openai_stt_multipart_body(
        "test-boundary-2",
        raw_audio,
        "clip.wav",
        "whisper-1",
        "auto",
    );
    let body_auto_str: String = String::from_utf8_lossy(&body_auto).into_owned();
    assert!(!body_auto_str.contains("name=\"language\""));
    assert!(text_contains_cjk("你好世界"));
    assert!(!text_contains_cjk("Hello world 123"));
    assert_eq!(tts_rate_to_macos_wpm(1.0), 180);
    assert_eq!(tts_rate_to_macos_wpm(0.5), 90);
    assert_eq!(tts_rate_to_macos_wpm(2.0), 360);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_builtin_tts_synthesizes_valid_riff_wav_and_lists_os_voices() {
    let voices: Vec<String> = list_os_voices();
    assert!(!voices.is_empty());
    let dir: PathBuf = make_temp_dir("voice-wav");
    let wav_path: PathBuf = dir.join("sample.wav");
    let cfg: VoiceConfig = VoiceConfig::default().sanitized();
    let res: VoiceSynthesisResult =
        synthesize_to_wav("Hello from euv agent", &cfg, &wav_path).unwrap();
    assert_eq!(res.get_model_id().as_str(), VOICE_MODEL_ID_OS_TTS_ZH);
    assert!(!res.get_playing());
    let bytes: Vec<u8> = fs::read(&wav_path).unwrap();
    assert!(bytes.len() > 128);
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
