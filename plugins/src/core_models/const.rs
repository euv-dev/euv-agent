/// Overlay modal view identifier contributed by `core.models`.
pub const VIEW_ID_CORE_MODELS_MODAL: &str = "core.models.modal";

/// Header widget view identifier contributed by `core.models`.
pub const VIEW_ID_CORE_MODELS_HEADER: &str = "core.models.header";

pub(crate) const CORE_MODELS_NAME: &str = "Models & Providers";

pub(crate) const CORE_MODELS_DESC: &str = "Multi-provider LLM streaming engine (OpenAI Chat/Responses, Anthropic, Gemini) and model configuration.";

pub(crate) const CORE_MODELS_ICON: &str = "cpu";

pub(crate) const CORE_MODELS_MODAL_TITLE: &str = "Models & Providers";

pub(crate) const CORE_MODELS_HEADER_TITLE: &str = "Model Picker";

pub(crate) const CMD_MODEL: &str = "/model";

pub(crate) const CMD_MODEL_USAGE: &str = "/model [provider/model]";

pub(crate) const CMD_MODEL_DESC: &str = "Select or inspect the active LLM model profile.";

pub(crate) const CMD_MODELS: &str = "/models";

pub(crate) const CMD_MODELS_USAGE: &str = "/models";

pub(crate) const CMD_MODELS_DESC: &str = "Open the multi-provider Models configuration modal.";

pub(crate) const CMD_EFFORT: &str = "/effort";

pub(crate) const CMD_EFFORT_USAGE: &str = "/effort <low|medium|high>";

pub(crate) const CMD_EFFORT_DESC: &str = "Adjust reasoning effort for supported LLM models.";

pub(crate) const CMD_HARNESS: &str = "/harness";

pub(crate) const CMD_HARNESS_USAGE: &str = "/harness <native|claude|codex|gemini|agy|opencode>";

pub(crate) const CMD_HARNESS_DESC: &str = "Switch the active agent execution harness.";

pub(crate) const MODELS_PROVIDERS_SUMMARY: &str =
    "OpenAI Chat, OpenAI Responses, Anthropic Messages, Gemini Stream";

pub(crate) const KEY_PROVIDERS: &str = "Supported Providers";

pub(crate) const KEY_SELECTION: &str = "Selection";

pub(crate) const VALUE_CURRENT_ACTIVE: &str = "Active profile";

pub(crate) const CALLOUT_MODELS_TITLE: &str = "Multi-Provider LLM Engine";

pub(crate) const CALLOUT_EFFORT_TITLE: &str = "Reasoning Effort";

pub(crate) const CALLOUT_HARNESS_TITLE: &str = "Agent Harness";

pub(crate) const DEFAULT_EFFORT_LEVEL: &str = "medium";

pub(crate) const DEFAULT_HARNESS_LABEL: &str = "native";
