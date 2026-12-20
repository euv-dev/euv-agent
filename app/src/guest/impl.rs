use super::*;

/// Canonical default values for `AgentHotSwapStateV1`.
impl Default for AgentHotSwapStateV1 {
    /// Returns the default `euv-agent` hot-swap state matching initial boot defaults.
    ///
    /// # Returns
    ///
    /// - `Self` - Default hot-swap state snapshot.
    fn default() -> Self {
        Self {
            schema_version: AGENT_HOT_SWAP_SCHEMA_V1,
            active_thread_id: String::new(),
            active_route: AGENT_GUEST_DEFAULT_ROUTE.to_string(),
            route_stack: Vec::new(),
            active_model_profile_id: String::new(),
            composer_draft: String::new(),
            theme_scheme_idx: Self::scheme_index(DesignScheme::default()),
            theme_mode_pref: Self::mode_pref_to_u8(ThemeModePreference::System),
            locale: AGENT_GUEST_DEFAULT_LOCALE.to_string(),
            active_llm_stream_id: 0,
            active_voice_call_stream_id: 0,
        }
    }
}

/// Deterministic binary wire codec, stream-reattachment, and theme-mapping helpers for `AgentHotSwapStateV1`.
impl AgentHotSwapStateV1 {
    /// Encodes a `ThemeModePreference` into its compact wire discriminant (`0 = Light`, `1 = Dark`, `2 = System`).
    ///
    /// # Arguments
    ///
    /// - `ThemeModePreference` - Mode preference value.
    ///
    /// # Returns
    ///
    /// - `u8` - Wire discriminant byte.
    #[must_use]
    pub fn mode_pref_to_u8(pref: ThemeModePreference) -> u8 {
        match pref {
            ThemeModePreference::Light => 0,
            ThemeModePreference::Dark => 1,
            ThemeModePreference::System => 2,
        }
    }

    /// Decodes a compact wire discriminant into a `ThemeModePreference`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Wire discriminant byte (`0..=2`).
    ///
    /// # Returns
    ///
    /// - `Result<ThemeModePreference, GuestAbiError>` - Decoded preference or `InvalidTag`.
    pub fn u8_to_mode_pref(raw: u8) -> Result<ThemeModePreference, GuestAbiError> {
        match raw {
            0 => Ok(ThemeModePreference::Light),
            1 => Ok(ThemeModePreference::Dark),
            2 => Ok(ThemeModePreference::System),
            other => Err(GuestAbiError::InvalidTag {
                kind: AGENT_GUEST_FIELD_THEME_MODE_PREF,
                tag: u32::from(other),
            }),
        }
    }

    /// Returns the stable index of `scheme` inside `DesignScheme::all()`.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design scheme.
    ///
    /// # Returns
    ///
    /// - `usize` - Zero-based scheme index.
    #[must_use]
    pub fn scheme_index(scheme: DesignScheme) -> usize {
        DesignScheme::all()
            .into_iter()
            .position(|candidate: DesignScheme| candidate == scheme)
            .unwrap_or(0)
    }

    /// Resolves a zero-based index back to its `DesignScheme`, falling back to `DesignScheme::default()`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based scheme index.
    ///
    /// # Returns
    ///
    /// - `DesignScheme` - Resolved design scheme.
    #[must_use]
    pub fn scheme_from_index(idx: usize) -> DesignScheme {
        DesignScheme::all()
            .get(idx)
            .copied()
            .unwrap_or_else(DesignScheme::default)
    }

    /// Resolves active `ThemeTokens` from the snapshot's scheme, mode preference, and host dark-mode state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    /// - `bool` - Whether the host OS currently prefers dark mode.
    ///
    /// # Returns
    ///
    /// - `ThemeTokens` - Resolved light or dark design tokens.
    #[must_use]
    pub fn resolve_tokens(&self, host_dark_mode: bool) -> ThemeTokens {
        let scheme: DesignScheme = Self::scheme_from_index(self.get_theme_scheme_idx());
        let mode: ThemeMode = match self.get_theme_mode_pref() {
            0 => ThemeMode::Light,
            1 => ThemeMode::Dark,
            _ => {
                if host_dark_mode {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
        };
        ThemeTokens::resolve(scheme, mode)
    }

    /// Returns `true` when either a host LLM stream or realtime voice call stream handle is active for reattachment.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one live stream handle is non-zero.
    #[must_use]
    pub fn has_live_streams(&self) -> bool {
        self.get_active_llm_stream_id() != 0 || self.get_active_voice_call_stream_id() != 0
    }

    /// Appends a length-prefixed UTF-8 string into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u8>` - Destination wire buffer.
    /// - `&str` - Source UTF-8 string slice.
    fn push_str(out: &mut Vec<u8>, text: &str) {
        let len_u32: u32 = u32::try_from(text.len()).unwrap_or(u32::MAX);
        out.extend_from_slice(&len_u32.to_le_bytes());
        out.extend_from_slice(text.as_bytes());
    }

    /// Reads an exact `len`-byte slice from `bytes` starting at `*pos` and advances `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&'a [u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    /// - `usize` - Number of bytes to consume.
    ///
    /// # Returns
    ///
    /// - `Result<&'a [u8], GuestAbiError>` - Consumed byte slice or `UnexpectedEof`.
    fn read_bytes<'a>(
        bytes: &'a [u8],
        pos: &mut usize,
        len: usize,
    ) -> Result<&'a [u8], GuestAbiError> {
        let end: usize = pos.checked_add(len).ok_or(GuestAbiError::UnexpectedEof)?;
        if end > bytes.len() {
            return Err(GuestAbiError::UnexpectedEof);
        }
        let slice: &'a [u8] = &bytes[*pos..end];
        *pos = end;
        Ok(slice)
    }

    /// Reads one `u8` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<u8, GuestAbiError>` - Decoded byte or `UnexpectedEof`.
    fn read_u8(bytes: &[u8], pos: &mut usize) -> Result<u8, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 1)?;
        Ok(slice[0])
    }

    /// Reads one little-endian `u32` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<u32, GuestAbiError>` - Decoded integer or `UnexpectedEof`.
    fn read_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 4)?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    /// Reads one little-endian `u64` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<u64, GuestAbiError>` - Decoded unsigned 64-bit integer or `UnexpectedEof`.
    fn read_u64(bytes: &[u8], pos: &mut usize) -> Result<u64, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 8)?;
        Ok(u64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]))
    }

    /// Reads one length-prefixed UTF-8 string bounded by `AGENT_HOT_SWAP_MAX_STR_BYTES`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<String, GuestAbiError>` - Decoded string or validation error.
    fn read_str(bytes: &[u8], pos: &mut usize) -> Result<String, GuestAbiError> {
        let len: usize = Self::read_u32(bytes, pos)? as usize;
        if len > AGENT_HOT_SWAP_MAX_STR_BYTES {
            return Err(GuestAbiError::LimitExceeded {
                kind: AGENT_GUEST_FIELD_SNAPSHOT_STR,
                actual: len,
                limit: AGENT_HOT_SWAP_MAX_STR_BYTES,
            });
        }
        let slice: &[u8] = Self::read_bytes(bytes, pos, len)?;
        let text: &str = from_utf8(slice).map_err(|_: Utf8Error| GuestAbiError::InvalidUtf8)?;
        Ok(text.to_string())
    }

    /// Serializes this snapshot into a deterministic, little-endian binary byte payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Encoded `AgentHotSwapStateV1` payload bytes.
    #[must_use]
    pub fn encode_bytes(&self) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::with_capacity(192);
        out.extend_from_slice(&AGENT_HOT_SWAP_MAGIC);
        out.extend_from_slice(&self.get_schema_version().to_le_bytes());
        Self::push_str(&mut out, self.get_active_thread_id());
        Self::push_str(&mut out, self.get_active_route());
        let stack_len: usize = self
            .get_route_stack()
            .len()
            .min(AGENT_HOT_SWAP_MAX_ROUTE_STACK);
        let stack_len_u32: u32 = u32::try_from(stack_len).unwrap_or(0);
        out.extend_from_slice(&stack_len_u32.to_le_bytes());
        for entry in self.get_route_stack().iter().take(stack_len) {
            Self::push_str(&mut out, entry);
        }
        Self::push_str(&mut out, self.get_active_model_profile_id());
        Self::push_str(&mut out, self.get_composer_draft());
        let scheme_u32: u32 = u32::try_from(self.get_theme_scheme_idx()).unwrap_or(0);
        out.extend_from_slice(&scheme_u32.to_le_bytes());
        out.push(self.get_theme_mode_pref());
        Self::push_str(&mut out, self.get_locale());
        out.extend_from_slice(&self.get_active_llm_stream_id().to_le_bytes());
        out.extend_from_slice(&self.get_active_voice_call_stream_id().to_le_bytes());
        out
    }

    /// Decodes a validated `AgentHotSwapStateV1` from binary wire bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded binary payload bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Decoded snapshot or validation error.
    pub fn decode_bytes(bytes: &[u8]) -> Result<Self, GuestAbiError> {
        let mut pos: usize = 0;
        let magic: &[u8] = Self::read_bytes(bytes, &mut pos, 4)?;
        if magic != AGENT_HOT_SWAP_MAGIC {
            return Err(GuestAbiError::InvalidMagic);
        }
        let schema_version: u32 = Self::read_u32(bytes, &mut pos)?;
        if schema_version != AGENT_HOT_SWAP_SCHEMA_V1 {
            return Err(GuestAbiError::UnsupportedVersion(
                u16::try_from(schema_version).unwrap_or(u16::MAX),
            ));
        }
        let active_thread_id: String = Self::read_str(bytes, &mut pos)?;
        let active_route: String = Self::read_str(bytes, &mut pos)?;
        let stack_len: usize = Self::read_u32(bytes, &mut pos)? as usize;
        if stack_len > AGENT_HOT_SWAP_MAX_ROUTE_STACK {
            return Err(GuestAbiError::LimitExceeded {
                kind: AGENT_GUEST_FIELD_ROUTE_STACK,
                actual: stack_len,
                limit: AGENT_HOT_SWAP_MAX_ROUTE_STACK,
            });
        }
        let mut route_stack: Vec<String> = Vec::with_capacity(stack_len);
        for _ in 0..stack_len {
            route_stack.push(Self::read_str(bytes, &mut pos)?);
        }
        let active_model_profile_id: String = Self::read_str(bytes, &mut pos)?;
        let composer_draft: String = Self::read_str(bytes, &mut pos)?;
        let theme_scheme_idx: usize = Self::read_u32(bytes, &mut pos)? as usize;
        let theme_mode_pref: u8 = Self::read_u8(bytes, &mut pos)?;
        let _: ThemeModePreference = Self::u8_to_mode_pref(theme_mode_pref)?;
        let locale: String = Self::read_str(bytes, &mut pos)?;
        let active_llm_stream_id: u64 = Self::read_u64(bytes, &mut pos)?;
        let active_voice_call_stream_id: u64 = Self::read_u64(bytes, &mut pos)?;
        if pos != bytes.len() {
            return Err(GuestAbiError::TrailingBytes(bytes.len() - pos));
        }
        Ok(Self {
            schema_version,
            active_thread_id,
            active_route,
            route_stack,
            active_model_profile_id,
            composer_draft,
            theme_scheme_idx,
            theme_mode_pref,
            locale,
            active_llm_stream_id,
            active_voice_call_stream_id,
        })
    }

    /// Wraps this snapshot inside a versioned `GuestSwapEnvelope` for ABI v2 hot-swap handoff.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    /// - `&str` - Active application version string.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Wire-ready swap envelope carrying encoded snapshot bytes and live stream handles.
    #[must_use]
    pub fn to_swap_envelope(&self, app_version: &str) -> GuestSwapEnvelope {
        let mut live_handles: Vec<GuestStreamHandle> = Vec::with_capacity(2);
        if self.get_active_llm_stream_id() != 0 {
            live_handles.push(GuestStreamHandle::new(
                self.get_active_llm_stream_id(),
                AGENT_GUEST_STREAM_KIND_HTTP.to_string(),
                String::new(),
            ));
        }
        if self.get_active_voice_call_stream_id() != 0 {
            live_handles.push(GuestStreamHandle::new(
                self.get_active_voice_call_stream_id(),
                AGENT_GUEST_STREAM_KIND_AUDIO.to_string(),
                String::new(),
            ));
        }
        GuestSwapEnvelope::new(
            self.get_schema_version(),
            app_version.to_string(),
            self.encode_bytes(),
            live_handles,
        )
    }

    /// Extracts and validates an `AgentHotSwapStateV1` from an incoming `GuestSwapEnvelope`.
    ///
    /// # Arguments
    ///
    /// - `&GuestSwapEnvelope` - Incoming swap envelope.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Validated snapshot or codec error.
    pub fn from_swap_envelope(envelope: &GuestSwapEnvelope) -> Result<Self, GuestAbiError> {
        let version: u32 = envelope.get_schema_version();
        if version != AGENT_HOT_SWAP_SCHEMA_V1 {
            return Err(GuestAbiError::UnsupportedVersion(
                u16::try_from(version).unwrap_or(u16::MAX),
            ));
        }
        Self::decode_bytes(envelope.get_state_bytes())
    }
}

/// Internal UI layout, navigation, and typography helpers for `AgentGuestApp`.
impl AgentGuestApp {
    /// Builds a `TextStyle` with the given font size, weight, and foreground color.
    ///
    /// # Arguments
    ///
    /// - `f32` - Font size in logical pixels.
    /// - `FontWeight` - Font weight.
    /// - `Color` - Text foreground color.
    ///
    /// # Returns
    ///
    /// - `TextStyle` - Configured text style.
    #[must_use]
    fn make_text_style(size: f32, weight: FontWeight, color: Color) -> TextStyle {
        let mut style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = style
            .set_font_size(size)
            .set_weight(weight)
            .set_color(color);
        style
    }

    /// Returns the display label for the currently active view identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active view identifier.
    ///
    /// # Returns
    ///
    /// - `&str` - Human-readable view title.
    #[must_use]
    fn route_display_label(route: &str) -> &str {
        for &(view_id, label) in AGENT_GUEST_NAV_VIEWS.iter() {
            if view_id == route {
                return label;
            }
        }
        route
    }

    /// Navigates to `next_route`, pushing the previous route onto the bounded history stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `&str` - Target view identifier.
    fn navigate_to(&mut self, next_route: &str) {
        if next_route.is_empty() || self.get_state().get_active_route().as_str() == next_route {
            return;
        }
        let previous: String = self.get_state().get_active_route().clone();
        if !previous.is_empty() {
            let stack: &mut Vec<String> = self.get_mut_state().get_mut_route_stack();
            if stack.len() >= AGENT_HOT_SWAP_MAX_ROUTE_STACK {
                let _: String = stack.remove(0);
            }
            stack.push(previous);
        }
        let _: &mut AgentHotSwapStateV1 = self
            .get_mut_state()
            .set_active_route(next_route.to_string());
        let _: &mut Self = self.set_dirty(true);
    }

    /// Pops the top route from `route_stack` on System Back when non-empty.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    fn navigate_back(&mut self) {
        if let Some(prev_route) = self.get_mut_state().get_mut_route_stack().pop() {
            let _: &mut AgentHotSwapStateV1 = self.get_mut_state().set_active_route(prev_route);
            let _: &mut Self = self.set_dirty(true);
        }
    }

    /// Hit-tests sidebar navigation items at `pt` on desktop viewports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest app reference.
    /// - `Point` - Logical pointer position.
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Matched view identifier when pointer falls inside a nav item.
    #[must_use]
    fn hit_test_nav_view(&self, pt: Point) -> Option<&'static str> {
        if self.get_viewport_width() < AGENT_GUEST_UI_DESKTOP_BREAKPOINT {
            return None;
        }
        if pt.get_x() > AGENT_GUEST_UI_SIDEBAR_WIDTH
            || pt.get_y() < AGENT_GUEST_UI_TOPBAR_HEIGHT + 12.0
        {
            return None;
        }
        let rel_y: f32 = pt.get_y() - (AGENT_GUEST_UI_TOPBAR_HEIGHT + 12.0);
        let idx: usize = (rel_y / 38.0) as usize;
        AGENT_GUEST_NAV_VIEWS
            .get(idx)
            .map(|&(view_id, _): &(&'static str, &'static str)| view_id)
    }
}

/// `GuestApp` ABI v2 lifecycle, event dispatch, stream reattachment, display-list rendering, and state handoff implementation for `AgentGuestApp`.
impl GuestApp for AgentGuestApp {
    /// Initializes `AgentGuestApp` from the host environment descriptor.
    ///
    /// # Arguments
    ///
    /// - `GuestHostInit` - Initial viewport, DPR, dark-mode, locale, and version metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render `euv-agent` guest application instance.
    fn init(init: GuestHostInit) -> Self {
        let mut state: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
        if !init.get_locale().is_empty() {
            let _: &mut AgentHotSwapStateV1 = state.set_locale(init.get_locale().clone());
        }
        let version: String = if init.get_app_version().is_empty() {
            env!("CARGO_PKG_VERSION").to_string()
        } else {
            init.get_app_version().clone()
        };
        let width: f32 = init.get_viewport_width().max(320.0);
        let height: f32 = init.get_viewport_height().max(240.0);
        let scale: f32 = if init.get_scale_factor().is_finite() && init.get_scale_factor() > 0.0 {
            init.get_scale_factor()
        } else {
            1.0
        };
        let dark: bool = init.get_dark_mode();
        let now_ms: f64 = init.get_unix_time_ms() as f64;
        Self {
            state,
            host_init: init,
            app_version: version,
            viewport_width: width,
            viewport_height: height,
            scale_factor: scale,
            host_dark_mode: dark,
            dirty: true,
            elapsed_secs: 0.0,
            now_ms,
            event_count: 0,
            frame_count: 0,
            reattached_llm_chunks: 0,
            reattached_voice_events: 0,
        }
    }

    /// Processes a host window, system, stream, or custom event and marks the frame dirty when observable state changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestHostEvent` - Incoming host event envelope.
    fn handle_event(&mut self, event: GuestHostEvent) {
        let next_events: u64 = self.get_event_count().saturating_add(1);
        let _: &mut Self = self.set_event_count(next_events);
        match event {
            GuestHostEvent::Window(win_ev) => match win_ev {
                WindowEvent::Resized(_, width, height, scale) => {
                    let next_w: f32 = (width as f32).max(1.0);
                    let next_h: f32 = (height as f32).max(1.0);
                    let next_scale: f32 = if scale.is_finite() && scale > 0.0 {
                        scale
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale)
                        .set_dirty(true);
                }
                WindowEvent::PointerDown(_, pointer) => {
                    let ev_ptr: PointerEvent = pointer;
                    if let Some(target_view) = self.hit_test_nav_view(ev_ptr.get_position()) {
                        self.navigate_to(target_view);
                    }
                }
                WindowEvent::RedrawRequested(_) => {
                    let _: &mut Self = self.set_dirty(true);
                }
                _ => {}
            },
            GuestHostEvent::System(sys_ev) => match sys_ev {
                SystemEvent::ThemeChanged(mode) => {
                    let is_dark: bool = matches!(mode, ThemeMode::Dark);
                    let _: &mut Self = self.set_host_dark_mode(is_dark).set_dirty(true);
                }
                SystemEvent::LocaleChanged(locale) => {
                    if !locale.is_empty() {
                        let _: &mut AgentHotSwapStateV1 = self.get_mut_state().set_locale(locale);
                        let _: &mut Self = self.set_dirty(true);
                    }
                }
                SystemEvent::BackPressed => {
                    self.navigate_back();
                }
                SystemEvent::Resize {
                    width,
                    height,
                    scale_factor,
                } => {
                    let next_w: f32 = width.max(1.0);
                    let next_h: f32 = height.max(1.0);
                    let next_scale: f32 = if scale_factor.is_finite() && scale_factor > 0.0 {
                        scale_factor
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale)
                        .set_dirty(true);
                }
                _ => {}
            },
            GuestHostEvent::HttpChunk {
                request_id, done, ..
            } => {
                let active_llm: u64 = self.get_state().get_active_llm_stream_id();
                if active_llm != 0 && request_id == active_llm {
                    let next_chunks: u64 = self.get_reattached_llm_chunks().saturating_add(1);
                    let _: &mut Self = self.set_reattached_llm_chunks(next_chunks);
                    if done {
                        let _: &mut AgentHotSwapStateV1 =
                            self.get_mut_state().set_active_llm_stream_id(0);
                    }
                    let _: &mut Self = self.set_dirty(true);
                }
            }
            GuestHostEvent::HttpError { request_id, .. } => {
                let active_llm: u64 = self.get_state().get_active_llm_stream_id();
                if active_llm != 0 && request_id == active_llm {
                    let _: &mut AgentHotSwapStateV1 =
                        self.get_mut_state().set_active_llm_stream_id(0);
                    let _: &mut Self = self.set_dirty(true);
                }
            }
            GuestHostEvent::AudioEvent { handle, .. } => {
                let active_voice: u64 = self.get_state().get_active_voice_call_stream_id();
                if active_voice != 0 && handle == active_voice {
                    let next_voice: u64 = self.get_reattached_voice_events().saturating_add(1);
                    let _: &mut Self = self.set_reattached_voice_events(next_voice).set_dirty(true);
                }
            }
            GuestHostEvent::Custom { channel, payload } => {
                if channel == AGENT_GUEST_CHANNEL_NAVIGATE {
                    if let Ok(path) = from_utf8(&payload) {
                        self.navigate_to(path);
                    }
                } else if channel == AGENT_GUEST_CHANNEL_SELECT_THREAD {
                    if let Ok(thread_id) = from_utf8(&payload) {
                        let _: &mut AgentHotSwapStateV1 = self
                            .get_mut_state()
                            .set_active_thread_id(thread_id.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                } else if channel == AGENT_GUEST_CHANNEL_SET_DRAFT {
                    if let Ok(draft) = from_utf8(&payload) {
                        let _: &mut AgentHotSwapStateV1 =
                            self.get_mut_state().set_composer_draft(draft.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                } else if channel == AGENT_GUEST_CHANNEL_SET_MODEL {
                    if let Ok(model_id) = from_utf8(&payload) {
                        let _: &mut AgentHotSwapStateV1 = self
                            .get_mut_state()
                            .set_active_model_profile_id(model_id.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                } else if channel == AGENT_GUEST_CHANNEL_LOCALE {
                    if let Ok(tag) = from_utf8(&payload)
                        && !tag.is_empty()
                    {
                        let _: &mut AgentHotSwapStateV1 =
                            self.get_mut_state().set_locale(tag.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                } else if channel == AGENT_GUEST_CHANNEL_TOGGLE_THEME {
                    let next_pref: u8 = if self.get_state().get_theme_mode_pref() == 1 {
                        0
                    } else {
                        1
                    };
                    let _: &mut AgentHotSwapStateV1 =
                        self.get_mut_state().set_theme_mode_pref(next_pref);
                    let _: &mut Self = self.set_dirty(true);
                } else if channel == AGENT_GUEST_CHANNEL_BIND_STREAMS && payload.len() == 16 {
                    let llm_id: u64 = u64::from_le_bytes([
                        payload[0], payload[1], payload[2], payload[3], payload[4], payload[5],
                        payload[6], payload[7],
                    ]);
                    let voice_id: u64 = u64::from_le_bytes([
                        payload[8],
                        payload[9],
                        payload[10],
                        payload[11],
                        payload[12],
                        payload[13],
                        payload[14],
                        payload[15],
                    ]);
                    let _: &mut AgentHotSwapStateV1 = self
                        .get_mut_state()
                        .set_active_llm_stream_id(llm_id)
                        .set_active_voice_call_stream_id(voice_id);
                    let _: &mut Self = self.set_dirty(true);
                }
            }
            _ => {}
        }
    }

    /// Advances simulation clocks and reports whether a fresh frame render is needed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `f32` - Elapsed frame delta in seconds.
    /// - `f64` - Current host wall-clock timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `GuestTickOutcome` - Wakeup deadline and render/animation flags.
    fn tick(&mut self, dt_secs: f32, now_ms: f64) -> GuestTickOutcome {
        if dt_secs.is_finite() && dt_secs > 0.0 {
            let next_elapsed: f32 = self.get_elapsed_secs() + dt_secs;
            let _: &mut Self = self.set_elapsed_secs(next_elapsed);
        }
        if now_ms.is_finite() {
            let _: &mut Self = self.set_now_ms(now_ms);
        }
        if self.get_dirty() {
            GuestTickOutcome::new(0, GUEST_TICK_FLAG_NEEDS_RENDER)
        } else {
            GuestTickOutcome::new(u32::MAX, 0)
        }
    }

    /// Emits the complete zero-blur themed `euv-agent` shell `DisplayList` into `out` when dirty or resized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `f32` - Logical viewport width in pixels.
    /// - `f32` - Logical viewport height in pixels.
    /// - `f32` - Display DPI scale factor.
    /// - `&mut DisplayList` - Destination display list populated when changed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a fresh `DisplayList` was emitted, `false` when clean and unchanged.
    fn render(
        &mut self,
        width: f32,
        height: f32,
        scale_factor: f32,
        out: &mut DisplayList,
    ) -> bool {
        let safe_w: f32 = if width.is_finite() && width > 0.0 {
            width
        } else {
            self.get_viewport_width().max(320.0)
        };
        let safe_h: f32 = if height.is_finite() && height > 0.0 {
            height
        } else {
            self.get_viewport_height().max(240.0)
        };
        let safe_scale: f32 = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            self.get_scale_factor().max(1.0)
        };
        let resized: bool = (self.get_viewport_width() - safe_w).abs() > 0.5
            || (self.get_viewport_height() - safe_h).abs() > 0.5
            || (self.get_scale_factor() - safe_scale).abs() > 0.01;
        if !self.get_dirty() && !resized {
            return false;
        }
        let _: &mut Self = self
            .set_viewport_width(safe_w)
            .set_viewport_height(safe_h)
            .set_scale_factor(safe_scale)
            .set_dirty(false);
        let next_frames: u64 = self.get_frame_count().saturating_add(1);
        let _: &mut Self = self.set_frame_count(next_frames);
        let tokens: ThemeTokens = self.get_state().resolve_tokens(self.get_host_dark_mode());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let border_w: f32 = geometry.get_border_width().max(1.0);
        out.reset(Size::new(safe_w, safe_h), safe_scale);
        out.push(DrawCommand::Clear(palette.get_background()));
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(0.0, 0.0, safe_w, AGENT_GUEST_UI_TOPBAR_HEIGHT),
            color: palette.get_card(),
            radius: CornerRadius::default(),
            border: Border::new(border_w, palette.get_border()),
        });
        let ver_trimmed: &str = self.get_app_version().trim_start_matches('v');
        let brand_title: String = format!("{AGENT_GUEST_UI_BRAND} · v{ver_trimmed}");
        out.push(DrawCommand::TextRun {
            rect: Rect::new(16.0, 14.0, (safe_w * 0.5).max(160.0), 24.0),
            text: brand_title,
            style: Self::make_text_style(16.0, FontWeight::SemiBold, palette.get_foreground()),
        });
        let badge_w: f32 = 196.0_f32.min((safe_w - 32.0).max(80.0));
        let badge_x: f32 = (safe_w - badge_w - 16.0).max(16.0);
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(badge_x, 12.0, badge_w, 28.0),
            color: palette.get_primary(),
            radius: CornerRadius::all(14.0),
            border: Border::default(),
        });
        out.push(DrawCommand::TextRun {
            rect: Rect::new(badge_x + 10.0, 18.0, (badge_w - 20.0).max(40.0), 16.0),
            text: AGENT_GUEST_UI_BADGE_ACTIVE.to_string(),
            style: Self::make_text_style(
                11.5,
                FontWeight::SemiBold,
                palette.get_primary_foreground(),
            ),
        });
        let active_route: String = self.get_state().get_active_route().clone();
        let desktop: bool = safe_w >= AGENT_GUEST_UI_DESKTOP_BREAKPOINT;
        let content_x: f32 = if desktop {
            out.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    0.0,
                    AGENT_GUEST_UI_TOPBAR_HEIGHT,
                    AGENT_GUEST_UI_SIDEBAR_WIDTH,
                    (safe_h - AGENT_GUEST_UI_TOPBAR_HEIGHT).max(0.0),
                ),
                color: palette.get_card(),
                radius: CornerRadius::default(),
                border: Border::new(border_w, palette.get_border()),
            });
            for (idx, &(view_id, label)) in AGENT_GUEST_NAV_VIEWS.iter().enumerate() {
                let item_y: f32 = AGENT_GUEST_UI_TOPBAR_HEIGHT + 12.0 + (idx as f32) * 38.0;
                let selected: bool = view_id == active_route.as_str();
                let item_bg: Color = if selected {
                    palette.get_primary()
                } else {
                    palette.get_background()
                };
                let item_fg: Color = if selected {
                    palette.get_primary_foreground()
                } else {
                    palette.get_foreground()
                };
                out.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(12.0, item_y, AGENT_GUEST_UI_SIDEBAR_WIDTH - 24.0, 32.0),
                    color: item_bg,
                    radius: CornerRadius::all(geometry.get_radius_md()),
                    border: Border::new(border_w, palette.get_border()),
                });
                out.push(DrawCommand::TextRun {
                    rect: Rect::new(
                        22.0,
                        item_y + 7.0,
                        AGENT_GUEST_UI_SIDEBAR_WIDTH - 44.0,
                        18.0,
                    ),
                    text: label.to_string(),
                    style: Self::make_text_style(13.0, FontWeight::Medium, item_fg),
                });
            }
            AGENT_GUEST_UI_SIDEBAR_WIDTH + 20.0
        } else {
            16.0
        };
        let card_w: f32 = (safe_w - content_x - 20.0).max(200.0);
        let card_h: f32 = (safe_h - AGENT_GUEST_UI_TOPBAR_HEIGHT - 40.0).clamp(180.0, 340.0);
        let card_y: f32 = AGENT_GUEST_UI_TOPBAR_HEIGHT + 20.0;
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(content_x, card_y, card_w, card_h),
            color: palette.get_card(),
            radius: CornerRadius::all(geometry.get_radius_lg()),
            border: Border::new(border_w, palette.get_border()),
        });
        let heading: String = format!(
            "{} ({})",
            Self::route_display_label(&active_route),
            active_route
        );
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 20.0, card_w - 40.0, 26.0),
            text: heading,
            style: Self::make_text_style(20.0, FontWeight::Bold, palette.get_foreground()),
        });
        let session_line: String = format!(
            "Thread: {} · Model: {} · Locale: {} · Stack: {}",
            self.get_state().get_active_thread_id(),
            self.get_state().get_active_model_profile_id(),
            self.get_state().get_locale(),
            self.get_state().get_route_stack().len(),
        );
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 58.0, card_w - 40.0, 22.0),
            text: session_line,
            style: Self::make_text_style(13.5, FontWeight::Normal, palette.get_muted_foreground()),
        });
        let stream_line: String = format!(
            "LLM Stream: {} ({} chunks) · Voice Stream: {} ({} events)",
            self.get_state().get_active_llm_stream_id(),
            self.get_reattached_llm_chunks(),
            self.get_state().get_active_voice_call_stream_id(),
            self.get_reattached_voice_events(),
        );
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 90.0, card_w - 40.0, 22.0),
            text: stream_line,
            style: Self::make_text_style(13.0, FontWeight::Medium, palette.get_foreground()),
        });
        let draft_line: String = format!("Draft: {}", self.get_state().get_composer_draft());
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 122.0, card_w - 40.0, 22.0),
            text: draft_line,
            style: Self::make_text_style(13.0, FontWeight::Normal, palette.get_foreground()),
        });
        true
    }

    /// Captures the live `AgentHotSwapStateV1` inside a versioned `GuestSwapEnvelope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Serialized state handoff envelope.
    fn snapshot_state(&self) -> GuestSwapEnvelope {
        self.get_state().to_swap_envelope(self.get_app_version())
    }

    /// Restores a previously captured `GuestSwapEnvelope` into this guest application instance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestSwapEnvelope` - Incoming serialized state handoff envelope.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` when restored cleanly, or validation error.
    fn restore_state(&mut self, envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        let restored: AgentHotSwapStateV1 = AgentHotSwapStateV1::from_swap_envelope(&envelope)?;
        let _: &mut Self = self.set_state(restored).set_dirty(true);
        Ok(())
    }
}
