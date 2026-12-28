/// Fallback title shown when a dynamic plugin view cannot be resolved.
pub const PUI_FALLBACK_TITLE: &str = "Plugin View";

/// Badge label shown on first-party built-in plugin views.
pub const PUI_BADGE_BUILTIN: &str = "Built-in";

/// Badge label shown on dynamically imported external plugin views.
pub const PUI_BADGE_IMPORTED: &str = "Imported";

/// Action button label hot-reloading an external dynamic plugin in place.
pub const PUI_BTN_RELOAD: &str = "Reload";

/// Section heading for clickable quick slash commands contributed by a dynamic plugin.
pub const PUI_SEC_COMMANDS: &str = "Quick Commands";

/// Section heading for live dynamic UI cards emitted by a plugin.
pub const PUI_SEC_OUTPUTS: &str = "Live Plugin Canvas";

/// Hint caption shown before a plugin view has emitted any custom blocks.
pub const PUI_EMPTY_HINT: &str =
    "Run an action above or invoke this plugin from Chat to populate live output.";

/// Memory workbench section title.
pub const PUI_MEM_WORKBENCH_TITLE: &str = "Memory";

/// Memory add-fact field label.
pub const PUI_MEM_ADD_LABEL: &str = "Add Memory";

/// Memory add-fact input placeholder.
pub const PUI_MEM_ADD_PLACEHOLDER: &str = "Save a preference, fact, or rule...";

/// Memory add-fact primary action button label.
pub const PUI_MEM_BTN_REMEMBER: &str = "Save";

/// Memory recall search field label.
pub const PUI_MEM_RECALL_LABEL: &str = "Filter Memory";

/// Memory recall input placeholder.
pub const PUI_MEM_RECALL_PLACEHOLDER: &str = "Filter saved memories...";

/// Memory recall action button label.
pub const PUI_MEM_BTN_RECALL: &str = "Filter";

/// Memory refresh action button label.
pub const PUI_MEM_BTN_REFRESH: &str = "Refresh memories";

/// Memory forget input placeholder for deleting an entry by ID or `all`.
pub const PUI_MEM_FORGET_PLACEHOLDER: &str = "Forget memory ID (e.g. mem-1) or 'all'...";

/// Memory forget action button label.
pub const PUI_MEM_BTN_FORGET: &str = "Forget";

/// DeepSearch workbench section title.
pub const PUI_DS_WORKBENCH_TITLE: &str = "DeepSearch";

/// DeepSearch query input placeholder.
pub const PUI_DS_QUERY_PLACEHOLDER: &str = "Search codebase, docs & symbols...";

/// DeepSearch primary execute button label.
pub const PUI_DS_BTN_RUN: &str = "Search";

/// Replay & Evals workbench section title.
pub const PUI_RPL_WORKBENCH_TITLE: &str = "Replay & Evals";

/// Replay refresh ledger primary button label.
pub const PUI_RPL_BTN_REFRESH: &str = "Refresh";

/// Replay evals scorecard button label.
pub const PUI_RPL_BTN_EVALS: &str = "Evals";

/// Replay record evaluation button label.
pub const PUI_RPL_BTN_RECORD: &str = "+ Record";

/// Replay evaluation suite input placeholder.
pub const PUI_RPL_SUITE_PLACEHOLDER: &str = "Eval suite (e.g. plugin-smoke)";

/// Replay evaluation score input placeholder.
pub const PUI_RPL_SCORE_PLACEHOLDER: &str = "Score 0-100";

/// Voice Studio page heading.
pub const PUI_VOICE_TITLE: &str = "Voice";

/// Voice Studio microphone start button label.
pub const PUI_VOICE_BTN_RECORD: &str = "Record Mic";

/// Voice Studio microphone stop-and-transcribe button label.
pub const PUI_VOICE_BTN_STOP_MIC: &str = "Stop Mic";

/// Voice Studio busy indicator label while transcribing or downloading.
pub const PUI_VOICE_BTN_BUSY: &str = "Working...";

/// Voice Studio stop active speech playback button label.
pub const PUI_VOICE_BTN_STOP_SPEAK: &str = "Stop Speaking";

/// Voice Studio refresh status accessible label.
pub const PUI_VOICE_BTN_REFRESH: &str = "Refresh voice status";

/// Voice Studio TTS quick-speak input placeholder.
pub const PUI_VOICE_TTS_PLACEHOLDER: &str = "Type text to speak aloud...";

/// Voice Studio TTS quick-speak button label.
pub const PUI_VOICE_BTN_SPEAK: &str = "Speak";

/// Voice Studio STT file path input placeholder.
pub const PUI_VOICE_STT_PLACEHOLDER: &str = "Audio file path (.wav/.m4a/.mp3)";

/// Voice Studio STT transcribe file button label.
pub const PUI_VOICE_BTN_TRANSCRIBE: &str = "Transcribe";

/// Voice Studio toggle label enabling automatic reply speech playback.
pub const PUI_VOICE_OPT_AUTO_SPEAK: &str = "Auto-speak replies";

/// Voice Studio toggle label enabling automatic chat submission after dictation.
pub const PUI_VOICE_OPT_AUTO_SUBMIT: &str = "Auto-submit dictation";

/// Voice Studio section heading for Text-to-Speech models.
pub const PUI_VOICE_SEC_TTS: &str = "TEXT-TO-SPEECH (TTS)";

/// Voice Studio section heading for Speech-to-Text models.
pub const PUI_VOICE_SEC_STT: &str = "SPEECH-TO-TEXT (STT)";

/// Voice Studio badge indicating the currently selected model.
pub const PUI_VOICE_BADGE_ACTIVE: &str = "Active";

/// Voice Studio button activating a catalog model.
pub const PUI_VOICE_BTN_USE: &str = "Use";

/// Voice Studio button downloading a local neural voice model.
pub const PUI_VOICE_BTN_DOWNLOAD: &str = "Download";

/// Voice Studio badge indicating local neural weights are installed.
pub const PUI_VOICE_BADGE_INSTALLED: &str = "Ready";

/// Voice Studio badge indicating a model or portable runtime is actively downloading.
pub const PUI_VOICE_BADGE_DOWNLOADING: &str = "Downloading…";

/// Voice Studio button opening the full-screen real-time Voice Call screen.
pub const PUI_VOICE_BTN_CALL: &str = "Voice Call";

/// Voice Studio button installing the portable cross-platform `sherpa-onnx` runtime.
pub const PUI_VOICE_BTN_INSTALL_RUNTIME: &str = "Install Runtime";

/// Voice Studio status label for the portable cross-platform `sherpa-onnx` runtime.
pub const PUI_VOICE_RUNTIME_TITLE: &str = "Portable Runtime (sherpa-onnx)";

/// Voice Studio badge shown when the local open-source TTS/STT runtime binary is ready.
pub const PUI_VOICE_RUNTIME_READY: &str = "Runtime Ready";

/// Voice Studio accessible label for dismissing a notice or error alert.
pub const PUI_VOICE_BTN_DISMISS: &str = "Dismiss voice notice";

/// Voice Studio badge shown when the portable runtime binary is not yet installed.
pub const PUI_VOICE_RUNTIME_MISSING: &str = "Auto-installs on Download";

/// Computer Use workbench page heading.
pub const PUI_CU_WORKBENCH_TITLE: &str = "Computer Use (Accessibility)";

/// Computer Use quick-inspect input placeholder.
pub const PUI_CU_INPUT_PLACEHOLDER: &str = "App name, or subcommand: tree | find App | button";

/// Computer Use inline run button label.
pub const PUI_CU_BTN_INSPECT: &str = "Inspect";

/// Computer Use quick action listing running accessible desktop applications.
pub const PUI_CU_BTN_LIST_APPS: &str = "List Apps";

/// Computer Use quick action capturing the foreground app accessibility tree.
pub const PUI_CU_BTN_FOREGROUND_TREE: &str = "Foreground Tree";

/// Computer Use empty-state guidance caption.
pub const PUI_CU_EMPTY_HINT: &str =
    "List accessible desktop apps or inspect the foreground accessibility tree (zero screenshots).";

pub(crate) const PUI_CMD_REMEMBER_PREFIX: &str = "/remember ";
pub(crate) const PUI_CMD_RECALL_PREFIX: &str = "/recall ";
pub(crate) const PUI_CMD_MEMORY_LIST: &str = "/memory";
pub(crate) const PUI_CMD_FORGET_PREFIX: &str = "/forget ";
pub(crate) const PUI_VOICE_RUNNER_SHERPA_TTS: &str = "sherpa-onnx-offline-tts";
pub(crate) const PUI_VOICE_RUNNER_PIPER: &str = "piper";
pub(crate) const PUI_VOICE_RUNNER_KOKORO: &str = "kokoro-tts";
pub(crate) const PUI_CMD_DEEPSEARCH_PREFIX: &str = "/deepsearch ";
pub(crate) const PUI_CMD_COMPUTER_PREFIX: &str = "/computer ";
pub(crate) const PUI_CMD_COMPUTER_APPS: &str = "/computer apps";
pub(crate) const PUI_CMD_COMPUTER_TREE: &str = "/computer tree";
pub(crate) const PUI_CMD_REPLAY_SHOW: &str = "/replay";
pub(crate) const PUI_CMD_EVALS_SHOW: &str = "/evals";
pub(crate) const PUI_CMD_EVALS_ADD_PREFIX: &str = "/evals add ";
pub(crate) const PUI_DS_SAMPLE_1: &str = "PluginRegistry";
pub(crate) const PUI_DS_SAMPLE_2: &str = "UserPreferences";
pub(crate) const PUI_DS_SAMPLE_3: &str = "DynamicUiBlock";
pub(crate) const PUI_RPL_DEFAULT_SCORE: &str = "95";
pub(crate) const PUI_VOICE_RATE_OPTIONS: [&str; 4] = ["0.75x", "1.0x", "1.25x", "1.5x"];
pub(crate) const PUI_VOICE_RATE_VALUES: [f32; 4] = [0.75, 1.0, 1.25, 1.5];
pub(crate) const PUI_VOICE_LANG_OPTIONS: [&str; 3] = ["zh-CN", "en-US", "auto"];
pub(crate) const PUI_MAX_WIDTH_DEFAULT_PX: f32 = 960.0;
pub(crate) const PUI_FALLBACK_VP_HEIGHT_PX: f32 = 720.0;
/// Error boundary identifier isolating center [`PluginView`] subtrees.
pub(crate) const EB_NAME_PLUGIN_VIEW: &str = "plugin-view";
/// Error boundary identifier isolating imported [`DynamicPluginView`] subtrees.
pub(crate) const EB_NAME_DYNAMIC_PLUGIN_VIEW: &str = "dynamic-plugin-view";
/// Error boundary identifier isolating the Voice Studio workbench subtree.
pub(crate) const EB_NAME_VOICE_STUDIO: &str = "voice-studio";
/// macOS System Settings deep link opening Privacy & Accessibility permissions.
pub(crate) const PUI_CU_MACOS_A11Y_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
/// Minimum top clearance in logical pixels reserving macOS window traffic lights on outer workspace error-boundary fallbacks.
pub(crate) const EB_FALLBACK_WORKSPACE_MIN_TOP_CLEARANCE_PX: f32 = 44.0;
/// Minimum top clearance in logical pixels reserving the floating workspace header on faulted Chat error-boundary fallbacks.
pub(crate) const EB_FALLBACK_CHAT_HEADER_MIN_TOP_CLEARANCE_PX: f32 = 56.0;
/// Left vertical accent stripe width in logical pixels on error-boundary fallback cards.
pub(crate) const EB_FALLBACK_ACCENT_BAR_W_PX: f32 = 4.0;
/// Heading displayed when repeated consecutive faults trip an error boundary's safety circuit breaker.
pub(crate) const EB_FALLBACK_TITLE_TRIPPED: &str = "Component Temporarily Suspended";
/// Explanatory subtitle displayed on an isolated recoverable error-boundary fallback card.
pub(crate) const EB_FALLBACK_SUBTITLE_ISOLATED: &str =
    "This view encountered an error and was isolated without crashing the rest of the workspace.";
/// Explanatory subtitle displayed when an error boundary's safety circuit breaker has tripped.
pub(crate) const EB_FALLBACK_SUBTITLE_TRIPPED: &str = "Repeated faults tripped the safety circuit breaker. Reset the boundary after fixing the issue.";
/// Toggle button label expanding diagnostic metadata inside an error-boundary fallback card.
pub(crate) const EB_FALLBACK_DETAILS_SHOW: &str = "Show Details";
/// Toggle button label collapsing diagnostic metadata inside an error-boundary fallback card.
pub(crate) const EB_FALLBACK_DETAILS_HIDE: &str = "Hide Details";
/// Accessible label prefix identifying an active error-boundary fallback alert region.
pub(crate) const EB_FALLBACK_A11Y_PREFIX: &str = "Error boundary fallback: ";
/// Badge label denoting a fault caught during component mount.
pub(crate) const EB_FALLBACK_ORIGIN_MOUNT: &str = "Mount";
/// Badge label denoting a fault caught inside a reactive effect.
pub(crate) const EB_FALLBACK_ORIGIN_EFFECT: &str = "Effect";
/// Badge label denoting a fault caught inside a user interaction callback.
pub(crate) const EB_FALLBACK_ORIGIN_EVENT: &str = "Event";
/// Badge label denoting a fault caught inside a canvas paint hook.
pub(crate) const EB_FALLBACK_ORIGIN_PAINT: &str = "Paint";
/// Badge label denoting a fault caught inside a background dispatcher task.
pub(crate) const EB_FALLBACK_ORIGIN_DISPATCHER: &str = "Dispatcher";
/// Badge label denoting a fault caught while loading an asset.
pub(crate) const EB_FALLBACK_ORIGIN_ASSET: &str = "Asset";
