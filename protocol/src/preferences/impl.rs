use super::*;

/// Default telemetry visibility enabling all compact telemetry indicators.
impl Default for TelemetryVisibility {
    /// Creates default telemetry visibility with every indicator enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Default telemetry visibility settings.
    fn default() -> Self {
        Self::new(true, true, true, true)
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
            default_right_pane_open: true,
            reading_lane_width: ReadingLaneWidth::Standard,
            custom_system_persona: String::new(),
            telemetry: TelemetryVisibility::default(),
            reduced_motion: false,
            auto_compact_enabled: DEFAULT_AUTO_COMPACT_ENABLED,
            auto_compact_threshold_pct: DEFAULT_AUTO_COMPACT_THRESHOLD_PCT,
            auto_compact_keep_recent_turns: DEFAULT_AUTO_COMPACT_KEEP_RECENT_TURNS,
            context_window_override_tokens: DEFAULT_CONTEXT_WINDOW_OVERRIDE_TOKENS,
            send_dispatch_mode: SendDispatchMode::Queue,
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
    /// Returns `true` when the persisted appearance mode selects dark mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for dark appearance, `false` for light appearance.
    #[must_use]
    pub fn is_dark_mode(&self) -> bool {
        self.get_theme_mode()
            .trim()
            .eq_ignore_ascii_case(THEME_MODE_DARK)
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
        let clean_keep: usize = out.get_auto_compact_keep_recent_turns().clamp(
            MIN_AUTO_COMPACT_KEEP_RECENT_TURNS,
            MAX_AUTO_COMPACT_KEEP_RECENT_TURNS,
        );
        let _: &mut Self = out.set_auto_compact_keep_recent_turns(clean_keep);
        let raw_window: u64 = out.get_context_window_override_tokens();
        let clean_window: u64 = if raw_window == 0 {
            0
        } else {
            raw_window.clamp(
                MIN_CONTEXT_WINDOW_OVERRIDE_TOKENS,
                MAX_CONTEXT_WINDOW_OVERRIDE_TOKENS,
            )
        };
        let _: &mut Self = out.set_context_window_override_tokens(clean_window);
        out
    }
}
