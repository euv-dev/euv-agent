use super::*;

#[test]
fn voice_config_defaults_to_open_source_models_migrates_legacy_ids_and_clamps_rate() {
    assert_eq!(PLUGIN_ID_BUILTIN_VOICE, "builtin.voice");
    let def: VoiceConfig = VoiceConfig::default().sanitized();
    assert_eq!(
        def.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_KOKORO_V1
    );
    assert_eq!(
        def.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_SENSEVOICE_SMALL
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
        VOICE_MODEL_ID_KOKORO_V1
    );
    assert_eq!(
        migrated.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_SENSEVOICE_SMALL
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
        VOICE_MODEL_ID_KOKORO_V1
    );
    assert_eq!(
        migrated_en.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_WHISPER_TINY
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
    assert_eq!(SttBackendKind::default(), SttBackendKind::LocalOnnxModel);
    assert_eq!(TtsBackendKind::LocalNeuralModel.as_str(), "local-neural");
    assert_eq!(SttBackendKind::LocalOnnxModel.as_str(), "local-onnx");
    assert_eq!(SttBackendKind::LocalWhisperModel.as_str(), "local-whisper");
    let snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    assert_eq!(snap.get_state(), VoiceCallState::Inactive);
    assert!(!snap.get_state().is_active());
    assert!(VoiceCallState::Listening.is_active());
    assert_eq!(snap.get_waveform_bars().len(), VOICE_CALL_WAVEFORM_BARS);
    assert_eq!(VoiceCallState::Speaking.display_label(), "Speaking");
}
