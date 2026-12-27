use super::*;

#[test]
fn voice_config_defaults_to_open_source_models_migrates_legacy_ids_and_clamps_rate() {
    assert_eq!(PLUGIN_ID_BUILTIN_VOICE, "builtin.voice");
    let def: VoiceConfig = VoiceConfig::default().sanitized();
    assert_eq!(
        def.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert_eq!(def.get_tts_voice_name().as_str(), VOICE_DEFAULT_TW_VOICE);
    assert_eq!(
        def.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
    );
    assert!((def.get_tts_rate() - VOICE_TTS_RATE_DEFAULT).abs() < f32::EPSILON);
    assert!(!def.get_auto_speak_replies());
    assert!(!def.get_auto_submit_dictation());
    let mut legacy: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = legacy
        .set_active_tts_model_id(VOICE_MODEL_ID_OS_TTS_ZH.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_APPLE_STT.to_string())
        .set_tts_rate(9.5)
        .set_stt_language(String::new())
        .set_api_base_url(String::new())
        .set_api_tts_model(String::new())
        .set_api_stt_model(String::new());
    let migrated: VoiceConfig = legacy.sanitized();
    assert_eq!(
        migrated.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert_eq!(
        migrated.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
    );
    assert!((migrated.get_tts_rate() - VOICE_TTS_RATE_MAX).abs() < f32::EPSILON);
    assert_eq!(
        migrated.get_stt_language().as_str(),
        VOICE_DEFAULT_STT_LANGUAGE
    );
    let mut legacy_en: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = legacy_en
        .set_active_tts_model_id(VOICE_MODEL_ID_OS_TTS_EN.to_string())
        .set_active_stt_model_id("local-whisper-tiny".to_string());
    let migrated_en: VoiceConfig = legacy_en.sanitized();
    assert_eq!(
        migrated_en.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert_eq!(
        migrated_en.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_WHISPER_TINY
    );
    let mut legacy_sv: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        legacy_sv.set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string());
    assert_eq!(
        legacy_sv.sanitized().get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
    );
    let mut legacy_kokoro: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig =
        legacy_kokoro.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_82M.to_string());
    assert_eq!(
        legacy_kokoro.sanitized().get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_KOKORO_V1
    );
    let mut explicit_kokoro: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = explicit_kokoro
        .set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string())
        .set_tts_voice_name("zf_xiaoxiao".to_string());
    let sanitized_kokoro: VoiceConfig = explicit_kokoro.sanitized();
    assert_eq!(
        sanitized_kokoro.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_KOKORO_V1
    );
    assert_eq!(
        sanitized_kokoro.get_tts_voice_name().as_str(),
        "zf_xiaoxiao"
    );
    let _: &mut VoiceConfig = legacy.set_tts_rate(0.1);
    assert!((legacy.sanitized().get_tts_rate() - VOICE_TTS_RATE_MIN).abs() < f32::EPSILON);
    let _: &mut VoiceConfig = legacy.set_tts_rate(f32::NAN);
    assert!((legacy.sanitized().get_tts_rate() - VOICE_TTS_RATE_DEFAULT).abs() < f32::EPSILON);
    let encoded: String = serde_json::to_string(&migrated).unwrap();
    let decoded: VoiceConfig = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, migrated);
    let status: VoiceEngineStatus = VoiceEngineStatus::new(
        false,
        false,
        VOICE_MODEL_ID_KOKORO_V1.to_string(),
        VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string(),
        vec!["sherpa-onnx-offline".to_string()],
        vec![VOICE_MODEL_ID_KOKORO_V1.to_string()],
        Some("weights missing".to_string()),
    );
    assert_eq!(status.last_error_ref(), Some("weights missing"));
    assert_eq!(VoiceModelKind::Tts.as_str(), "tts");
    assert_eq!(VoiceModelKind::Stt.as_str(), "stt");
    assert_eq!(TtsBackendKind::default(), TtsBackendKind::LocalNeuralModel);
    assert_eq!(
        SttBackendKind::default(),
        SttBackendKind::LocalCohereTranscribe
    );
    assert_eq!(TtsBackendKind::LocalNeuralModel.as_str(), "local-neural");
    assert_eq!(
        SttBackendKind::LocalCohereTranscribe.as_str(),
        "local-cohere-transcribe"
    );
    assert_eq!(SttBackendKind::LocalOnnxModel.as_str(), "local-onnx");
    assert_eq!(SttBackendKind::LocalWhisperModel.as_str(), "local-whisper");
    let snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    assert_eq!(snap.get_state(), VoiceCallState::Inactive);
    assert!(!snap.get_state().is_active());
    assert!(VoiceCallState::Listening.is_active());
    assert_eq!(snap.get_waveform_bars().len(), VOICE_CALL_WAVEFORM_BARS);
    assert_eq!(VoiceCallState::Speaking.display_label(), "Speaking");
}

#[test]
fn voice_endpointing_modes_earcons_and_latency_snapshot_round_trip() {
    assert_eq!(VoiceEndpointingMode::default(), VoiceEndpointingMode::Turbo);
    assert_eq!(
        VoiceEndpointingMode::Turbo.silence_timeout_ms(),
        VOICE_ENDPOINTING_TURBO_MS
    );
    assert_eq!(
        VoiceEndpointingMode::Balanced.silence_timeout_ms(),
        VOICE_ENDPOINTING_BALANCED_MS
    );
    assert_eq!(
        VoiceEndpointingMode::Relaxed.silence_timeout_ms(),
        VOICE_ENDPOINTING_RELAXED_MS
    );
    assert_eq!(VoiceEndpointingMode::Turbo.as_str(), "turbo");
    assert_eq!(VoiceEndpointingMode::Balanced.as_str(), "balanced");
    assert_eq!(VoiceEndpointingMode::Relaxed.as_str(), "relaxed");
    assert_eq!(VoiceEndpointingMode::Turbo.display_label(), "Turbo");
    assert_eq!(VoiceEndpointingMode::Balanced.display_label(), "Balanced");
    assert_eq!(VoiceEndpointingMode::Relaxed.display_label(), "Relaxed");
    assert_eq!(
        VoiceEndpointingMode::from_index(0),
        VoiceEndpointingMode::Turbo
    );
    assert_eq!(
        VoiceEndpointingMode::from_index(1),
        VoiceEndpointingMode::Balanced
    );
    assert_eq!(
        VoiceEndpointingMode::from_index(2),
        VoiceEndpointingMode::Relaxed
    );
    assert_eq!(VoiceEndpointingMode::Balanced.to_index(), 1);
    let earcons: [VoiceEarconKind; 3] = [
        VoiceEarconKind::CallConnected,
        VoiceEarconKind::SpeechEnded,
        VoiceEarconKind::BargeIn,
    ];
    for kind in earcons.iter() {
        let encoded: String = serde_json::to_string(kind).unwrap();
        let decoded: VoiceEarconKind = serde_json::from_str(&encoded).unwrap();
        assert_eq!(&decoded, kind);
    }
    let mut snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    assert_eq!(snap.get_endpointing_mode(), VoiceEndpointingMode::Turbo);
    assert!(snap.get_auto_barge_in());
    assert!(snap.get_earcon_enabled());
    assert_eq!(
        snap.get_pipeline_mode_label(),
        VOICE_PIPELINE_LABEL_PREFETCH
    );
    let _: &mut VoiceCallSnapshot = snap
        .set_last_stt_ms(85)
        .set_last_llm_ttft_ms(140)
        .set_last_tts_first_audio_ms(42)
        .set_last_turn_ttfa_ms(267)
        .set_cache_hits(4)
        .set_pipeline_mode_label(VOICE_PIPELINE_LABEL_PERSISTENT.to_string())
        .set_endpointing_mode(VoiceEndpointingMode::Balanced)
        .set_auto_barge_in(false)
        .set_earcon_enabled(false)
        .set_interim_transcript("testing partial".to_string());
    let snap_json: String = serde_json::to_string(&snap).unwrap();
    let snap_back: VoiceCallSnapshot = serde_json::from_str(&snap_json).unwrap();
    assert_eq!(snap_back, snap);
    let empty_snap: VoiceCallSnapshot = serde_json::from_str("{}").unwrap();
    assert_eq!(
        empty_snap.get_endpointing_mode(),
        VoiceEndpointingMode::Turbo
    );
    assert!(empty_snap.get_auto_barge_in());
}
