use super::*;

#[test]
fn voice_config_defaults_sanitize_clamps_rate_and_roundtrips_json() {
    assert_eq!(PLUGIN_ID_BUILTIN_VOICE, "builtin.voice");
    let def: VoiceConfig = VoiceConfig::default().sanitized();
    assert_eq!(
        def.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_OS_TTS_ZH
    );
    assert_eq!(
        def.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_APPLE_STT
    );
    assert!((def.get_tts_rate() - VOICE_TTS_RATE_DEFAULT).abs() < f32::EPSILON);
    assert!(!def.get_auto_speak_replies());
    assert!(!def.get_auto_submit_dictation());
    let mut dirty: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = dirty
        .set_active_tts_model_id("   ".to_string())
        .set_active_stt_model_id(String::new())
        .set_tts_rate(9.5)
        .set_stt_language(String::new())
        .set_api_base_url(String::new())
        .set_api_tts_model(String::new())
        .set_api_stt_model(String::new());
    let clamped_hi: VoiceConfig = dirty.sanitized();
    assert_eq!(
        clamped_hi.get_active_tts_model_id().as_str(),
        VOICE_MODEL_ID_OS_TTS_ZH
    );
    assert_eq!(
        clamped_hi.get_active_stt_model_id().as_str(),
        VOICE_MODEL_ID_APPLE_STT
    );
    assert!((clamped_hi.get_tts_rate() - VOICE_TTS_RATE_MAX).abs() < f32::EPSILON);
    assert_eq!(
        clamped_hi.get_stt_language().as_str(),
        VOICE_DEFAULT_STT_LANGUAGE
    );
    let _: &mut VoiceConfig = dirty.set_tts_rate(0.1);
    assert!((dirty.sanitized().get_tts_rate() - VOICE_TTS_RATE_MIN).abs() < f32::EPSILON);
    let _: &mut VoiceConfig = dirty.set_tts_rate(f32::NAN);
    assert!((dirty.sanitized().get_tts_rate() - VOICE_TTS_RATE_DEFAULT).abs() < f32::EPSILON);
    let encoded: String = serde_json::to_string(&clamped_hi).unwrap();
    let decoded: VoiceConfig = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, clamped_hi);
    let status: VoiceEngineStatus = VoiceEngineStatus::new(
        false,
        false,
        VOICE_MODEL_ID_OS_TTS_ZH.to_string(),
        VOICE_MODEL_ID_APPLE_STT.to_string(),
        vec![VOICE_DEFAULT_ZH_VOICE.to_string()],
        vec![VOICE_MODEL_ID_OS_TTS_ZH.to_string()],
        Some("mic denied".to_string()),
    );
    assert_eq!(status.last_error_ref(), Some("mic denied"));
    assert_eq!(VoiceModelKind::Tts.as_str(), "tts");
    assert_eq!(VoiceModelKind::Stt.as_str(), "stt");
    assert_eq!(TtsBackendKind::BuiltInOs.as_str(), "builtin-os");
    assert_eq!(
        SttBackendKind::BuiltInAppleSpeech.as_str(),
        "builtin-apple-speech"
    );
}
