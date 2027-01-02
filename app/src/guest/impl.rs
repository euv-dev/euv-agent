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
            chat_scroll_offset: 0.0,
            active_overlay: String::new(),
            focused_target: String::new(),
            route_stack_panes: Vec::new(),
            active_mobile_pane: Self::mobile_pane_to_u8(MobileWorkspacePane::Chat),
            workspace_root: String::new(),
            active_thread_messages: Vec::new(),
            pending_attachment_paths: Vec::new(),
        }
    }
}

/// Deterministic binary wire codec, stream-reattachment, and theme-mapping helpers for `AgentHotSwapStateV1`.
impl AgentHotSwapStateV1 {
    /// Encodes a `MobileWorkspacePane` into its compact wire discriminant (`0 = History`, `1 = Chat`, `2 = Tools`).
    ///
    /// # Arguments
    ///
    /// - `MobileWorkspacePane` - Mobile pane variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Wire discriminant byte.
    #[must_use]
    pub fn mobile_pane_to_u8(pane: MobileWorkspacePane) -> u8 {
        match pane {
            MobileWorkspacePane::History => 0,
            MobileWorkspacePane::Chat => 1,
            MobileWorkspacePane::Tools => 2,
        }
    }

    /// Decodes a compact wire discriminant into a `MobileWorkspacePane`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Wire discriminant byte (`0..=2`).
    ///
    /// # Returns
    ///
    /// - `Result<MobileWorkspacePane, GuestAbiError>` - Decoded mobile pane or `InvalidTag`.
    pub fn u8_to_mobile_pane(raw: u8) -> Result<MobileWorkspacePane, GuestAbiError> {
        match raw {
            0 => Ok(MobileWorkspacePane::History),
            1 => Ok(MobileWorkspacePane::Chat),
            2 => Ok(MobileWorkspacePane::Tools),
            other => Err(GuestAbiError::InvalidTag {
                kind: AGENT_GUEST_FIELD_MOBILE_PANE,
                tag: u32::from(other),
            }),
        }
    }

    /// Encodes a `ChatRole` into a compact wire discriminant (`0 = User`, `1 = Assistant`, `2 = System`).
    ///
    /// # Arguments
    ///
    /// - `ChatRole` - Chat message participant role.
    ///
    /// # Returns
    ///
    /// - `u8` - Wire discriminant byte.
    #[must_use]
    pub fn chat_role_to_u8(role: ChatRole) -> u8 {
        match role {
            ChatRole::User => 0,
            ChatRole::Assistant => 1,
            ChatRole::System => 2,
        }
    }

    /// Decodes a compact wire discriminant into a `ChatRole`, defaulting unknown tags safely to `ChatRole::Assistant`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Wire discriminant byte.
    ///
    /// # Returns
    ///
    /// - `ChatRole` - Decoded chat role.
    #[must_use]
    pub fn u8_to_chat_role(raw: u8) -> ChatRole {
        match raw {
            0 => ChatRole::User,
            2 => ChatRole::System,
            _ => ChatRole::Assistant,
        }
    }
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

    /// Reads one little-endian `f32` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<f32, GuestAbiError>` - Decoded 32-bit floating-point number or `UnexpectedEof`.
    fn read_f32(bytes: &[u8], pos: &mut usize) -> Result<f32, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 4)?;
        Ok(f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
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
        let safe_scroll: f32 = if self.get_chat_scroll_offset().is_finite() {
            self.get_chat_scroll_offset().max(0.0)
        } else {
            0.0
        };
        out.extend_from_slice(&safe_scroll.to_le_bytes());
        Self::push_str(&mut out, self.get_active_overlay());
        Self::push_str(&mut out, self.get_focused_target());
        let has_extended: bool = !self.get_route_stack_panes().is_empty()
            || self.get_active_mobile_pane() != Self::mobile_pane_to_u8(MobileWorkspacePane::Chat)
            || !self.get_workspace_root().is_empty()
            || !self.get_active_thread_messages().is_empty()
            || !self.get_pending_attachment_paths().is_empty();
        if has_extended {
            out.extend_from_slice(&AGENT_HOT_SWAP_EXT_MAGIC);
            let panes_len: usize = self
                .get_route_stack_panes()
                .len()
                .min(AGENT_HOT_SWAP_MAX_ROUTE_STACK);
            out.extend_from_slice(&(u32::try_from(panes_len).unwrap_or(0)).to_le_bytes());
            for &pane in self.get_route_stack_panes().iter().take(panes_len) {
                out.push(pane);
            }
            out.push(self.get_active_mobile_pane());
            Self::push_str(&mut out, self.get_workspace_root());
            let msg_len: usize = self
                .get_active_thread_messages()
                .len()
                .min(AGENT_HOT_SWAP_MAX_MESSAGES);
            out.extend_from_slice(&(u32::try_from(msg_len).unwrap_or(0)).to_le_bytes());
            for msg in self.get_active_thread_messages().iter().take(msg_len) {
                out.push(msg.get_role_tag());
                Self::push_str(&mut out, msg.get_author());
                let content_str: &str = msg.get_content().as_str();
                let mut end_idx: usize = content_str.len().min(AGENT_HOT_SWAP_MAX_MSG_BYTES);
                while end_idx > 0 && !content_str.is_char_boundary(end_idx) {
                    end_idx -= 1;
                }
                Self::push_str(&mut out, &content_str[..end_idx]);
            }
            let att_len: usize = self
                .get_pending_attachment_paths()
                .len()
                .min(AGENT_HOT_SWAP_MAX_ATTACHMENTS);
            out.extend_from_slice(&(u32::try_from(att_len).unwrap_or(0)).to_le_bytes());
            for att_path in self.get_pending_attachment_paths().iter().take(att_len) {
                Self::push_str(&mut out, att_path);
            }
        }
        out
    }

    /// Decodes a validated `AgentHotSwapStateV1` from binary wire bytes, remaining backward-compatible with legacy v1 payloads lacking trailing continuity fields.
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
        let (chat_scroll_offset, active_overlay, focused_target): (f32, String, String) =
            if pos == bytes.len() {
                (0.0, String::new(), String::new())
            } else {
                let raw_scroll: f32 = Self::read_f32(bytes, &mut pos)?;
                let safe_scroll: f32 = if raw_scroll.is_finite() {
                    raw_scroll.max(0.0)
                } else {
                    0.0
                };
                let overlay: String = Self::read_str(bytes, &mut pos)?;
                let focus: String = Self::read_str(bytes, &mut pos)?;
                (safe_scroll, overlay, focus)
            };
        let (
            route_stack_panes,
            active_mobile_pane,
            workspace_root,
            active_thread_messages,
            pending_attachment_paths,
        ): (Vec<u8>, u8, String, Vec<AgentHotSwapMessageV1>, Vec<String>) =
            if bytes[pos..].starts_with(&AGENT_HOT_SWAP_EXT_MAGIC) {
                pos += AGENT_HOT_SWAP_EXT_MAGIC.len();
                let panes_len: usize = Self::read_u32(bytes, &mut pos)? as usize;
                if panes_len > AGENT_HOT_SWAP_MAX_ROUTE_STACK {
                    return Err(GuestAbiError::LimitExceeded {
                        kind: AGENT_GUEST_FIELD_ROUTE_PANES,
                        actual: panes_len,
                        limit: AGENT_HOT_SWAP_MAX_ROUTE_STACK,
                    });
                }
                let mut panes: Vec<u8> = Vec::with_capacity(panes_len);
                for _ in 0..panes_len {
                    let raw_pane: u8 = Self::read_u8(bytes, &mut pos)?;
                    let _: MobileWorkspacePane = Self::u8_to_mobile_pane(raw_pane)?;
                    panes.push(raw_pane);
                }
                let active_pane: u8 = Self::read_u8(bytes, &mut pos)?;
                let _: MobileWorkspacePane = Self::u8_to_mobile_pane(active_pane)?;
                let ws_root: String = Self::read_str(bytes, &mut pos)?;
                let msg_len: usize = Self::read_u32(bytes, &mut pos)? as usize;
                if msg_len > AGENT_HOT_SWAP_MAX_MESSAGES {
                    return Err(GuestAbiError::LimitExceeded {
                        kind: AGENT_GUEST_FIELD_MESSAGES,
                        actual: msg_len,
                        limit: AGENT_HOT_SWAP_MAX_MESSAGES,
                    });
                }
                let mut msgs: Vec<AgentHotSwapMessageV1> = Vec::with_capacity(msg_len);
                for _ in 0..msg_len {
                    let role_tag: u8 = Self::read_u8(bytes, &mut pos)?;
                    let author: String = Self::read_str(bytes, &mut pos)?;
                    let content: String = Self::read_str(bytes, &mut pos)?;
                    msgs.push(AgentHotSwapMessageV1::new(role_tag, author, content));
                }
                let att_len: usize = Self::read_u32(bytes, &mut pos)? as usize;
                if att_len > AGENT_HOT_SWAP_MAX_ATTACHMENTS {
                    return Err(GuestAbiError::LimitExceeded {
                        kind: AGENT_GUEST_FIELD_ATTACHMENTS,
                        actual: att_len,
                        limit: AGENT_HOT_SWAP_MAX_ATTACHMENTS,
                    });
                }
                let mut atts: Vec<String> = Vec::with_capacity(att_len);
                for _ in 0..att_len {
                    atts.push(Self::read_str(bytes, &mut pos)?);
                }
                (panes, active_pane, ws_root, msgs, atts)
            } else {
                (
                    Vec::new(),
                    Self::mobile_pane_to_u8(MobileWorkspacePane::Chat),
                    String::new(),
                    Vec::new(),
                    Vec::new(),
                )
            };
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
            chat_scroll_offset,
            active_overlay,
            focused_target,
            route_stack_panes,
            active_mobile_pane,
            workspace_root,
            active_thread_messages,
            pending_attachment_paths,
        })
    }

    /// Serializes this hot-swap snapshot into a forward-compatible JSON [`Value`].
    ///
    /// # Returns
    ///
    /// - `Value` - JSON object encoding all fields including scroll, overlay, and focus continuity.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let safe_scroll: f32 = if self.get_chat_scroll_offset().is_finite() {
            self.get_chat_scroll_offset().max(0.0)
        } else {
            0.0
        };
        let mut obj: Map<String, Value> = Map::new();
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_SCHEMA_VERSION.to_string(),
            json!(self.get_schema_version()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_THREAD_ID.to_string(),
            json!(self.get_active_thread_id()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_ROUTE.to_string(),
            json!(self.get_active_route()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ROUTE_STACK.to_string(),
            json!(self.get_route_stack()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_MODEL_PROFILE_ID.to_string(),
            json!(self.get_active_model_profile_id()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_COMPOSER_DRAFT.to_string(),
            json!(self.get_composer_draft()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_THEME_SCHEME_IDX.to_string(),
            json!(self.get_theme_scheme_idx()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_THEME_MODE_PREF.to_string(),
            json!(self.get_theme_mode_pref()),
        );
        let _: Option<Value> =
            obj.insert(AGENT_HS_JSON_LOCALE.to_string(), json!(self.get_locale()));
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_LLM_STREAM_ID.to_string(),
            json!(self.get_active_llm_stream_id()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_VOICE_CALL_STREAM_ID.to_string(),
            json!(self.get_active_voice_call_stream_id()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_CHAT_SCROLL_OFFSET.to_string(),
            json!(safe_scroll),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_OVERLAY.to_string(),
            json!(self.get_active_overlay()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_FOCUSED_TARGET.to_string(),
            json!(self.get_focused_target()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ROUTE_STACK_PANES.to_string(),
            json!(self.get_route_stack_panes()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_MOBILE_PANE.to_string(),
            json!(self.get_active_mobile_pane()),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_WORKSPACE_ROOT.to_string(),
            json!(self.get_workspace_root()),
        );
        let msg_values: Vec<Value> = self
            .get_active_thread_messages()
            .iter()
            .take(AGENT_HOT_SWAP_MAX_MESSAGES)
            .map(|msg: &AgentHotSwapMessageV1| {
                let mut m_obj: Map<String, Value> = Map::new();
                let _: Option<Value> = m_obj.insert(
                    AGENT_HS_JSON_MSG_ROLE.to_string(),
                    json!(msg.get_role_tag()),
                );
                let _: Option<Value> = m_obj.insert(
                    AGENT_HS_JSON_MSG_AUTHOR.to_string(),
                    json!(msg.get_author()),
                );
                let _: Option<Value> = m_obj.insert(
                    AGENT_HS_JSON_MSG_CONTENT.to_string(),
                    json!(msg.get_content()),
                );
                Value::Object(m_obj)
            })
            .collect();
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_ACTIVE_THREAD_MESSAGES.to_string(),
            Value::Array(msg_values),
        );
        let _: Option<Value> = obj.insert(
            AGENT_HS_JSON_PENDING_ATTACHMENT_PATHS.to_string(),
            json!(self.get_pending_attachment_paths()),
        );
        Value::Object(obj)
    }

    /// Deserializes an [`AgentHotSwapStateV1`] from a JSON [`Value`], applying safe defaults for missing optional fields such as `chat_scroll_offset`, `active_overlay`, and `focused_target`.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Source JSON object value.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded snapshot with backward-compatible defaults.
    #[must_use]
    pub fn from_json_value(raw: &Value) -> Self {
        let defaults: Self = Self::default();
        let Some(obj) = raw.as_object() else {
            return defaults;
        };
        let schema_version: u32 = obj
            .get(AGENT_HS_JSON_SCHEMA_VERSION)
            .and_then(Value::as_u64)
            .and_then(|v: u64| u32::try_from(v).ok())
            .unwrap_or(AGENT_HOT_SWAP_SCHEMA_V1);
        let active_thread_id: String = obj
            .get(AGENT_HS_JSON_ACTIVE_THREAD_ID)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| defaults.get_active_thread_id().clone());
        let active_route: String = obj
            .get(AGENT_HS_JSON_ACTIVE_ROUTE)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| defaults.get_active_route().clone());
        let route_stack: Vec<String> = obj
            .get(AGENT_HS_JSON_ROUTE_STACK)
            .and_then(Value::as_array)
            .map(|items: &Vec<Value>| {
                items
                    .iter()
                    .take(AGENT_HOT_SWAP_MAX_ROUTE_STACK)
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();
        let active_model_profile_id: String = obj
            .get(AGENT_HS_JSON_ACTIVE_MODEL_PROFILE_ID)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_default();
        let composer_draft: String = obj
            .get(AGENT_HS_JSON_COMPOSER_DRAFT)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_default();
        let theme_scheme_idx: usize = obj
            .get(AGENT_HS_JSON_THEME_SCHEME_IDX)
            .and_then(Value::as_u64)
            .map(|v: u64| v as usize)
            .unwrap_or_else(|| defaults.get_theme_scheme_idx());
        let theme_mode_pref: u8 = obj
            .get(AGENT_HS_JSON_THEME_MODE_PREF)
            .and_then(Value::as_u64)
            .and_then(|v: u64| u8::try_from(v).ok())
            .filter(|v: &u8| *v <= 2)
            .unwrap_or_else(|| defaults.get_theme_mode_pref());
        let locale: String = obj
            .get(AGENT_HS_JSON_LOCALE)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| defaults.get_locale().clone());
        let active_llm_stream_id: u64 = obj
            .get(AGENT_HS_JSON_ACTIVE_LLM_STREAM_ID)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let active_voice_call_stream_id: u64 = obj
            .get(AGENT_HS_JSON_ACTIVE_VOICE_CALL_STREAM_ID)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let raw_scroll: f32 = obj
            .get(AGENT_HS_JSON_CHAT_SCROLL_OFFSET)
            .and_then(Value::as_f64)
            .map(|v: f64| v as f32)
            .unwrap_or(0.0);
        let chat_scroll_offset: f32 = if raw_scroll.is_finite() {
            raw_scroll.max(0.0)
        } else {
            0.0
        };
        let active_overlay: String = obj
            .get(AGENT_HS_JSON_ACTIVE_OVERLAY)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_default();
        let focused_target: String = obj
            .get(AGENT_HS_JSON_FOCUSED_TARGET)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_default();
        let route_stack_panes: Vec<u8> = obj
            .get(AGENT_HS_JSON_ROUTE_STACK_PANES)
            .and_then(Value::as_array)
            .map(|items: &Vec<Value>| {
                items
                    .iter()
                    .take(AGENT_HOT_SWAP_MAX_ROUTE_STACK)
                    .filter_map(Value::as_u64)
                    .filter_map(|v: u64| u8::try_from(v).ok())
                    .filter(|v: &u8| *v <= 2)
                    .collect::<Vec<u8>>()
            })
            .unwrap_or_default();
        let active_mobile_pane: u8 = obj
            .get(AGENT_HS_JSON_ACTIVE_MOBILE_PANE)
            .and_then(Value::as_u64)
            .and_then(|v: u64| u8::try_from(v).ok())
            .filter(|v: &u8| *v <= 2)
            .unwrap_or_else(|| defaults.get_active_mobile_pane());
        let workspace_root: String = obj
            .get(AGENT_HS_JSON_WORKSPACE_ROOT)
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_default();
        let active_thread_messages: Vec<AgentHotSwapMessageV1> = obj
            .get(AGENT_HS_JSON_ACTIVE_THREAD_MESSAGES)
            .and_then(Value::as_array)
            .map(|items: &Vec<Value>| {
                items
                    .iter()
                    .take(AGENT_HOT_SWAP_MAX_MESSAGES)
                    .filter_map(|item: &Value| {
                        let m_obj: &Map<String, Value> = item.as_object()?;
                        let role_tag: u8 = m_obj
                            .get(AGENT_HS_JSON_MSG_ROLE)
                            .and_then(Value::as_u64)
                            .and_then(|v: u64| u8::try_from(v).ok())
                            .unwrap_or(1);
                        let author: String = m_obj
                            .get(AGENT_HS_JSON_MSG_AUTHOR)
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .unwrap_or_default();
                        let content: String = m_obj
                            .get(AGENT_HS_JSON_MSG_CONTENT)
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .unwrap_or_default();
                        Some(AgentHotSwapMessageV1::new(role_tag, author, content))
                    })
                    .collect::<Vec<AgentHotSwapMessageV1>>()
            })
            .unwrap_or_default();
        let pending_attachment_paths: Vec<String> = obj
            .get(AGENT_HS_JSON_PENDING_ATTACHMENT_PATHS)
            .and_then(Value::as_array)
            .map(|items: &Vec<Value>| {
                items
                    .iter()
                    .take(AGENT_HOT_SWAP_MAX_ATTACHMENTS)
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();
        Self {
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
            chat_scroll_offset,
            active_overlay,
            focused_target,
            route_stack_panes,
            active_mobile_pane,
            workspace_root,
            active_thread_messages,
            pending_attachment_paths,
        }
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

/// Live reactive state synchronization and navigation helpers for `AgentGuestApp`.
impl AgentGuestApp {
    /// Synchronizes `self.state` from the live mounted [`AgentClientState`] while preserving unrecognized host locale tags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    fn sync_state_from_agent(&mut self) {
        let fallback_locale: String = self.get_state().get_locale().clone();
        let captured_opt: Option<AgentHotSwapStateV1> = {
            let Self { agent_state, .. } = self;
            agent_state.as_ref().map(|st: &AgentClientState| {
                let mut snap: AgentHotSwapStateV1 = st.capture_hot_swap_state();
                if AppLocale::from_tag_loose(&fallback_locale).is_none()
                    && !fallback_locale.is_empty()
                {
                    let _: &mut AgentHotSwapStateV1 = snap.set_locale(fallback_locale);
                }
                snap
            })
        };
        if let Some(captured) = captured_opt {
            let _: &mut Self = self.set_state(captured);
        }
    }

    /// Synchronizes `release_update_snapshot` on the mounted [`AgentClientState`] with the active guest `app_version`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    fn sync_effective_version_to_agent(&self) {
        let ver: &str = self.get_app_version().trim().trim_start_matches('v');
        let resolved: &str = if ver.is_empty() {
            AGENT_CARGO_PKG_VERSION.trim_start_matches('v')
        } else {
            ver
        };
        let Self { agent_state, .. } = self;
        if let Some(st) = agent_state.as_ref() {
            let mut rel: ReleaseUpdateSnapshot = st.get_release_update_snapshot().get_untracked();
            let _: &mut ReleaseUpdateSnapshot = rel
                .set_current_version(resolved.to_string())
                .set_full_app_wasm_active(true);
            let existing_latest: &str = rel.get_latest_version().trim();
            if existing_latest.is_empty() || ReleaseInfo::is_newer(existing_latest, resolved) {
                let _: &mut ReleaseUpdateSnapshot = rel.set_latest_version(resolved.to_string());
            }
            let _: bool = st.get_release_update_snapshot().set(rel);
        }
    }

    /// Navigates to `next_route` through the mounted [`AgentClientState`], falling back to local snapshot state when unmounted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `&str` - Target view identifier.
    fn navigate_to(&mut self, next_route: &str) {
        let trimmed: &str = next_route.trim();
        if trimmed.is_empty() {
            return;
        }
        let handled_live: bool = {
            let Self { agent_state, .. } = self;
            if let Some(st) = agent_state.as_ref() {
                if st.get_active_plugin_view_id().get_untracked().as_str() != trimmed {
                    st.select_plugin_view(trimmed);
                }
                true
            } else {
                false
            }
        };
        if !handled_live {
            if self.get_state().get_active_route().as_str() == trimmed {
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
            let _: &mut AgentHotSwapStateV1 =
                self.get_mut_state().set_active_route(trimmed.to_string());
        }
        let _: &mut Self = self.set_dirty(true);
    }

    /// Pops the top route from local fallback `route_stack` when no live `App` is mounted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    fn navigate_back_fallback(&mut self) {
        if let Some(prev_route) = self.get_mut_state().get_mut_route_stack().pop() {
            let _: &mut AgentHotSwapStateV1 = self.get_mut_state().set_active_route(prev_route);
            let _: &mut Self = self.set_dirty(true);
        }
    }
}

/// `GuestApp` ABI v2 lifecycle, event dispatch, stream reattachment, display-list rendering, and state handoff implementation for `AgentGuestApp`.
impl GuestApp for AgentGuestApp {
    /// Initializes `AgentGuestApp` by mounting the full real `euv-agent` `App`, [`AgentClientState`], and `AgentWorkspaceRoot` from `GuestHostInit`.
    ///
    /// # Arguments
    ///
    /// - `GuestHostInit` - Initial viewport, DPR, dark-mode, locale, and version metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render real `euv-agent` guest application instance.
    fn init(init: GuestHostInit) -> Self {
        let mut state: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
        if !init.get_locale().is_empty() {
            let _: &mut AgentHotSwapStateV1 = state.set_locale(init.get_locale().clone());
        }
        let version: String = if init.get_app_version().trim().is_empty() {
            AGENT_CARGO_PKG_VERSION.to_string()
        } else {
            init.get_app_version().trim().to_string()
        };
        let width: f32 = if init.get_viewport_width().is_finite() {
            init.get_viewport_width().max(320.0)
        } else {
            APP_DEFAULT_WIDTH as f32
        };
        let height: f32 = if init.get_viewport_height().is_finite() {
            init.get_viewport_height().max(240.0)
        } else {
            APP_DEFAULT_HEIGHT as f32
        };
        let scale: f32 = if init.get_scale_factor().is_finite() && init.get_scale_factor() > 0.0 {
            init.get_scale_factor()
        } else {
            1.0
        };
        let dark: bool = init.get_dark_mode();
        let now_ms: f64 = init.get_unix_time_ms() as f64;
        let mut norm_init: GuestHostInit = init.clone();
        let _: &mut GuestHostInit = norm_init
            .set_viewport_width(width)
            .set_viewport_height(height)
            .set_scale_factor(scale)
            .set_app_version(version.clone());
        let (mounted_app, mounted_state): (Option<Box<App>>, Option<AgentClientState>) =
            match create_agent_guest_app(&norm_init) {
                Ok((real_app, real_state)) => {
                    if let Some(loc) = AppLocale::from_tag_loose(state.get_locale().as_str()) {
                        real_state.set_ui_locale(loc);
                    }
                    real_state.set_theme_mode_preference(ThemeModePreference::System, dark);
                    (Some(Box::new(real_app)), Some(real_state))
                }
                Err(_) => (None, None),
            };
        let mut guest: Self = Self {
            app: mounted_app,
            agent_state: mounted_state,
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
            pending_dt_secs: 0.0,
        };
        guest.sync_effective_version_to_agent();
        guest.sync_state_from_agent();
        guest
    }

    /// Processes a host window, system, stream, or custom event directly through the mounted real `euv::App` and [`AgentClientState`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestHostEvent` - Incoming host event envelope.
    fn handle_event(&mut self, event: GuestHostEvent) {
        let next_events: u64 = self.get_event_count().saturating_add(1);
        let _: &mut Self = self.set_event_count(next_events);
        let mut force_dirty: bool = false;
        match &event {
            GuestHostEvent::Window(win_ev) => match win_ev {
                WindowEvent::Resized(_, width, height, scale) => {
                    let next_w: f32 = (*width as f32).max(1.0);
                    let next_h: f32 = (*height as f32).max(1.0);
                    let next_scale: f32 = if scale.is_finite() && *scale > 0.0 {
                        *scale
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale);
                    force_dirty = true;
                }
                WindowEvent::RedrawRequested(_) => {
                    force_dirty = true;
                }
                _ => {}
            },
            GuestHostEvent::System(sys_ev) => match sys_ev {
                SystemEvent::ThemeChanged(mode) => {
                    let is_dark: bool = matches!(mode, ThemeMode::Dark);
                    let _: &mut Self = self.set_host_dark_mode(is_dark);
                    {
                        let Self { agent_state, .. } = self;
                        if let Some(st) = agent_state.as_ref() {
                            let pref: ThemeModePreference =
                                st.get_theme().get_mode_preference().get_untracked();
                            st.set_theme_mode_preference(pref, is_dark);
                        }
                    }
                    force_dirty = true;
                }
                SystemEvent::LocaleChanged(locale) => {
                    if !locale.is_empty() {
                        {
                            let Self { agent_state, .. } = self;
                            if let Some(st) = agent_state.as_ref()
                                && let Some(loc) = AppLocale::from_tag_loose(locale.as_str())
                            {
                                st.set_ui_locale(loc);
                            }
                        }
                        let _: &mut AgentHotSwapStateV1 =
                            self.get_mut_state().set_locale(locale.clone());
                        force_dirty = true;
                    }
                }
                SystemEvent::BackPressed => {
                    let has_live_app: bool = {
                        let Self { app, .. } = self;
                        app.is_some()
                    };
                    if !has_live_app {
                        self.navigate_back_fallback();
                    }
                    force_dirty = true;
                }
                SystemEvent::Resize {
                    width,
                    height,
                    scale_factor,
                } => {
                    let next_w: f32 = width.max(1.0);
                    let next_h: f32 = height.max(1.0);
                    let next_scale: f32 = if scale_factor.is_finite() && *scale_factor > 0.0 {
                        *scale_factor
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale);
                    force_dirty = true;
                }
                SystemEvent::DeepLink(uri) => {
                    let handled: bool = {
                        let Self { agent_state, .. } = self;
                        agent_state
                            .as_ref()
                            .is_some_and(|st: &AgentClientState| st.navigate_from_deep_link(uri))
                    };
                    if !handled && let Some((host, _)) = parse_agent_deep_link(uri) {
                        let route: Option<&str> = match host.as_str() {
                            DEEP_LINK_HOST_VOICE => Some(VIEW_ID_VOICE),
                            DEEP_LINK_HOST_PEER | DEEP_LINK_HOST_SIGNAL => {
                                Some(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS)
                            }
                            DEEP_LINK_HOST_CHAT => Some(VIEW_ID_CORE_CHAT),
                            _ => None,
                        };
                        if let Some(target_route) = route {
                            self.navigate_to(target_route);
                        }
                    }
                    force_dirty = true;
                }
                SystemEvent::FileDrop(FileDropEvent::Dropped(paths, _)) => {
                    let path_bufs: Vec<PathBuf> = paths
                        .iter()
                        .map(|path: &String| PathBuf::from(path))
                        .collect();
                    let added: usize = {
                        let Self { agent_state, .. } = self;
                        agent_state
                            .as_ref()
                            .map(|st: &AgentClientState| st.handle_external_file_drop(&path_bufs))
                            .unwrap_or(0)
                    };
                    if added > 0 {
                        force_dirty = true;
                    }
                }
                _ => {}
            },
            GuestHostEvent::HttpChunk {
                request_id,
                status,
                chunk,
                done,
                ..
            } => {
                let handled_by_state: bool = {
                    let Self { agent_state, .. } = self;
                    agent_state.as_ref().is_some_and(|st: &AgentClientState| {
                        st.ingest_guest_http_chunk(*request_id, *status, chunk.as_slice(), *done)
                    })
                };
                if handled_by_state {
                    force_dirty = true;
                }
                let active_llm: u64 = self.get_state().get_active_llm_stream_id();
                if active_llm != 0 && *request_id == active_llm {
                    let next_chunks: u64 = self.get_reattached_llm_chunks().saturating_add(1);
                    let _: &mut Self = self.set_reattached_llm_chunks(next_chunks);
                    if *done {
                        {
                            let Self { agent_state, .. } = self;
                            if let Some(st) = agent_state.as_ref() {
                                let _: bool = st.get_active_llm_stream_handle().set_if_changed(0);
                            }
                        }
                        let _: &mut AgentHotSwapStateV1 =
                            self.get_mut_state().set_active_llm_stream_id(0);
                    }
                    force_dirty = true;
                }
            }
            GuestHostEvent::HttpError {
                request_id,
                message,
            } => {
                let handled_by_state: bool = {
                    let Self { agent_state, .. } = self;
                    agent_state.as_ref().is_some_and(|st: &AgentClientState| {
                        st.ingest_guest_http_error(*request_id, message.as_str())
                    })
                };
                if handled_by_state {
                    force_dirty = true;
                }
                let active_llm: u64 = self.get_state().get_active_llm_stream_id();
                if active_llm != 0 && *request_id == active_llm {
                    {
                        let Self { agent_state, .. } = self;
                        if let Some(st) = agent_state.as_ref() {
                            let _: bool = st.get_active_llm_stream_handle().set_if_changed(0);
                        }
                    }
                    let _: &mut AgentHotSwapStateV1 =
                        self.get_mut_state().set_active_llm_stream_id(0);
                    force_dirty = true;
                }
            }
            GuestHostEvent::StorageResult { ok, .. } => {
                if *ok {
                    let Self { agent_state, .. } = self;
                    if let Some(st) = agent_state.as_ref()
                        && st.refresh_guest_storage_from_mirror()
                    {
                        force_dirty = true;
                    }
                }
            }
            GuestHostEvent::AudioEvent { handle, .. } => {
                let active_voice: u64 = self.get_state().get_active_voice_call_stream_id();
                if active_voice != 0 && *handle == active_voice {
                    let next_voice: u64 = self.get_reattached_voice_events().saturating_add(1);
                    let _: &mut Self = self.set_reattached_voice_events(next_voice);
                    force_dirty = true;
                }
            }
            GuestHostEvent::Custom { channel, payload } => {
                if channel == AGENT_GUEST_CHANNEL_NAVIGATE {
                    if let Ok(path) = from_utf8(payload) {
                        self.navigate_to(path);
                        force_dirty = true;
                    }
                } else {
                    let Self {
                        agent_state,
                        state,
                        host_dark_mode,
                        ..
                    } = self;
                    if channel == AGENT_GUEST_CHANNEL_SELECT_THREAD {
                        if let Ok(thread_id) = from_utf8(payload) {
                            if let Some(st) = agent_state.as_ref() {
                                let exists: bool = st
                                    .get_threads()
                                    .try_with_ref_untracked(
                                        |threads: &Vec<AgentConversationThread>| {
                                            threads.iter().any(|t: &AgentConversationThread| {
                                                t.get_id().as_str() == thread_id
                                            })
                                        },
                                    )
                                    .unwrap_or(false);
                                if exists {
                                    st.select_thread(thread_id);
                                } else {
                                    let _: bool = st
                                        .get_active_thread_id()
                                        .set_if_changed(thread_id.to_string());
                                }
                            }
                            let _: &mut AgentHotSwapStateV1 =
                                state.set_active_thread_id(thread_id.to_string());
                            force_dirty = true;
                        }
                    } else if channel == AGENT_GUEST_CHANNEL_SET_DRAFT {
                        if let Ok(draft) = from_utf8(payload) {
                            if let Some(st) = agent_state.as_ref() {
                                let _: bool =
                                    st.get_composer_draft().set_if_changed(draft.to_string());
                            }
                            let _: &mut AgentHotSwapStateV1 =
                                state.set_composer_draft(draft.to_string());
                            force_dirty = true;
                        }
                    } else if channel == AGENT_GUEST_CHANNEL_SET_MODEL {
                        if let Ok(model_id) = from_utf8(payload) {
                            if let Some(st) = agent_state.as_ref()
                                && !st.select_thread_model_profile(model_id)
                            {
                                let _: bool = st
                                    .get_active_thread_model_profile_id()
                                    .set_if_changed(model_id.to_string());
                            }
                            let _: &mut AgentHotSwapStateV1 =
                                state.set_active_model_profile_id(model_id.to_string());
                            force_dirty = true;
                        }
                    } else if channel == AGENT_GUEST_CHANNEL_LOCALE {
                        if let Ok(tag) = from_utf8(payload)
                            && !tag.is_empty()
                        {
                            if let Some(st) = agent_state.as_ref()
                                && let Some(loc) = AppLocale::from_tag_loose(tag)
                            {
                                st.set_ui_locale(loc);
                            }
                            let _: &mut AgentHotSwapStateV1 = state.set_locale(tag.to_string());
                            force_dirty = true;
                        }
                    } else if channel == AGENT_GUEST_CHANNEL_TOGGLE_THEME {
                        let next_pref: u8 = if state.get_theme_mode_pref() == 1 {
                            0
                        } else {
                            1
                        };
                        if let Some(st) = agent_state.as_ref() {
                            let pref_enum: ThemeModePreference = if next_pref == 1 {
                                ThemeModePreference::Dark
                            } else {
                                ThemeModePreference::Light
                            };
                            st.set_theme_mode_preference(pref_enum, *host_dark_mode);
                        }
                        let _: &mut AgentHotSwapStateV1 = state.set_theme_mode_pref(next_pref);
                        force_dirty = true;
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
                        if let Some(st) = agent_state.as_ref() {
                            let _: bool = st.get_active_llm_stream_handle().set_if_changed(llm_id);
                            let _: bool = st
                                .get_active_voice_call_stream_handle()
                                .set_if_changed(voice_id);
                        }
                        let _: &mut AgentHotSwapStateV1 = state
                            .set_active_llm_stream_id(llm_id)
                            .set_active_voice_call_stream_id(voice_id);
                        force_dirty = true;
                    } else if channel == GUEST_CHANNEL_UPDATER_SYNC
                        && let Ok(sync_state) = GuestUpdaterSyncState::decode_json(payload)
                        && let Some(st) = agent_state.as_ref()
                    {
                        let _: bool = st
                            .get_release_update_snapshot()
                            .set_if_changed(sync_state.get_release_snapshot().clone());
                        st.apply_guest_hot_update_status(sync_state.get_hot_update_status());
                        force_dirty = true;
                    } else if channel == AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED
                        && let Ok(raw_qr) = from_utf8(payload)
                        && let Some(st) = agent_state.as_ref()
                    {
                        let _: bool = AgentClientState::on_mobile_qr_code_scanned(st, raw_qr);
                        force_dirty = true;
                    } else if channel == AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED
                        && let Ok(raw_path) = from_utf8(payload)
                        && let Some(st) = agent_state.as_ref()
                    {
                        let _: bool = st.on_mobile_attachment_picked(raw_path);
                        force_dirty = true;
                    } else if channel == AGENT_GUEST_CHANNEL_MOBILE_WORKSPACE_PICKED
                        && let Ok(raw_dir) = from_utf8(payload)
                        && let Some(st) = agent_state.as_ref()
                    {
                        let _: bool =
                            AgentClientState::on_mobile_workspace_directory_picked(st, raw_dir);
                        force_dirty = true;
                    } else if channel == AGENT_GUEST_CHANNEL_MOBILE_VISION_FRAME
                        && let Ok(raw_frame) = from_utf8(payload)
                        && let Some(st) = agent_state.as_ref()
                    {
                        let mut parts: SplitN<'_, char> = raw_frame.splitn(3, '\n');
                        let src: &str = parts.next().unwrap_or_default();
                        let facing: &str = parts.next().unwrap_or_default();
                        let b64: &str = parts.next().unwrap_or_default();
                        let _: bool = st.on_mobile_vision_frame_captured(src, facing, b64);
                        force_dirty = true;
                    }
                }
            }
            _ => {}
        }
        let dispatched_dirty: bool = {
            let Self { app, .. } = self;
            app.as_mut()
                .is_some_and(|real_app: &mut Box<App>| real_app.dispatch_guest_host_event(&event))
        };
        if force_dirty || dispatched_dirty {
            let _: &mut Self = self.set_dirty(true);
        }
        self.sync_state_from_agent();
    }

    /// Advances simulation clocks and reports whether the mounted real `App` requires a fresh frame render.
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
            let next_pending: f32 = (self.get_pending_dt_secs() + dt_secs).clamp(0.0, 0.05);
            let _: &mut Self = self
                .set_elapsed_secs(next_elapsed)
                .set_pending_dt_secs(next_pending);
        }
        if now_ms.is_finite() {
            let _: &mut Self = self.set_now_ms(now_ms);
        }
        let has_active_bg_work: bool = {
            let Self { agent_state, .. } = self;
            if let Some(st) = agent_state.as_ref() {
                st.poll_runtime_background_ticks();
                let updating: bool = matches!(
                    st.get_release_update_snapshot().get_untracked().get_phase(),
                    ReleaseUpdatePhase::Checking
                        | ReleaseUpdatePhase::Downloading
                        | ReleaseUpdatePhase::Verifying
                        | ReleaseUpdatePhase::Installing
                );
                let streaming: bool = st.get_composer_streaming().get_untracked();
                let voice_busy: bool = st.get_voice_busy().get_untracked();
                let voice_call: bool = st.get_voice_call_open().get_untracked();
                [streaming, voice_busy, voice_call, updating]
                    .into_iter()
                    .any(|flag: bool| flag)
            } else {
                false
            }
        };
        let (app_animating, app_needs_render): (bool, bool) = {
            let Self { app, .. } = self;
            app.as_deref()
                .map(|real_app: &App| {
                    let anim: bool = real_app.has_active_guest_animation();
                    (anim, anim || real_app.has_pending_work())
                })
                .unwrap_or((false, false))
        };
        if app_animating {
            GuestTickOutcome::new(16, GUEST_TICK_FLAG_NEEDS_RENDER | GUEST_TICK_FLAG_ANIMATING)
        } else if self.get_dirty() || app_needs_render {
            GuestTickOutcome::new(0, GUEST_TICK_FLAG_NEEDS_RENDER)
        } else if has_active_bg_work {
            GuestTickOutcome::new(LLM_STREAM_POLL_INTERVAL_MS, 0)
        } else {
            GuestTickOutcome::new(u32::MAX, 0)
        }
    }

    /// Renders the real mounted `euv-agent` `App` into `out` via `App::render_guest_display_list` whenever dirty, resized, or animating.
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
        let app_pending: bool = {
            let Self { app, .. } = self;
            app.as_deref().is_some_and(|real_app: &App| {
                real_app.has_active_guest_animation() || real_app.has_pending_work()
            })
        };
        if !self.get_dirty() && !resized && !app_pending {
            return false;
        }
        let step_dt: f32 = self.get_pending_dt_secs();
        let _: &mut Self = self
            .set_viewport_width(safe_w)
            .set_viewport_height(safe_h)
            .set_scale_factor(safe_scale)
            .set_pending_dt_secs(0.0)
            .set_dirty(false);
        let next_frames: u64 = self.get_frame_count().saturating_add(1);
        let _: &mut Self = self.set_frame_count(next_frames);
        let rendered_dl: Option<DisplayList> = {
            let Self {
                app, agent_state, ..
            } = self;
            if let (Some(st), Some(real_app)) = (agent_state.as_ref(), app.as_mut()) {
                let _: &mut AppConfig = real_app
                    .get_mut_config()
                    .set_clear_color(resolve_state_initial_clear_color(st));
            }
            app.as_mut().map(|real_app: &mut Box<App>| {
                real_app
                    .render_guest_display_list_with_dt(
                        Size::new(safe_w, safe_h),
                        safe_scale,
                        step_dt,
                    )
                    .clone()
            })
        };
        if let Some(real_dl) = rendered_dl {
            *out = real_dl;
        } else {
            out.reset(Size::new(safe_w, safe_h), safe_scale);
        }
        self.sync_state_from_agent();
        true
    }

    /// Captures the live `AgentHotSwapStateV1` from the mounted [`AgentClientState`] inside a versioned `GuestSwapEnvelope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Serialized state handoff envelope.
    fn snapshot_state(&self) -> GuestSwapEnvelope {
        let fallback_locale: String = self.get_state().get_locale().clone();
        let Self {
            app, agent_state, ..
        } = self;
        let live_snap: AgentHotSwapStateV1 = match agent_state.as_ref() {
            Some(st) => {
                let mut captured: AgentHotSwapStateV1 = st.capture_hot_swap_state();
                if AppLocale::from_tag_loose(&fallback_locale).is_none()
                    && !fallback_locale.is_empty()
                {
                    let _: &mut AgentHotSwapStateV1 = captured.set_locale(fallback_locale);
                }
                if captured.get_focused_target().is_empty()
                    && let Some(real_app) = app.as_deref()
                {
                    let scene_focus: String = real_app.get_scene().with_read(
                        |tree: &SceneTree| {
                            tree.get_focus()
                                .focused_node()
                                .and_then(|nid: NodeId| tree.get_node(nid))
                                .and_then(|node: &SceneNode| node.a11y_props_ref())
                                .map(|props: &A11yProps| props.get_label().trim().to_string())
                                .unwrap_or_default()
                        },
                        String::new(),
                    );
                    if !scene_focus.is_empty() {
                        let _: &mut AgentHotSwapStateV1 = captured.set_focused_target(scene_focus);
                    }
                }
                captured
            }
            None => self.get_state().clone(),
        };
        live_snap.to_swap_envelope(self.get_app_version())
    }

    /// Restores a previously captured `GuestSwapEnvelope` directly into the mounted real [`AgentClientState`].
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
        {
            let Self {
                app, agent_state, ..
            } = self;
            if let Some(st) = agent_state.as_ref() {
                st.apply_hot_swap_state(&restored);
            }
            if let (Some(st), Some(real_app)) = (agent_state.as_ref(), app.as_mut()) {
                let _: &mut AppConfig = real_app
                    .get_mut_config()
                    .set_clear_color(resolve_state_initial_clear_color(st));
            }
        }
        let _: &mut Self = self.set_state(restored).set_dirty(true);
        self.sync_effective_version_to_agent();
        Ok(())
    }
}
