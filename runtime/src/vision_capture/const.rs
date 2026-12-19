/// Canonical tool name capturing a live camera frame when user consent is active.
pub const TOOL_CAPTURE_CAMERA_FRAME: &str = "capture_camera_frame";

/// Canonical tool name flipping the active camera between front and back lenses.
pub const TOOL_FLIP_CAMERA: &str = "flip_camera";

/// Canonical tool name capturing a live desktop or mobile screen frame when user consent is active.
pub const TOOL_CAPTURE_SCREEN_FRAME: &str = "capture_screen_frame";

/// Tool schema description for `capture_camera_frame`.
pub const TOOL_DESC_CAPTURE_CAMERA_FRAME: &str = "Capture a live image frame from the user's active camera (front or back) for multimodal visual inspection. Requires the user to have Camera enabled in the chat toolbar.";

/// Tool schema description for `flip_camera`.
pub const TOOL_DESC_FLIP_CAMERA: &str = "Flip the active chat camera between front and back lenses (or select an explicit facing: front or back) and synchronize UI state.";

/// Tool schema description for `capture_screen_frame`.
pub const TOOL_DESC_CAPTURE_SCREEN_FRAME: &str = "Capture a live image frame from the user's shared screen for multimodal visual inspection. Requires the user to have Screen Share enabled in the chat toolbar.";

/// Parameter description for optional `facing` argument on camera tools.
pub const PARAM_DESC_CAMERA_FACING: &str =
    "Optional camera lens facing: \"front\" or \"back\" (omitted flips or uses active facing).";

/// Canonical MIME type emitted for JPEG live vision frames.
pub const VISION_MIME_JPEG: &str = "image/jpeg";

/// Canonical MIME type emitted for PNG live vision frames.
pub const VISION_MIME_PNG: &str = "image/png";

/// Canonical MIME type emitted for BMP live vision frames.
pub const VISION_MIME_BMP: &str = "image/bmp";

/// Canonical MIME type emitted for WebP live vision frames.
pub const VISION_MIME_WEBP: &str = "image/webp";

/// Maximum pixel dimension (longest edge) for captured vision frames sent to multimodal LLMs.
pub const VISION_CAPTURE_MAX_DIMENSION_PX: u32 = 1280;

/// Maximum pixel dimension (longest edge) for RGBA8 live preview thumbnails mounted in the UI.
pub const VISION_PREVIEW_MAX_EDGE_PX: u32 = 240;

/// Maximum accepted raw encoded vision frame byte size (12 MiB safety cap).
pub const VISION_MAX_FRAME_BYTES: usize = 12 * 1024 * 1024;

/// Target maximum encoded JPEG byte size for live LLM multimodal payloads (500 KiB).
pub const VISION_TARGET_MAX_LLM_BYTES: usize = 500 * 1024;

/// Minimum supported magnification factor for `computer_zoom` RGBA crops.
pub const VISION_ZOOM_MIN_SCALE: u32 = 1;

/// Maximum supported magnification factor for `computer_zoom` RGBA crops.
pub const VISION_ZOOM_MAX_SCALE: u32 = 4;

/// Maximum output edge dimension in pixels emitted by `computer_zoom` crops.
pub const VISION_ZOOM_MAX_OUTPUT_EDGE_PX: u32 = 2048;

/// Maximum age in seconds before a cached live vision frame is refreshed automatically on send.
pub const VISION_FRAME_FRESH_MAX_AGE_SECS: u64 = 10;

/// User context cue appended when a live screen share screenshot is attached to an outgoing turn.
pub const LIVE_SCREEN_SHARE_USER_HINT: &str = "[Live Screen Share attached - inspect the attached screenshot image directly to answer the user's question about their screen.]";

/// User context cue appended when a live camera frame is attached to an outgoing turn.
pub const LIVE_CAMERA_USER_HINT: &str =
    "[Live Camera attached - inspect the attached camera image directly.]";

/// Actionable macOS error returned when `screencapture` fails or outputs an empty file due to missing Screen Recording permission.
pub const ERR_VISION_MACOS_SCREEN_RECORDING_PERMISSION: &str = "Unable to capture the macOS screen. Grant Screen Recording permission in System Settings -> Privacy & Security -> Screen Recording, then restart euv-agent.";

/// Metadata mode string indicating distinct hardware front/back camera lenses are active.
pub const VISION_FLIP_MODE_HARDWARE: &str = "hardware_lens";

/// Metadata mode string indicating single-camera horizontal mirror flip mode is active.
pub const VISION_FLIP_MODE_SINGLE_MIRROR: &str = "single_camera_mirror";

/// Canonical string identifier for the front camera facing.
pub const CAMERA_FACING_FRONT_STR: &str = "front";

/// Canonical string identifier for the back camera facing.
pub const CAMERA_FACING_BACK_STR: &str = "back";

/// Display label for the front camera facing.
pub const CAMERA_FACING_FRONT_LABEL: &str = "Front";

/// Display label for the back camera facing.
pub const CAMERA_FACING_BACK_LABEL: &str = "Back";

/// Canonical string identifier for the camera vision source.
pub const VISION_SOURCE_CAMERA_STR: &str = "camera";

/// Canonical string identifier for the screen share vision source.
pub const VISION_SOURCE_SCREEN_STR: &str = "screen";

/// Display label for the camera vision source.
pub const VISION_SOURCE_CAMERA_LABEL: &str = "Camera";

/// Display label for the screen share vision source.
pub const VISION_SOURCE_SCREEN_LABEL: &str = "Screen Share";

/// Actionable consent guidance returned when AI attempts to capture camera without user opt-in.
pub const ERR_VISION_CAMERA_CONSENT_REQUIRED: &str = "Camera access is currently disabled. Ask the user to enable the Camera toggle in the Chat toolbar before capturing a camera frame.";

/// Actionable consent guidance returned when AI attempts to capture screen without user opt-in.
pub const ERR_VISION_SCREEN_CONSENT_REQUIRED: &str = "Screen sharing is currently disabled. Ask the user to enable the Screen Share toggle in the Chat toolbar before capturing a screen frame.";

/// Error returned on WebAssembly where native desktop camera/screen capture commands are unavailable.
pub const ERR_VISION_WASM_UNSUPPORTED: &str =
    "Native live camera and screen capture require the desktop or mobile host runtime.";

/// Error returned when a vision payload is empty or exceeds size bounds.
pub const ERR_VISION_EMPTY_OR_OVERSIZED: &str =
    "Captured vision frame payload is empty or exceeds the maximum supported size.";

/// Error returned when base64 image input contains malformed bytes.
pub const ERR_VISION_INVALID_BASE64: &str = "Invalid base64 encoding in live vision frame payload.";

/// Error returned when no camera capture backend succeeded on the active host.
pub const ERR_VISION_CAMERA_CAPTURE_FAILED: &str = "Unable to capture a live camera frame on this device. Verify camera permission and availability.";

/// Error returned when no screen capture backend succeeded on the active host.
pub const ERR_VISION_SCREEN_CAPTURE_FAILED: &str = "Unable to capture a live screen frame on this device. Verify screen recording permission and display availability.";

/// Default user prompt note injected alongside tool-captured live vision frames in the agent loop.
pub const VISION_TOOL_INJECTED_USER_NOTE: &str =
    "[Live vision frame captured via tool call - inspect the attached image directly.]";

/// JSON key `facing`.
pub(crate) const VKEY_FACING: &str = "facing";

/// JSON key `source`.
pub(crate) const VKEY_SOURCE: &str = "source";

/// JSON key `width`.
pub(crate) const VKEY_WIDTH: &str = "width";

/// JSON key `height`.
pub(crate) const VKEY_HEIGHT: &str = "height";

/// JSON key `mime_type`.
pub(crate) const VKEY_MIME_TYPE: &str = "mime_type";

/// JSON key `byte_size`.
pub(crate) const VKEY_BYTE_SIZE: &str = "byte_size";

/// JSON key `captured_at_epoch_secs`.
pub(crate) const VKEY_CAPTURED_AT: &str = "captured_at_epoch_secs";

/// JSON key `attached_for_vision`.
pub(crate) const VKEY_ATTACHED_FOR_VISION: &str = "attached_for_vision";

/// JSON key `mirrored`.
pub(crate) const VKEY_MIRRORED: &str = "mirrored";

/// JSON key `flip_mode`.
pub(crate) const VKEY_FLIP_MODE: &str = "flip_mode";

/// JSON key `camera_enabled`.
pub(crate) const VKEY_CAMERA_ENABLED: &str = "camera_enabled";

/// JSON key `previous_facing`.
pub(crate) const VKEY_PREVIOUS_FACING: &str = "previous_facing";

/// JSON key `active_facing`.
pub(crate) const VKEY_ACTIVE_FACING: &str = "active_facing";

/// JSON key `consent_required`.
pub(crate) const VKEY_CONSENT_REQUIRED: &str = "consent_required";

/// JSON key `error`.
pub(crate) const VKEY_ERROR: &str = "error";

/// JSON key `message`.
pub(crate) const VKEY_MESSAGE: &str = "message";

/// JSON key `ok`.
pub(crate) const VKEY_OK: &str = "ok";

/// JSON key `type`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_TYPE: &str = "type";

/// JSON key `function`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_FUNCTION: &str = "function";

/// JSON key `name`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_NAME: &str = "name";

/// JSON key `description`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_DESCRIPTION: &str = "description";

/// JSON key `parameters`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_PARAMETERS: &str = "parameters";

/// JSON key `properties`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_PROPERTIES: &str = "properties";

/// JSON key `enum`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VKEY_ENUM: &str = "enum";

/// JSON schema type literal `"object"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VVAL_OBJECT: &str = "object";

/// JSON schema type literal `"string"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VVAL_STRING: &str = "string";

/// JSON schema type literal `"function"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VVAL_FUNCTION: &str = "function";

/// Data URI prefix `"data:"`.
pub(crate) const VISION_DATA_URI_PREFIX: &str = "data:";

/// Base64 delimiter in data URIs `";base64,"`.
pub(crate) const VISION_DATA_URI_BASE64_SEP: &str = ";base64,";

/// Filename prefix for camera frames.
pub(crate) const VISION_FILE_PREFIX_CAMERA: &str = "live-camera";

/// Filename prefix for screen frames.
pub(crate) const VISION_FILE_PREFIX_SCREEN: &str = "live-screen";

/// Extension for JPEG files.
pub(crate) const VISION_EXT_JPG: &str = "jpg";

/// Extension for PNG files.
pub(crate) const VISION_EXT_PNG: &str = "png";

/// Extension for WebP files.
pub(crate) const VISION_EXT_WEBP: &str = "webp";

/// Extension for BMP files.
pub(crate) const VISION_EXT_BMP: &str = "bmp";

/// PNG signature bytes.
pub(crate) const VISION_PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// PNG IHDR chunk marker.
pub(crate) const VISION_PNG_IHDR_TAG: [u8; 4] = *b"IHDR";

/// RIFF container magic bytes.
pub(crate) const VISION_RIFF_MAGIC: [u8; 4] = *b"RIFF";

/// WebP format magic bytes.
pub(crate) const VISION_WEBP_MAGIC: [u8; 4] = *b"WEBP";

/// WebP VP8X chunk tag.
pub(crate) const VISION_WEBP_VP8X: [u8; 4] = *b"VP8X";

/// WebP VP8L chunk tag.
pub(crate) const VISION_WEBP_VP8L: [u8; 4] = *b"VP8L";

/// WebP VP8 chunk tag.
pub(crate) const VISION_WEBP_VP8: [u8; 4] = *b"VP8 ";

/// Loose front-camera keyword aliases.
pub(crate) const FACING_FRONT_KEYWORDS: [&str; 7] = [
    "front",
    "user",
    "selfie",
    "facetime",
    "built-in",
    "integrated",
    "webcam",
];

/// Loose back-camera keyword aliases.
pub(crate) const FACING_BACK_KEYWORDS: [&str; 9] = [
    "back",
    "rear",
    "environment",
    "desk view",
    "continuity",
    "iphone",
    "external",
    "world",
    "main camera",
];

/// macOS `system_profiler` top-level JSON key for camera records.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_SP_CAMERA_DATA_KEY: &str = "SPCameraDataType";

/// macOS `system_profiler` device name key.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_SP_CAMERA_NAME_KEY: &str = "_name";

/// macOS `system_profiler` camera unique ID key.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_SP_CAMERA_UID_KEY: &str = "spcamera_unique-id";

/// macOS `system_profiler` camera model ID key.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_SP_CAMERA_MODEL_KEY: &str = "spcamera_model-id";

/// `ffmpeg` AVFoundation stderr header introducing video capture devices.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const FFMPEG_AVFOUNDATION_VIDEO_HEADER: &str = "AVFoundation video devices:";

/// `ffmpeg` AVFoundation stderr header introducing audio capture devices.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const FFMPEG_AVFOUNDATION_AUDIO_HEADER: &str = "AVFoundation audio devices:";

/// `ffmpeg` DirectShow stderr header introducing video capture devices.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const FFMPEG_DSHOW_VIDEO_HEADER: &str = "DirectShow video devices";

/// `ffmpeg` DirectShow stderr header introducing audio capture devices.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const FFMPEG_DSHOW_AUDIO_HEADER: &str = "DirectShow audio devices";

/// `ffmpeg` DirectShow alternate device marker line skipped during enumeration.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const FFMPEG_DSHOW_ALT_NAME_MARKER: &str = "Alternative name";

/// `ffmpeg` AVFoundation pseudo-device keyword identifying screen capture entries rather than physical cameras.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const FFMPEG_CAPTURE_SCREEN_PREFIX: &str = "capture screen";

/// Binary name for `ffmpeg`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const BIN_FFMPEG: &str = "ffmpeg";

/// `ffmpeg` version probe flag `"-version"`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_VERSION: &str = "-version";

/// Linux `grim` format string `"jpeg"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ARG_GRIM_JPEG: &str = "jpeg";

/// Standard Homebrew Apple Silicon `ffmpeg` fallback path.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const MACOS_HOMEBREW_FFMPEG_PATH: &str = "/opt/homebrew/bin/ffmpeg";

/// Standard Homebrew Intel `ffmpeg` fallback path.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const MACOS_USR_LOCAL_FFMPEG_PATH: &str = "/usr/local/bin/ffmpeg";

/// macOS `screencapture` utility path/name.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const BIN_SCREENCAPTURE: &str = "screencapture";

/// macOS `sips` image processing utility name.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const BIN_SIPS: &str = "sips";

/// macOS `system_profiler` hardware utility name.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const BIN_SYSTEM_PROFILER: &str = "system_profiler";

/// macOS `imagesnap` optional camera capture fallback utility name.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const BIN_IMAGESNAP: &str = "imagesnap";

/// macOS `system_profiler` data type argument for cameras.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SP_CAMERA_DATA_TYPE: &str = "SPCameraDataType";

/// macOS `system_profiler` JSON output flag.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_JSON_FLAG: &str = "-json";

/// macOS `sips` output format keyword `"format"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_FORMAT: &str = "format";

/// macOS `sips` output path flag `"--out"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_OUT: &str = "--out";

/// macOS `sips` format options keyword `"formatOptions"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_FORMAT_OPTIONS: &str = "formatOptions";

/// macOS `sips` JPEG format name `"jpeg"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_JPEG_FORMAT: &str = "jpeg";

/// macOS `sips` standard JPEG quality percentage `"78"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_JPEG_QUALITY_STD: &str = "78";

/// macOS `sips` compact fallback JPEG quality percentage `"58"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_JPEG_QUALITY_COMPACT: &str = "58";

/// macOS `sips` horizontal flip direction `"horizontal"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_SIPS_HORIZONTAL: &str = "horizontal";

/// macOS `sips` compact fallback maximum dimension `"960"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VISION_COMPACT_DIM_ARG: &str = "960";

/// Substring markers indicating macOS `screencapture` failed due to Screen Recording permissions.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_SCREENCAPTURE_DENIED_MARKERS: [&str; 4] = [
    "could not create image",
    "not permitted",
    "permission",
    "denied",
];

/// `ffmpeg` input format flag for AVFoundation.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_AVFOUNDATION: &str = "avfoundation";

/// `ffmpeg` device list flag `"-list_devices"`.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_LIST_DEVICES: &str = "-list_devices";

/// `ffmpeg` boolean true flag `"true"`.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_TRUE: &str = "true";

/// `ffmpeg` single-frame count flag `"-frames:v"`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_FRAMES_V: &str = "-frames:v";

/// `ffmpeg` framerate flag `"-framerate"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_FRAMERATE: &str = "-framerate";

/// `ffmpeg` video size flag `"-video_size"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_VIDEO_SIZE: &str = "-video_size";

/// `ffmpeg` default camera HD size `"1280x720"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_DEFAULT_SIZE: &str = "1280x720";

/// `ffmpeg` scale filter prefix for bounding maximum edge.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_SCALE_FILTER_1280: &str =
    "scale='min(1280,iw)':'min(1280,ih)':force_original_aspect_ratio=decrease";

/// `ffmpeg` horizontally mirrored scale filter for single-camera front selfie mode.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_HFLIP_SCALE_FILTER_1280: &str =
    "hflip,scale='min(1280,iw)':'min(1280,ih)':force_original_aspect_ratio=decrease";

/// `ffmpeg` compact fallback scale filter for oversized screenshots.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ARG_FFMPEG_SCALE_FILTER_960: &str =
    "scale='min(960,iw)':'min(960,ih)':force_original_aspect_ratio=decrease";

/// `ffmpeg` preview scale filter bounding thumbnail to 240px.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_SCALE_FILTER_240: &str =
    "scale='min(240,iw)':'min(240,ih)':force_original_aspect_ratio=decrease";

/// `ffmpeg` video filter flag `"-vf"`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_VF: &str = "-vf";

/// `ffmpeg` JPEG quality flag `"-q:v"`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_QV: &str = "-q:v";

/// `ffmpeg` loglevel flag `"-loglevel"`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_LOGLEVEL: &str = "-loglevel";

/// `ffmpeg` loglevel value `"error"`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const ARG_FFMPEG_ERROR: &str = "error";

/// Linux `grim` Wayland screenshot utility.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const BIN_GRIM: &str = "grim";

/// Linux `gnome-screenshot` utility.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const BIN_GNOME_SCREENSHOT: &str = "gnome-screenshot";

/// Linux `scrot` X11 screenshot utility.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const BIN_SCROT: &str = "scrot";

/// Linux `fswebcam` V4L2 camera capture utility.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const BIN_FSWEBCAM: &str = "fswebcam";

/// Linux V4L2 `ffmpeg` input format.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ARG_FFMPEG_V4L2: &str = "v4l2";

/// Linux X11 screen grab `ffmpeg` input format.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ARG_FFMPEG_X11GRAB: &str = "x11grab";

/// Linux device directory `/dev`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const LINUX_DEV_DIR: &str = "/dev";

/// Linux sysfs video4linux base directory.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const LINUX_SYS_V4L_DIR: &str = "/sys/class/video4linux";

/// Linux V4L2 device filename prefix `"video"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const LINUX_VIDEO_DEV_PREFIX: &str = "video";

/// Linux display environment variable `"DISPLAY"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ENV_DISPLAY: &str = "DISPLAY";

/// Linux fallback X11 display string.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const DEFAULT_X11_DISPLAY: &str = ":0.0";

/// Linux `fswebcam` no-banner flag.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ARG_FSWEBCAM_NO_BANNER: &str = "--no-banner";

/// Windows PowerShell executable name.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const BIN_POWERSHELL: &str = "powershell";

/// Windows DirectShow `ffmpeg` input format.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ARG_FFMPEG_DSHOW: &str = "dshow";

/// Windows DirectShow dummy input argument.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ARG_FFMPEG_DUMMY: &str = "dummy";

/// Windows PowerShell `-NoProfile` flag for vision capture.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VISION_ARG_PS_NO_PROFILE: &str = "-NoProfile";

/// Windows PowerShell `-NonInteractive` flag for vision capture.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VISION_ARG_PS_NON_INTERACTIVE: &str = "-NonInteractive";

/// Windows PowerShell `-Command` flag for vision capture.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VISION_ARG_PS_COMMAND: &str = "-Command";

/// Temporary filename prefix for captured vision files.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const VISION_TMP_FILE_PREFIX: &str = "euv-agent-vision";

/// Default fallback camera device name when enumeration metadata is absent.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const DEFAULT_CAMERA_FALLBACK_NAME: &str = "Default Camera";

/// Tool message emitted when camera facing is switched via `flip_camera`.
pub(crate) const MSG_CAMERA_FLIPPED: &str = "Camera lens facing updated.";

/// Error returned when an unrecognized vision tool name is dispatched.
pub(crate) const ERR_UNKNOWN_VISION_TOOL: &str = "Unknown vision capture tool requested.";

/// Stringified maximum capture dimension `"1280"` passed to OS resize tools.
#[cfg(target_os = "macos")]
pub(crate) const VISION_MAX_DIM_ARG: &str = "1280";

/// Stringified thumbnail maximum dimension `"240"` passed to OS resize tools.
#[cfg(target_os = "macos")]
pub(crate) const VISION_PREVIEW_DIM_ARG: &str = "240";

/// `ffmpeg` audio-disabled specifier `"none"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_AUDIO_NONE: &str = "none";

/// Linux sysfs device name filename `"name"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const LINUX_SYS_NAME_FILE: &str = "name";

/// Windows PowerShell screen capture script body (captures primary screen, resizes to max 1280px JPEG and 240px BMP).
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const WINDOWS_PS_SCREEN_CAPTURE_SCRIPT: &str = "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height; $g = [System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size); $g.Dispose(); $maxD = 1280; $scale = [Math]::Min(1.0, [Math]::Min($maxD / [double]$bmp.Width, $maxD / [double]$bmp.Height)); $nw = [Math]::Max(1, [int][Math]::Round($bmp.Width * $scale)); $nh = [Math]::Max(1, [int][Math]::Round($bmp.Height * $scale)); $out = New-Object System.Drawing.Bitmap $bmp, $nw, $nh; $out.Save($env:EUV_VISION_OUT_JPG, [System.Drawing.Imaging.ImageFormat]::Jpeg); $pMax = 240; $ps = [Math]::Min(1.0, [Math]::Min($pMax / [double]$bmp.Width, $pMax / [double]$bmp.Height)); $pw = [Math]::Max(1, [int][Math]::Round($bmp.Width * $ps)); $ph = [Math]::Max(1, [int][Math]::Round($bmp.Height * $ps)); $prev = New-Object System.Drawing.Bitmap $bmp, $pw, $ph; $prev.Save($env:EUV_VISION_OUT_BMP, [System.Drawing.Imaging.ImageFormat]::Bmp); $prev.Dispose(); $out.Dispose(); $bmp.Dispose()";

/// Environment variable passing the JPEG output path to Windows PowerShell screen capture.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ENV_VISION_OUT_JPG: &str = "EUV_VISION_OUT_JPG";

/// Environment variable passing the BMP preview output path to Windows PowerShell screen capture.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ENV_VISION_OUT_BMP: &str = "EUV_VISION_OUT_BMP";

/// Windows DirectShow video input prefix `"video="`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ARG_FFMPEG_VIDEO_PREFIX: &str = "video=";

/// `ffmpeg` pixel format flag `"-pixel_format"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_PIXEL_FORMAT: &str = "-pixel_format";

/// `ffmpeg` AVFoundation fallback pixel format `"uyvy422"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_UYVY422: &str = "uyvy422";

/// `ffmpeg` fallback pixel format `"nv12"`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ARG_FFMPEG_NV12: &str = "nv12";

/// Loose keyword `"screen"` for parsing [`VisionCaptureSource`].
pub(crate) const VISION_SOURCE_KW_SCREEN: &str = "screen";

/// Loose keyword `"display"` for parsing [`VisionCaptureSource`].
pub(crate) const VISION_SOURCE_KW_DISPLAY: &str = "display";

/// Loose keyword `"desktop"` for parsing [`VisionCaptureSource`].
pub(crate) const VISION_SOURCE_KW_DESKTOP: &str = "desktop";

/// Loose keyword `"camera"` for parsing [`VisionCaptureSource`].
pub(crate) const VISION_SOURCE_KW_CAMERA: &str = "camera";

/// Loose keyword `"webcam"` for parsing [`VisionCaptureSource`].
pub(crate) const VISION_SOURCE_KW_WEBCAM: &str = "webcam";
