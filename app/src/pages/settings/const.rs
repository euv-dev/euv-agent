/// Page title for Peer Interop, Permission, and Appearance Settings.
pub const SET_PAGE_TITLE: &str = "Peer Interop & Settings";

/// Page subtitle describing bidirectional PC-Mobile bridge pairing, themes, and runtime toggles.
pub const SET_PAGE_SUBTITLE: &str = "Host a local peer bridge or connect to a paired PC/Mobile device, manage YOLO permissions, and select any of 17 euv-ui themes";

/// Page eyebrow text.
pub const SET_PAGE_EYEBROW: &str = "INTEROP & APPEARANCE";

/// Page badge label.
pub const SET_PAGE_BADGE: &str = "PC <-> Mobile";

/// Settings tab label for Appearance and 17-Scheme Theme Picker.
pub const SET_TAB_APPEARANCE: &str = "Appearance";

/// Settings tab label for Layout and Telemetry controls.
pub const SET_TAB_LAYOUT: &str = "Layout";

/// Settings tab label for Custom System Persona configuration.
pub const SET_TAB_PERSONA: &str = "Persona";

/// Settings tab label for Peer Interop and Permission controls.
pub const SET_TAB_PEER: &str = "Peer Interop";

/// Section title for hosting the local peer interop bridge.
pub const SET_SEC_HOST_TITLE: &str = "Local Peer Bridge Host";

/// Section subtitle for local peer host.
pub const SET_SEC_HOST_SUB: &str = "Expose this device securely with X-Agent-Token so a paired Mobile or PC client can run commands, clone repos, and edit code";

/// Field label for bridge bind address.
pub const SET_FIELD_BIND_LABEL: &str = "Bind Address";

/// Placeholder for bridge bind address.
pub const SET_FIELD_BIND_PLACEHOLDER: &str = "0.0.0.0:47890 or 127.0.0.1:47890";

/// Field label for shared pairing token.
pub const SET_FIELD_TOKEN_LABEL: &str = "Shared Pairing Token";

/// Placeholder for shared pairing token.
pub const SET_FIELD_TOKEN_PLACEHOLDER: &str = "Enter secret pairing token";

/// Primary button starting the local peer bridge host.
pub const SET_BTN_START_HOST: &str = "Start Bridge Host";

/// Outline button stopping the local peer bridge host.
pub const SET_BTN_STOP_HOST: &str = "Stop Host";

/// Section title for connecting to a remote PC or Mobile peer.
pub const SET_SEC_REMOTE_TITLE: &str = "Connect Remote Peer";

/// Section subtitle for remote peer pairing.
pub const SET_SEC_REMOTE_SUB: &str = "Connect Mobile to PC or PC to Mobile over LAN/loopback to execute commands, clone repos, and edit files remotely";

/// Field label for remote peer endpoint URL.
pub const SET_FIELD_ENDPOINT_LABEL: &str = "Remote Peer URL";

/// Placeholder for remote peer endpoint URL.
pub const SET_FIELD_ENDPOINT_PLACEHOLDER: &str = "http://192.168.1.10:47890";

/// Primary button connecting to remote peer.
pub const SET_BTN_CONNECT: &str = "Connect Peer";

/// Outline button polling remote sync events.
pub const SET_BTN_SYNC: &str = "Sync Events";

/// Outline button disconnecting remote peer.
pub const SET_BTN_DISCONNECT: &str = "Disconnect";

/// Section title for permissions and YOLO posture inside Peer Interop tab.
pub const SET_SEC_PERM_TITLE: &str = "Permissions & YOLO Posture";

/// Section subtitle for permission posture.
pub const SET_SEC_PERM_SUB: &str =
    "Control execution approval gates across local and paired remote workspaces";

/// Field label for 5-tier execution permission mode selector.
pub const SET_FIELD_PERM_LABEL: &str = "Execution Permission Mode";

/// Setting row label for quick YOLO approval bypass toggle.
pub const SET_ROW_YOLO_LABEL: &str = "YOLO Auto-Approve Bypass";

/// Setting row description for YOLO bypass toggle.
pub const SET_ROW_YOLO_DESC: &str =
    "Bypasses interactive write and command prompts (equivalent to /yolo on)";

/// Section title for 17-scheme euv-ui theme and runtime chrome settings.
pub const SET_SEC_APPEARANCE_TITLE: &str = "Theme Mode & Motion";

/// Section subtitle for appearance settings.
pub const SET_SEC_APPEARANCE_SUB: &str = "Synchronized live across all 34 light/dark theme pairs and persisted to ~/.euv-agent/preferences.json";

/// Section title for the 17-Scheme live preview swatch grid.
pub const SET_SEC_SCHEMES_TITLE: &str = "17 Design Schemes";

/// Section subtitle for the 17-Scheme live preview swatch grid.
pub const SET_SEC_SCHEMES_SUB: &str =
    "Live color preview swatches resolved directly from ThemeTokens::resolve";

/// Section title for geometry, density, corner radius, and font scale controls.
pub const SET_SEC_GEOMETRY_TITLE: &str = "Density, Radius & Typography";

/// Setting row label for Light/Dark mode toggle.
pub const SET_ROW_DARK_LABEL: &str = "Dark Mode";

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
pub const SET_SEC_LAYOUT_TITLE: &str = "Reading Lane & Panes";

/// Section subtitle for workspace layout customization.
pub const SET_SEC_LAYOUT_SUB: &str =
    "Tune chat reading width, sidebar width, and default desktop panes";

/// Field label for reading lane width selector.
pub const SET_FIELD_LANE_LABEL: &str = "Reading Lane Width (720 / 840 / 1040 / Full)";

/// Segmented option label for compact 720px reading lane.
pub const SET_OPT_LANE_COMPACT: &str = "Compact";

/// Segmented option label for standard 840px reading lane.
pub const SET_OPT_LANE_STANDARD: &str = "Standard";

/// Segmented option label for wide 1040px reading lane.
pub const SET_OPT_LANE_WIDE: &str = "Wide";

/// Segmented option label for full 100% reading lane.
pub const SET_OPT_LANE_FULL: &str = "Full";

/// Field label for sidebar width presets selector.
pub const SET_FIELD_SIDEBAR_LABEL: &str = "Desktop Sidebar Width";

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
pub const SET_ROW_LEFT_PANE_LABEL: &str = "Open Left Sidebar on Startup";

/// Setting row description for default left sidebar open toggle.
pub const SET_ROW_LEFT_PANE_DESC: &str =
    "Show conversation threads and plugin navigation on launch";

/// Setting row label for default right explorer open toggle.
pub const SET_ROW_RIGHT_PANE_LABEL: &str = "Open Right Code Explorer on Startup";

/// Setting row description for default right explorer open toggle.
pub const SET_ROW_RIGHT_PANE_DESC: &str = "Show workspace file tree on desktop and tablet launch";

/// Section title for telemetry visibility toggles.
pub const SET_SEC_TELEMETRY_TITLE: &str = "Telemetry Visibility";

/// Section subtitle for telemetry visibility toggles.
pub const SET_SEC_TELEMETRY_SUB: &str =
    "Choose which live token, elapsed time, and context indicators appear in Chat";

/// Setting row label for elapsed generation timer visibility.
pub const SET_ROW_TELE_ELAPSED_LABEL: &str = "Elapsed Generation Timer";

/// Setting row description for elapsed generation timer visibility.
pub const SET_ROW_TELE_ELAPSED_DESC: &str =
    "Show turn duration inside the composer telemetry readout";

/// Setting row label for composer token and context % visibility.
pub const SET_ROW_TELE_COMPOSER_LABEL: &str = "Composer Tokens & Context %";

/// Setting row description for composer token and context % visibility.
pub const SET_ROW_TELE_COMPOSER_DESC: &str =
    "Display live token totals and context budget left of Send";

/// Setting row label for per-message hover token usage visibility.
pub const SET_ROW_TELE_MSG_LABEL: &str = "Per-Message Hover Token Usage";

/// Setting row description for per-message hover token usage visibility.
pub const SET_ROW_TELE_MSG_DESC: &str =
    "Show prompt and completion token metrics when hovering messages";

/// Setting row label for active skills badge visibility.
pub const SET_ROW_TELE_SKILLS_LABEL: &str = "Active Skills & Context Badge";

/// Setting row description for active skills badge visibility.
pub const SET_ROW_TELE_SKILLS_DESC: &str =
    "Display loaded progressive skills count in workspace status";

/// Button label resetting all customization preferences to factory defaults.
pub const SET_BTN_RESET_DEFAULTS: &str = "Reset Defaults";

/// Section title for custom system persona configuration.
pub const SET_SEC_PERSONA_TITLE: &str = "Custom System Persona";

/// Section subtitle explaining strictly zero built-in prompt injection.
pub const SET_SEC_PERSONA_SUB: &str = "Strictly empty by default (0 built-in prompts). Add optional instructions appended only when non-empty.";

/// Field label for custom system persona editor.
pub const SET_FIELD_PERSONA_LABEL: &str = "System Instructions";

/// Placeholder for custom system persona textarea.
pub const SET_FIELD_PERSONA_PLACEHOLDER: &str = "Leave empty for 0 built-in prompts, or enter preferred coding style, language, and review conventions...";

/// Guidance caption explaining zero built-in prompt transparency.
pub const SET_PERSONA_GUIDANCE: &str = "Persisted locally in ~/.euv-agent/preferences.json. Clearing this box restores strictly 0 built-in system prompts.";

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
