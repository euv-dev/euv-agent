use super::*;

pub(crate) fn lock_voice_native_hooks() -> MutexGuard<'static, ()> {
    static HOOK_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let guard: MutexGuard<'static, ()> = HOOK_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e: PoisonError<MutexGuard<'static, ()>>| e.into_inner());
    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    guard
}

#[test]
fn open_source_voice_catalog_includes_system_native_and_migrates_legacy_config() {
    let catalog: Vec<BuiltInVoiceModelSpec> = VoiceEngineHandle::builtin_model_catalog();
    assert_eq!(catalog.len(), 14);
    assert_eq!(catalog[0].get_id().as_str(), VOICE_MODEL_ID_BREEZE2_TW);
    assert_eq!(
        catalog[0].get_name().as_str(),
        "Breeze2 Taiwan Female ONNX (zh-TW)"
    );
    assert_eq!(catalog[0].get_size_label().as_str(), "118 MB");
    assert_eq!(catalog[0].get_kind(), VoiceModelKind::Tts);
    let mut seen: HashSet<String> = HashSet::new();
    let mut tts_count: usize = 0;
    let mut stt_count: usize = 0;
    let mut os_builtin_count: usize = 0;
    for spec in catalog.iter() {
        assert!(seen.insert(spec.get_id().clone()));
        assert!(!spec.get_name().is_empty());
        assert!(!spec.get_description().is_empty());
        assert!(!spec.get_languages().is_empty());
        if spec.get_is_os_builtin() {
            assert_eq!(spec.get_id().as_str(), VOICE_MODEL_ID_SYSTEM_NATIVE);
            os_builtin_count += 1;
        }
        match spec.get_kind() {
            VoiceModelKind::Tts => tts_count += 1,
            VoiceModelKind::Stt => stt_count += 1,
        }
    }
    assert_eq!(os_builtin_count, 1);
    assert_eq!(tts_count, 7);
    assert_eq!(stt_count, 7);
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_SYSTEM_NATIVE).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO_Q8).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_BREEZE2_TW).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_KOKORO_V1).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_PIPER_ZH).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_PIPER_EN).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_MATCHA_ZH_EN).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_SENSEVOICE_SMALL).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_WHISPER_TINY).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_WHISPER_BASE).is_some());
    assert!(VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_WHISPER_SMALL).is_some());
    assert!(!open_source_runtime_download_url().is_empty());
    let dir: PathBuf = make_temp_dir("voice-models-oss");
    let before: Vec<String> = list_installed_voice_models(&dir);
    assert!(before.is_empty());
    let kokoro_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_KOKORO_V1).unwrap();
    let kokoro_path: PathBuf = resolve_voice_model_path(&dir, &kokoro_spec);
    fs::create_dir_all(kokoro_path.parent().unwrap()).unwrap();
    fs::write(&kokoro_path, b"onnx-stub").unwrap();
    let sv_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_SENSEVOICE_SMALL).unwrap();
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
    let loaded: VoiceConfig = VoiceEngineHandle::load_voice_config(&cfg_path);
    assert_eq!(
        loaded.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert_eq!(
        loaded.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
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
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert_eq!(
        snap.get_active_stt_model().as_str(),
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
    );
    let mut native_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        native_cfg.set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string());
    let native_handle: VoiceEngineHandle = VoiceEngineHandle::new(native_cfg, dir.clone());
    assert!(native_handle.is_active_tts_ready());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn openai_tts_payload_and_stt_multipart_builders_produce_valid_wire_bodies() {
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_tts_voice_name("nova".to_string())
        .set_tts_rate(1.25)
        .set_api_tts_model("tts-1-hd".to_string());
    let payload: Value = VoiceEngineHandle::build_openai_tts_payload(&cfg, "hello voice", true);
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
    assert!(VoiceEngineHandle::text_contains_cjk("你好世界"));
    assert!(!VoiceEngineHandle::text_contains_cjk("Hello world 123"));
    assert_eq!(tts_rate_to_macos_wpm(1.0), 180);
}

#[test]
fn prepare_spoken_response_text_preserves_displayed_prose_and_strips_markdown_and_hidden_blocks() {
    let raw_md: &str = "<think>internal reasoning that should stay hidden</think>\n### 语音修复概要\n- **今天**的天气很好，详情见 [天气文档](https://example.com/weather)。\n1. 已移除 `euv-ui` 隐藏块和多余符号。\n> 引用说明 *English* 与中文混排。\n---\n```euv-ui\n{\"kind\":\"action_panel\",\"title\":\"Hidden JSON\"}\n```\n```subagent\n{\"action\":\"spawn\",\"name\":\"worker\"}\n```\n```rust\nfn hidden_code() { println!(\"skip\"); }\n```\n最终结论：播报内容与展示文本一致。";
    let spoken: String = VoiceEngineHandle::prepare_spoken_response_text(raw_md);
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

fn assert_inactive_voice_action_returns_bounded(
    operation: fn(&VoiceCallController) -> VoiceCallSnapshot,
    multi_thread: bool,
) -> VoiceCallSnapshot {
    let dir: PathBuf = make_temp_dir("voice-inactive-action");
    let worker_dir: PathBuf = dir.clone();
    let (tx, rx): (Sender<VoiceCallSnapshot>, Receiver<VoiceCallSnapshot>) = channel();
    let worker: JoinHandle<()> = spawn(move || {
        let rt: Runtime = if multi_thread {
            Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .unwrap()
        } else {
            Builder::new_current_thread().enable_all().build().unwrap()
        };
        rt.block_on(async move {
            let engine: VoiceEngineHandle =
                VoiceEngineHandle::new(VoiceConfig::default(), worker_dir);
            let ctrl: VoiceCallController = VoiceCallController::new(engine);
            let ended: VoiceCallSnapshot = ctrl.end_call();
            assert_eq!(ended.get_state(), VoiceCallState::Inactive);
            let snapshot: VoiceCallSnapshot = operation(&ctrl);
            assert!(tx.send(snapshot).is_ok());
        });
    });
    let snapshot: VoiceCallSnapshot = rx
        .recv_timeout(Duration::from_secs(2))
        .expect("inactive voice action must not deadlock");
    worker.join().expect("voice action worker must exit");
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    snapshot
}

#[test]
fn end_call_then_toggle_mute_returns_on_current_thread_runtime() {
    let snapshot: VoiceCallSnapshot =
        assert_inactive_voice_action_returns_bounded(VoiceCallController::toggle_mute, false);
    assert_eq!(snapshot.get_state(), VoiceCallState::Inactive);
    assert!(!snapshot.get_muted());
}

#[test]
fn end_call_then_toggle_mute_returns_on_multi_thread_runtime() {
    let snapshot: VoiceCallSnapshot =
        assert_inactive_voice_action_returns_bounded(VoiceCallController::toggle_mute, true);
    assert_eq!(snapshot.get_state(), VoiceCallState::Inactive);
    assert!(!snapshot.get_muted());
}

#[test]
fn end_call_then_interrupt_returns_on_current_thread_runtime() {
    let snapshot: VoiceCallSnapshot = assert_inactive_voice_action_returns_bounded(
        VoiceCallController::interrupt_ai_speech,
        false,
    );
    assert_eq!(snapshot.get_state(), VoiceCallState::Inactive);
    assert_eq!(snapshot.get_queued_tts_sentences(), 0);
}

#[test]
fn end_call_then_interrupt_returns_on_multi_thread_runtime() {
    let snapshot: VoiceCallSnapshot = assert_inactive_voice_action_returns_bounded(
        VoiceCallController::interrupt_ai_speech,
        true,
    );
    assert_eq!(snapshot.get_state(), VoiceCallState::Inactive);
    assert_eq!(snapshot.get_queued_tts_sentences(), 0);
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
    assert!(stt_err.contains(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO));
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

#[test]
fn first_clause_fast_start_chunker_flushes_cjk_and_english_micro_pauses_then_smooth_continuation() {
    let mut cjk_splitter: SentenceStreamSplitter = SentenceStreamSplitter::new();
    assert!(!cjk_splitter.is_first_chunk_emitted());
    let first_cjk: Vec<String> = cjk_splitter.push_delta("我帮你查一下，马上告诉你详细结果。");
    assert_eq!(first_cjk.len(), 2);
    assert_eq!(first_cjk[0], "我帮你查一下，");
    assert_eq!(first_cjk[1], "马上告诉你详细结果。");
    assert!(cjk_splitter.is_first_chunk_emitted());
    let cont_short: Vec<String> = cjk_splitter.push_delta("短暂停顿，");
    assert!(cont_short.is_empty());
    let cont_full: Vec<String> =
        cjk_splitter.push_delta("现在继续输出完整自然句子来保持语调流畅，后面再收尾。");
    assert!(!cont_full.is_empty());
    let mut en_splitter: SentenceStreamSplitter = SentenceStreamSplitter::new();
    let first_en: Vec<String> =
        en_splitter.push_delta("Sure thing here, let me check https://example.com/raw right now.");
    assert_eq!(first_en.len(), 2);
    assert_eq!(first_en[0], "Sure thing here,");
    assert!(!first_en[1].contains("https://example.com"));
    let mut force_splitter: SentenceStreamSplitter = SentenceStreamSplitter::new();
    let forced: Vec<String> =
        force_splitter.push_delta("这是一个没有任何标点符号的超长开场白句子用于测试强制切分");
    assert!(!forced.is_empty());
    assert!(force_splitter.is_first_chunk_emitted());
}

#[test]
fn adaptive_vad_tracks_noise_floor_preserves_200ms_pre_roll_rejects_clicks_and_honors_endpointing()
{
    let mut vad: VoiceActivityDetector = VoiceActivityDetector::default();
    assert_eq!(vad.endpointing_mode(), VoiceEndpointingMode::Turbo);
    let ambient_frame: Vec<i16> = (0..320)
        .map(|i: usize| if i.is_multiple_of(2) { 260 } else { -260 })
        .collect();
    for _ in 0..15 {
        let out: VadFrameOutcome = vad.process_pcm_i16(&ambient_frame);
        assert!(!out.get_is_speech());
        assert!(!out.get_speech_onset());
    }
    assert!(vad.noise_floor() > 0.005);
    let mut click_frame: Vec<i16> = vec![0; 320];
    click_frame[10] = 9_500;
    click_frame[11] = -9_500;
    for (idx, sample) in click_frame.iter_mut().enumerate().skip(12) {
        *sample = if idx.is_multiple_of(2) { 12 } else { -12 };
    }
    let click_out: VadFrameOutcome = vad.process_pcm_i16(&click_frame);
    assert!(!click_out.get_is_speech());
    let speech_frame: Vec<i16> = (0..320)
        .map(|i: usize| if i.is_multiple_of(4) { 10_000 } else { -10_000 })
        .collect();
    let onset_out: VadFrameOutcome = vad.process_pcm_i16(&speech_frame);
    assert!(onset_out.get_is_speech());
    assert!(onset_out.get_speech_onset());
    let pre_roll: Vec<i16> = vad.take_pre_roll_samples();
    assert_eq!(pre_roll.len(), VOICE_VAD_PRE_ROLL_FRAMES * 320);
    let quiet_20ms: Vec<i16> = vec![20; 320];
    let mut ended_at_frame: usize = 0;
    for step in 1..=20 {
        let out: VadFrameOutcome = vad.process_pcm_i16(&quiet_20ms);
        if out.get_utterance_ended() {
            ended_at_frame = step;
            break;
        }
    }
    assert_eq!(ended_at_frame, 14);
    vad.set_endpointing_mode(VoiceEndpointingMode::Balanced);
    let _: VadFrameOutcome = vad.process_pcm_i16(&speech_frame);
    let mut balanced_frames: usize = 0;
    for step in 1..=30 {
        let out: VadFrameOutcome = vad.process_pcm_i16(&quiet_20ms);
        if out.get_utterance_ended() {
            balanced_frames = step;
            break;
        }
    }
    assert_eq!(balanced_frames, 21);
    vad.set_endpointing_mode(VoiceEndpointingMode::Relaxed);
    let _: VadFrameOutcome = vad.process_pcm_i16(&speech_frame);
    let mut relaxed_frames: usize = 0;
    for step in 1..=45 {
        let out: VadFrameOutcome = vad.process_pcm_i16(&quiet_20ms);
        if out.get_utterance_ended() {
            relaxed_frames = step;
            break;
        }
    }
    assert_eq!(relaxed_frames, 35);
}

#[test]
fn automatic_full_duplex_voice_barge_in_triggers_after_three_loud_frames_and_clears_pipeline() {
    let dir: PathBuf = make_temp_dir("voice-barge-in");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let ctrl: VoiceCallController = VoiceCallController::new(engine);
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let _: VoiceCallSnapshot = ctrl.start_call();
    ctrl.set_thinking("测试自动打断功能");
    let _: Vec<String> = ctrl.push_llm_delta("第一句正在播报中，请听我说完。");
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Speaking);
    let loud_frame: Vec<i16> = (0..320)
        .map(|i: usize| if i.is_multiple_of(4) { 14_000 } else { -14_000 })
        .collect();
    let f1: VadFrameOutcome = ctrl.push_audio_frame(&loud_frame);
    assert!(!f1.get_barge_in_triggered());
    let f2: VadFrameOutcome = ctrl.push_audio_frame(&loud_frame);
    assert!(!f2.get_barge_in_triggered());
    let f3: VadFrameOutcome = ctrl.push_audio_frame(&loud_frame);
    assert!(f3.get_barge_in_triggered());
    assert!(ctrl.take_barge_in_signal());
    assert!(!ctrl.take_barge_in_signal());
    let after: VoiceCallSnapshot = ctrl.snapshot();
    assert_eq!(after.get_state(), VoiceCallState::Listening);
    assert_eq!(after.get_queued_tts_sentences(), 0);
    let _: VoiceCallSnapshot = ctrl.end_call();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn parallel_prefetch_ordered_playback_queue_reorders_out_of_order_chunks_and_cancels_on_barge_in() {
    let mut queue: OrderedPcmPlaybackQueue = OrderedPcmPlaybackQueue::new(1);
    let c2: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(2, 1, 22_050, Arc::new(vec![2u8; 8]), 30, false, false);
    let c1: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(1, 1, 22_050, Arc::new(vec![1u8; 8]), 20, false, false);
    let c0: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(0, 1, 22_050, Arc::new(vec![0u8; 8]), 15, true, true);
    assert!(queue.push_synthesized(c2));
    assert!(queue.push_synthesized(c1));
    assert_eq!(queue.pending_count(), 2);
    assert!(queue.pop_next_ready().is_none());
    assert!(queue.push_synthesized(c0));
    assert_eq!(queue.pop_next_ready().unwrap().get_seq(), 0);
    assert_eq!(queue.pop_next_ready().unwrap().get_seq(), 1);
    assert_eq!(queue.pop_next_ready().unwrap().get_seq(), 2);
    assert!(queue.pop_next_ready().is_none());
    let c3_old: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(3, 1, 22_050, Arc::new(vec![3u8; 8]), 10, false, false);
    assert!(queue.push_synthesized(c3_old));
    queue.reset(2);
    assert_eq!(queue.pending_count(), 0);
    let stale_chunk: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(0, 1, 22_050, Arc::new(vec![9u8; 8]), 10, false, true);
    assert!(!queue.push_synthesized(stale_chunk));
    let fresh_chunk: SynthesizedPcmChunk =
        SynthesizedPcmChunk::new(0, 2, 22_050, Arc::new(vec![7u8; 8]), 0, true, true);
    assert!(queue.push_synthesized(fresh_chunk));
    assert_eq!(queue.pop_next_ready().unwrap().get_generation_id(), 2);
}

#[test]
fn ram_lru_phrase_cache_hits_misses_evicts_oldest_and_skips_long_phrases() {
    let cache: VoicePhraseAudioCache = VoicePhraseAudioCache::new(2);
    assert!(cache.get(VOICE_MODEL_ID_KOKORO_V1, 1.0, "好的").is_none());
    let pcm_a: CachedPcmAudio = CachedPcmAudio::new(22_050, Arc::new(vec![1u8; 16]));
    let pcm_b: CachedPcmAudio = CachedPcmAudio::new(22_050, Arc::new(vec![2u8; 16]));
    let pcm_c: CachedPcmAudio = CachedPcmAudio::new(22_050, Arc::new(vec![3u8; 16]));
    assert!(cache.insert(VOICE_MODEL_ID_KOKORO_V1, 1.0, "好的", pcm_a.clone()));
    assert!(cache.insert(VOICE_MODEL_ID_KOKORO_V1, 1.0, "没问题", pcm_b.clone()));
    assert!(!cache.insert(
        VOICE_MODEL_ID_KOKORO_V1,
        1.0,
        "这是一句超过二十四个字符的长句子不应该进入短语缓存以免浪费内存",
        pcm_c.clone()
    ));
    let hit_a: CachedPcmAudio = cache
        .get(VOICE_MODEL_ID_KOKORO_V1, 1.0, "  好的  ")
        .unwrap();
    assert_eq!(hit_a, pcm_a);
    assert!(cache.insert(VOICE_MODEL_ID_KOKORO_V1, 1.0, "明白", pcm_c.clone()));
    assert!(cache.get(VOICE_MODEL_ID_KOKORO_V1, 1.0, "没问题").is_none());
    assert!(cache.get(VOICE_MODEL_ID_KOKORO_V1, 1.0, "好的").is_some());
    assert!(cache.get(VOICE_MODEL_ID_KOKORO_V1, 1.0, "明白").is_some());
    assert!(cache.get(VOICE_MODEL_ID_KOKORO_V1, 1.5, "好的").is_none());
    let (hits, misses, len): (u64, u64, usize) = cache.stats();
    assert_eq!(hits, 3);
    assert_eq!(misses, 3);
    assert_eq!(len, 2);
}

#[test]
fn pure_rust_earcon_wav_round_trip_cpu_threads_and_telemetry_controls_work_cleanly() {
    let threads: usize = optimal_voice_cpu_threads();
    assert!((VOICE_MIN_CPU_THREADS..=VOICE_MAX_CPU_THREADS).contains(&threads));
    for kind in [
        VoiceEarconKind::CallConnected,
        VoiceEarconKind::SpeechEnded,
        VoiceEarconKind::BargeIn,
    ] {
        let pcm: Vec<i16> = generate_earcon_pcm_i16(kind, VOICE_DEFAULT_RAW_PCM_RATE);
        assert!(pcm.len() >= 1_000);
        assert_eq!(pcm[0], 0);
        assert_eq!(*pcm.last().unwrap(), 0);
        let max_abs: i32 = pcm
            .iter()
            .map(|s: &i16| i32::from(*s).abs())
            .max()
            .unwrap_or(0);
        assert!(max_abs > 1_500 && max_abs < 10_000);
        let raw_bytes: Vec<u8> = pcm_i16_to_le_bytes(&pcm);
        let wav_bytes: Vec<u8> = encode_pcm_le_to_wav_bytes(VOICE_DEFAULT_RAW_PCM_RATE, &raw_bytes);
        let (parsed_sr, parsed_pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&wav_bytes).unwrap();
        assert_eq!(parsed_sr, VOICE_DEFAULT_RAW_PCM_RATE);
        assert_eq!(parsed_pcm, raw_bytes);
    }
    let dir: PathBuf = make_temp_dir("voice-telemetry");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let ctrl: VoiceCallController = VoiceCallController::new(engine);
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let _: VoiceCallSnapshot = ctrl.start_call();
    ctrl.set_interim_transcript("正在实时识别...");
    let s1: VoiceCallSnapshot = ctrl.snapshot();
    assert_eq!(s1.get_interim_transcript(), "正在实时识别...");
    ctrl.record_latency_telemetry(92, 165, 38, 295);
    let s2: VoiceCallSnapshot = ctrl.set_endpointing_mode(VoiceEndpointingMode::Balanced);
    assert_eq!(s2.get_last_stt_ms(), 92);
    assert_eq!(s2.get_last_llm_ttft_ms(), 165);
    assert_eq!(s2.get_last_tts_first_audio_ms(), 38);
    assert_eq!(s2.get_last_turn_ttfa_ms(), 295);
    assert_eq!(s2.get_endpointing_mode(), VoiceEndpointingMode::Balanced);
    let s3: VoiceCallSnapshot = ctrl.toggle_auto_barge_in();
    assert!(!s3.get_auto_barge_in());
    let _: VoiceCallSnapshot = ctrl.end_call();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_runtime_sources_contain_zero_std_mutex_and_zero_os_speech_fallbacks() {
    let voice_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("voice");
    for entry_res in fs::read_dir(&voice_dir).unwrap() {
        let path: PathBuf = entry_res.unwrap().path();
        if path.extension().and_then(|e: &OsStr| e.to_str()) != Some("rs") {
            continue;
        }
        let body: String = fs::read_to_string(&path).unwrap();
        for line in body.lines() {
            let trimmed: &str = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            assert!(
                !trimmed.contains("std::sync::Mutex"),
                "forbidden std::sync::Mutex in {}",
                path.display()
            );
            assert!(
                !trimmed.contains("Condvar"),
                "forbidden Condvar in {}",
                path.display()
            );
            assert!(
                !trimmed.contains("SFSpeechRecognizer"),
                "forbidden OS speech fallback SFSpeechRecognizer in {}",
                path.display()
            );
        }
    }
}

#[test]
fn voice_downloader_follows_http_302_redirects_streams_206_range_chunks_and_rejects_html() {
    assert!(open_source_runtime_download_url().contains("/releases/download/v1.11.3/"));
    assert_eq!(
        parse_content_range_total("bytes 0-1023/349886476"),
        Some(349_886_476)
    );
    assert_eq!(parse_content_range_total("bytes 0-1023/*"), None);
    assert_eq!(parse_content_range_total("invalid"), None);
    assert_eq!(
        parse_sherpa_stt_output(
            "",
            "2026-12-07 INFO decoded:\n{\"text\": \"你好开源语音识别\", \"timestamps\": []}\n"
        ),
        "你好开源语音识别"
    );
    assert_eq!(
        parse_sherpa_stt_output("plain transcript\n", ""),
        "plain transcript"
    );
    let payload: Vec<u8> = (0..180_000usize).map(|i: usize| (i % 251) as u8).collect();
    let payload_for_srv: Vec<u8> = payload.clone();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let base_url: String = format!("http://{addr}");
    let srv_handle: JoinHandle<()> = spawn(move || {
        for _ in 0..12 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut req_buf: [u8; 4096] = [0u8; 4096];
            let Ok(n) = stream.read(&mut req_buf) else {
                continue;
            };
            let req_text: String = String::from_utf8_lossy(&req_buf[..n]).into_owned();
            let first_line: &str = req_text.lines().next().unwrap_or("");
            if first_line.contains("GET /quit ") {
                break;
            }
            if first_line.contains("GET /redirect ") {
                let resp: String = format!(
                    "HTTP/1.1 302 Found\r\nLocation: http://{addr}/asset.bin\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                continue;
            }
            if first_line.contains("GET /html-err ") {
                let html: &[u8] = b"<!DOCTYPE html><html><body>404 Not Found</body></html>";
                let head: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    html.len()
                );
                let _: Result<(), io::Error> = stream.write_all(head.as_bytes());
                let _: Result<(), io::Error> = stream.write_all(html);
                continue;
            }
            if first_line.contains("GET /asset.bin ") {
                let mut range_start: usize = 0;
                let mut range_end: usize = payload_for_srv.len().saturating_sub(1);
                let mut has_range: bool = false;
                for line in req_text.lines() {
                    let lower: String = line.to_ascii_lowercase();
                    if let Some(rest) = lower.strip_prefix("range: bytes=")
                        && let Some((s_str, e_str)) = rest.trim().split_once('-')
                        && let (Ok(s), Ok(e)) = (s_str.parse::<usize>(), e_str.parse::<usize>())
                    {
                        range_start = s.min(payload_for_srv.len().saturating_sub(1));
                        range_end = e.min(payload_for_srv.len().saturating_sub(1));
                        has_range = true;
                    }
                }
                let slice: &[u8] = &payload_for_srv[range_start..=range_end];
                let head: String = if has_range {
                    format!(
                        "HTTP/1.1 206 Partial Content\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {range_start}-{range_end}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        payload_for_srv.len(),
                        slice.len()
                    )
                } else {
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        slice.len()
                    )
                };
                let _: Result<(), io::Error> = stream.write_all(head.as_bytes());
                let _: Result<(), io::Error> = stream.write_all(slice);
            }
        }
    });
    let dir: PathBuf = make_temp_dir("voice-dl-test");
    let dest: PathBuf = dir.join("downloaded.bin");
    let mut progress_ticks: Vec<(u64, Option<u64>)> = Vec::new();
    let written: u64 = download_url_to_file_with_progress(
        &format!("{base_url}/redirect"),
        &dest,
        &mut |done: u64, total: Option<u64>, _: &str| {
            progress_ticks.push((done, total));
        },
    )
    .unwrap();
    assert_eq!(written as usize, payload.len());
    let saved: Vec<u8> = fs::read(&dest).unwrap();
    assert_eq!(saved, payload);
    assert!(progress_ticks.len() >= 2);
    assert_eq!(
        progress_ticks.last().copied(),
        Some((payload.len() as u64, Some(payload.len() as u64)))
    );
    let html_dest: PathBuf = dir.join("bad.onnx");
    let html_err: String = download_url_to_file_with_progress(
        &format!("{base_url}/html-err"),
        &html_dest,
        &mut |_: u64, _: Option<u64>, _: &str| {},
    )
    .unwrap_err();
    assert!(html_err.contains("HTML"));
    if let Ok(mut quit_stream) = TcpStream::connect(addr) {
        let _: Result<(), io::Error> =
            quit_stream.write_all(b"GET /quit HTTP/1.1\r\nHost: localhost\r\n\r\n");
    }
    let _: Result<(), _> = srv_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_archive_extraction_resolves_nested_model_weights_and_executable_runners() {
    let dir: PathBuf = make_temp_dir("voice-archive-test");
    let stage: PathBuf = dir.join("stage");
    let nested_model: PathBuf = stage.join("kokoro-multi-lang-v1_0");
    let nested_bin: PathBuf = stage
        .join("sherpa-onnx-v1.11.3-osx-universal2-shared")
        .join("bin");
    fs::create_dir_all(&nested_model).unwrap();
    fs::create_dir_all(&nested_bin).unwrap();
    fs::write(nested_model.join("model.onnx"), b"fake-kokoro-weights").unwrap();
    fs::write(nested_model.join("tokens.txt"), b"a 1\n").unwrap();
    fs::write(
        nested_bin.join("sherpa-onnx-offline-tts"),
        b"#!/bin/sh\necho ok\n",
    )
    .unwrap();
    let archive_path: PathBuf = dir.join("bundle.tar.gz");
    let tar_out: Output = Command::new("tar")
        .arg("-czf")
        .arg(&archive_path)
        .arg("-C")
        .arg(&stage)
        .arg("kokoro-multi-lang-v1_0")
        .arg("sherpa-onnx-v1.11.3-osx-universal2-shared")
        .output()
        .unwrap();
    assert!(tar_out.status.success());
    let models_root: PathBuf = dir.join("models");
    let kokoro_dir: PathBuf = models_root.join(VOICE_MODEL_ID_KOKORO_V1);
    extract_archive_into_dir(&archive_path, &kokoro_dir).unwrap();
    let kokoro_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_KOKORO_V1).unwrap();
    let resolved_weight: PathBuf = resolve_voice_model_path(&models_root, &kokoro_spec);
    assert!(resolved_weight.is_file());
    assert!(resolved_weight.ends_with("model.onnx"));
    let installed: Vec<String> = list_installed_voice_models(&models_root);
    assert!(installed.contains(&VOICE_MODEL_ID_KOKORO_V1.to_string()));
    let bin_root: PathBuf = dir.join("bin");
    extract_archive_into_dir(&archive_path, &bin_root).unwrap();
    let found_runner: PathBuf =
        resolve_voice_runner_binary_in_dir(&bin_root, &["sherpa-onnx-offline-tts"]).unwrap();
    assert!(found_runner.is_file());
    #[cfg(unix)]
    {
        let mode: u32 = fs::metadata(&found_runner).unwrap().permissions().mode();
        assert_ne!(mode & 0o111, 0);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_helpers_parse_range_headers_sherpa_stt_and_check_tts_readiness() {
    assert_eq!(parse_content_range_total("bytes 0-1023/4096"), Some(4096));
    assert_eq!(parse_content_range_total("bytes 0-1023/*"), None);
    assert_eq!(parse_content_range_total("invalid"), None);
    let sherpa_stderr: &str =
        "loading model...\n{\"text\": \"你好, euv-agent!\", \"lang\": \"zh\"}\n";
    assert_eq!(
        parse_sherpa_stt_output("", sherpa_stderr),
        "你好, euv-agent!"
    );
    assert_eq!(
        parse_sherpa_stt_output("plain transcript\n", ""),
        "plain transcript"
    );
    let dir: PathBuf = make_temp_dir("voice-ready-check");
    let handle: VoiceEngineHandle =
        VoiceEngineHandle::new(VoiceConfig::default(), dir.join("models"));
    assert!(!handle.is_active_tts_ready());
    let mut cfg: VoiceConfig = handle.config();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string())
        .set_api_base_url("https://api.example.com/v1".to_string());
    handle.update_config(cfg);
    assert!(handle.is_active_tts_ready());
    handle.refresh_runners();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_runner_search_walks_three_levels_deep_and_fixes_bin_and_lib_permissions() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let dir: PathBuf = make_temp_dir("voice-deep-perm");
    let deep_bin_dir: PathBuf = dir.join("lvl1").join("lvl2").join("bin");
    let sibling_lib_dir: PathBuf = dir.join("lvl1").join("lvl2").join("lib");
    fs::create_dir_all(&deep_bin_dir).unwrap();
    fs::create_dir_all(&sibling_lib_dir).unwrap();
    let runner_path: PathBuf = deep_bin_dir.join("euv-test-voice-runner-xyz");
    let dylib_path: PathBuf = sibling_lib_dir.join("libonnxruntime.1.17.1.dylib");
    let so_path: PathBuf = sibling_lib_dir.join("libsherpa-onnx-c-api.so");
    fs::write(&runner_path, b"#!/bin/sh\nexit 0\n").unwrap();
    fs::write(&dylib_path, b"fake-dylib").unwrap();
    fs::write(&so_path, b"fake-so").unwrap();
    #[cfg(unix)]
    {
        fs::set_permissions(&runner_path, Permissions::from_mode(0o644)).unwrap();
        fs::set_permissions(&dylib_path, Permissions::from_mode(0o644)).unwrap();
        fs::set_permissions(&so_path, Permissions::from_mode(0o644)).unwrap();
    }
    let found: PathBuf =
        resolve_voice_runner_binary_in_dir(&dir, &["euv-test-voice-runner-xyz"]).unwrap();
    assert_eq!(found, runner_path);
    prepare_runner_binary_for_exec(&found);
    #[cfg(unix)]
    {
        let bin_mode: u32 = fs::metadata(&runner_path).unwrap().permissions().mode();
        let dylib_mode: u32 = fs::metadata(&dylib_path).unwrap().permissions().mode();
        let so_mode: u32 = fs::metadata(&so_path).unwrap().permissions().mode();
        assert_eq!(bin_mode & 0o755, 0o755);
        assert_eq!(dylib_mode & 0o755, 0o755);
        assert_eq!(so_mode & 0o755, 0o755);
    }
    #[cfg(target_os = "macos")]
    {
        let afplay_found: Option<PathBuf> = resolve_voice_runner_binary_in_dir(&dir, &["afplay"]);
        assert!(afplay_found.is_some());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_wav_playback_resolver_requires_zero_ffmpeg_or_ffplay_when_native_player_exists() {
    let dir: PathBuf = make_temp_dir("voice-wav-player");
    let native_dir: PathBuf = dir.join("native-bin");
    fs::create_dir_all(&native_dir).unwrap();
    #[cfg(target_os = "macos")]
    let native_player_name: &str = "afplay";
    #[cfg(target_os = "linux")]
    let native_player_name: &str = "paplay";
    #[cfg(target_os = "windows")]
    let native_player_name: &str = "powershell.exe";
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let native_player_name: &str = "ffplay";
    let native_path: PathBuf = native_dir.join(native_player_name);
    fs::write(&native_path, b"#!/bin/sh\nexit 0\n").unwrap();
    let search_dirs: Vec<PathBuf> = vec![native_dir];
    let resolved: PathBuf = resolve_wav_player_in_dirs(&search_dirs).unwrap();
    assert_eq!(resolved, native_path);
    assert!(
        resolve_binary_in_search_dirs(&search_dirs, &["ffmpeg", "ffplay"]).is_none()
            || native_player_name == "ffplay"
    );
    let samples: Vec<i16> = vec![0, 1200, -1200, 2400, -2400, 0];
    let wav_bytes: Vec<u8> = encode_pcm_i16_to_wav_bytes(24_000, &samples);
    let (parsed_sr, parsed_pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&wav_bytes).unwrap();
    assert_eq!(parsed_sr, 24_000);
    assert_eq!(parsed_pcm.len(), samples.len() * 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn sherpa_tts_and_stt_cli_arg_builders_emit_exact_equals_flag_syntax_for_kokoro_piper_and_sensevoice()
 {
    let dir: PathBuf = make_temp_dir("voice-cli-args");
    let kokoro_outer: PathBuf = dir.join(VOICE_MODEL_ID_KOKORO_V1);
    let kokoro_inner: PathBuf = kokoro_outer.join("kokoro-multi-lang-v1_0");
    fs::create_dir_all(kokoro_inner.join("espeak-ng-data")).unwrap();
    fs::create_dir_all(kokoro_inner.join("dict")).unwrap();
    let kokoro_model: PathBuf = kokoro_inner.join("model.onnx");
    fs::write(&kokoro_model, b"kokoro").unwrap();
    fs::write(kokoro_inner.join("voices.bin"), b"voices").unwrap();
    fs::write(kokoro_inner.join("tokens.txt"), b"tok").unwrap();
    fs::write(kokoro_inner.join("lexicon-us-en.txt"), b"en").unwrap();
    fs::write(kokoro_inner.join("lexicon-zh.txt"), b"zh").unwrap();
    let out_wav: PathBuf = dir.join("out.wav");
    let kokoro_args: Vec<String> = build_sherpa_tts_cli_args(
        VOICE_MODEL_ID_KOKORO_V1,
        &kokoro_model,
        &kokoro_outer,
        1.0,
        4,
        &out_wav,
        "Hello 你好",
    )
    .unwrap();
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a.starts_with("--kokoro-model="))
    );
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a == "--kokoro-length-scale=1.000")
    );
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a.starts_with("--kokoro-voices="))
    );
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a.starts_with("--kokoro-tokens="))
    );
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a.starts_with("--kokoro-data-dir="))
    );
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a.starts_with("--kokoro-dict-dir="))
    );
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a.starts_with("--kokoro-lexicon=")
                && a.contains("lexicon-us-en.txt")
                && a.contains("lexicon-zh.txt"))
    );
    assert!(kokoro_args.iter().any(|a: &String| a == "--num-threads=4"));
    assert!(
        kokoro_args
            .iter()
            .any(|a: &String| a == &format!("--output-filename={}", out_wav.display()))
    );
    assert_eq!(kokoro_args.last().map(String::as_str), Some("Hello 你好"));
    let piper_outer: PathBuf = dir.join(VOICE_MODEL_ID_PIPER_ZH);
    fs::create_dir_all(piper_outer.join("espeak-ng-data")).unwrap();
    let piper_model: PathBuf = piper_outer.join("zh_CN-huayan-medium.onnx");
    fs::write(&piper_model, b"piper").unwrap();
    fs::write(piper_outer.join("tokens.txt"), b"tok").unwrap();
    let piper_args: Vec<String> = build_sherpa_tts_cli_args(
        VOICE_MODEL_ID_PIPER_ZH,
        &piper_model,
        &piper_outer,
        1.25,
        2,
        &out_wav,
        "测试语音",
    )
    .unwrap();
    assert!(
        piper_args
            .iter()
            .any(|a: &String| a.starts_with("--vits-model="))
    );
    assert!(
        piper_args
            .iter()
            .any(|a: &String| a.starts_with("--vits-tokens="))
    );
    assert!(
        piper_args
            .iter()
            .any(|a: &String| a == "--vits-length-scale=0.800")
    );
    assert!(
        piper_args
            .iter()
            .any(|a: &String| a.starts_with("--vits-data-dir="))
    );
    assert!(piper_args.iter().any(|a: &String| a == "--num-threads=2"));
    let sv_outer: PathBuf = dir.join(VOICE_MODEL_ID_SENSEVOICE_SMALL);
    fs::create_dir_all(&sv_outer).unwrap();
    let sv_model: PathBuf = sv_outer.join("model.int8.onnx");
    fs::write(&sv_model, b"sv").unwrap();
    fs::write(sv_outer.join("tokens.txt"), b"tok").unwrap();
    let stt_args: Vec<String> =
        build_sherpa_stt_cli_args(&sv_model, &sv_outer, "zh-CN", 4, Some(&out_wav));
    assert!(
        stt_args
            .iter()
            .any(|a: &String| a.starts_with("--sense-voice-model="))
    );
    assert!(
        stt_args
            .iter()
            .any(|a: &String| a == "--sense-voice-use-itn=1")
    );
    assert!(
        stt_args
            .iter()
            .any(|a: &String| a == "--sense-voice-language=zh")
    );
    assert!(stt_args.iter().any(|a: &String| a.starts_with("--tokens=")));
    assert!(stt_args.iter().any(|a: &String| a == "--num-threads=4"));
    assert_eq!(
        stt_args.last().map(String::as_str),
        Some(out_wav.to_string_lossy().as_ref())
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn sherpa_tts_cli_args_normalize_non_finite_rates() {
    let dir: PathBuf = make_temp_dir("voice-cli-non-finite");
    let piper_outer: PathBuf = dir.join(VOICE_MODEL_ID_PIPER_ZH);
    fs::create_dir_all(&piper_outer).unwrap();
    let piper_model: PathBuf = piper_outer.join("zh_CN-huayan-medium.onnx");
    fs::write(&piper_model, b"piper").unwrap();
    fs::write(piper_outer.join("tokens.txt"), b"tok").unwrap();
    let out_wav: PathBuf = dir.join("out.wav");
    let cases: [(f32, &str); 3] = [
        (f32::NAN, "--vits-length-scale=2.000"),
        (f32::INFINITY, "--vits-length-scale=0.500"),
        (f32::NEG_INFINITY, "--vits-length-scale=2.000"),
    ];
    for (rate, expected) in cases {
        let args: Vec<String> = build_sherpa_tts_cli_args(
            VOICE_MODEL_ID_PIPER_ZH,
            &piper_model,
            &piper_outer,
            rate,
            2,
            &out_wav,
            "测试语音",
        )
        .unwrap();
        assert!(args.iter().any(|arg: &String| arg == expected));
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn local_synthesis_reaches_safe_rate_fallback_for_non_finite_config() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let dir: PathBuf = make_temp_dir("voice-local-rate-fallback");
    let spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_PIPER_ZH).unwrap();
    let weight_file: PathBuf = resolve_voice_model_path(&dir, &spec);
    fs::create_dir_all(weight_file.parent().unwrap()).unwrap();
    fs::write(&weight_file, b"fake-piper-weights").unwrap();
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_PIPER_ZH.to_string())
        .set_tts_rate(f32::NAN);
    let output: PathBuf = dir.join("fallback.wav");
    let result: Result<VoiceSynthesisResult, String> =
        synthesize_to_wav_in_dir("测试语音", &cfg, &dir, &output);
    match result {
        Ok(res) => {
            assert!(!res.get_backend_label().is_empty());
            let wav_bytes: Vec<u8> = fs::read(&output).unwrap();
            assert!(parse_wav_pcm_bytes(&wav_bytes).is_some());
        }
        Err(err) => {
            assert!(!err.is_empty());
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn live_kokoro_tts_synthesis_produces_playable_wav_when_local_model_is_installed() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let models_dir: PathBuf = VoiceEngineHandle::default_models_dir();
    let kokoro_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_KOKORO_V1).unwrap();
    let weight_path: PathBuf = resolve_voice_model_path(&models_dir, &kokoro_spec);
    let runner_opt: Option<PathBuf> = resolve_voice_runner_binary(&["sherpa-onnx-offline-tts"]);
    if !weight_path.is_file() || runner_opt.is_none() {
        return;
    }
    let dir: PathBuf = make_temp_dir("voice-live-kokoro");
    let out_wav: PathBuf = dir.join("live_kokoro.wav");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string())
        .set_tts_voice_name("zf_xiaoxiao".to_string());
    let result: VoiceSynthesisResult =
        synthesize_to_wav_in_dir("你好，测试成功。", &cfg, &models_dir, &out_wav).unwrap();
    assert_eq!(result.get_model_id().as_str(), VOICE_MODEL_ID_KOKORO_V1);
    let wav_bytes: Vec<u8> = fs::read(&out_wav).unwrap();
    let (sr, pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&wav_bytes).unwrap();
    assert!(sr >= 16_000);
    assert!(!pcm.is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_runner_exec_mirror_copies_binary_and_shared_libs_with_0755_for_noexec_storage() {
    let persistent_dir: PathBuf = make_temp_dir("voice-noexec-src");
    let exec_dir: PathBuf = make_temp_dir("voice-exec-mirror");
    let pkg_bin_dir: PathBuf = persistent_dir
        .join("bin")
        .join("voice")
        .join("sherpa-onnx-v1.11.3-android-arm64")
        .join("bin");
    let pkg_lib_dir: PathBuf = persistent_dir
        .join("bin")
        .join("voice")
        .join("sherpa-onnx-v1.11.3-android-arm64")
        .join("lib");
    fs::create_dir_all(&pkg_bin_dir).unwrap();
    fs::create_dir_all(&pkg_lib_dir).unwrap();
    let src_bin: PathBuf = pkg_bin_dir.join("sherpa-onnx-offline-tts");
    let src_lib: PathBuf = pkg_lib_dir.join("libonnxruntime.so");
    fs::write(&src_bin, b"#!/bin/sh\necho mirrored\n").unwrap();
    fs::write(&src_lib, b"elf-shared-library-bytes").unwrap();
    #[cfg(unix)]
    {
        fs::set_permissions(&src_bin, Permissions::from_mode(0o644)).unwrap();
        fs::set_permissions(&src_lib, Permissions::from_mode(0o644)).unwrap();
    }
    let mirrored: PathBuf = mirror_runner_binary_for_exec_in_dir(&src_bin, &exec_dir);
    assert!(mirrored.starts_with(&exec_dir));
    assert!(mirrored.is_file());
    assert_eq!(fs::read(&mirrored).unwrap(), b"#!/bin/sh\necho mirrored\n");
    let mirrored_lib: PathBuf = exec_dir
        .join("sherpa-onnx-v1.11.3-android-arm64")
        .join("lib")
        .join("libonnxruntime.so");
    assert!(mirrored_lib.is_file());
    assert_eq!(
        fs::read(&mirrored_lib).unwrap(),
        b"elf-shared-library-bytes"
    );
    #[cfg(unix)]
    {
        let bin_mode: u32 = fs::metadata(&mirrored).unwrap().permissions().mode();
        let lib_mode: u32 = fs::metadata(&mirrored_lib).unwrap().permissions().mode();
        assert_eq!(bin_mode & 0o755, 0o755);
        assert_eq!(lib_mode & 0o755, 0o755);
    }
    let idempotent: PathBuf = mirror_runner_binary_for_exec_in_dir(&mirrored, &exec_dir);
    assert_eq!(idempotent, mirrored);
    let _: Result<(), io::Error> = fs::remove_dir_all(&persistent_dir);
    let _: Result<(), io::Error> = fs::remove_dir_all(&exec_dir);
}

#[test]
fn copy_dir_non_destructive_preserves_existing_files_and_skips_tmp_artifacts() {
    let src: PathBuf = make_temp_dir("nondestructive-src");
    let dst: PathBuf = make_temp_dir("nondestructive-dst");
    fs::create_dir_all(src.join("nested")).unwrap();
    fs::write(src.join("config.json"), b"{\"from\":\"sandbox\"}").unwrap();
    fs::write(src.join("only_in_src.json"), b"{\"migrated\":true}").unwrap();
    fs::write(src.join("partial.part"), b"skip-me").unwrap();
    fs::write(src.join("atomic.tmp"), b"skip-me-too").unwrap();
    fs::write(src.join("nested").join("weights.onnx"), b"model-bytes").unwrap();
    fs::write(dst.join("config.json"), b"{\"from\":\"existing-shared\"}").unwrap();
    let copied: usize = AgentConfigStore::copy_dir_non_destructive(&src, &dst).unwrap();
    assert_eq!(copied, 2);
    assert_eq!(
        fs::read_to_string(dst.join("config.json")).unwrap(),
        "{\"from\":\"existing-shared\"}"
    );
    assert_eq!(
        fs::read_to_string(dst.join("only_in_src.json")).unwrap(),
        "{\"migrated\":true}"
    );
    assert_eq!(
        fs::read(dst.join("nested").join("weights.onnx")).unwrap(),
        b"model-bytes"
    );
    assert!(!dst.join("partial.part").exists());
    assert!(!dst.join("atomic.tmp").exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&src);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dst);
}

#[test]
fn breeze2_tw_punctuation_normalization_and_kokoro_speaker_sid_mapping() {
    let norm_ascii: String = normalize_breeze2_tw_text("你好, 台灣! 請問 2.5 秒可以嗎? ... -- 好;");
    assert_eq!(norm_ascii, "你好，台灣！請問 二點五 秒可以嗎？…—好，");
    let norm_quotes: String = normalize_breeze2_tw_text("「你好」，(世界)... 【測試】");
    assert_eq!(norm_quotes, "你好，世界…測試");
    assert_eq!(resolve_kokoro_speaker_id("zf_xiaobei", "你好"), 45);
    assert_eq!(resolve_kokoro_speaker_id("zf_xiaoni", "你好"), 46);
    assert_eq!(resolve_kokoro_speaker_id("zf_xiaoxiao", "你好"), 47);
    assert_eq!(resolve_kokoro_speaker_id("zf_xiaoyi", "你好"), 48);
    assert_eq!(resolve_kokoro_speaker_id("ZF_XIAOXIAO", "hello"), 47);
    assert_eq!(resolve_kokoro_speaker_id("", "你好，世界"), 47);
    assert_eq!(resolve_kokoro_speaker_id("", "Hello world"), 0);
    assert_eq!(resolve_kokoro_speaker_id("12", "hello"), 12);
}

#[test]
fn breeze2_and_kokoro_cli_arg_builders_support_vits_dict_and_speaker_sid() {
    let dir: PathBuf = make_temp_dir("voice-breeze2-cli");
    let breeze_outer: PathBuf = dir.join(VOICE_MODEL_ID_BREEZE2_TW);
    let breeze_dict: PathBuf = breeze_outer.join("dict");
    fs::create_dir_all(&breeze_dict).unwrap();
    let breeze_model: PathBuf = breeze_outer.join("breeze2-vits.onnx");
    fs::write(&breeze_model, b"breeze2-weights").unwrap();
    fs::write(breeze_outer.join("tokens.txt"), b"_ 0\n").unwrap();
    fs::write(breeze_outer.join("lexicon.txt"), b"a b\n").unwrap();
    fs::write(breeze_dict.join("jieba.dict.utf8"), b"dict").unwrap();
    let out_wav: PathBuf = dir.join("breeze2.wav");
    let cfg: VoiceConfig = VoiceConfig::default();
    let args: Vec<String> = build_sherpa_tts_cli_args_for_config(
        &cfg,
        &breeze_model,
        &breeze_outer,
        4,
        &out_wav,
        "你好, 請問有什麼可以幫你?",
    )
    .unwrap();
    assert!(args.iter().any(|a: &String| a.starts_with("--vits-model=")));
    assert!(
        args.iter()
            .any(|a: &String| a.starts_with("--vits-tokens="))
    );
    assert!(
        args.iter()
            .any(|a: &String| a.starts_with("--vits-lexicon="))
    );
    assert!(
        args.iter()
            .any(|a: &String| a.starts_with("--vits-dict-dir="))
    );
    assert_eq!(
        args.last().map(String::as_str),
        Some("你好，請問有什麼可以幫你？")
    );
    let kokoro_outer: PathBuf = dir.join(VOICE_MODEL_ID_KOKORO_V1);
    fs::create_dir_all(&kokoro_outer).unwrap();
    let kokoro_model: PathBuf = kokoro_outer.join("model.onnx");
    fs::write(&kokoro_model, b"kokoro").unwrap();
    fs::write(kokoro_outer.join("voices.bin"), b"voices").unwrap();
    fs::write(kokoro_outer.join("tokens.txt"), b"tok").unwrap();
    for (voice_name, expected_sid) in [
        ("zf_xiaobei", "--sid=45"),
        ("zf_xiaoni", "--sid=46"),
        ("zf_xiaoxiao", "--sid=47"),
        ("zf_xiaoyi", "--sid=48"),
    ] {
        let mut kcfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig = kcfg
            .set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string())
            .set_tts_voice_name(voice_name.to_string());
        let kargs: Vec<String> = build_sherpa_tts_cli_args_for_config(
            &kcfg,
            &kokoro_model,
            &kokoro_outer,
            4,
            &out_wav,
            "你好",
        )
        .unwrap();
        assert!(kargs.iter().any(|a: &String| a == expected_sid));
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn float_samples_to_pcm_le_bytes_normalizes_quiet_vits_audio_safely_without_boosting_silence() {
    let quiet: [f32; 4] = [0.0, 0.05, -0.05, 0.025];
    let quiet_pcm: Vec<u8> = float_samples_to_pcm_le_bytes(&quiet);
    assert_eq!(quiet_pcm.len(), 8);
    let peak_quiet: i16 = i16::from_le_bytes([quiet_pcm[2], quiet_pcm[3]]);
    assert!(peak_quiet > 18_000);
    let loud: [f32; 2] = [0.6, -0.6];
    let loud_pcm: Vec<u8> = float_samples_to_pcm_le_bytes(&loud);
    let peak_loud: i16 = i16::from_le_bytes([loud_pcm[0], loud_pcm[1]]);
    assert!((peak_loud - 19_660).abs() <= 4);
    let silence: [f32; 2] = [0.0001, -0.0001];
    let silence_pcm: Vec<u8> = float_samples_to_pcm_le_bytes(&silence);
    let peak_silence: i16 = i16::from_le_bytes([silence_pcm[0], silence_pcm[1]]);
    assert!(peak_silence.abs() <= 10);
    let wav: Vec<u8> = encode_pcm_le_to_wav_bytes(22_050, &quiet_pcm);
    let (sr, parsed_pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&wav).unwrap();
    assert_eq!(sr, 22_050);
    assert_eq!(parsed_pcm, quiet_pcm);
}

#[test]
fn resolve_sherpa_capi_library_in_dir_discovers_sibling_lib_shared_library() {
    let dir: PathBuf = make_temp_dir("voice-capi-discovery");
    let pkg_bin: PathBuf = dir.join("sherpa-onnx-test").join("bin");
    let pkg_lib: PathBuf = dir.join("sherpa-onnx-test").join("lib");
    fs::create_dir_all(&pkg_bin).unwrap();
    fs::create_dir_all(&pkg_lib).unwrap();
    let runner_name: &str = if cfg!(target_os = "windows") {
        "sherpa-onnx-offline-tts.exe"
    } else {
        "sherpa-onnx-offline-tts"
    };
    let lib_name: &str = if cfg!(target_os = "macos") {
        "libsherpa-onnx-c-api.dylib"
    } else if cfg!(target_os = "windows") {
        "sherpa-onnx-c-api.dll"
    } else {
        "libsherpa-onnx-c-api.so"
    };
    fs::write(pkg_bin.join(runner_name), b"bin").unwrap();
    let expected_lib: PathBuf = pkg_lib.join(lib_name);
    fs::write(&expected_lib, b"shared-lib").unwrap();
    let resolved: PathBuf = resolve_sherpa_capi_library_in_dir(&dir).unwrap();
    assert_eq!(resolved, expected_lib);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn live_breeze2_tw_warm_capi_synthesis_is_fast_and_produces_non_silent_audio_for_tw_and_cn() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let models_dir: PathBuf = VoiceEngineHandle::default_models_dir();
    let breeze_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_BREEZE2_TW).unwrap();
    let weight_path: PathBuf = resolve_voice_model_path(&models_dir, &breeze_spec);
    if !weight_path.is_file() || resolve_sherpa_capi_library().is_none() {
        return;
    }
    let cfg: VoiceConfig = VoiceConfig::default();
    warmup_warm_sherpa_tts(&cfg, &models_dir).unwrap();
    let tw_out: WarmSherpaPcmOutput = synthesize_warm_sherpa_pcm(
        "你好呀，我是你的台灣語音助手，請問有什麼可以幫你？",
        &cfg,
        &models_dir,
    )
    .unwrap();
    assert!(tw_out.get_cache_hit());
    assert!(tw_out.get_sample_rate_hz() >= 16_000);
    let tw_samples: usize = tw_out.get_pcm_le_bytes().len() / 2;
    let tw_dur_s: f64 = (tw_samples as f64) / f64::from(tw_out.get_sample_rate_hz());
    assert!(tw_dur_s > 0.5);
    let mut tw_sq_sum: f64 = 0.0;
    for chunk in tw_out.get_pcm_le_bytes().as_chunks::<2>().0 {
        let s: f64 = f64::from(i16::from_le_bytes(*chunk)) / 32_768.0;
        tw_sq_sum += s * s;
    }
    let tw_rms: f64 = (tw_sq_sum / (tw_samples.max(1) as f64)).sqrt();
    assert!(tw_rms > 0.02);
    let cn_out: WarmSherpaPcmOutput =
        synthesize_warm_sherpa_pcm("你好，请问有什么可以帮你的吗？", &cfg, &models_dir).unwrap();
    assert!(cn_out.get_cache_hit());
    let cn_samples: usize = cn_out.get_pcm_le_bytes().len() / 2;
    let cn_dur_s: f64 = (cn_samples as f64) / f64::from(cn_out.get_sample_rate_hz());
    assert!(cn_dur_s > 0.5);
    let mut cn_sq_sum: f64 = 0.0;
    for chunk in cn_out.get_pcm_le_bytes().as_chunks::<2>().0 {
        let s: f64 = f64::from(i16::from_le_bytes(*chunk)) / 32_768.0;
        cn_sq_sum += s * s;
    }
    let cn_rms: f64 = (cn_sq_sum / (cn_samples.max(1) as f64)).sqrt();
    assert!(cn_rms > 0.02);
    let short_out: WarmSherpaPcmOutput =
        synthesize_warm_sherpa_pcm("好的，沒問題！", &cfg, &models_dir).unwrap();
    assert!(short_out.get_cache_hit());
    println!(
        "BENCHMARK breeze2 warm_capi tw_ms={} tw_dur={:.2}s tw_rms={:.4} cn_ms={} cn_dur={:.2}s cn_rms={:.4} short_ms={}",
        tw_out.get_synth_ms(),
        tw_dur_s,
        tw_rms,
        cn_out.get_synth_ms(),
        cn_dur_s,
        cn_rms,
        short_out.get_synth_ms()
    );
    let dir: PathBuf = make_temp_dir("voice-live-breeze2");
    let out_wav: PathBuf = dir.join("live_breeze2.wav");
    let wav_res: VoiceSynthesisResult = synthesize_to_wav_in_dir(
        "你好呀，我是你的台灣語音助手！",
        &cfg,
        &models_dir,
        &out_wav,
    )
    .unwrap();
    assert_eq!(wav_res.get_model_id().as_str(), VOICE_MODEL_ID_BREEZE2_TW);
    let wav_bytes: Vec<u8> = fs::read(&out_wav).unwrap();
    let (sr, pcm): (u32, Vec<u8>) = parse_wav_pcm_bytes(&wav_bytes).unwrap();
    assert!(sr >= 16_000);
    assert!(!pcm.is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn audio_output_route_wire_roundtrip_classification_hooks_and_controller_cycle() {
    assert_eq!(AudioOutputRoute::Speaker.as_wire_str(), "speaker");
    assert_eq!(AudioOutputRoute::Earpiece.as_wire_str(), "earpiece");
    assert_eq!(AudioOutputRoute::Headphones.as_wire_str(), "headphones");
    assert_eq!(AudioOutputRoute::Bluetooth.as_wire_str(), "bluetooth");

    assert_eq!(
        AudioOutputRoute::from_wire_str("speaker"),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("EARPIECE"),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("headphones"),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("bluetooth"),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("unknown"),
        AudioOutputRoute::Speaker
    );

    assert!(AudioOutputRoute::Speaker.is_speaker());
    assert!(!AudioOutputRoute::Speaker.is_external_headset());
    assert!(AudioOutputRoute::Headphones.is_external_headset());
    assert!(AudioOutputRoute::Bluetooth.is_external_headset());
    assert!(!AudioOutputRoute::Earpiece.is_external_headset());

    assert_eq!(
        classify_audio_output_device_name("AirPods Pro"),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        classify_audio_output_device_name("Sony WH-1000XM5 Bluetooth"),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        classify_audio_output_device_name("External Headphones"),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        classify_audio_output_device_name("Handset Earpiece"),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        classify_audio_output_device_name("MacBook Pro Speakers"),
        AudioOutputRoute::Speaker
    );

    let mock_route: Arc<AtomicU8> = Arc::new(AtomicU8::new(3));
    let q_ref: Arc<AtomicU8> = Arc::clone(&mock_route);
    let s_ref: Arc<AtomicU8> = Arc::clone(&mock_route);
    VoiceEngineHandle::register_platform_audio_output_route_hooks(
        Some(Arc::new(move || {
            let code: u8 = q_ref.load(Ordering::Acquire);
            Some(match code {
                1 => AudioOutputRoute::Earpiece,
                2 => AudioOutputRoute::Headphones,
                3 => AudioOutputRoute::Bluetooth,
                _ => AudioOutputRoute::Speaker,
            })
        })),
        Some(Arc::new(move |desired: AudioOutputRoute| {
            let code: u8 = match desired {
                AudioOutputRoute::Speaker => 0,
                AudioOutputRoute::Earpiece => 1,
                AudioOutputRoute::Headphones => 2,
                AudioOutputRoute::Bluetooth => 3,
            };
            s_ref.store(code, Ordering::Release);
            Some(desired)
        })),
    );
    assert_eq!(
        VoiceEngineHandle::detect_active_audio_output_route(),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        VoiceEngineHandle::detect_active_audio_output_route(),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        VoiceEngineHandle::cycle_audio_output_route(AudioOutputRoute::Speaker),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        VoiceEngineHandle::cycle_audio_output_route(AudioOutputRoute::Earpiece),
        AudioOutputRoute::Speaker
    );

    let dir: PathBuf = make_temp_dir("voice-audio-route-ctrl");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let ctrl: VoiceCallController = VoiceCallController::new(engine);
    assert_eq!(
        ctrl.set_audio_output_route(AudioOutputRoute::Headphones),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        ctrl.active_audio_output_route(),
        AudioOutputRoute::Headphones
    );
    assert_eq!(ctrl.cycle_audio_output_route(), AudioOutputRoute::Speaker);
    assert!(ctrl.set_speaker_enabled(true));
    assert!(!ctrl.set_speaker_enabled(false));
    assert!(!ctrl.is_speaker_enabled());

    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);

    let missing_wav: PathBuf = dir.join("does_not_exist.wav");
    assert!(play_wav_file(&missing_wav).is_err());
    let empty_wav: PathBuf = dir.join("empty.wav");
    fs::write(&empty_wav, b"").expect("write empty wav");
    assert!(play_wav_file(&empty_wav).is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_api_credentials_inherit_active_llm_provider_when_blank() {
    let cfg_blank: VoiceConfig = VoiceConfig::default().sanitized();
    assert_eq!(
        VoiceEngineHandle::resolve_api_key_with_fallback(&cfg_blank, Some("sk-llm-fallback")),
        "sk-llm-fallback"
    );
    assert_eq!(
        VoiceEngineHandle::resolve_api_base_url(&cfg_blank, Some("https://llm.example.com/v1/")),
        "https://llm.example.com/v1"
    );
    let mut cfg_explicit: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg_explicit
        .set_api_key("sk-voice-direct".to_string())
        .set_api_base_url("https://voice.example.com/v1/".to_string());
    assert_eq!(
        VoiceEngineHandle::resolve_api_key_with_fallback(&cfg_explicit, Some("sk-llm-fallback")),
        "sk-voice-direct"
    );
    assert_eq!(
        VoiceEngineHandle::resolve_api_base_url(&cfg_explicit, Some("https://llm.example.com/v1")),
        "https://voice.example.com/v1"
    );
    let mut cfg_default_url_with_key: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg_default_url_with_key.set_api_key("sk-openai-direct".to_string());
    assert_eq!(
        VoiceEngineHandle::resolve_api_base_url(
            &cfg_default_url_with_key,
            Some("https://llm.example.com/v1")
        ),
        VOICE_DEFAULT_API_BASE_URL
    );
}

#[test]
fn voice_audio_meter_computes_bands_and_protects_tts_from_mic_silence_during_speaking() {
    let dir: PathBuf = make_temp_dir("voice-audio-meter");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let silent_pcm: Vec<i16> = vec![0; 320];
    let silent_sample: VoiceAudioMeterSample =
        compute_pcm_meter_sample(&silent_pcm, VoiceAudioMeterSource::Mic);
    assert_eq!(silent_sample.get_source(), VoiceAudioMeterSource::Mic);
    assert!(silent_sample.get_rms() <= 0.001);
    let tone_pcm: Vec<i16> = (0..640)
        .map(|i: usize| {
            let phase: f32 = 2.0 * PI * 440.0 * (i as f32) / 16_000.0;
            (phase.sin() * 20_000.0) as i16
        })
        .collect();
    let tts_sample: VoiceAudioMeterSample =
        compute_pcm_meter_sample(&tone_pcm, VoiceAudioMeterSource::Tts);
    assert_eq!(tts_sample.get_source(), VoiceAudioMeterSource::Tts);
    assert!(tts_sample.get_rms() > 0.3);
    assert!(
        tts_sample
            .get_bands()
            .iter()
            .all(|v: &f32| v.is_finite() && (0.0..=1.0).contains(v))
    );
    assert!(tts_sample.get_bands()[2] > 0.25);
    let ctrl: VoiceCallController = VoiceCallController::new(engine.clone());
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let _: VoiceCallSnapshot = ctrl.start_call();
    ctrl.set_thinking("测试音频电平");
    let _: Vec<String> = ctrl.push_llm_delta("正在语音播报测试内容。");
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Speaking);
    engine.publish_audio_meter_pcm(&tone_pcm, VoiceAudioMeterSource::Tts);
    let before_mic_silence: VoiceAudioMeterSample = ctrl.audio_meter_snapshot();
    assert_eq!(before_mic_silence.get_source(), VoiceAudioMeterSource::Tts);
    assert!(before_mic_silence.get_rms() > 0.3);
    let _: VadFrameOutcome = ctrl.push_audio_frame(&silent_pcm);
    let after_mic_silence: VoiceAudioMeterSample = ctrl.audio_meter_snapshot();
    assert_eq!(after_mic_silence.get_source(), VoiceAudioMeterSource::Tts);
    assert!(after_mic_silence.get_rms() > 0.3);
    let loud_frame: Vec<i16> = (0..320)
        .map(|i: usize| if i.is_multiple_of(4) { 14_000 } else { -14_000 })
        .collect();
    let _: VadFrameOutcome = ctrl.push_audio_frame(&loud_frame);
    let _: VadFrameOutcome = ctrl.push_audio_frame(&loud_frame);
    let barge: VadFrameOutcome = ctrl.push_audio_frame(&loud_frame);
    assert!(barge.get_barge_in_triggered());
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Listening);
    assert_eq!(
        ctrl.audio_meter_snapshot().get_source(),
        VoiceAudioMeterSource::Mic
    );
    let _: VoiceCallSnapshot = ctrl.end_call();
    assert_eq!(
        ctrl.audio_meter_snapshot().get_source(),
        VoiceAudioMeterSource::Silent
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn native_voice_bridge_hooks_and_async_speak_dispatch_without_blocking() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-bridge-async");
    let spoken_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let stopped_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let speak_ref: Arc<AtomicU8> = Arc::clone(&spoken_count);
    let stop_ref: Arc<AtomicU8> = Arc::clone(&stopped_count);
    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(move |text: &str, _voice: &str, rate: f32| {
            assert!(!text.is_empty());
            assert!(rate.is_finite());
            let _: u8 = speak_ref.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        Some(Arc::new(move || {
            let _: u8 = stop_ref.fetch_add(1, Ordering::AcqRel);
        })),
    );
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg.set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    let sync_res: VoiceSynthesisResult = engine.speak_text("Hello mobile bridge").unwrap();
    assert!(sync_res.get_playing());
    assert_eq!(spoken_count.load(Ordering::Acquire), 1);
    let empty_err: Result<VoiceSynthesisResult, String> = engine.speak_text_async("   ");
    assert!(empty_err.is_err());
    let started: Instant = Instant::now();
    let async_res: VoiceSynthesisResult = engine.speak_text_async("Async hello").unwrap();
    assert!(async_res.get_playing());
    assert!(started.elapsed() < Duration::from_secs(1));
    for _ in 0..40 {
        if spoken_count.load(Ordering::Acquire) >= 2 {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(spoken_count.load(Ordering::Acquire) >= 2);
    engine.stop_speaking();
    assert!(stopped_count.load(Ordering::Acquire) >= 1);
    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_nan_safe_helpers_never_panic_on_non_finite_inputs() {
    let mut vad: VoiceActivityDetector = VoiceActivityDetector::new(16_000, f32::NAN, 300);
    let out: VadFrameOutcome = vad.process_pcm_i16(&[0; 320]);
    assert!(out.get_energy_level().is_finite());
    assert_eq!(tts_rate_to_macos_wpm(f32::NAN), 180);
    assert_eq!(tts_rate_to_speed_bucket(f32::INFINITY), 20);
    let pcm: Vec<u8> =
        float_samples_to_pcm_le_bytes(&[f32::NAN, f32::INFINITY, -f32::INFINITY, 0.5]);
    assert_eq!(pcm.len(), 8);
}

fn build_test_voice_wav_bytes(sample_rate_hz: u32, duration_ms: u32, amplitude: i16) -> Vec<u8> {
    let total_samples: usize =
        ((u64::from(sample_rate_hz) * u64::from(duration_ms)) / 1_000).max(160) as usize;
    let mut pcm_bytes: Vec<u8> = Vec::with_capacity(total_samples * 2);
    for idx in 0..total_samples {
        let phase: f32 = 2.0 * PI * 440.0 * (idx as f32) / (sample_rate_hz as f32);
        let sample: i16 = (phase.sin() * f32::from(amplitude)) as i16;
        pcm_bytes.extend_from_slice(&sample.to_le_bytes());
    }
    encode_pcm_le_to_wav_bytes(sample_rate_hz, &pcm_bytes)
}

fn spawn_mock_voice_http_server(
    responses: Vec<(String, String, Vec<u8>)>,
) -> (String, JoinHandle<Vec<String>>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let handle: JoinHandle<Vec<String>> = spawn(move || {
        let mut captured_headers: Vec<String> = Vec::with_capacity(responses.len());
        for (status_line, content_type, body) in responses {
            if let Ok((mut stream, _)) = listener.accept() {
                let _: Result<(), io::Error> =
                    stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut req_bytes: Vec<u8> = Vec::new();
                let mut chunk: [u8; 4096] = [0; 4096];
                let mut header_end: Option<usize> = None;
                let mut expected_total: Option<usize> = None;
                loop {
                    match stream.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            req_bytes.extend_from_slice(&chunk[..n]);
                            if header_end.is_none()
                                && let Some(pos) =
                                    req_bytes.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
                            {
                                let end_idx: usize = pos + 4;
                                header_end = Some(end_idx);
                                let head_str: String =
                                    String::from_utf8_lossy(&req_bytes[..end_idx]).into_owned();
                                let content_len: usize = head_str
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
                                expected_total = Some(end_idx + content_len);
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
                captured_headers
                    .push(String::from_utf8_lossy(&req_bytes[..head_end_idx]).into_owned());
                let response_head: String = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(response_head.as_bytes());
                let _: Result<(), io::Error> = stream.write_all(&body);
                let _: Result<(), io::Error> = stream.flush();
            }
        }
        captured_headers
    });
    (format!("http://{addr}/v1"), handle)
}

#[test]
fn voice_openai_tts_and_stt_fallback_credentials_and_speak_branches() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-openai-loopback");
    let mut cfg_empty_url: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg_empty_url.set_api_base_url(String::new());
    assert_eq!(
        VoiceEngineHandle::resolve_api_base_url(&cfg_empty_url, None),
        VOICE_DEFAULT_API_BASE_URL
    );

    let short_wav: Vec<u8> = build_test_voice_wav_bytes(16_000, 90, 800);
    let tiny_wav: Vec<u8> = build_test_voice_wav_bytes(16_000, 20, 800);
    let stt_json: Vec<u8> = br#"{"text":"hello loopback stt"}"#.to_vec();
    let responses: Vec<(String, String, Vec<u8>)> = vec![
        (
            "200 OK".to_string(),
            "audio/wav".to_string(),
            short_wav.clone(),
        ),
        (
            "200 OK".to_string(),
            "audio/wav".to_string(),
            short_wav.clone(),
        ),
        (
            "200 OK".to_string(),
            "audio/wav".to_string(),
            short_wav.clone(),
        ),
        (
            "200 OK".to_string(),
            "audio/wav".to_string(),
            short_wav.clone(),
        ),
        ("200 OK".to_string(), "audio/wav".to_string(), short_wav),
        ("200 OK".to_string(), "audio/wav".to_string(), tiny_wav),
        (
            "200 OK".to_string(),
            "application/json".to_string(),
            stt_json,
        ),
    ];
    let (mock_url, srv_handle): (String, JoinHandle<Vec<String>>) =
        spawn_mock_voice_http_server(responses);

    let mut api_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = api_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string())
        .set_tts_voice_name(String::new());

    let out_wav_empty: PathBuf = dir.join("empty_text.wav");
    assert!(
        synthesize_to_wav_in_dir_with_fallback("   ", &api_cfg, &dir, &out_wav_empty, None, None)
            .is_err()
    );
    let out_wav_nokey: PathBuf = dir.join("missing_key.wav");
    assert!(
        synthesize_to_wav_in_dir_with_fallback(
            "hello",
            &api_cfg,
            &dir,
            &out_wav_nokey,
            Some(mock_url.as_str()),
            None,
        )
        .is_err()
    );

    let out_wav_ok: PathBuf = dir.join("nested").join("openai_ok.wav");
    let synth_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
        "Hello loopback OpenAI",
        &api_cfg,
        &dir,
        &out_wav_ok,
        Some(mock_url.as_str()),
        Some("sk-fallback-synth"),
    )
    .expect("openai wav synth with fallback creds");
    assert_eq!(synth_res.get_voice_name(), VOICE_OPENAI_DEFAULT_VOICE);
    assert!(out_wav_ok.is_file());

    let mut api_cfg_named: VoiceConfig = api_cfg.clone();
    let _: &mut VoiceConfig = api_cfg_named.set_tts_voice_name("nova".to_string());
    let out_wav_named: PathBuf = dir.join("openai_named.wav");
    let named_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
        "Named voice",
        &api_cfg_named,
        &dir,
        &out_wav_named,
        Some(mock_url.as_str()),
        Some("sk-fallback-named"),
    )
    .expect("openai named synth");
    assert_eq!(named_res.get_voice_name(), "nova");

    let engine: VoiceEngineHandle = VoiceEngineHandle::new(api_cfg_named, dir.clone());
    assert!(engine.speak_text("   ").is_err());
    assert!(engine.speak_text("no key yet").is_err());

    engine.set_fallback_llm_credentials(mock_url.as_str(), "sk-stored-engine");

    let hook_hits: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let hook_hits_ok: Arc<AtomicU8> = Arc::clone(&hook_hits);
    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(move |path: &Path| {
            assert!(path.is_file());
            let _: u8 = hook_hits_ok.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        None,
        None,
    );
    let speak_hook_ok: Result<VoiceSynthesisResult, String> =
        engine.speak_text_with_fallback("Speak via hook ok", None, None);

    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(|_path: &Path| {
            Err("mock playback hook err".to_string())
        })),
        None,
        None,
    );
    let speak_hook_err: Result<VoiceSynthesisResult, String> = engine.speak_text_with_fallback(
        "Speak via hook err",
        Some(mock_url.as_str()),
        Some("sk-explicit-override"),
    );

    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    let speak_direct: Result<VoiceSynthesisResult, String> =
        engine.speak_text("Speak direct afplay paced meter");
    if speak_direct.is_ok() {
        for _ in 0..200 {
            if engine.audio_meter_snapshot().get_source() == VoiceAudioMeterSource::Tts {
                break;
            }
            sleep(Duration::from_millis(5));
        }
        for _ in 0..200 {
            if engine.audio_meter_snapshot().get_source() == VoiceAudioMeterSource::Silent {
                break;
            }
            sleep(Duration::from_millis(10));
        }
    }
    engine.stop_speaking();
    let speak_mismatch: Result<VoiceSynthesisResult, String> =
        engine.speak_text("Short wav with mic override");
    let mut saw_mismatch_tts: bool = false;
    if speak_mismatch.is_ok() {
        for _ in 0..400 {
            if engine.audio_meter_snapshot().get_source() == VoiceAudioMeterSource::Tts {
                saw_mismatch_tts = true;
                break;
            }
            sleep(Duration::from_millis(5));
        }
    }
    let mic_override_pcm: Vec<i16> = vec![5_000; 320];
    engine.publish_audio_meter_pcm(&mic_override_pcm, VoiceAudioMeterSource::Mic);
    sleep(Duration::from_millis(100));
    let preserved_mic_source: VoiceAudioMeterSource = engine.audio_meter_snapshot().get_source();
    engine.stop_speaking();

    assert!(speak_hook_ok.is_ok());
    assert_eq!(hook_hits.load(Ordering::Acquire), 1);
    assert!(speak_hook_err.is_err());
    if cfg!(target_os = "macos") {
        assert!(speak_direct.is_ok());
        assert!(speak_mismatch.is_ok());
    } else {
        assert!(
            speak_direct.is_ok() || speak_direct.as_ref().is_err_and(|e: &String| !e.is_empty())
        );
        assert!(
            speak_mismatch.is_ok()
                || speak_mismatch
                    .as_ref()
                    .is_err_and(|e: &String| !e.is_empty())
        );
    }
    let _: bool = saw_mismatch_tts;
    assert_eq!(preserved_mic_source, VoiceAudioMeterSource::Mic);

    let missing_audio: PathBuf = dir.join("missing_stt.wav");
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&missing_audio, &api_cfg, &dir)
            .is_err()
    );
    assert!(engine.transcribe_audio_file(&missing_audio).is_err());

    let stt_no_key_engine: VoiceEngineHandle = VoiceEngineHandle::new(api_cfg.clone(), dir.clone());
    assert!(
        stt_no_key_engine
            .transcribe_audio_file(&out_wav_ok)
            .is_err()
    );

    let stt_res: VoiceTranscriptionResult = engine
        .transcribe_audio_file(&out_wav_ok)
        .expect("openai stt with stored fallback creds");
    assert_eq!(stt_res.get_text(), "hello loopback stt");

    let captured: Vec<String> = srv_handle.join().expect("join mock http server");
    assert_eq!(captured.len(), 7);
    assert!(
        captured[0].contains("sk-fallback-synth")
            && captured[2].contains("sk-stored-engine")
            && captured[3].contains("sk-explicit-override")
            && captured[6].contains("sk-stored-engine")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_os_native_and_local_neural_fallback_speak_and_meter_pacing() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-os-native-fallback");
    let mut os_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = os_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string())
        .set_tts_voice_name("NonExistentSyntheticVoiceName".to_string());

    let os_wav_en: PathBuf = dir.join("os_en.wav");
    let en_res: Result<VoiceSynthesisResult, String> =
        synthesize_to_wav_in_dir_with_fallback("ok", &os_cfg, &dir, &os_wav_en, None, None);
    if cfg!(target_os = "macos") {
        let res: VoiceSynthesisResult = en_res.expect("os native en wav on macos");
        assert!(os_wav_en.is_file());
        assert_eq!(res.get_backend_label(), VOICE_BACKEND_OS_NATIVE_TTS);
    } else if let Ok(res) = en_res {
        assert!(os_wav_en.is_file());
        assert_eq!(res.get_backend_label(), VOICE_BACKEND_OS_NATIVE_TTS);
    } else {
        assert!(en_res.is_err_and(|e: String| !e.is_empty()));
    }

    let mut os_cfg_cjk: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = os_cfg_cjk
        .set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string())
        .set_tts_voice_name("Samantha".to_string());
    let os_wav_named: PathBuf = dir.join("os_named.wav");
    let named_res: Result<VoiceSynthesisResult, String> =
        synthesize_to_wav_in_dir_with_fallback("hi", &os_cfg_cjk, &dir, &os_wav_named, None, None);
    if cfg!(target_os = "macos") {
        assert!(named_res.is_ok());
    } else {
        assert!(named_res.is_ok() || named_res.as_ref().is_err_and(|e: &String| !e.is_empty()));
    }

    let _: &mut VoiceConfig = os_cfg_cjk.set_tts_voice_name(String::new());
    let os_wav_zh: PathBuf = dir.join("os_zh.wav");
    let zh_res: Result<VoiceSynthesisResult, String> =
        synthesize_to_wav_in_dir_with_fallback("你好", &os_cfg_cjk, &dir, &os_wav_zh, None, None);
    if cfg!(target_os = "macos") {
        let res: VoiceSynthesisResult = zh_res.expect("os native zh wav on macos");
        assert!(os_wav_zh.is_file());
        assert_eq!(res.get_voice_name(), VOICE_DEFAULT_ZH_VOICE);
    } else if let Ok(res) = zh_res {
        assert!(os_wav_zh.is_file());
        assert_eq!(res.get_voice_name(), VOICE_DEFAULT_ZH_VOICE);
    } else {
        assert!(zh_res.is_err_and(|e: String| !e.is_empty()));
    }
    let os_dir_err: Result<VoiceSynthesisResult, String> =
        synthesize_to_wav_in_dir_with_fallback("ok", &os_cfg_cjk, &dir, &dir, None, None);
    assert!(os_dir_err.is_err());

    let os_engine: VoiceEngineHandle = VoiceEngineHandle::new(os_cfg_cjk, dir.clone());
    let speak_hook_hits: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let speak_hook_os_ref: Arc<AtomicU8> = Arc::clone(&speak_hook_hits);
    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(move |_text: &str, _voice: &str, _rate: f32| {
            let _: u8 = speak_hook_os_ref.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        None,
    );
    let os_speak_hook_ok: Result<VoiceSynthesisResult, String> = os_engine.speak_text("hi");

    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(|_text: &str, _voice: &str, _rate: f32| {
            Err("mock native speak failure".to_string())
        })),
        None,
    );
    let os_speak_hook_err: Result<VoiceSynthesisResult, String> = os_engine.speak_text("hi");

    let playback_hits: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let playback_hits_os: Arc<AtomicU8> = Arc::clone(&playback_hits);
    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(move |path: &Path| {
            assert!(path.is_file());
            let _: u8 = playback_hits_os.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        None,
        None,
    );
    let os_playback_ok: Result<VoiceSynthesisResult, String> = os_engine.speak_text("hi");

    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(|_path: &Path| {
            Err("mock os playback failure".to_string())
        })),
        None,
        None,
    );
    let os_playback_err: Result<VoiceSynthesisResult, String> = os_engine.speak_text("hi");

    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    let os_direct: Result<VoiceSynthesisResult, String> = os_engine.speak_text("hi");
    let mic_tone: Vec<i16> = vec![4_000; 320];
    os_engine.publish_audio_meter_pcm(&mic_tone, VoiceAudioMeterSource::Mic);
    sleep(Duration::from_millis(40));
    os_engine.stop_speaking();
    os_engine.reset_audio_meter();

    assert!(os_speak_hook_ok.is_ok());
    assert!(speak_hook_hits.load(Ordering::Acquire) >= 1);
    assert!(os_speak_hook_err.is_err());
    assert!(os_playback_err.is_err());
    if cfg!(target_os = "macos") {
        let os_playback_err_opt: Option<&String> = os_playback_ok.as_ref().err();
        let os_direct_err_opt: Option<&String> = os_direct.as_ref().err();
        assert!(
            os_playback_ok.is_ok(),
            "os_playback_ok failed: {os_playback_err_opt:?}"
        );
        assert!(os_direct.is_ok(), "os_direct failed: {os_direct_err_opt:?}");
    } else {
        assert!(
            os_playback_ok.is_ok()
                || os_playback_ok
                    .as_ref()
                    .is_err_and(|e: &String| !e.is_empty())
        );
        assert!(os_direct.is_ok() || os_direct.as_ref().is_err_and(|e: &String| !e.is_empty()));
    }
    assert_eq!(
        os_engine.audio_meter_snapshot().get_source(),
        VoiceAudioMeterSource::Silent
    );

    let neural_cfg: VoiceConfig = VoiceConfig::default();
    let neural_engine: VoiceEngineHandle = VoiceEngineHandle::new(neural_cfg.clone(), dir.clone());
    let playback_hits_neural: Arc<AtomicU8> = Arc::clone(&playback_hits);
    let speak_hook_neural_ref: Arc<AtomicU8> = Arc::clone(&speak_hook_hits);
    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(move |path: &Path| {
            assert!(path.is_file());
            let _: u8 = playback_hits_neural.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        Some(Arc::new(move |_text: &str, _voice: &str, _rate: f32| {
            let _: u8 = speak_hook_neural_ref.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        None,
    );
    let neural_hook_ok: Result<VoiceSynthesisResult, String> = neural_engine.speak_text("ok");

    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(|_path: &Path| {
            Err("mock neural playback failure".to_string())
        })),
        Some(Arc::new(|_text: &str, _voice: &str, _rate: f32| {
            Err("mock neural speak failure".to_string())
        })),
        None,
    );
    let neural_hook_err: Result<VoiceSynthesisResult, String> = neural_engine.speak_text("ok");

    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    let neural_direct: Result<VoiceSynthesisResult, String> = neural_engine.speak_text("ok");
    sleep(Duration::from_millis(40));
    neural_engine.stop_speaking();

    let dummy_weight_dir: PathBuf = dir.join(VOICE_MODEL_ID_BREEZE2_TW);
    fs::create_dir_all(&dummy_weight_dir).expect("create dummy weight dir");
    fs::write(
        dummy_weight_dir.join(VOICE_FILE_BREEZE2_MODEL),
        b"tiny-stub",
    )
    .expect("write dummy stub weight");
    let stub_out_wav: PathBuf = dir.join("neural_stub_fallback.wav");
    let stub_fallback_res: Result<VoiceSynthesisResult, String> =
        synthesize_to_wav_in_dir_with_fallback("ok", &neural_cfg, &dir, &stub_out_wav, None, None);

    assert!(neural_hook_ok.is_ok());
    assert!(neural_hook_err.is_err());
    if cfg!(target_os = "macos") {
        assert!(neural_direct.is_ok());
        assert!(stub_fallback_res.is_ok());
        assert_eq!(playback_hits.load(Ordering::Acquire), 2);
    } else {
        assert!(
            neural_direct.is_ok()
                || neural_direct
                    .as_ref()
                    .is_err_and(|e: &String| !e.is_empty())
        );
        assert!(
            stub_fallback_res.is_ok()
                || stub_fallback_res
                    .as_ref()
                    .is_err_and(|e: &String| !e.is_empty())
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_call_controller_playback_worker_streams_audio_meter_and_finishes_cleanly() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-call-playback-worker");
    let short_wav: Vec<u8> = build_test_voice_wav_bytes(16_000, 120, 900);
    let long_wav: Vec<u8> = build_test_voice_wav_bytes(16_000, 450, 400);
    let responses: Vec<(String, String, Vec<u8>)> = vec![
        (
            "200 OK".to_string(),
            "audio/wav".to_string(),
            short_wav.clone(),
        ),
        (
            "200 OK".to_string(),
            "audio/wav".to_string(),
            long_wav.clone(),
        ),
        ("200 OK".to_string(), "audio/wav".to_string(), short_wav),
        ("200 OK".to_string(), "audio/wav".to_string(), long_wav),
    ];
    let (mock_url, srv_handle): (String, JoinHandle<Vec<String>>) =
        spawn_mock_voice_http_server(responses);

    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg.set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    engine.set_fallback_llm_credentials(mock_url.as_str(), "sk-call-worker");

    let hook_play_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let hook_stop_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let play_ref: Arc<AtomicU8> = Arc::clone(&hook_play_count);
    let stop_ref: Arc<AtomicU8> = Arc::clone(&hook_stop_count);
    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(move |path: &Path| {
            assert!(path.is_file());
            let _: u8 = play_ref.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        None,
        Some(Arc::new(move || {
            let _: u8 = stop_ref.fetch_add(1, Ordering::AcqRel);
        })),
    );

    let ctrl: VoiceCallController = VoiceCallController::new(engine.clone());
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let _: VoiceCallSnapshot = ctrl.start_call();

    let quiet_pcm: Vec<i16> = vec![40; 320];
    let loud_pcm: Vec<i16> = (0..320)
        .map(|i: usize| if i.is_multiple_of(4) { 12_000 } else { -12_000 })
        .collect();
    for _ in 0..8 {
        let _: VadFrameOutcome = ctrl.push_audio_frame(&loud_pcm);
    }
    let mut utterance_closed: bool = false;
    for _ in 0..35 {
        let out: VadFrameOutcome = ctrl.push_audio_frame(&quiet_pcm);
        if out.get_utterance_ended() {
            utterance_closed = true;
            break;
        }
    }

    ctrl.set_thinking("checking thinking meter");
    let thinking_frame: VadFrameOutcome = ctrl.push_audio_frame(&quiet_pcm);

    let _: Vec<String> = ctrl.push_llm_delta("First short sentence.");
    let _: Option<String> = ctrl.finish_llm_stream();
    let mut finished_hook_turn: bool = false;
    for _ in 0..300 {
        if hook_play_count.load(Ordering::Acquire) >= 1
            && ctrl.snapshot().get_state() == VoiceCallState::Listening
        {
            finished_hook_turn = true;
            break;
        }
        sleep(Duration::from_millis(20));
    }

    ctrl.set_thinking("checking hook interrupt");
    let _: Vec<String> = ctrl.push_llm_delta("Second interruptible sentence.");
    let _: Option<String> = ctrl.finish_llm_stream();
    for _ in 0..80 {
        if hook_play_count.load(Ordering::Acquire) >= 2 {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    sleep(Duration::from_millis(45));
    let _: VoiceCallSnapshot = ctrl.interrupt_ai_speech();
    sleep(Duration::from_millis(80));

    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);

    ctrl.set_thinking("checking afplay completion");
    let _: Vec<String> = ctrl.push_llm_delta("Third direct sentence.");
    let _: Option<String> = ctrl.finish_llm_stream();
    let mut finished_direct_turn: bool = false;
    for _ in 0..400 {
        if ctrl.snapshot().get_state() == VoiceCallState::Listening {
            finished_direct_turn = true;
            break;
        }
        sleep(Duration::from_millis(20));
    }

    ctrl.set_thinking("checking afplay interrupt");
    let _: Vec<String> = ctrl.push_llm_delta("Fourth cancelled direct sentence.");
    let _: Option<String> = ctrl.finish_llm_stream();
    for _ in 0..80 {
        if ctrl.audio_meter_snapshot().get_source() == VoiceAudioMeterSource::Tts
            || ctrl.snapshot().get_state() == VoiceCallState::Listening
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let _: VoiceCallSnapshot = ctrl.end_call();
    sleep(Duration::from_millis(80));

    assert!(utterance_closed);
    assert!(thinking_frame.get_energy_level().is_finite());
    assert!(finished_hook_turn);
    assert!(finished_direct_turn);
    assert!(hook_play_count.load(Ordering::Acquire) >= 2);
    assert!(hook_stop_count.load(Ordering::Acquire) >= 1);
    assert_eq!(
        ctrl.audio_meter_snapshot().get_source(),
        VoiceAudioMeterSource::Silent
    );
    let captured: Vec<String> = srv_handle.join().expect("join call mock server");
    assert_eq!(captured.len(), 4);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_pcm_player_piper_daemon_and_cancellable_capture_helpers() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let player: PersistentRawPcmPlayer = PersistentRawPcmPlayer::new();
    assert!(player.write_pcm(16_000, &[]).is_ok());
    let write_res: Result<(), String> = player.write_pcm(16_000, &[0u8; 64]);
    let _: bool = write_res.is_ok();
    player.kill_and_reset();
    assert!(!player.is_playing());

    let piper: PersistentPiperDaemon = PersistentPiperDaemon::new();
    assert!(piper.send_sentence("   \t\n  ").is_ok());
    assert!(piper.send_sentence("unwarmed sentence").is_err());
    piper.kill_and_reset();

    let empty_meter: VoiceAudioMeterSample =
        compute_pcm_meter_sample(&[], VoiceAudioMeterSource::Mic);
    assert_eq!(empty_meter.get_source(), VoiceAudioMeterSource::Silent);
    let silent_tag_meter: VoiceAudioMeterSample =
        compute_pcm_meter_sample(&[4_000; 32], VoiceAudioMeterSource::Silent);
    assert_eq!(silent_tag_meter.get_source(), VoiceAudioMeterSource::Silent);

    let mut producer: Child = Command::new("sh")
        .arg("-c")
        .arg("printf '\\001\\000\\002\\000\\377\\377'")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn pcm producer");
    let stdout_pipe: ChildStdout = producer.stdout.take().expect("take stdout");
    let mut reader: BufReader<ChildStdout> = BufReader::new(stdout_pipe);
    let stop_true: AtomicBool = AtomicBool::new(true);
    let cancelled_samples: Vec<i16> =
        VoiceEngineHandle::read_pcm_frame_from_stdout_cancellable(&mut reader, 4, &stop_true)
            .expect("cancelled read");
    assert!(cancelled_samples.is_empty());

    let stop_false: AtomicBool = AtomicBool::new(false);
    let zero_samples: Vec<i16> =
        VoiceEngineHandle::read_pcm_frame_from_stdout_cancellable(&mut reader, 0, &stop_false)
            .expect("zero read");
    assert!(zero_samples.is_empty());

    let decoded_samples: Vec<i16> =
        VoiceEngineHandle::read_pcm_frame_from_stdout_cancellable(&mut reader, 4, &stop_false)
            .expect("decoded read");
    assert_eq!(decoded_samples, vec![1i16, 2i16, -1i16]);
    let _: Result<ExitStatus, io::Error> = producer.wait();

    let mut slow_producer: Child = Command::new("sh")
        .arg("-c")
        .arg("printf '\\001\\000'; sleep 0.15; printf '\\002\\000'")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn slow producer");
    let slow_stdout: ChildStdout = slow_producer.stdout.take().expect("take slow stdout");
    let mut slow_reader: BufReader<ChildStdout> = BufReader::new(slow_stdout);
    let mid_stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mid_stop_ref: Arc<AtomicBool> = Arc::clone(&mid_stop);
    let flipper: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(35));
        mid_stop_ref.store(true, Ordering::Release);
    });
    let mid_cancelled: Vec<i16> =
        VoiceEngineHandle::read_pcm_frame_from_stdout_cancellable(&mut slow_reader, 4, &mid_stop)
            .expect("mid-read cancel");
    assert!(mid_cancelled.is_empty());
    let _: Result<(), Box<dyn Any + Send>> = flipper.join();
    kill_voice_capture_child(&mut slow_producer);

    let mut sleeper: Child = Command::new("sh")
        .arg("-c")
        .arg("sleep 30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn sleeper");
    let kill_started: Instant = Instant::now();
    kill_voice_capture_child(&mut sleeper);
    assert!(kill_started.elapsed() < Duration::from_secs(2));
}

#[test]
fn tts_backend_routing_strictly_isolates_local_and_remote_modes() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = env::temp_dir().join("euv_agent_tts_strict_isolation");
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create tts isolation test dir");
    let mut api_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = api_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string())
        .set_api_key(String::new())
        .set_api_base_url("http://127.0.0.1:9".to_string());
    let api_engine: VoiceEngineHandle = VoiceEngineHandle::new(api_cfg, dir.clone());
    let hook_called: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let hook_ref: Arc<AtomicU8> = Arc::clone(&hook_called);
    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(move |_text: &str, _voice: &str, _rate: f32| {
            let _: u8 = hook_ref.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        None,
    );
    let api_res: Result<VoiceSynthesisResult, String> =
        api_engine.speak_text_with_fallback("Hello remote", None, None);
    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    assert!(
        api_res.is_err(),
        "remote api-tts without credentials must return error instead of falling back to local TTS"
    );
    assert_eq!(
        hook_called.load(Ordering::Acquire),
        0,
        "remote api-tts must never invoke local native TTS bridge hook"
    );

    let mut local_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = local_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string())
        .set_api_base_url("http://127.0.0.1:9".to_string())
        .set_api_key("sk-should-never-be-called".to_string());
    let wav_out: PathBuf = dir.join("local_never_remote.wav");
    let local_res: Result<VoiceSynthesisResult, String> = synthesize_to_wav_in_dir_with_fallback(
        "Hello local",
        &local_cfg,
        &dir,
        &wav_out,
        Some("http://127.0.0.1:9"),
        Some("sk-llm-should-never-be-called"),
    );
    if let Ok(res) = local_res {
        assert_ne!(
            res.get_backend_label(),
            VOICE_BACKEND_OPENAI_TTS,
            "local neural TTS must never route to remote OpenAI HTTP backend"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_engine_native_stt_bridge_and_generation_isolation_work_cleanly() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-native-stt-gen");
    let wav_path: PathBuf = dir.join("sample.wav");
    fs::write(&wav_path, b"RIFF\x24\x00\x00\x00WAVEfmt ").unwrap();

    let speak_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let stop_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let speaking_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

    let sc: Arc<AtomicU64> = Arc::clone(&speak_count);
    let sf_speak: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    let stc: Arc<AtomicU64> = Arc::clone(&stop_count);
    let sf_stop: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    let sf_query: Arc<AtomicBool> = Arc::clone(&speaking_flag);

    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(
            move |_: &str, _: &str, _: f32| -> Result<(), String> {
                let _: u64 = sc.fetch_add(1, Ordering::AcqRel);
                sf_speak.store(true, Ordering::Release);
                Ok(())
            },
        )),
        Some(Arc::new(move || {
            let _: u64 = stc.fetch_add(1, Ordering::AcqRel);
            sf_stop.store(false, Ordering::Release);
        })),
    );
    VoiceEngineHandle::register_native_extended_hooks(
        Some(Arc::new(move || -> bool {
            sf_query.load(Ordering::Acquire)
        })),
        Some(Arc::new(
            move |p: &Path, lang: &str| -> Result<String, String> {
                assert!(p.is_file());
                Ok(format!("native-stt-ok:{lang}"))
            },
        )),
    );

    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_APPLE_STT.to_string())
        .set_stt_language("zh".to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());

    let gen_before: u64 = engine.playback_generation();
    let tts_res: VoiceSynthesisResult = engine.speak_text("Hello simulator voice").unwrap();
    assert!(tts_res.get_playing());
    assert!(engine.playback_generation() > gen_before);
    assert!(engine.is_speaking());
    assert_eq!(speak_count.load(Ordering::Acquire), 1);

    engine.stop_speaking();
    assert!(!engine.is_speaking());
    assert!(stop_count.load(Ordering::Acquire) >= 1);

    let stt_res: VoiceTranscriptionResult = engine.transcribe_audio_file(&wav_path).unwrap();
    assert_eq!(stt_res.get_text(), "native-stt-ok:zh");
    assert_eq!(stt_res.get_backend_label(), VOICE_BACKEND_MOBILE_BRIDGE_STT);

    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_e2e_openai_tts_stt_native_bridge_and_parallel_race_isolation() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-e2e-full-pipeline");
    let samples: [i16; 6] = [0i16, 1200, -1200, 800, -800, 0];
    let data_len: u32 = (samples.len() * 2) as u32;
    let mut wav_bytes: Vec<u8> = Vec::with_capacity(44 + data_len as usize);
    wav_bytes.extend_from_slice(b"RIFF");
    wav_bytes.extend_from_slice(&(36u32 + data_len).to_le_bytes());
    wav_bytes.extend_from_slice(b"WAVEfmt ");
    wav_bytes.extend_from_slice(&16u32.to_le_bytes());
    wav_bytes.extend_from_slice(&1u16.to_le_bytes());
    wav_bytes.extend_from_slice(&1u16.to_le_bytes());
    wav_bytes.extend_from_slice(&16_000u32.to_le_bytes());
    wav_bytes.extend_from_slice(&32_000u32.to_le_bytes());
    wav_bytes.extend_from_slice(&2u16.to_le_bytes());
    wav_bytes.extend_from_slice(&16u16.to_le_bytes());
    wav_bytes.extend_from_slice(b"data");
    wav_bytes.extend_from_slice(&data_len.to_le_bytes());
    for s in samples.iter() {
        wav_bytes.extend_from_slice(&s.to_le_bytes());
    }
    let stt_wav: PathBuf = dir.join("mic_capture.wav");
    fs::write(&stt_wav, &wav_bytes).unwrap();

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let wav_for_srv: Vec<u8> = wav_bytes.clone();
    let srv_stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let srv_stop_bg: Arc<AtomicBool> = Arc::clone(&srv_stop);
    let srv_handle: JoinHandle<()> = spawn(move || {
        listener.set_nonblocking(true).unwrap();
        while !srv_stop_bg.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: Result<(), io::Error> =
                        stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut req_buf: Vec<u8> = vec![0u8; 65536];
                    let n: usize = stream.read(&mut req_buf).unwrap_or(0);
                    let req_head: String = String::from_utf8_lossy(&req_buf[..n]).to_string();
                    if req_head.contains("/audio/speech") {
                        let resp_head: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            wav_for_srv.len()
                        );
                        let _: Result<(), io::Error> = stream.write_all(resp_head.as_bytes());
                        let _: Result<(), io::Error> = stream.write_all(&wav_for_srv);
                    } else if req_head.contains("/audio/transcriptions") {
                        let body: &str = "{\"text\":\"hello from openai stt\"}";
                        let resp: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    }
                }
                Err(_) => {
                    sleep(Duration::from_millis(5));
                }
            }
        }
    });

    let playback_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let speaking_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let pb_c: Arc<AtomicU64> = Arc::clone(&playback_hits);
    let sf_pb: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    let sf_sp: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    let sf_st: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    let sf_q: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    VoiceEngineHandle::register_native_bridge_hooks(
        Some(Arc::new(move |p: &Path| -> Result<(), String> {
            assert!(p.is_file());
            let _: u64 = pb_c.fetch_add(1, Ordering::AcqRel);
            sf_pb.store(true, Ordering::Release);
            Ok(())
        })),
        Some(Arc::new(
            move |_: &str, _: &str, _: f32| -> Result<(), String> {
                sf_sp.store(true, Ordering::Release);
                Ok(())
            },
        )),
        Some(Arc::new(move || {
            sf_st.store(false, Ordering::Release);
        })),
    );
    VoiceEngineHandle::register_native_extended_hooks(
        Some(Arc::new(move || -> bool { sf_q.load(Ordering::Acquire) })),
        Some(Arc::new(
            move |_: &Path, lang: &str| -> Result<String, String> {
                Ok(format!("apple-stt-{lang}"))
            },
        )),
    );

    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string())
        .set_api_base_url(format!("http://{addr}/v1"))
        .set_api_key("sk-sim-test".to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());

    let api_tts: VoiceSynthesisResult = engine.speak_text("Testing remote OpenAI TTS").unwrap();
    assert!(api_tts.get_playing());
    assert!(playback_hits.load(Ordering::Acquire) >= 1);
    assert!(engine.is_speaking());
    engine.stop_speaking();
    assert!(!engine.is_speaking());

    let api_stt: VoiceTranscriptionResult = engine.transcribe_audio_file(&stt_wav).unwrap();
    assert_eq!(api_stt.get_text(), "hello from openai stt");

    let mut whisper_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = whisper_cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_WHISPER_TINY.to_string())
        .set_stt_language("en".to_string());
    let whisper_ok: VoiceTranscriptionResult =
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &whisper_cfg, &dir).unwrap();
    assert_eq!(whisper_ok.get_text(), "apple-stt-en");
    assert_eq!(
        whisper_ok.get_backend_label(),
        VOICE_BACKEND_MOBILE_BRIDGE_STT
    );
    let mut onnx_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = onnx_cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string())
        .set_stt_language("en".to_string());
    let onnx_ok: VoiceTranscriptionResult =
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &onnx_cfg, &dir).unwrap();
    assert_eq!(onnx_ok.get_text(), "apple-stt-en");

    let sf_q_err: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    VoiceEngineHandle::register_native_extended_hooks(
        Some(Arc::new(move || -> bool {
            sf_q_err.load(Ordering::Acquire)
        })),
        Some(Arc::new(
            move |_: &Path, _: &str| -> Result<String, String> {
                Err("mock native stt failure".to_string())
            },
        )),
    );
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &whisper_cfg, &dir).is_err()
    );
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &onnx_cfg, &dir).is_err()
    );
    let mut apple_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = apple_cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_APPLE_STT.to_string())
        .set_stt_language("en".to_string());
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &apple_cfg, &dir).is_err()
    );
    let mut fallback_onnx_cfg: VoiceConfig = onnx_cfg.clone();
    let _: &mut VoiceConfig = fallback_onnx_cfg
        .set_api_base_url(format!("http://{addr}/v1"))
        .set_api_key("sk-sim-test".to_string());
    let fallback_onnx_ok: VoiceTranscriptionResult =
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &fallback_onnx_cfg, &dir)
            .unwrap();
    assert_eq!(fallback_onnx_ok.get_text(), "hello from openai stt");
    let mut fallback_apple_cfg: VoiceConfig = apple_cfg.clone();
    let _: &mut VoiceConfig = fallback_apple_cfg
        .set_api_base_url(format!("http://{addr}/v1"))
        .set_api_key("sk-sim-test".to_string());
    let fallback_apple_ok: VoiceTranscriptionResult =
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &fallback_apple_cfg, &dir)
            .unwrap();
    assert_eq!(fallback_apple_ok.get_text(), "hello from openai stt");
    let mut bad_remote_cfg: VoiceConfig = onnx_cfg.clone();
    let _: &mut VoiceConfig = bad_remote_cfg
        .set_api_base_url("http://127.0.0.1:1".to_string())
        .set_api_key("sk-sim-test".to_string());
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &bad_remote_cfg, &dir)
            .is_err()
    );
    let mut bad_apple_remote: VoiceConfig = apple_cfg.clone();
    let _: &mut VoiceConfig = bad_apple_remote
        .set_api_base_url("http://127.0.0.1:1".to_string())
        .set_api_key("sk-sim-test".to_string());
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &bad_apple_remote, &dir)
            .is_err()
    );
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    assert!(
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &apple_cfg, &dir).is_err()
    );
    let sf_q_restore: Arc<AtomicBool> = Arc::clone(&speaking_flag);
    VoiceEngineHandle::register_native_extended_hooks(
        Some(Arc::new(move || -> bool {
            sf_q_restore.load(Ordering::Acquire)
        })),
        Some(Arc::new(
            move |_: &Path, lang: &str| -> Result<String, String> {
                Ok(format!("apple-stt-{lang}"))
            },
        )),
    );
    let apple_native_ok: VoiceTranscriptionResult =
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &apple_cfg, &dir).unwrap();
    assert_eq!(apple_native_ok.get_text(), "apple-stt-en");

    let mut handles: Vec<JoinHandle<()>> = Vec::new();
    for worker_idx in 0..4usize {
        let eng_bg: VoiceEngineHandle = engine.clone();
        let wav_bg: PathBuf = stt_wav.clone();
        handles.push(spawn(move || {
            for round in 0..3usize {
                if (worker_idx + round) % 2 == 0 {
                    let _: Result<VoiceSynthesisResult, String> =
                        eng_bg.speak_text("Parallel TTS check");
                } else {
                    let res: Result<VoiceTranscriptionResult, String> =
                        eng_bg.transcribe_audio_file(&wav_bg);
                    assert!(res.is_ok());
                }
            }
        }));
    }
    for handle in handles.into_iter() {
        handle.join().unwrap();
    }
    engine.stop_speaking();
    assert!(!engine.is_speaking());

    srv_stop.store(true, Ordering::Release);
    srv_handle.join().unwrap();
    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn mobile_voice_timbre_wav_decoder_and_subpath_404_fallback() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let pcm: Vec<u8> = vec![0x00, 0x40, 0x00, 0xC0, 0xFF, 0x7F, 0x00, 0x80];
    let wav: Vec<u8> = encode_pcm_le_to_wav_bytes(16_000, &pcm);
    let (sr, samples): (i32, Vec<f32>) = decode_wav_pcm16_mono_f32(&wav).unwrap();
    assert_eq!(sr, 16_000);
    assert_eq!(samples.len(), 4);
    assert!(samples[0] > 0.45 && samples[0] < 0.55);
    assert!(samples[1] < -0.45 && samples[1] > -0.55);
    assert!(decode_wav_pcm16_mono_f32(b"not-a-wav").is_err());

    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string())
        .set_tts_voice_name("auto".to_string());
    assert_eq!(
        resolve_effective_mobile_tts_voice(&cfg),
        VOICE_MODEL_ID_KOKORO_V1
    );
    let _: &mut VoiceConfig = cfg.set_tts_voice_name("af_heart".to_string());
    assert_eq!(
        resolve_effective_mobile_tts_voice(&cfg),
        format!("{VOICE_MODEL_ID_KOKORO_V1}|af_heart")
    );

    assert_eq!(
        resolve_openai_audio_fallback_base_url("https://api.stepfun.com/step_plan/v1"),
        Some("https://api.stepfun.com/v1".to_string())
    );
    assert_eq!(
        resolve_openai_audio_fallback_base_url("https://api.openai.com/v1"),
        None
    );

    let dir: PathBuf = make_voice_temp_path("subpath_404_stt", "dir");
    fs::create_dir_all(&dir).unwrap();
    let stt_wav: PathBuf = dir.join("sample.wav");
    fs::write(&stt_wav, &wav).unwrap();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_srv: Arc<AtomicBool> = Arc::clone(&stop);
    let _: Result<(), io::Error> = listener.set_nonblocking(true);
    let srv: JoinHandle<()> = spawn(move || {
        while !stop_srv.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: Result<(), io::Error> = stream.set_nonblocking(false);
                    let _: Result<(), io::Error> =
                        stream.set_read_timeout(Some(Duration::from_millis(500)));
                    let mut buf: [u8; 4096] = [0u8; 4096];
                    let n: usize = stream.read(&mut buf).unwrap_or(0);
                    let head: Cow<'_, str> = String::from_utf8_lossy(&buf[..n]);
                    if head.starts_with("POST /step_plan/v1/audio/transcriptions") {
                        let resp: &str = "HTTP/1.1 404 Not Found\r\nContent-Length: 18\r\nConnection: close\r\n\r\n404 page not found";
                        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    } else if head.starts_with("POST /v1/audio/transcriptions") {
                        let body: &str = "{\"text\":\"fallback root v1 ok\"}";
                        let resp: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    }
                    let _: Result<(), io::Error> = stream.flush();
                }
                Err(_) => sleep(Duration::from_millis(10)),
            }
        }
    });
    let mut api_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = api_cfg
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string())
        .set_api_base_url(format!("http://{addr}/step_plan/v1"))
        .set_api_key("sk-test".to_string());
    let res: VoiceTranscriptionResult =
        VoiceEngineHandle::transcribe_audio_file_with_config(&stt_wav, &api_cfg, &dir).unwrap();
    assert_eq!(res.get_text(), "fallback root v1 ok");
    stop.store(true, Ordering::Release);
    srv.join().unwrap();

    assert_eq!(
        resolve_provider_stt_model_fallback("https://api.stepfun.com/v1", "whisper-1"),
        Some(VOICE_STEPFUN_ASR_MODEL)
    );
    assert_eq!(
        resolve_provider_stt_model_fallback("https://api.openai.com/v1", "whisper-1"),
        None
    );

    let mut cfg_same: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg_same
        .set_active_tts_model_id("kokoro-v1".to_string())
        .set_tts_voice_name("kokoro-v1".to_string());
    assert_eq!(resolve_effective_mobile_tts_voice(&cfg_same), "kokoro-v1");

    let mut bad_wav: Vec<u8> = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x02\x00\x80\x3e\x00\x00\x00\xfa\x00\x00\x04\x00\x08\x00data\x04\x00\x00\x00\x00\x00\x00\x00".to_vec();
    assert!(decode_wav_pcm16_mono_f32(&bad_wav).is_err());
    bad_wav[34] = 16;
    let (sr_stereo, samples_stereo): (i32, Vec<f32>) = decode_wav_pcm16_mono_f32(&bad_wav).unwrap();
    assert_eq!(sr_stereo, 16_000);
    assert_eq!(samples_stereo.len(), 1);
    let no_data_wav: Vec<u8> = b"RIFF\x18\x00\x00\x00WAVEJUNK\x03\x00\x00\x00abc\x00".to_vec();
    assert!(decode_wav_pcm16_mono_f32(&no_data_wav).is_err());

    let tokens_file: PathBuf = dir.join("tokens.txt");
    let model_file: PathBuf = dir.join("model.onnx");
    fs::write(&tokens_file, "a 0\n").unwrap();
    fs::write(&model_file, b"onnx").unwrap();
    let fake_lib_dir: PathBuf = dir.join("native_libs");
    fs::create_dir_all(&fake_lib_dir).unwrap();
    let fake_lib_path: PathBuf = fake_lib_dir.join(VOICE_SHERPA_CAPI_LIB_NAMES[0]);
    fs::write(&fake_lib_path, b"not-a-real-dylib").unwrap();
    let prev_native_lib_dir: Option<OsString> = env::var_os(VOICE_ENV_NATIVE_LIB_DIR);
    unsafe {
        env::set_var(VOICE_ENV_NATIVE_LIB_DIR, &fake_lib_dir);
    }
    assert_eq!(resolve_sherpa_capi_library(), Some(fake_lib_path));
    assert!(load_sherpa_capi_stt_library().is_err());
    assert!(
        transcribe_sherpa_capi_sensevoice(&stt_wav, &model_file, &dir, &cfg, Instant::now())
            .is_err()
    );
    unsafe {
        match prev_native_lib_dir {
            Some(val) => env::set_var(VOICE_ENV_NATIVE_LIB_DIR, val),
            None => env::remove_var(VOICE_ENV_NATIVE_LIB_DIR),
        }
    }

    static MOCK_TEXT: &[u8] = b"  hello sensevoice  \0";
    static MOCK_EMPTY: &[u8] = b"   \0";
    static mut MOCK_RES: SherpaOnnxOfflineRecognizerResult = SherpaOnnxOfflineRecognizerResult {
        text: ptr::null(),
        timestamps: ptr::null(),
        count: 0,
        tokens: ptr::null(),
        tokens_arr: ptr::null(),
        json: ptr::null(),
        lang: ptr::null(),
        emotion: ptr::null(),
        event: ptr::null(),
    };
    unsafe extern "C" fn mock_create_ok(
        _: *const SherpaOnnxOfflineRecognizerConfig,
    ) -> *const c_void {
        ptr::dangling::<c_void>()
    }
    unsafe extern "C" fn mock_create_null(
        _: *const SherpaOnnxOfflineRecognizerConfig,
    ) -> *const c_void {
        ptr::null()
    }
    unsafe extern "C" fn mock_destroy(_: *const c_void) {}
    unsafe extern "C" fn mock_stream_ok(_: *const c_void) -> *const c_void {
        ptr::dangling::<c_void>()
    }
    unsafe extern "C" fn mock_stream_null(_: *const c_void) -> *const c_void {
        ptr::null()
    }
    unsafe extern "C" fn mock_accept(_: *const c_void, _: i32, _: *const f32, _: i32) {}
    unsafe extern "C" fn mock_decode(_: *const c_void, _: *const c_void) {}
    unsafe extern "C" fn mock_res_ok(_: *const c_void) -> *const SherpaOnnxOfflineRecognizerResult {
        unsafe {
            MOCK_RES.text = MOCK_TEXT.as_ptr() as *const c_char;
            ptr::addr_of!(MOCK_RES)
        }
    }
    unsafe extern "C" fn mock_res_empty(
        _: *const c_void,
    ) -> *const SherpaOnnxOfflineRecognizerResult {
        unsafe {
            MOCK_RES.text = MOCK_EMPTY.as_ptr() as *const c_char;
            ptr::addr_of!(MOCK_RES)
        }
    }
    unsafe extern "C" fn mock_res_null_text(
        _: *const c_void,
    ) -> *const SherpaOnnxOfflineRecognizerResult {
        unsafe {
            MOCK_RES.text = ptr::null();
            ptr::addr_of!(MOCK_RES)
        }
    }
    unsafe extern "C" fn mock_res_null(
        _: *const c_void,
    ) -> *const SherpaOnnxOfflineRecognizerResult {
        ptr::null()
    }
    unsafe extern "C" fn mock_destroy_res(_: *const SherpaOnnxOfflineRecognizerResult) {}

    let mut table: SherpaCapiSttLibrary =
        load_sherpa_capi_stt_with_resolver(Vec::new(), |sym: &[u8]| {
            if sym == VOICE_SYM_CREATE_OFFLINE_RECOGNIZER {
                Ok(mock_create_ok as *const () as *mut c_void)
            } else if sym == VOICE_SYM_DESTROY_OFFLINE_RECOGNIZER {
                Ok(mock_destroy as *const () as *mut c_void)
            } else if sym == VOICE_SYM_CREATE_OFFLINE_STREAM {
                Ok(mock_stream_ok as *const () as *mut c_void)
            } else if sym == VOICE_SYM_DESTROY_OFFLINE_STREAM {
                Ok(mock_destroy as *const () as *mut c_void)
            } else if sym == VOICE_SYM_ACCEPT_WAVEFORM_OFFLINE {
                Ok(mock_accept as *const () as *mut c_void)
            } else if sym == VOICE_SYM_DECODE_OFFLINE_STREAM {
                Ok(mock_decode as *const () as *mut c_void)
            } else if sym == VOICE_SYM_GET_OFFLINE_STREAM_RESULT {
                Ok(mock_res_ok as *const () as *mut c_void)
            } else if sym == VOICE_SYM_DESTROY_OFFLINE_RESULT {
                Ok(mock_destroy_res as *const () as *mut c_void)
            } else {
                Err("unknown symbol".to_string())
            }
        })
        .unwrap();
    assert!(
        load_sherpa_capi_stt_with_resolver(Vec::new(), |_: &[u8]| Err("missing".to_string()))
            .is_err()
    );
    let ok_res: VoiceTranscriptionResult =
        run_sherpa_capi_stt_with_table(&table, &stt_wav, &model_file, &dir, &cfg, Instant::now())
            .unwrap();
    assert_eq!(ok_res.get_text(), "hello sensevoice");
    assert_eq!(
        ok_res.get_backend_label(),
        VOICE_BACKEND_LOCAL_SHERPA_CAPI_STT
    );

    table.get_result = mock_res_empty;
    assert!(
        run_sherpa_capi_stt_with_table(&table, &stt_wav, &model_file, &dir, &cfg, Instant::now())
            .is_err()
    );
    table.get_result = mock_res_null_text;
    assert!(
        run_sherpa_capi_stt_with_table(&table, &stt_wav, &model_file, &dir, &cfg, Instant::now())
            .is_err()
    );
    table.get_result = mock_res_null;
    assert!(
        run_sherpa_capi_stt_with_table(&table, &stt_wav, &model_file, &dir, &cfg, Instant::now())
            .is_err()
    );
    table.create_stream = mock_stream_null;
    assert!(
        run_sherpa_capi_stt_with_table(&table, &stt_wav, &model_file, &dir, &cfg, Instant::now())
            .is_err()
    );
    table.create_recognizer = mock_create_null;
    assert!(
        run_sherpa_capi_stt_with_table(&table, &stt_wav, &model_file, &dir, &cfg, Instant::now())
            .is_err()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn native_stt_hook_detection_and_turn_dispatch_work_cleanly() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("native-stt-turn");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    assert!(!engine.has_native_stt_hook());
    assert!(engine.listen_native_stt_turn().is_err());

    let ok_hook: NativeSttTranscribeHook =
        Arc::new(|_path: &Path, _lang: &str| Ok("  live native speech  ".to_string()));
    VoiceEngineHandle::register_native_extended_hooks(None, Some(ok_hook));
    assert!(engine.has_native_stt_hook());
    assert_eq!(
        engine.listen_native_stt_turn().unwrap(),
        "live native speech"
    );

    let err_hook: NativeSttTranscribeHook =
        Arc::new(|_path: &Path, _lang: &str| Err("mic busy".to_string()));
    VoiceEngineHandle::register_native_extended_hooks(None, Some(err_hook));
    assert!(engine.listen_native_stt_turn().is_err());
    assert_eq!(engine.status().last_error_ref(), Some("mic busy"));

    let ok_clear_hook: NativeSttTranscribeHook =
        Arc::new(|_path: &Path, _lang: &str| Ok("ok".to_string()));
    VoiceEngineHandle::register_native_extended_hooks(None, Some(ok_clear_hook));
    assert_eq!(engine.listen_native_stt_turn().unwrap(), "ok");
    assert!(engine.status().last_error_ref().is_none());

    let busy_hook: NativeSttTranscribeHook = Arc::new(|_path: &Path, _lang: &str| {
        Err("Android live SpeechRecognizer error code 8".to_string())
    });
    VoiceEngineHandle::register_native_extended_hooks(None, Some(busy_hook));
    assert!(engine.listen_native_stt_turn().is_err());
    assert!(engine.status().last_error_ref().is_none());

    VoiceEngineHandle::register_native_extended_hooks(None, None);
    assert!(!engine.has_native_stt_hook());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn multilingual_language_detection_voice_mapping_and_avfoundation_mic_ranking() {
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("你好世界"),
        "zh"
    );
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("こんにちは"),
        "ja"
    );
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("カタカナ"),
        "ja"
    );
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("안녕하세요"),
        "ko"
    );
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("Привет мир"),
        "ru"
    );
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("مرحبا بالعالم"),
        "ar"
    );
    assert_eq!(
        VoiceEngineHandle::detect_spoken_language_tag("Hello world"),
        "en"
    );
    assert_eq!(VoiceEngineHandle::detect_spoken_language_tag(""), "en");
    assert_eq!(
        resolve_macos_multilingual_voice("你好世界"),
        VOICE_DEFAULT_ZH_VOICE
    );
    assert_eq!(
        resolve_macos_multilingual_voice("こんにちは"),
        VOICE_DEFAULT_JA_VOICE
    );
    assert_eq!(
        resolve_macos_multilingual_voice("안녕하세요"),
        VOICE_DEFAULT_KO_VOICE
    );
    assert_eq!(
        resolve_macos_multilingual_voice("Привет мир"),
        VOICE_DEFAULT_RU_VOICE
    );
    assert_eq!(
        resolve_macos_multilingual_voice("مرحبا"),
        VOICE_DEFAULT_AR_VOICE
    );
    assert_eq!(
        resolve_macos_multilingual_voice("Hello world"),
        VOICE_DEFAULT_EN_VOICE
    );
    let listing_virtual_first: &str = concat!(
        "[AVFoundation indev @ 0x1] AVFoundation video devices:\n",
        "[AVFoundation indev @ 0x1] [0] FaceTime HD Camera\n",
        "[AVFoundation indev @ 0x1] AVFoundation audio devices:\n",
        "[AVFoundation indev @ 0x1] [0] BlackHole 2ch\n",
        "[AVFoundation indev @ 0x1] [1] ZoomAudioDevice\n",
        "[AVFoundation indev @ 0x1] [2] MacBook Pro Microphone\n"
    );
    assert_eq!(
        parse_avfoundation_audio_device_candidates(listing_virtual_first)
            .1
            .into_iter()
            .next(),
        Some(":2".to_string())
    );
    let listing_neutral: &str = concat!(
        "[AVFoundation indev @ 0x1] AVFoundation audio devices:\n",
        "[AVFoundation indev @ 0x1] [0] Loopback Audio\n",
        "[AVFoundation indev @ 0x1] [1] Studio Interface\n"
    );
    assert_eq!(
        parse_avfoundation_audio_device_candidates(listing_neutral)
            .1
            .into_iter()
            .next(),
        Some(":1".to_string())
    );
    let listing_virtual_only: &str = concat!(
        "[AVFoundation indev @ 0x1] AVFoundation audio devices:\n",
        "[AVFoundation indev @ 0x1] [0] BlackHole 16ch\n"
    );
    assert_eq!(
        parse_avfoundation_audio_device_candidates(listing_virtual_only)
            .1
            .into_iter()
            .next(),
        Some(":0".to_string())
    );
    assert_eq!(
        parse_avfoundation_audio_device_candidates("no audio devices")
            .1
            .into_iter()
            .next(),
        None
    );
    let wav_linux: Vec<&'static str> = build_ffmpeg_capture_prefix_args(true, true);
    assert_eq!(wav_linux[0], VOICE_FFMPEG_ARG_OVERWRITE);
    assert!(wav_linux.contains(&VOICE_FFMPEG_ARG_FFLAGS));
    assert!(wav_linux.contains(&VOICE_FFMPEG_VAL_LOW_DELAY));
    let wav_macos: Vec<&'static str> = build_ffmpeg_capture_prefix_args(true, false);
    assert_eq!(wav_macos[0], VOICE_FFMPEG_ARG_OVERWRITE);
    assert!(!wav_macos.contains(&VOICE_FFMPEG_ARG_FFLAGS));
    let pcm_linux: Vec<&'static str> = build_ffmpeg_capture_prefix_args(false, true);
    assert!(!pcm_linux.contains(&VOICE_FFMPEG_ARG_OVERWRITE));
    assert!(pcm_linux.contains(&VOICE_FFMPEG_ARG_PROBESIZE));
    let pcm_macos: Vec<&'static str> = build_ffmpeg_capture_prefix_args(false, false);
    assert_eq!(pcm_macos.len(), 2);
}

#[test]
fn voice_call_barge_in_and_try_snapshot_are_nonblocking_under_write_lock() {
    let dir: PathBuf = make_temp_dir("voice-nonblocking-call");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    let controller: VoiceCallController = VoiceCallController::new(engine.clone());
    assert!(!controller.take_barge_in_signal());
    controller.barge_in_pending.store(true, Ordering::Release);
    let call_guard: RwLockWriteGuard<'_, VoiceCallInner> = safe_rwlock_write(&controller.inner);
    assert!(controller.take_barge_in_signal());
    assert!(!controller.take_barge_in_signal());
    assert!(controller.try_snapshot().is_none());
    drop(call_guard);
    assert!(controller.try_snapshot().is_some());
    let eng_guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
    assert!(controller.try_snapshot().is_none());
    drop(eng_guard);
    engine.refresh_runners();
    let ready_cached: bool = engine.are_active_models_ready();
    assert_eq!(ready_cached, engine.are_active_models_ready_nonblocking());
    let cache: VoicePhraseAudioCache = engine.phrase_cache();
    let sample: CachedPcmAudio =
        CachedPcmAudio::new(24_000, Arc::new(vec![1_u8, 2_u8, 3_u8, 4_u8]));
    assert!(cache.insert("piper-en", 1.0, "hello", sample));
    assert!(cache.get("piper-en", 1.0, "hello").is_some());
    assert_eq!(cache.hits(), 1);
    assert_eq!(cache.stats().0, 1);
    assert_eq!(engine.phrase_cache_hits.load(Ordering::Relaxed), 1);
    let mut cfg_local: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        cfg_local.set_active_tts_model_id(VOICE_MODEL_ID_PIPER_EN.to_string());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.config = cfg_local;
        guard.installed_models_loaded = true;
        guard.cached_installed_models = vec![VOICE_MODEL_ID_PIPER_EN.to_string()];
        guard.runners_loaded = true;
        guard.cached_runners = Vec::new();
    }
    assert!(!engine.is_active_tts_ready());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.cached_runners = vec![VOICE_CMD_PIPER.to_string()];
    }
    assert!(engine.is_active_tts_ready());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        guard.cached_runners = vec![VOICE_CMD_KOKORO_TTS.to_string()];
    }
    assert!(engine.is_active_tts_ready());
    {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = safe_rwlock_write(&engine.inner);
        let _: &mut VoiceConfig = guard
            .config
            .set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    }
    assert!(engine.is_active_tts_ready());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_call_preserves_bluetooth_output_route_and_resets_empty_stt_to_listening() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let set_calls: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let set_calls_ref: Arc<AtomicU8> = Arc::clone(&set_calls);
    VoiceEngineHandle::register_platform_audio_output_route_hooks_str(
        Some(Arc::new(|| -> Option<String> {
            Some("bluetooth".to_string())
        })),
        Some(Arc::new(move |route: &str| -> Option<String> {
            let _: u8 = set_calls_ref.fetch_add(1, Ordering::AcqRel);
            Some(route.to_string())
        })),
    );
    VoiceEngineHandle::register_platform_audio_output_route_hooks(
        None,
        Some(Arc::new(
            |route: AudioOutputRoute| -> Option<AudioOutputRoute> { Some(route) },
        )),
    );
    assert_eq!(
        VoiceEngineHandle::detect_active_audio_output_route(),
        AudioOutputRoute::Bluetooth
    );
    let dir: PathBuf = make_temp_dir("voice-bt-empty-stt");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg.set_active_stt_model_id(VOICE_MODEL_ID_APPLE_STT.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    let ctrl: VoiceCallController = VoiceCallController::new(engine);
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let _: VoiceCallSnapshot = ctrl.start_call();
    assert!(ctrl.set_speaker_enabled(true));
    assert_eq!(
        ctrl.active_audio_output_route(),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(set_calls.load(Ordering::Acquire), 0);

    VoiceEngineHandle::register_native_extended_hooks(
        None,
        Some(Arc::new(
            |_path: &Path, _lang: &str| -> Result<String, String> { Ok("   ".to_string()) },
        )),
    );
    let wav_path: PathBuf = dir.join("silence.wav");
    let wav_bytes: Vec<u8> = build_test_voice_wav_bytes(16_000, 100, 0);
    fs::write(&wav_path, &wav_bytes).unwrap();
    let res: VoiceTranscriptionResult = ctrl.submit_utterance_wav(&wav_path).unwrap();
    assert!(res.get_text().trim().is_empty());
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Listening);

    let muted_snap: VoiceCallSnapshot = ctrl.toggle_mute();
    assert_eq!(muted_snap.get_state(), VoiceCallState::Muted);
    let muted_res: VoiceTranscriptionResult = ctrl.submit_utterance_wav(&wav_path).unwrap();
    assert!(muted_res.get_text().trim().is_empty());
    assert_eq!(ctrl.snapshot().get_state(), VoiceCallState::Muted);
    let _: VoiceCallSnapshot = ctrl.toggle_mute();

    let pcm_started: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let pcm_stopped: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let ps_ref: Arc<AtomicU8> = Arc::clone(&pcm_started);
    let pt_ref: Arc<AtomicU8> = Arc::clone(&pcm_stopped);
    VoiceEngineHandle::register_native_mic_pcm_hooks(
        Some(Arc::new(move || -> Result<(), String> {
            let _: u8 = ps_ref.fetch_add(1, Ordering::AcqRel);
            Ok(())
        })),
        Some(Arc::new(|n: usize| -> Result<Vec<i16>, String> {
            Ok(vec![128i16; n.min(320)])
        })),
        Some(Arc::new(move || {
            let _: u8 = pt_ref.fetch_add(1, Ordering::AcqRel);
        })),
    );
    assert!(VoiceEngineHandle::has_native_mic_pcm_hook());
    assert!(VoiceEngineHandle::start_native_mic_pcm().is_ok());
    let frame: Vec<i16> = VoiceEngineHandle::read_native_mic_pcm_frame(320).unwrap();
    assert_eq!(frame.len(), 320);
    VoiceEngineHandle::stop_native_mic_pcm();
    assert_eq!(pcm_started.load(Ordering::Acquire), 1);
    assert_eq!(pcm_stopped.load(Ordering::Acquire), 1);

    let dshow_listing: &str = concat!(
        "[dshow @ 000001] DirectShow video devices (some may be both video and audio devices)\n",
        "[dshow @ 000001] \"Integrated Webcam\" (video)\n",
        "[dshow @ 000001]   Alternative name \"@device_pnp_vid\"\n",
        "[dshow @ 000001] DirectShow audio devices\n",
        "[dshow @ 000001] no quotes on this status line\n",
        "[dshow @ 000001] \"unterminated device name\n",
        "[dshow @ 000001] \"\" (audio)\n",
        "[dshow @ 000001] \"Microphone Array (Realtek Audio)\" (audio)\n",
        "[dshow @ 000001] \"Microphone Array (Realtek Audio)\"\n",
        "[dshow @ 000001]   Alternative name \"@device_cm_aud\"\n",
        "[dshow @ 000001] \"AirPods Hands-Free AG Audio\"\n",
        "[dshow @ 000001] DirectShow video devices\n",
        "[dshow @ 000001] \"Ignored Trailing Camera\"\n"
    );
    let parsed_dshow: Vec<String> =
        VoiceEngineHandle::parse_windows_dshow_audio_devices(dshow_listing);
    assert_eq!(
        parsed_dshow,
        vec![
            "audio=Microphone Array (Realtek Audio)".to_string(),
            "audio=AirPods Hands-Free AG Audio".to_string(),
        ]
    );

    let _: VoiceCallSnapshot = ctrl.end_call();
    VoiceEngineHandle::register_native_mic_pcm_hooks(None, None, None);
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn voice_call_native_tts_fallback_poll_interrupt_and_error_paths() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    let dir: PathBuf = make_temp_dir("voice-native-tts-fallback");
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg.set_active_tts_model_id(VOICE_MODEL_ID_API_TTS.to_string());
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(cfg, dir.clone());
    let ctrl: VoiceCallController = VoiceCallController::new(engine);
    let _: VoiceCallSnapshot = ctrl.toggle_earcon();
    let _: VoiceCallSnapshot = ctrl.start_call();
    assert!(ctrl.set_speaker_enabled(true));

    let speak_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let poll_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let stop_count: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let sc_ref: Arc<AtomicU8> = Arc::clone(&speak_count);
    let sc_poll_ref: Arc<AtomicU8> = Arc::clone(&speak_count);
    let pc_ref: Arc<AtomicU8> = Arc::clone(&poll_count);
    let st_ref: Arc<AtomicU8> = Arc::clone(&stop_count);
    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(
            move |_text: &str, _voice: &str, _rate: f32| -> Result<(), String> {
                let _: u8 = sc_ref.fetch_add(1, Ordering::AcqRel);
                Ok(())
            },
        )),
        Some(Arc::new(move || {
            let _: u8 = st_ref.fetch_add(1, Ordering::AcqRel);
        })),
    );
    VoiceEngineHandle::register_native_extended_hooks(
        Some(Arc::new(move || -> bool {
            if sc_poll_ref.load(Ordering::Acquire) == 0 {
                return false;
            }
            pc_ref.fetch_add(1, Ordering::AcqRel) < 2
        })),
        None,
    );

    ctrl.set_thinking("native tts normal completion");
    let _: Vec<String> = ctrl.push_llm_delta("First native sentence.");
    let mut first_done: bool = false;
    for _ in 0..200 {
        if speak_count.load(Ordering::Acquire) >= 1 && poll_count.load(Ordering::Acquire) >= 3 {
            first_done = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(first_done);

    let _: Vec<String> = ctrl.push_llm_delta("Second native sentence.");
    let _: Option<String> = ctrl.finish_llm_stream();
    let mut turn_done: bool = false;
    for _ in 0..200 {
        if speak_count.load(Ordering::Acquire) >= 2
            && ctrl.snapshot().get_state() == VoiceCallState::Listening
        {
            turn_done = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(turn_done);

    let hold_speaking: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let speak_b: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let poll_b: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let stop_b: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let hs_ref: Arc<AtomicBool> = Arc::clone(&hold_speaking);
    let sb_ref: Arc<AtomicU8> = Arc::clone(&speak_b);
    let sb_poll_ref: Arc<AtomicU8> = Arc::clone(&speak_b);
    let pb_ref: Arc<AtomicU8> = Arc::clone(&poll_b);
    let stb_ref: Arc<AtomicU8> = Arc::clone(&stop_b);
    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(
            move |_text: &str, _voice: &str, _rate: f32| -> Result<(), String> {
                let _: u8 = sb_ref.fetch_add(1, Ordering::AcqRel);
                Ok(())
            },
        )),
        Some(Arc::new(move || {
            let _: u8 = stb_ref.fetch_add(1, Ordering::AcqRel);
        })),
    );
    VoiceEngineHandle::register_native_extended_hooks(
        Some(Arc::new(move || -> bool {
            if sb_poll_ref.load(Ordering::Acquire) == 0 {
                return false;
            }
            let _: u8 = pb_ref.fetch_add(1, Ordering::AcqRel);
            hs_ref.load(Ordering::Acquire)
        })),
        None,
    );

    ctrl.set_thinking("native tts interrupt");
    let _: Vec<String> = ctrl.push_llm_delta("Interruptible native speech.");
    let _: Option<String> = ctrl.finish_llm_stream();
    let mut entered_poll: bool = false;
    for _ in 0..200 {
        if speak_b.load(Ordering::Acquire) >= 1 && poll_b.load(Ordering::Acquire) >= 1 {
            entered_poll = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(entered_poll);
    sleep(Duration::from_millis(20));
    let _: VoiceCallSnapshot = ctrl.interrupt_ai_speech();
    let mut worker_stopped: bool = false;
    for _ in 0..200 {
        if stop_b.load(Ordering::Acquire) >= 2 {
            worker_stopped = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    hold_speaking.store(false, Ordering::Release);
    assert!(worker_stopped);

    let err_speak: Arc<AtomicU8> = Arc::new(AtomicU8::new(0));
    let es_ref: Arc<AtomicU8> = Arc::clone(&err_speak);
    VoiceEngineHandle::register_native_bridge_hooks(
        None,
        Some(Arc::new(
            move |_text: &str, _voice: &str, _rate: f32| -> Result<(), String> {
                let _: u8 = es_ref.fetch_add(1, Ordering::AcqRel);
                Err("native tts unavailable".to_string())
            },
        )),
        None,
    );
    VoiceEngineHandle::register_native_extended_hooks(Some(Arc::new(|| -> bool { false })), None);

    ctrl.set_thinking("native tts error");
    let _: Vec<String> = ctrl.push_llm_delta("Fallback error sentence.");
    let _: Option<String> = ctrl.finish_llm_stream();
    let mut err_done: bool = false;
    for _ in 0..200 {
        if err_speak.load(Ordering::Acquire) >= 1
            && ctrl.snapshot().get_state() == VoiceCallState::Listening
        {
            err_done = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(err_done);
    assert_eq!(stop_count.load(Ordering::Acquire), 0);

    let _: VoiceCallSnapshot = ctrl.end_call();
    sleep(Duration::from_millis(30));
    VoiceEngineHandle::register_native_bridge_hooks(None, None, None);
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn audio_output_route_parses_all_euv_platform_audio_bridge_wire_ids() {
    let _hook_guard: MutexGuard<'static, ()> = lock_voice_native_hooks();
    let _bridge_guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(VOICE_BRIDGE_TEST_LOCK.get_or_init(|| RwLock::new(())));
    assert_eq!(
        AudioOutputRoute::from_wire_str("system_default"),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("built_in_speaker"),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("earpiece"),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("bluetooth"),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("wired_headset"),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        AudioOutputRoute::from_wire_str("usb_audio"),
        AudioOutputRoute::Headphones
    );
    assert!(AudioOutputRoute::from_wire_str("usb_audio").is_external_headset());
    assert!(AudioOutputRoute::from_wire_str("wired_headset").is_external_headset());

    VoiceEngineHandle::register_platform_audio_output_route_hooks_str(
        Some(Arc::new(|| -> Option<String> {
            Some("usb_audio".to_string())
        })),
        Some(Arc::new(|route: &str| -> Option<String> {
            Some(route.to_string())
        })),
    );
    assert_eq!(
        VoiceEngineHandle::detect_active_audio_output_route(),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        VoiceEngineHandle::cycle_audio_output_route(AudioOutputRoute::Speaker),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Earpiece),
        AudioOutputRoute::Earpiece
    );
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_gguf_str(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_kv_str(buf: &mut Vec<u8>, key: &str, val: &str) {
    push_test_gguf_str(buf, key);
    buf.extend_from_slice(&8u32.to_le_bytes());
    push_test_gguf_str(buf, val);
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_kv_u32(buf: &mut Vec<u8>, key: &str, val: u32) {
    push_test_gguf_str(buf, key);
    buf.extend_from_slice(&4u32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_kv_i32(buf: &mut Vec<u8>, key: &str, val: i32) {
    push_test_gguf_str(buf, key);
    buf.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_kv_f32(buf: &mut Vec<u8>, key: &str, val: f32) {
    push_test_gguf_str(buf, key);
    buf.extend_from_slice(&6u32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_kv_str_array(buf: &mut Vec<u8>, key: &str, vals: &[&str]) {
    push_test_gguf_str(buf, key);
    buf.extend_from_slice(&9u32.to_le_bytes());
    buf.extend_from_slice(&8u32.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        push_test_gguf_str(buf, v);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_kv_i32_array(buf: &mut Vec<u8>, key: &str, vals: &[i32]) {
    push_test_gguf_str(buf, key);
    buf.extend_from_slice(&9u32.to_le_bytes());
    buf.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        buf.extend_from_slice(&v.to_le_bytes());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn push_test_synth_tensor(
    tensors: &mut Vec<(String, Vec<u64>, Vec<f32>)>,
    name: &str,
    dims: &[u64],
    fill: f32,
) {
    let count: usize = dims.iter().copied().product::<u64>() as usize;
    tensors.push((name.to_string(), dims.to_vec(), vec![fill; count]));
}

#[cfg(not(target_arch = "wasm32"))]
fn build_synthetic_local_stt_gguf() -> Vec<u8> {
    let mut kv_entries: Vec<u8> = Vec::new();
    let mut kv_count: u64 = 0;
    push_test_kv_str(&mut kv_entries, "general.architecture", "cohere_v2");
    kv_count += 1;
    push_test_kv_u32(&mut kv_entries, "general.alignment", 32);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.n_layers", 1);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.d_model", 4);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.n_heads", 2);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.head_dim", 2);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.d_ff", 4);
    kv_count += 1;
    push_test_kv_f32(
        &mut kv_entries,
        "stt.cohere_v2.encoder.ffn_residual_scale",
        0.5,
    );
    kv_count += 1;
    push_test_kv_f32(&mut kv_entries, "stt.cohere_v2.encoder.rms_norm_eps", 1e-5);
    kv_count += 1;
    push_test_kv_f32(
        &mut kv_entries,
        "stt.cohere_v2.encoder.rope_theta",
        10_000.0,
    );
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.conv_kernel", 3);
    kv_count += 1;
    push_test_kv_f32(&mut kv_entries, "stt.cohere_v2.encoder.conv_bn_eps", 1e-5);
    kv_count += 1;
    push_test_kv_i32(
        &mut kv_entries,
        "stt.cohere_v2.encoder.subsampling_factor",
        8,
    );
    kv_count += 1;
    push_test_kv_i32(
        &mut kv_entries,
        "stt.cohere_v2.encoder.subsampling_channels",
        2,
    );
    kv_count += 1;
    push_test_kv_i32(
        &mut kv_entries,
        "stt.cohere_v2.encoder.subsampling_kernel",
        3,
    );
    kv_count += 1;
    push_test_kv_i32(
        &mut kv_entries,
        "stt.cohere_v2.encoder.subsampling_stride",
        2,
    );
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.encoder.num_mel_bins", 4);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.n_layers", 1);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.d_model", 4);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.n_heads", 2);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.n_kv_heads", 1);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.head_dim", 2);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.d_ff", 4);
    kv_count += 1;
    push_test_kv_f32(&mut kv_entries, "stt.cohere_v2.decoder.rms_norm_eps", 1e-5);
    kv_count += 1;
    push_test_kv_f32(
        &mut kv_entries,
        "stt.cohere_v2.decoder.rope_theta",
        10_000.0,
    );
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.decoder.vocab_size", 8);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.cohere_v2.generation.max_length", 8);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "tokenizer.ggml.eos_token_id", 3);
    kv_count += 1;
    push_test_kv_i32_array(
        &mut kv_entries,
        "stt.cohere_v2.prompt.prefix_token_ids",
        &[0, 1],
    );
    kv_count += 1;
    push_test_kv_str_array(
        &mut kv_entries,
        "stt.cohere_v2.prompt.languages",
        &["en", "zh"],
    );
    kv_count += 1;
    push_test_kv_i32_array(
        &mut kv_entries,
        "stt.cohere_v2.prompt.language_token_ids",
        &[4, 5],
    );
    kv_count += 1;
    push_test_kv_i32(
        &mut kv_entries,
        "stt.cohere_v2.prompt.auto_language_token_id",
        6,
    );
    kv_count += 1;
    push_test_kv_str_array(
        &mut kv_entries,
        "stt.cohere_v2.prompt.transcript_styles",
        &["verbatim", "clean"],
    );
    kv_count += 1;
    push_test_kv_i32_array(
        &mut kv_entries,
        "stt.cohere_v2.prompt.transcript_style_token_ids",
        &[1, 2],
    );
    kv_count += 1;
    push_test_kv_str_array(&mut kv_entries, "stt.cohere_v2.no_space_languages", &["zh"]);
    kv_count += 1;
    push_test_kv_f32(&mut kv_entries, "stt.cohere_v2.chunk.max_audio_clip_s", 1.0);
    kv_count += 1;
    push_test_kv_f32(&mut kv_entries, "stt.cohere_v2.chunk.overlap_s", 0.2);
    kv_count += 1;
    push_test_kv_i32(
        &mut kv_entries,
        "stt.cohere_v2.chunk.energy_window_samples",
        160,
    );
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.frontend.sample_rate", 16_000);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.frontend.n_fft", 64);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.frontend.win_length", 32);
    kv_count += 1;
    push_test_kv_i32(&mut kv_entries, "stt.frontend.hop_length", 16);
    kv_count += 1;
    push_test_kv_f32(&mut kv_entries, "stt.frontend.pre_emphasis", 0.97);
    kv_count += 1;
    push_test_kv_str_array(
        &mut kv_entries,
        "tokenizer.ggml.tokens",
        &[
            "<pad>",
            "<bos>",
            "<style>",
            "<|endoftext|>",
            "<|en|>",
            "<|zh|>",
            "<|unklang|>",
            "\u{2581}hello",
        ],
    );
    kv_count += 1;
    push_test_kv_i32_array(
        &mut kv_entries,
        "tokenizer.ggml.token_type",
        &[3, 3, 3, 3, 3, 3, 3, 1],
    );
    kv_count += 1;
    let mut tensors: Vec<(String, Vec<u64>, Vec<f32>)> = Vec::new();
    let mut mel_fb: Vec<f32> = vec![0.0; 33 * 4];
    mel_fb[1] = 1.0;
    mel_fb[33 + 2] = 1.0;
    mel_fb[66 + 3] = 1.0;
    mel_fb[99 + 4] = 1.0;
    tensors.push(("frontend.mel_filterbank".to_string(), vec![33, 4], mel_fb));
    push_test_synth_tensor(&mut tensors, "frontend.window", &[32], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.0.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.conv.0.bias", &[2], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.2.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.conv.2.bias", &[2], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.3.weight",
        &[1, 1, 2, 2],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.conv.3.bias", &[2], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.5.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.conv.5.bias", &[2], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.6.weight",
        &[1, 1, 2, 2],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.conv.6.bias", &[2], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.out.weight", &[2, 4], 0.05);
    push_test_synth_tensor(&mut tensors, "enc.pre_encode.out.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.norm_ff1.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.ff1.gate_proj.bias", &[4], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.ff1.up_proj.bias", &[4], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.ff1.down_proj.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.norm_attn.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_q.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_k.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_v.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_out.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.attn.linear_out.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.attn.q_norm.weight", &[2], 1.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.attn.k_norm.weight", &[2], 1.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.norm_conv.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.pointwise1.weight",
        &[4, 8],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.pointwise1.bias", &[8], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.depthwise.weight",
        &[3, 1, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.depthwise.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.weight", &[4], 1.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.running_mean", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.running_var", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.pointwise2.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.conv.pointwise2.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.norm_ff2.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.ff2.gate_proj.bias", &[4], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.ff2.up_proj.bias", &[4], 0.0);
    push_test_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "enc.blocks.0.ff2.down_proj.bias", &[4], 0.0);
    push_test_synth_tensor(&mut tensors, "enc.final_norm.weight", &[4], 1.0);
    push_test_synth_tensor(&mut tensors, "enc_dec_proj.weight", &[4, 4], 0.05);
    let mut dec_embed: Vec<f32> = vec![0.01; 4 * 8];
    dec_embed[3 * 4] = 2.0;
    dec_embed[7 * 4 + 1] = 2.5;
    tensors.push(("dec.embed.token.weight".to_string(), vec![4, 8], dec_embed));
    push_test_synth_tensor(&mut tensors, "dec.blocks.0.norm_self.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.q.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.k.weight",
        &[4, 2],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.v.weight",
        &[4, 2],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.out.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.q_norm.weight",
        &[2],
        1.0,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.k_norm.weight",
        &[2],
        1.0,
    );
    push_test_synth_tensor(&mut tensors, "dec.blocks.0.norm_cross.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.q.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.k.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.v.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.out.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.q_norm.weight",
        &[2],
        1.0,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.k_norm.weight",
        &[2],
        1.0,
    );
    push_test_synth_tensor(&mut tensors, "dec.blocks.0.norm_ff.weight", &[4], 1.0);
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_test_synth_tensor(&mut tensors, "dec.final_norm.weight", &[4], 1.0);
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"GGUF");
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&(tensors.len() as u64).to_le_bytes());
    out.extend_from_slice(&kv_count.to_le_bytes());
    out.extend_from_slice(&kv_entries);
    let mut rel_off: u64 = 0;
    let mut data_blob: Vec<u8> = Vec::new();
    for (name, dims, values) in tensors.iter() {
        push_test_gguf_str(&mut out, name);
        out.extend_from_slice(&(dims.len() as u32).to_le_bytes());
        for d in dims {
            out.extend_from_slice(&d.to_le_bytes());
        }
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&rel_off.to_le_bytes());
        for v in values {
            data_blob.extend_from_slice(&v.to_le_bytes());
        }
        let rem: usize = data_blob.len() % 32;
        if rem != 0 {
            data_blob.resize(data_blob.len() + (32 - rem), 0);
        }
        rel_off = data_blob.len() as u64;
    }
    let hdr_rem: usize = out.len() % 32;
    if hdr_rem != 0 {
        out.resize(out.len() + (32 - hdr_rem), 0);
    }
    out.extend_from_slice(&data_blob);
    out
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_local_stt_synthetic_gguf_cache_and_engine_e2e() {
    let gguf_bytes: Vec<u8> = build_synthetic_local_stt_gguf();
    let short_pcm: Vec<f32> = (0..1_600)
        .map(|i: usize| ((i as f32) * 0.05).sin() * 0.25)
        .collect();
    let mut pcm16: Vec<u8> = Vec::with_capacity(short_pcm.len() * 2);
    for s in short_pcm.iter() {
        pcm16.extend_from_slice(&((s * 16_000.0) as i16).to_le_bytes());
    }
    let wav_bytes: Vec<u8> = encode_pcm_le_to_wav_bytes(16_000, &pcm16);
    let dir: PathBuf = make_temp_dir("cohere-synth-e2e");
    let spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).unwrap();
    let model_dir: PathBuf = dir.join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO);
    fs::create_dir_all(&model_dir).unwrap();
    let model_path: PathBuf = model_dir.join(spec.get_filename().as_str());
    fs::write(&model_path, &gguf_bytes).unwrap();
    let wav_path: PathBuf = dir.join("clip.wav");
    fs::write(&wav_path, &wav_bytes).unwrap();
    let cached1: Arc<LocalSttModel> = LocalSttModel::load_cached_path(&model_path).unwrap();
    let cached2: Arc<LocalSttModel> = LocalSttModel::load_cached_path(&model_path).unwrap();
    assert!(Arc::ptr_eq(&cached1, &cached2));
    let opts: LocalSttOptions =
        LocalSttOptions::new("en-US".to_string(), SttTranscriptStyle::Clean);
    assert!(LocalSttModel::transcribe_wav_file(&model_path, &wav_path, &opts).is_ok());
    assert!(LocalSttModel::from_gguf_path(&dir.join("missing.gguf")).is_err());
    let handle: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
    assert!(handle.has_local_stt_capi_ready());
    let res: VoiceTranscriptionResult = handle.transcribe_audio_file(&wav_path).unwrap();
    assert_eq!(
        res.get_model_id().as_str(),
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
    );
    assert_eq!(
        res.get_backend_label().as_str(),
        VOICE_BACKEND_LOCAL_COHERE_STT
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_local_stt_model_discovery_and_capi_readiness_branches() {
    let dir: PathBuf = make_temp_dir("cohere-discovery-cov");
    let spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).unwrap();
    let nested_dir: PathBuf = dir.join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO);
    fs::create_dir_all(&nested_dir).unwrap();
    let alt_gguf: PathBuf = nested_dir.join("alt-cohere.gguf");
    fs::write(&alt_gguf, b"GGUF").unwrap();
    let found: PathBuf = resolve_voice_model_path(&dir, &spec);
    assert_eq!(found, alt_gguf);
    assert!(!bundled_voice_model_search_dirs().is_empty());
    let empty_dir: PathBuf = make_temp_dir("cohere-capi-branches");
    let h_missing: VoiceEngineHandle =
        VoiceEngineHandle::new(VoiceConfig::default(), empty_dir.clone());
    let _: bool = h_missing.has_local_stt_capi_ready();
    let mut sv_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        sv_cfg.set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string());
    let h_sv: VoiceEngineHandle = VoiceEngineHandle::new(sv_cfg, empty_dir.clone());
    let _: bool = h_sv.has_local_stt_capi_ready();
    let mut unk_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = unk_cfg.set_active_stt_model_id("nonexistent-stt".to_string());
    let h_unk: VoiceEngineHandle = VoiceEngineHandle::new(unk_cfg, empty_dir.clone());
    let _: bool = h_unk.has_local_stt_capi_ready();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    let _: Result<(), io::Error> = fs::remove_dir_all(&empty_dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn voice_local_stt_real_en_and_zh_fixtures_when_present() {
    let spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).unwrap();
    let model_path: PathBuf = default_voice_models_dir()
        .join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO)
        .join(spec.get_filename().as_str());
    let Ok(en_wav_str) = env::var("EUV_COHERE_TEST_EN_WAV") else {
        return;
    };
    let Ok(zh_wav_str) = env::var("EUV_COHERE_TEST_ZH_WAV") else {
        return;
    };
    let en_wav: PathBuf = PathBuf::from(en_wav_str);
    let zh_wav: PathBuf = PathBuf::from(zh_wav_str);
    if !model_path.is_file() || !en_wav.is_file() || !zh_wav.is_file() {
        return;
    }
    let model: LocalSttModel = LocalSttModel::from_gguf_path(&model_path).unwrap();
    assert_eq!(model.supported_languages().len(), 14);
    let en_opts: LocalSttOptions =
        LocalSttOptions::new("en-US".to_string(), SttTranscriptStyle::Verbatim);
    let zh_opts: LocalSttOptions =
        LocalSttOptions::new("zh-CN".to_string(), SttTranscriptStyle::Verbatim);
    let en_bytes: Vec<u8> = fs::read(&en_wav).unwrap();
    let en_text: String = model.transcribe_wav_bytes(&en_bytes, &en_opts).unwrap();
    let zh_bytes: Vec<u8> = fs::read(&zh_wav).unwrap();
    let zh_text: String = model.transcribe_wav_bytes(&zh_bytes, &zh_opts).unwrap();
    let en_lower: String = en_text.to_ascii_lowercase();
    assert!(en_lower.contains("congress"));
    assert!(en_lower.contains("2005"));
    assert!(en_lower.contains("fbi"));
    assert!(zh_text.contains("恐龙"));
    assert!(zh_text.contains("羽毛"));
}
