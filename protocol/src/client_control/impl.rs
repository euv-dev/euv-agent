use super::*;

/// Parsing helpers for [`ClientPaneTarget`].
impl ClientPaneTarget {
    /// Parses a case-insensitive pane identifier (`"left"` or `"right"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw pane identifier string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed pane target if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            CLIENT_PANE_LEFT => Some(Self::Left),
            CLIENT_PANE_RIGHT => Some(Self::Right),
            _ => None,
        }
    }
}

/// Parsing helpers for [`ClientFileOpenMode`].
impl ClientFileOpenMode {
    /// Parses a case-insensitive file open mode (`"preview"` or `"diff"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw mode string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed file open mode if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            CLIENT_FILE_MODE_PREVIEW => Some(Self::Preview),
            CLIENT_FILE_MODE_DIFF => Some(Self::Diff),
            _ => None,
        }
    }
}

/// Parsing helpers for [`ClientExportFormat`].
impl ClientExportFormat {
    /// Parses a case-insensitive transcript export format (`"md"`, `"markdown"`, or `"json"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw export format string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching [`ClientExportFormat`] if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            CLIENT_EXPORT_FORMAT_MD | CLIENT_EXPORT_FORMAT_MARKDOWN => Some(Self::Markdown),
            CLIENT_EXPORT_FORMAT_JSON => Some(Self::Json),
            _ => None,
        }
    }
}

/// Debug formatting for [`ClientControlBridge`].
impl Debug for ClientControlBridge {
    /// Formats a compact diagnostic label without inspecting the opaque closure.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct(CC_BRIDGE_DEBUG_LABEL).finish()
    }
}

/// Execution helpers for [`ClientControlBridge`].
impl ClientControlBridge {
    /// Invokes the underlying host callback with `action`.
    ///
    /// # Arguments
    ///
    /// - `ClientControlAction` - Typed client capability command to execute.
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Structured JSON payload on success or error message.
    pub fn execute(&self, action: ClientControlAction) -> Result<serde_json::Value, String> {
        let Self { handler } = self;
        handler(action)
    }
}

/// Non-panicking accessors and application helpers for [`ClientPreferencesPatch`].
impl ClientPreferencesPatch {
    /// Returns the optional UI density override.
    ///
    /// # Returns
    ///
    /// - `Option<UiDensity>` - Requested density preset when specified.
    #[must_use]
    pub fn try_get_density(&self) -> Option<UiDensity> {
        let Self { density, .. } = self;
        *density
    }

    /// Returns the optional corner radius preset override.
    ///
    /// # Returns
    ///
    /// - `Option<CornerRadiusPreset>` - Requested corner radius preset when specified.
    #[must_use]
    pub fn try_get_corner_radius(&self) -> Option<CornerRadiusPreset> {
        let Self { corner_radius, .. } = self;
        *corner_radius
    }

    /// Returns the optional font scale preset override.
    ///
    /// # Returns
    ///
    /// - `Option<FontScalePreset>` - Requested font scale preset when specified.
    #[must_use]
    pub fn try_get_font_scale(&self) -> Option<FontScalePreset> {
        let Self { font_scale, .. } = self;
        *font_scale
    }

    /// Returns the optional reading lane width preset override.
    ///
    /// # Returns
    ///
    /// - `Option<ReadingLaneWidth>` - Requested reading lane width when specified.
    #[must_use]
    pub fn try_get_reading_lane_width(&self) -> Option<ReadingLaneWidth> {
        let Self {
            reading_lane_width, ..
        } = self;
        *reading_lane_width
    }

    /// Returns the optional left sidebar width override in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Requested sidebar width when specified.
    #[must_use]
    pub fn try_get_sidebar_width_px(&self) -> Option<f32> {
        let Self {
            sidebar_width_px, ..
        } = self;
        *sidebar_width_px
    }

    /// Returns the optional auto-compaction enabled flag override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested auto-compaction toggle when specified.
    #[must_use]
    pub fn try_get_auto_compact_enabled(&self) -> Option<bool> {
        let Self {
            auto_compact_enabled,
            ..
        } = self;
        *auto_compact_enabled
    }

    /// Returns the optional auto-compaction occupancy threshold percentage override.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Requested threshold percentage when specified.
    #[must_use]
    pub fn try_get_auto_compact_threshold_pct(&self) -> Option<u8> {
        let Self {
            auto_compact_threshold_pct,
            ..
        } = self;
        *auto_compact_threshold_pct
    }

    /// Returns the optional verbatim retention percentage override during compaction.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Requested compaction keep ratio percentage when specified.
    #[must_use]
    pub fn try_get_auto_compact_keep_ratio_pct(&self) -> Option<u8> {
        let Self {
            auto_compact_keep_ratio_pct,
            ..
        } = self;
        *auto_compact_keep_ratio_pct
    }

    /// Returns the optional maximum iterative tool-calling rounds override per turn.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Requested tool call cap when specified.
    #[must_use]
    pub fn try_get_max_tool_calls(&self) -> Option<usize> {
        let Self { max_tool_calls, .. } = self;
        *max_tool_calls
    }

    /// Returns the optional maximum concurrent sub-agent count override.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Requested concurrent sub-agent cap when specified.
    #[must_use]
    pub fn try_get_max_subagents(&self) -> Option<usize> {
        let Self { max_subagents, .. } = self;
        *max_subagents
    }

    /// Returns the optional custom system persona string slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested persona text when specified.
    #[must_use]
    pub fn try_get_custom_system_persona(&self) -> Option<&str> {
        let Self {
            custom_system_persona,
            ..
        } = self;
        custom_system_persona.as_deref()
    }

    /// Returns the optional scroll-to-hide chrome toggle override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested auto-hide chrome flag when specified.
    #[must_use]
    pub fn try_get_auto_hide_chrome_on_scroll(&self) -> Option<bool> {
        let Self {
            auto_hide_chrome_on_scroll,
            ..
        } = self;
        *auto_hide_chrome_on_scroll
    }

    /// Returns the optional design scheme override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested design scheme identifier when specified.
    #[must_use]
    pub fn try_get_design_scheme(&self) -> Option<&str> {
        let Self { design_scheme, .. } = self;
        design_scheme.as_deref()
    }

    /// Returns the optional theme mode override (`"light"` or `"dark"`).
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested theme mode when specified.
    #[must_use]
    pub fn try_get_theme_mode(&self) -> Option<&str> {
        let Self { theme_mode, .. } = self;
        theme_mode.as_deref()
    }

    /// Returns the optional UI locale override.
    ///
    /// # Returns
    ///
    /// - `Option<AppLocale>` - Requested UI locale when specified.
    #[must_use]
    pub fn try_get_ui_locale(&self) -> Option<AppLocale> {
        let Self { ui_locale, .. } = self;
        *ui_locale
    }

    /// Returns the optional Chat output display level override.
    ///
    /// # Returns
    ///
    /// - `Option<ChatOutputLevel>` - Requested output display level when specified.
    #[must_use]
    pub fn try_get_output_level(&self) -> Option<ChatOutputLevel> {
        let Self { output_level, .. } = self;
        *output_level
    }

    /// Returns the optional reduced-motion accessibility override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested reduced-motion flag when specified.
    #[must_use]
    pub fn try_get_reduced_motion(&self) -> Option<bool> {
        let Self { reduced_motion, .. } = self;
        *reduced_motion
    }

    /// Returns the optional streaming prompt dispatch mode override.
    ///
    /// # Returns
    ///
    /// - `Option<SendDispatchMode>` - Requested prompt dispatch mode when specified.
    #[must_use]
    pub fn try_get_send_dispatch_mode(&self) -> Option<SendDispatchMode> {
        let Self {
            send_dispatch_mode, ..
        } = self;
        *send_dispatch_mode
    }

    /// Returns the optional default left sidebar open state override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested left sidebar default open state when specified.
    #[must_use]
    pub fn try_get_default_left_pane_open(&self) -> Option<bool> {
        let Self {
            default_left_pane_open,
            ..
        } = self;
        *default_left_pane_open
    }

    /// Returns the optional default right Code Explorer open state override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested right explorer default open state when specified.
    #[must_use]
    pub fn try_get_default_right_pane_open(&self) -> Option<bool> {
        let Self {
            default_right_pane_open,
            ..
        } = self;
        *default_right_pane_open
    }

    /// Returns the optional workspace root allowlist override.
    ///
    /// # Returns
    ///
    /// - `Option<&[String]>` - Requested allowed workspace root list when specified.
    #[must_use]
    pub fn try_get_allowed_workspace_roots(&self) -> Option<&[String]> {
        let Self {
            allowed_workspace_roots,
            ..
        } = self;
        allowed_workspace_roots.as_deref()
    }

    /// Returns the optional fail-closed OS sandbox isolation requirement override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested OS isolation requirement flag when specified.
    #[must_use]
    pub fn try_get_sandbox_require_os_isolation(&self) -> Option<bool> {
        let Self {
            sandbox_require_os_isolation,
            ..
        } = self;
        *sandbox_require_os_isolation
    }

    /// Returns the optional CLI hot-update server base URL override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested hot-update server URL when specified.
    #[must_use]
    pub fn try_get_hot_update_url(&self) -> Option<&str> {
        let Self { hot_update_url, .. } = self;
        hot_update_url.as_deref()
    }

    /// Returns the optional CLI hot-update project identifier override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested hot-update project identifier when specified.
    #[must_use]
    pub fn try_get_hot_update_project(&self) -> Option<&str> {
        let Self {
            hot_update_project, ..
        } = self;
        hot_update_project.as_deref()
    }

    /// Returns the optional CLI hot-update release channel override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested hot-update release channel when specified.
    #[must_use]
    pub fn try_get_hot_update_channel(&self) -> Option<&str> {
        let Self {
            hot_update_channel, ..
        } = self;
        hot_update_channel.as_deref()
    }

    /// Applies all populated fields from this patch onto `prefs` and returns the sanitized result.
    ///
    /// # Arguments
    ///
    /// - `&UserPreferences` - Existing preferences snapshot.
    ///
    /// # Returns
    ///
    /// - `UserPreferences` - Updated and sanitized preferences ready for persistence.
    #[must_use]
    pub fn apply_to_preferences(&self, prefs: &UserPreferences) -> UserPreferences {
        let mut next: UserPreferences = prefs.clone();
        if let Some(density) = self.try_get_density() {
            let _: &mut UserPreferences = next.set_density(density);
        }
        if let Some(radius) = self.try_get_corner_radius() {
            let _: &mut UserPreferences = next.set_corner_radius(radius);
        }
        if let Some(scale) = self.try_get_font_scale() {
            let _: &mut UserPreferences = next.set_font_scale(scale);
        }
        if let Some(lane) = self.try_get_reading_lane_width() {
            let _: &mut UserPreferences = next.set_reading_lane_width(lane);
        }
        if let Some(width) = self.try_get_sidebar_width_px() {
            let _: &mut UserPreferences = next.set_sidebar_width_px(width);
        }
        if let Some(enabled) = self.try_get_auto_compact_enabled() {
            let _: &mut UserPreferences = next.set_auto_compact_enabled(enabled);
        }
        if let Some(pct) = self.try_get_auto_compact_threshold_pct() {
            let _: &mut UserPreferences = next.set_auto_compact_threshold_pct(pct);
        }
        if let Some(ratio) = self.try_get_auto_compact_keep_ratio_pct() {
            let _: &mut UserPreferences = next.set_auto_compact_keep_ratio_pct(ratio);
        }
        if let Some(cap) = self.try_get_max_tool_calls() {
            let _: &mut UserPreferences = next.set_max_tool_calls(cap);
        }
        if let Some(subagents) = self.try_get_max_subagents() {
            let _: &mut UserPreferences = next.set_max_subagents(subagents);
        }
        if let Some(persona) = self.try_get_custom_system_persona() {
            let _: &mut UserPreferences = next.set_custom_system_persona(persona.to_string());
        }
        if let Some(auto_hide) = self.try_get_auto_hide_chrome_on_scroll() {
            let _: &mut UserPreferences = next.set_auto_hide_chrome_on_scroll(auto_hide);
        }
        if let Some(scheme) = self.try_get_design_scheme() {
            let _: &mut UserPreferences = next.set_design_scheme(scheme.to_string());
        }
        if let Some(mode) = self.try_get_theme_mode() {
            let _: &mut UserPreferences = next.set_theme_mode(mode.to_string());
        }
        if let Some(locale) = self.try_get_ui_locale() {
            let _: &mut UserPreferences = next.set_ui_locale(locale);
        }
        if let Some(level) = self.try_get_output_level() {
            let _: &mut UserPreferences = next.set_output_level(level);
        }
        if let Some(reduced) = self.try_get_reduced_motion() {
            let _: &mut UserPreferences = next.set_reduced_motion(reduced);
        }
        if let Some(dispatch) = self.try_get_send_dispatch_mode() {
            let _: &mut UserPreferences = next.set_send_dispatch_mode(dispatch);
        }
        if let Some(left_open) = self.try_get_default_left_pane_open() {
            let _: &mut UserPreferences = next.set_default_left_pane_open(left_open);
        }
        if let Some(right_open) = self.try_get_default_right_pane_open() {
            let _: &mut UserPreferences = next.set_default_right_pane_open(right_open);
        }
        if let Some(roots) = self.try_get_allowed_workspace_roots() {
            let _: &mut UserPreferences = next.set_allowed_workspace_roots(roots.to_vec());
        }
        if let Some(require_os) = self.try_get_sandbox_require_os_isolation() {
            let _: &mut UserPreferences = next.set_sandbox_require_os_isolation(require_os);
        }
        if let Some(url) = self.try_get_hot_update_url() {
            let _: &mut UserPreferences = next.set_hot_update_url(url.to_string());
        }
        if let Some(project) = self.try_get_hot_update_project() {
            let _: &mut UserPreferences = next.set_hot_update_project(project.to_string());
        }
        if let Some(channel) = self.try_get_hot_update_channel() {
            let _: &mut UserPreferences = next.set_hot_update_channel(channel.to_string());
        }
        next.sanitized()
    }
}

/// Non-panicking accessors and application helpers for [`ClientVoiceConfigPatch`].
impl ClientVoiceConfigPatch {
    /// Returns the optional active TTS model identifier override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested TTS model identifier when specified.
    #[must_use]
    pub fn try_get_active_tts_model_id(&self) -> Option<&str> {
        let Self {
            active_tts_model_id,
            ..
        } = self;
        active_tts_model_id.as_deref()
    }

    /// Returns the optional active STT model identifier override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested STT model identifier when specified.
    #[must_use]
    pub fn try_get_active_stt_model_id(&self) -> Option<&str> {
        let Self {
            active_stt_model_id,
            ..
        } = self;
        active_stt_model_id.as_deref()
    }

    /// Returns the optional TTS playback rate multiplier override.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Requested playback rate when specified.
    #[must_use]
    pub fn try_get_tts_rate(&self) -> Option<f32> {
        let Self { tts_rate, .. } = self;
        *tts_rate
    }

    /// Returns the optional STT recognition language tag override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested BCP-47 language tag when specified.
    #[must_use]
    pub fn try_get_stt_language(&self) -> Option<&str> {
        let Self { stt_language, .. } = self;
        stt_language.as_deref()
    }

    /// Returns the optional auto-speak replies flag override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested auto-speak toggle when specified.
    #[must_use]
    pub fn try_get_auto_speak_replies(&self) -> Option<bool> {
        let Self {
            auto_speak_replies, ..
        } = self;
        *auto_speak_replies
    }

    /// Returns the optional auto-submit dictation flag override.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Requested auto-submit dictation toggle when specified.
    #[must_use]
    pub fn try_get_auto_submit_dictation(&self) -> Option<bool> {
        let Self {
            auto_submit_dictation,
            ..
        } = self;
        *auto_submit_dictation
    }

    /// Applies all populated fields from this patch onto `cfg` and returns the sanitized copy.
    ///
    /// # Arguments
    ///
    /// - `&VoiceConfig` - Existing voice configuration snapshot.
    ///
    /// # Returns
    ///
    /// - `VoiceConfig` - Updated and sanitized voice configuration ready for persistence.
    #[must_use]
    pub fn apply_to_voice_config(&self, cfg: &VoiceConfig) -> VoiceConfig {
        let mut next: VoiceConfig = cfg.clone();
        if let Some(tts_id) = self.try_get_active_tts_model_id() {
            let _: &mut VoiceConfig = next.set_active_tts_model_id(tts_id.to_string());
        }
        if let Some(stt_id) = self.try_get_active_stt_model_id() {
            let _: &mut VoiceConfig = next.set_active_stt_model_id(stt_id.to_string());
        }
        if let Some(rate) = self.try_get_tts_rate() {
            let _: &mut VoiceConfig = next.set_tts_rate(rate);
        }
        if let Some(lang) = self.try_get_stt_language() {
            let _: &mut VoiceConfig = next.set_stt_language(lang.to_string());
        }
        if let Some(auto_speak) = self.try_get_auto_speak_replies() {
            let _: &mut VoiceConfig = next.set_auto_speak_replies(auto_speak);
        }
        if let Some(auto_submit) = self.try_get_auto_submit_dictation() {
            let _: &mut VoiceConfig = next.set_auto_submit_dictation(auto_submit);
        }
        next.sanitized()
    }
}

/// Parsing, classification, and validation helpers for [`ClientControlAction`].
impl ClientControlAction {
    /// Returns `true` when `tool_name` belongs to the built-in `client_*` control tool suite.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate LLM tool name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `tool_name` maps to a [`ClientControlAction`].
    #[must_use]
    pub fn is_client_control_tool(tool_name: &str) -> bool {
        matches!(
            tool_name,
            TOOL_CLIENT_LIST_THREADS
                | TOOL_CLIENT_READ_THREAD
                | TOOL_CLIENT_TAKEOVER_THREAD
                | TOOL_CLIENT_CREATE_THREAD
                | TOOL_CLIENT_SCHEDULE_LIST
                | TOOL_CLIENT_SCHEDULE_CREATE
                | TOOL_CLIENT_SCHEDULE_UPDATE
                | TOOL_CLIENT_SCHEDULE_DELETE
                | TOOL_CLIENT_SCHEDULE_RUN_NOW
                | TOOL_CLIENT_SET_THEME
                | TOOL_CLIENT_UPDATE_PREFERENCES
                | TOOL_CLIENT_SWITCH_VIEW
                | TOOL_CLIENT_OPEN_FILE
                | TOOL_CLIENT_TOGGLE_PANE
                | TOOL_CLIENT_LIST_PLUGINS
                | TOOL_CLIENT_TOGGLE_PLUGIN
                | TOOL_CLIENT_IMPORT_PLUGIN_JSON
                | TOOL_CLIENT_LIST_MODELS
                | TOOL_CLIENT_SELECT_MODEL
                | TOOL_CLIENT_SET_PERMISSION_MODE
                | TOOL_CLIENT_COMPACT_CONTEXT
                | TOOL_CLIENT_VOICE_SPEAK
                | TOOL_CLIENT_VOICE_STOP
                | TOOL_CLIENT_VOICE_CONFIG
                | TOOL_CLIENT_SET_LOCALE
                | TOOL_CLIENT_EXPORT_THREAD
                | TOOL_CLIENT_GET_SNAPSHOT
                | TOOL_CLIENT_MEMORY_REMEMBER
                | TOOL_CLIENT_MEMORY_RECALL
                | TOOL_CLIENT_MEMORY_FORGET
                | TOOL_CLIENT_UPSERT_MODEL
                | TOOL_CLIENT_DELETE_MODEL
                | TOOL_CLIENT_RENAME_THREAD
                | TOOL_CLIENT_DELETE_THREAD
                | TOOL_CLIENT_SET_WORKSPACE
                | TOOL_CLIENT_SET_CHAT_MODE
                | TOOL_CLIENT_UPDATE_CHARTER
                | TOOL_CLIENT_VOICE_CALL
                | TOOL_CLIENT_UPDATE
                | TOOL_CLIENT_SANDBOX
                | TOOL_CLIENT_PEER_A2A
                | TOOL_CLIENT_SESSION_CONTROL
                | TOOL_CLIENT_EXTENSIONS
                | TOOL_CLIENT_UI
                | TOOL_CLIENT_SIGNAL_MESH
                | TOOL_CLIENT_SNAPSHOT
                | TOOL_CLIENT_MODELS_ADMIN
        )
    }

    /// Returns the canonical LLM function tool name corresponding to this action.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Tool identifier string.
    #[must_use]
    pub fn tool_name(&self) -> &'static str {
        match self {
            Self::ListThreads => TOOL_CLIENT_LIST_THREADS,
            Self::ReadThread { .. } => TOOL_CLIENT_READ_THREAD,
            Self::TakeoverThread { .. } => TOOL_CLIENT_TAKEOVER_THREAD,
            Self::CreateThread { .. } => TOOL_CLIENT_CREATE_THREAD,
            Self::ScheduleList => TOOL_CLIENT_SCHEDULE_LIST,
            Self::ScheduleCreate { .. } => TOOL_CLIENT_SCHEDULE_CREATE,
            Self::ScheduleUpdate { .. } => TOOL_CLIENT_SCHEDULE_UPDATE,
            Self::ScheduleDelete { .. } => TOOL_CLIENT_SCHEDULE_DELETE,
            Self::ScheduleRunNow { .. } => TOOL_CLIENT_SCHEDULE_RUN_NOW,
            Self::SetTheme { .. } => TOOL_CLIENT_SET_THEME,
            Self::UpdatePreferences(_) => TOOL_CLIENT_UPDATE_PREFERENCES,
            Self::SwitchView { .. } => TOOL_CLIENT_SWITCH_VIEW,
            Self::OpenFile { .. } => TOOL_CLIENT_OPEN_FILE,
            Self::TogglePane { .. } => TOOL_CLIENT_TOGGLE_PANE,
            Self::ListPlugins => TOOL_CLIENT_LIST_PLUGINS,
            Self::TogglePlugin { .. } => TOOL_CLIENT_TOGGLE_PLUGIN,
            Self::ImportPluginJson { .. } => TOOL_CLIENT_IMPORT_PLUGIN_JSON,
            Self::ListModels => TOOL_CLIENT_LIST_MODELS,
            Self::SelectModel { .. } => TOOL_CLIENT_SELECT_MODEL,
            Self::SetPermissionMode { .. } => TOOL_CLIENT_SET_PERMISSION_MODE,
            Self::CompactContext { .. } => TOOL_CLIENT_COMPACT_CONTEXT,
            Self::VoiceSpeak { .. } => TOOL_CLIENT_VOICE_SPEAK,
            Self::VoiceStop => TOOL_CLIENT_VOICE_STOP,
            Self::VoiceConfig(_) => TOOL_CLIENT_VOICE_CONFIG,
            Self::SetLocale { .. } => TOOL_CLIENT_SET_LOCALE,
            Self::ExportThread { .. } => TOOL_CLIENT_EXPORT_THREAD,
            Self::GetClientSnapshot => TOOL_CLIENT_GET_SNAPSHOT,
            Self::MemoryRemember { .. } => TOOL_CLIENT_MEMORY_REMEMBER,
            Self::MemoryRecall { .. } => TOOL_CLIENT_MEMORY_RECALL,
            Self::MemoryForget { .. } => TOOL_CLIENT_MEMORY_FORGET,
            Self::UpsertModel { .. } => TOOL_CLIENT_UPSERT_MODEL,
            Self::DeleteModel { .. } => TOOL_CLIENT_DELETE_MODEL,
            Self::RenameThread { .. } => TOOL_CLIENT_RENAME_THREAD,
            Self::DeleteThread { .. } => TOOL_CLIENT_DELETE_THREAD,
            Self::SetWorkspace { .. } => TOOL_CLIENT_SET_WORKSPACE,
            Self::SetChatMode { .. } => TOOL_CLIENT_SET_CHAT_MODE,
            Self::UpdateCharter { .. } => TOOL_CLIENT_UPDATE_CHARTER,
            Self::VoiceCallControl { .. } => TOOL_CLIENT_VOICE_CALL,
            Self::UpdateControl { .. } => TOOL_CLIENT_UPDATE,
            Self::SandboxControl { .. } => TOOL_CLIENT_SANDBOX,
            Self::PeerA2aControl { .. } => TOOL_CLIENT_PEER_A2A,
            Self::SessionControl { .. } => TOOL_CLIENT_SESSION_CONTROL,
            Self::ExtensionsControl { .. } => TOOL_CLIENT_EXTENSIONS,
            Self::UiControl { .. } => TOOL_CLIENT_UI,
            Self::SignalMeshControl { .. } => TOOL_CLIENT_SIGNAL_MESH,
            Self::SnapshotControl { .. } => TOOL_CLIENT_SNAPSHOT,
            Self::ModelsAdmin { .. } => TOOL_CLIENT_MODELS_ADMIN,
        }
    }

    /// Parses an LLM tool invocation `(name, args_json)` into a validated [`ClientControlAction`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Invoked `client_*` tool name.
    /// - `&str` - Raw JSON arguments string (empty string defaults to `{}`).
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated action or human-readable schema diagnostic error.
    pub fn from_tool_call(name: &str, args_json: &str) -> Result<Self, String> {
        let obj: Map<String, serde_json::Value> = Self::parse_args_object(args_json)?;
        match name {
            TOOL_CLIENT_LIST_THREADS => Ok(Self::ListThreads),
            TOOL_CLIENT_READ_THREAD => {
                let thread_id: String = Self::require_non_empty_str(&obj, CC_KEY_THREAD_ID)?;
                let last_n: Option<usize> = Self::opt_usize(&obj, CC_KEY_LAST_N)?;
                Ok(Self::ReadThread { thread_id, last_n })
            }
            TOOL_CLIENT_TAKEOVER_THREAD => {
                let thread_id: String = Self::require_non_empty_str(&obj, CC_KEY_THREAD_ID)?;
                let handoff_message: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_HANDOFF_MESSAGE);
                let switch_view: bool = Self::opt_bool(&obj, CC_KEY_SWITCH_VIEW)?.unwrap_or(true);
                Ok(Self::TakeoverThread {
                    thread_id,
                    handoff_message,
                    switch_view,
                })
            }
            TOOL_CLIENT_CREATE_THREAD => {
                let title: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_TITLE);
                let initial_message: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_INITIAL_MESSAGE);
                let execution_target: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_EXECUTION_TARGET);
                Ok(Self::CreateThread {
                    title,
                    initial_message,
                    execution_target,
                })
            }
            TOOL_CLIENT_SCHEDULE_LIST => Ok(Self::ScheduleList),
            TOOL_CLIENT_SCHEDULE_CREATE => {
                let task_name: String = Self::require_non_empty_str(&obj, CC_KEY_NAME)?;
                let prompt: String = Self::require_non_empty_str(&obj, CC_KEY_PROMPT)?;
                let interval_secs: u64 = Self::require_positive_u64(&obj, CC_KEY_INTERVAL_SECS)?;
                let enabled: bool = Self::opt_bool(&obj, CC_KEY_ENABLED)?.unwrap_or(true);
                Ok(Self::ScheduleCreate {
                    name: task_name,
                    prompt,
                    interval_secs,
                    enabled,
                })
            }
            TOOL_CLIENT_SCHEDULE_UPDATE => {
                let task_id: String = Self::require_non_empty_str(&obj, CC_KEY_TASK_ID)?;
                let task_name: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_NAME);
                let prompt: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PROMPT);
                let interval_secs: Option<u64> =
                    Self::opt_positive_u64(&obj, CC_KEY_INTERVAL_SECS)?;
                let enabled: Option<bool> = Self::opt_bool(&obj, CC_KEY_ENABLED)?;
                Ok(Self::ScheduleUpdate {
                    task_id,
                    name: task_name,
                    prompt,
                    interval_secs,
                    enabled,
                })
            }
            TOOL_CLIENT_SCHEDULE_DELETE => {
                let task_id: String = Self::require_non_empty_str(&obj, CC_KEY_TASK_ID)?;
                Ok(Self::ScheduleDelete { task_id })
            }
            TOOL_CLIENT_SCHEDULE_RUN_NOW => {
                let task_id: String = Self::require_non_empty_str(&obj, CC_KEY_TASK_ID)?;
                Ok(Self::ScheduleRunNow { task_id })
            }
            TOOL_CLIENT_SET_THEME => Self::parse_set_theme(&obj),
            TOOL_CLIENT_UPDATE_PREFERENCES => Self::parse_update_preferences(&obj),
            TOOL_CLIENT_SWITCH_VIEW => {
                let view_id: String = Self::require_non_empty_str(&obj, CC_KEY_VIEW_ID)?;
                Ok(Self::SwitchView { view_id })
            }
            TOOL_CLIENT_OPEN_FILE => {
                let path: String = Self::require_non_empty_str(&obj, CC_KEY_PATH)?;
                let mode: ClientFileOpenMode = match Self::opt_non_empty_str(&obj, CC_KEY_MODE) {
                    Some(raw_mode) => {
                        ClientFileOpenMode::from_str_loose(&raw_mode).ok_or_else(|| {
                            format!(
                                "invalid file open mode `{raw_mode}`; expected `preview` or `diff`"
                            )
                        })?
                    }
                    None => ClientFileOpenMode::Preview,
                };
                Ok(Self::OpenFile { path, mode })
            }
            TOOL_CLIENT_TOGGLE_PANE => {
                let raw_pane: String = Self::require_non_empty_str(&obj, CC_KEY_PANE)?;
                let pane: ClientPaneTarget = ClientPaneTarget::from_str_loose(&raw_pane)
                    .ok_or_else(|| {
                        format!("invalid pane `{raw_pane}`; expected `left` or `right`")
                    })?;
                let open: bool = Self::require_bool(&obj, CC_KEY_OPEN)?;
                Ok(Self::TogglePane { pane, open })
            }
            TOOL_CLIENT_LIST_PLUGINS => Ok(Self::ListPlugins),
            TOOL_CLIENT_TOGGLE_PLUGIN => {
                let plugin_id: String = Self::require_non_empty_str(&obj, CC_KEY_PLUGIN_ID)?;
                let enabled: bool = Self::require_bool(&obj, CC_KEY_ENABLED)?;
                Ok(Self::TogglePlugin { plugin_id, enabled })
            }
            TOOL_CLIENT_IMPORT_PLUGIN_JSON => {
                let manifest_json: String = match obj.get(CC_KEY_MANIFEST_JSON) {
                    Some(serde_json::Value::String(s)) if !s.trim().is_empty() => {
                        s.trim().to_string()
                    }
                    Some(val) if val.is_object() => to_string(val).map_err(|err: Error| {
                        format!("failed to serialize manifest_json object: {err}")
                    })?,
                    _ => {
                        return Err(format!(
                            "missing required non-empty field `{CC_KEY_MANIFEST_JSON}`"
                        ));
                    }
                };
                Ok(Self::ImportPluginJson { manifest_json })
            }
            TOOL_CLIENT_LIST_MODELS => Ok(Self::ListModels),
            TOOL_CLIENT_SELECT_MODEL => {
                let profile_id: String = Self::require_non_empty_str(&obj, CC_KEY_PROFILE_ID)?;
                Ok(Self::SelectModel { profile_id })
            }
            TOOL_CLIENT_SET_PERMISSION_MODE => {
                let raw_mode: String = Self::require_non_empty_str(&obj, CC_KEY_MODE)?;
                let mode: PermissionMode =
                    PermissionMode::from_str_loose(&raw_mode).ok_or_else(|| {
                        format!(
                            "invalid permission mode `{raw_mode}`; expected `ask`, `auto`, `yolo`, `plan`, or `accept-edits`"
                        )
                    })?;
                Ok(Self::SetPermissionMode { mode })
            }
            TOOL_CLIENT_COMPACT_CONTEXT => {
                let keep_ratio_pct: Option<u8> = match obj.get(CC_KEY_KEEP_RATIO_PCT) {
                    None | Some(serde_json::Value::Null) => None,
                    Some(val) => {
                        let Some(pct) = val.as_u64() else {
                            return Err(format!(
                                "field `{CC_KEY_KEEP_RATIO_PCT}` must be an integer"
                            ));
                        };
                        let clamped: u8 = (pct.min(u64::from(u8::MAX)) as u8).clamp(
                            MIN_AUTO_COMPACT_KEEP_RATIO_PCT,
                            MAX_AUTO_COMPACT_KEEP_RATIO_PCT,
                        );
                        Some(clamped)
                    }
                };
                Ok(Self::CompactContext { keep_ratio_pct })
            }
            TOOL_CLIENT_VOICE_SPEAK => {
                let text: String = Self::require_non_empty_str(&obj, CC_KEY_TEXT)?;
                Ok(Self::VoiceSpeak { text })
            }
            TOOL_CLIENT_VOICE_STOP => Ok(Self::VoiceStop),
            TOOL_CLIENT_VOICE_CONFIG => Self::parse_voice_config(&obj),
            TOOL_CLIENT_SET_LOCALE => {
                let raw_locale: String = Self::require_non_empty_str(&obj, CC_KEY_LOCALE)?;
                let locale: AppLocale = AppLocale::from_tag_loose(&raw_locale).ok_or_else(|| {
                    format!("invalid locale `{raw_locale}`; expected auto, en, zh-CN, zh-TW, ja, ko, es, fr, de, pt, ru, or ar")
                })?;
                Ok(Self::SetLocale { locale })
            }
            TOOL_CLIENT_EXPORT_THREAD => {
                let format: ClientExportFormat = match Self::opt_non_empty_str(&obj, CC_KEY_FORMAT)
                {
                    Some(raw_fmt) => {
                        ClientExportFormat::from_str_loose(&raw_fmt).ok_or_else(|| {
                            format!("invalid export format `{raw_fmt}`; expected `md` or `json`")
                        })?
                    }
                    None => ClientExportFormat::Markdown,
                };
                Ok(Self::ExportThread { format })
            }
            TOOL_CLIENT_GET_SNAPSHOT => Ok(Self::GetClientSnapshot),
            TOOL_CLIENT_MEMORY_REMEMBER => {
                let content: String = Self::require_non_empty_str(&obj, CC_KEY_CONTENT)?;
                let category: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_CATEGORY);
                Ok(Self::MemoryRemember { content, category })
            }
            TOOL_CLIENT_MEMORY_RECALL => {
                let query: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_QUERY);
                Ok(Self::MemoryRecall { query })
            }
            TOOL_CLIENT_MEMORY_FORGET => {
                let id: String = Self::require_non_empty_str(&obj, CC_KEY_ID)?;
                Ok(Self::MemoryForget { id })
            }
            TOOL_CLIENT_UPSERT_MODEL => {
                let profile_id: String = Self::require_non_empty_str(&obj, CC_KEY_PROFILE_ID)?;
                let name: String = Self::opt_non_empty_str(&obj, CC_KEY_NAME)
                    .unwrap_or_else(|| profile_id.clone());
                let wire_api: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_WIRE_API);
                let base_url: String = Self::require_non_empty_str(&obj, CC_KEY_BASE_URL)?;
                let model_id: String = Self::require_non_empty_str(&obj, CC_KEY_MODEL_ID)?;
                let api_key: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_API_KEY);
                let context_window: Option<u32> = Self::opt_usize(&obj, CC_KEY_CONTEXT_WINDOW)?
                    .map(|v: usize| v.min(u32::MAX as usize) as u32);
                let request_params: Option<BTreeMap<String, serde_json::Value>> =
                    Self::opt_json_object_map(&obj, CC_KEY_REQUEST_PARAMS)?;
                let custom_headers: Option<BTreeMap<String, String>> =
                    Self::opt_string_map(&obj, CC_KEY_CUSTOM_HEADERS)?;
                let set_active: bool = Self::opt_bool(&obj, CC_KEY_SET_ACTIVE)?.unwrap_or(true);
                Ok(Self::UpsertModel {
                    profile_id,
                    name,
                    wire_api,
                    base_url,
                    model_id,
                    api_key,
                    context_window,
                    request_params,
                    custom_headers,
                    set_active,
                })
            }
            TOOL_CLIENT_DELETE_MODEL => {
                let profile_id: String = Self::require_non_empty_str(&obj, CC_KEY_PROFILE_ID)?;
                Ok(Self::DeleteModel { profile_id })
            }
            TOOL_CLIENT_RENAME_THREAD => {
                let thread_id: String = Self::require_non_empty_str(&obj, CC_KEY_THREAD_ID)?;
                let title: String = Self::require_non_empty_str(&obj, CC_KEY_TITLE)?;
                Ok(Self::RenameThread { thread_id, title })
            }
            TOOL_CLIENT_DELETE_THREAD => {
                let thread_id: String = Self::require_non_empty_str(&obj, CC_KEY_THREAD_ID)?;
                Ok(Self::DeleteThread { thread_id })
            }
            TOOL_CLIENT_SET_WORKSPACE => {
                let path: String = Self::require_non_empty_str(&obj, CC_KEY_PATH)?;
                Ok(Self::SetWorkspace { path })
            }
            TOOL_CLIENT_SET_CHAT_MODE => {
                let mode: String = Self::require_non_empty_str(&obj, CC_KEY_MODE)?;
                let objective: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_OBJECTIVE);
                Ok(Self::SetChatMode { mode, objective })
            }
            TOOL_CLIENT_UPDATE_CHARTER => {
                let goal: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_GOAL);
                let constraints: Option<Vec<String>> =
                    Self::opt_string_list(&obj, CC_KEY_CONSTRAINTS)?;
                let acceptance_criteria: Option<Vec<String>> =
                    Self::opt_string_list(&obj, CC_KEY_ACCEPTANCE_CRITERIA)?;
                Ok(Self::UpdateCharter {
                    goal,
                    constraints,
                    acceptance_criteria,
                })
            }
            TOOL_CLIENT_VOICE_CALL => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let thread_id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_THREAD_ID);
                let audio_route: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_AUDIO_ROUTE);
                let endpointing_mode: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_ENDPOINTING_MODE);
                let model_id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_MODEL_ID);
                Ok(Self::VoiceCallControl {
                    op,
                    thread_id,
                    audio_route,
                    endpointing_mode,
                    model_id,
                })
            }
            TOOL_CLIENT_UPDATE => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let kind: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_KIND);
                let auto_install: Option<bool> = Self::opt_bool(&obj, CC_KEY_AUTO_INSTALL)?;
                Ok(Self::UpdateControl {
                    op,
                    kind,
                    auto_install,
                })
            }
            TOOL_CLIENT_SANDBOX => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let mode: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_MODE);
                let path: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PATH);
                let network_policy: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_NETWORK_POLICY);
                let confirmed: Option<bool> = Self::opt_bool(&obj, CC_KEY_CONFIRMED)?;
                Ok(Self::SandboxControl {
                    op,
                    mode,
                    path,
                    network_policy,
                    confirmed,
                })
            }
            TOOL_CLIENT_PEER_A2A => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let bind_addr: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_BIND_ADDR);
                let token: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_TOKEN);
                let peer_id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PEER_ID);
                let peer_name: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PEER_NAME);
                let peer_url: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PEER_URL);
                let uri: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_URI);
                Ok(Self::PeerA2aControl {
                    op,
                    bind_addr,
                    token,
                    peer_id,
                    peer_name,
                    peer_url,
                    uri,
                })
            }
            TOOL_CLIENT_SESSION_CONTROL => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let thread_id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_THREAD_ID);
                let max_subagents: Option<usize> = Self::opt_usize(&obj, CC_KEY_MAX_SUBAGENTS)?;
                let message_id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_MESSAGE_ID);
                let path: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PATH);
                Ok(Self::SessionControl {
                    op,
                    thread_id,
                    max_subagents,
                    message_id,
                    path,
                })
            }
            TOOL_CLIENT_EXTENSIONS => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_ID);
                let scope: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_SCOPE);
                let url: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_URL);
                let content: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_CONTENT);
                Ok(Self::ExtensionsControl {
                    op,
                    id,
                    scope,
                    url,
                    content,
                })
            }
            TOOL_CLIENT_UI => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let overlay: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_OVERLAY);
                let settings_tab: Option<usize> = Self::opt_usize(&obj, CC_KEY_SETTINGS_TAB)?;
                Ok(Self::UiControl {
                    op,
                    overlay,
                    settings_tab,
                })
            }
            TOOL_CLIENT_SIGNAL_MESH => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let server_url: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_SERVER_URL);
                let topology_mode: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_TOPOLOGY_MODE);
                let network_name: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_NETWORK_NAME);
                let role: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_ROLE);
                let max_nodes: Option<usize> = Self::opt_usize(&obj, CC_KEY_MAX_NODES)?;
                let join_code: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_JOIN_CODE);
                let scope: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_SCOPE);
                let target_node_id: Option<String> =
                    Self::opt_non_empty_str(&obj, CC_KEY_TARGET_NODE_ID);
                let target_role: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_TARGET_ROLE);
                let message: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_MESSAGE);
                Ok(Self::SignalMeshControl {
                    op,
                    server_url,
                    topology_mode,
                    network_name,
                    role,
                    max_nodes,
                    join_code,
                    scope,
                    target_node_id,
                    target_role,
                    message,
                })
            }
            TOOL_CLIENT_SNAPSHOT => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let label: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_LABEL);
                let selector: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_SELECTOR);
                Ok(Self::SnapshotControl {
                    op,
                    label,
                    selector,
                })
            }
            TOOL_CLIENT_MODELS_ADMIN => {
                let op: String = Self::require_non_empty_str(&obj, CC_KEY_OP)?;
                let profile_id: Option<String> = Self::opt_non_empty_str(&obj, CC_KEY_PROFILE_ID);
                Ok(Self::ModelsAdmin { op, profile_id })
            }
            other => Err(format!("unknown client control tool `{other}`")),
        }
    }

    /// Parses raw JSON arguments text into a JSON object map.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON arguments string.
    ///
    /// # Returns
    ///
    /// - `Result<Map<String, serde_json::Value>, String>` - Parsed object map or diagnostic error.
    fn parse_args_object(args_json: &str) -> Result<Map<String, serde_json::Value>, String> {
        let trimmed: &str = args_json.trim();
        if trimmed.is_empty() {
            return Ok(Map::new());
        }
        let val: serde_json::Value = from_str::<serde_json::Value>(trimmed)
            .map_err(|err: Error| format!("invalid client control JSON arguments: {err}"))?;
        match val {
            serde_json::Value::Object(map) => Ok(map),
            _ => Err(CC_ERR_INVALID_JSON_OBJECT.to_string()),
        }
    }

    /// Extracts a required non-empty trimmed string field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Trimmed non-empty string or diagnostic error.
    fn require_non_empty_str(
        obj: &Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<String, String> {
        let Some(raw) = obj.get(key).and_then(|v: &serde_json::Value| v.as_str()) else {
            return Err(format!("missing required string field `{key}`"));
        };
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return Err(format!("field `{key}` must be non-empty"));
        }
        Ok(trimmed.to_string())
    }

    /// Extracts an optional non-empty trimmed string field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Trimmed string when present and non-empty.
    fn opt_non_empty_str(obj: &Map<String, serde_json::Value>, key: &str) -> Option<String> {
        obj.get(key)
            .and_then(|v: &serde_json::Value| v.as_str())
            .map(|s: &str| s.trim().to_string())
            .filter(|s: &String| !s.is_empty())
    }

    /// Extracts a required boolean field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - Boolean value or diagnostic error.
    fn require_bool(obj: &Map<String, serde_json::Value>, key: &str) -> Result<bool, String> {
        obj.get(key)
            .and_then(|v: &serde_json::Value| v.as_bool())
            .ok_or_else(|| format!("missing required boolean field `{key}`"))
    }

    /// Extracts an optional boolean field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<bool>, String>` - Parsed optional boolean or type mismatch error.
    fn opt_bool(obj: &Map<String, serde_json::Value>, key: &str) -> Result<Option<bool>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(serde_json::Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(format!("field `{key}` must be a boolean")),
        }
    }

    /// Extracts an optional `usize` integer field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<usize>, String>` - Parsed optional `usize` or type error.
    fn opt_usize(obj: &Map<String, serde_json::Value>, key: &str) -> Result<Option<usize>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(val) => val
                .as_u64()
                .map(|n: u64| Some(n as usize))
                .ok_or_else(|| format!("field `{key}` must be a non-negative integer")),
        }
    }

    /// Extracts a required strictly positive `u64` field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<u64, String>` - Positive integer or diagnostic error.
    fn require_positive_u64(
        obj: &Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<u64, String> {
        let Some(num) = obj.get(key).and_then(|v: &serde_json::Value| v.as_u64()) else {
            return Err(format!("missing required integer field `{key}`"));
        };
        if num == 0 {
            return Err(CC_ERR_INTERVAL_POSITIVE.to_string());
        }
        Ok(num)
    }

    /// Extracts an optional strictly positive `u64` field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<u64>, String>` - Optional positive integer or diagnostic error.
    fn opt_positive_u64(
        obj: &Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<Option<u64>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(val) => {
                let Some(num) = val.as_u64() else {
                    return Err(format!("field `{key}` must be a positive integer"));
                };
                if num == 0 {
                    return Err(CC_ERR_INTERVAL_POSITIVE.to_string());
                }
                Ok(Some(num))
            }
        }
    }

    /// Extracts an optional finite `f32` field from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<f32>, String>` - Optional finite float or diagnostic error.
    fn opt_f32(obj: &Map<String, serde_json::Value>, key: &str) -> Result<Option<f32>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(val) => {
                let Some(num) = val.as_f64() else {
                    return Err(format!("field `{key}` must be a number"));
                };
                let f_val: f32 = num as f32;
                if !f_val.is_finite() {
                    return Err(format!("field `{key}` must be a finite number"));
                }
                Ok(Some(f_val))
            }
        }
    }

    /// Extracts an optional JSON object map of arbitrary key-value parameters from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<BTreeMap<String, serde_json::Value>>, String>` - Parsed parameter map or type error.
    fn opt_json_object_map(
        obj: &Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<Option<BTreeMap<String, serde_json::Value>>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(serde_json::Value::Object(entries)) => {
                let mut out: BTreeMap<String, serde_json::Value> = BTreeMap::new();
                for (k, v) in entries.iter() {
                    let trimmed: &str = k.trim();
                    if !trimmed.is_empty() {
                        let _: Option<serde_json::Value> =
                            out.insert(trimmed.to_string(), v.clone());
                    }
                }
                Ok(Some(out))
            }
            Some(_) => Err(format!("field `{key}` must be a JSON object")),
        }
    }

    /// Extracts an optional JSON object map of string key-value entries from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<BTreeMap<String, String>>, String>` - Parsed string map or type error.
    fn opt_string_map(
        obj: &Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<Option<BTreeMap<String, String>>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(serde_json::Value::Object(entries)) => {
                let mut out: BTreeMap<String, String> = BTreeMap::new();
                for (k, v) in entries.iter() {
                    let trimmed_k: &str = k.trim();
                    if trimmed_k.is_empty() {
                        continue;
                    }
                    let Some(val_str) = v.as_str() else {
                        return Err(format!("field `{key}.{trimmed_k}` must be a string"));
                    };
                    let _: Option<String> =
                        out.insert(trimmed_k.to_string(), val_str.trim().to_string());
                }
                Ok(Some(out))
            }
            Some(_) => Err(format!("field `{key}` must be a JSON object of strings")),
        }
    }

    /// Extracts an optional array of non-empty strings from `obj`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    /// - `&str` - Field key name.
    ///
    /// # Returns
    ///
    /// - `Result<Option<Vec<String>>, String>` - Parsed string list or type error.
    fn opt_string_list(
        obj: &Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<Option<Vec<String>>, String> {
        match obj.get(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(serde_json::Value::Array(items)) => {
                let mut out: Vec<String> = Vec::with_capacity(items.len());
                for item in items.iter() {
                    let Some(s) = item.as_str() else {
                        return Err(format!("field `{key}` elements must be strings"));
                    };
                    let trimmed: &str = s.trim();
                    if !trimmed.is_empty() {
                        out.push(trimmed.to_string());
                    }
                }
                Ok(Some(out))
            }
            Some(_) => Err(format!("field `{key}` must be an array of strings")),
        }
    }

    /// Parses arguments for `client_set_theme`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated [`Self::SetTheme`] action or error.
    fn parse_set_theme(obj: &Map<String, serde_json::Value>) -> Result<Self, String> {
        let scheme: Option<String> =
            Self::opt_non_empty_str(obj, CC_KEY_SCHEME).map(|s: String| s.to_ascii_lowercase());
        let mode: Option<String> = match Self::opt_non_empty_str(obj, CC_KEY_MODE) {
            Some(raw_mode) => {
                let lower: String = raw_mode.to_ascii_lowercase();
                if lower == THEME_MODE_SYSTEM
                    || lower == THEME_MODE_LIGHT
                    || lower == THEME_MODE_DARK
                    || lower == THEME_MODE_TOGGLE
                {
                    Some(lower)
                } else {
                    return Err(format!(
                        "invalid theme mode `{raw_mode}`; expected `system`, `light`, `dark`, or `toggle`"
                    ));
                }
            }
            None => None,
        };
        if scheme.is_none() && mode.is_none() {
            return Err(CC_ERR_THEME_EMPTY.to_string());
        }
        Ok(Self::SetTheme { scheme, mode })
    }

    /// Parses arguments for `client_update_preferences`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated [`Self::UpdatePreferences`] action or error.
    fn parse_update_preferences(obj: &Map<String, serde_json::Value>) -> Result<Self, String> {
        let mut patch: ClientPreferencesPatch = ClientPreferencesPatch::default();
        if let Some(raw_density) = Self::opt_non_empty_str(obj, CC_KEY_DENSITY) {
            let lower: String = raw_density.to_ascii_lowercase();
            let parsed: UiDensity = match lower.as_str() {
                CC_DENSITY_COMPACT => UiDensity::Compact,
                CC_DENSITY_COMFORTABLE => UiDensity::Comfortable,
                CC_DENSITY_SPACIOUS => UiDensity::Spacious,
                _ => {
                    return Err(format!(
                        "invalid density `{raw_density}`; expected `compact`, `comfortable`, or `spacious`"
                    ));
                }
            };
            let _: &mut ClientPreferencesPatch = patch.set_density(Some(parsed));
        }
        if let Some(raw_radius) = Self::opt_non_empty_str(obj, CC_KEY_CORNER_RADIUS) {
            let lower: String = raw_radius.to_ascii_lowercase();
            let parsed: CornerRadiusPreset = match lower.as_str() {
                CC_RADIUS_SHARP => CornerRadiusPreset::Sharp,
                CC_RADIUS_BALANCED => CornerRadiusPreset::Balanced,
                CC_RADIUS_ROUNDED => CornerRadiusPreset::Rounded,
                _ => {
                    return Err(format!(
                        "invalid corner_radius `{raw_radius}`; expected `sharp`, `balanced`, or `rounded`"
                    ));
                }
            };
            let _: &mut ClientPreferencesPatch = patch.set_corner_radius(Some(parsed));
        }
        if let Some(raw_scale) = Self::opt_non_empty_str(obj, CC_KEY_FONT_SCALE) {
            let lower: String = raw_scale.to_ascii_lowercase();
            let parsed: FontScalePreset = match lower.as_str() {
                CC_FONT_SCALE_90
                | CC_FONT_SCALE_90_SNAKE
                | CC_FONT_SCALE_90_NUM
                | CC_FONT_SCALE_90_FACTOR => FontScalePreset::Scale90,
                CC_FONT_SCALE_100
                | CC_FONT_SCALE_100_SNAKE
                | CC_FONT_SCALE_100_NUM
                | CC_FONT_SCALE_100_FACTOR => FontScalePreset::Scale100,
                CC_FONT_SCALE_110
                | CC_FONT_SCALE_110_SNAKE
                | CC_FONT_SCALE_110_NUM
                | CC_FONT_SCALE_110_FACTOR => FontScalePreset::Scale110,
                _ => {
                    return Err(format!(
                        "invalid font_scale `{raw_scale}`; expected `scale90`, `scale100`, or `scale110`"
                    ));
                }
            };
            let _: &mut ClientPreferencesPatch = patch.set_font_scale(Some(parsed));
        }
        if let Some(raw_lane) = Self::opt_non_empty_str(obj, CC_KEY_READING_LANE_WIDTH) {
            let lower: String = raw_lane.to_ascii_lowercase();
            let parsed: ReadingLaneWidth = match lower.as_str() {
                CC_LANE_NARROW => ReadingLaneWidth::Narrow,
                CC_LANE_STANDARD => ReadingLaneWidth::Standard,
                CC_LANE_WIDE => ReadingLaneWidth::Wide,
                CC_LANE_FULL => ReadingLaneWidth::Full,
                _ => {
                    return Err(format!(
                        "invalid reading_lane_width `{raw_lane}`; expected `narrow`, `standard`, `wide`, or `full`"
                    ));
                }
            };
            let _: &mut ClientPreferencesPatch = patch.set_reading_lane_width(Some(parsed));
        }
        if let Some(width) = Self::opt_f32(obj, CC_KEY_SIDEBAR_WIDTH_PX)? {
            let _: &mut ClientPreferencesPatch = patch.set_sidebar_width_px(Some(width));
        }
        if let Some(enabled) = Self::opt_bool(obj, CC_KEY_AUTO_COMPACT_ENABLED)? {
            let _: &mut ClientPreferencesPatch = patch.set_auto_compact_enabled(Some(enabled));
        }
        if let Some(val) = obj.get(CC_KEY_AUTO_COMPACT_THRESHOLD_PCT)
            && !val.is_null()
        {
            let Some(pct) = val.as_u64() else {
                return Err(format!(
                    "field `{CC_KEY_AUTO_COMPACT_THRESHOLD_PCT}` must be an integer"
                ));
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_auto_compact_threshold_pct(Some(pct.min(u64::from(u8::MAX)) as u8));
        }
        if let Some(val) = obj.get(CC_KEY_AUTO_COMPACT_KEEP_RATIO_PCT)
            && !val.is_null()
        {
            let Some(ratio) = val.as_u64() else {
                return Err(format!(
                    "field `{CC_KEY_AUTO_COMPACT_KEEP_RATIO_PCT}` must be an integer"
                ));
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_auto_compact_keep_ratio_pct(Some(ratio.min(u64::from(u8::MAX)) as u8));
        }
        if let Some(cap) = Self::opt_usize(obj, CC_KEY_MAX_TOOL_CALLS)? {
            let _: &mut ClientPreferencesPatch = patch.set_max_tool_calls(Some(cap));
        }
        if let Some(subagents) = Self::opt_usize(obj, CC_KEY_MAX_SUBAGENTS)? {
            let _: &mut ClientPreferencesPatch = patch.set_max_subagents(Some(subagents));
        }
        if let Some(val) = obj.get(CC_KEY_CUSTOM_SYSTEM_PERSONA)
            && !val.is_null()
        {
            let Some(persona) = val.as_str() else {
                return Err(format!(
                    "field `{CC_KEY_CUSTOM_SYSTEM_PERSONA}` must be a string"
                ));
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_custom_system_persona(Some(persona.to_string()));
        }
        if let Some(auto_hide) = Self::opt_bool(obj, CC_KEY_AUTO_HIDE_CHROME_ON_SCROLL)? {
            let _: &mut ClientPreferencesPatch =
                patch.set_auto_hide_chrome_on_scroll(Some(auto_hide));
        }
        if let Some(scheme) = Self::opt_non_empty_str(obj, CC_KEY_DESIGN_SCHEME)
            .or_else(|| Self::opt_non_empty_str(obj, CC_KEY_SCHEME))
        {
            let _: &mut ClientPreferencesPatch =
                patch.set_design_scheme(Some(scheme.to_ascii_lowercase()));
        }
        if let Some(raw_mode) = Self::opt_non_empty_str(obj, CC_KEY_THEME_MODE)
            .or_else(|| Self::opt_non_empty_str(obj, CC_KEY_MODE))
        {
            let lower: String = raw_mode.to_ascii_lowercase();
            if lower == THEME_MODE_SYSTEM || lower == THEME_MODE_LIGHT || lower == THEME_MODE_DARK {
                let _: &mut ClientPreferencesPatch = patch.set_theme_mode(Some(lower));
            } else {
                return Err(format!(
                    "invalid theme_mode `{raw_mode}`; expected `system`, `light`, or `dark`"
                ));
            }
        }
        if let Some(raw_locale) = Self::opt_non_empty_str(obj, CC_KEY_UI_LOCALE)
            .or_else(|| Self::opt_non_empty_str(obj, CC_KEY_LOCALE))
        {
            let parsed_loc: AppLocale = AppLocale::from_tag_loose(&raw_locale).ok_or_else(|| {
                format!("invalid ui_locale `{raw_locale}`; expected auto, en, zh-CN, zh-TW, ja, ko, es, fr, de, pt, ru, or ar")
            })?;
            let _: &mut ClientPreferencesPatch = patch.set_ui_locale(Some(parsed_loc));
        }
        if let Some(raw_level) = Self::opt_non_empty_str(obj, CC_KEY_OUTPUT_LEVEL) {
            let lower: String = raw_level.to_ascii_lowercase();
            let parsed_lvl: ChatOutputLevel = match lower.as_str() {
                CC_OUTPUT_LEVEL_AI_ONLY | CC_OUTPUT_LEVEL_AI_ONLY_DASH => ChatOutputLevel::AiOnly,
                CC_OUTPUT_LEVEL_TOOL_CALLS | CC_OUTPUT_LEVEL_TOOL_CALLS_DASH => {
                    ChatOutputLevel::ToolCalls
                }
                CC_OUTPUT_LEVEL_FULL_PROCESS
                | CC_OUTPUT_LEVEL_FULL_PROCESS_DASH
                | CC_OUTPUT_LEVEL_FULL => ChatOutputLevel::FullProcess,
                _ => {
                    return Err(format!(
                        "invalid output_level `{raw_level}`; expected `ai_only`, `tool_calls`, or `full_process`"
                    ));
                }
            };
            let _: &mut ClientPreferencesPatch = patch.set_output_level(Some(parsed_lvl));
        }
        if let Some(reduced) = Self::opt_bool(obj, CC_KEY_REDUCED_MOTION)? {
            let _: &mut ClientPreferencesPatch = patch.set_reduced_motion(Some(reduced));
        }
        if let Some(raw_dispatch) = Self::opt_non_empty_str(obj, CC_KEY_SEND_DISPATCH_MODE) {
            let lower: String = raw_dispatch.to_ascii_lowercase();
            let parsed_dispatch: SendDispatchMode = match lower.as_str() {
                CC_DISPATCH_QUEUE => SendDispatchMode::Queue,
                CC_DISPATCH_INTERRUPT => SendDispatchMode::Interrupt,
                _ => {
                    return Err(format!(
                        "invalid send_dispatch_mode `{raw_dispatch}`; expected `queue` or `interrupt`"
                    ));
                }
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_send_dispatch_mode(Some(parsed_dispatch));
        }
        if let Some(left_open) = Self::opt_bool(obj, CC_KEY_DEFAULT_LEFT_PANE_OPEN)? {
            let _: &mut ClientPreferencesPatch = patch.set_default_left_pane_open(Some(left_open));
        }
        if let Some(right_open) = Self::opt_bool(obj, CC_KEY_DEFAULT_RIGHT_PANE_OPEN)? {
            let _: &mut ClientPreferencesPatch =
                patch.set_default_right_pane_open(Some(right_open));
        }
        if let Some(roots) = Self::opt_string_list(obj, CC_KEY_ALLOWED_WORKSPACE_ROOTS)? {
            let _: &mut ClientPreferencesPatch = patch.set_allowed_workspace_roots(Some(roots));
        }
        if let Some(require_os) = Self::opt_bool(obj, CC_KEY_SANDBOX_REQUIRE_OS_ISOLATION)? {
            let _: &mut ClientPreferencesPatch =
                patch.set_sandbox_require_os_isolation(Some(require_os));
        }
        if let Some(val) = obj.get(CC_KEY_HOT_UPDATE_URL)
            && !val.is_null()
        {
            let Some(url) = val.as_str() else {
                return Err(format!("field `{CC_KEY_HOT_UPDATE_URL}` must be a string"));
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_hot_update_url(Some(url.trim().to_string()));
        }
        if let Some(val) = obj.get(CC_KEY_HOT_UPDATE_PROJECT)
            && !val.is_null()
        {
            let Some(project) = val.as_str() else {
                return Err(format!(
                    "field `{CC_KEY_HOT_UPDATE_PROJECT}` must be a string"
                ));
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_hot_update_project(Some(project.trim().to_string()));
        }
        if let Some(val) = obj.get(CC_KEY_HOT_UPDATE_CHANNEL)
            && !val.is_null()
        {
            let Some(channel) = val.as_str() else {
                return Err(format!(
                    "field `{CC_KEY_HOT_UPDATE_CHANNEL}` must be a string"
                ));
            };
            let _: &mut ClientPreferencesPatch =
                patch.set_hot_update_channel(Some(channel.trim().to_string()));
        }
        Ok(Self::UpdatePreferences(patch))
    }

    /// Parses arguments for `client_voice_config`.
    ///
    /// # Arguments
    ///
    /// - `&Map<String, serde_json::Value>` - Parsed arguments object.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated [`Self::VoiceConfig`] action or error.
    fn parse_voice_config(obj: &Map<String, serde_json::Value>) -> Result<Self, String> {
        let mut patch: ClientVoiceConfigPatch = ClientVoiceConfigPatch::default();
        if let Some(tts_id) = Self::opt_non_empty_str(obj, CC_KEY_ACTIVE_TTS_MODEL_ID) {
            let _: &mut ClientVoiceConfigPatch = patch.set_active_tts_model_id(Some(tts_id));
        }
        if let Some(stt_id) = Self::opt_non_empty_str(obj, CC_KEY_ACTIVE_STT_MODEL_ID) {
            let _: &mut ClientVoiceConfigPatch = patch.set_active_stt_model_id(Some(stt_id));
        }
        if let Some(rate) = Self::opt_f32(obj, CC_KEY_TTS_RATE)? {
            if rate <= 0.0 {
                return Err(CC_ERR_INVALID_TTS_RATE.to_string());
            }
            let _: &mut ClientVoiceConfigPatch = patch.set_tts_rate(Some(rate));
        }
        if let Some(lang) = Self::opt_non_empty_str(obj, CC_KEY_STT_LANGUAGE) {
            let _: &mut ClientVoiceConfigPatch = patch.set_stt_language(Some(lang));
        }
        if let Some(auto_speak) = Self::opt_bool(obj, CC_KEY_AUTO_SPEAK_REPLIES)? {
            let _: &mut ClientVoiceConfigPatch = patch.set_auto_speak_replies(Some(auto_speak));
        }
        if let Some(auto_submit) = Self::opt_bool(obj, CC_KEY_AUTO_SUBMIT_DICTATION)? {
            let _: &mut ClientVoiceConfigPatch = patch.set_auto_submit_dictation(Some(auto_submit));
        }
        Ok(Self::VoiceConfig(patch))
    }
}
