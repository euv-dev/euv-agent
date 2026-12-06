/// Fenced code block tag identifying a native `euv-ui` dynamic AI UI block.
pub const FENCE_TAG_EUV_UI: &str = "euv-ui";

/// Alternate fenced code block tag recognized for dynamic AI UI blocks.
pub const FENCE_TAG_UI_COMPONENT: &str = "ui-component";

/// Alternate JSON-typed fenced tag recognized for dynamic AI UI blocks.
pub const FENCE_TAG_JSON_UI: &str = "json:ui";

/// Standard triple-backtick Markdown fence prefix.
pub const MARKDOWN_FENCE_PREFIX: &str = "```";

/// Error returned when an `ActionPanel` declares more than one primary button (violating euv-ui-standards).
pub const ERR_MULTI_PRIMARY_ACTION: &str =
    "action panel may contain at most one primary button per euv-ui standards";

/// Error returned when a `Questionnaire` has an empty prompt or fewer than two selectable options.
pub const ERR_INVALID_QUESTIONNAIRE: &str =
    "questionnaire requires a non-empty prompt and at least two options";

/// Error returned when a `ProgressCard` specifies a non-finite or out-of-range progress value.
pub const ERR_INVALID_PROGRESS_RANGE: &str = "progress value must be finite and within 0.0..=1.0";

/// Error returned when an `ExecutionTrace` span carries out-of-range normalized fractions.
pub const ERR_INVALID_TRACE_SPAN: &str =
    "trace span offset_frac and width_frac must be within 0.0..=1.0";
