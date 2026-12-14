/// Embedded English (`en`) translation catalog JSON.
pub const LOCALE_JSON_EN: &str = include_str!("../../assets/locales/en.json");

/// Embedded Simplified Chinese (`zh-CN`) translation catalog JSON.
pub const LOCALE_JSON_ZH_CN: &str = include_str!("../../assets/locales/zh-CN.json");

/// Embedded Traditional Chinese (`zh-TW`) translation catalog JSON.
pub const LOCALE_JSON_ZH_TW: &str = include_str!("../../assets/locales/zh-TW.json");

/// Embedded Japanese (`ja`) translation catalog JSON.
pub const LOCALE_JSON_JA: &str = include_str!("../../assets/locales/ja.json");

/// Embedded Korean (`ko`) translation catalog JSON.
pub const LOCALE_JSON_KO: &str = include_str!("../../assets/locales/ko.json");

/// Embedded Spanish (`es`) translation catalog JSON.
pub const LOCALE_JSON_ES: &str = include_str!("../../assets/locales/es.json");

/// Embedded French (`fr`) translation catalog JSON.
pub const LOCALE_JSON_FR: &str = include_str!("../../assets/locales/fr.json");

/// Embedded German (`de`) translation catalog JSON.
pub const LOCALE_JSON_DE: &str = include_str!("../../assets/locales/de.json");

/// Embedded Portuguese (`pt`) translation catalog JSON.
pub const LOCALE_JSON_PT: &str = include_str!("../../assets/locales/pt.json");

/// Embedded Russian (`ru`) translation catalog JSON.
pub const LOCALE_JSON_RU: &str = include_str!("../../assets/locales/ru.json");

/// Embedded Arabic (`ar`) translation catalog JSON.
pub const LOCALE_JSON_AR: &str = include_str!("../../assets/locales/ar.json");

/// Environment variable overriding detected OS locale (populated by Android host and tests).
pub const I18N_ENV_APP_LOCALE: &str = "EUV_AGENT_LOCALE";

/// POSIX environment variable checked first for locale overrides.
pub const I18N_ENV_LC_ALL: &str = "LC_ALL";

/// POSIX environment variable checked for message localization.
pub const I18N_ENV_LC_MESSAGES: &str = "LC_MESSAGES";

/// POSIX default environment variable carrying OS language tag.
pub const I18N_ENV_LANG: &str = "LANG";

/// GNU colon-separated fallback language preference list environment variable.
pub const I18N_ENV_LANGUAGE: &str = "LANGUAGE";

/// Translation key for the automatic system language option label.
pub const I18N_KEY_LOCALE_AUTO: &str = "locale.auto";

/// Translation key for the automatic system language helper description.
pub const I18N_KEY_LOCALE_AUTO_DESC: &str = "locale.system_default_desc";

/// Translation key for the Settings Language card heading.
pub const I18N_KEY_LOCALE_SECTION_TITLE: &str = "locale.section_title";

/// Translation key for the Settings Language card subtitle.
pub const I18N_KEY_LOCALE_SECTION_SUB: &str = "locale.section_sub";

/// Translation key for the Settings Language selector field label.
pub const I18N_KEY_LOCALE_FIELD_LABEL: &str = "locale.field_label";

/// Translation key for the active detected language caption prefix.
pub const I18N_KEY_LOCALE_ACTIVE_PREFIX: &str = "locale.active_prefix";

/// Translation key for the native display name of English.
pub const I18N_KEY_NATIVE_EN: &str = "locale.native.en";

/// Translation key for the native display name of Simplified Chinese.
pub const I18N_KEY_NATIVE_ZH_CN: &str = "locale.native.zh_cn";

/// Translation key for the native display name of Traditional Chinese.
pub const I18N_KEY_NATIVE_ZH_TW: &str = "locale.native.zh_tw";

/// Translation key for the native display name of Japanese.
pub const I18N_KEY_NATIVE_JA: &str = "locale.native.ja";

/// Translation key for the native display name of Korean.
pub const I18N_KEY_NATIVE_KO: &str = "locale.native.ko";

/// Translation key for the native display name of Spanish.
pub const I18N_KEY_NATIVE_ES: &str = "locale.native.es";

/// Translation key for the native display name of French.
pub const I18N_KEY_NATIVE_FR: &str = "locale.native.fr";

/// Translation key for the native display name of German.
pub const I18N_KEY_NATIVE_DE: &str = "locale.native.de";

/// Translation key for the native display name of Portuguese.
pub const I18N_KEY_NATIVE_PT: &str = "locale.native.pt";

/// Translation key for the native display name of Russian.
pub const I18N_KEY_NATIVE_RU: &str = "locale.native.ru";

/// Translation key for the native display name of Arabic.
pub const I18N_KEY_NATIVE_AR: &str = "locale.native.ar";

/// Translation key for Chat navigation label.
pub const I18N_KEY_NAV_CHAT: &str = "nav.chat";

/// Translation key for Scheduled Tasks navigation label.
pub const I18N_KEY_NAV_SCHEDULES: &str = "nav.schedules";

/// Translation key for Terminal navigation label.
pub const I18N_KEY_NAV_TERMINAL: &str = "nav.terminal";

/// Translation key for Exec tab label.
pub const I18N_KEY_NAV_EXEC: &str = "nav.exec";

/// Translation key for Swarm navigation label.
pub const I18N_KEY_NAV_SWARM: &str = "nav.swarm";

/// Translation key for Skills & MCP navigation label.
pub const I18N_KEY_NAV_SKILLS: &str = "nav.skills";

/// Translation key for Rules tab label.
pub const I18N_KEY_NAV_RULES: &str = "nav.rules";

/// Translation key for Plugins navigation label.
pub const I18N_KEY_NAV_PLUGINS: &str = "nav.plugins";

/// Translation key for Analytics navigation label.
pub const I18N_KEY_NAV_ANALYTICS: &str = "nav.analytics";

/// Translation key for Models button label.
pub const I18N_KEY_NAV_MODELS: &str = "nav.models";

/// Translation key for Settings button label.
pub const I18N_KEY_NAV_SETTINGS: &str = "nav.settings";

/// Translation key for Voice label.
pub const I18N_KEY_NAV_VOICE: &str = "nav.voice";

/// Translation key for sidebar new thread button.
pub const I18N_KEY_SIDEBAR_NEW_THREAD: &str = "sidebar.new_thread";

/// Translation key for sidebar workspace section title.
pub const I18N_KEY_SIDEBAR_WORKSPACE: &str = "sidebar.workspace";

/// Translation key for sidebar threads section title.
pub const I18N_KEY_SIDEBAR_THREADS: &str = "sidebar.threads";

/// Translation key for empty sidebar threads message.
pub const I18N_KEY_SIDEBAR_EMPTY_THREADS: &str = "sidebar.empty_threads";

/// Translation key for sidebar message count suffix.
pub const I18N_KEY_SIDEBAR_MSGS_SUFFIX: &str = "sidebar.msgs_suffix";

/// Translation key for sidebar approval badge.
pub const I18N_KEY_SIDEBAR_STATUS_APPROVAL: &str = "sidebar.status_approval";

/// Translation key for sidebar running status.
pub const I18N_KEY_SIDEBAR_STATUS_RUNNING: &str = "sidebar.status_running";

/// Translation key for sidebar failed status.
pub const I18N_KEY_SIDEBAR_STATUS_FAILED: &str = "sidebar.status_failed";

/// Translation key for topbar threads button.
pub const I18N_KEY_SHELL_BTN_HISTORY: &str = "shell.btn_history";

/// Translation key for topbar files button.
pub const I18N_KEY_SHELL_BTN_FILES: &str = "shell.btn_files";

/// Translation key for topbar models button.
pub const I18N_KEY_SHELL_BTN_MODELS: &str = "shell.btn_models";

/// Translation key for topbar settings button.
pub const I18N_KEY_SHELL_BTN_SETTINGS: &str = "shell.btn_settings";

/// Translation key for topbar theme button.
pub const I18N_KEY_SHELL_BTN_THEME: &str = "shell.btn_theme";

/// Translation key for topbar command palette button.
pub const I18N_KEY_SHELL_BTN_PALETTE: &str = "shell.btn_palette";

/// Translation key for topbar home button.
pub const I18N_KEY_SHELL_BTN_HOME_CHAT: &str = "shell.btn_home_chat";

/// Translation key for topbar new chat button.
pub const I18N_KEY_SHELL_BTN_NEW_CHAT: &str = "shell.btn_new_chat";

/// Translation key for history drawer title.
pub const I18N_KEY_SHELL_DRAWER_HISTORY: &str = "shell.drawer_history";

/// Translation key for files drawer title.
pub const I18N_KEY_SHELL_DRAWER_FILES: &str = "shell.drawer_files";

/// Translation key for settings modal title.
pub const I18N_KEY_SHELL_MODAL_SETTINGS: &str = "shell.modal_settings";

/// Translation key for new chat target picker title.
pub const I18N_KEY_SHELL_PICKER_TITLE: &str = "shell.picker_title";

/// Translation key for local device option title.
pub const I18N_KEY_SHELL_PICKER_LOCAL_TITLE: &str = "shell.picker_local_title";

/// Translation key for local device option subtitle.
pub const I18N_KEY_SHELL_PICKER_LOCAL_SUB: &str = "shell.picker_local_sub";

/// Translation key for pair new PC action.
pub const I18N_KEY_SHELL_PICKER_PAIR_NEW: &str = "shell.picker_pair_new";

/// Translation key for chat welcome headline.
pub const I18N_KEY_CHAT_WELCOME: &str = "chat.welcome_headline";

/// Translation key for chat quick-connect card title.
pub const I18N_KEY_CHAT_QC_TITLE: &str = "chat.qc_title";

/// Translation key for chat quick-connect card subtitle.
pub const I18N_KEY_CHAT_QC_SUB: &str = "chat.qc_sub";

/// Translation key for chat configure model button.
pub const I18N_KEY_CHAT_BTN_CONFIG_MODEL: &str = "chat.btn_configure_model";

/// Translation key for Explore Diff starter title.
pub const I18N_KEY_CHAT_STARTER_DIFF_TITLE: &str = "chat.starter_diff_title";

/// Translation key for Explore Diff starter description.
pub const I18N_KEY_CHAT_STARTER_DIFF_DESC: &str = "chat.starter_diff_desc";

/// Translation key for DeepSearch starter title.
pub const I18N_KEY_CHAT_STARTER_SEARCH_TITLE: &str = "chat.starter_search_title";

/// Translation key for DeepSearch starter description.
pub const I18N_KEY_CHAT_STARTER_SEARCH_DESC: &str = "chat.starter_search_desc";

/// Translation key for Long-Term Memory starter title.
pub const I18N_KEY_CHAT_STARTER_MEMORY_TITLE: &str = "chat.starter_memory_title";

/// Translation key for Long-Term Memory starter description.
pub const I18N_KEY_CHAT_STARTER_MEMORY_DESC: &str = "chat.starter_memory_desc";

/// Translation key for Plugins starter title.
pub const I18N_KEY_CHAT_STARTER_PLUGINS_TITLE: &str = "chat.starter_plugins_title";

/// Translation key for Plugins starter description.
pub const I18N_KEY_CHAT_STARTER_PLUGINS_DESC: &str = "chat.starter_plugins_desc";

/// Translation key for chat composer placeholder.
pub const I18N_KEY_COMPOSER_PLACEHOLDER: &str = "composer.placeholder";

/// Translation key for composer dictate button.
pub const I18N_KEY_COMPOSER_DICTATE: &str = "composer.dictate";

/// Translation key for composer recording status.
pub const I18N_KEY_COMPOSER_RECORDING: &str = "composer.recording";

/// Translation key for composer transcribing status.
pub const I18N_KEY_COMPOSER_TRANSCRIBING: &str = "composer.transcribing";

/// Translation key for composer voice call button.
pub const I18N_KEY_COMPOSER_VOICE_CALL: &str = "composer.voice_call";

/// Translation key for composer queue mode pill.
pub const I18N_KEY_COMPOSER_QUEUE: &str = "composer.queue";

/// Translation key for composer interrupt mode pill.
pub const I18N_KEY_COMPOSER_INTERRUPT: &str = "composer.interrupt";

/// Translation key for export button label.
pub const I18N_KEY_EXPORT_BTN: &str = "export.btn_label";

/// Translation key for explorer pane title.
pub const I18N_KEY_EXPLORER_TITLE: &str = "explorer.title";

/// Translation key for explorer filter placeholder.
pub const I18N_KEY_EXPLORER_FILTER: &str = "explorer.filter_placeholder";

/// Translation key for explorer empty no matches text.
pub const I18N_KEY_EXPLORER_NO_MATCHES: &str = "explorer.no_matches";

/// Translation key for explorer footer prompt.
pub const I18N_KEY_EXPLORER_FOOTER: &str = "explorer.footer_no_file";

/// Translation key for explorer switch button.
pub const I18N_KEY_EXPLORER_SWITCH: &str = "explorer.btn_switch";

/// Translation key for explorer open button.
pub const I18N_KEY_EXPLORER_OPEN: &str = "explorer.btn_open";

/// Translation key for explorer browse button.
pub const I18N_KEY_EXPLORER_BROWSE: &str = "explorer.btn_browse";

/// Translation key for explorer recent caption.
pub const I18N_KEY_EXPLORER_RECENT: &str = "explorer.recent";

/// Translation key for explorer code tab.
pub const I18N_KEY_EXPLORER_CODE: &str = "explorer.mode_code";

/// Translation key for explorer diff tab.
pub const I18N_KEY_EXPLORER_DIFF: &str = "explorer.mode_diff";

/// Translation key for explorer read-only badge.
pub const I18N_KEY_EXPLORER_READONLY: &str = "explorer.badge_readonly";

/// Translation key for explorer close button.
pub const I18N_KEY_EXPLORER_CLOSE: &str = "explorer.btn_close";

/// Translation key for settings Theme tab.
pub const I18N_KEY_SET_TAB_THEME: &str = "settings.tab_appearance";

/// Translation key for settings Agent & Context tab.
pub const I18N_KEY_SET_TAB_CONTEXT: &str = "settings.tab_persona";

/// Translation key for settings System & Pairing tab.
pub const I18N_KEY_SET_TAB_PEER: &str = "settings.tab_peer";

/// Translation key for settings Theme section title.
pub const I18N_KEY_SET_SEC_THEME: &str = "settings.sec_theme";

/// Translation key for settings Theme section subtitle.
pub const I18N_KEY_SET_SEC_THEME_SUB: &str = "settings.sec_theme_sub";

/// Translation key for settings Schemes section title.
pub const I18N_KEY_SET_SEC_SCHEMES: &str = "settings.sec_schemes";

/// Translation key for settings Schemes section subtitle.
pub const I18N_KEY_SET_SEC_SCHEMES_SUB: &str = "settings.sec_schemes_sub";

/// Translation key for settings Color Mode row.
pub const I18N_KEY_SET_ROW_DARK: &str = "settings.row_dark";

/// Translation key for settings Color Mode description.
pub const I18N_KEY_SET_ROW_DARK_DESC: &str = "settings.row_dark_desc";

/// Translation key for settings Reset Defaults button.
pub const I18N_KEY_SET_BTN_RESET: &str = "settings.btn_reset";

/// Translation key for Pair local host section title.
pub const I18N_KEY_PAIR_SEC_HOST: &str = "pair.sec_host";

/// Translation key for Pair remote peer section title.
pub const I18N_KEY_PAIR_SEC_REMOTE: &str = "pair.sec_remote";

/// Translation key for A2A protocol section title.
pub const I18N_KEY_PAIR_SEC_A2A: &str = "pair.sec_a2a";

/// Translation key for Models endpoint section title.
pub const I18N_KEY_MODELS_EDITOR: &str = "models.sec_editor";

/// Translation key for Models empty title.
pub const I18N_KEY_MODELS_EMPTY_TITLE: &str = "models.empty_title";

/// Translation key for Skills managed section title.
pub const I18N_KEY_SKILLS_MGR_TITLE: &str = "skills.mgr_title";

/// Translation key for Skills tab label.
pub const I18N_KEY_SKILLS_TAB_SKILLS: &str = "skills.tab_skills";

/// Translation key for Skills MCP tab label.
pub const I18N_KEY_SKILLS_TAB_MCP: &str = "skills.tab_mcp";

/// Translation key for Plugins subtitle.
pub const I18N_KEY_PLUGINS_SUBTITLE: &str = "plugins.page_subtitle";

/// Translation key for Plugins search placeholder.
pub const I18N_KEY_PLUGINS_SEARCH: &str = "plugins.search_placeholder";

/// Translation key for Plugins dynamic import studio title.
pub const I18N_KEY_PLUGINS_STUDIO: &str = "plugins.studio_title";

/// Translation key for Schedules new task button.
pub const I18N_KEY_SCHEDULES_BTN_NEW: &str = "schedules.btn_new";

/// Translation key for Schedules configured list section.
pub const I18N_KEY_SCHEDULES_SEC_LIST: &str = "schedules.sec_list";

/// Translation key for Schedules empty title.
pub const I18N_KEY_SCHEDULES_EMPTY: &str = "schedules.empty_title";

/// Translation key for Logs policy section title.
pub const I18N_KEY_LOGS_SEC_POLICY: &str = "logs.sec_policy";

/// Translation key for Logs run command section title.
pub const I18N_KEY_LOGS_SEC_RUN: &str = "logs.sec_run";

/// Translation key for Logs execute button.
pub const I18N_KEY_LOGS_BTN_RUN: &str = "logs.btn_run";

/// Translation key for Logs audit stream section title.
pub const I18N_KEY_LOGS_SEC_STREAM: &str = "logs.sec_stream";

/// Translation key for Analytics all models filter chip.
pub const I18N_KEY_ANALYTICS_FILTER_ALL: &str = "analytics.filter_all";

/// Translation key for Analytics total tokens KPI label.
pub const I18N_KEY_ANALYTICS_KPI_TOKENS: &str = "analytics.kpi_tokens";

/// Translation key for Analytics sessions and turns KPI label.
pub const I18N_KEY_ANALYTICS_KPI_TURNS: &str = "analytics.kpi_turns";

/// Translation key for Analytics tools and latency KPI label.
pub const I18N_KEY_ANALYTICS_KPI_TOOLS: &str = "analytics.kpi_tools";

/// Translation key for Analytics top model KPI label.
pub const I18N_KEY_ANALYTICS_KPI_MODEL: &str = "analytics.kpi_model";

/// Translation key for Analytics trend section title.
pub const I18N_KEY_ANALYTICS_SEC_TREND: &str = "analytics.sec_trend";

/// Translation key for Analytics heatmap section title.
pub const I18N_KEY_ANALYTICS_SEC_HEATMAP: &str = "analytics.sec_heatmap";

/// Translation key for Analytics models section title.
pub const I18N_KEY_ANALYTICS_SEC_MODELS: &str = "analytics.sec_models";

/// Translation key for Analytics sessions section title.
pub const I18N_KEY_ANALYTICS_SEC_SESSIONS: &str = "analytics.sec_sessions";

/// Translation key for Command Palette search placeholder.
pub const I18N_KEY_PALETTE_PLACEHOLDER: &str = "palette.placeholder";

/// Translation key for Command Palette empty state message.
pub const I18N_KEY_PALETTE_EMPTY: &str = "palette.empty";

/// Translation key for Command Palette views heading.
pub const I18N_KEY_PALETTE_SEC_VIEWS: &str = "palette.sec_views";

/// Translation key for Command Palette commands heading.
pub const I18N_KEY_PALETTE_SEC_COMMANDS: &str = "palette.sec_commands";

/// Translation key for Command Palette plugins heading.
pub const I18N_KEY_PALETTE_SEC_PLUGINS: &str = "palette.sec_plugins";

/// Translation key for Command Palette models heading.
pub const I18N_KEY_PALETTE_SEC_MODELS: &str = "palette.sec_models";

/// Translation key for Command Palette actions heading.
pub const I18N_KEY_PALETTE_SEC_ACTIONS: &str = "palette.sec_actions";

/// Translation key for settings Workspace section title.
pub const I18N_KEY_SET_SEC_WORKSPACE: &str = "settings.sec_workspace";

/// Translation key for settings Panes section title.
pub const I18N_KEY_SET_SEC_PANES: &str = "settings.sec_panes";

/// Translation key for settings Telemetry section title.
pub const I18N_KEY_SET_SEC_TELEMETRY: &str = "settings.sec_telemetry";

/// Translation key for settings Persona section title.
pub const I18N_KEY_SET_SEC_PERSONA: &str = "settings.sec_persona";

/// Translation key for settings Auto-Compact section title.
pub const I18N_KEY_SET_SEC_COMPACT: &str = "settings.sec_compact";

/// Translation key for settings Storage section title.
pub const I18N_KEY_SET_SEC_STORAGE: &str = "settings.sec_storage";

/// Translation key for settings Safety section title.
pub const I18N_KEY_SET_SEC_SAFETY: &str = "settings.sec_safety";

/// Translation key for Models modal title.
pub const I18N_KEY_MODELS_TITLE: &str = "models.modal_title";

/// Translation key for Models saved profiles section.
pub const I18N_KEY_MODELS_SAVED: &str = "models.sec_saved";

/// Translation key for Models save button.
pub const I18N_KEY_MODELS_SAVE: &str = "models.btn_save";

/// Translation key for Skills page title.
pub const I18N_KEY_SKILLS_TITLE: &str = "skills.page_title";

/// Translation key for Plugins page title.
pub const I18N_KEY_PLUGINS_TITLE: &str = "plugins.page_title";

/// Translation key for Schedules page title.
pub const I18N_KEY_SCHEDULES_TITLE: &str = "schedules.page_title";

/// Translation key for Pair host section title.
pub const I18N_KEY_PAIR_QR_HOST: &str = "pair.sec_qr_host";

/// Translation key for Pair with PC section title.
pub const I18N_KEY_PAIR_PC_TITLE: &str = "pair.sec_pair_pc";

/// Translation key for Voice Call download button.
pub const I18N_KEY_VOICE_DOWNLOAD: &str = "voice.btn_download";

/// Translation key for Voice Call downloading button.
pub const I18N_KEY_VOICE_DOWNLOADING: &str = "voice.btn_downloading";

/// Translation key for Voice Call empty caption.
pub const I18N_KEY_VOICE_EMPTY_CAPTION: &str = "voice.empty_caption";

/// Translation key for Voice Call muted caption.
pub const I18N_KEY_VOICE_MUTED_CAPTION: &str = "voice.muted_caption";

/// Translation key for Voice Call Speaker toggle button.
pub const I18N_KEY_VOICE_BTN_SPEAKER: &str = "voice.btn_speaker";

/// Translation key for Voice Call Earpiece audio route caption.
pub const I18N_KEY_VOICE_BTN_EARPIECE: &str = "voice.btn_earpiece";

/// Translation key for Voice Call Headphones audio route caption.
pub const I18N_KEY_VOICE_BTN_HEADPHONES: &str = "voice.btn_headphones";

/// Translation key for Voice Call Bluetooth audio route caption.
pub const I18N_KEY_VOICE_BTN_BLUETOOTH: &str = "voice.btn_bluetooth";

/// Translation key for Voice Call End button.
pub const I18N_KEY_VOICE_BTN_END: &str = "voice.btn_end";

/// Translation key for Voice Call Mute button.
pub const I18N_KEY_VOICE_BTN_MUTE: &str = "voice.btn_mute";

/// Translation key for Voice Call Unmute button.
pub const I18N_KEY_VOICE_BTN_UNMUTE: &str = "voice.btn_unmute";

/// Translation key for Voice Call Minimize button.
pub const I18N_KEY_VOICE_BTN_MINIMIZE: &str = "voice.btn_minimize";

/// Translation key for Voice Call floating mini-pill restore button.
pub const I18N_KEY_VOICE_RETURN_TO_CALL: &str = "voice.return_to_call";

/// Translation key for Logs page title.
pub const I18N_KEY_LOGS_TITLE: &str = "logs.page_title";

/// Translation key for Analytics page title.
pub const I18N_KEY_ANALYTICS_TITLE: &str = "analytics.page_title";

/// Translation key for Command Palette title.
pub const I18N_KEY_PALETTE_TITLE: &str = "palette.title";

/// Translation key for Swarm page title.
pub const I18N_KEY_SWARM_TITLE: &str = "swarm.page_title";

/// Translation key for locale updated status notice.
pub const I18N_KEY_STATUS_LOCALE_UPDATED: &str = "status.locale_updated";

/// Translation key for live Camera toggle button and badge.
pub const I18N_KEY_VISION_CAMERA: &str = "vision.camera";

/// Translation key for live Screen Share toggle button and badge.
pub const I18N_KEY_VISION_SCREEN_SHARE: &str = "vision.screen_share";

/// Translation key for Front camera lens facing badge.
pub const I18N_KEY_VISION_FRONT: &str = "vision.front";

/// Translation key for Back camera lens facing badge.
pub const I18N_KEY_VISION_BACK: &str = "vision.back";

/// Translation key for 1-click Flip Camera action button.
pub const I18N_KEY_VISION_FLIP: &str = "vision.flip";

/// Translation key for 1-click Snap live frame action button.
pub const I18N_KEY_VISION_SNAP: &str = "vision.snap";

/// Translation key for 1-click Stop live capture action button.
pub const I18N_KEY_VISION_STOP: &str = "vision.stop";

/// Translation key for in-progress live capture caption.
pub const I18N_KEY_VISION_CAPTURING: &str = "vision.capturing";

/// Translation key for active live vision attachment hint.
pub const I18N_KEY_VISION_LIVE_HINT: &str = "vision.live_attached_hint";

/// Translation key for Settings Output Display Level section heading.
pub const I18N_KEY_SET_SEC_OUTPUT_LEVEL: &str = "settings.sec_output_level";

/// Translation key for `ChatOutputLevel::AiOnly` short option label.
pub const I18N_KEY_SET_OUTPUT_AI_ONLY: &str = "settings.output_level_ai_only";

/// Translation key for `ChatOutputLevel::ToolCalls` short option label.
pub const I18N_KEY_SET_OUTPUT_TOOL_CALLS: &str = "settings.output_level_tool_calls";

/// Translation key for `ChatOutputLevel::FullProcess` short option label.
pub const I18N_KEY_SET_OUTPUT_FULL_PROCESS: &str = "settings.output_level_full_process";

/// Translation key for `ChatOutputLevel::AiOnly` full explanation description.
pub const I18N_KEY_SET_OUTPUT_AI_ONLY_DESC: &str = "settings.output_level_ai_only_desc";

/// Translation key for `ChatOutputLevel::ToolCalls` full explanation description.
pub const I18N_KEY_SET_OUTPUT_TOOL_CALLS_DESC: &str = "settings.output_level_tool_calls_desc";

/// Translation key for `ChatOutputLevel::FullProcess` full explanation description.
pub const I18N_KEY_SET_OUTPUT_FULL_PROCESS_DESC: &str = "settings.output_level_full_process_desc";

/// Translation key for Chat inspector quick-cycle Output Display Level accessible label.
pub const I18N_KEY_CHAT_OUTPUT_LEVEL_A11Y: &str = "chat.chip_output_level_a11y";

/// Translation key for root double-back exit confirmation toast message.
pub const I18N_KEY_SHELL_DOUBLE_BACK_EXIT: &str = "shell.double_back_exit_prompt";

/// Translation key for Export Conversation sheet modal title.
pub const I18N_KEY_EXPORT_MODAL_TITLE: &str = "export.modal_title";

/// Translation key for Export sheet format selector label.
pub const I18N_KEY_EXPORT_FORMAT_LABEL: &str = "export.format_label";

/// Translation key for Markdown export format option.
pub const I18N_KEY_EXPORT_FORMAT_MD: &str = "export.format_markdown";

/// Translation key for JSON export format option.
pub const I18N_KEY_EXPORT_FORMAT_JSON: &str = "export.format_json";

/// Translation key for Export sheet privacy redaction guarantee title.
pub const I18N_KEY_EXPORT_REDACTION_GUARANTEE: &str = "export.redaction_guarantee";

/// Translation key for Export sheet redacted preview heading.
pub const I18N_KEY_EXPORT_PREVIEW_LABEL: &str = "export.preview_label";

/// Translation key for Export sheet Copy button.
pub const I18N_KEY_EXPORT_BTN_COPY: &str = "export.btn_copy";

/// Translation key for Export sheet Copied confirmation label.
pub const I18N_KEY_EXPORT_BTN_COPIED: &str = "export.btn_copied";

/// Translation key for Export sheet Save to File button.
pub const I18N_KEY_EXPORT_BTN_SAVE: &str = "export.btn_save";

/// Translation key for Export sheet native Share button.
pub const I18N_KEY_EXPORT_BTN_SHARE: &str = "export.btn_share";

/// Translation key for Export copied status notice.
pub const I18N_KEY_EXPORT_COPIED_NOTICE: &str = "export.copied_notice";

/// Translation key for Export shared status notice.
pub const I18N_KEY_EXPORT_SHARED_NOTICE: &str = "export.shared_notice";

/// Translation key for Attach File sheet modal title.
pub const I18N_KEY_ATTACH_MODAL_TITLE: &str = "attach.modal_title";

/// Translation key for Attach File sheet native OS picker button.
pub const I18N_KEY_ATTACH_BTN_SYSTEM: &str = "attach.btn_system_picker";

/// Translation key for Attach File sheet workspace files heading.
pub const I18N_KEY_ATTACH_WORKSPACE_FILES: &str = "attach.workspace_files";

/// Translation key for Attach File sheet empty workspace message.
pub const I18N_KEY_ATTACH_EMPTY_WORKSPACE: &str = "attach.empty_workspace";

/// Translation key for Hold-to-Talk short-tap hint instructing the user to press and hold.
pub const I18N_KEY_VOICE_HOLD_TO_SPEAK: &str = "voice.hold_to_speak_hint";

/// Translation key for Hold-to-Talk active recording status hint.
pub const I18N_KEY_VOICE_RECORDING_HOLD: &str = "voice.recording_hold_hint";

/// Translation key for automatic Voice Call greeting prompt dispatched on call connect.
pub const I18N_KEY_VOICE_CALL_AUTO_GREETING: &str = "voice.call_auto_greeting";

/// Translation key for history multi-select selected thread count label template.
pub const I18N_KEY_HISTORY_MULTI_SELECTED_COUNT: &str = "history.multi_selected_count";

/// Translation key for history multi-select Select All button label.
pub const I18N_KEY_HISTORY_SELECT_ALL: &str = "history.select_all";

/// Translation key for history multi-select Deselect All button label.
pub const I18N_KEY_HISTORY_DESELECT_ALL: &str = "history.deselect_all";

/// Translation key for history multi-select Delete button label template.
pub const I18N_KEY_HISTORY_DELETE_SELECTED: &str = "history.delete_selected";

/// Translation key for history multi-select Cancel button label.
pub const I18N_KEY_HISTORY_CANCEL_SELECT: &str = "history.cancel_select";

/// Translation key for subtle sidebar hint telling users they can right-click or long-press threads.
pub const I18N_KEY_HISTORY_LONG_PRESS_HINT: &str = "history.long_press_hint";

/// Context menu action label for deleting a single conversation thread from the sidebar.
pub const I18N_KEY_HISTORY_CTX_DELETE: &str = "history.ctx_delete";

/// Context menu action label for entering multi-select batch management from a thread row.
pub const I18N_KEY_HISTORY_CTX_SELECT: &str = "history.ctx_select";

/// Context menu action label for exporting a conversation thread directly from the sidebar.
pub const I18N_KEY_HISTORY_CTX_EXPORT: &str = "history.ctx_export";

/// Translation key for live running tool-call burst summary bar template (`{tool}`, `{done}`, `{total}`, `{duration}`).
pub const I18N_KEY_CHAT_CALL_BURST_RUNNING: &str = "chat.call_burst_running";

/// Translation key for completed tool-call burst summary bar template (`{total}`, `{duration}`).
pub const I18N_KEY_CHAT_CALL_BURST_COMPLETED: &str = "chat.call_burst_completed";

/// Translation key for completed tool-call burst summary bar with failures (`{total}`, `{failed}`, `{duration}`).
pub const I18N_KEY_CHAT_CALL_BURST_FAILED: &str = "chat.call_burst_failed";

/// Translation key for accessible toggle label on a grouped tool-call burst drawer (`{total}`).
pub const I18N_KEY_CHAT_CALL_BURST_EXPAND_A11Y: &str = "chat.call_burst_expand_a11y";

/// Translation key for the floating capsule button jumping back to the latest streaming messages.
pub const I18N_KEY_CHAT_JUMP_TO_LATEST: &str = "chat.jump_to_latest";

/// Translation key for the accessibility label of the floating Jump to Latest button.
pub const I18N_KEY_CHAT_JUMP_TO_LATEST_A11Y: &str = "chat.jump_to_latest_a11y";

/// Translation key for the Chat Inspector Strip chip opening the live Agent Call Topology Graph.
pub const I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_CHIP: &str = "chat.inspector_topology_chip";

/// Translation key for the drawer title of the live Agent Call Topology Graph.
pub const I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_TITLE: &str = "chat.inspector_topology_title";

/// Translation key for the accessibility label of the Agent Call Topology chip.
pub const I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_A11Y: &str = "chat.inspector_topology_a11y";

/// Translation key for the empty-state guidance inside the Agent Call Topology drawer.
pub const I18N_KEY_CHAT_TOPOLOGY_EMPTY_HINT: &str = "chat.topology_empty_hint";

/// Translation key for the live activity status badge inside the Agent Call Topology header.
pub const I18N_KEY_CHAT_TOPOLOGY_LIVE_BADGE: &str = "chat.topology_live_badge";

/// Translation key for the Fullscreen / Expand button inside the Agent Call Topology panel header.
pub const I18N_KEY_TOPOLOGY_FULLSCREEN: &str = "chat.topology_fullscreen";

/// Translation key for the accessibility label of the Agent Call Topology Fullscreen button.
pub const I18N_KEY_TOPOLOGY_FULLSCREEN_A11Y: &str = "chat.topology_fullscreen_a11y";

/// Translation key for the Close button inside the fullscreen Agent Call Topology viewer.
pub const I18N_KEY_TOPOLOGY_FULLSCREEN_CLOSE: &str = "chat.topology_fullscreen_close";

/// Translation key for the live node/edge summary badge template (`{nodes}`, `{edges}`) in the fullscreen topology header.
pub const I18N_KEY_TOPOLOGY_FULLSCREEN_SUMMARY: &str = "chat.topology_fullscreen_summary";

/// Translation key for the Fullscreen / Expand icon button on every analytics data chart card.
pub const I18N_KEY_CHART_FULLSCREEN: &str = "analytics.chart_fullscreen";

/// Translation key for the accessibility label of the chart Fullscreen button.
pub const I18N_KEY_CHART_FULLSCREEN_A11Y: &str = "analytics.chart_fullscreen_a11y";

/// Translation key for the Close button inside the unified fullscreen chart viewer.
pub const I18N_KEY_CHART_FULLSCREEN_CLOSE: &str = "analytics.chart_fullscreen_close";

/// Translation key for the Chat cold-start interrupted task recovery banner title.
pub const I18N_KEY_RECOVERY_CHAT_TITLE: &str = "recovery.chat_banner_title";

/// Translation key for the Chat cold-start interrupted task detail template (`{steps}`).
pub const I18N_KEY_RECOVERY_CHAT_DETAIL: &str = "recovery.chat_banner_detail";

/// Translation key for the Chat cold-start Resume Task action button.
pub const I18N_KEY_RECOVERY_BTN_RESUME: &str = "recovery.btn_resume_task";

/// Translation key for the Dismiss recovery banner action button.
pub const I18N_KEY_RECOVERY_BTN_DISMISS: &str = "recovery.btn_dismiss";

/// Translation key for the Terminal cold-start restored session banner title.
pub const I18N_KEY_RECOVERY_TERM_TITLE: &str = "recovery.terminal_banner_title";

/// Translation key for the Terminal interrupted running command template (`{cmd}`).
pub const I18N_KEY_RECOVERY_TERM_RUNNING: &str = "recovery.terminal_banner_running";

/// Translation key for the Terminal restored command history template (`{count}`, `{cwd}`).
pub const I18N_KEY_RECOVERY_TERM_RESTORED: &str = "recovery.terminal_banner_restored";

/// Translation key for the Terminal Re-run Command action button.
pub const I18N_KEY_RECOVERY_BTN_RERUN: &str = "recovery.btn_rerun_command";

/// Translation key for Layer 0 (Coordinator) legend label in the Agent Call Topology Graph.
pub const I18N_KEY_CHAT_TOPOLOGY_LEGEND_COORDINATOR: &str = "chat.topology_legend_coordinator";

/// Translation key for Layer 1 (Swarm / A2A) legend label in the Agent Call Topology Graph.
pub const I18N_KEY_CHAT_TOPOLOGY_LEGEND_PEERS: &str = "chat.topology_legend_peers";

/// Translation key for Layer 2 (MCP / Tools) legend label in the Agent Call Topology Graph.
pub const I18N_KEY_CHAT_TOPOLOGY_LEGEND_TOOLS: &str = "chat.topology_legend_tools";

/// Translation key for interactive selection guidance below the Agent Call Topology canvas.
pub const I18N_KEY_CHAT_TOPOLOGY_DETAIL_HINT: &str = "chat.topology_detail_hint";

/// Translation key for selected node call-count and duration summary template (`{count}`, `{duration}`).
pub const I18N_KEY_CHAT_TOPOLOGY_DETAIL_CALLS: &str = "chat.topology_detail_calls";

/// Translation key for selected node failed-call badge template (`{failed}`).
pub const I18N_KEY_CHAT_TOPOLOGY_DETAIL_FAILED: &str = "chat.topology_detail_failed";

/// Translation key for the accessibility label of the live GPU-vector topology canvas.
pub const I18N_KEY_CHAT_TOPOLOGY_CANVAS_A11Y: &str = "chat.topology_canvas_a11y";

/// Translation key for Analytics Input Cache Hit KPI heading.
pub const I18N_KEY_ANALYTICS_KPI_CACHE: &str = "analytics.kpi_cache_hit";

/// Translation key for Analytics cached tokens caption prefix.
pub const I18N_KEY_ANALYTICS_CACHE_CACHED_PREFIX: &str = "analytics.cache_cached_prefix";

/// Translation key for Analytics input tokens suffix on cache hit caption.
pub const I18N_KEY_ANALYTICS_CACHE_INPUT_SUFFIX: &str = "analytics.cache_input_suffix";

/// Translation key for Analytics cache write tokens suffix.
pub const I18N_KEY_ANALYTICS_CACHE_WRITE_SUFFIX: &str = "analytics.cache_write_suffix";

/// Translation key for per-model Analytics cache hit badge prefix.
pub const I18N_KEY_ANALYTICS_MODEL_CACHE_BADGE: &str = "analytics.model_cache_badge";

/// Translation key for Analytics heatmap low-intensity legend label.
pub const I18N_KEY_ANALYTICS_HEATMAP_LESS: &str = "analytics.heatmap_less";

/// Translation key for Analytics heatmap high-intensity legend label.
pub const I18N_KEY_ANALYTICS_HEATMAP_MORE: &str = "analytics.heatmap_more";

/// Translation key for Analytics empty model distribution notice.
pub const I18N_KEY_ANALYTICS_MODELS_EMPTY: &str = "analytics.models_empty";

/// Translation key for Analytics empty sessions notice.
pub const I18N_KEY_ANALYTICS_SESSIONS_EMPTY: &str = "analytics.sessions_empty";

/// Translation key for Analytics model table column heading.
pub const I18N_KEY_ANALYTICS_HDR_MODEL: &str = "analytics.hdr_model";

/// Translation key for Analytics share table column heading.
pub const I18N_KEY_ANALYTICS_HDR_SHARE: &str = "analytics.hdr_share";

/// Translation key for Analytics metrics table column heading.
pub const I18N_KEY_ANALYTICS_HDR_METRICS: &str = "analytics.hdr_metrics";

/// Translation key for Analytics fallback value when no usage has been recorded.
pub const I18N_KEY_ANALYTICS_NONE_YET: &str = "analytics.none_yet";

/// Translation key for unified QR generator card title in Settings.
pub const I18N_KEY_QR_SEC_TITLE: &str = "qr.sec_title";

/// Translation key for QR generator mode 0 (Cross-Device Control).
pub const I18N_KEY_QR_MODE_CONTROL: &str = "qr.mode_control";

/// Translation key for QR generator mode 1 (Full Config Overwrite).
pub const I18N_KEY_QR_MODE_CONFIG_SYNC: &str = "qr.mode_config_sync";

/// Translation key for copying the active QR protocol URI.
pub const I18N_KEY_QR_BTN_COPY_URI: &str = "qr.btn_copy_uri";

/// Translation key for LAN full-config overwrite QR helper caption.
pub const I18N_KEY_QR_HINT_CONFIG_LAN: &str = "qr.hint_config_lan";

/// Translation key for inline offline full-config overwrite QR helper caption.
pub const I18N_KEY_QR_HINT_CONFIG_INLINE: &str = "qr.hint_config_inline";

/// Translation key for oversized inline config QR fallback hint.
pub const I18N_KEY_QR_HINT_CONFIG_TOO_LARGE: &str = "qr.hint_config_too_large";

/// Translation key for unified single-scanner QR section title.
pub const I18N_KEY_QR_SCAN_SEC_TITLE: &str = "qr.scan_sec_title";

/// Translation key for unified QR URI paste input placeholder.
pub const I18N_KEY_QR_SCAN_PLACEHOLDER: &str = "qr.scan_placeholder";

/// Translation key for unified QR URI apply button.
pub const I18N_KEY_QR_BTN_APPLY: &str = "qr.btn_apply";

/// Translation key for unified QR camera scan button.
pub const I18N_KEY_QR_BTN_SCAN: &str = "qr.btn_scan";

/// Translation key for invalid QR protocol error banner prefix.
pub const I18N_KEY_QR_ERR_PARSE_PREFIX: &str = "qr.err_parse_prefix";

/// Translation key for full config overwrite success banner.
pub const I18N_KEY_QR_STATUS_CONFIG_APPLIED: &str = "qr.status_config_applied";

/// Translation key for LAN full config fetch in-progress status banner.
pub const I18N_KEY_QR_STATUS_CONFIG_FETCHING: &str = "qr.status_config_fetching";

/// Translation key for sidebar Capabilities navigation group header.
pub const I18N_KEY_SIDEBAR_GROUP_CAPABILITIES: &str = "sidebar.group_capabilities";

/// Translation key for sidebar System navigation group header.
pub const I18N_KEY_SIDEBAR_GROUP_SYSTEM: &str = "sidebar.group_system";

/// Translation key for Local Workspace threads group header in History pane.
pub const I18N_KEY_SIDEBAR_LOCAL_THREADS: &str = "sidebar.local_threads";

/// Translation key for Remote Devices threads group header in History pane.
pub const I18N_KEY_SIDEBAR_REMOTE_THREADS: &str = "sidebar.remote_threads";

/// Translation key for Chat remote host context bar prefix.
pub const I18N_KEY_CHAT_REMOTE_BAR_PREFIX: &str = "chat.remote_bar_prefix";

/// Translation key for Chat remote host isolation explanation suffix.
pub const I18N_KEY_CHAT_REMOTE_BAR_ISOLATED: &str = "chat.remote_bar_isolated";

/// Translation key for Chat remote host 1-click Return to Local button.
pub const I18N_KEY_CHAT_REMOTE_RETURN_LOCAL: &str = "chat.remote_return_local";

pub(crate) const I18N_FALLBACK_EMPTY: &str = "";
pub(crate) const I18N_LANG_EN: &str = "en";
pub(crate) const I18N_LANG_ZH: &str = "zh";
pub(crate) const I18N_LANG_JA: &str = "ja";
pub(crate) const I18N_LANG_KO: &str = "ko";
pub(crate) const I18N_LANG_ES: &str = "es";
pub(crate) const I18N_LANG_FR: &str = "fr";
pub(crate) const I18N_LANG_DE: &str = "de";
pub(crate) const I18N_LANG_PT: &str = "pt";
pub(crate) const I18N_LANG_RU: &str = "ru";
pub(crate) const I18N_LANG_AR: &str = "ar";
pub(crate) const I18N_SCRIPT_HANT: &str = "hant";
pub(crate) const I18N_REGION_TW: &str = "tw";
pub(crate) const I18N_REGION_HK: &str = "hk";
pub(crate) const I18N_REGION_MO: &str = "mo";
pub(crate) const I18N_TAG_CHT: &str = "cht";
pub(crate) const I18N_LOCALE_C: &str = "c";
pub(crate) const I18N_LOCALE_POSIX: &str = "posix";

#[cfg(target_os = "macos")]
pub(crate) const I18N_MACOS_DEFAULTS_BIN: &str = "defaults";

#[cfg(target_os = "macos")]
pub(crate) const I18N_MACOS_DEFAULTS_READ: &str = "read";

#[cfg(target_os = "macos")]
pub(crate) const I18N_MACOS_DEFAULTS_GLOBAL: &str = "-g";

#[cfg(target_os = "macos")]
pub(crate) const I18N_MACOS_APPLE_LANGUAGES: &str = "AppleLanguages";

#[cfg(target_os = "windows")]
pub(crate) const I18N_WIN_LOCALE_NAME_MAX_LEN: usize = 85;

#[cfg(target_arch = "wasm32")]
pub(crate) const I18N_WASM_PROP_NAVIGATOR: &str = "navigator";

#[cfg(target_arch = "wasm32")]
pub(crate) const I18N_WASM_PROP_LANGUAGE: &str = "language";
