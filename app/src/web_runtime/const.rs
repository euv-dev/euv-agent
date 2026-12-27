/// Virtual persistent home identifier used for non-headless WebAssembly browser sessions backed by `localStorage`.
pub const WEB_STORAGE_HOME_DIR: &str = "web-local-storage";

/// Maximum longest-edge pixel dimension for browser camera and screen-share vision captures.
pub const WEB_VISION_MAX_CAPTURE_EDGE_PX: u32 = 1280;

/// Diagnostic returned when browser `window()` is unavailable.
#[cfg(target_arch = "wasm32")]
pub const ERR_WEB_NO_WINDOW: &str = "Browser window object is unavailable.";

/// Guidance message emitted when a synchronous background schedule executor runs inside a Web browser tab.
#[cfg(target_arch = "wasm32")]
pub const MSG_WEB_SCHEDULE_DIRECT_HINT: &str = "Run scheduled prompts directly in Web Chat or pair with a local euv-agent PC for background execution";

/// Browser `localStorage` key persisting the unified [`ClientConfigBundle`] (model profiles, preferences, voice, peer, plugins, schedules, subagents).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STORAGE_KEY_CONFIG: &str = "euv_agent_config_v1";

/// Browser `localStorage` key persisting the local [`SecretVaultStore`] so saved provider API keys and tokens survive reloads.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STORAGE_KEY_SECRETS: &str = "euv_agent_secrets_v1";

/// Browser `localStorage` key persisting the [`PersistedThreadsBundle`] conversation history.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STORAGE_KEY_THREADS: &str = "euv_agent_threads_v1";

/// Browser `localStorage` key persisting the [`PairedPcStore`] paired PC profiles.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STORAGE_KEY_PAIRED_PCS: &str = "euv_agent_paired_pcs_v1";

/// Browser `localStorage` key persisting the [`ColdStartRecoveryBundle`] interrupted tasks and terminal checkpoints.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STORAGE_KEY_COLD_START_RECOVERY: &str = "euv_agent_cold_start_recovery_v1";

/// Browser `localStorage` key persisting the [`SignalNetworkStore`] distributed signaling memberships.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STORAGE_KEY_SIGNAL_NETWORKS: &str = "euv_agent_signal_networks_v1";

/// Diagnostic returned when a browser `WebSocket` session cannot be opened.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SIGNAL_ERR_CONNECT_FAILED: &str = "Failed to open browser signaling WebSocket";

/// Diagnostic returned when attempting to send a signaling frame while disconnected in the browser.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SIGNAL_ERR_NOT_OPEN: &str = "Browser signaling WebSocket is not open.";

/// Diagnostic emitted when a browser signaling WebSocket encounters a transport error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SIGNAL_ERR_SOCKET: &str = "Signaling WebSocket transport error.";

/// Status caption emitted when the browser signaling WebSocket closes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SIGNAL_CLOSED_NOTICE: &str = "Signaling WebSocket closed.";

/// MIME content type assigned to Markdown browser download blobs.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_EXPORT_MIME_MD: &str = "text/markdown;charset=utf-8";

/// MIME content type assigned to JSON browser download blobs.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_EXPORT_MIME_JSON: &str = "application/json;charset=utf-8";

/// File extension for Markdown transcript downloads.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_EXPORT_EXT_MD: &str = "md";

/// File extension for JSON transcript downloads.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_EXPORT_EXT_JSON: &str = "json";

/// Fallback thread slug used when sanitizing an empty or invalid thread identifier for export filenames.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_EXPORT_FALLBACK_SLUG: &str = "session";

/// MIME prefix matching browser image attachments encoded as base64 multimodal blocks.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MIME_PREFIX_IMAGE: &str = "image/";

/// Default MIME type assigned to plain-text and source-code browser file attachments.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_ATTACHMENT_MIME_TEXT_PLAIN: &str = "text/plain";

/// Default MIME type assigned to JPEG vision captures encoded from HTML5 `<canvas>`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MIME_IMAGE_JPEG: &str = "image/jpeg";

/// Default MIME type assigned to PNG image attachments inferred by filename extension.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MIME_IMAGE_PNG: &str = "image/png";

/// Default MIME type assigned to WebP image attachments inferred by filename extension.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MIME_IMAGE_WEBP: &str = "image/webp";

/// Default MIME type assigned to GIF image attachments inferred by filename extension.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MIME_IMAGE_GIF: &str = "image/gif";

/// Default MIME type assigned to unrecognized binary browser attachments.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MIME_OCTET_STREAM: &str = "application/octet-stream";

/// Lowercase image file extensions inferred when browser `File.type` is empty.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_IMAGE_EXT_JPEG: &str = "jpeg";

/// Lowercase WebP image extension inferred when browser `File.type` is empty.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_IMAGE_EXT_WEBP: &str = "webp";

/// JavaScript property name for `video.srcObject`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_SRC_OBJECT: &str = "srcObject";

/// JavaScript property name for `video.playsInline`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_PLAYS_INLINE: &str = "playsInline";

/// JavaScript method name invoked on `MediaDevices::getUserMedia` constraint objects.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_IDEAL: &str = "ideal";

/// JavaScript method name invoked on Web Speech `SpeechRecognition` instances to start listening.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SR_METHOD_START: &str = "start";

/// MIME prefix matching browser image attachments encoded as base64 multimodal blocks.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_EXPORT_PREFIX: &str = "euv-agent-";

/// Maximum text attachment excerpt length (64 KiB) inlined into outgoing Web prompts.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MAX_TEXT_ATTACHMENT_CHARS: usize = 65_536;

/// Maximum binary file attachment byte size (12 MiB) accepted from the browser file picker.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_MAX_ATTACHMENT_BYTES: usize = 12 * 1024 * 1024;

/// HTTP method string for GET browser `fetch()` requests.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_HTTP_GET: &str = "GET";

/// HTTP method string for POST browser `fetch()` requests.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_HTTP_POST: &str = "POST";

/// Lowercase HTTP response header name inspected for SSE content type.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_HEADER_CONTENT_TYPE_LOWER: &str = "content-type";

/// Lowercase MIME substring identifying Server-Sent Events streams.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MIME_EVENT_STREAM_LOWER: &str = "text/event-stream";

/// DOM tag name for hidden anchor download links.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TAG_ANCHOR: &str = "a";

/// DOM tag name for hidden file picker input elements.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TAG_INPUT: &str = "input";

/// DOM tag name for hidden media capture video elements.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TAG_VIDEO: &str = "video";

/// DOM tag name for offscreen capture canvas elements.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TAG_CANVAS: &str = "canvas";

/// Input type value for browser file selection dialogs.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_INPUT_TYPE_FILE: &str = "file";

/// DOM event name fired when a file picker selection changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_INPUT_CHANGE: &str = "change";

/// DOM event name fired when `FileReader` finishes loading a file.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_LOADEND: &str = "loadend";

/// DOM event name fired when `<video>` metadata dimensions are ready.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_LOADEDMETADATA: &str = "loadedmetadata";

/// Canvas 2D context identifier passed to `HTMLCanvasElement::getContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CANVAS_CTX_2D: &str = "2d";

/// JavaScript property name for `ReadableStreamDefaultReader::read()` completion flag.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DONE: &str = "done";

/// JavaScript property name for `ReadableStreamDefaultReader::read()` chunk value.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_VALUE_CHUNK: &str = "value";

/// JavaScript property name for `getUserMedia` `facingMode` constraint.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_FACING_MODE: &str = "facingMode";

/// JavaScript property name for `getDisplayMedia` video constraint.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_VIDEO: &str = "video";

/// JavaScript property name for `getDisplayMedia` audio constraint.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_AUDIO: &str = "audio";

/// Browser `facingMode` value selecting the front/selfie camera lens.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FACING_USER: &str = "user";

/// Browser `facingMode` value selecting the rear/environment camera lens.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FACING_ENVIRONMENT: &str = "environment";

/// JavaScript `Error` / `DOMException` property name for human-readable error messages.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_MESSAGE: &str = "message";

/// JavaScript `Error` property name for error type names.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_NAME: &str = "name";

/// JavaScript method name invoked on `MediaDevices` to start browser screen sharing.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_GET_DISPLAY_MEDIA: &str = "getDisplayMedia";

/// JavaScript attribute name hiding temporary browser DOM nodes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ATTR_STYLE: &str = "style";

/// Inline CSS hiding temporary file-picker and download DOM elements.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STYLE_HIDDEN: &str = "display:none";

/// Data URI prefix expected from `HTMLCanvasElement::toDataURL("image/jpeg")`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DATA_URI_BASE64_MARKER: &str = ";base64,";

/// Tool source label recorded for client-side `render_euv_ui` invocations on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CALL_SOURCE_CLIENT: &str = "web-client";

/// Error code emitted when a non-web tool is requested during direct browser LLM execution.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_CODE_TOOL_UNSUPPORTED: &str = "web_tool_unavailable";

/// JPEG encoding quality passed to `HTMLCanvasElement::toDataURL` for Web live vision frames.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_VISION_JPEG_QUALITY: f64 = 0.82;

/// OpenAI-compatible audio speech endpoint path appended to the resolved base URL on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_SPEECH_PATH: &str = "/audio/speech";

/// HTTP header name carrying the bearer API token for cloud TTS requests.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_HEADER_AUTHORIZATION: &str = "Authorization";

/// HTTP header name declaring JSON payloads for cloud TTS requests.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_HEADER_CONTENT_TYPE: &str = "Content-Type";

/// MIME type header value for JSON cloud TTS request bodies.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CONTENT_TYPE_JSON: &str = "application/json";

/// FFT window size used by Web Audio `AnalyserNode` for low-latency 60fps orb metering.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_ANALYSER_FFT_SIZE: u32 = 256;

/// Temporal smoothing constant applied to Web Audio `AnalyserNode` frequency bins.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_ANALYSER_SMOOTHING: f64 = 0.72;

/// Minimum elapsed milliseconds before polling `speechSynthesis.speaking()` to auto-clear missed browser `onend` events.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_SYNTH_GRACE_MS: f64 = 1_500.0;

/// Browser locale tag selected for CJK utterances when matching `SpeechSynthesisVoice`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_LANG_ZH_CN: &str = "zh-CN";

/// Browser locale tag selected for Latin/English utterances when matching `SpeechSynthesisVoice`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_LANG_EN_US: &str = "en-US";

/// Lowercase locale prefix matching Chinese browser speech voices.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_PREFIX_ZH: &str = "zh";

/// Lowercase locale prefix matching English browser speech voices.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_PREFIX_EN: &str = "en";

/// Eight log-spaced frequency bin ranges `[start, end)` inside a 128-bin `AnalyserNode` spectrum.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_BAND_RANGES: [(usize, usize); 8] = [
    (1, 2),
    (2, 4),
    (4, 7),
    (7, 12),
    (12, 20),
    (20, 34),
    (34, 58),
    (58, 104),
];

/// Relative formant weights across 8 bands for smooth synthetic browser `speechSynthesis` cadence metering.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_CADENCE_BAND_WEIGHTS: [f32; 8] =
    [0.52, 0.88, 1.00, 0.94, 0.78, 0.62, 0.48, 0.34];

/// JavaScript property name reading `SpeechSynthesisErrorEvent.error`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_ERROR: &str = "error";

/// Browser `SpeechSynthesisErrorEvent.error` value emitted on normal `cancel()`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_ERR_CANCELED: &str = "canceled";

/// Browser `SpeechSynthesisErrorEvent.error` value emitted on normal speech interruption.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TTS_ERR_INTERRUPTED: &str = "interrupted";

/// Sample rate in Hz for the 1-sample silent unlock `AudioBuffer` played on first user gesture.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_UNLOCK_SAMPLE_RATE: f32 = 22_050.0;

/// DOM gesture event names that unlock browser Web Audio and Web Speech on first interaction.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_UNLOCK_EVENTS: [&str; 3] = ["pointerdown", "touchstart", "keydown"];

/// Maximum consecutive transient `SpeechRecognition` errors before stopping automatic restart loops.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STT_MAX_CONSECUTIVE_ERRORS: u32 = 4;

/// Browser audio track constraint enabling hardware/browser acoustic echo cancellation.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_CONSTRAINT_AEC: &str = "echoCancellation";

/// Browser audio track constraint enabling background noise suppression.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_CONSTRAINT_NS: &str = "noiseSuppression";

/// Browser audio track constraint enabling automatic microphone gain control.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_CONSTRAINT_AGC: &str = "autoGainControl";

/// `SpeechRecognitionErrorEvent.error` value indicating the selected locale is unsupported.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SR_ERR_LANG_UNSUPPORTED: &str = "language-not-supported";

/// Maximum response body size in bytes accepted by WebAssembly dynamic UI `http_fetch`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DYNAMIC_FETCH_MAX_BYTES: usize = 131_072;

/// HTTP GET method verb used by WebAssembly dynamic UI `http_fetch`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DYNAMIC_FETCH_METHOD_GET: &str = "GET";

/// JavaScript property name reading `navigator.clipboard`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_CLIPBOARD: &str = "clipboard";

/// JavaScript method name invoking `navigator.clipboard.writeText(...)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_WRITE_TEXT: &str = "writeText";

/// DOM tag name for offscreen `<textarea>` clipboard fallback elements.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TAG_TEXTAREA: &str = "textarea";

/// DOM attribute name marking fallback clipboard textareas read-only.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ATTR_READONLY: &str = "readonly";

/// Inline CSS positioning fallback clipboard textareas offscreen without layout shift.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_STYLE_OFFSCREEN_COPY: &str =
    "position:fixed;top:-9999px;left:-9999px;opacity:0;";

/// JavaScript method name selecting fallback `<textarea>` text prior to copying.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_SELECT: &str = "select";

/// JavaScript method name invoking legacy `document.execCommand(...)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_EXEC_COMMAND: &str = "execCommand";

/// Legacy `document.execCommand` verb for copying selected text.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CMD_COPY: &str = "copy";

/// Legacy Safari prefixed `window.webkitAudioContext` constructor property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_WEBKIT_AUDIO_CONTEXT: &str = "webkitAudioContext";

/// JavaScript method name invoking `AudioContext.decodeAudioData(...)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_DECODE_AUDIO_DATA: &str = "decodeAudioData";

/// JavaScript method name attaching fulfillment and rejection handlers to a `Promise`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_THEN: &str = "then";

/// Diagnostic returned when `AudioContext.decodeAudioData` is unavailable on the host browser.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_DECODE_AUDIO_UNSUPPORTED: &str = "Web Audio decodeAudioData unavailable";

/// Browser `CacheStorage` bucket name storing offline Cohere Transcribe 2.0 Nano GGUF weights.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_CACHE_NAME: &str = "euv-agent-cohere-stt-v1";

/// Relative bundled static directory probed before remote Hugging Face download on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_BUNDLED_PREFIX: &str = "./models/voice/";

/// Lowercase HTTP response header name carrying total byte length for streaming download progress.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_HEADER_CONTENT_LENGTH: &str = "content-length";

/// Four-byte GGUF checkpoint header magic verified before caching or loading Cohere weights on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_GGUF_MAGIC: [u8; 4] = *b"GGUF";

/// Target sample rate in Hz expected by `CohereTranscribeModel::transcribe_wasm_cached_pcm`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_SAMPLE_RATE_HZ: u32 = 16_000;

/// JavaScript property name accessing `window.caches` (`CacheStorage`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_CACHES: &str = "caches";

/// JavaScript method name `caches.open(name)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_OPEN: &str = "open";

/// JavaScript method name `cache.match(key)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_MATCH: &str = "match";

/// JavaScript method name `cache.put(key, response)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_PUT: &str = "put";

/// JavaScript constructor name `Response` used when persisting bytes into browser `CacheStorage`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_RESPONSE: &str = "Response";

/// JavaScript constructor name `MediaRecorder` for browser microphone capture.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_MEDIA_RECORDER: &str = "MediaRecorder";

/// JavaScript event property `MediaRecorder.ondataavailable`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_ONDATA: &str = "ondataavailable";

/// JavaScript event property `MediaRecorder.onstop`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_ONSTOP: &str = "onstop";

/// JavaScript property `BlobEvent.data`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_DATA: &str = "data";

/// JavaScript method name `MediaRecorder.start()`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_START: &str = "start";

/// JavaScript method name `MediaRecorder.stop()`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_STOP: &str = "stop";

/// JavaScript method name `Blob.arrayBuffer()`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROP_ARRAY_BUFFER: &str = "arrayBuffer";

/// Diagnostic returned when a downloaded browser voice checkpoint does not start with `GGUF`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_ERR_INVALID_GGUF: &str =
    "Downloaded asset is not a valid Cohere GGUF checkpoint";

/// Diagnostic returned when the browser lacks `MediaRecorder` support for offline dictation.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_ERR_NO_RECORDER: &str = "Browser MediaRecorder API is unavailable";

/// Diagnostic returned when a browser microphone dictation clip produced zero audio bytes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_ERR_EMPTY_AUDIO: &str = "Recorded audio clip was empty";

/// Notice displayed when browser dictation begins before Cohere weights are cached locally.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_NOTICE_DOWNLOADING: &str =
    "Downloading built-in Cohere Transcribe 2.0 Nano model into browser cache…";

/// Progress stage text emitted while parsing cached Cohere GGUF tensors inside WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COHERE_PROGRESS_LOADING: &str = "Loading Cohere GGUF into WebAssembly…";
