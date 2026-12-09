use super::*;

/// Orientation conversion and toggle helpers for [`CameraFacing`].
impl CameraFacing {
    /// Returns the opposite lens orientation (`Front` -> `Back`, `Back` -> `Front`).
    ///
    /// # Returns
    ///
    /// - `Self` - Flipped camera facing orientation.
    #[must_use]
    pub fn flip(&self) -> Self {
        match self {
            Self::Front => Self::Back,
            Self::Back => Self::Front,
        }
    }

    /// Returns the canonical lowercase wire identifier (`"front"` or `"back"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical camera facing identifier.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Front => CAMERA_FACING_FRONT_STR,
            Self::Back => CAMERA_FACING_BACK_STR,
        }
    }

    /// Returns the human-readable UI badge label (`"Front"` or `"Back"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Human-readable camera facing label.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Front => CAMERA_FACING_FRONT_LABEL,
            Self::Back => CAMERA_FACING_BACK_LABEL,
        }
    }

    /// Parses a flexible facing string (`"front"`, `"back"`, `"rear"`, `"user"`, `"environment"`) into [`CameraFacing`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw facing string from tool arguments, UI state, or JNI callbacks.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed camera facing when recognized.
    #[must_use]
    pub fn parse_loose(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        if FACING_BACK_KEYWORDS
            .iter()
            .any(|kw: &&str| lower == *kw || lower.contains(*kw))
        {
            return Some(Self::Back);
        }
        if FACING_FRONT_KEYWORDS
            .iter()
            .any(|kw: &&str| lower == *kw || lower.contains(*kw))
        {
            return Some(Self::Front);
        }
        None
    }
}

/// Identifier and label helpers for [`VisionCaptureSource`].
impl VisionCaptureSource {
    /// Returns the canonical lowercase source identifier (`"camera"` or `"screen"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical source identifier.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Camera => VISION_SOURCE_CAMERA_STR,
            Self::Screen => VISION_SOURCE_SCREEN_STR,
        }
    }

    /// Returns the human-readable UI label (`"Camera"` or `"Screen Share"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Human-readable capture source label.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Camera => VISION_SOURCE_CAMERA_LABEL,
            Self::Screen => VISION_SOURCE_SCREEN_LABEL,
        }
    }

    /// Parses a flexible source identifier string into [`VisionCaptureSource`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw source string from JNI callbacks or tool payloads.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed capture source when recognized.
    #[must_use]
    pub fn parse_loose(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        if lower.contains(VISION_SOURCE_KW_SCREEN)
            || lower.contains(VISION_SOURCE_KW_DISPLAY)
            || lower.contains(VISION_SOURCE_KW_DESKTOP)
        {
            return Some(Self::Screen);
        }
        if lower.contains(VISION_SOURCE_KW_CAMERA) || lower.contains(VISION_SOURCE_KW_WEBCAM) {
            return Some(Self::Camera);
        }
        None
    }
}

/// Consent validation and camera-facing controls for [`VisionSessionPermissions`].
impl VisionSessionPermissions {
    /// Returns whether user consent is currently granted for `source`.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Target capture source to check.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when the user explicitly enabled `source`.
    #[must_use]
    pub fn is_source_allowed(&self, source: VisionCaptureSource) -> bool {
        match source {
            VisionCaptureSource::Camera => self.get_camera_enabled(),
            VisionCaptureSource::Screen => self.get_screen_share_enabled(),
        }
    }

    /// Validates that the user has explicitly enabled `source`, returning actionable consent guidance when disabled.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Target capture source requested by an AI tool.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when consented, or an explicit consent error message.
    pub fn require_consent(&self, source: VisionCaptureSource) -> Result<(), String> {
        if self.is_source_allowed(source) {
            return Ok(());
        }
        let msg: &str = match source {
            VisionCaptureSource::Camera => ERR_VISION_CAMERA_CONSENT_REQUIRED,
            VisionCaptureSource::Screen => ERR_VISION_SCREEN_CONSENT_REQUIRED,
        };
        Err(msg.to_string())
    }

    /// Flips the active camera facing (`Front` <-> `Back`) and returns the new orientation.
    ///
    /// # Returns
    ///
    /// - `CameraFacing` - Newly active camera facing orientation.
    pub fn flip_camera(&mut self) -> CameraFacing {
        let next: CameraFacing = self.get_camera_facing().flip();
        let _: &mut Self = self.set_camera_facing(next);
        next
    }

    /// Selects an explicit camera facing orientation and returns it.
    ///
    /// # Arguments
    ///
    /// - `CameraFacing` - Desired lens orientation.
    ///
    /// # Returns
    ///
    /// - `CameraFacing` - Active camera facing orientation after update.
    pub fn select_facing(&mut self, facing: CameraFacing) -> CameraFacing {
        let _: &mut Self = self.set_camera_facing(facing);
        facing
    }
}

/// Multimodal wire conversion and preview inspection helpers for [`LiveVisionFrame`].
impl LiveVisionFrame {
    /// Builds a descriptive filename reflecting source, optional camera facing, and MIME extension.
    ///
    /// # Returns
    ///
    /// - `String` - Descriptive attachment filename such as `"live-camera-front.jpg"` or `"live-screen.jpg"`.
    #[must_use]
    pub fn default_filename(&self) -> String {
        let ext: &str = extension_for_vision_mime(self.get_mime_type());
        match self.get_source() {
            VisionCaptureSource::Camera => {
                let facing_str: &str = self
                    .try_get_facing()
                    .unwrap_or(CameraFacing::Front)
                    .as_str();
                format!("{VISION_FILE_PREFIX_CAMERA}-{facing_str}.{ext}")
            }
            VisionCaptureSource::Screen => format!("{VISION_FILE_PREFIX_SCREEN}.{ext}"),
        }
    }

    /// Converts this live vision frame into a base64-encoded [`LlmMediaAttachment`] ready for OpenAI Chat, OpenAI Responses, Anthropic Messages, and Gemini.
    ///
    /// # Returns
    ///
    /// - `LlmMediaAttachment` - Multimodal image attachment carrying MIME type, filename, and RFC 4648 base64 bytes.
    #[must_use]
    pub fn to_llm_media_attachment(&self) -> LlmMediaAttachment {
        let mime: String = normalize_vision_mime(self.get_mime_type());
        let filename: String = self.default_filename();
        let b64: String = encode_base64_standard(self.get_encoded_bytes());
        LlmMediaAttachment::new(mime, filename, b64, String::new())
    }

    /// Formats a `data:<mime>;base64,<payload>` URI directly usable by multimodal image endpoints.
    ///
    /// # Returns
    ///
    /// - `String` - Complete inline base64 data URI.
    #[must_use]
    pub fn data_uri(&self) -> String {
        self.to_llm_media_attachment().data_uri()
    }

    /// Returns `true` when `rgba_preview` holds an exact `preview_width * preview_height * 4` straight-RGBA8 buffer.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when ready for `DrawCommand::SharedImage` rendering.
    #[must_use]
    pub fn has_rgba_preview(&self) -> bool {
        let w: usize = self.get_preview_width() as usize;
        let h: usize = self.get_preview_height() as usize;
        if w == 0 || h == 0 {
            return false;
        }
        let expected: Option<usize> = w.checked_mul(h).and_then(|px: usize| px.checked_mul(4));
        expected == Some(self.get_rgba_preview().len())
    }

    /// Serializes compact metadata JSON describing this frame without embedding raw base64 bytes.
    ///
    /// # Returns
    ///
    /// - `Value` - Structured JSON receipt for AI tool responses and call trace logs.
    #[must_use]
    pub fn summary_metadata_json(&self) -> Value {
        let mut entries: Vec<(&str, Value)> = vec![
            (VKEY_OK, Value::Bool(true)),
            (
                VKEY_SOURCE,
                Value::String(self.get_source().as_str().to_string()),
            ),
            (VKEY_WIDTH, Value::from(self.get_width())),
            (VKEY_HEIGHT, Value::from(self.get_height())),
            (VKEY_MIME_TYPE, Value::String(self.get_mime_type().clone())),
            (
                VKEY_BYTE_SIZE,
                Value::from(self.get_encoded_bytes().len() as u64),
            ),
            (
                VKEY_CAPTURED_AT,
                Value::from(self.get_captured_at_epoch_secs()),
            ),
            (VKEY_ATTACHED_FOR_VISION, Value::Bool(true)),
        ];
        if let Some(facing) = self.try_get_facing() {
            entries.push((VKEY_FACING, Value::String(facing.as_str().to_string())));
        }
        if self.get_source() == VisionCaptureSource::Camera {
            entries.push((VKEY_MIRRORED, Value::Bool(self.get_mirrored())));
            let flip_mode: &str = if self.get_hardware_lens_switched() {
                VISION_FLIP_MODE_HARDWARE
            } else {
                VISION_FLIP_MODE_SINGLE_MIRROR
            };
            entries.push((VKEY_FLIP_MODE, Value::String(flip_mode.to_string())));
        }
        vision_json_obj(entries)
    }
}
