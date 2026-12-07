use super::*;

#[test]
fn open_source_voice_catalog_has_zero_os_builtins_and_migrates_legacy_config() {
    let catalog: Vec<BuiltInVoiceModelSpec> = builtin_voice_model_catalog();
    assert_eq!(catalog.len(), 10);
    let mut seen: HashSet<String> = HashSet::new();
    let mut tts_count: usize = 0;
    let mut stt_count: usize = 0;
    for spec in catalog.iter() {
        assert!(seen.insert(spec.get_id().clone()));
        assert!(!spec.get_name().is_empty());
        assert!(!spec.get_description().is_empty());
        assert!(!spec.get_languages().is_empty());
        assert!(
            !spec.get_is_os_builtin(),
            "catalog must be 100% cross-platform open-source with zero OS built-ins"
        );
        match spec.get_kind() {
            VoiceModelKind::Tts => tts_count += 1,
            VoiceModelKind::Stt => stt_count += 1,
        }
    }
    assert_eq!(tts_count, 5);
    assert_eq!(stt_count, 5);
    assert!(find_voice_model_spec(VOICE_MODEL_ID_KOKORO_V1).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_PIPER_ZH).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_PIPER_EN).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_MATCHA_ZH_EN).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_SENSEVOICE_SMALL).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_WHISPER_TINY).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_WHISPER_BASE).is_some());
    assert!(find_voice_model_spec(VOICE_MODEL_ID_WHISPER_SMALL).is_some());
    assert!(!open_source_runtime_download_url().is_empty());
    let dir: PathBuf = make_temp_dir("voice-models-oss");
    let before: Vec<String> = list_installed_voice_models(&dir);
    assert!(before.is_empty());
    let kokoro_spec: BuiltInVoiceModelSpec =
        find_voice_model_spec(VOICE_MODEL_ID_KOKORO_V1).unwrap();
    let kokoro_path: PathBuf = resolve_voice_model_path(&dir, &kokoro_spec);
    fs::create_dir_all(kokoro_path.parent().unwrap()).unwrap();
    fs::write(&kokoro_path, b"onnx-stub").unwrap();
    let sv_spec: BuiltInVoiceModelSpec =
        find_voice_model_spec(VOICE_MODEL_ID_SENSEVOICE_SMALL).unwrap();
    let sv_path: PathBuf = resolve_voice_model_path(&dir, &sv_spec);
    fs::create_dir_all(sv_path.parent().unwrap()).unwrap();
    fs::write(&sv_path, b"sensevoice-onnx-stub").unwrap();
    let after: Vec<String> = list_installed_voice_models(&dir);
    assert!(after.contains(&VOICE_MODEL_ID_KOKORO_V1.to_string()));
    assert!(after.contains(&VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string()));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_config_persists_atomically_and_migrates_legacy_os_models() {
    let dir: PathBuf = make_temp_dir("voice-cfg-oss");
    let cfg_path: PathBuf = dir.join(VOICE_CONFIG_FILE_NAME);
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_OS_TTS_EN.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_APPLE_STT.to_string())
        .set_tts_voice_name("af_heart".to_string())
        .set_tts_rate(3.75)
        .set_stt_language("en-US".to_string())
        .set_auto_speak_replies(true)
        .set_auto_submit_dictation(true);
    save_voice_config(&cfg_path, &cfg).unwrap();
    let loaded: VoiceConfig = load_voice_config(&cfg_path);
    assert_eq!(
        loaded.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_KOKORO_V1
    );
    assert_eq!(
        loaded.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_SENSEVOICE_SMALL
    );
    assert!((loaded.get_tts_rate() - VOICE_TTS_RATE_MAX).abs() < f32::EPSILON);
    assert!(loaded.get_auto_speak_replies());
    assert!(loaded.get_auto_submit_dictation());
    let handle: VoiceEngineHandle = VoiceEngineHandle::new(loaded, dir.clone());
    let snap: VoiceEngineStatus = handle.status();
    assert!(!snap.get_is_speaking());
    assert!(!snap.get_is_recording());
    assert_eq!(
        snap.get_active_tts_model().as_str(),
        VOICE_MODEL_ID_KOKORO_V1
    );
    assert_eq!(
        snap.get_active_stt_model().as_str(),
        VOICE_MODEL_ID_SENSEVOICE_SMALL
    );
    let missing_err: String = handle.speak_text("测试本地开源模型").unwrap_err();
    assert!(missing_err.contains(VOICE_MODEL_ID_KOKORO_V1));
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
}

#[test]
fn prepare_spoken_response_text_preserves_displayed_prose_and_strips_markdown_and_hidden_blocks() {
    let raw_md: &str = "<think>internal reasoning that should stay hidden</think>\n### 语音修复概要\n- **今天**的天气很好，详情见 [天气文档](https://example.com/weather)。\n1. 已移除 `euv-ui` 隐藏块和多余符号。\n> 引用说明 *English* 与中文混排。\n---\n```euv-ui\n{\"kind\":\"action_panel\",\"title\":\"Hidden JSON\"}\n```\n```subagent\n{\"action\":\"spawn\",\"name\":\"worker\"}\n```\n```rust\nfn hidden_code() { println!(\"skip\"); }\n```\n最终结论：播报内容与展示文本一致。";
    let spoken: String = prepare_spoken_response_text(raw_md);
    assert!(spoken.contains("语音修复概要"));
    assert!(spoken.contains("今天的天气很好，详情见 天气文档。"));
    assert!(spoken.contains("已移除 euv-ui 隐藏块和多余符号。"));
    assert!(spoken.contains("引用说明 English 与中文混排。"));
    assert!(spoken.contains("最终结论：播报内容与展示文本一致。"));
    assert!(!spoken.contains("internal reasoning"));
    assert!(!spoken.contains("###"));
    assert!(!spoken.contains("**"));
    assert!(!spoken.contains("https://example.com"));
    assert!(!spoken.contains("action_panel"));
    assert!(!spoken.contains("hidden_code"));
}

#[test]
fn sentence_stream_splitter_splits_bilingual_streaming_deltas_and_flushes_tail() {
    let mut splitter: SentenceStreamSplitter = SentenceStreamSplitter::new();
    let s1: Vec<String> = splitter.push_delta("<think>hidden plan</think>你好，");
    assert!(s1.is_empty());
    let s2: Vec<String> = splitter.push_delta("今天我们用开源本地模型通话。Hello ");
    assert_eq!(s2.len(), 1);
    assert_eq!(s2[0], "你好，今天我们用开源本地模型通话。");
    let s3: Vec<String> =
        splitter.push_delta("**world** from Kokoro! ```rust\nfn x(){}\n```尾句测试");
    assert_eq!(s3.len(), 1);
    assert_eq!(s3[0], "Hello world from Kokoro!");
    let tail: Option<String> = splitter.flush();
    assert_eq!(tail.as_deref(), Some("尾句测试"));
    assert!(splitter.flush().is_none());
}

#[test]
fn voice_activity_detector_detects_speech_spectrum_and_silence_timeout() {
    let mut vad: VoiceActivityDetector = VoiceActivityDetector::new(16_000, 0.025, 750);
    let quiet_frame: Vec<i16> = vec![40; 4_000];
    let out_quiet: VadFrameOutcome = vad.process_pcm_i16(&quiet_frame);
    assert!(!out_quiet.get_is_speech());
    assert!(!out_quiet.get_utterance_ended());
    assert_eq!(
        out_quiet.get_waveform_bars().len(),
        VOICE_CALL_WAVEFORM_BARS
    );
    assert!(out_quiet.get_energy_level() < 0.025);
    let loud_frame: Vec<i16> = (0..4_000)
        .map(|i: usize| if i.is_multiple_of(2) { 12_000 } else { -12_000 })
        .collect();
    let out_loud: VadFrameOutcome = vad.process_pcm_i16(&loud_frame);
    assert!(out_loud.get_is_speech());
    assert!(!out_loud.get_utterance_ended());
    assert!(out_loud.get_energy_level() > 0.2);
    assert_eq!(out_loud.get_waveform_bars().len(), VOICE_CALL_WAVEFORM_BARS);
    assert!(
        out_loud
            .get_waveform_bars()
            .iter()
            .all(|v: &f32| (0.0..=1.0).contains(v) && *v > 0.1)
    );
    let s1: VadFrameOutcome = vad.process_pcm_i16(&quiet_frame);
    assert!(s1.get_is_speech());
    assert!(!s1.get_utterance_ended());
    let s2: VadFrameOutcome = vad.process_pcm_i16(&quiet_frame);
    assert!(s2.get_is_speech());
    assert!(!s2.get_utterance_ended());
    let s3: VadFrameOutcome = vad.process_pcm_i16(&quiet_frame);
    assert!(!s3.get_is_speech());
    assert!(s3.get_utterance_ended());
}

#[test]
fn voice_call_controller_transitions_streaming_tts_barge_in_mute_and_end_cleanly() {
    let dir: PathBuf = make_temp_dir("voice-call-ctrl");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let ctrl: VoiceCallController = VoiceCallController::new(engine);
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Inactive);
    let started: VoiceCallSnapshot = ctrl.start_call();
    assert_eq!(started.get_state(), VoiceCallState::Listening);
    assert!(!started.get_models_ready());
    let wav_stub: PathBuf = dir.join("utterance.wav");
    fs::write(&wav_stub, b"RIFF0000WAVE").unwrap();
    let stt_err: String = ctrl.submit_utterance_wav(&wav_stub).unwrap_err();
    assert!(stt_err.contains(VOICE_MODEL_ID_SENSEVOICE_SMALL));
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Error);
    ctrl.set_thinking("帮我总结当前项目架构");
    let thinking_snap: VoiceCallSnapshot = ctrl.snapshot();
    assert_eq!(thinking_snap.get_state(), VoiceCallState::Thinking);
    assert_eq!(thinking_snap.get_user_transcript(), "帮我总结当前项目架构");
    let emitted: Vec<String> = ctrl.push_llm_delta("好的，我现在为你总结架构。第二句正在流式生成");
    assert_eq!(emitted, vec!["好的，我现在为你总结架构。".to_string()]);
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Speaking);
    let tail: Option<String> = ctrl.finish_llm_stream();
    assert_eq!(tail.as_deref(), Some("第二句正在流式生成"));
    let barged: VoiceCallSnapshot = ctrl.interrupt_ai_speech();
    assert_eq!(barged.get_state(), VoiceCallState::Listening);
    assert_eq!(barged.get_queued_tts_sentences(), 0);
    let muted: VoiceCallSnapshot = ctrl.toggle_mute();
    assert_eq!(muted.get_state(), VoiceCallState::Muted);
    assert!(muted.get_muted());
    let unmuted: VoiceCallSnapshot = ctrl.toggle_mute();
    assert_eq!(unmuted.get_state(), VoiceCallState::Listening);
    assert!(!unmuted.get_muted());
    let ended: VoiceCallSnapshot = ctrl.end_call();
    assert_eq!(ended.get_state(), VoiceCallState::Inactive);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
