use super::*;

/// Partial update payload applied to persisted [`UserPreferences`] via `client_update_preferences`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ClientPreferencesPatch {
    /// Optional spacing and control density preset.
    #[get(skip)]
    pub(crate) density: Option<UiDensity>,
    /// Optional corner radius geometry preset.
    #[get(skip)]
    pub(crate) corner_radius: Option<CornerRadiusPreset>,
    /// Optional global typography scale preset.
    #[get(skip)]
    pub(crate) font_scale: Option<FontScalePreset>,
    /// Optional maximum reading lane width preset.
    #[get(skip)]
    pub(crate) reading_lane_width: Option<ReadingLaneWidth>,
    /// Optional desktop left sidebar width in logical pixels.
    #[get(skip)]
    pub(crate) sidebar_width_px: Option<f32>,
    /// Optional automatic context compaction toggle.
    #[get(skip)]
    pub(crate) auto_compact_enabled: Option<bool>,
    /// Optional automatic context compaction occupancy threshold percentage.
    #[get(skip)]
    pub(crate) auto_compact_threshold_pct: Option<u8>,
    /// Optional percentage of context window retained verbatim during compaction.
    #[get(skip)]
    pub(crate) auto_compact_keep_ratio_pct: Option<u8>,
    /// Optional maximum iterative tool-calling rounds per agent turn.
    #[get(skip)]
    pub(crate) max_tool_calls: Option<usize>,
    /// Optional maximum concurrent sub-agent count.
    #[get(skip)]
    pub(crate) max_subagents: Option<usize>,
    /// Optional user-authored custom system persona override.
    #[get(skip)]
    pub(crate) custom_system_persona: Option<String>,
    /// Optional scroll-to-hide navigation bar and composer dock toggle.
    #[get(skip)]
    pub(crate) auto_hide_chrome_on_scroll: Option<bool>,
    /// Optional design language scheme key across all 17 built-in schemes.
    #[get(skip)]
    pub(crate) design_scheme: Option<String>,
    /// Optional appearance color mode (`"light"` or `"dark"`).
    #[get(skip)]
    pub(crate) theme_mode: Option<String>,
    /// Optional UI language preference (`Auto` or any of the 11 concrete locales).
    #[get(skip)]
    pub(crate) ui_locale: Option<AppLocale>,
    /// Optional Chat timeline output display level (`ai_only`, `tool_calls`, or `full_process`).
    #[get(skip)]
    pub(crate) output_level: Option<ChatOutputLevel>,
    /// Optional reduced-motion accessibility preference.
    #[get(skip)]
    pub(crate) reduced_motion: Option<bool>,
    /// Optional prompt dispatch mode while streaming (`queue` or `interrupt`).
    #[get(skip)]
    pub(crate) send_dispatch_mode: Option<SendDispatchMode>,
    /// Optional desktop left sidebar default open state.
    #[get(skip)]
    pub(crate) default_left_pane_open: Option<bool>,
    /// Optional desktop/tablet right Code Explorer default open state.
    #[get(skip)]
    pub(crate) default_right_pane_open: Option<bool>,
    /// Optional explicit allowlist of canonical parent directories permitted as workspace roots.
    #[get(skip)]
    pub(crate) allowed_workspace_roots: Option<Vec<String>>,
    /// Optional fail-closed OS sandbox isolation requirement flag.
    #[get(skip)]
    pub(crate) sandbox_require_os_isolation: Option<bool>,
    /// Optional configured CLI hot-update server base URL.
    #[get(skip)]
    pub(crate) hot_update_url: Option<String>,
    /// Optional configured CLI hot-update project identifier.
    #[get(skip)]
    pub(crate) hot_update_project: Option<String>,
    /// Optional configured CLI hot-update release channel name.
    #[get(skip)]
    pub(crate) hot_update_channel: Option<String>,
}

/// Partial update payload applied to persisted [`VoiceConfig`] via `client_voice_config`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ClientVoiceConfigPatch {
    /// Optional active Text-to-Speech model identifier.
    #[get(skip)]
    pub(crate) active_tts_model_id: Option<String>,
    /// Optional active Speech-to-Text model identifier.
    #[get(skip)]
    pub(crate) active_stt_model_id: Option<String>,
    /// Optional speech playback rate multiplier (`0.5..=2.0`).
    #[get(skip)]
    pub(crate) tts_rate: Option<f32>,
    /// Optional recognition BCP-47 language tag (`zh-CN`, `en-US`, `auto`).
    #[get(skip)]
    pub(crate) stt_language: Option<String>,
    /// Optional automatic reply speech synthesis switch.
    #[get(skip)]
    pub(crate) auto_speak_replies: Option<bool>,
    /// Optional automatic submission of dictated transcripts switch.
    #[get(skip)]
    pub(crate) auto_submit_dictation: Option<bool>,
}

/// Thread-safe handle bridging parsed [`ClientControlAction`] values into the host `euv-agent` client state.
#[derive(Clone, New)]
pub struct ClientControlBridge {
    /// Host callback executing a single client control action and returning JSON data.
    pub(crate) handler: ClientControlHandler,
}
