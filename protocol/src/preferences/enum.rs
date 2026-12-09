use super::*;

/// Visual spacing and control density preset applied across workspace panels.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    /// Dense layout maximizing visible rows and compact padding.
    Compact,
    /// Balanced default spacing tuned for everyday desktop and mobile use.
    #[default]
    Comfortable,
    /// Generous editorial breathing room across cards and chat turns.
    Spacious,
}

/// Corner radius geometry preset overriding surface roundness cleanly.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum CornerRadiusPreset {
    /// Crisp low-radius geometry (`2px..6px`).
    Sharp,
    /// Balanced standard radius matching each `euv-ui` design scheme.
    #[default]
    Balanced,
    /// Soft generous pill-leaning geometry (`8px..20px`).
    Rounded,
}

/// Global typography scale preset for accessible readability.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum FontScalePreset {
    /// Compact `90%` typography scale.
    Scale90,
    /// Standard `100%` typography scale.
    #[default]
    Scale100,
    /// Enlarged `110%` typography scale.
    Scale110,
}

/// Reading lane maximum width preset for conversation threads and cards.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ReadingLaneWidth {
    /// Focused narrow reading column (`720px`).
    Narrow,
    /// Balanced standard reading column (`840px`).
    #[default]
    Standard,
    /// Wide reading column (`1040px`) suited for ultrawide monitors.
    Wide,
    /// Full available center stage width (`100%`).
    Full,
}

/// Scheduling policy applied when the user submits a prompt while an LLM turn is already streaming.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SendDispatchMode {
    /// Enqueues the incoming prompt FIFO and dispatches it automatically after the active turn finishes cleanly.
    #[default]
    Queue,
    /// Cancels the active streaming turn immediately, preserves any partial assistant output, and dispatches the new prompt.
    Interrupt,
}

/// Supported user interface localization language preference with automatic OS system detection.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AppLocale {
    /// Automatically detects and tracks the host operating system language on startup.
    #[default]
    Auto,
    /// English (`en`).
    En,
    /// Simplified Chinese (`zh-CN`).
    ZhCn,
    /// Traditional Chinese (`zh-TW`).
    ZhTw,
    /// Japanese (`ja`).
    Ja,
    /// Korean (`ko`).
    Ko,
    /// Spanish (`es`).
    Es,
    /// French (`fr`).
    Fr,
    /// German (`de`).
    De,
    /// Portuguese (`pt`).
    Pt,
    /// Russian (`ru`).
    Ru,
    /// Arabic (`ar`).
    Ar,
}

/// Controls how much intermediate agent execution detail is shown in the Chat timeline.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ChatOutputLevel {
    /// Displays only AI replies and interactive UI blocks while preserving pending approval prompts.
    AiOnly,
    /// Displays AI replies plus collapsible tool, command, MCP, and vision call cards without reasoning traces.
    ToolCalls,
    /// Displays complete agent execution including reasoning traces, tool call cards, and message token telemetry.
    #[default]
    FullProcess,
}
