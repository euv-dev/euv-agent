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

/// Accessible label for toggling microphone mute.
pub(crate) const VCALL_A11Y_MUTE: &str = "Toggle microphone mute";

/// Accessible label for manually flushing speech audio to local STT.
pub(crate) const VCALL_A11Y_FLUSH: &str = "Send captured speech to model";

/// Accessible label for interrupting streaming AI speech playback.
pub(crate) const VCALL_A11Y_INTERRUPT: &str = "Interrupt AI speech playback";

/// Accessible label for ending the active voice call.
pub(crate) const VCALL_A11Y_END_CALL: &str = "End active voice call";

/// Banner heading shown when local open-source STT/TTS weights are not yet downloaded.
pub(crate) const VCALL_MODELS_BANNER_TITLE: &str = "Local Open-Source Models Needed";

/// Micro-badge suffix showing queued TTS sentences in the streaming pipeline.
pub(crate) const VCALL_QUEUE_SUFFIX: &str = "queued";

/// GPU voice orb and waveform canvas width in logical pixels.
pub(crate) const VCALL_CANVAS_WIDTH_PX: f32 = 340.0;

/// GPU voice orb and waveform canvas height in logical pixels.
pub(crate) const VCALL_CANVAS_HEIGHT_PX: f32 = 224.0;

/// Maximum width of the centered Voice Call card surface in logical pixels.
pub(crate) const VCALL_CARD_MAX_WIDTH_PX: f32 = 540.0;

/// Height of tactile circular/pill Voice Call control buttons in logical pixels.
pub(crate) const VCALL_CTRL_BTN_HEIGHT_PX: f32 = 40.0;
