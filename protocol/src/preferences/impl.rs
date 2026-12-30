use super::*;

/// Default telemetry visibility keeping the initial workspace free of verbose indicators.
impl Default for TelemetryVisibility {
    /// Creates default telemetry visibility with every optional indicator hidden.
    ///
    /// # Returns
    ///
    /// - `Self` - Quiet default telemetry visibility settings.
    fn default() -> Self {
        Self::new(false, false, false, false)
    }
}

/// Default Tier-2 new-session configuration inheriting safe local defaults.
impl Default for NewSessionDefaults {
    /// Creates default new-session configuration without binding to any specific model or folder.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean default new-session template.
    fn default() -> Self {
        Self {
            default_workspace_path: String::new(),
            default_permission_mode: PermissionMode::AskAlways,
            default_model_profile_id: String::new(),
            default_output_level: ChatOutputLevel::AiOnly,
            default_execution_target: ThreadExecutionTarget::Local,
        }
    }
}

/// Default customization preferences preserving zero built-in prompts and balanced layout.
impl Default for UserPreferences {
    /// Creates default user preferences aligned with the clean Shadcn Light baseline.
    ///
    /// # Returns
    ///
    /// - `Self` - Default user preferences snapshot.
    fn default() -> Self {
        Self {
            design_scheme: DEFAULT_DESIGN_SCHEME.to_string(),
            theme_mode: DEFAULT_THEME_MODE.to_string(),
            density: UiDensity::Comfortable,
            corner_radius: CornerRadiusPreset::Balanced,
            font_scale: FontScalePreset::Scale100,
            sidebar_width_px: DEFAULT_SIDEBAR_WIDTH_PX,
            default_left_pane_open: true,
            default_right_pane_open: false,
            reading_lane_width: ReadingLaneWidth::Full,
            custom_system_persona: String::new(),
            telemetry: TelemetryVisibility::default(),
            reduced_motion: false,
            auto_compact_enabled: DEFAULT_AUTO_COMPACT_ENABLED,
            auto_compact_threshold_pct: DEFAULT_AUTO_COMPACT_THRESHOLD_PCT,
            send_dispatch_mode: SendDispatchMode::Queue,
            ui_locale: AppLocale::Auto,
            auto_hide_chrome_on_scroll: DEFAULT_AUTO_HIDE_CHROME_ON_SCROLL,
            output_level: ChatOutputLevel::AiOnly,
            right_explorer_width_px: DEFAULT_RIGHT_EXPLORER_WIDTH_PX,
            code_viewer_width_px: DEFAULT_CODE_VIEWER_WIDTH_PX,
            max_subagents: DEFAULT_MAX_SUBAGENTS,
            max_tool_calls: DEFAULT_MAX_TOOL_CALLS,
            auto_compact_keep_ratio_pct: DEFAULT_AUTO_COMPACT_KEEP_RATIO_PCT,
            new_session_defaults: NewSessionDefaults::default(),
            allowed_workspace_roots: Vec::new(),
            sandbox_mode: DEFAULT_SANDBOX_MODE.to_string(),
            sandbox_allowed_read_paths: Vec::new(),
            sandbox_allowed_write_paths: Vec::new(),
            sandbox_denied_paths: Vec::new(),
            sandbox_network: DEFAULT_SANDBOX_NETWORK.to_string(),
            sandbox_require_os_isolation: DEFAULT_SANDBOX_REQUIRE_OS_ISOLATION,
            pinned_sidebar_plugin_ids: Vec::new(),
            signaling_server_url: DEFAULT_SIGNALING_SERVER_URL.to_string(),
            hot_update_url: String::new(),
            hot_update_project: DEFAULT_HOT_UPDATE_PROJECT.to_string(),
            hot_update_channel: DEFAULT_HOT_UPDATE_CHANNEL.to_string(),
        }
    }
}

/// Visibility, indexing, and cycling helpers for [`ChatOutputLevel`].
impl ChatOutputLevel {
    /// Returns `true` when model reasoning traces should be rendered in Chat.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for [`Self::FullProcess`].
    #[must_use]
    pub fn shows_reasoning(&self) -> bool {
        matches!(self, Self::FullProcess)
    }

    /// Returns `true` when collapsible tool, command, MCP, and vision call cards should be rendered in Chat.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for [`Self::ToolCalls`] and [`Self::FullProcess`].
    #[must_use]
    pub fn shows_tool_calls(&self) -> bool {
        matches!(self, Self::ToolCalls | Self::FullProcess)
    }

    /// Returns `true` when per-message token and latency telemetry badges should be rendered in Chat.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for [`Self::FullProcess`].
    #[must_use]
    pub fn shows_message_tokens(&self) -> bool {
        matches!(self, Self::FullProcess)
    }

    /// Maps this output level to its zero-based segmented control index (`0=AiOnly`, `1=ToolCalls`, `2=FullProcess`).
    ///
    /// # Returns
    ///
    /// - `usize` - Zero-based segmented control index.
    #[must_use]
    pub fn to_index(&self) -> usize {
        match self {
            Self::AiOnly => 0,
            Self::ToolCalls => 1,
            Self::FullProcess => 2,
        }
    }

    /// Resolves a zero-based segmented control index into a [`ChatOutputLevel`], defaulting out-of-range values to [`Self::FullProcess`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based segmented control index.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding output display level.
    #[must_use]
    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::AiOnly,
            1 => Self::ToolCalls,
            _ => Self::FullProcess,
        }
    }

    /// Returns the next output display level in the quick-cycle order (`FullProcess -> ToolCalls -> AiOnly -> FullProcess`).
    ///
    /// # Returns
    ///
    /// - `Self` - Next cycled output display level.
    #[must_use]
    pub fn next(&self) -> Self {
        match self {
            Self::FullProcess => Self::ToolCalls,
            Self::ToolCalls => Self::AiOnly,
            Self::AiOnly => Self::FullProcess,
        }
    }
}

/// BCP-47 tag, layout direction, and enumeration helpers for [`AppLocale`].
impl AppLocale {
    /// Returns the canonical BCP-47 language tag (or `"auto"` for system detection).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical BCP-47 tag string for this locale preference.
    #[must_use]
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Auto => LOCALE_TAG_AUTO,
            Self::En => LOCALE_TAG_EN,
            Self::ZhCn => LOCALE_TAG_ZH_CN,
            Self::ZhTw => LOCALE_TAG_ZH_TW,
            Self::Ja => LOCALE_TAG_JA,
            Self::Ko => LOCALE_TAG_KO,
            Self::Es => LOCALE_TAG_ES,
            Self::Fr => LOCALE_TAG_FR,
            Self::De => LOCALE_TAG_DE,
            Self::Pt => LOCALE_TAG_PT,
            Self::Ru => LOCALE_TAG_RU,
            Self::Ar => LOCALE_TAG_AR,
        }
    }

    /// Returns `true` when this locale uses right-to-left reading direction.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Arabic (`AppLocale::Ar`), `false` otherwise.
    #[must_use]
    pub fn is_rtl(&self) -> bool {
        matches!(self, Self::Ar)
    }

    /// Returns all 11 concrete supported locales backed by embedded translation catalogs.
    ///
    /// # Returns
    ///
    /// - `&'static [Self]` - Ordered slice of concrete locales.
    #[must_use]
    pub fn all_concrete() -> &'static [Self] {
        &ALL_SUPPORTED_LOCALES
    }

    /// Returns all 12 language picker choices starting with [`Self::Auto`].
    ///
    /// # Returns
    ///
    /// - `&'static [Self]` - Ordered slice of language picker options.
    #[must_use]
    pub fn all_picker() -> &'static [Self] {
        &ALL_PICKER_LOCALES
    }

    /// Parses a case-insensitive BCP-47 tag or `"auto"` string into an [`AppLocale`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw locale tag (`"auto"`, `"en"`, `"zh-CN"`, `"zh-TW"`, `"ja"`, `"ko"`, `"es"`, `"fr"`, `"de"`, `"pt"`, `"ru"`, `"ar"`).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching locale variant when recognized.
    #[must_use]
    pub fn from_tag_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().replace('_', "-").to_ascii_lowercase();
        if normalized.is_empty() {
            return None;
        }
        if normalized == LOCALE_TAG_AUTO {
            return Some(Self::Auto);
        }
        if normalized == LOCALE_LOWER_ZH_TW
            || normalized == LOCALE_LOWER_ZH_HK
            || normalized == LOCALE_LOWER_ZH_MO
            || normalized.starts_with(LOCALE_LOWER_ZH_HANT)
        {
            return Some(Self::ZhTw);
        }
        if normalized == "zh"
            || normalized == LOCALE_LOWER_ZH_CN
            || normalized.starts_with(LOCALE_LOWER_ZH_HANS)
        {
            return Some(Self::ZhCn);
        }
        let primary: &str = normalized.split('-').next().unwrap_or("");
        match primary {
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "es" => Some(Self::Es),
            "fr" => Some(Self::Fr),
            "de" => Some(Self::De),
            "pt" => Some(Self::Pt),
            "ru" => Some(Self::Ru),
            "ar" => Some(Self::Ar),
            _ => None,
        }
    }
}

/// Scale factor helpers for [`FontScalePreset`].
impl FontScalePreset {
    /// Returns the floating-point typography multiplier for this preset.
    ///
    /// # Returns
    ///
    /// - `f32` - Scale multiplier (`0.90`, `1.00`, or `1.10`).
    #[must_use]
    pub fn factor(&self) -> f32 {
        match self {
            Self::Scale90 => FONT_SCALE_90_FACTOR,
            Self::Scale100 => FONT_SCALE_100_FACTOR,
            Self::Scale110 => FONT_SCALE_110_FACTOR,
        }
    }
}

/// Pixel width helpers for [`ReadingLaneWidth`].
impl ReadingLaneWidth {
    /// Returns the logical pixel maximum width, or `None` when [`Self::Full`] occupies 100%.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Logical pixel width ceiling or `None` for unconstrained full width.
    #[must_use]
    pub fn max_width_px(&self) -> Option<f32> {
        match self {
            Self::Narrow => Some(READING_LANE_NARROW_PX),
            Self::Standard => Some(READING_LANE_STANDARD_PX),
            Self::Wide => Some(READING_LANE_WIDE_PX),
            Self::Full => None,
        }
    }
}

/// Validation and normalization helpers for [`UserPreferences`].
impl UserPreferences {
    /// Returns `true` when the persisted appearance mode explicitly selects dark mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for explicit dark appearance, `false` otherwise.
    #[must_use]
    pub fn is_dark_mode(&self) -> bool {
        self.get_theme_mode()
            .trim()
            .eq_ignore_ascii_case(THEME_MODE_DARK)
    }

    /// Returns `true` when the persisted appearance mode explicitly selects light mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for explicit light appearance, `false` otherwise.
    #[must_use]
    pub fn is_light_mode(&self) -> bool {
        self.get_theme_mode()
            .trim()
            .eq_ignore_ascii_case(THEME_MODE_LIGHT)
    }

    /// Returns `true` when the persisted appearance mode follows the host OS system appearance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when following system appearance (`"system"` or unspecified).
    #[must_use]
    pub fn is_system_mode(&self) -> bool {
        !self.is_dark_mode() && !self.is_light_mode()
    }

    /// Returns a sanitized copy with clamped sidebar dimensions and normalized scheme/mode keys.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized preferences safe for persistence and layout consumption.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut out: Self = self.clone();
        let raw_scheme: String = out.get_design_scheme().trim().to_ascii_lowercase();
        let clean_scheme: String = if raw_scheme.is_empty() {
            DEFAULT_DESIGN_SCHEME.to_string()
        } else {
            raw_scheme
        };
        let _: &mut Self = out.set_design_scheme(clean_scheme);
        let clean_mode: String = if out.is_dark_mode() {
            THEME_MODE_DARK.to_string()
        } else if out.is_light_mode() {
            THEME_MODE_LIGHT.to_string()
        } else {
            DEFAULT_THEME_MODE.to_string()
        };
        let _: &mut Self = out.set_theme_mode(clean_mode);
        let raw_w: f32 = out.get_sidebar_width_px();
        let clean_w: f32 = if raw_w.is_finite() {
            raw_w.clamp(MIN_SIDEBAR_WIDTH_PX, MAX_SIDEBAR_WIDTH_PX)
        } else {
            DEFAULT_SIDEBAR_WIDTH_PX
        };
        let _: &mut Self = out.set_sidebar_width_px(clean_w);
        let clean_threshold: u8 = out.get_auto_compact_threshold_pct().clamp(
            MIN_AUTO_COMPACT_THRESHOLD_PCT,
            MAX_AUTO_COMPACT_THRESHOLD_PCT,
        );
        let _: &mut Self = out.set_auto_compact_threshold_pct(clean_threshold);
        let raw_exp_w: f32 = out.get_right_explorer_width_px();
        let clean_exp_w: f32 = if raw_exp_w.is_finite() {
            raw_exp_w.clamp(MIN_RIGHT_EXPLORER_WIDTH_PX, MAX_RIGHT_EXPLORER_WIDTH_PX)
        } else {
            DEFAULT_RIGHT_EXPLORER_WIDTH_PX
        };
        let _: &mut Self = out.set_right_explorer_width_px(clean_exp_w);
        let raw_code_w: f32 = out.get_code_viewer_width_px();
        let clean_code_w: f32 = if raw_code_w.is_finite() {
            raw_code_w.clamp(MIN_CODE_VIEWER_WIDTH_PX, MAX_CODE_VIEWER_WIDTH_PX)
        } else {
            DEFAULT_CODE_VIEWER_WIDTH_PX
        };
        let _: &mut Self = out.set_code_viewer_width_px(clean_code_w);
        let clean_subagents: usize = out
            .get_max_subagents()
            .clamp(MIN_MAX_SUBAGENTS, MAX_MAX_SUBAGENTS);
        let _: &mut Self = out.set_max_subagents(clean_subagents);
        let clean_tool_calls: usize = out
            .get_max_tool_calls()
            .clamp(MIN_MAX_TOOL_CALLS, MAX_MAX_TOOL_CALLS);
        let _: &mut Self = out.set_max_tool_calls(clean_tool_calls);
        let clean_keep_ratio: u8 = out.get_auto_compact_keep_ratio_pct().clamp(
            MIN_AUTO_COMPACT_KEEP_RATIO_PCT,
            MAX_AUTO_COMPACT_KEEP_RATIO_PCT,
        );
        let _: &mut Self = out.set_auto_compact_keep_ratio_pct(clean_keep_ratio);
        let mut clean_nsd: NewSessionDefaults = out.get_new_session_defaults().clone();
        let trimmed_ws: String = clean_nsd.get_default_workspace_path().trim().to_string();
        let trimmed_model: String = clean_nsd.get_default_model_profile_id().trim().to_string();
        let _: &mut NewSessionDefaults = clean_nsd
            .set_default_workspace_path(trimmed_ws)
            .set_default_model_profile_id(trimmed_model);
        let _: &mut Self = out.set_new_session_defaults(clean_nsd);
        let clean_roots: Vec<String> =
            sanitize_preference_path_list(out.get_allowed_workspace_roots());
        let clean_read: Vec<String> =
            sanitize_preference_path_list(out.get_sandbox_allowed_read_paths());
        let clean_write: Vec<String> =
            sanitize_preference_path_list(out.get_sandbox_allowed_write_paths());
        let clean_denied: Vec<String> =
            sanitize_preference_path_list(out.get_sandbox_denied_paths());
        let raw_sb_mode: String = out
            .get_sandbox_mode()
            .trim()
            .to_ascii_lowercase()
            .replace('-', "_");
        let clean_sb_mode: String = if ALLOWED_SANDBOX_MODES.contains(&raw_sb_mode.as_str()) {
            raw_sb_mode
        } else {
            DEFAULT_SANDBOX_MODE.to_string()
        };
        let raw_sb_net: String = out.get_sandbox_network().trim().to_string();
        let clean_sb_net: String = if raw_sb_net.is_empty() || raw_sb_net.contains('\0') {
            if clean_sb_mode == SANDBOX_MODE_READ_ONLY || clean_sb_mode == SANDBOX_MODE_RESTRICTED {
                SANDBOX_NETWORK_DENY_ALL.to_string()
            } else {
                DEFAULT_SANDBOX_NETWORK.to_string()
            }
        } else {
            raw_sb_net
        };
        let clean_pinned_plugins: Vec<String> =
            sanitize_preference_path_list(out.get_pinned_sidebar_plugin_ids());
        let raw_sig_url: String = out
            .get_signaling_server_url()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let clean_sig_url: String = if raw_sig_url.is_empty() || raw_sig_url.contains('\0') {
            DEFAULT_SIGNALING_SERVER_URL.to_string()
        } else {
            raw_sig_url
        };
        let raw_hot_url: String = out
            .get_hot_update_url()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let clean_hot_url: String = if raw_hot_url.contains('\0') {
            String::new()
        } else {
            raw_hot_url
        };
        let raw_hot_proj: String = out.get_hot_update_project().trim().to_string();
        let clean_hot_proj: String = if raw_hot_proj.is_empty() || raw_hot_proj.contains('\0') {
            DEFAULT_HOT_UPDATE_PROJECT.to_string()
        } else {
            raw_hot_proj
        };
        let raw_hot_chan: String = out.get_hot_update_channel().trim().to_string();
        let clean_hot_chan: String = if raw_hot_chan.is_empty() || raw_hot_chan.contains('\0') {
            DEFAULT_HOT_UPDATE_CHANNEL.to_string()
        } else {
            raw_hot_chan
        };
        let _: &mut Self = out
            .set_allowed_workspace_roots(clean_roots)
            .set_sandbox_mode(clean_sb_mode)
            .set_sandbox_allowed_read_paths(clean_read)
            .set_sandbox_allowed_write_paths(clean_write)
            .set_sandbox_denied_paths(clean_denied)
            .set_sandbox_network(clean_sb_net)
            .set_pinned_sidebar_plugin_ids(clean_pinned_plugins)
            .set_signaling_server_url(clean_sig_url)
            .set_hot_update_url(clean_hot_url)
            .set_hot_update_project(clean_hot_proj)
            .set_hot_update_channel(clean_hot_chan);
        out
    }
}
