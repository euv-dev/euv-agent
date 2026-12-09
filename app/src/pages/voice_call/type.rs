use super::*;

/// Callback invoked by voice call overlay control buttons.
pub type VoiceCallActionHandler = Rc<dyn Fn(&UiEvent)>;

/// Ordered five-action handler tuple `(minimize, speaker, end, mute, download)` for [`VoiceCallOverlay`].
pub type VoiceCallActionHandlers = (
    VoiceCallActionHandler,
    VoiceCallActionHandler,
    VoiceCallActionHandler,
    VoiceCallActionHandler,
    VoiceCallActionHandler,
);
