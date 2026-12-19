use super::*;

/// Enumerated camera hardware descriptor mapping an OS capture identifier to a facing orientation.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct CameraDeviceDescriptor {
    /// OS-specific capture device identifier (AVFoundation index, `/dev/videoN` path, or DirectShow name).
    pub(crate) id: String,
    /// Human-readable hardware device name.
    pub(crate) name: String,
    /// Classified front or back lens orientation.
    #[get(type(copy))]
    pub(crate) facing: CameraFacing,
}

/// Captured live camera or screen frame carrying encoded LLM wire bytes and optional RGBA8 preview pixels.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct LiveVisionFrame {
    /// Visual capture source (`Camera` or `Screen`).
    #[get(type(copy))]
    pub(crate) source: VisionCaptureSource,
    /// Camera lens facing when `source == VisionCaptureSource::Camera`, or `None` for screen captures.
    #[get(type(copy))]
    pub(crate) facing: Option<CameraFacing>,
    /// Full encoded frame width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Full encoded frame height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// MIME media type of `encoded_bytes` (for example `"image/jpeg"` or `"image/png"`).
    pub(crate) mime_type: String,
    /// Raw compressed image bytes (JPEG/PNG) suitable for base64 multimodal LLM wire payloads.
    pub(crate) encoded_bytes: Vec<u8>,
    /// Optional straight-RGBA8 downscaled thumbnail bytes for native `DrawCommand::SharedImage` previews.
    #[new(skip)]
    pub(crate) rgba_preview: Vec<u8>,
    /// Width of `rgba_preview` in pixels (`0` when preview pixels are unavailable).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) preview_width: u32,
    /// Height of `rgba_preview` in pixels (`0` when preview pixels are unavailable).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) preview_height: u32,
    /// Unix epoch timestamp in seconds when the frame was captured.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) captured_at_epoch_secs: u64,
    /// Whether horizontal mirroring was applied (single-camera front selfie mode).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) mirrored: bool,
    /// Whether `Front` and `Back` map to distinct physical camera lenses on this device.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) hardware_lens_switched: bool,
}

/// Strict user-opt-in privacy and consent state governing AI access to live camera and screen capture tools.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct VisionSessionPermissions {
    /// Whether the user has explicitly enabled live Camera sharing in the active chat session.
    #[get(type(copy))]
    pub(crate) camera_enabled: bool,
    /// Whether the user has explicitly enabled live Screen Share in the active chat session.
    #[get(type(copy))]
    pub(crate) screen_share_enabled: bool,
    /// Currently selected camera lens orientation (`Front` or `Back`).
    #[get(type(copy))]
    pub(crate) camera_facing: CameraFacing,
}

/// Structured result produced by executing a vision AI tool (`capture_camera_frame`, `flip_camera`, or `capture_screen_frame`).
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct VisionToolExecutionOutcome {
    /// Compact JSON tool response emitted into the `Tool` conversation message.
    pub(crate) json_output: String,
    /// Optional multimodal image attachment injected into the next vision-aware turn for the LLM to inspect.
    #[new(skip)]
    pub(crate) attachment: Option<LlmMediaAttachment>,
    /// Optional freshly captured [`LiveVisionFrame`] used to update live UI preview thumbnails.
    #[new(skip)]
    pub(crate) captured_frame: Option<LiveVisionFrame>,
    /// Optional updated [`CameraFacing`] emitted when `flip_camera` or explicit-facing capture changes lens orientation.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) updated_facing: Option<CameraFacing>,
}

/// Requested pixel crop rectangle inside a source vision frame for `computer_zoom`.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct VisionZoomRegion {
    /// Left origin coordinate in source frame pixels.
    #[get(type(copy))]
    pub(crate) x: u32,
    /// Top origin coordinate in source frame pixels.
    #[get(type(copy))]
    pub(crate) y: u32,
    /// Requested crop width in source frame pixels (`0` extends to the right edge).
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Requested crop height in source frame pixels (`0` extends to the bottom edge).
    #[get(type(copy))]
    pub(crate) height: u32,
}

/// Bounds-clamped, magnified RGBA8 region crop carrying source coordinate reverse-mapping metadata.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct VisionZoomResult {
    /// Straight-RGBA8 pixels of length `output_width * output_height * 4`.
    pub(crate) rgba_bytes: Vec<u8>,
    /// Output width in pixels after nearest-neighbor magnification.
    #[get(type(copy))]
    pub(crate) output_width: u32,
    /// Output height in pixels after nearest-neighbor magnification.
    #[get(type(copy))]
    pub(crate) output_height: u32,
    /// Clamped left origin inside the source frame in pixels.
    #[get(type(copy))]
    pub(crate) source_x: u32,
    /// Clamped top origin inside the source frame in pixels.
    #[get(type(copy))]
    pub(crate) source_y: u32,
    /// Clamped source crop width in pixels.
    #[get(type(copy))]
    pub(crate) source_width: u32,
    /// Clamped source crop height in pixels.
    #[get(type(copy))]
    pub(crate) source_height: u32,
    /// Effective integer magnification factor applied (`1..=4`, stepped down to respect output edge cap).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) scale: u32,
}
