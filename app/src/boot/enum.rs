use super::*;

/// Non-reentrant browser DOM or lifecycle event buffered when `WEB_AGENT_RUNTIME` is mutably borrowed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) enum WebAgentDeferredEvent {
    /// Deferred browser pointer press event.
    PointerDown(PointerEvent),
    /// Deferred browser pointer release event.
    PointerUp(PointerEvent),
    /// Deferred browser pointer cancellation (`0` cancels all contacts).
    PointerCancel(u64),
    /// Deferred browser key-down event with optional printable text emission metadata.
    KeyDown {
        /// DOM `KeyboardEvent.key` string.
        key: String,
        /// DOM physical `KeyboardEvent.code` string.
        code: String,
        /// Active keyboard modifiers.
        mods: Modifiers,
        /// Whether this event is an OS auto-repeat.
        repeat: bool,
        /// Whether the hidden IME proxy input was active at dispatch time.
        ime_active: bool,
    },
    /// Deferred browser key-up event.
    KeyUp {
        /// DOM `KeyboardEvent.key` string.
        key: String,
        /// DOM physical `KeyboardEvent.code` string.
        code: String,
        /// Active keyboard modifiers.
        mods: Modifiers,
    },
    /// Deferred committed text input payload.
    TextInput(String),
    /// Deferred browser IME lifecycle or pre-edit event.
    Ime(ImeEvent),
    /// Deferred cross-platform browser lifecycle or environment system event.
    System(SystemEvent),
    /// Deferred web font load completion triggering a full scene relayout.
    FontsReady,
    /// Deferred browser safe-area inset synchronization request.
    SafeAreaSync,
}
