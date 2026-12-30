/// Interactive approval prompt choice keyword for approving once.
pub(crate) const CHOICE_APPROVE_SHORT: &str = "a";

/// Long keyword for approving once.
pub(crate) const CHOICE_APPROVE_LONG: &str = "approve";

/// Interactive approval prompt choice keyword for one-shot sandbox bypass.
pub(crate) const CHOICE_BYPASS_SHORT: &str = "b";

/// Medium keyword for one-shot sandbox bypass.
pub(crate) const CHOICE_BYPASS_MED: &str = "bypass";

/// Long keyword for one-shot sandbox bypass.
pub(crate) const CHOICE_BYPASS_LONG: &str = "bypass-sandbox";

/// Interactive approval prompt choice keyword for denying execution.
pub(crate) const CHOICE_DENY_SHORT: &str = "d";

/// Long keyword for denying execution.
pub(crate) const CHOICE_DENY_LONG: &str = "deny";

/// Alternate single-letter keyword for denying execution.
pub(crate) const CHOICE_DENY_NO_SHORT: &str = "n";

/// Alternate word for denying execution.
pub(crate) const CHOICE_DENY_NO_LONG: &str = "no";

/// Interactive approval prompt choice keyword for elevating the thread to YOLO mode.
pub(crate) const CHOICE_YOLO_SHORT: &str = "y";

/// Long keyword for elevating the thread to YOLO mode.
pub(crate) const CHOICE_YOLO_LONG: &str = "yolo";

/// Interactive approval prompt choice keyword for inspecting the full approval JSON.
pub(crate) const CHOICE_INSPECT_SHORT: &str = "i";

/// Long keyword for inspecting the full approval JSON.
pub(crate) const CHOICE_INSPECT_LONG: &str = "inspect";

/// Prompt string displayed when awaiting an interactive approval decision.
pub(crate) const APPROVAL_PROMPT_LABEL: &str =
    "[a]pprove / [b]ypass-sandbox / [d]eny / [y]olo / [i]nspect > ";

/// Hint shown when an unrecognized approval choice is entered.
pub(crate) const APPROVAL_INVALID_HINT: &str = "Unrecognized choice. Enter a, b, d, y, or i.";

/// ANSI bold yellow escape sequence for interactive approval headers.
pub(crate) const PROMPT_ANSI_YELLOW: &str = "\x1b[1;33m";

/// ANSI reset escape sequence.
pub(crate) const PROMPT_ANSI_RESET: &str = "\x1b[0m";

/// Header line emitted when displaying slash command prefix completions.
pub(crate) const SLASH_COMPLETION_HEADER: &str = "Matching slash commands:";

/// Message emitted when no slash commands match the queried prefix.
pub(crate) const SLASH_COMPLETION_NONE: &str = "No matching slash commands found.";

/// Diagnostic prefix when reading standard input fails.
pub(crate) const ERR_READ_STDIN_FAILED: &str = "failed to read standard input";

/// Diagnostic prefix when writing to terminal output fails.
pub(crate) const ERR_WRITE_PROMPT_FAILED: &str = "failed to write interactive prompt";

/// Diagnostic prefix when serializing an approval descriptor to JSON fails.
pub(crate) const ERR_SERIALIZE_APPROVAL_FAILED: &str = "failed to serialize approval payload";
