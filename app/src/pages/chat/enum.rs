/// Visual tone variants for unified composer toolbar action chips.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ComposerChipTone {
    /// Default idle surface tone (`card` background, `border` stroke, `foreground` label and icon).
    #[default]
    Neutral,
    /// Solid primary emphasis for active recording or speech playback states.
    PrimaryActive,
    /// Subtle warning tint for active `Send: Interrupt` dispatch mode.
    WarningActive,
    /// Subtle primary tint for clearable queued prompt counters.
    AccentQueue,
}
