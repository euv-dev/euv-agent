use super::*;

#[test]
fn open_source_voice_catalog_has_zero_os_builtins_and_migrates_legacy_config() {
    let catalog: Vec<BuiltInVoiceModelSpec> = builtin_voice_model_catalog();
    assert_eq!(catalog.len(), 11);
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
    assert_eq!(tts_count, 6);
    assert_eq!(stt_count, 5);
    assert!(find_voice_model_spec(VOICE_MODEL_ID_BREEZE2_TW).is_some());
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
        VOICE_MODEL_ID_BREEZE2_TW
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
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert_eq!(
        snap.get_active_stt_model().as_str(),
        VOICE_MODEL_ID_SENSEVOICE_SMALL
    );
    let missing_err: String = handle.speak_text("测试本地开源模型").unwrap_err();
    assert!(missing_err.contains(VOICE_MODEL_ID_BREEZE2_TW));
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
            assert!(
                !trimmed.contains("Command::new(\"say\")"),
                "forbidden macOS say fallback in {}",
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
        find_voice_model_spec(VOICE_MODEL_ID_KOKORO_V1).unwrap();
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
    let dir: PathBuf = make_temp_dir("voice-local-rate-fallback");
    let spec: BuiltInVoiceModelSpec = find_voice_model_spec(VOICE_MODEL_ID_PIPER_ZH).unwrap();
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
    assert!(result.is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn live_kokoro_tts_synthesis_produces_playable_wav_when_local_model_is_installed() {
    let models_dir: PathBuf = default_voice_models_dir();
    let kokoro_spec: BuiltInVoiceModelSpec =
        find_voice_model_spec(VOICE_MODEL_ID_KOKORO_V1).unwrap();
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
    let copied: usize = copy_dir_non_destructive(&src, &dst).unwrap();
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
    let models_dir: PathBuf = default_voice_models_dir();
    let breeze_spec: BuiltInVoiceModelSpec =
        find_voice_model_spec(VOICE_MODEL_ID_BREEZE2_TW).unwrap();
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
    register_platform_audio_output_route_hooks(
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
        detect_active_audio_output_route(),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        set_audio_output_route(AudioOutputRoute::Speaker),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        detect_active_audio_output_route(),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        cycle_audio_output_route(AudioOutputRoute::Speaker),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        cycle_audio_output_route(AudioOutputRoute::Earpiece),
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

    register_platform_audio_output_route_hooks(None, None);

    let missing_wav: PathBuf = dir.join("does_not_exist.wav");
    assert!(play_wav_file(&missing_wav).is_err());
    let empty_wav: PathBuf = dir.join("empty.wav");
    fs::write(&empty_wav, b"").expect("write empty wav");
    assert!(play_wav_file(&empty_wav).is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
