/// Header title displayed on the custom GPU Voice Call screen.
pub const VCALL_TITLE: &str = "Voice Call";

/// Accessible label for the root custom GPU Voice Call overlay container.
pub const VCALL_OVERLAY_A11Y: &str = "Real-time open-source AI voice call";

/// Caption heading for live user speech-to-text transcripts.
pub const VCALL_CAPTION_YOU: &str = "You · STT";

/// Caption heading for live streaming AI text-to-speech output.
pub const VCALL_CAPTION_AI: &str = "AI · Streaming TTS";

/// Placeholder shown while waiting for the user to speak.
pub const VCALL_EMPTY_YOU: &str = "Speak naturally — open-source local STT is listening...";

/// Placeholder shown before the assistant begins streaming a spoken reply.
pub const VCALL_EMPTY_AI: &str = "Streaming response will appear and play here in real time.";

/// Primary CTA label downloading missing open-source local STT/TTS weights.
pub const VCALL_BTN_DOWNLOAD_MODELS: &str = "Download Open-Source Models";

/// Circular control label muting the local microphone.
pub const VCALL_BTN_MUTE: &str = "Mute";

/// Circular control label unmuting the local microphone.
pub const VCALL_BTN_UNMUTE: &str = "Unmute";

/// Circular control label immediately sending/flushing the active utterance to STT.
pub const VCALL_BTN_FLUSH: &str = "Send Speech";

/// Circular control label interrupting active AI speech playback (barge-in).
pub const VCALL_BTN_INTERRUPT: &str = "Interrupt";

/// Bold destructive button label ending the active voice call.
pub const VCALL_BTN_END_CALL: &str = "End Call";

/// Toggle pill label for automatic full-duplex voice barge-in.
pub const VCALL_BTN_BARGE_IN: &str = "Auto Barge-In";

/// Toggle pill label for pure-Rust instant acoustic earcon chimes.
pub const VCALL_BTN_EARCON: &str = "Chime";

/// Accessible label for toggling microphone mute.
pub(crate) const VCALL_A11Y_MUTE: &str = "Toggle microphone mute";

/// Accessible label for manually flushing speech audio to local STT.
pub(crate) const VCALL_A11Y_FLUSH: &str = "Send captured speech to model";

/// Accessible label for interrupting streaming AI speech playback.
pub(crate) const VCALL_A11Y_INTERRUPT: &str = "Interrupt AI speech playback";

/// Accessible label for ending the active voice call.
pub(crate) const VCALL_A11Y_END_CALL: &str = "End active voice call";

/// Accessible label for selecting Turbo (280ms) VAD endpointing mode.
pub(crate) const VCALL_A11Y_ENDPOINT_TURBO: &str = "Set Turbo 280ms voice endpointing";

/// Accessible label for selecting Balanced (420ms) VAD endpointing mode.
pub(crate) const VCALL_A11Y_ENDPOINT_BALANCED: &str = "Set Balanced 420ms voice endpointing";

/// Accessible label for selecting Relaxed (700ms) VAD endpointing mode.
pub(crate) const VCALL_A11Y_ENDPOINT_RELAXED: &str = "Set Relaxed 700ms voice endpointing";

/// Accessible label for toggling automatic full-duplex voice barge-in.
pub(crate) const VCALL_A11Y_BARGE_IN: &str = "Toggle automatic voice barge-in interruption";

/// Accessible label for toggling instant acoustic feedback earcon chimes.
pub(crate) const VCALL_A11Y_EARCON: &str = "Toggle instant voice earcon chimes";

/// Banner heading shown when local open-source STT/TTS weights are not yet downloaded.
pub(crate) const VCALL_MODELS_BANNER_TITLE: &str = "Local Open-Source Models Needed";

/// Micro-badge suffix showing queued TTS sentences in the streaming pipeline.
pub(crate) const VCALL_QUEUE_SUFFIX: &str = "queued";

/// Live speculative interim STT badge label shown while the user is still speaking.
pub(crate) const VCALL_LIVE_INTERIM_BADGE: &str = "Live";

/// Placeholder dash rendered in the Latency Telemetry HUD before the first completed turn.
pub(crate) const VCALL_HUD_DASH: &str = "--";

/// Micro-badge prefix showing RAM LRU phrase cache hits.
pub(crate) const VCALL_HUD_CACHE_PREFIX: &str = "Cache";

/// GPU voice orb and waveform canvas width in logical pixels.
pub(crate) const VCALL_CANVAS_WIDTH_PX: f32 = 340.0;

/// GPU voice orb and waveform canvas height in logical pixels.
pub(crate) const VCALL_CANVAS_HEIGHT_PX: f32 = 212.0;

/// Maximum width of the centered Voice Call card surface in logical pixels.
pub(crate) const VCALL_CARD_MAX_WIDTH_PX: f32 = 560.0;

/// Height of tactile circular/pill Voice Call control buttons in logical pixels.
pub(crate) const VCALL_CTRL_BTN_HEIGHT_PX: f32 = 40.0;

/// Height of compact endpointing and low-latency toggle pills in logical pixels.
pub(crate) const VCALL_CHIP_BTN_HEIGHT_PX: f32 = 28.0;
