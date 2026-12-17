use super::*;

/// Page title for the unified Settings modal.
pub const SET_PAGE_TITLE: &str = "Settings";

/// Page subtitle describing unified general, model, voice, agent, and sync settings.
pub const SET_PAGE_SUBTITLE: &str =
    "Configure appearance, models, voice synthesis, safety policy, and sync in one place";

/// Settings category label for General preferences (Language, Theme, Output, Workspace).
pub const SET_TAB_GENERAL: &str = "General";

/// Settings category label for LLM Models & Providers configuration.
pub const SET_TAB_MODELS: &str = "Models";

/// Settings category label for Voice & Audio TTS/STT configuration.
pub const SET_TAB_VOICE: &str = "Voice & Audio";

/// Settings category label for Agent & Safety (Permissions, Persona, Compaction).
pub const SET_TAB_AGENT: &str = "Agent & Safety";

/// Settings category label for Extensions & Sync (Plugins, MCP/A2A, Pairing, Storage).
pub const SET_TAB_EXTENSIONS: &str = "Extensions & Sync";

/// Page eyebrow text.
pub const SET_PAGE_EYEBROW: &str = "INTEROP & APPEARANCE";

/// Page badge label.
pub const SET_PAGE_BADGE: &str = "PC <-> Mobile";

/// Settings tab label for Appearance and 17-Scheme Theme Picker.
pub const SET_TAB_APPEARANCE: &str = "Theme";

/// Settings tab label for Layout, Workspace, and Telemetry controls.
pub const SET_TAB_LAYOUT: &str = "Layout";

/// Settings tab label for Context Compression and Custom System Persona configuration.
pub const SET_TAB_PERSONA: &str = "Context";

/// Settings tab label for Peer Interop and Permission controls.
pub const SET_TAB_PEER: &str = "Peer";

/// Accessibility label for the horizontally scrollable Settings category tab bar.
pub const SET_TAB_BAR_A11Y: &str = "Settings category tabs";

/// Section title for hosting the local peer interop bridge.
pub const SET_SEC_HOST_TITLE: &str = "Local Bridge";

/// Section subtitle for local peer host.
pub const SET_SEC_HOST_SUB: &str = "Expose local workspace via X-Agent-Token";

/// Field label for bridge bind address.
pub const SET_FIELD_BIND_LABEL: &str = "Bind Address";

/// Placeholder for bridge bind address.
pub const SET_FIELD_BIND_PLACEHOLDER: &str = "127.0.0.1:47890";

/// Field label for shared pairing token.
pub const SET_FIELD_TOKEN_LABEL: &str = "Pairing Token";

/// Placeholder for shared pairing token.
pub const SET_FIELD_TOKEN_PLACEHOLDER: &str = "Secret pairing token";

/// Primary button starting the local peer bridge host.
pub const SET_BTN_START_HOST: &str = "Start";

/// Accessible label stopping the local peer bridge host.
pub const SET_BTN_STOP_HOST: &str = "Stop Host";

/// Section title for connecting to a remote PC or Mobile peer.
pub const SET_SEC_REMOTE_TITLE: &str = "Remote Peer";

/// Section subtitle for remote peer pairing.
pub const SET_SEC_REMOTE_SUB: &str = "Connect to paired PC or Mobile peer";

/// Field label for remote peer endpoint URL.
pub const SET_FIELD_ENDPOINT_LABEL: &str = "Peer URL";

/// Placeholder for remote peer endpoint URL.
pub const SET_FIELD_ENDPOINT_PLACEHOLDER: &str = "http://192.168.1.10:47890";

/// Primary button connecting to remote peer.
pub const SET_BTN_CONNECT: &str = "Connect";

/// Accessible label polling remote sync events.
pub const SET_BTN_SYNC: &str = "Sync Events";

/// Accessible label disconnecting remote peer.
pub const SET_BTN_DISCONNECT: &str = "Disconnect";

/// Section title for execution safety and approval controls inside the Peer Interop tab.
pub const SET_SEC_PERM_TITLE: &str = "Safety";

/// Section subtitle for execution safety and approval controls.
pub const SET_SEC_PERM_SUB: &str = "Approval policy";

/// Field label for the 3-tier execution approval policy selector.
pub const SET_FIELD_PERM_LABEL: &str = "Approval Policy";

/// Segmented option label for strict interactive confirmation (`AskAlways`).
pub const SET_OPT_APPROVAL_ASK: &str = "Ask";

/// Segmented option label for recommended safe auto-approval (`AutoSafe`).
pub const SET_OPT_APPROVAL_AUTO: &str = "Auto";

/// Segmented option label for full autonomous execution (`Yolo`).
pub const SET_OPT_APPROVAL_YOLO: &str = "YOLO";

/// Guidance caption displayed when the `Ask` approval tier is active.
pub const SET_APPROVAL_HINT_ASK: &str = "Confirm every file write and shell command before running";

/// Guidance caption displayed when the `Auto` approval tier is active.
pub const SET_APPROVAL_HINT_AUTO: &str = "Auto-approve safe workspace actions (Recommended)";

/// Guidance caption displayed when the `YOLO` approval tier is active.
pub const SET_APPROVAL_HINT_YOLO: &str = "Full autonomous execution without approval prompts";

/// Guidance caption displayed when orthogonal read-only Plan Mode is active.
pub const SET_APPROVAL_HINT_PLAN: &str =
    "Read-only planning active — all file writes and shell commands are blocked";

/// Setting row label for the orthogonal read-only Plan Mode toggle.
pub const SET_ROW_PLAN_LABEL: &str = "Plan Mode (Read-Only)";

/// Setting row description for the orthogonal read-only Plan Mode toggle.
pub const SET_ROW_PLAN_DESC: &str = "Block all file writes and shell commands while planning";

/// Section title for 17-scheme euv-ui theme and runtime chrome settings.
pub const SET_SEC_APPEARANCE_TITLE: &str = "Theme";

/// Section subtitle for appearance settings.
pub const SET_SEC_APPEARANCE_SUB: &str = "Light/Dark & motion";

/// Section title for the 17-Scheme live preview swatch grid.
pub const SET_SEC_SCHEMES_TITLE: &str = "Schemes";

/// Section subtitle for the 17-Scheme live preview swatch grid.
pub const SET_SEC_SCHEMES_SUB: &str = "17 design schemes";

/// Section title for geometry, density, corner radius, and font scale controls.
pub const SET_SEC_GEOMETRY_TITLE: &str = "Surface & Type";

/// Setting row label for Light/Dark mode toggle.
pub const SET_ROW_DARK_LABEL: &str = "Color Mode";

/// Setting row description for Dark mode toggle.
pub const SET_ROW_DARK_DESC: &str = "Synchronized live across all retained pages and overlays";

/// Setting row label for FPS HUD toggle.
pub const SET_ROW_FPS_LABEL: &str = "Topbar FPS & Idle Telemetry Pill";

/// Setting row description for FPS HUD toggle.
pub const SET_ROW_FPS_DESC: &str = "Settles cleanly to Idle (0.0 FPS) when static";

/// Setting row label for reduced-motion accessibility preference.
pub const SET_ROW_MOTION_LABEL: &str = "Reduced Motion";

/// Setting row description for reduced motion toggle.
pub const SET_ROW_MOTION_DESC: &str = "Shortens UI enter/exit transitions to 1ms";

/// Field label for UI density preset selector.
pub const SET_FIELD_DENSITY_LABEL: &str = "UI Density";

/// Segmented option label for compact density.
pub const SET_OPT_DENSITY_COMPACT: &str = "Compact";

/// Segmented option label for comfortable density.
pub const SET_OPT_DENSITY_COMFORTABLE: &str = "Comfortable";

/// Segmented option label for spacious density.
pub const SET_OPT_DENSITY_SPACIOUS: &str = "Spacious";

/// Field label for corner radius preset selector.
pub const SET_FIELD_RADIUS_LABEL: &str = "Corner Radius";

/// Segmented option label for sharp corner radius.
pub const SET_OPT_RADIUS_SHARP: &str = "Sharp";

/// Segmented option label for balanced corner radius.
pub const SET_OPT_RADIUS_BALANCED: &str = "Balanced";

/// Segmented option label for rounded corner radius.
pub const SET_OPT_RADIUS_ROUNDED: &str = "Rounded";

/// Field label for typography font scale selector.
pub const SET_FIELD_FONT_LABEL: &str = "Font Scale";

/// Segmented option label for 90% typography scale.
pub const SET_OPT_FONT_90: &str = "90%";

/// Segmented option label for 100% typography scale.
pub const SET_OPT_FONT_100: &str = "100%";

/// Segmented option label for 110% typography scale.
pub const SET_OPT_FONT_110: &str = "110%";

/// Section title for workspace layout dimensions and startup panes.
pub const SET_SEC_LAYOUT_TITLE: &str = "Panes";

/// Section subtitle for workspace layout customization.
pub const SET_SEC_LAYOUT_SUB: &str = "Lane, sidebar & startup panes";

/// Field label for reading lane width selector.
pub const SET_FIELD_LANE_LABEL: &str = "Reading Lane";

/// Segmented option label for compact 720px reading lane.
pub const SET_OPT_LANE_COMPACT: &str = "Compact";

/// Segmented option label for standard 840px reading lane.
pub const SET_OPT_LANE_STANDARD: &str = "Standard";

/// Segmented option label for wide 1040px reading lane.
pub const SET_OPT_LANE_WIDE: &str = "Wide";

/// Segmented option label for full 100% reading lane.
pub const SET_OPT_LANE_FULL: &str = "Full";

/// Field label for sidebar width presets selector.
pub const SET_FIELD_SIDEBAR_LABEL: &str = "Sidebar Width";

/// Preset sidebar widths in logical pixels (`220`, `252`, `292`, `332`).
pub const SET_SIDEBAR_WIDTH_PRESETS: [f32; 4] = [220.0, 252.0, 292.0, 332.0];

/// Segmented option label for 220px sidebar preset.
pub const SET_OPT_SIDEBAR_220: &str = "220px";

/// Segmented option label for 252px sidebar preset.
pub const SET_OPT_SIDEBAR_252: &str = "252px";

/// Segmented option label for 292px sidebar preset.
pub const SET_OPT_SIDEBAR_292: &str = "292px";

/// Segmented option label for 332px sidebar preset.
pub const SET_OPT_SIDEBAR_332: &str = "332px";

/// Setting row label for default left sidebar open toggle.
pub const SET_ROW_LEFT_PANE_LABEL: &str = "Left Sidebar";

/// Setting row description for default left sidebar open toggle.
pub const SET_ROW_LEFT_PANE_DESC: &str = "Open on startup";

/// Setting row label for default right explorer open toggle.
pub const SET_ROW_RIGHT_PANE_LABEL: &str = "Right Explorer";

/// Setting row description for default right explorer open toggle.
pub const SET_ROW_RIGHT_PANE_DESC: &str = "Open on startup";

/// Section title for telemetry visibility toggles.
pub const SET_SEC_TELEMETRY_TITLE: &str = "Telemetry";

/// Section subtitle for telemetry visibility toggles.
pub const SET_SEC_TELEMETRY_SUB: &str = "Live metrics";

/// Setting row label for elapsed generation timer visibility.
pub const SET_ROW_TELE_ELAPSED_LABEL: &str = "Elapsed Timer";

/// Setting row description for elapsed generation timer visibility.
pub const SET_ROW_TELE_ELAPSED_DESC: &str = "Turn duration";

/// Setting row label for composer token and context % visibility.
pub const SET_ROW_TELE_COMPOSER_LABEL: &str = "Composer Metrics";

/// Setting row description for composer token and context % visibility.
pub const SET_ROW_TELE_COMPOSER_DESC: &str = "Tokens & context %";

/// Setting row label for per-message hover token usage visibility.
pub const SET_ROW_TELE_MSG_LABEL: &str = "Hover Tokens";

/// Setting row description for per-message hover token usage visibility.
pub const SET_ROW_TELE_MSG_DESC: &str = "Per-message usage";

/// Setting row label for active skills badge visibility.
pub const SET_ROW_TELE_SKILLS_LABEL: &str = "Skills Badge";

/// Setting row description for active skills badge visibility.
pub const SET_ROW_TELE_SKILLS_DESC: &str = "Loaded skills count";

/// Accessible label resetting all customization preferences to factory defaults.
pub const SET_BTN_RESET_DEFAULTS: &str = "Reset Defaults";

/// Section title for custom system persona configuration.
pub const SET_SEC_PERSONA_TITLE: &str = "Persona";

/// Section subtitle explaining strictly zero built-in prompt injection.
pub const SET_SEC_PERSONA_SUB: &str = "0 built-in prompts";

/// Field label for custom system persona editor.
pub const SET_FIELD_PERSONA_LABEL: &str = "Instructions";

/// Placeholder for custom system persona textarea.
pub const SET_FIELD_PERSONA_PLACEHOLDER: &str =
    "Optional custom instructions (empty = 0 built-in prompts)...";

/// Guidance caption explaining zero built-in prompt transparency.
pub const SET_PERSONA_GUIDANCE: &str = "Saved to ~/.euv-agent/config.json";

/// Section title for automatic context compression and threshold configuration.
pub const SET_SEC_COMPACT_TITLE: &str = "Auto-Compact";

/// Section subtitle for automatic context compression controls.
pub const SET_SEC_COMPACT_SUB: &str = "Threshold compression";

/// Setting row label for enabling automatic context compression.
pub const SET_ROW_AUTO_COMPACT_LABEL: &str = "Auto-Compact";

/// Setting row description for enabling automatic context compression.
pub const SET_ROW_AUTO_COMPACT_DESC: &str = "Compress at threshold";

/// Field label for the auto-compact occupancy threshold numeric input (`30..=95`).
pub const SET_FIELD_COMPACT_THRESHOLD_LABEL: &str = "Threshold (%)";

/// Placeholder for numeric auto-compact context threshold input (`30..=95`).
pub const SET_FIELD_COMPACT_THRESHOLD_PLACEHOLDER: &str = "30 - 95";

/// Field label for the preserved recent turns numeric input (`2..=64`).
pub const SET_FIELD_COMPACT_KEEP_LABEL: &str = "Keep Turns";

/// Placeholder for numeric keep-recent-turns input (`2..=64`).
pub const SET_FIELD_COMPACT_KEEP_PLACEHOLDER: &str = "2 - 64";

/// Field label for configurable maximum parallel sub-agents (`1..=32`).
pub const SET_FIELD_MAX_SUBAGENTS_LABEL: &str = "Max Sub-Agents";

/// Placeholder for numeric max sub-agents input (`1..=32`).
pub const SET_FIELD_MAX_SUBAGENTS_PLACEHOLDER: &str = "1 - 32";

/// Preset auto-compact threshold percentages (`50`, `65`, `75`, `85`, `90`).
pub const SET_COMPACT_THRESHOLD_PRESETS: [u8; 5] = [50, 65, 75, 85, 90];

/// Segmented option label for 50% threshold.
pub const SET_OPT_THRESHOLD_50: &str = "50%";

/// Segmented option label for 65% threshold.
pub const SET_OPT_THRESHOLD_65: &str = "65%";

/// Segmented option label for 75% threshold.
pub const SET_OPT_THRESHOLD_75: &str = "75%";

/// Segmented option label for 85% threshold.
pub const SET_OPT_THRESHOLD_85: &str = "85%";

/// Segmented option label for 90% threshold.
pub const SET_OPT_THRESHOLD_90: &str = "90%";

/// Preset recent turn counts retained verbatim during compaction (`4`, `8`, `12`, `20`).
pub const SET_COMPACT_KEEP_PRESETS: [usize; 4] = [4, 8, 12, 20];

/// Segmented option label for keeping 4 recent turns.
pub const SET_OPT_KEEP_4: &str = "4";

/// Segmented option label for keeping 8 recent turns.
pub const SET_OPT_KEEP_8: &str = "8";

/// Segmented option label for keeping 12 recent turns.
pub const SET_OPT_KEEP_12: &str = "12";

/// Segmented option label for keeping 20 recent turns.
pub const SET_OPT_KEEP_20: &str = "20";

/// Button label manually triggering context compaction from Settings.
pub const SET_BTN_COMPACT_NOW: &str = "Compact Now";

/// Trigger label passed to `compact_active_conversation` for manual UI clicks.
pub const SET_COMPACT_TRIGGER_MANUAL: &str = "manual";

/// Section title for unified portable configuration and 2nd-level secrets vault paths.
pub const SET_SEC_STORAGE_TITLE: &str = "Persistent Storage & Reinstall Survival";

/// Section subtitle explaining single-file config portability and automatic secret redaction.
pub const SET_SEC_STORAGE_SUB: &str = "Uninstall-proof configs, downloads, and secrets";

/// Row label for the active persistent `.euv-agent` home data directory.
pub const SET_ROW_PERSISTENT_HOME_LABEL: &str = "Persistent Data Directory";

/// Badge label shown when configs, threads, skills, and downloads survive app uninstall and reinstall.
pub const SET_BADGE_SURVIVES_UNINSTALL: &str = "Survives Uninstall";

/// Badge label shown on Android while data is still inside the ephemeral app sandbox.
pub const SET_BADGE_APP_SANDBOX: &str = "App Sandbox — Grant Storage Access";

/// Button label launching Android All Files Access settings for uninstall-proof storage.
pub const SET_BTN_GRANT_STORAGE: &str = "Grant Storage Access";

/// Accessibility label for the Android persistent storage permission button.
pub const SET_A11Y_GRANT_STORAGE: &str =
    "Grant persistent shared storage access so data survives app uninstall";

/// Row label for the unified portable config file path.
pub const SET_ROW_CONFIG_PATH_LABEL: &str = "config.json";

/// Badge label describing the redacted portable config file.
pub const SET_BADGE_CONFIG_REDACTED: &str = "Portable";

/// Row label for the 2nd-level local secrets vault file path.
pub const SET_ROW_SECRETS_PATH_LABEL: &str = "secrets.json";

/// Badge label describing the local 0600 secrets vault.
pub const SET_BADGE_SECRETS_VAULT: &str = "0600";

/// Button label copying a storage file path to the clipboard.
pub const SET_BTN_COPY_PATH: &str = "Copy Path";

/// Log source tag recorded when copying a settings storage path.
pub const SET_LOG_SRC_SETTINGS: &str = "settings";

/// Log message recorded when copying a config or vault path to the clipboard.
pub const SET_LOG_PATH_COPIED: &str = "Copied storage file path to clipboard";

/// Badge label shown when custom persona is empty.
pub const SET_PERSONA_BADGE_ZERO: &str = "0 built-in prompts active";

/// Button label clearing the custom persona text.
pub const SET_BTN_CLEAR_PERSONA: &str = "Clear Persona";

/// Human-friendly display name for the Shadcn scheme.
pub const SET_SCHEME_SHADCN: &str = "Shadcn";

/// Human-friendly display name for the Cupertino scheme.
pub const SET_SCHEME_CUPERTINO: &str = "Cupertino";

/// Human-friendly display name for the Material scheme.
pub const SET_SCHEME_MATERIAL: &str = "Material";

/// Human-friendly display name for the Fluent scheme.
pub const SET_SCHEME_FLUENT: &str = "Fluent";

/// Human-friendly display name for the Ant Design scheme.
pub const SET_SCHEME_ANTDESIGN: &str = "Ant Design";

/// Human-friendly display name for the Bootstrap scheme.
pub const SET_SCHEME_BOOTSTRAP: &str = "Bootstrap";

/// Human-friendly display name for the DaisyUI scheme.
pub const SET_SCHEME_DAISYUI: &str = "DaisyUI";

/// Human-friendly display name for the Geist scheme.
pub const SET_SCHEME_GEIST: &str = "Geist";

/// Human-friendly display name for the HeroUI scheme.
pub const SET_SCHEME_HEROUI: &str = "HeroUI";

/// Human-friendly display name for the Linear scheme.
pub const SET_SCHEME_LINEAR: &str = "Linear";

/// Human-friendly display name for the Mantine scheme.
pub const SET_SCHEME_MANTINE: &str = "Mantine";

/// Human-friendly display name for the Monochrome scheme.
pub const SET_SCHEME_MONOCHROME: &str = "Monochrome";

/// Human-friendly display name for the Notion scheme.
pub const SET_SCHEME_NOTION: &str = "Notion";

/// Human-friendly display name for the Park scheme.
pub const SET_SCHEME_PARK: &str = "Park";

/// Human-friendly display name for the Radix scheme.
pub const SET_SCHEME_RADIX: &str = "Radix";

/// Human-friendly display name for the Stripe scheme.
pub const SET_SCHEME_STRIPE: &str = "Stripe";

/// Human-friendly display name for the Supabase scheme.
pub const SET_SCHEME_SUPABASE: &str = "Supabase";

/// Section title for active workspace directory switching and recent folders.
pub const SET_SEC_WORKSPACE_TITLE: &str = "Workspace";

/// Field label for the editable workspace directory path input.
pub const SET_FIELD_WORKSPACE_LABEL: &str = "Directory Path";

/// Placeholder for the workspace directory path input.
pub const SET_FIELD_WORKSPACE_PLACEHOLDER: &str = "/path/to/project or ~/workspace";

/// Primary button label applying the typed workspace directory path.
pub const SET_BTN_WS_APPLY: &str = "Apply";

/// Secondary button label opening the native OS folder picker.
pub const SET_BTN_WS_BROWSE: &str = "Browse";

/// Secondary button label navigating up one parent directory.
pub const SET_BTN_WS_PARENT: &str = "Parent";

/// Section title for the A2A (Agent2Agent) protocol server and remote peer controls in the Peer tab.
pub const SET_SEC_A2A_TITLE: &str = "A2A Protocol (Agent2Agent)";

/// Field label for the local A2A server bind address.
pub const SET_A2A_BIND_LABEL: &str = "A2A Bind Address";

/// Placeholder for the local A2A server bind address.
pub const SET_A2A_BIND_PLACEHOLDER: &str = "127.0.0.1:9420";

/// Field label for the optional local A2A server Bearer token.
pub const SET_A2A_TOKEN_LABEL: &str = "Server Bearer Token";

/// Placeholder for the optional local A2A server Bearer token.
pub const SET_A2A_TOKEN_PLACEHOLDER: &str = "Optional Bearer token";

/// Button label starting the local A2A server.
pub const SET_A2A_BTN_START: &str = "Start A2A";

/// Button label stopping the local A2A server.
pub const SET_A2A_BTN_STOP: &str = "Stop A2A";

/// Field label for adding a friendly remote A2A peer name.
pub const SET_A2A_PEER_NAME_LABEL: &str = "Peer Name";

/// Placeholder for a remote A2A peer name.
pub const SET_A2A_PEER_NAME_PLACEHOLDER: &str = "reviewer-agent";

/// Field label for a remote A2A peer URL.
pub const SET_A2A_PEER_URL_LABEL: &str = "Agent URL";

/// Placeholder for a remote A2A peer base URL.
pub const SET_A2A_PEER_URL_PLACEHOLDER: &str = "http://127.0.0.1:9420";

/// Field label for a remote A2A peer Bearer token.
pub const SET_A2A_PEER_TOKEN_LABEL: &str = "Peer Bearer Token";

/// Field label for a quick A2A task message draft.
pub const SET_A2A_MSG_LABEL: &str = "Quick Task Message";

/// Placeholder for a quick A2A task message draft.
pub const SET_A2A_MSG_PLACEHOLDER: &str = "Ask remote A2A agent to inspect or verify...";

/// Button label discovering a remote A2A Agent Card.
pub const SET_A2A_BTN_DISCOVER: &str = "Discover";

/// Button label adding a remote A2A peer.
pub const SET_A2A_BTN_ADD: &str = "Add Peer";

/// Button label re-testing/discovering a saved A2A peer card.
pub const SET_A2A_BTN_TEST: &str = "Test";

/// Button label sending a quick streaming A2A task to a peer.
pub const SET_A2A_BTN_SEND: &str = "Send";

/// Button label removing a saved A2A peer.
pub const SET_A2A_BTN_REMOVE: &str = "Remove";

/// Empty state caption displayed when no remote A2A peers are registered yet.
pub const SET_A2A_EMPTY_PEERS: &str =
    "No remote A2A peers registered yet. Enter an Agent URL above and click Discover or Add Peer.";

/// Section title for hosting this PC's QR pairing bridge for mobile control.
pub const SET_SEC_QR_HOST_TITLE: &str = "Host This PC";

/// Button label starting this PC's LAN QR pairing bridge.
pub const SET_QR_BTN_START: &str = "Start Pair Bridge";

/// Button label stopping this PC's LAN QR pairing bridge.
pub const SET_QR_BTN_STOP: &str = "Stop";

/// Button label copying the active `euv-pair://v1?...` pairing URI to clipboard.
pub const SET_QR_BTN_COPY_URI: &str = "Copy Pair URI";

/// Status badge label shown when this PC's QR pairing bridge is live.
pub const SET_QR_STATUS_LIVE: &str = "Bridge Live";

/// Status badge label shown when this PC's QR pairing bridge is stopped.
pub const SET_QR_STATUS_STOPPED: &str = "Bridge Stopped";

/// Guidance text shown when this PC's QR pairing bridge is live and displaying a QR code.
pub const SET_QR_LIVE_HINT: &str =
    "Scan this QR code from Euv Agent on your phone to pair and control this PC remotely.";

/// Guidance text shown when this PC's QR pairing bridge is stopped.
pub const SET_QR_IDLE_HINT: &str =
    "Start Pair Bridge to generate a scannable QR code so your phone can control this PC.";

/// Log message recorded after copying the active QR pairing URI to the clipboard.
pub const SET_QR_LOG_URI_COPIED: &str = "Copied PC pairing URI to clipboard";

/// Section title for pairing with a remote PC via QR scan or pasted pair URI.
pub const SET_SEC_PAIR_PC_TITLE: &str = "Pair With a PC";

/// Placeholder for the PC pairing URI input field.
pub const SET_PAIR_URI_PLACEHOLDER: &str = "Paste euv-pair://v1?... URI";

/// Primary button label pairing with a PC from the typed or pasted pair URI.
pub const SET_PAIR_BTN_PAIR: &str = "Pair";

/// Secondary button label opening the native mobile QR scanner to pair with a PC.
pub const SET_PAIR_BTN_SCAN_QR: &str = "Scan QR";

/// Inline card button label starting a new remote chat thread bound to a paired PC.
pub const SET_PAIR_BTN_NEW_CHAT: &str = "New Chat";

/// Inline card button label removing a paired PC profile.
pub const SET_PAIR_BTN_REMOVE: &str = "Remove";

/// Empty state caption displayed when no remote PCs are paired yet.
pub const SET_PAIR_EMPTY_PCS: &str =
    "No paired PCs yet. Scan a PC QR code or paste a pair URI above.";

/// Accessible label for the QR code scan box canvas.
pub const SET_QR_CANVAS_A11Y: &str = "Scannable PC Pairing QR Code";

/// Accessible label for the Pair URI text input field.
pub const SET_PAIR_URI_A11Y: &str = "PC Pair URI";

/// Collapsible title for the compact 17-scheme palette picker inside General settings.
pub const SET_SCHEMES_COLLAPSE_TITLE: &str = "Color Palette (17 Schemes)";

/// Section title for selecting the Text-to-Speech engine inside Voice & Audio settings.
pub const SET_SEC_VOICE_ENGINE_TITLE: &str = "TTS Engine";

/// Segmented option label for Browser/OS Native instant default TTS.
pub const SET_VOICE_ENG_NATIVE: &str = "Native";

/// Segmented option label for OpenAI-compatible HTTP TTS API.
pub const SET_VOICE_ENG_API: &str = "OpenAI API";

/// Segmented option label for local offline neural ONNX TTS.
pub const SET_VOICE_ENG_LOCAL: &str = "Local ONNX";

/// Guidance caption shown when Browser/OS Native TTS is selected.
pub const SET_VOICE_HINT_NATIVE: &str =
    "Browser / OS native speech — instant default with zero downloads";

/// Guidance caption shown when OpenAI-compatible API TTS is selected.
pub const SET_VOICE_HINT_API: &str =
    "OpenAI-compatible /v1/audio/speech — inherits active LLM provider when blank";

/// Guidance caption shown when local neural ONNX TTS is selected.
pub const SET_VOICE_HINT_LOCAL: &str =
    "Offline neural ONNX speech — download and manage local voices in Voice Studio";

/// Section title for OpenAI-compatible speech API credentials and voice selection.
pub const SET_SEC_VOICE_API_TITLE: &str = "Speech API & Voice";

/// Field label for the OpenAI-compatible audio API base URL input.
pub const SET_VOICE_FIELD_BASE_URL: &str = "API Base URL";

/// Placeholder for the audio API base URL input explaining active LLM inheritance.
pub const SET_VOICE_PLACEHOLDER_BASE_URL: &str = "Leave blank to inherit active LLM provider";

/// Field label for the OpenAI-compatible audio API key input.
pub const SET_VOICE_FIELD_API_KEY: &str = "API Key";

/// Placeholder for the audio API key input explaining active LLM inheritance.
pub const SET_VOICE_PLACEHOLDER_API_KEY: &str = "Leave blank to inherit active LLM provider";

/// Field label for the remote TTS model name input.
pub const SET_VOICE_FIELD_TTS_MODEL: &str = "TTS Model";

/// Placeholder for the remote TTS model name input.
pub const SET_VOICE_PLACEHOLDER_TTS_MODEL: &str = "tts-1";

/// Field label for the preferred TTS voice/speaker identifier input.
pub const SET_VOICE_FIELD_VOICE_NAME: &str = "Voice Name";

/// Placeholder for the preferred TTS voice/speaker identifier input.
pub const SET_VOICE_PLACEHOLDER_VOICE_NAME: &str = "alloy / Tingting / Samantha";

/// Helper hint explaining blank API credential inheritance from the active LLM provider.
pub const SET_VOICE_API_INHERIT_HINT: &str =
    "Leave API Base URL or API Key blank to automatically inherit your active LLM provider.";

/// Button label committing edited Voice API URL, key, model, and voice name drafts.
pub const SET_VOICE_BTN_SAVE_API: &str = "Save";

/// Confirmation notice shown after saving Voice API URL, key, model, and voice name fields.
pub const SET_VOICE_API_SAVED_OK: &str = "Voice speech API settings saved.";

/// Section title for speech playback rate, auto-read toggle, and STT language.
pub const SET_SEC_VOICE_PLAYBACK_TITLE: &str = "Playback & Recognition";

/// Field label for the TTS playback speed multiplier selector.
pub const SET_VOICE_FIELD_RATE: &str = "Speech Rate";

/// Setting row title toggling automatic speech playback of completed assistant replies.
pub const SET_VOICE_ROW_AUTO_READ: &str = "Auto-read replies";

/// Field label for the speech-to-text recognition language selector.
pub const SET_VOICE_FIELD_STT_LANG: &str = "STT Language";

/// Section title for live TTS speech testing and error diagnostics.
pub const SET_SEC_VOICE_TEST_TITLE: &str = "Test Speech";

/// Placeholder for the quick TTS test input inside Settings.
pub const SET_VOICE_TEST_PLACEHOLDER: &str = "Type text to test speech output...";

/// Primary action button triggering live TTS synthesis playback from Settings.
pub const SET_VOICE_BTN_TEST_SPEAK: &str = "Test Speak";

/// Action button halting active TTS playback from Settings.
pub const SET_VOICE_BTN_STOP_SPEAK: &str = "Stop";

/// Default bilingual test phrase spoken when clicking Test Speak with an empty input box.
pub const SET_VOICE_TEST_SAMPLE: &str =
    "Hello, text-to-speech playback is ready. 你好，文字转语音播报正常。";

/// Alert heading displayed for live Voice & Audio progress or diagnostic errors.
pub const SET_VOICE_STATUS_TITLE: &str = "Voice Status";

/// Section title for toggling registered optional plugins inside Extensions & Sync.
pub const SET_SEC_PLUGINS_TITLE: &str = "Plugins";

/// Empty caption shown when no toggleable plugins are available.
pub const SET_PLUGINS_EMPTY: &str = "No optional plugins registered.";

/// Secondary action button opening the full Plugins Center view.
pub const SET_PLUGINS_BTN_OPEN_CENTER: &str = "Plugins Center";

/// Collapsible section title housing MCP servers and A2A protocol peers.
pub const SET_SEC_MCP_A2A_TITLE: &str = "MCP Servers & A2A Peers";

/// Subsection label listing loaded MCP servers.
pub const SET_MCP_SUBTITLE: &str = "Loaded MCP Servers";

/// Empty caption displayed when no MCP servers are loaded.
pub const SET_MCP_EMPTY: &str = "No MCP servers configured yet.";

/// Button label importing local MCP and agent configs from disk.
pub const SET_MCP_BTN_IMPORT: &str = "Import Local Configs";

/// Status badge for an enabled MCP server.
pub const SET_MCP_BADGE_ENABLED: &str = "Enabled";

/// Status badge for a disabled MCP server.
pub const SET_MCP_BADGE_DISABLED: &str = "Disabled";

/// Collapsible section title housing PC-Mobile QR pairing and peer bridge settings.
pub const SET_SEC_PAIRING_TITLE: &str = "PC-Mobile Pairing & Bridge";

/// Collapsible section title housing persistent storage paths and JSON export/import.
pub const SET_SEC_STORAGE_SYNC_TITLE: &str = "Storage Export & Import";

/// Field label for the unified configuration JSON export/import textarea.
pub const SET_STORAGE_TRANSFER_LABEL: &str = "Config Bundle JSON";

/// Placeholder for the unified configuration JSON export/import textarea.
pub const SET_STORAGE_TRANSFER_PLACEHOLDER: &str =
    "Click Export JSON or paste an exported config bundle JSON to import...";

/// Button label exporting the unified configuration bundle JSON.
pub const SET_STORAGE_BTN_EXPORT: &str = "Export JSON";

/// Button label importing a pasted unified configuration bundle JSON.
pub const SET_STORAGE_BTN_IMPORT: &str = "Import JSON";

/// Notice displayed after exporting the unified config bundle JSON.
pub const SET_STORAGE_EXPORT_OK: &str =
    "Exported unified config bundle JSON (copied to clipboard).";

/// Notice displayed after successfully importing a unified config bundle JSON.
pub const SET_STORAGE_IMPORT_OK: &str = "Imported unified config bundle successfully.";

/// Error notice displayed when attempting to import an empty JSON textarea.
pub const SET_STORAGE_IMPORT_EMPTY: &str =
    "Paste a valid exported config bundle JSON before importing.";

/// Accessible label for the Light theme icon toggle button.
pub(crate) const SET_MODE_SYSTEM_A11Y: &str = "Follow system appearance";
pub(crate) const SET_MODE_LIGHT_A11Y: &str = "Switch to Light mode";

/// Accessible label for the Dark theme icon toggle button.
pub(crate) const SET_MODE_DARK_A11Y: &str = "Switch to Dark mode";

/// Square icon action button size inside Settings modal controls matching the canonical 30px `control_sm` rhythm.
pub(crate) const SET_ICON_BTN_PX: f32 = 30.0;

/// Minimum width in logical pixels for paired peer fields before stacking cleanly on mobile.
pub(crate) const SET_PAIR_FIELD_MIN_PX: f32 = 156.0;

/// Horizontal inner padding for `28px` A2A `RADIUS_PILL` action buttons.
pub(crate) const SET_A2A_PILL_PAD_X_PX: f32 = 12.0;

/// Font size for `28px` A2A `RADIUS_PILL` action buttons.
pub(crate) const SET_A2A_PILL_FONT_PX: f32 = 12.0;

/// Button label directly launching the native OS directory picker from Settings.
pub(crate) const SET_BTN_WS_SWITCH: &str = "Switch";

/// Accessible label for the native workspace directory picker button in Settings.
pub(crate) const SET_WS_SWITCH_A11Y: &str = "Switch Workspace Directory";

/// Unified height in logical pixels for full-width evenly distributed A2A form action buttons.
pub(crate) const SET_A2A_FORM_BTN_H: f32 = 30.0;

/// Logical edge dimension in pixels (`180x180`) for the GPU-drawn scannable QR code canvas.
pub(crate) const SET_QR_CANVAS_PX: f32 = 180.0;

/// Inner padding in logical pixels around the white QR quiet zone container.
pub(crate) const SET_QR_FRAME_PAD_PX: f32 = 8.0;

/// ISO/IEC 18004 quiet zone width in modules around all four sides of the QR matrix.
pub(crate) const SET_QR_QUIET_MODULES: usize = 4;

/// Pure white quiet-zone background color ensuring 100% camera QR decode reliability in Light and Dark themes.
pub(crate) const SET_QR_QUIET_BG: Color = Color::rgb(255, 255, 255);

/// Crisp dark module foreground color drawn exclusively inside the QR scan box canvas.
pub(crate) const SET_QR_MODULE_DARK: Color = Color::rgb(12, 12, 14);

/// Minimum logical width in pixels for the QR metadata column beside the QR box before wrapping cleanly.
pub(crate) const SET_QR_INFO_MIN_W_PX: f32 = 160.0;

/// Status dot diameter in logical pixels indicating paired PC reachability.
pub(crate) const SET_PAIR_DOT_PX: f32 = 8.0;

/// Horizontal padding in logical pixels for compact `28px` fit-content pairing pill buttons.
pub(crate) const SET_PAIR_PILL_PAD_X_PX: f32 = 10.0;

/// Logical height in pixels for language picker pills matching the canonical 30px `control_sm` rhythm.
pub(crate) const SET_LOCALE_PILL_H_PX: f32 = 30.0;

/// Horizontal padding in logical pixels inside each language picker pill.
pub(crate) const SET_LOCALE_PILL_PAD_X_PX: f32 = 10.0;

/// Label font size in logical pixels inside each language picker pill.
pub(crate) const SET_LOCALE_PILL_FONT_PX: f32 = 12.0;

/// Desktop left navigation rail width in logical pixels inside the unified Settings modal.
pub(crate) const SET_RAIL_WIDTH_PX: f32 = 148.0;

/// Settings category navigation button height in logical pixels on desktop.
pub(crate) const SET_NAV_PILL_H_PX: f32 = 32.0;

/// Settings category navigation tab height in logical pixels on compact mobile.
pub(crate) const SET_NAV_PILL_MOBILE_H_PX: f32 = 34.0;

/// Active underline indicator thickness in logical pixels inside the Settings tab bar.
pub(crate) const SET_TAB_INDICATOR_H_PX: f32 = 2.0;

/// Preset speech playback rate labels rendered in Voice & Audio settings.
pub(crate) const SET_VOICE_RATE_OPTIONS: [&str; 4] = ["0.75x", "1.0x", "1.25x", "1.5x"];

/// Preset speech playback rate multipliers matching [`SET_VOICE_RATE_OPTIONS`].
pub(crate) const SET_VOICE_RATE_VALUES: [f32; 4] = [0.75, 1.0, 1.25, 1.5];

/// Preset speech-to-text BCP-47 language tags rendered in Voice & Audio settings.
pub(crate) const SET_VOICE_LANG_OPTIONS: [&str; 3] = ["zh-CN", "en-US", "auto"];

/// Lowercase diagnostic marker matching failed voice operations.
pub(crate) const SET_VOICE_ERR_FAILED: &str = "failed";

/// Lowercase diagnostic marker matching voice runtime errors.
pub(crate) const SET_VOICE_ERR_ERROR: &str = "error";

/// Lowercase diagnostic marker matching denied microphone/playback permissions.
pub(crate) const SET_VOICE_ERR_DENIED: &str = "denied";

/// Lowercase diagnostic marker matching unavailable voice backends.
pub(crate) const SET_VOICE_ERR_UNAVAILABLE: &str = "unavailable";

/// Lowercase diagnostic marker matching missing credentials or runners.
pub(crate) const SET_VOICE_ERR_MISSING: &str = "missing";

/// Lowercase diagnostic marker matching unsupported voice actions.
pub(crate) const SET_VOICE_ERR_UNSUPPORTED: &str = "unsupported";

/// Lowercase diagnostic marker matching invalid voice configuration inputs.
pub(crate) const SET_VOICE_ERR_INVALID: &str = "invalid";

/// Minimum flex-basis width in pixels for paired numeric agent tuning inputs before wrapping.
pub(crate) const SET_AGENT_NUM_FIELD_MIN_PX: f32 = 120.0;
