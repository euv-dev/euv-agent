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

/// Translation key for `sidebar.status_done` ("Done").
pub const I18N_KEY_SIDEBAR_STATUS_DONE: &str = "sidebar.status_done";

/// Translation key for `chat.page_title` ("Agent Workspace").
pub const I18N_KEY_CHAT_PAGE_TITLE: &str = "chat.page_title";

/// Translation key for `chat.empty_title` ("No built-in prompts or skills loaded").
pub const I18N_KEY_CHAT_EMPTY_TITLE: &str = "chat.empty_title";

/// Translation key for `chat.empty_subtitle` ("All modes and actions run via / commands: /yolo, /mode, /model set, /mcp, /skills, /run...").
pub const I18N_KEY_CHAT_EMPTY_SUBTITLE: &str = "chat.empty_subtitle";

/// Translation key for `chat.qc_badge` ("Local JSON").
pub const I18N_KEY_CHAT_QC_BADGE: &str = "chat.qc_badge";

/// Translation key for `chat.streaming_live` ("Live").
pub const I18N_KEY_CHAT_STREAMING_LIVE: &str = "chat.streaming_live";

/// Translation key for `chat.btn_clear` ("Clear").
pub const I18N_KEY_CHAT_BTN_CLEAR: &str = "chat.btn_clear";

/// Translation key for `chat.btn_copy` ("Copy").
pub const I18N_KEY_CHAT_BTN_COPY: &str = "chat.btn_copy";

/// Translation key for `chat.btn_copied` ("Copied").
pub const I18N_KEY_CHAT_BTN_COPIED: &str = "chat.btn_copied";

/// Translation key for `chat.btn_send` ("Send").
pub const I18N_KEY_CHAT_BTN_SEND: &str = "chat.btn_send";

/// Translation key for `chat.btn_stop` ("Stop").
pub const I18N_KEY_CHAT_BTN_STOP: &str = "chat.btn_stop";

/// Translation key for `chat.btn_attach` ("Attach").
pub const I18N_KEY_CHAT_BTN_ATTACH: &str = "chat.btn_attach";

/// Translation key for `chat.btn_export` ("Export").
pub const I18N_KEY_CHAT_BTN_EXPORT: &str = "chat.btn_export";

/// Translation key for `composer.speak_latest` ("Speak Latest").
pub const I18N_KEY_COMPOSER_SPEAK_LATEST: &str = "composer.speak_latest";

/// Translation key for `composer.stop_speaking` ("Stop Speaking").
pub const I18N_KEY_COMPOSER_STOP_SPEAKING: &str = "composer.stop_speaking";

/// Translation key for `approval.title` ("Approval Required").
pub const I18N_KEY_APPROVAL_TITLE: &str = "approval.title";

/// Translation key for `approval.allow_once` ("Allow Once").
pub const I18N_KEY_APPROVAL_ALLOW_ONCE: &str = "approval.allow_once";

/// Translation key for `approval.allow_always` ("Always Allow").
pub const I18N_KEY_APPROVAL_ALLOW_ALWAYS: &str = "approval.allow_always";

/// Translation key for `approval.deny` ("Deny").
pub const I18N_KEY_APPROVAL_DENY: &str = "approval.deny";

/// Translation key for `approval.ask` ("Ask").
pub const I18N_KEY_APPROVAL_ASK: &str = "approval.ask";

/// Translation key for `approval.auto` ("Auto").
pub const I18N_KEY_APPROVAL_AUTO: &str = "approval.auto";

/// Translation key for `approval.yolo` ("YOLO").
pub const I18N_KEY_APPROVAL_YOLO: &str = "approval.yolo";

/// Translation key for `approval.plan_readonly` ("Plan (Read-Only)").
pub const I18N_KEY_APPROVAL_PLAN_READONLY: &str = "approval.plan_readonly";

/// Translation key for `approval.hint_ask` ("Confirm every file write and shell command before running").
pub const I18N_KEY_APPROVAL_HINT_ASK: &str = "approval.hint_ask";

/// Translation key for `approval.hint_auto` ("Auto-approve safe workspace actions (Recommended)").
pub const I18N_KEY_APPROVAL_HINT_AUTO: &str = "approval.hint_auto";

/// Translation key for `approval.hint_yolo` ("Full autonomous execution without approval prompts").
pub const I18N_KEY_APPROVAL_HINT_YOLO: &str = "approval.hint_yolo";

/// Translation key for `approval.hint_plan` ("Read-only planning active — all file writes and shell commands are blocked").
pub const I18N_KEY_APPROVAL_HINT_PLAN: &str = "approval.hint_plan";

/// Translation key for `inspector.title_skills` ("Loaded Skills").
pub const I18N_KEY_INSPECTOR_TITLE_SKILLS: &str = "inspector.title_skills";

/// Translation key for `inspector.title_mcp` ("MCP Servers & Tools").
pub const I18N_KEY_INSPECTOR_TITLE_MCP: &str = "inspector.title_mcp";

/// Translation key for `inspector.title_calls` ("Execution Trace").
pub const I18N_KEY_INSPECTOR_TITLE_CALLS: &str = "inspector.title_calls";

/// Translation key for `inspector.empty_skills` ("No external skills discovered in this workspace (0 built-in skills).").
pub const I18N_KEY_INSPECTOR_EMPTY_SKILLS: &str = "inspector.empty_skills";

/// Translation key for `inspector.empty_mcp` ("No MCP servers configured in workspace or user MCP configs.").
pub const I18N_KEY_INSPECTOR_EMPTY_MCP: &str = "inspector.empty_mcp";

/// Translation key for `inspector.empty_calls` ("No tool, MCP, client-control, or skill calls recorded in this thread yet.").
pub const I18N_KEY_INSPECTOR_EMPTY_CALLS: &str = "inspector.empty_calls";

/// Translation key for `inspector.filter_all` ("All").
pub const I18N_KEY_INSPECTOR_FILTER_ALL: &str = "inspector.filter_all";

/// Translation key for `inspector.filter_mcp` ("MCP").
pub const I18N_KEY_INSPECTOR_FILTER_MCP: &str = "inspector.filter_mcp";

/// Translation key for `inspector.filter_tools` ("Tools").
pub const I18N_KEY_INSPECTOR_FILTER_TOOLS: &str = "inspector.filter_tools";

/// Translation key for `inspector.filter_skills` ("Skills").
pub const I18N_KEY_INSPECTOR_FILTER_SKILLS: &str = "inspector.filter_skills";

/// Translation key for `inspector.input_label` ("Input (JSON)").
pub const I18N_KEY_INSPECTOR_INPUT_LABEL: &str = "inspector.input_label";

/// Translation key for `inspector.output_label` ("Result / Output").
pub const I18N_KEY_INSPECTOR_OUTPUT_LABEL: &str = "inspector.output_label";

/// Translation key for `inspector.error_label` ("Error Output").
pub const I18N_KEY_INSPECTOR_ERROR_LABEL: &str = "inspector.error_label";

/// Translation key for `inspector.output_pending` ("Waiting for execution result...").
pub const I18N_KEY_INSPECTOR_OUTPUT_PENDING: &str = "inspector.output_pending";

/// Translation key for `inspector.btn_load` ("Load").
pub const I18N_KEY_INSPECTOR_BTN_LOAD: &str = "inspector.btn_load";

/// Translation key for `inspector.btn_unload` ("Unload").
pub const I18N_KEY_INSPECTOR_BTN_UNLOAD: &str = "inspector.btn_unload";

/// Translation key for `inspector.btn_preview` ("View").
pub const I18N_KEY_INSPECTOR_BTN_PREVIEW: &str = "inspector.btn_preview";

/// Translation key for `export.btn_markdown` ("Export Markdown").
pub const I18N_KEY_EXPORT_BTN_MARKDOWN: &str = "export.btn_markdown";

/// Translation key for `export.btn_json` ("Export JSON").
pub const I18N_KEY_EXPORT_BTN_JSON: &str = "export.btn_json";

/// Translation key for `export.redacted_badge` ("Privacy Redacted").
pub const I18N_KEY_EXPORT_REDACTED_BADGE: &str = "export.redacted_badge";

/// Translation key for `export.success_title` ("Conversation Exported").
pub const I18N_KEY_EXPORT_SUCCESS_TITLE: &str = "export.success_title";

/// Translation key for `explorer.btn_refresh` ("Refresh Explorer").
pub const I18N_KEY_EXPLORER_BTN_REFRESH: &str = "explorer.btn_refresh";

/// Translation key for `explorer.empty_title` ("Select a file from Explorer").
pub const I18N_KEY_EXPLORER_EMPTY_TITLE: &str = "explorer.empty_title";

/// Translation key for `explorer.empty_desc` ("Click any file in the Explorer tree to inspect syntax-highlighted code or review Git di...").
pub const I18N_KEY_EXPLORER_EMPTY_DESC: &str = "explorer.empty_desc";

/// Translation key for `explorer.diff_empty_title` ("No diff available").
pub const I18N_KEY_EXPLORER_DIFF_EMPTY_TITLE: &str = "explorer.diff_empty_title";

/// Translation key for `explorer.diff_empty_desc` ("Select a tracked file in the Explorer tree to inspect working-tree changes against HEAD").
pub const I18N_KEY_EXPLORER_DIFF_EMPTY_DESC: &str = "explorer.diff_empty_desc";

/// Translation key for `models.empty_desc` ("Add Base URL, Model ID, and API Key below.").
pub const I18N_KEY_MODELS_EMPTY_DESC: &str = "models.empty_desc";

/// Translation key for `models.sec_editor_sub` ("OpenAI, Anthropic, Gemini, Ollama & custom proxies").
pub const I18N_KEY_MODELS_SEC_EDITOR_SUB: &str = "models.sec_editor_sub";

/// Translation key for `models.field_id` ("ID").
pub const I18N_KEY_MODELS_FIELD_ID: &str = "models.field_id";

/// Translation key for `models.field_name` ("Name").
pub const I18N_KEY_MODELS_FIELD_NAME: &str = "models.field_name";

/// Translation key for `models.field_wire` ("Protocol").
pub const I18N_KEY_MODELS_FIELD_WIRE: &str = "models.field_wire";

/// Translation key for `models.field_wire_desc` ("Provider wire API format").
pub const I18N_KEY_MODELS_FIELD_WIRE_DESC: &str = "models.field_wire_desc";

/// Translation key for `models.field_url` ("Base URL").
pub const I18N_KEY_MODELS_FIELD_URL: &str = "models.field_url";

/// Translation key for `models.field_key` ("API Key").
pub const I18N_KEY_MODELS_FIELD_KEY: &str = "models.field_key";

/// Translation key for `models.field_model` ("Model ID").
pub const I18N_KEY_MODELS_FIELD_MODEL: &str = "models.field_model";

/// Translation key for `models.field_ctx` ("Context Window").
pub const I18N_KEY_MODELS_FIELD_CTX: &str = "models.field_ctx";

/// Translation key for `models.field_max_tok` ("Max Tokens").
pub const I18N_KEY_MODELS_FIELD_MAX_TOK: &str = "models.field_max_tok";

/// Translation key for `models.field_temp` ("Temperature").
pub const I18N_KEY_MODELS_FIELD_TEMP: &str = "models.field_temp";

/// Translation key for `models.field_effort` ("Reasoning").
pub const I18N_KEY_MODELS_FIELD_EFFORT: &str = "models.field_effort";

/// Translation key for `models.field_effort_desc` ("Reasoning effort budget").
pub const I18N_KEY_MODELS_FIELD_EFFORT_DESC: &str = "models.field_effort_desc";

/// Translation key for `models.btn_fetch` ("Fetch Models").
pub const I18N_KEY_MODELS_BTN_FETCH: &str = "models.btn_fetch";

/// Translation key for `models.btn_test` ("Test Connection").
pub const I18N_KEY_MODELS_BTN_TEST: &str = "models.btn_test";

/// Translation key for `models.btn_use` ("Use").
pub const I18N_KEY_MODELS_BTN_USE: &str = "models.btn_use";

/// Translation key for `models.badge_active` ("Active").
pub const I18N_KEY_MODELS_BADGE_ACTIVE: &str = "models.badge_active";

/// Translation key for `models.btn_edit` ("Edit Profile").
pub const I18N_KEY_MODELS_BTN_EDIT: &str = "models.btn_edit";

/// Translation key for `models.btn_delete` ("Delete Profile").
pub const I18N_KEY_MODELS_BTN_DELETE: &str = "models.btn_delete";

/// Translation key for `models.sec_discovered` ("Discovered").
pub const I18N_KEY_MODELS_SEC_DISCOVERED: &str = "models.sec_discovered";

/// Translation key for `models.sec_discovered_sub` ("Pick a model ID").
pub const I18N_KEY_MODELS_SEC_DISCOVERED_SUB: &str = "models.sec_discovered_sub";

/// Translation key for `models.status_title` ("Status").
pub const I18N_KEY_MODELS_STATUS_TITLE: &str = "models.status_title";

/// Translation key for `skills.badge_readonly` ("Read-only").
pub const I18N_KEY_SKILLS_BADGE_READONLY: &str = "skills.badge_readonly";

/// Translation key for `skills.scope_user` ("User").
pub const I18N_KEY_SKILLS_SCOPE_USER: &str = "skills.scope_user";

/// Translation key for `skills.scope_workspace` ("Workspace").
pub const I18N_KEY_SKILLS_SCOPE_WORKSPACE: &str = "skills.scope_workspace";

/// Translation key for `skills.badge_disabled` ("Disabled").
pub const I18N_KEY_SKILLS_BADGE_DISABLED: &str = "skills.badge_disabled";

/// Translation key for `skills.empty_title` ("No local skills found").
pub const I18N_KEY_SKILLS_EMPTY_TITLE: &str = "skills.empty_title";

/// Translation key for `skills.mcp_empty_title` ("No local MCP servers found").
pub const I18N_KEY_SKILLS_MCP_EMPTY_TITLE: &str = "skills.mcp_empty_title";

/// Translation key for `skills.mgr_sub` ("Unified local & URL skills under .agents/skills/ and ~/.agents/skills/").
pub const I18N_KEY_SKILLS_MGR_SUB: &str = "skills.mgr_sub";

/// Translation key for `skills.btn_fetch` ("Fetch").
pub const I18N_KEY_SKILLS_BTN_FETCH: &str = "skills.btn_fetch";

/// Translation key for `skills.btn_fetching` ("Fetching...").
pub const I18N_KEY_SKILLS_BTN_FETCHING: &str = "skills.btn_fetching";

/// Translation key for `skills.btn_refresh` ("Refresh").
pub const I18N_KEY_SKILLS_BTN_REFRESH: &str = "skills.btn_refresh";

/// Translation key for `skills.btn_refetch` ("Re-Fetch").
pub const I18N_KEY_SKILLS_BTN_REFETCH: &str = "skills.btn_refetch";

/// Translation key for `skills.btn_delete` ("Delete").
pub const I18N_KEY_SKILLS_BTN_DELETE: &str = "skills.btn_delete";

/// Translation key for `skills.badge_active` ("Active").
pub const I18N_KEY_SKILLS_BADGE_ACTIVE: &str = "skills.badge_active";

/// Translation key for `skills.badge_duplicate` ("Duplicate").
pub const I18N_KEY_SKILLS_BADGE_DUPLICATE: &str = "skills.badge_duplicate";

/// Translation key for `skills.conflict_title` ("Skill Name Collision").
pub const I18N_KEY_SKILLS_CONFLICT_TITLE: &str = "skills.conflict_title";

/// Translation key for `skills.keep_workspace` ("Keep Workspace").
pub const I18N_KEY_SKILLS_KEEP_WORKSPACE: &str = "skills.keep_workspace";

/// Translation key for `skills.keep_global` ("Keep Global").
pub const I18N_KEY_SKILLS_KEEP_GLOBAL: &str = "skills.keep_global";

/// Translation key for `skills.rename_global` ("Auto-Rename Global").
pub const I18N_KEY_SKILLS_RENAME_GLOBAL: &str = "skills.rename_global";

/// Translation key for `plugins.badge_core` ("Core · Required").
pub const I18N_KEY_PLUGINS_BADGE_CORE: &str = "plugins.badge_core";

/// Translation key for `plugins.badge_optional` ("Optional").
pub const I18N_KEY_PLUGINS_BADGE_OPTIONAL: &str = "plugins.badge_optional";

/// Translation key for `plugins.badge_imported` ("Imported").
pub const I18N_KEY_PLUGINS_BADGE_IMPORTED: &str = "plugins.badge_imported";

/// Translation key for `plugins.btn_enable` ("Enable").
pub const I18N_KEY_PLUGINS_BTN_ENABLE: &str = "plugins.btn_enable";

/// Translation key for `plugins.btn_disable` ("Disable").
pub const I18N_KEY_PLUGINS_BTN_DISABLE: &str = "plugins.btn_disable";

/// Translation key for `plugins.btn_reload` ("Reload").
pub const I18N_KEY_PLUGINS_BTN_RELOAD: &str = "plugins.btn_reload";

/// Translation key for `plugins.btn_remove` ("Remove").
pub const I18N_KEY_PLUGINS_BTN_REMOVE: &str = "plugins.btn_remove";

/// Translation key for `plugins.tab_all` ("All").
pub const I18N_KEY_PLUGINS_TAB_ALL: &str = "plugins.tab_all";

/// Translation key for `plugins.studio_sub` ("Hot-import external plugin.json packs from a folder, paste raw manifest JSON, or launch...").
pub const I18N_KEY_PLUGINS_STUDIO_SUB: &str = "plugins.studio_sub";

/// Translation key for `plugins.btn_import_folder` ("Import Folder").
pub const I18N_KEY_PLUGINS_BTN_IMPORT_FOLDER: &str = "plugins.btn_import_folder";

/// Translation key for `plugins.btn_import_json` ("Import JSON").
pub const I18N_KEY_PLUGINS_BTN_IMPORT_JSON: &str = "plugins.btn_import_json";

/// Translation key for `plugins.btn_open_view` ("Open View").
pub const I18N_KEY_PLUGINS_BTN_OPEN_VIEW: &str = "plugins.btn_open_view";

/// Translation key for `plugins.btn_refresh` ("Refresh").
pub const I18N_KEY_PLUGINS_BTN_REFRESH: &str = "plugins.btn_refresh";

/// Translation key for `plugins.empty_title` ("No matching plugins").
pub const I18N_KEY_PLUGINS_EMPTY_TITLE: &str = "plugins.empty_title";

/// Translation key for `schedules.page_subtitle` ("Agent-internal background scheduler for long-running tasks with overlap protection, ret...").
pub const I18N_KEY_SCHEDULES_PAGE_SUBTITLE: &str = "schedules.page_subtitle";

/// Translation key for `schedules.btn_add` ("Add").
pub const I18N_KEY_SCHEDULES_BTN_ADD: &str = "schedules.btn_add";

/// Translation key for `schedules.btn_pause` ("Pause").
pub const I18N_KEY_SCHEDULES_BTN_PAUSE: &str = "schedules.btn_pause";

/// Translation key for `schedules.btn_resume` ("Resume").
pub const I18N_KEY_SCHEDULES_BTN_RESUME: &str = "schedules.btn_resume";

/// Translation key for `schedules.btn_run` ("Run").
pub const I18N_KEY_SCHEDULES_BTN_RUN: &str = "schedules.btn_run";

/// Translation key for `schedules.btn_delete` ("Delete Task").
pub const I18N_KEY_SCHEDULES_BTN_DELETE: &str = "schedules.btn_delete";

/// Translation key for `schedules.badge_active` ("Active").
pub const I18N_KEY_SCHEDULES_BADGE_ACTIVE: &str = "schedules.badge_active";

/// Translation key for `schedules.badge_paused` ("Paused").
pub const I18N_KEY_SCHEDULES_BADGE_PAUSED: &str = "schedules.badge_paused";

/// Translation key for `schedules.sec_create` ("New Scheduled Task").
pub const I18N_KEY_SCHEDULES_SEC_CREATE: &str = "schedules.sec_create";

/// Translation key for `schedules.field_name` ("Task Name").
pub const I18N_KEY_SCHEDULES_FIELD_NAME: &str = "schedules.field_name";

/// Translation key for `schedules.field_prompt` ("Agent Prompt / Command").
pub const I18N_KEY_SCHEDULES_FIELD_PROMPT: &str = "schedules.field_prompt";

/// Translation key for `schedules.field_interval` ("Run Interval").
pub const I18N_KEY_SCHEDULES_FIELD_INTERVAL: &str = "schedules.field_interval";

/// Translation key for `schedules.history_label` ("Execution History").
pub const I18N_KEY_SCHEDULES_HISTORY_LABEL: &str = "schedules.history_label";

/// Translation key for `pair.sec_host_sub` ("Expose local workspace via X-Agent-Token").
pub const I18N_KEY_PAIR_SEC_HOST_SUB: &str = "pair.sec_host_sub";

/// Translation key for `pair.field_bind` ("Bind Address").
pub const I18N_KEY_PAIR_FIELD_BIND: &str = "pair.field_bind";

/// Translation key for `pair.field_token` ("Pairing Token").
pub const I18N_KEY_PAIR_FIELD_TOKEN: &str = "pair.field_token";

/// Translation key for `pair.btn_start` ("Start").
pub const I18N_KEY_PAIR_BTN_START: &str = "pair.btn_start";

/// Translation key for `pair.btn_stop` ("Stop Host").
pub const I18N_KEY_PAIR_BTN_STOP: &str = "pair.btn_stop";

/// Translation key for `pair.sec_remote_sub` ("Connect to paired PC or Mobile peer").
pub const I18N_KEY_PAIR_SEC_REMOTE_SUB: &str = "pair.sec_remote_sub";

/// Translation key for `pair.field_url` ("Peer URL").
pub const I18N_KEY_PAIR_FIELD_URL: &str = "pair.field_url";

/// Translation key for `pair.btn_connect` ("Connect").
pub const I18N_KEY_PAIR_BTN_CONNECT: &str = "pair.btn_connect";

/// Translation key for `pair.btn_sync` ("Sync Events").
pub const I18N_KEY_PAIR_BTN_SYNC: &str = "pair.btn_sync";

/// Translation key for `pair.btn_disconnect` ("Disconnect").
pub const I18N_KEY_PAIR_BTN_DISCONNECT: &str = "pair.btn_disconnect";

/// Translation key for `pair.btn_start_bridge` ("Start Pair Bridge").
pub const I18N_KEY_PAIR_BTN_START_BRIDGE: &str = "pair.btn_start_bridge";

/// Translation key for `pair.btn_copy_uri` ("Copy Pair URI").
pub const I18N_KEY_PAIR_BTN_COPY_URI: &str = "pair.btn_copy_uri";

/// Translation key for `pair.status_live` ("Bridge Live").
pub const I18N_KEY_PAIR_STATUS_LIVE: &str = "pair.status_live";

/// Translation key for `pair.status_stopped` ("Bridge Stopped").
pub const I18N_KEY_PAIR_STATUS_STOPPED: &str = "pair.status_stopped";

/// Translation key for `pair.qr_live_hint` ("Scan this QR code from Euv Agent on your phone to pair and control this PC remotely.").
pub const I18N_KEY_PAIR_QR_LIVE_HINT: &str = "pair.qr_live_hint";

/// Translation key for `pair.qr_idle_hint` ("Start Pair Bridge to generate a scannable QR code so your phone can control this PC.").
pub const I18N_KEY_PAIR_QR_IDLE_HINT: &str = "pair.qr_idle_hint";

/// Translation key for `pair.btn_pair` ("Pair").
pub const I18N_KEY_PAIR_BTN_PAIR: &str = "pair.btn_pair";

/// Translation key for `pair.btn_scan_qr` ("Scan QR").
pub const I18N_KEY_PAIR_BTN_SCAN_QR: &str = "pair.btn_scan_qr";

/// Translation key for `pair.empty_pcs` ("No paired PCs yet. Scan a PC QR code or paste a pair URI above.").
pub const I18N_KEY_PAIR_EMPTY_PCS: &str = "pair.empty_pcs";

/// Translation key for `pair.btn_discover` ("Discover").
pub const I18N_KEY_PAIR_BTN_DISCOVER: &str = "pair.btn_discover";

/// Translation key for `pair.btn_add_peer` ("Add Peer").
pub const I18N_KEY_PAIR_BTN_ADD_PEER: &str = "pair.btn_add_peer";

/// Translation key for `voice.title` ("Euv Agent").
pub const I18N_KEY_VOICE_TITLE: &str = "voice.title";

/// Translation key for `voice.studio_title` ("Voice Studio").
pub const I18N_KEY_VOICE_STUDIO_TITLE: &str = "voice.studio_title";

/// Translation key for `voice.flush_idle_hint` ("Speak now or type a message in Chat to send").
pub const I18N_KEY_VOICE_FLUSH_IDLE_HINT: &str = "voice.flush_idle_hint";

/// Translation key for `settings.page_title` ("Peer Interop & Settings").
pub const I18N_KEY_SETTINGS_PAGE_TITLE: &str = "settings.page_title";

/// Translation key for `settings.row_fps` ("Topbar FPS & Idle Telemetry Pill").
pub const I18N_KEY_SETTINGS_ROW_FPS: &str = "settings.row_fps";

/// Translation key for `settings.row_fps_desc` ("Settles cleanly to Idle (0.0 FPS) when static").
pub const I18N_KEY_SETTINGS_ROW_FPS_DESC: &str = "settings.row_fps_desc";

/// Translation key for `settings.sec_panes_sub` ("Lane, sidebar & startup panes").
pub const I18N_KEY_SETTINGS_SEC_PANES_SUB: &str = "settings.sec_panes_sub";

/// Translation key for `settings.field_lane` ("Reading Lane").
pub const I18N_KEY_SETTINGS_FIELD_LANE: &str = "settings.field_lane";

/// Translation key for `settings.opt_standard` ("Standard").
pub const I18N_KEY_SETTINGS_OPT_STANDARD: &str = "settings.opt_standard";

/// Translation key for `settings.opt_wide` ("Wide").
pub const I18N_KEY_SETTINGS_OPT_WIDE: &str = "settings.opt_wide";

/// Translation key for `settings.opt_full` ("Full").
pub const I18N_KEY_SETTINGS_OPT_FULL: &str = "settings.opt_full";

/// Translation key for `settings.field_sidebar` ("Sidebar Width").
pub const I18N_KEY_SETTINGS_FIELD_SIDEBAR: &str = "settings.field_sidebar";

/// Translation key for `settings.row_left_pane` ("Left Sidebar").
pub const I18N_KEY_SETTINGS_ROW_LEFT_PANE: &str = "settings.row_left_pane";

/// Translation key for `settings.row_right_pane` ("Right Explorer").
pub const I18N_KEY_SETTINGS_ROW_RIGHT_PANE: &str = "settings.row_right_pane";

/// Translation key for `settings.open_on_startup` ("Open on startup").
pub const I18N_KEY_SETTINGS_OPEN_ON_STARTUP: &str = "settings.open_on_startup";

/// Translation key for `settings.sec_telemetry_sub` ("Live metrics").
pub const I18N_KEY_SETTINGS_SEC_TELEMETRY_SUB: &str = "settings.sec_telemetry_sub";

/// Translation key for `settings.row_elapsed` ("Elapsed Timer").
pub const I18N_KEY_SETTINGS_ROW_ELAPSED: &str = "settings.row_elapsed";

/// Translation key for `settings.row_elapsed_desc` ("Turn duration").
pub const I18N_KEY_SETTINGS_ROW_ELAPSED_DESC: &str = "settings.row_elapsed_desc";

/// Translation key for `settings.row_composer_metrics` ("Composer Metrics").
pub const I18N_KEY_SETTINGS_ROW_COMPOSER_METRICS: &str = "settings.row_composer_metrics";

/// Translation key for `settings.row_composer_metrics_desc` ("Tokens & context %").
pub const I18N_KEY_SETTINGS_ROW_COMPOSER_METRICS_DESC: &str = "settings.row_composer_metrics_desc";

/// Translation key for `settings.row_hover_tokens` ("Hover Tokens").
pub const I18N_KEY_SETTINGS_ROW_HOVER_TOKENS: &str = "settings.row_hover_tokens";

/// Translation key for `settings.row_hover_tokens_desc` ("Per-message usage").
pub const I18N_KEY_SETTINGS_ROW_HOVER_TOKENS_DESC: &str = "settings.row_hover_tokens_desc";

/// Translation key for `settings.row_skills_badge` ("Skills Badge").
pub const I18N_KEY_SETTINGS_ROW_SKILLS_BADGE: &str = "settings.row_skills_badge";

/// Translation key for `settings.row_skills_badge_desc` ("Loaded skills count").
pub const I18N_KEY_SETTINGS_ROW_SKILLS_BADGE_DESC: &str = "settings.row_skills_badge_desc";

/// Translation key for `settings.sec_persona_sub` ("0 built-in prompts").
pub const I18N_KEY_SETTINGS_SEC_PERSONA_SUB: &str = "settings.sec_persona_sub";

/// Translation key for `settings.field_persona` ("Instructions").
pub const I18N_KEY_SETTINGS_FIELD_PERSONA: &str = "settings.field_persona";

/// Translation key for `settings.btn_clear_persona` ("Clear Persona").
pub const I18N_KEY_SETTINGS_BTN_CLEAR_PERSONA: &str = "settings.btn_clear_persona";

/// Translation key for `settings.sec_compact_sub` ("Threshold compression").
pub const I18N_KEY_SETTINGS_SEC_COMPACT_SUB: &str = "settings.sec_compact_sub";

/// Translation key for `settings.row_auto_compact_desc` ("Compress at threshold").
pub const I18N_KEY_SETTINGS_ROW_AUTO_COMPACT_DESC: &str = "settings.row_auto_compact_desc";

/// Translation key for `settings.field_threshold` ("Threshold").
pub const I18N_KEY_SETTINGS_FIELD_THRESHOLD: &str = "settings.field_threshold";

/// Translation key for `settings.field_keep_turns` ("Keep Turns").
pub const I18N_KEY_SETTINGS_FIELD_KEEP_TURNS: &str = "settings.field_keep_turns";

/// Translation key for `settings.btn_compact_now` ("Compact Now").
pub const I18N_KEY_SETTINGS_BTN_COMPACT_NOW: &str = "settings.btn_compact_now";

/// Translation key for `settings.field_workspace` ("Directory Path").
pub const I18N_KEY_SETTINGS_FIELD_WORKSPACE: &str = "settings.field_workspace";

/// Translation key for `settings.btn_apply` ("Apply").
pub const I18N_KEY_SETTINGS_BTN_APPLY: &str = "settings.btn_apply";

/// Translation key for `settings.btn_browse` ("Browse").
pub const I18N_KEY_SETTINGS_BTN_BROWSE: &str = "settings.btn_browse";

/// Translation key for `settings.btn_parent` ("Parent").
pub const I18N_KEY_SETTINGS_BTN_PARENT: &str = "settings.btn_parent";

/// Translation key for `settings.sec_storage_sub` ("Uninstall-proof configs, downloads, and secrets").
pub const I18N_KEY_SETTINGS_SEC_STORAGE_SUB: &str = "settings.sec_storage_sub";

/// Translation key for `settings.row_persistent_home` ("Persistent Data Directory").
pub const I18N_KEY_SETTINGS_ROW_PERSISTENT_HOME: &str = "settings.row_persistent_home";

/// Translation key for `settings.badge_survives` ("Survives Uninstall").
pub const I18N_KEY_SETTINGS_BADGE_SURVIVES: &str = "settings.badge_survives";

/// Translation key for `settings.badge_sandbox` ("App Sandbox — Grant Storage Access").
pub const I18N_KEY_SETTINGS_BADGE_SANDBOX: &str = "settings.badge_sandbox";

/// Translation key for `settings.btn_grant_storage` ("Grant Storage Access").
pub const I18N_KEY_SETTINGS_BTN_GRANT_STORAGE: &str = "settings.btn_grant_storage";

/// Translation key for `settings.btn_copy_path` ("Copy Path").
pub const I18N_KEY_SETTINGS_BTN_COPY_PATH: &str = "settings.btn_copy_path";

/// Translation key for `settings.sec_safety_sub` ("Approval policy").
pub const I18N_KEY_SETTINGS_SEC_SAFETY_SUB: &str = "settings.sec_safety_sub";

/// Translation key for `settings.field_approval` ("Approval Policy").
pub const I18N_KEY_SETTINGS_FIELD_APPROVAL: &str = "settings.field_approval";

/// Translation key for `settings.row_plan` ("Plan Mode (Read-Only)").
pub const I18N_KEY_SETTINGS_ROW_PLAN: &str = "settings.row_plan";

/// Translation key for `settings.row_plan_desc` ("Block all file writes and shell commands while planning").
pub const I18N_KEY_SETTINGS_ROW_PLAN_DESC: &str = "settings.row_plan_desc";

/// Translation key for `logs.row_target` ("Execution Target").
pub const I18N_KEY_LOGS_ROW_TARGET: &str = "logs.row_target";

/// Translation key for `logs.row_perm` ("Approval Policy").
pub const I18N_KEY_LOGS_ROW_PERM: &str = "logs.row_perm";

/// Translation key for `logs.viewer_title` ("Agent Runtime Console").
pub const I18N_KEY_LOGS_VIEWER_TITLE: &str = "logs.viewer_title";

/// Translation key for `logs.filter_all` ("All").
pub const I18N_KEY_LOGS_FILTER_ALL: &str = "logs.filter_all";

/// Translation key for `logs.filter_info` ("Info").
pub const I18N_KEY_LOGS_FILTER_INFO: &str = "logs.filter_info";

/// Translation key for `logs.filter_warn` ("Warn").
pub const I18N_KEY_LOGS_FILTER_WARN: &str = "logs.filter_warn";

/// Translation key for `logs.filter_error` ("Error").
pub const I18N_KEY_LOGS_FILTER_ERROR: &str = "logs.filter_error";

/// Translation key for `logs.search_placeholder` ("Filter logs...").
pub const I18N_KEY_LOGS_SEARCH_PLACEHOLDER: &str = "logs.search_placeholder";

/// Translation key for `logs.btn_collapse_all` ("Collapse All").
pub const I18N_KEY_LOGS_BTN_COLLAPSE_ALL: &str = "logs.btn_collapse_all";

/// Translation key for `logs.empty` ("No execution logs yet. Run a command above — click any entry to expand full output.").
pub const I18N_KEY_LOGS_EMPTY: &str = "logs.empty";

/// Translation key for `analytics.series_total` ("Total").
pub const I18N_KEY_ANALYTICS_SERIES_TOTAL: &str = "analytics.series_total";

/// Translation key for `analytics.series_prompt` ("Prompt").
pub const I18N_KEY_ANALYTICS_SERIES_PROMPT: &str = "analytics.series_prompt";

/// Translation key for `analytics.series_completion` ("Completion").
pub const I18N_KEY_ANALYTICS_SERIES_COMPLETION: &str = "analytics.series_completion";

/// Translation key for `palette.act_new_thread` ("+ New Thread").
pub const I18N_KEY_PALETTE_ACT_NEW_THREAD: &str = "palette.act_new_thread";

/// Translation key for `palette.act_toggle_theme` ("Toggle Light/Dark Theme").
pub const I18N_KEY_PALETTE_ACT_TOGGLE_THEME: &str = "palette.act_toggle_theme";

/// Translation key for `palette.act_open_models` ("Open Models").
pub const I18N_KEY_PALETTE_ACT_OPEN_MODELS: &str = "palette.act_open_models";

/// Translation key for `palette.act_open_settings` ("Open Settings").
pub const I18N_KEY_PALETTE_ACT_OPEN_SETTINGS: &str = "palette.act_open_settings";

/// Translation key for `swarm.tab_profiles` ("Profiles").
pub const I18N_KEY_SWARM_TAB_PROFILES: &str = "swarm.tab_profiles";

/// Translation key for `swarm.tab_roster` ("Roster & Kanban").
pub const I18N_KEY_SWARM_TAB_ROSTER: &str = "swarm.tab_roster";

/// Translation key for `swarm.tab_board` ("Collaboration Board").
pub const I18N_KEY_SWARM_TAB_BOARD: &str = "swarm.tab_board";

/// Translation key for `swarm.btn_spawn` ("Spawn Worker").
pub const I18N_KEY_SWARM_BTN_SPAWN: &str = "swarm.btn_spawn";

/// Translation key for `swarm.btn_post` ("Post to Board").
pub const I18N_KEY_SWARM_BTN_POST: &str = "swarm.btn_post";

/// Translation key for `swarm.empty_board` ("No Swarm Board Posts Yet").
pub const I18N_KEY_SWARM_EMPTY_BOARD: &str = "swarm.empty_board";

/// Translation key for `status.ready` ("Ready").
pub const I18N_KEY_STATUS_READY: &str = "status.ready";

/// Translation key for `status.loading` ("Loading...").
pub const I18N_KEY_STATUS_LOADING: &str = "status.loading";

/// Translation key for `status.saved` ("Saved").
pub const I18N_KEY_STATUS_SAVED: &str = "status.saved";

/// Translation key for `status.error` ("Error").
pub const I18N_KEY_STATUS_ERROR: &str = "status.error";

/// Translation key for `status.connected` ("Connected").
pub const I18N_KEY_STATUS_CONNECTED: &str = "status.connected";

/// Translation key for `status.disconnected` ("Disconnected").
pub const I18N_KEY_STATUS_DISCONNECTED: &str = "status.disconnected";

/// Translation key for `nav.peer_bridge` ("Peer Bridge").
pub const I18N_KEY_NAV_PEER_BRIDGE: &str = "nav.peer_bridge";

/// Translation key for `nav.replay` ("Replay").
pub const I18N_KEY_NAV_REPLAY: &str = "nav.replay";

/// Translation key for `nav.computer_use` ("Computer Use").
pub const I18N_KEY_NAV_COMPUTER_USE: &str = "nav.computer_use";

/// Translation key for `plugin.name.core_chat` ("Agent Chat").
pub const I18N_KEY_PLUGIN_NAME_CORE_CHAT: &str = "plugin.name.core_chat";

/// Translation key for `plugin.name.core_models` ("Models & Providers").
pub const I18N_KEY_PLUGIN_NAME_CORE_MODELS: &str = "plugin.name.core_models";

/// Translation key for `plugin.name.core_permissions` ("Permissions & Safety").
pub const I18N_KEY_PLUGIN_NAME_CORE_PERMISSIONS: &str = "plugin.name.core_permissions";

/// Translation key for `plugin.name.core_plugins` ("Plugins Center").
pub const I18N_KEY_PLUGIN_NAME_CORE_PLUGINS: &str = "plugin.name.core_plugins";

/// Translation key for `plugin.name.core_theme` ("Theme & Appearance").
pub const I18N_KEY_PLUGIN_NAME_CORE_THEME: &str = "plugin.name.core_theme";

/// Translation key for `plugin.name.voice` ("Voice Studio").
pub const I18N_KEY_PLUGIN_NAME_VOICE: &str = "plugin.name.voice";

/// Translation key for `plugin.name.peer_bridge` ("Peer Bridge & Sync").
pub const I18N_KEY_PLUGIN_NAME_PEER_BRIDGE: &str = "plugin.name.peer_bridge";

/// Translation key for `plugin.name.swarm` ("Antigravity Swarm").
pub const I18N_KEY_PLUGIN_NAME_SWARM: &str = "plugin.name.swarm";

/// Translation key for `plugin.name.skills` ("Skills & MCP").
pub const I18N_KEY_PLUGIN_NAME_SKILLS: &str = "plugin.name.skills";

/// Translation key for `plugin.name.explorer` ("Workspace Explorer").
pub const I18N_KEY_PLUGIN_NAME_EXPLORER: &str = "plugin.name.explorer";

/// Translation key for `plugin.name.terminal` ("Terminal & Logs").
pub const I18N_KEY_PLUGIN_NAME_TERMINAL: &str = "plugin.name.terminal";

/// Translation key for `plugin.name.schedules` ("Scheduled Tasks").
pub const I18N_KEY_PLUGIN_NAME_SCHEDULES: &str = "plugin.name.schedules";

/// Translation key for `plugin.name.command_palette` ("Command Palette").
pub const I18N_KEY_PLUGIN_NAME_COMMAND_PALETTE: &str = "plugin.name.command_palette";

/// Translation key for `plugin.name.analytics` ("Usage Analytics").
pub const I18N_KEY_PLUGIN_NAME_ANALYTICS: &str = "plugin.name.analytics";

/// Translation key for `plugin.name.memory` ("Long-Term Memory").
pub const I18N_KEY_PLUGIN_NAME_MEMORY: &str = "plugin.name.memory";

/// Translation key for `plugin.name.deepsearch` ("DeepSearch Workspace").
pub const I18N_KEY_PLUGIN_NAME_DEEPSEARCH: &str = "plugin.name.deepsearch";

/// Translation key for `plugin.name.replay` ("Replay & Evals").
pub const I18N_KEY_PLUGIN_NAME_REPLAY: &str = "plugin.name.replay";

/// Translation key for `plugin.name.computer_use` ("Computer Use").
pub const I18N_KEY_PLUGIN_NAME_COMPUTER_USE: &str = "plugin.name.computer_use";

/// Translation key for `plugin.desc.core_chat` ("Primary streaming conversation workspace, slash commands, and tool timeline.").
pub const I18N_KEY_PLUGIN_DESC_CORE_CHAT: &str = "plugin.desc.core_chat";

/// Translation key for `plugin.desc.core_models` ("Configure LLM endpoints, API protocols, secrets vault, and reasoning effort.").
pub const I18N_KEY_PLUGIN_DESC_CORE_MODELS: &str = "plugin.desc.core_models";

/// Translation key for `plugin.desc.core_permissions` ("Enforce Ask, Auto-Safe, YOLO, and read-only Plan execution policies.").
pub const I18N_KEY_PLUGIN_DESC_CORE_PERMISSIONS: &str = "plugin.desc.core_permissions";

/// Translation key for `plugin.desc.core_plugins` ("Inspect built-in modules, toggle optional extensions, and hot-import plugin.json packs.").
pub const I18N_KEY_PLUGIN_DESC_CORE_PLUGINS: &str = "plugin.desc.core_plugins";

/// Translation key for `plugin.desc.core_theme` ("Switch light/dark appearance, system theme sync, and 17 design color schemes.").
pub const I18N_KEY_PLUGIN_DESC_CORE_THEME: &str = "plugin.desc.core_theme";

/// Translation key for `plugin.desc.voice` ("Local neural TTS/STT models, remote speech API configuration, and real-time voice calls.").
pub const I18N_KEY_PLUGIN_DESC_VOICE: &str = "plugin.desc.voice";

/// Translation key for `plugin.desc.peer_bridge` ("Cross-device QR pairing, remote PC control, MCP/A2A bridges, and portable config sync.").
pub const I18N_KEY_PLUGIN_DESC_PEER_BRIDGE: &str = "plugin.desc.peer_bridge";

/// Translation key for `plugin.desc.swarm` ("Coordinate parallel sub-agent workers, shared collaboration board, and Kanban tracking.").
pub const I18N_KEY_PLUGIN_DESC_SWARM: &str = "plugin.desc.swarm";

/// Translation key for `plugin.desc.skills` ("Discover workspace/global .agents skills, progressive rules, and local MCP servers.").
pub const I18N_KEY_PLUGIN_DESC_SKILLS: &str = "plugin.desc.skills";

/// Translation key for `plugin.desc.explorer` ("Browse workspace files, inspect syntax-highlighted code, and review live Git diffs.").
pub const I18N_KEY_PLUGIN_DESC_EXPLORER: &str = "plugin.desc.explorer";

/// Translation key for `plugin.desc.terminal` ("Run workspace commands, inspect structured audit logs, and control execution target.").
pub const I18N_KEY_PLUGIN_DESC_TERMINAL: &str = "plugin.desc.terminal";

/// Translation key for `plugin.desc.schedules` ("Run recurring background agent tasks with overlap protection, retries, and checkpoints.").
pub const I18N_KEY_PLUGIN_DESC_SCHEDULES: &str = "plugin.desc.schedules";

/// Translation key for `plugin.desc.command_palette` ("Quick keyboard launcher for views, slash commands, models, and plugin actions.").
pub const I18N_KEY_PLUGIN_DESC_COMMAND_PALETTE: &str = "plugin.desc.command_palette";

/// Translation key for `plugin.desc.analytics` ("Track token consumption trends, cache hit rates, 24x7 activity heatmaps, and latency.").
pub const I18N_KEY_PLUGIN_DESC_ANALYTICS: &str = "plugin.desc.analytics";

/// Translation key for `plugin.desc.memory` ("Store, recall, and curate persistent workspace knowledge across sessions.").
pub const I18N_KEY_PLUGIN_DESC_MEMORY: &str = "plugin.desc.memory";

/// Translation key for `plugin.desc.deepsearch` ("Multi-source repository search with ranked evidence and file context synthesis.").
pub const I18N_KEY_PLUGIN_DESC_DEEPSEARCH: &str = "plugin.desc.deepsearch";

/// Translation key for `plugin.desc.replay` ("Inspect recorded execution traces, replay sessions, and score agent evaluations.").
pub const I18N_KEY_PLUGIN_DESC_REPLAY: &str = "plugin.desc.replay";

/// Translation key for `plugin.desc.computer_use` ("Cross-platform OS accessibility automation for inspecting apps and clicking native UI.").
pub const I18N_KEY_PLUGIN_DESC_COMPUTER_USE: &str = "plugin.desc.computer_use";

/// Translation key for `settings.tab_general` ("General").
pub const I18N_KEY_SETTINGS_TAB_GENERAL: &str = "settings.tab_general";

/// Translation key for `settings.tab_models` ("Models").
pub const I18N_KEY_SETTINGS_TAB_MODELS: &str = "settings.tab_models";

/// Translation key for `settings.tab_agent` ("Agent").
pub const I18N_KEY_SETTINGS_TAB_AGENT: &str = "settings.tab_agent";

/// Translation key for `settings.tab_voice` ("Voice & Audio").
pub const I18N_KEY_SETTINGS_TAB_VOICE: &str = "settings.tab_voice";

/// Translation key for `settings.tab_extensions` ("Peer & Sync").
pub const I18N_KEY_SETTINGS_TAB_EXTENSIONS: &str = "settings.tab_extensions";

/// Translation key for `settings.sec_schemes_collapse` ("Color Palette (17 Schemes)").
pub const I18N_KEY_SETTINGS_SEC_SCHEMES_COLLAPSE: &str = "settings.sec_schemes_collapse";

/// Translation key for `settings.field_max_subagents` ("Max Sub-Agents").
pub const I18N_KEY_SETTINGS_FIELD_MAX_SUBAGENTS: &str = "settings.field_max_subagents";

/// Translation key for `settings.persona_badge_zero` ("0 built-in prompts · Empty").
pub const I18N_KEY_SETTINGS_PERSONA_BADGE_ZERO: &str = "settings.persona_badge_zero";

/// Translation key for `settings.persona_active_chars` ("{count} chars · Custom persona active").
pub const I18N_KEY_SETTINGS_PERSONA_ACTIVE_CHARS: &str = "settings.persona_active_chars";

/// Translation key for `settings.compact_summary` ("Context {pct}% · Threshold {thresh}% · Window {window}").
pub const I18N_KEY_SETTINGS_COMPACT_SUMMARY: &str = "settings.compact_summary";

/// Translation key for `settings.row_auto_compact_label` ("Auto-Compact").
pub const I18N_KEY_SETTINGS_ROW_AUTO_COMPACT_LABEL: &str = "settings.row_auto_compact_label";

/// Translation key for `settings.voice_sec_engine` ("Speech Engine").
pub const I18N_KEY_SETTINGS_VOICE_SEC_ENGINE: &str = "settings.voice_sec_engine";

/// Translation key for `settings.voice_eng_native` ("System Native").
pub const I18N_KEY_SETTINGS_VOICE_ENG_NATIVE: &str = "settings.voice_eng_native";

/// Translation key for `settings.voice_eng_api` ("Remote API").
pub const I18N_KEY_SETTINGS_VOICE_ENG_API: &str = "settings.voice_eng_api";

/// Translation key for `settings.voice_eng_local` ("Local Neural").
pub const I18N_KEY_SETTINGS_VOICE_ENG_LOCAL: &str = "settings.voice_eng_local";

/// Translation key for `settings.voice_sec_api` ("Remote Speech API").
pub const I18N_KEY_SETTINGS_VOICE_SEC_API: &str = "settings.voice_sec_api";

/// Translation key for `settings.voice_btn_save_api` ("Save Speech API").
pub const I18N_KEY_SETTINGS_VOICE_BTN_SAVE_API: &str = "settings.voice_btn_save_api";

/// Translation key for `settings.voice_sec_playback` ("Playback & Recognition").
pub const I18N_KEY_SETTINGS_VOICE_SEC_PLAYBACK: &str = "settings.voice_sec_playback";

/// Translation key for `settings.voice_field_rate` ("Speech Speed").
pub const I18N_KEY_SETTINGS_VOICE_FIELD_RATE: &str = "settings.voice_field_rate";

/// Translation key for `settings.voice_row_auto_read` ("Auto-Read Replies").
pub const I18N_KEY_SETTINGS_VOICE_ROW_AUTO_READ: &str = "settings.voice_row_auto_read";

/// Translation key for `settings.voice_field_stt_lang` ("Recognition Language").
pub const I18N_KEY_SETTINGS_VOICE_FIELD_STT_LANG: &str = "settings.voice_field_stt_lang";

/// Translation key for `settings.voice_sec_test` ("Test Speech Output").
pub const I18N_KEY_SETTINGS_VOICE_SEC_TEST: &str = "settings.voice_sec_test";

/// Translation key for `settings.voice_btn_test_speak` ("Test Speak").
pub const I18N_KEY_SETTINGS_VOICE_BTN_TEST_SPEAK: &str = "settings.voice_btn_test_speak";

/// Translation key for `settings.sec_mcp_a2a` ("MCP & A2A Protocols").
pub const I18N_KEY_SETTINGS_SEC_MCP_A2A: &str = "settings.sec_mcp_a2a";

/// Translation key for `settings.sec_pairing` ("Device Pairing & Remote Bridge").
pub const I18N_KEY_SETTINGS_SEC_PAIRING: &str = "settings.sec_pairing";

/// Translation key for `settings.sec_storage_sync` ("Persistent Storage & Config Sync").
pub const I18N_KEY_SETTINGS_SEC_STORAGE_SYNC: &str = "settings.sec_storage_sync";

/// Translation key for `settings.storage_btn_export` ("Export Bundle").
pub const I18N_KEY_SETTINGS_STORAGE_BTN_EXPORT: &str = "settings.storage_btn_export";

/// Translation key for `settings.storage_btn_import` ("Import Bundle").
pub const I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT: &str = "settings.storage_btn_import";

/// Translation key for `shell.theme_light_mode` ("Light Mode").
pub const I18N_KEY_SHELL_THEME_LIGHT_MODE: &str = "shell.theme_light_mode";

/// Translation key for `shell.theme_dark_mode` ("Dark Mode").
pub const I18N_KEY_SHELL_THEME_DARK_MODE: &str = "shell.theme_dark_mode";

/// Translation key for `chat.btn_read_aloud` ("Read Aloud").
pub const I18N_KEY_CHAT_BTN_READ_ALOUD: &str = "chat.btn_read_aloud";

/// Translation key for `chat.btn_stop_reading` ("Stop Reading").
pub const I18N_KEY_CHAT_BTN_STOP_READING: &str = "chat.btn_stop_reading";

/// Translation key for `chat.btn_regenerate` ("Regenerate").
pub const I18N_KEY_CHAT_BTN_REGENERATE: &str = "chat.btn_regenerate";

/// Translation key for `chat.reasoning_title` ("Thinking process").
pub const I18N_KEY_CHAT_REASONING_TITLE: &str = "chat.reasoning_title";

/// Translation key for `chat.load_earlier` ("Load earlier messages").
pub const I18N_KEY_CHAT_LOAD_EARLIER: &str = "chat.load_earlier";

/// Translation key for `chat.streaming_working` ("Working...").
pub const I18N_KEY_CHAT_STREAMING_WORKING: &str = "chat.streaming_working";

/// Translation key for `chat.queued_count` ("Queued ({count})").
pub const I18N_KEY_CHAT_QUEUED_COUNT: &str = "chat.queued_count";

/// Translation key for `chat.charter_title` ("Mission Charter").
pub const I18N_KEY_CHAT_CHARTER_TITLE: &str = "chat.charter_title";

/// Translation key for `chat.mode_board` ("Board").
pub const I18N_KEY_CHAT_MODE_BOARD: &str = "chat.mode_board";

/// Translation key for `chat.mode_stop` ("Stop").
pub const I18N_KEY_CHAT_MODE_STOP: &str = "chat.mode_stop";

/// Translation key for `chat.mode_exit_plan` ("Exit Plan").
pub const I18N_KEY_CHAT_MODE_EXIT_PLAN: &str = "chat.mode_exit_plan";

/// Translation key for `chat.mode_plan_readonly` ("Read-Only Plan").
pub const I18N_KEY_CHAT_MODE_PLAN_READONLY: &str = "chat.mode_plan_readonly";

/// Translation key for `models.btn_add` ("+ Add Model").
pub const I18N_KEY_MODELS_BTN_ADD: &str = "models.btn_add";

/// Translation key for `models.btn_close` ("Close").
pub const I18N_KEY_MODELS_BTN_CLOSE: &str = "models.btn_close";

/// Translation key for `models.adv_tuning` ("Advanced Tuning").
pub const I18N_KEY_MODELS_ADV_TUNING: &str = "models.adv_tuning";

/// Translation key for `models.effort_default` ("Default").
pub const I18N_KEY_MODELS_EFFORT_DEFAULT: &str = "models.effort_default";

/// Translation key for `models.effort_low` ("Low").
pub const I18N_KEY_MODELS_EFFORT_LOW: &str = "models.effort_low";

/// Translation key for `models.effort_medium` ("Medium").
pub const I18N_KEY_MODELS_EFFORT_MEDIUM: &str = "models.effort_medium";

/// Translation key for `models.effort_high` ("High").
pub const I18N_KEY_MODELS_EFFORT_HIGH: &str = "models.effort_high";

/// Translation key for `plugins.tab_core` ("Core").
pub const I18N_KEY_PLUGINS_TAB_CORE: &str = "plugins.tab_core";

/// Translation key for `plugins.tab_optional` ("Optional").
pub const I18N_KEY_PLUGINS_TAB_OPTIONAL: &str = "plugins.tab_optional";

/// Translation key for `plugins.tab_imported` ("Imported").
pub const I18N_KEY_PLUGINS_TAB_IMPORTED: &str = "plugins.tab_imported";

/// Translation key for `plugins.kpi_total` ("Installed").
pub const I18N_KEY_PLUGINS_KPI_TOTAL: &str = "plugins.kpi_total";

/// Translation key for `plugins.kpi_total_cap` ("Built-in + external").
pub const I18N_KEY_PLUGINS_KPI_TOTAL_CAP: &str = "plugins.kpi_total_cap";

/// Translation key for `plugins.kpi_active` ("Active").
pub const I18N_KEY_PLUGINS_KPI_ACTIVE: &str = "plugins.kpi_active";

/// Translation key for `plugins.kpi_active_cap` ("Enabled live").
pub const I18N_KEY_PLUGINS_KPI_ACTIVE_CAP: &str = "plugins.kpi_active_cap";

/// Translation key for `plugins.kpi_imported` ("Imported").
pub const I18N_KEY_PLUGINS_KPI_IMPORTED: &str = "plugins.kpi_imported";

/// Translation key for `plugins.kpi_imported_cap` ("Dynamic plugin.json").
pub const I18N_KEY_PLUGINS_KPI_IMPORTED_CAP: &str = "plugins.kpi_imported_cap";

/// Translation key for `plugins.kpi_surface` ("Active Surface").
pub const I18N_KEY_PLUGINS_KPI_SURFACE: &str = "plugins.kpi_surface";

/// Translation key for `plugins.kpi_surface_cap` ("Commands & LLM tools").
pub const I18N_KEY_PLUGINS_KPI_SURFACE_CAP: &str = "plugins.kpi_surface_cap";

/// Translation key for `plugins.cat_core` ("Core").
pub const I18N_KEY_PLUGINS_CAT_CORE: &str = "plugins.cat_core";

/// Translation key for `plugins.cat_workspace` ("Workspace").
pub const I18N_KEY_PLUGINS_CAT_WORKSPACE: &str = "plugins.cat_workspace";

/// Translation key for `plugins.cat_automation` ("Automation").
pub const I18N_KEY_PLUGINS_CAT_AUTOMATION: &str = "plugins.cat_automation";

/// Translation key for `plugins.cat_orchestration` ("Orchestration").
pub const I18N_KEY_PLUGINS_CAT_ORCHESTRATION: &str = "plugins.cat_orchestration";

/// Translation key for `plugins.cat_knowledge` ("Knowledge").
pub const I18N_KEY_PLUGINS_CAT_KNOWLEDGE: &str = "plugins.cat_knowledge";

/// Translation key for `plugins.cat_integration` ("Integration").
pub const I18N_KEY_PLUGINS_CAT_INTEGRATION: &str = "plugins.cat_integration";

/// Translation key for `plugins.cat_appearance` ("Appearance").
pub const I18N_KEY_PLUGINS_CAT_APPEARANCE: &str = "plugins.cat_appearance";

/// Translation key for `plugins.cat_custom` ("Custom").
pub const I18N_KEY_PLUGINS_CAT_CUSTOM: &str = "plugins.cat_custom";

/// Translation key for `plugins.origin_core` ("Core").
pub const I18N_KEY_PLUGINS_ORIGIN_CORE: &str = "plugins.origin_core";

/// Translation key for `plugins.origin_builtin` ("Built-in").
pub const I18N_KEY_PLUGINS_ORIGIN_BUILTIN: &str = "plugins.origin_builtin";

/// Translation key for `plugins.btn_open` ("Open").
pub const I18N_KEY_PLUGINS_BTN_OPEN: &str = "plugins.btn_open";

/// Translation key for `plugins.btn_clear` ("Clear").
pub const I18N_KEY_PLUGINS_BTN_CLEAR: &str = "plugins.btn_clear";

/// Translation key for `plugins.chip_views` ("Views: {count}").
pub const I18N_KEY_PLUGINS_CHIP_VIEWS: &str = "plugins.chip_views";

/// Translation key for `plugins.chip_commands` ("Commands: {count}").
pub const I18N_KEY_PLUGINS_CHIP_COMMANDS: &str = "plugins.chip_commands";

/// Translation key for `plugins.chip_tools` ("Tools: {count}").
pub const I18N_KEY_PLUGINS_CHIP_TOOLS: &str = "plugins.chip_tools";

/// Translation key for `plugins.chip_skills` ("Skills: {count}").
pub const I18N_KEY_PLUGINS_CHIP_SKILLS: &str = "plugins.chip_skills";

/// Translation key for `plugins.empty_desc` ("Try clearing the search query, switching filter tabs, or importing a sample plugin above.").
pub const I18N_KEY_PLUGINS_EMPTY_DESC: &str = "plugins.empty_desc";

/// Translation key for `plugins.studio_samples` ("1-Click Sample Templates").
pub const I18N_KEY_PLUGINS_STUDIO_SAMPLES: &str = "plugins.studio_samples";

/// Translation key for `voice.status_connecting` ("Connecting...").
pub const I18N_KEY_VOICE_STATUS_CONNECTING: &str = "voice.status_connecting";

/// Translation key for `voice.status_listening` ("Listening...").
pub const I18N_KEY_VOICE_STATUS_LISTENING: &str = "voice.status_listening";

/// Translation key for `voice.status_transcribing` ("Transcribing...").
pub const I18N_KEY_VOICE_STATUS_TRANSCRIBING: &str = "voice.status_transcribing";

/// Translation key for `voice.status_thinking` ("Thinking...").
pub const I18N_KEY_VOICE_STATUS_THINKING: &str = "voice.status_thinking";

/// Translation key for `voice.status_speaking` ("Speaking...").
pub const I18N_KEY_VOICE_STATUS_SPEAKING: &str = "voice.status_speaking";

/// Translation key for `voice.status_muted` ("Muted").
pub const I18N_KEY_VOICE_STATUS_MUTED: &str = "voice.status_muted";

/// Translation key for `voice.status_idle` ("Connected").
pub const I18N_KEY_VOICE_STATUS_IDLE: &str = "voice.status_idle";

/// Translation key for `voice.session_fallback` ("Session").
pub const I18N_KEY_VOICE_SESSION_FALLBACK: &str = "voice.session_fallback";

/// Translation key for `voice.btn_record` ("Record").
pub const I18N_KEY_VOICE_BTN_RECORD: &str = "voice.btn_record";

/// Translation key for `voice.btn_stop_mic` ("Stop Mic").
pub const I18N_KEY_VOICE_BTN_STOP_MIC: &str = "voice.btn_stop_mic";

/// Translation key for `voice.btn_speak` ("Speak").
pub const I18N_KEY_VOICE_BTN_SPEAK: &str = "voice.btn_speak";

/// Translation key for `voice.btn_stop_speak` ("Stop").
pub const I18N_KEY_VOICE_BTN_STOP_SPEAK: &str = "voice.btn_stop_speak";

/// Translation key for `voice.btn_transcribe` ("Transcribe").
pub const I18N_KEY_VOICE_BTN_TRANSCRIBE: &str = "voice.btn_transcribe";

/// Translation key for `voice.btn_use` ("Use").
pub const I18N_KEY_VOICE_BTN_USE: &str = "voice.btn_use";

/// Translation key for `voice.btn_call` ("Voice Call").
pub const I18N_KEY_VOICE_BTN_CALL: &str = "voice.btn_call";

/// Translation key for `voice.btn_refresh` ("Refresh").
pub const I18N_KEY_VOICE_BTN_REFRESH: &str = "voice.btn_refresh";

/// Translation key for `voice.btn_install_runtime` ("Install Runtime").
pub const I18N_KEY_VOICE_BTN_INSTALL_RUNTIME: &str = "voice.btn_install_runtime";

/// Translation key for `voice.sec_tts` ("Text-to-Speech (TTS) Models").
pub const I18N_KEY_VOICE_SEC_TTS: &str = "voice.sec_tts";

/// Translation key for `voice.sec_stt` ("Speech-to-Text (STT) Models").
pub const I18N_KEY_VOICE_SEC_STT: &str = "voice.sec_stt";

/// Translation key for `voice.badge_active` ("Active").
pub const I18N_KEY_VOICE_BADGE_ACTIVE: &str = "voice.badge_active";

/// Translation key for `voice.badge_installed` ("Installed").
pub const I18N_KEY_VOICE_BADGE_INSTALLED: &str = "voice.badge_installed";

/// Translation key for `voice.opt_auto_speak` ("Auto-Speak").
pub const I18N_KEY_VOICE_OPT_AUTO_SPEAK: &str = "voice.opt_auto_speak";

/// Translation key for `voice.opt_auto_submit` ("Auto-Send").
pub const I18N_KEY_VOICE_OPT_AUTO_SUBMIT: &str = "voice.opt_auto_submit";

/// Translation key for `voice.runtime_title` ("Local Voice Runtime").
pub const I18N_KEY_VOICE_RUNTIME_TITLE: &str = "voice.runtime_title";

/// Translation key for `voice.runtime_ready` ("Ready").
pub const I18N_KEY_VOICE_RUNTIME_READY: &str = "voice.runtime_ready";

/// Translation key for `voice.runtime_missing` ("Not Installed").
pub const I18N_KEY_VOICE_RUNTIME_MISSING: &str = "voice.runtime_missing";

/// Translation key for `workbench.memory_title` ("Long-Term Memory").
pub const I18N_KEY_WORKBENCH_MEMORY_TITLE: &str = "workbench.memory_title";

/// Translation key for `workbench.memory_remember` ("Remember").
pub const I18N_KEY_WORKBENCH_MEMORY_REMEMBER: &str = "workbench.memory_remember";

/// Translation key for `workbench.memory_recall` ("Recall").
pub const I18N_KEY_WORKBENCH_MEMORY_RECALL: &str = "workbench.memory_recall";

/// Translation key for `workbench.memory_forget` ("Forget").
pub const I18N_KEY_WORKBENCH_MEMORY_FORGET: &str = "workbench.memory_forget";

/// Translation key for `workbench.deepsearch_title` ("DeepSearch Workspace").
pub const I18N_KEY_WORKBENCH_DEEPSEARCH_TITLE: &str = "workbench.deepsearch_title";

/// Translation key for `workbench.deepsearch_run` ("Search").
pub const I18N_KEY_WORKBENCH_DEEPSEARCH_RUN: &str = "workbench.deepsearch_run";

/// Translation key for `workbench.replay_title` ("Replay & Evals").
pub const I18N_KEY_WORKBENCH_REPLAY_TITLE: &str = "workbench.replay_title";

/// Translation key for `workbench.replay_evals` ("Evals").
pub const I18N_KEY_WORKBENCH_REPLAY_EVALS: &str = "workbench.replay_evals";

/// Translation key for `workbench.replay_record` ("Record Eval").
pub const I18N_KEY_WORKBENCH_REPLAY_RECORD: &str = "workbench.replay_record";

/// Translation key for `workbench.computer_use_title` ("Computer Use (Accessibility)").
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_TITLE: &str = "workbench.computer_use_title";

/// Translation key for `workbench.computer_use_inspect` ("Inspect").
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_INSPECT: &str = "workbench.computer_use_inspect";

/// Translation key for `workbench.computer_use_list_apps` ("List Apps").
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_LIST_APPS: &str = "workbench.computer_use_list_apps";

/// Translation key for `workbench.computer_use_foreground` ("Foreground Tree").
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_FOREGROUND: &str = "workbench.computer_use_foreground";

/// Translation key for `analytics.gran_min` ("Min").
pub const I18N_KEY_ANALYTICS_GRAN_MIN: &str = "analytics.gran_min";

/// Translation key for `analytics.gran_hour` ("Hour").
pub const I18N_KEY_ANALYTICS_GRAN_HOUR: &str = "analytics.gran_hour";

/// Translation key for `analytics.gran_day` ("Day").
pub const I18N_KEY_ANALYTICS_GRAN_DAY: &str = "analytics.gran_day";

/// Translation key for `analytics.gran_month` ("Month").
pub const I18N_KEY_ANALYTICS_GRAN_MONTH: &str = "analytics.gran_month";

/// Translation key for `analytics.gran_year` ("Year").
pub const I18N_KEY_ANALYTICS_GRAN_YEAR: &str = "analytics.gran_year";

/// Translation key for `analytics.series_cached` ("Cached").
pub const I18N_KEY_ANALYTICS_SERIES_CACHED: &str = "analytics.series_cached";

/// Translation key for `analytics.weekday_mon` ("Mon").
pub const I18N_KEY_ANALYTICS_WEEKDAY_MON: &str = "analytics.weekday_mon";

/// Translation key for `analytics.weekday_tue` ("Tue").
pub const I18N_KEY_ANALYTICS_WEEKDAY_TUE: &str = "analytics.weekday_tue";

/// Translation key for `analytics.weekday_wed` ("Wed").
pub const I18N_KEY_ANALYTICS_WEEKDAY_WED: &str = "analytics.weekday_wed";

/// Translation key for `analytics.weekday_thu` ("Thu").
pub const I18N_KEY_ANALYTICS_WEEKDAY_THU: &str = "analytics.weekday_thu";

/// Translation key for `analytics.weekday_fri` ("Fri").
pub const I18N_KEY_ANALYTICS_WEEKDAY_FRI: &str = "analytics.weekday_fri";

/// Translation key for `analytics.weekday_sat` ("Sat").
pub const I18N_KEY_ANALYTICS_WEEKDAY_SAT: &str = "analytics.weekday_sat";

/// Translation key for `analytics.weekday_sun` ("Sun").
pub const I18N_KEY_ANALYTICS_WEEKDAY_SUN: &str = "analytics.weekday_sun";

/// Translation key for `terminal.target_local` ("Local").
pub const I18N_KEY_TERMINAL_TARGET_LOCAL: &str = "terminal.target_local";

/// Translation key for `terminal.target_remote` ("Remote").
pub const I18N_KEY_TERMINAL_TARGET_REMOTE: &str = "terminal.target_remote";

/// Translation key for `terminal.btn_clear` ("Clear Logs").
pub const I18N_KEY_TERMINAL_BTN_CLEAR: &str = "terminal.btn_clear";

/// Translation key for `schedules.btn_details` ("Details").
pub const I18N_KEY_SCHEDULES_BTN_DETAILS: &str = "schedules.btn_details";

/// Translation key for `schedules.btn_hide_details` ("Hide").
pub const I18N_KEY_SCHEDULES_BTN_HIDE_DETAILS: &str = "schedules.btn_hide_details";

/// Translation key for `schedules.overlap_skip` ("Skip").
pub const I18N_KEY_SCHEDULES_OVERLAP_SKIP: &str = "schedules.overlap_skip";

/// Translation key for `schedules.overlap_queue` ("Queue").
pub const I18N_KEY_SCHEDULES_OVERLAP_QUEUE: &str = "schedules.overlap_queue";

/// Translation key for `schedules.overlap_parallel` ("Parallel").
pub const I18N_KEY_SCHEDULES_OVERLAP_PARALLEL: &str = "schedules.overlap_parallel";

/// Translation key for `skills.btn_load` ("Load").
pub const I18N_KEY_SKILLS_BTN_LOAD: &str = "skills.btn_load";

/// Translation key for `skills.btn_unload` ("Unload").
pub const I18N_KEY_SKILLS_BTN_UNLOAD: &str = "skills.btn_unload";

/// Translation key for `palette.pill_view` ("VIEW").
pub const I18N_KEY_PALETTE_PILL_VIEW: &str = "palette.pill_view";

/// Translation key for `palette.pill_cmd` ("CMD").
pub const I18N_KEY_PALETTE_PILL_CMD: &str = "palette.pill_cmd";

/// Translation key for `palette.pill_plugin_on` ("ON").
pub const I18N_KEY_PALETTE_PILL_PLUGIN_ON: &str = "palette.pill_plugin_on";

/// Translation key for `palette.pill_plugin_off` ("OFF").
pub const I18N_KEY_PALETTE_PILL_PLUGIN_OFF: &str = "palette.pill_plugin_off";

/// Translation key for `palette.pill_model` ("MODEL").
pub const I18N_KEY_PALETTE_PILL_MODEL: &str = "palette.pill_model";

/// Translation key for `palette.pill_action` ("ACTION").
pub const I18N_KEY_PALETTE_PILL_ACTION: &str = "palette.pill_action";

/// Translation key for `palette.results_count` ("{count} results").
pub const I18N_KEY_PALETTE_RESULTS_COUNT: &str = "palette.results_count";

/// Translation key for `chat.remote_reconnect` ("Reconnect").
pub const I18N_KEY_CHAT_REMOTE_RECONNECT: &str = "chat.remote_reconnect";

/// Translation key for `chat.remote_offline` ("Disconnected").
pub const I18N_KEY_CHAT_REMOTE_OFFLINE: &str = "chat.remote_offline";

/// Translation key for `settings.field_keep_ratio` ("Keep Ratio (%)").
pub const I18N_KEY_SETTINGS_FIELD_KEEP_RATIO: &str = "settings.field_keep_ratio";

/// Translation key for `settings.sec_roles` ("Sub-Agent Roles").
pub const I18N_KEY_SETTINGS_SEC_ROLES: &str = "settings.sec_roles";

/// Translation key for `settings.roles_sub`.
pub const I18N_KEY_SETTINGS_ROLES_SUB: &str = "settings.roles_sub";

/// Translation key for `settings.roles_empty`.
pub const I18N_KEY_SETTINGS_ROLES_EMPTY: &str = "settings.roles_empty";

/// Translation key for `settings.roles_name`.
pub const I18N_KEY_SETTINGS_ROLES_NAME: &str = "settings.roles_name";

/// Translation key for `settings.roles_identity`.
pub const I18N_KEY_SETTINGS_ROLES_IDENTITY: &str = "settings.roles_identity";

/// Translation key for `settings.roles_model`.
pub const I18N_KEY_SETTINGS_ROLES_MODEL: &str = "settings.roles_model";

/// Translation key for `settings.roles_prompt`.
pub const I18N_KEY_SETTINGS_ROLES_PROMPT: &str = "settings.roles_prompt";

/// Translation key for `settings.roles_readonly`.
pub const I18N_KEY_SETTINGS_ROLES_READONLY: &str = "settings.roles_readonly";

/// Translation key for `settings.roles_save`.
pub const I18N_KEY_SETTINGS_ROLES_SAVE: &str = "settings.roles_save";

/// Translation key for `settings.roles_edit`.
pub const I18N_KEY_SETTINGS_ROLES_EDIT: &str = "settings.roles_edit";

/// Translation key for `settings.roles_delete`.
pub const I18N_KEY_SETTINGS_ROLES_DELETE: &str = "settings.roles_delete";

/// Translation key for `settings.sec_new_session`.
pub const I18N_KEY_SETTINGS_SEC_NEW_SESSION: &str = "settings.sec_new_session";

/// Translation key for `settings.new_session_sub`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_SUB: &str = "settings.new_session_sub";

/// Translation key for `settings.new_session_ws`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_WS: &str = "settings.new_session_ws";

/// Translation key for `settings.new_session_perm`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_PERM: &str = "settings.new_session_perm";

/// Translation key for `settings.new_session_model`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_MODEL: &str = "settings.new_session_model";

/// Translation key for `settings.new_session_save`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_SAVE: &str = "settings.new_session_save";

/// Translation key for `settings.ws_session_note`.
pub const I18N_KEY_SETTINGS_WS_SESSION_NOTE: &str = "settings.ws_session_note";

/// Translation key for `settings.sec_updates`.
pub const I18N_KEY_SETTINGS_SEC_UPDATES: &str = "settings.sec_updates";

/// Translation key for `settings.updates_sub`.
pub const I18N_KEY_SETTINGS_UPDATES_SUB: &str = "settings.updates_sub";

/// Translation key for `settings.upd_cur`.
pub const I18N_KEY_SETTINGS_UPD_CUR: &str = "settings.upd_cur";

/// Translation key for `settings.upd_target`.
pub const I18N_KEY_SETTINGS_UPD_TARGET: &str = "settings.upd_target";

/// Translation key for `settings.upd_latest`.
pub const I18N_KEY_SETTINGS_UPD_LATEST: &str = "settings.upd_latest";

/// Translation key for `settings.upd_wasm`.
pub const I18N_KEY_SETTINGS_UPD_WASM: &str = "settings.upd_wasm";

/// Translation key for `settings.upd_not_checked`.
pub const I18N_KEY_SETTINGS_UPD_NOT_CHECKED: &str = "settings.upd_not_checked";

/// Translation key for `settings.upd_builtin`.
pub const I18N_KEY_SETTINGS_UPD_BUILTIN: &str = "settings.upd_builtin";

/// Translation key for `settings.upd_phase_idle`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_IDLE: &str = "settings.upd_phase_idle";

/// Translation key for `settings.upd_phase_checking`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_CHECKING: &str = "settings.upd_phase_checking";

/// Translation key for `settings.upd_phase_up_to_date`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_UP_TO_DATE: &str = "settings.upd_phase_up_to_date";

/// Translation key for `settings.upd_phase_available`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_AVAILABLE: &str = "settings.upd_phase_available";

/// Translation key for `settings.upd_phase_downloading`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_DOWNLOADING: &str = "settings.upd_phase_downloading";

/// Translation key for `settings.upd_phase_verifying`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_VERIFYING: &str = "settings.upd_phase_verifying";

/// Translation key for `settings.upd_phase_ready`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_READY: &str = "settings.upd_phase_ready";

/// Translation key for `settings.upd_phase_applied`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_APPLIED: &str = "settings.upd_phase_applied";

/// Translation key for `settings.upd_phase_installing`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_INSTALLING: &str = "settings.upd_phase_installing";

/// Translation key for `settings.upd_phase_failed`.
pub const I18N_KEY_SETTINGS_UPD_PHASE_FAILED: &str = "settings.upd_phase_failed";

/// Translation key for `settings.upd_sha256_ok`.
pub const I18N_KEY_SETTINGS_UPD_SHA256_OK: &str = "settings.upd_sha256_ok";

/// Translation key for `settings.upd_notify_note`.
pub const I18N_KEY_SETTINGS_UPD_NOTIFY_NOTE: &str = "settings.upd_notify_note";

/// Translation key for `settings.upd_btn_check`.
pub const I18N_KEY_SETTINGS_UPD_BTN_CHECK: &str = "settings.upd_btn_check";

/// Translation key for `settings.upd_btn_retry`.
pub const I18N_KEY_SETTINGS_UPD_BTN_RETRY: &str = "settings.upd_btn_retry";

/// Translation key for `settings.upd_btn_wasm`.
pub const I18N_KEY_SETTINGS_UPD_BTN_WASM: &str = "settings.upd_btn_wasm";

/// Translation key for `settings.upd_btn_installer`.
pub const I18N_KEY_SETTINGS_UPD_BTN_INSTALLER: &str = "settings.upd_btn_installer";

/// Translation key for `settings.upd_btn_cancel`.
pub const I18N_KEY_SETTINGS_UPD_BTN_CANCEL: &str = "settings.upd_btn_cancel";

/// Translation key for `settings.upd_btn_install_now`.
pub const I18N_KEY_SETTINGS_UPD_BTN_INSTALL_NOW: &str = "settings.upd_btn_install_now";

/// Translation key for `settings.upd_btn_restore`.
pub const I18N_KEY_SETTINGS_UPD_BTN_RESTORE: &str = "settings.upd_btn_restore";

/// Translation key for `settings.upd_btn_open_release`.
pub const I18N_KEY_SETTINGS_UPD_BTN_OPEN_RELEASE: &str = "settings.upd_btn_open_release";

/// Translation key for `settings.upd_slot_fallback`.
pub const I18N_KEY_SETTINGS_UPD_SLOT_FALLBACK: &str = "settings.upd_slot_fallback";

/// Translation key for `shell.upd_downloading`.
pub const I18N_KEY_SHELL_UPD_DOWNLOADING: &str = "shell.upd_downloading";

/// Translation key for `shell.upd_verifying`.
pub const I18N_KEY_SHELL_UPD_VERIFYING: &str = "shell.upd_verifying";

/// Translation key for `chat.tab_snapshots`.
pub const I18N_KEY_CHAT_TAB_SNAPSHOTS: &str = "chat.tab_snapshots";

/// Translation key for `chat.snapshots_title`.
pub const I18N_KEY_CHAT_SNAPSHOTS_TITLE: &str = "chat.snapshots_title";

/// Translation key for `chat.snapshots_empty`.
pub const I18N_KEY_CHAT_SNAPSHOTS_EMPTY: &str = "chat.snapshots_empty";

/// Translation key for `chat.snapshots_save`.
pub const I18N_KEY_CHAT_SNAPSHOTS_SAVE: &str = "chat.snapshots_save";

/// Translation key for `chat.snapshots_restore`.
pub const I18N_KEY_CHAT_SNAPSHOTS_RESTORE: &str = "chat.snapshots_restore";

/// Translation key for `chat.snapshots_delete`.
pub const I18N_KEY_CHAT_SNAPSHOTS_DELETE: &str = "chat.snapshots_delete";

/// Translation key for `chat.prompt_refresh_pill`.
pub const I18N_KEY_CHAT_PROMPT_REFRESH_PILL: &str = "chat.prompt_refresh_pill";

/// Translation key for `chat.prompt_refresh_a11y`.
pub const I18N_KEY_CHAT_PROMPT_REFRESH_A11Y: &str = "chat.prompt_refresh_a11y";

/// Translation key for `settings.pairing_title`.
pub const I18N_KEY_SETTINGS_PAIRING_TITLE: &str = "settings.pairing_title";

/// Translation key for `settings.pairing_coord`.
pub const I18N_KEY_SETTINGS_PAIRING_COORD: &str = "settings.pairing_coord";

/// Translation key for `settings.pairing_worker`.
pub const I18N_KEY_SETTINGS_PAIRING_WORKER: &str = "settings.pairing_worker";

/// Translation key for `settings.pairing_regime`.
pub const I18N_KEY_SETTINGS_PAIRING_REGIME: &str = "settings.pairing_regime";

/// Translation key for `settings.pairing_apply`.
pub const I18N_KEY_SETTINGS_PAIRING_APPLY: &str = "settings.pairing_apply";

/// Translation key for `settings.pairing_inverted`.
pub const I18N_KEY_SETTINGS_PAIRING_INVERTED: &str = "settings.pairing_inverted";

/// Translation key for `settings.pairing_unset`.
pub const I18N_KEY_SETTINGS_PAIRING_UNSET: &str = "settings.pairing_unset";

/// Translation key for `view.palette_header`.
pub const I18N_KEY_VIEW_PALETTE_HEADER: &str = "view.palette_header";

/// Translation key for `view.explorer_pane`.
pub const I18N_KEY_VIEW_EXPLORER_PANE: &str = "view.explorer_pane";

/// Translation key for `view.explorer_viewer`.
pub const I18N_KEY_VIEW_EXPLORER_VIEWER: &str = "view.explorer_viewer";

/// Translation key for `view.theme_settings`.
pub const I18N_KEY_VIEW_THEME_SETTINGS: &str = "view.theme_settings";

/// Translation key for `view.theme_header`.
pub const I18N_KEY_VIEW_THEME_HEADER: &str = "view.theme_header";

/// Translation key for `view.models_header`.
pub const I18N_KEY_VIEW_MODELS_HEADER: &str = "view.models_header";

/// Translation key for `perm.label`.
pub const I18N_KEY_PERM_LABEL: &str = "perm.label";

/// Translation key for `perm.ask_always`.
pub const I18N_KEY_PERM_ASK_ALWAYS: &str = "perm.ask_always";

/// Translation key for `perm.accept_edits`.
pub const I18N_KEY_PERM_ACCEPT_EDITS: &str = "perm.accept_edits";

/// Translation key for `perm.auto_safe`.
pub const I18N_KEY_PERM_AUTO_SAFE: &str = "perm.auto_safe";

/// Translation key for `perm.yolo_full`.
pub const I18N_KEY_PERM_YOLO_FULL: &str = "perm.yolo_full";

/// Translation key for `perm.opt_plan`.
pub const I18N_KEY_PERM_OPT_PLAN: &str = "perm.opt_plan";

/// Translation key for `perm.switched_posture`.
pub const I18N_KEY_PERM_SWITCHED_POSTURE: &str = "perm.switched_posture";

/// Translation key for `perm.harness_flags`.
pub const I18N_KEY_PERM_HARNESS_FLAGS: &str = "perm.harness_flags";

/// Translation key for `perm.harness_flags_none`.
pub const I18N_KEY_PERM_HARNESS_FLAGS_NONE: &str = "perm.harness_flags_none";

/// Translation key for `harness.native_shell`.
pub const I18N_KEY_HARNESS_NATIVE_SHELL: &str = "harness.native_shell";

/// Translation key for `budget.normal`.
pub const I18N_KEY_BUDGET_NORMAL: &str = "budget.normal";

/// Translation key for `budget.aggressive_fold`.
pub const I18N_KEY_BUDGET_AGGRESSIVE_FOLD: &str = "budget.aggressive_fold";

/// Translation key for `budget.compact_required`.
pub const I18N_KEY_BUDGET_COMPACT_REQUIRED: &str = "budget.compact_required";

/// Translation key for `budget.normal_fmt`.
pub const I18N_KEY_BUDGET_NORMAL_FMT: &str = "budget.normal_fmt";

/// Translation key for `budget.aggressive_fold_fmt`.
pub const I18N_KEY_BUDGET_AGGRESSIVE_FOLD_FMT: &str = "budget.aggressive_fold_fmt";

/// Translation key for `budget.compact_required_fmt`.
pub const I18N_KEY_BUDGET_COMPACT_REQUIRED_FMT: &str = "budget.compact_required_fmt";

/// Translation key for `common.action`.
pub const I18N_KEY_COMMON_ACTION: &str = "common.action";

/// Translation key for `common.copied_clipboard`.
pub const I18N_KEY_COMMON_COPIED_CLIPBOARD: &str = "common.copied_clipboard";

/// Translation key for `common.no_output`.
pub const I18N_KEY_COMMON_NO_OUTPUT: &str = "common.no_output";

/// Translation key for `common.never`.
pub const I18N_KEY_COMMON_NEVER: &str = "common.never";

/// Translation key for `common.before`.
pub const I18N_KEY_COMMON_BEFORE: &str = "common.before";

/// Translation key for `common.after`.
pub const I18N_KEY_COMMON_AFTER: &str = "common.after";

/// Translation key for `common.input`.
pub const I18N_KEY_COMMON_INPUT: &str = "common.input";

/// Translation key for `common.output`.
pub const I18N_KEY_COMMON_OUTPUT: &str = "common.output";

/// Translation key for `common.label`.
pub const I18N_KEY_COMMON_LABEL: &str = "common.label";

/// Translation key for `common.created`.
pub const I18N_KEY_COMMON_CREATED: &str = "common.created";

/// Translation key for `common.version`.
pub const I18N_KEY_COMMON_VERSION: &str = "common.version";

/// Translation key for `common.state`.
pub const I18N_KEY_COMMON_STATE: &str = "common.state";

/// Translation key for `common.detail`.
pub const I18N_KEY_COMMON_DETAIL: &str = "common.detail";

/// Translation key for `common.node`.
pub const I18N_KEY_COMMON_NODE: &str = "common.node";

/// Translation key for `common.rule`.
pub const I18N_KEY_COMMON_RULE: &str = "common.rule";

/// Translation key for `common.verdict`.
pub const I18N_KEY_COMMON_VERDICT: &str = "common.verdict";

/// Translation key for `common.messages`.
pub const I18N_KEY_COMMON_MESSAGES: &str = "common.messages";

/// Translation key for `common.plugin`.
pub const I18N_KEY_COMMON_PLUGIN: &str = "common.plugin";

/// Translation key for `common.command`.
pub const I18N_KEY_COMMON_COMMAND: &str = "common.command";

/// Translation key for `common.usage`.
pub const I18N_KEY_COMMON_USAGE: &str = "common.usage";

/// Translation key for `common.category`.
pub const I18N_KEY_COMMON_CATEGORY: &str = "common.category";

/// Translation key for `common.mainstream`.
pub const I18N_KEY_COMMON_MAINSTREAM: &str = "common.mainstream";

/// Translation key for `common.trigger`.
pub const I18N_KEY_COMMON_TRIGGER: &str = "common.trigger";

/// Translation key for `common.enabled`.
pub const I18N_KEY_COMMON_ENABLED: &str = "common.enabled";

/// Translation key for `common.stopped`.
pub const I18N_KEY_COMMON_STOPPED: &str = "common.stopped";

/// Translation key for `common.filter`.
pub const I18N_KEY_COMMON_FILTER: &str = "common.filter";

/// Translation key for `common.test`.
pub const I18N_KEY_COMMON_TEST: &str = "common.test";

/// Translation key for `common.play`.
pub const I18N_KEY_COMMON_PLAY: &str = "common.play";

/// Translation key for `common.reset`.
pub const I18N_KEY_COMMON_RESET: &str = "common.reset";

/// Translation key for `common.download`.
pub const I18N_KEY_COMMON_DOWNLOAD: &str = "common.download";

/// Translation key for `common.downloading`.
pub const I18N_KEY_COMMON_DOWNLOADING: &str = "common.downloading";

/// Translation key for `common.role`.
pub const I18N_KEY_COMMON_ROLE: &str = "common.role";

/// Translation key for `common.tool`.
pub const I18N_KEY_COMMON_TOOL: &str = "common.tool";

/// Translation key for `common.skill`.
pub const I18N_KEY_COMMON_SKILL: &str = "common.skill";

/// Translation key for `common.schedule`.
pub const I18N_KEY_COMMON_SCHEDULE: &str = "common.schedule";

/// Translation key for `common.client`.
pub const I18N_KEY_COMMON_CLIENT: &str = "common.client";

/// Translation key for `common.web`.
pub const I18N_KEY_COMMON_WEB: &str = "common.web";

/// Translation key for `common.vision`.
pub const I18N_KEY_COMMON_VISION: &str = "common.vision";

/// Translation key for `common.shell`.
pub const I18N_KEY_COMMON_SHELL: &str = "common.shell";

/// Translation key for `common.filesystem`.
pub const I18N_KEY_COMMON_FILESYSTEM: &str = "common.filesystem";

/// Translation key for `common.read_write`.
pub const I18N_KEY_COMMON_READ_WRITE: &str = "common.read_write";

/// Translation key for `common.portable`.
pub const I18N_KEY_COMMON_PORTABLE: &str = "common.portable";

/// Translation key for `common.monochrome`.
pub const I18N_KEY_COMMON_MONOCHROME: &str = "common.monochrome";

/// Translation key for `common.solo`.
pub const I18N_KEY_COMMON_SOLO: &str = "common.solo";

/// Translation key for `common.delegated`.
pub const I18N_KEY_COMMON_DELEGATED: &str = "common.delegated";

/// Translation key for `common.unfrozen`.
pub const I18N_KEY_COMMON_UNFROZEN: &str = "common.unfrozen";

/// Translation key for `common.builder`.
pub const I18N_KEY_COMMON_BUILDER: &str = "common.builder";

/// Translation key for `common.specialist`.
pub const I18N_KEY_COMMON_SPECIALIST: &str = "common.specialist";

/// Translation key for `common.thinking`.
pub const I18N_KEY_COMMON_THINKING: &str = "common.thinking";

/// Translation key for `common.you`.
pub const I18N_KEY_COMMON_YOU: &str = "common.you";

/// Translation key for `common.agent_client`.
pub const I18N_KEY_COMMON_AGENT_CLIENT: &str = "common.agent_client";

/// Translation key for `common.pc_prefix`.
pub const I18N_KEY_COMMON_PC_PREFIX: &str = "common.pc_prefix";

/// Translation key for `common.remote_pc`.
pub const I18N_KEY_COMMON_REMOTE_PC: &str = "common.remote_pc";

/// Translation key for `common.paired_pc`.
pub const I18N_KEY_COMMON_PAIRED_PC: &str = "common.paired_pc";

/// Translation key for `common.subagent`.
pub const I18N_KEY_COMMON_SUBAGENT: &str = "common.subagent";

/// Translation key for `common.file_singular`.
pub const I18N_KEY_COMMON_FILE_SINGULAR: &str = "common.file_singular";

/// Translation key for `common.file_plural`.
pub const I18N_KEY_COMMON_FILE_PLURAL: &str = "common.file_plural";

/// Translation key for `common.duration_ms`.
pub const I18N_KEY_COMMON_DURATION_MS: &str = "common.duration_ms";

/// Translation key for `common.exit_code`.
pub const I18N_KEY_COMMON_EXIT_CODE: &str = "common.exit_code";

/// Translation key for `common.exit_code_cwd`.
pub const I18N_KEY_COMMON_EXIT_CODE_CWD: &str = "common.exit_code_cwd";

/// Translation key for `common.every_hours`.
pub const I18N_KEY_COMMON_EVERY_HOURS: &str = "common.every_hours";

/// Translation key for `common.every_minutes`.
pub const I18N_KEY_COMMON_EVERY_MINUTES: &str = "common.every_minutes";

/// Translation key for `common.every_seconds`.
pub const I18N_KEY_COMMON_EVERY_SECONDS: &str = "common.every_seconds";

/// Translation key for `dyn.swarm_working`.
pub const I18N_KEY_DYN_SWARM_WORKING: &str = "dyn.swarm_working";

/// Translation key for `dyn.swarm_waiting`.
pub const I18N_KEY_DYN_SWARM_WAITING: &str = "dyn.swarm_waiting";

/// Translation key for `dyn.swarm_finished`.
pub const I18N_KEY_DYN_SWARM_FINISHED: &str = "dyn.swarm_finished";

/// Translation key for `dyn.swarm_working_cap`.
pub const I18N_KEY_DYN_SWARM_WORKING_CAP: &str = "dyn.swarm_working_cap";

/// Translation key for `dyn.swarm_waiting_cap`.
pub const I18N_KEY_DYN_SWARM_WAITING_CAP: &str = "dyn.swarm_waiting_cap";

/// Translation key for `dyn.swarm_finished_cap`.
pub const I18N_KEY_DYN_SWARM_FINISHED_CAP: &str = "dyn.swarm_finished_cap";

/// Translation key for `dyn.streaming_title`.
pub const I18N_KEY_DYN_STREAMING_TITLE: &str = "dyn.streaming_title";

/// Translation key for `dyn.streaming_bytes`.
pub const I18N_KEY_DYN_STREAMING_BYTES: &str = "dyn.streaming_bytes";

/// Translation key for `dyn.progress_complete`.
pub const I18N_KEY_DYN_PROGRESS_COMPLETE: &str = "dyn.progress_complete";

/// Translation key for `dyn.progress_running`.
pub const I18N_KEY_DYN_PROGRESS_RUNNING: &str = "dyn.progress_running";

/// Translation key for `dyn.btn_open_webview`.
pub const I18N_KEY_DYN_BTN_OPEN_WEBVIEW: &str = "dyn.btn_open_webview";

/// Translation key for `dyn.badge_live_webview`.
pub const I18N_KEY_DYN_BADGE_LIVE_WEBVIEW: &str = "dyn.badge_live_webview";

/// Translation key for `dyn.badge_live_euv_app`.
pub const I18N_KEY_DYN_BADGE_LIVE_EUV_APP: &str = "dyn.badge_live_euv_app";

/// Translation key for `dyn.webview_caption`.
pub const I18N_KEY_DYN_WEBVIEW_CAPTION: &str = "dyn.webview_caption";

/// Translation key for `dyn.gate_fallback_title`.
pub const I18N_KEY_DYN_GATE_FALLBACK_TITLE: &str = "dyn.gate_fallback_title";

/// Translation key for `dyn.gate_default_risk`.
pub const I18N_KEY_DYN_GATE_DEFAULT_RISK: &str = "dyn.gate_default_risk";

/// Translation key for `dyn.gate_dock_multi`.
pub const I18N_KEY_DYN_GATE_DOCK_MULTI: &str = "dyn.gate_dock_multi";

/// Translation key for `dyn.gate_dock_more`.
pub const I18N_KEY_DYN_GATE_DOCK_MORE: &str = "dyn.gate_dock_more";

/// Translation key for `dyn.gate_dock_a11y`.
pub const I18N_KEY_DYN_GATE_DOCK_A11Y: &str = "dyn.gate_dock_a11y";

/// Translation key for `dyn.webview_a11y`.
pub const I18N_KEY_DYN_WEBVIEW_A11Y: &str = "dyn.webview_a11y";

/// Translation key for `dyn.live_app_a11y`.
pub const I18N_KEY_DYN_LIVE_APP_A11Y: &str = "dyn.live_app_a11y";

/// Translation key for `dyn.viewport3d_title`.
pub const I18N_KEY_DYN_VIEWPORT3D_TITLE: &str = "dyn.viewport3d_title";

/// Translation key for `dyn.btn_reset_3d_view`.
pub const I18N_KEY_DYN_BTN_RESET_3D_VIEW: &str = "dyn.btn_reset_3d_view";

/// Translation key for `dyn.viewport3d_drag_hint`.
pub const I18N_KEY_DYN_VIEWPORT3D_DRAG_HINT: &str = "dyn.viewport3d_drag_hint";

/// Translation key for `dyn.shape_cube`.
pub const I18N_KEY_DYN_SHAPE_CUBE: &str = "dyn.shape_cube";

/// Translation key for `dyn.shape_octahedron`.
pub const I18N_KEY_DYN_SHAPE_OCTAHEDRON: &str = "dyn.shape_octahedron";

/// Translation key for `dyn.shape_sphere`.
pub const I18N_KEY_DYN_SHAPE_SPHERE: &str = "dyn.shape_sphere";

/// Translation key for `dyn.shape_torus`.
pub const I18N_KEY_DYN_SHAPE_TORUS: &str = "dyn.shape_torus";

/// Translation key for `dyn.shape_pyramid`.
pub const I18N_KEY_DYN_SHAPE_PYRAMID: &str = "dyn.shape_pyramid";

/// Translation key for `dyn.err_http_fetch_wasm`.
pub const I18N_KEY_DYN_ERR_HTTP_FETCH_WASM: &str = "dyn.err_http_fetch_wasm";

/// Translation key for `dyn.err_logic_prefix`.
pub const I18N_KEY_DYN_ERR_LOGIC_PREFIX: &str = "dyn.err_logic_prefix";

/// Translation key for `dyn.questionnaire_selected`.
pub const I18N_KEY_DYN_QUESTIONNAIRE_SELECTED: &str = "dyn.questionnaire_selected";

/// Translation key for `explorer.a11y_code_modal`.
pub const I18N_KEY_EXPLORER_A11Y_CODE_MODAL: &str = "explorer.a11y_code_modal";

/// Translation key for `explorer.a11y_mobile_files`.
pub const I18N_KEY_EXPLORER_A11Y_MOBILE_FILES: &str = "explorer.a11y_mobile_files";

/// Translation key for `explorer.a11y_switch_ws`.
pub const I18N_KEY_EXPLORER_A11Y_SWITCH_WS: &str = "explorer.a11y_switch_ws";

/// Translation key for `palette.empty_sub`.
pub const I18N_KEY_PALETTE_EMPTY_SUB: &str = "palette.empty_sub";

/// Translation key for `palette.hint_keys`.
pub const I18N_KEY_PALETTE_HINT_KEYS: &str = "palette.hint_keys";

/// Translation key for `palette.act_new_thread_desc`.
pub const I18N_KEY_PALETTE_ACT_NEW_THREAD_DESC: &str = "palette.act_new_thread_desc";

/// Translation key for `palette.act_toggle_theme_desc`.
pub const I18N_KEY_PALETTE_ACT_TOGGLE_THEME_DESC: &str = "palette.act_toggle_theme_desc";

/// Translation key for `palette.act_open_models_desc`.
pub const I18N_KEY_PALETTE_ACT_OPEN_MODELS_DESC: &str = "palette.act_open_models_desc";

/// Translation key for `palette.act_open_settings_desc`.
pub const I18N_KEY_PALETTE_ACT_OPEN_SETTINGS_DESC: &str = "palette.act_open_settings_desc";

/// Translation key for `palette.act_import_sample`.
pub const I18N_KEY_PALETTE_ACT_IMPORT_SAMPLE: &str = "palette.act_import_sample";

/// Translation key for `palette.act_import_sample_desc`.
pub const I18N_KEY_PALETTE_ACT_IMPORT_SAMPLE_DESC: &str = "palette.act_import_sample_desc";

/// Translation key for `plugins.btn_sample_cmd`.
pub const I18N_KEY_PLUGINS_BTN_SAMPLE_CMD: &str = "plugins.btn_sample_cmd";

/// Translation key for `plugins.btn_sample_cli`.
pub const I18N_KEY_PLUGINS_BTN_SAMPLE_CLI: &str = "plugins.btn_sample_cli";

/// Translation key for `plugins.btn_sample_skill`.
pub const I18N_KEY_PLUGINS_BTN_SAMPLE_SKILL: &str = "plugins.btn_sample_skill";

/// Translation key for `plugins.field_path_label`.
pub const I18N_KEY_PLUGINS_FIELD_PATH_LABEL: &str = "plugins.field_path_label";

/// Translation key for `plugins.field_path_placeholder`.
pub const I18N_KEY_PLUGINS_FIELD_PATH_PLACEHOLDER: &str = "plugins.field_path_placeholder";

/// Translation key for `plugins.field_json_label`.
pub const I18N_KEY_PLUGINS_FIELD_JSON_LABEL: &str = "plugins.field_json_label";

/// Translation key for `plugins.field_json_placeholder`.
pub const I18N_KEY_PLUGINS_FIELD_JSON_PLACEHOLDER: &str = "plugins.field_json_placeholder";

/// Translation key for `plugins.chip_theme_pack`.
pub const I18N_KEY_PLUGINS_CHIP_THEME_PACK: &str = "plugins.chip_theme_pack";

/// Translation key for `plugins.err_empty_path`.
pub const I18N_KEY_PLUGINS_ERR_EMPTY_PATH: &str = "plugins.err_empty_path";

/// Translation key for `plugins.err_empty_json`.
pub const I18N_KEY_PLUGINS_ERR_EMPTY_JSON: &str = "plugins.err_empty_json";

/// Translation key for `plugins.a11y_locked_core`.
pub const I18N_KEY_PLUGINS_A11Y_LOCKED_CORE: &str = "plugins.a11y_locked_core";

/// Translation key for `progressive.empty_desc`.
pub const I18N_KEY_PROGRESSIVE_EMPTY_DESC: &str = "progressive.empty_desc";

/// Translation key for `progressive.mcp_empty_desc`.
pub const I18N_KEY_PROGRESSIVE_MCP_EMPTY_DESC: &str = "progressive.mcp_empty_desc";

/// Translation key for `progressive.files_header`.
pub const I18N_KEY_PROGRESSIVE_FILES_HEADER: &str = "progressive.files_header";

/// Translation key for `progressive.a11y_rescan`.
pub const I18N_KEY_PROGRESSIVE_A11Y_RESCAN: &str = "progressive.a11y_rescan";

/// Translation key for `progressive.a11y_expand`.
pub const I18N_KEY_PROGRESSIVE_A11Y_EXPAND: &str = "progressive.a11y_expand";

/// Translation key for `progressive.a11y_collapse`.
pub const I18N_KEY_PROGRESSIVE_A11Y_COLLAPSE: &str = "progressive.a11y_collapse";

/// Translation key for `progressive.a11y_open_skill`.
pub const I18N_KEY_PROGRESSIVE_A11Y_OPEN_SKILL: &str = "progressive.a11y_open_skill";

/// Translation key for `schedules.empty_desc`.
pub const I18N_KEY_SCHEDULES_EMPTY_DESC: &str = "schedules.empty_desc";

/// Translation key for `schedules.sec_create_sub`.
pub const I18N_KEY_SCHEDULES_SEC_CREATE_SUB: &str = "schedules.sec_create_sub";

/// Translation key for `schedules.field_name_placeholder`.
pub const I18N_KEY_SCHEDULES_FIELD_NAME_PLACEHOLDER: &str = "schedules.field_name_placeholder";

/// Translation key for `schedules.field_prompt_placeholder`.
pub const I18N_KEY_SCHEDULES_FIELD_PROMPT_PLACEHOLDER: &str = "schedules.field_prompt_placeholder";

/// Translation key for `schedules.state_armed`.
pub const I18N_KEY_SCHEDULES_STATE_ARMED: &str = "schedules.state_armed";

/// Translation key for `schedules.state_queued`.
pub const I18N_KEY_SCHEDULES_STATE_QUEUED: &str = "schedules.state_queued";

/// Translation key for `schedules.state_retrying`.
pub const I18N_KEY_SCHEDULES_STATE_RETRYING: &str = "schedules.state_retrying";

/// Translation key for `schedules.label_prompt`.
pub const I18N_KEY_SCHEDULES_LABEL_PROMPT: &str = "schedules.label_prompt";

/// Translation key for `schedules.label_due_now`.
pub const I18N_KEY_SCHEDULES_LABEL_DUE_NOW: &str = "schedules.label_due_now";

/// Translation key for `schedules.label_overlap`.
pub const I18N_KEY_SCHEDULES_LABEL_OVERLAP: &str = "schedules.label_overlap";

/// Translation key for `schedules.label_retries`.
pub const I18N_KEY_SCHEDULES_LABEL_RETRIES: &str = "schedules.label_retries";

/// Translation key for `schedules.label_timeout`.
pub const I18N_KEY_SCHEDULES_LABEL_TIMEOUT: &str = "schedules.label_timeout";

/// Translation key for `schedules.label_interval`.
pub const I18N_KEY_SCHEDULES_LABEL_INTERVAL: &str = "schedules.label_interval";

/// Translation key for `schedules.btn_hide_full`.
pub const I18N_KEY_SCHEDULES_BTN_HIDE_FULL: &str = "schedules.btn_hide_full";

/// Translation key for `schedules.label_checkpoint`.
pub const I18N_KEY_SCHEDULES_LABEL_CHECKPOINT: &str = "schedules.label_checkpoint";

/// Translation key for `schedules.empty_run_history`.
pub const I18N_KEY_SCHEDULES_EMPTY_RUN_HISTORY: &str = "schedules.empty_run_history";

/// Translation key for `schedules.empty_run_payload`.
pub const I18N_KEY_SCHEDULES_EMPTY_RUN_PAYLOAD: &str = "schedules.empty_run_payload";

/// Translation key for `schedules.retry_suffix`.
pub const I18N_KEY_SCHEDULES_RETRY_SUFFIX: &str = "schedules.retry_suffix";

/// Translation key for `schedules.run_summary_header`.
pub const I18N_KEY_SCHEDULES_RUN_SUMMARY_HEADER: &str = "schedules.run_summary_header";

/// Translation key for `schedules.thread_suffix`.
pub const I18N_KEY_SCHEDULES_THREAD_SUFFIX: &str = "schedules.thread_suffix";

/// Translation key for `schedules.detail_meta`.
pub const I18N_KEY_SCHEDULES_DETAIL_META: &str = "schedules.detail_meta";

/// Translation key for `schedules.msg_added`.
pub const I18N_KEY_SCHEDULES_MSG_ADDED: &str = "schedules.msg_added";

/// Translation key for `schedules.chip_retries`.
pub const I18N_KEY_SCHEDULES_CHIP_RETRIES: &str = "schedules.chip_retries";

/// Translation key for `schedules.runs_heading`.
pub const I18N_KEY_SCHEDULES_RUNS_HEADING: &str = "schedules.runs_heading";

/// Translation key for `schedules.next_in_ms`.
pub const I18N_KEY_SCHEDULES_NEXT_IN_MS: &str = "schedules.next_in_ms";

/// Translation key for `schedules.next_in_s`.
pub const I18N_KEY_SCHEDULES_NEXT_IN_S: &str = "schedules.next_in_s";

/// Translation key for `schedules.fail_suffix`.
pub const I18N_KEY_SCHEDULES_FAIL_SUFFIX: &str = "schedules.fail_suffix";

/// Translation key for `schedules.card_meta`.
pub const I18N_KEY_SCHEDULES_CARD_META: &str = "schedules.card_meta";

/// Translation key for `schedules.checkpoint_line`.
pub const I18N_KEY_SCHEDULES_CHECKPOINT_LINE: &str = "schedules.checkpoint_line";

/// Translation key for `skills.url_placeholder`.
pub const I18N_KEY_SKILLS_URL_PLACEHOLDER: &str = "skills.url_placeholder";

/// Translation key for `skills.scope_btn_workspace`.
pub const I18N_KEY_SKILLS_SCOPE_BTN_WORKSPACE: &str = "skills.scope_btn_workspace";

/// Translation key for `skills.scope_btn_global`.
pub const I18N_KEY_SKILLS_SCOPE_BTN_GLOBAL: &str = "skills.scope_btn_global";

/// Translation key for `skills.conflict_subtitle`.
pub const I18N_KEY_SKILLS_CONFLICT_SUBTITLE: &str = "skills.conflict_subtitle";

/// Translation key for `skills.conflict_existing_hdr`.
pub const I18N_KEY_SKILLS_CONFLICT_EXISTING_HDR: &str = "skills.conflict_existing_hdr";

/// Translation key for `skills.conflict_incoming_hdr`.
pub const I18N_KEY_SKILLS_CONFLICT_INCOMING_HDR: &str = "skills.conflict_incoming_hdr";

/// Translation key for `skills.dup_title`.
pub const I18N_KEY_SKILLS_DUP_TITLE: &str = "skills.dup_title";

/// Translation key for `skills.mgr_empty_title`.
pub const I18N_KEY_SKILLS_MGR_EMPTY_TITLE: &str = "skills.mgr_empty_title";

/// Translation key for `skills.mgr_empty_desc`.
pub const I18N_KEY_SKILLS_MGR_EMPTY_DESC: &str = "skills.mgr_empty_desc";

/// Translation key for `skills.notice_title`.
pub const I18N_KEY_SKILLS_NOTICE_TITLE: &str = "skills.notice_title";

/// Translation key for `skills.err_empty_url`.
pub const I18N_KEY_SKILLS_ERR_EMPTY_URL: &str = "skills.err_empty_url";

/// Translation key for `skills.err_wasm_fetch`.
pub const I18N_KEY_SKILLS_ERR_WASM_FETCH: &str = "skills.err_wasm_fetch";

/// Translation key for `skills.msg_kept_existing`.
pub const I18N_KEY_SKILLS_MSG_KEPT_EXISTING: &str = "skills.msg_kept_existing";

/// Translation key for `skills.msg_fetching_remote`.
pub const I18N_KEY_SKILLS_MSG_FETCHING_REMOTE: &str = "skills.msg_fetching_remote";

/// Translation key for `skills.msg_refetching_remote`.
pub const I18N_KEY_SKILLS_MSG_REFETCHING_REMOTE: &str = "skills.msg_refetching_remote";

/// Translation key for `skills.msg_worker_closed`.
pub const I18N_KEY_SKILLS_MSG_WORKER_CLOSED: &str = "skills.msg_worker_closed";

/// Translation key for `skills.msg_installed`.
pub const I18N_KEY_SKILLS_MSG_INSTALLED: &str = "skills.msg_installed";

/// Translation key for `skills.msg_overwrote_in`.
pub const I18N_KEY_SKILLS_MSG_OVERWROTE_IN: &str = "skills.msg_overwrote_in";

/// Translation key for `skills.msg_collision`.
pub const I18N_KEY_SKILLS_MSG_COLLISION: &str = "skills.msg_collision";

/// Translation key for `skills.msg_refetched`.
pub const I18N_KEY_SKILLS_MSG_REFETCHED: &str = "skills.msg_refetched";

/// Translation key for `skills.msg_overwrote_short`.
pub const I18N_KEY_SKILLS_MSG_OVERWROTE_SHORT: &str = "skills.msg_overwrote_short";

/// Translation key for `skills.msg_autorename_installed`.
pub const I18N_KEY_SKILLS_MSG_AUTORENAME_INSTALLED: &str = "skills.msg_autorename_installed";

/// Translation key for `skills.msg_kept_ws_dup`.
pub const I18N_KEY_SKILLS_MSG_KEPT_WS_DUP: &str = "skills.msg_kept_ws_dup";

/// Translation key for `skills.msg_kept_global_dup`.
pub const I18N_KEY_SKILLS_MSG_KEPT_GLOBAL_DUP: &str = "skills.msg_kept_global_dup";

/// Translation key for `skills.msg_renamed_global_dup`.
pub const I18N_KEY_SKILLS_MSG_RENAMED_GLOBAL_DUP: &str = "skills.msg_renamed_global_dup";

/// Translation key for `skills.msg_refetching_name`.
pub const I18N_KEY_SKILLS_MSG_REFETCHING_NAME: &str = "skills.msg_refetching_name";

/// Translation key for `skills.a11y_toggle_scope`.
pub const I18N_KEY_SKILLS_A11Y_TOGGLE_SCOPE: &str = "skills.a11y_toggle_scope";

/// Translation key for `skills.a11y_refresh`.
pub const I18N_KEY_SKILLS_A11Y_REFRESH: &str = "skills.a11y_refresh";

/// Translation key for `skills.a11y_open_skill`.
pub const I18N_KEY_SKILLS_A11Y_OPEN_SKILL: &str = "skills.a11y_open_skill";

/// Translation key for `skills.a11y_keep_existing`.
pub const I18N_KEY_SKILLS_A11Y_KEEP_EXISTING: &str = "skills.a11y_keep_existing";

/// Translation key for `skills.a11y_overwrite`.
pub const I18N_KEY_SKILLS_A11Y_OVERWRITE: &str = "skills.a11y_overwrite";

/// Translation key for `skills.a11y_autorename`.
pub const I18N_KEY_SKILLS_A11Y_AUTORENAME: &str = "skills.a11y_autorename";

/// Translation key for `skills.a11y_refetch`.
pub const I18N_KEY_SKILLS_A11Y_REFETCH: &str = "skills.a11y_refetch";

/// Translation key for `skills.a11y_load`.
pub const I18N_KEY_SKILLS_A11Y_LOAD: &str = "skills.a11y_load";

/// Translation key for `skills.a11y_unload`.
pub const I18N_KEY_SKILLS_A11Y_UNLOAD: &str = "skills.a11y_unload";

/// Translation key for `workbench.fallback_title`.
pub const I18N_KEY_WORKBENCH_FALLBACK_TITLE: &str = "workbench.fallback_title";

/// Translation key for `workbench.empty_hint`.
pub const I18N_KEY_WORKBENCH_EMPTY_HINT: &str = "workbench.empty_hint";

/// Translation key for `workbench.memory_add_placeholder`.
pub const I18N_KEY_WORKBENCH_MEMORY_ADD_PLACEHOLDER: &str = "workbench.memory_add_placeholder";

/// Translation key for `workbench.memory_recall_placeholder`.
pub const I18N_KEY_WORKBENCH_MEMORY_RECALL_PLACEHOLDER: &str =
    "workbench.memory_recall_placeholder";

/// Translation key for `workbench.memory_forget_placeholder`.
pub const I18N_KEY_WORKBENCH_MEMORY_FORGET_PLACEHOLDER: &str =
    "workbench.memory_forget_placeholder";

/// Translation key for `workbench.memory_empty_hint`.
pub const I18N_KEY_WORKBENCH_MEMORY_EMPTY_HINT: &str = "workbench.memory_empty_hint";

/// Translation key for `workbench.memory_a11y_refresh`.
pub const I18N_KEY_WORKBENCH_MEMORY_A11Y_REFRESH: &str = "workbench.memory_a11y_refresh";

/// Translation key for `workbench.deepsearch_placeholder`.
pub const I18N_KEY_WORKBENCH_DEEPSEARCH_PLACEHOLDER: &str = "workbench.deepsearch_placeholder";

/// Translation key for `workbench.deepsearch_empty_hint`.
pub const I18N_KEY_WORKBENCH_DEEPSEARCH_EMPTY_HINT: &str = "workbench.deepsearch_empty_hint";

/// Translation key for `workbench.replay_btn_record`.
pub const I18N_KEY_WORKBENCH_REPLAY_BTN_RECORD: &str = "workbench.replay_btn_record";

/// Translation key for `workbench.replay_suite_placeholder`.
pub const I18N_KEY_WORKBENCH_REPLAY_SUITE_PLACEHOLDER: &str = "workbench.replay_suite_placeholder";

/// Translation key for `workbench.replay_score_placeholder`.
pub const I18N_KEY_WORKBENCH_REPLAY_SCORE_PLACEHOLDER: &str = "workbench.replay_score_placeholder";

/// Translation key for `workbench.replay_empty_hint`.
pub const I18N_KEY_WORKBENCH_REPLAY_EMPTY_HINT: &str = "workbench.replay_empty_hint";

/// Translation key for `workbench.computer_use_placeholder`.
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_PLACEHOLDER: &str = "workbench.computer_use_placeholder";

/// Translation key for `workbench.computer_use_empty_hint`.
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_EMPTY_HINT: &str = "workbench.computer_use_empty_hint";

/// Translation key for `workbench.computer_use_a11y_settings`.
pub const I18N_KEY_WORKBENCH_COMPUTER_USE_A11Y_SETTINGS: &str =
    "workbench.computer_use_a11y_settings";

/// Translation key for `voice.btn_record_mic`.
pub const I18N_KEY_VOICE_BTN_RECORD_MIC: &str = "voice.btn_record_mic";

/// Translation key for `voice.tts_placeholder`.
pub const I18N_KEY_VOICE_TTS_PLACEHOLDER: &str = "voice.tts_placeholder";

/// Translation key for `voice.stt_placeholder`.
pub const I18N_KEY_VOICE_STT_PLACEHOLDER: &str = "voice.stt_placeholder";

/// Translation key for `voice.opt_auto_speak_replies`.
pub const I18N_KEY_VOICE_OPT_AUTO_SPEAK_REPLIES: &str = "voice.opt_auto_speak_replies";

/// Translation key for `voice.opt_auto_submit_dictation`.
pub const I18N_KEY_VOICE_OPT_AUTO_SUBMIT_DICTATION: &str = "voice.opt_auto_submit_dictation";

/// Translation key for `voice.runtime_ready_label`.
pub const I18N_KEY_VOICE_RUNTIME_READY_LABEL: &str = "voice.runtime_ready_label";

/// Translation key for `voice.runtime_missing_label`.
pub const I18N_KEY_VOICE_RUNTIME_MISSING_LABEL: &str = "voice.runtime_missing_label";

/// Translation key for `voice.default_test_text`.
pub const I18N_KEY_VOICE_DEFAULT_TEST_TEXT: &str = "voice.default_test_text";

/// Translation key for `voice.stt_empty_hint`.
pub const I18N_KEY_VOICE_STT_EMPTY_HINT: &str = "voice.stt_empty_hint";

/// Translation key for `voice.a11y_refresh`.
pub const I18N_KEY_VOICE_A11Y_REFRESH: &str = "voice.a11y_refresh";

/// Translation key for `voice.a11y_dismiss`.
pub const I18N_KEY_VOICE_A11Y_DISMISS: &str = "voice.a11y_dismiss";

/// Translation key for `chat.voice_recording`.
pub const I18N_KEY_CHAT_VOICE_RECORDING: &str = "chat.voice_recording";

/// Translation key for `chat.voice_transcribing`.
pub const I18N_KEY_CHAT_VOICE_TRANSCRIBING: &str = "chat.voice_transcribing";

/// Translation key for `chat.run_details_label`.
pub const I18N_KEY_CHAT_RUN_DETAILS_LABEL: &str = "chat.run_details_label";

/// Translation key for `chat.run_details_calls_suffix`.
pub const I18N_KEY_CHAT_RUN_DETAILS_CALLS_SUFFIX: &str = "chat.run_details_calls_suffix";

/// Translation key for `chat.run_details_calls`.
pub const I18N_KEY_CHAT_RUN_DETAILS_CALLS: &str = "chat.run_details_calls";

/// Translation key for `chat.run_details_topology`.
pub const I18N_KEY_CHAT_RUN_DETAILS_TOPOLOGY: &str = "chat.run_details_topology";

/// Translation key for `chat.run_details_charter`.
pub const I18N_KEY_CHAT_RUN_DETAILS_CHARTER: &str = "chat.run_details_charter";

/// Translation key for `chat.skill_badge_tier0`.
pub const I18N_KEY_CHAT_SKILL_BADGE_TIER0: &str = "chat.skill_badge_tier0";

/// Translation key for `chat.charter_empty_hint`.
pub const I18N_KEY_CHAT_CHARTER_EMPTY_HINT: &str = "chat.charter_empty_hint";

/// Translation key for `chat.charter_sec_goal`.
pub const I18N_KEY_CHAT_CHARTER_SEC_GOAL: &str = "chat.charter_sec_goal";

/// Translation key for `chat.charter_sec_focus`.
pub const I18N_KEY_CHAT_CHARTER_SEC_FOCUS: &str = "chat.charter_sec_focus";

/// Translation key for `chat.charter_sec_constraints`.
pub const I18N_KEY_CHAT_CHARTER_SEC_CONSTRAINTS: &str = "chat.charter_sec_constraints";

/// Translation key for `chat.charter_sec_decisions`.
pub const I18N_KEY_CHAT_CHARTER_SEC_DECISIONS: &str = "chat.charter_sec_decisions";

/// Translation key for `chat.charter_sec_blackboard`.
pub const I18N_KEY_CHAT_CHARTER_SEC_BLACKBOARD: &str = "chat.charter_sec_blackboard";

/// Translation key for `chat.charter_saved_pill`.
pub const I18N_KEY_CHAT_CHARTER_SAVED_PILL: &str = "chat.charter_saved_pill";

/// Translation key for `chat.charter_tool_success_pill`.
pub const I18N_KEY_CHAT_CHARTER_TOOL_SUCCESS_PILL: &str = "chat.charter_tool_success_pill";

/// Translation key for `chat.charter_cache_hit_pill`.
pub const I18N_KEY_CHAT_CHARTER_CACHE_HIT_PILL: &str = "chat.charter_cache_hit_pill";

/// Translation key for `chat.charter_cache_hit_empty`.
pub const I18N_KEY_CHAT_CHARTER_CACHE_HIT_EMPTY: &str = "chat.charter_cache_hit_empty";

/// Translation key for `chat.charter_tools_pill`.
pub const I18N_KEY_CHAT_CHARTER_TOOLS_PILL: &str = "chat.charter_tools_pill";

/// Translation key for `chat.charter_budget_pill`.
pub const I18N_KEY_CHAT_CHARTER_BUDGET_PILL: &str = "chat.charter_budget_pill";

/// Translation key for `chat.charter_milestones`.
pub const I18N_KEY_CHAT_CHARTER_MILESTONES: &str = "chat.charter_milestones";

/// Translation key for `chat.charter_lease`.
pub const I18N_KEY_CHAT_CHARTER_LEASE: &str = "chat.charter_lease";

/// Translation key for `chat.charter_fact`.
pub const I18N_KEY_CHAT_CHARTER_FACT: &str = "chat.charter_fact";

/// Translation key for `chat.reasoning_chars_suffix`.
pub const I18N_KEY_CHAT_REASONING_CHARS_SUFFIX: &str = "chat.reasoning_chars_suffix";

/// Translation key for `chat.remote_pc_prefix`.
pub const I18N_KEY_CHAT_REMOTE_PC_PREFIX: &str = "chat.remote_pc_prefix";

/// Translation key for `chat.topology_ui`.
pub const I18N_KEY_CHAT_TOPOLOGY_UI: &str = "chat.topology_ui";

/// Translation key for `chat.topology_mcp_server`.
pub const I18N_KEY_CHAT_TOPOLOGY_MCP_SERVER: &str = "chat.topology_mcp_server";

/// Translation key for `chat.topology_swarm_board`.
pub const I18N_KEY_CHAT_TOPOLOGY_SWARM_BOARD: &str = "chat.topology_swarm_board";

/// Translation key for `chat.topology_a2a_peer`.
pub const I18N_KEY_CHAT_TOPOLOGY_A2A_PEER: &str = "chat.topology_a2a_peer";

/// Translation key for `chat.log_copied_md`.
pub const I18N_KEY_CHAT_LOG_COPIED_MD: &str = "chat.log_copied_md";

/// Translation key for `chat.log_copied_call`.
pub const I18N_KEY_CHAT_LOG_COPIED_CALL: &str = "chat.log_copied_call";

/// Translation key for `chat.log_copied_reasoning`.
pub const I18N_KEY_CHAT_LOG_COPIED_REASONING: &str = "chat.log_copied_reasoning";

/// Translation key for `chat.status_compact`.
pub const I18N_KEY_CHAT_STATUS_COMPACT: &str = "chat.status_compact";

/// Translation key for `chat.status_full`.
pub const I18N_KEY_CHAT_STATUS_FULL: &str = "chat.status_full";

/// Translation key for `slash.swarm`.
pub const I18N_KEY_SLASH_SWARM: &str = "slash.swarm";

/// Translation key for `slash.goal`.
pub const I18N_KEY_SLASH_GOAL: &str = "slash.goal";

/// Translation key for `slash.loop`.
pub const I18N_KEY_SLASH_LOOP: &str = "slash.loop";

/// Translation key for `slash.plan`.
pub const I18N_KEY_SLASH_PLAN: &str = "slash.plan";

/// Translation key for `slash.yolo`.
pub const I18N_KEY_SLASH_YOLO: &str = "slash.yolo";

/// Translation key for `slash.sendmode`.
pub const I18N_KEY_SLASH_SENDMODE: &str = "slash.sendmode";

/// Translation key for `slash.mode`.
pub const I18N_KEY_SLASH_MODE: &str = "slash.mode";

/// Translation key for `slash.ask`.
pub const I18N_KEY_SLASH_ASK: &str = "slash.ask";

/// Translation key for `slash.auto`.
pub const I18N_KEY_SLASH_AUTO: &str = "slash.auto";

/// Translation key for `slash.model`.
pub const I18N_KEY_SLASH_MODEL: &str = "slash.model";

/// Translation key for `slash.models`.
pub const I18N_KEY_SLASH_MODELS: &str = "slash.models";

/// Translation key for `slash.attach`.
pub const I18N_KEY_SLASH_ATTACH: &str = "slash.attach";

/// Translation key for `slash.export`.
pub const I18N_KEY_SLASH_EXPORT: &str = "slash.export";

/// Translation key for `slash.mcp`.
pub const I18N_KEY_SLASH_MCP: &str = "slash.mcp";

/// Translation key for `slash.skills`.
pub const I18N_KEY_SLASH_SKILLS: &str = "slash.skills";

/// Translation key for `slash.clear`.
pub const I18N_KEY_SLASH_CLEAR: &str = "slash.clear";

/// Translation key for `slash.new`.
pub const I18N_KEY_SLASH_NEW: &str = "slash.new";

/// Translation key for `slash.status`.
pub const I18N_KEY_SLASH_STATUS: &str = "slash.status";

/// Translation key for `slash.diff`.
pub const I18N_KEY_SLASH_DIFF: &str = "slash.diff";

/// Translation key for `slash.run`.
pub const I18N_KEY_SLASH_RUN: &str = "slash.run";

/// Translation key for `slash.clone`.
pub const I18N_KEY_SLASH_CLONE: &str = "slash.clone";

/// Translation key for `slash.charter`.
pub const I18N_KEY_SLASH_CHARTER: &str = "slash.charter";

/// Translation key for `slash.coord`.
pub const I18N_KEY_SLASH_COORD: &str = "slash.coord";

/// Translation key for `slash.settings`.
pub const I18N_KEY_SLASH_SETTINGS: &str = "slash.settings";

/// Translation key for `slash.help`.
pub const I18N_KEY_SLASH_HELP: &str = "slash.help";

/// Translation key for `chat_modes.empty_workers`.
pub const I18N_KEY_CHAT_MODES_EMPTY_WORKERS: &str = "chat_modes.empty_workers";

/// Translation key for `chat_modes.empty_messages`.
pub const I18N_KEY_CHAT_MODES_EMPTY_MESSAGES: &str = "chat_modes.empty_messages";

/// Translation key for `models.field_name_placeholder`.
pub const I18N_KEY_MODELS_FIELD_NAME_PLACEHOLDER: &str = "models.field_name_placeholder";

/// Translation key for `models.field_key_placeholder`.
pub const I18N_KEY_MODELS_FIELD_KEY_PLACEHOLDER: &str = "models.field_key_placeholder";

/// Translation key for `models.ctx_m`.
pub const I18N_KEY_MODELS_CTX_M: &str = "models.ctx_m";

/// Translation key for `models.ctx_k`.
pub const I18N_KEY_MODELS_CTX_K: &str = "models.ctx_k";

/// Translation key for `models.ctx_n`.
pub const I18N_KEY_MODELS_CTX_N: &str = "models.ctx_n";

/// Translation key for `settings.field_token_placeholder`.
pub const I18N_KEY_SETTINGS_FIELD_TOKEN_PLACEHOLDER: &str = "settings.field_token_placeholder";

/// Translation key for `settings.field_persona_placeholder`.
pub const I18N_KEY_SETTINGS_FIELD_PERSONA_PLACEHOLDER: &str = "settings.field_persona_placeholder";

/// Translation key for `settings.a2a_bind_label`.
pub const I18N_KEY_SETTINGS_A2A_BIND_LABEL: &str = "settings.a2a_bind_label";

/// Translation key for `settings.a2a_token_label`.
pub const I18N_KEY_SETTINGS_A2A_TOKEN_LABEL: &str = "settings.a2a_token_label";

/// Translation key for `settings.a2a_token_placeholder`.
pub const I18N_KEY_SETTINGS_A2A_TOKEN_PLACEHOLDER: &str = "settings.a2a_token_placeholder";

/// Translation key for `settings.a2a_btn_start`.
pub const I18N_KEY_SETTINGS_A2A_BTN_START: &str = "settings.a2a_btn_start";

/// Translation key for `settings.a2a_btn_stop`.
pub const I18N_KEY_SETTINGS_A2A_BTN_STOP: &str = "settings.a2a_btn_stop";

/// Translation key for `settings.a2a_peer_name_label`.
pub const I18N_KEY_SETTINGS_A2A_PEER_NAME_LABEL: &str = "settings.a2a_peer_name_label";

/// Translation key for `settings.a2a_peer_url_label`.
pub const I18N_KEY_SETTINGS_A2A_PEER_URL_LABEL: &str = "settings.a2a_peer_url_label";

/// Translation key for `settings.a2a_peer_token_label`.
pub const I18N_KEY_SETTINGS_A2A_PEER_TOKEN_LABEL: &str = "settings.a2a_peer_token_label";

/// Translation key for `settings.a2a_empty_peers`.
pub const I18N_KEY_SETTINGS_A2A_EMPTY_PEERS: &str = "settings.a2a_empty_peers";

/// Translation key for `settings.a2a_msg_label`.
pub const I18N_KEY_SETTINGS_A2A_MSG_LABEL: &str = "settings.a2a_msg_label";

/// Translation key for `settings.a2a_msg_placeholder`.
pub const I18N_KEY_SETTINGS_A2A_MSG_PLACEHOLDER: &str = "settings.a2a_msg_placeholder";

/// Translation key for `settings.a2a_skills_meta`.
pub const I18N_KEY_SETTINGS_A2A_SKILLS_META: &str = "settings.a2a_skills_meta";

/// Translation key for `settings.a2a_a11y_test`.
pub const I18N_KEY_SETTINGS_A2A_A11Y_TEST: &str = "settings.a2a_a11y_test";

/// Translation key for `settings.a2a_a11y_send`.
pub const I18N_KEY_SETTINGS_A2A_A11Y_SEND: &str = "settings.a2a_a11y_send";

/// Translation key for `settings.a2a_a11y_remove`.
pub const I18N_KEY_SETTINGS_A2A_A11Y_REMOVE: &str = "settings.a2a_a11y_remove";

/// Translation key for `settings.voice_hint_native`.
pub const I18N_KEY_SETTINGS_VOICE_HINT_NATIVE: &str = "settings.voice_hint_native";

/// Translation key for `settings.voice_hint_api`.
pub const I18N_KEY_SETTINGS_VOICE_HINT_API: &str = "settings.voice_hint_api";

/// Translation key for `settings.voice_hint_local`.
pub const I18N_KEY_SETTINGS_VOICE_HINT_LOCAL: &str = "settings.voice_hint_local";

/// Translation key for `settings.voice_field_base_url`.
pub const I18N_KEY_SETTINGS_VOICE_FIELD_BASE_URL: &str = "settings.voice_field_base_url";

/// Translation key for `settings.voice_inherit_placeholder`.
pub const I18N_KEY_SETTINGS_VOICE_INHERIT_PLACEHOLDER: &str = "settings.voice_inherit_placeholder";

/// Translation key for `settings.voice_field_tts_model`.
pub const I18N_KEY_SETTINGS_VOICE_FIELD_TTS_MODEL: &str = "settings.voice_field_tts_model";

/// Translation key for `settings.voice_field_voice_name`.
pub const I18N_KEY_SETTINGS_VOICE_FIELD_VOICE_NAME: &str = "settings.voice_field_voice_name";

/// Translation key for `settings.voice_api_inherit_hint`.
pub const I18N_KEY_SETTINGS_VOICE_API_INHERIT_HINT: &str = "settings.voice_api_inherit_hint";

/// Translation key for `settings.sec_mcp_a2a_peers`.
pub const I18N_KEY_SETTINGS_SEC_MCP_A2A_PEERS: &str = "settings.sec_mcp_a2a_peers";

/// Translation key for `settings.mcp_subtitle`.
pub const I18N_KEY_SETTINGS_MCP_SUBTITLE: &str = "settings.mcp_subtitle";

/// Translation key for `settings.mcp_empty`.
pub const I18N_KEY_SETTINGS_MCP_EMPTY: &str = "settings.mcp_empty";

/// Translation key for `settings.mcp_btn_import`.
pub const I18N_KEY_SETTINGS_MCP_BTN_IMPORT: &str = "settings.mcp_btn_import";

/// Translation key for `settings.mcp_item_meta`.
pub const I18N_KEY_SETTINGS_MCP_ITEM_META: &str = "settings.mcp_item_meta";

/// Translation key for `settings.sec_storage_transfer`.
pub const I18N_KEY_SETTINGS_SEC_STORAGE_TRANSFER: &str = "settings.sec_storage_transfer";

/// Translation key for `settings.storage_transfer_label`.
pub const I18N_KEY_SETTINGS_STORAGE_TRANSFER_LABEL: &str = "settings.storage_transfer_label";

/// Translation key for `settings.storage_transfer_placeholder`.
pub const I18N_KEY_SETTINGS_STORAGE_TRANSFER_PLACEHOLDER: &str =
    "settings.storage_transfer_placeholder";

/// Translation key for `settings.new_session_ws_placeholder`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_WS_PLACEHOLDER: &str =
    "settings.new_session_ws_placeholder";

/// Translation key for `settings.new_session_model_placeholder`.
pub const I18N_KEY_SETTINGS_NEW_SESSION_MODEL_PLACEHOLDER: &str =
    "settings.new_session_model_placeholder";

/// Translation key for `settings.log_path_copied`.
pub const I18N_KEY_SETTINGS_LOG_PATH_COPIED: &str = "settings.log_path_copied";

/// Translation key for `settings.log_qr_copied`.
pub const I18N_KEY_SETTINGS_LOG_QR_COPIED: &str = "settings.log_qr_copied";

/// Translation key for `settings.msg_voice_api_saved`.
pub const I18N_KEY_SETTINGS_MSG_VOICE_API_SAVED: &str = "settings.msg_voice_api_saved";

/// Translation key for `settings.msg_storage_export_ok`.
pub const I18N_KEY_SETTINGS_MSG_STORAGE_EXPORT_OK: &str = "settings.msg_storage_export_ok";

/// Translation key for `settings.msg_storage_import_ok`.
pub const I18N_KEY_SETTINGS_MSG_STORAGE_IMPORT_OK: &str = "settings.msg_storage_import_ok";

/// Translation key for `settings.msg_storage_import_empty`.
pub const I18N_KEY_SETTINGS_MSG_STORAGE_IMPORT_EMPTY: &str = "settings.msg_storage_import_empty";

/// Translation key for `settings.err_export_failed`.
pub const I18N_KEY_SETTINGS_ERR_EXPORT_FAILED: &str = "settings.err_export_failed";

/// Translation key for `settings.err_import_failed`.
pub const I18N_KEY_SETTINGS_ERR_IMPORT_FAILED: &str = "settings.err_import_failed";

/// Translation key for `settings.err_invalid_bundle`.
pub const I18N_KEY_SETTINGS_ERR_INVALID_BUNDLE: &str = "settings.err_invalid_bundle";

/// Translation key for `shell.vcall_downloading`.
pub const I18N_KEY_SHELL_VCALL_DOWNLOADING: &str = "shell.vcall_downloading";

/// Translation key for `shell.btn_more_actions`.
pub const I18N_KEY_SHELL_BTN_MORE_ACTIONS: &str = "shell.btn_more_actions";

/// Translation key for `shell.status_zero_secrets`.
pub const I18N_KEY_SHELL_STATUS_ZERO_SECRETS: &str = "shell.status_zero_secrets";

/// Translation key for `swarm.sec_spawn_title`.
pub const I18N_KEY_SWARM_SEC_SPAWN_TITLE: &str = "swarm.sec_spawn_title";

/// Translation key for `swarm.sec_spawn_sub`.
pub const I18N_KEY_SWARM_SEC_SPAWN_SUB: &str = "swarm.sec_spawn_sub";

/// Translation key for `swarm.field_name`.
pub const I18N_KEY_SWARM_FIELD_NAME: &str = "swarm.field_name";

/// Translation key for `swarm.placeholder_name`.
pub const I18N_KEY_SWARM_PLACEHOLDER_NAME: &str = "swarm.placeholder_name";

/// Translation key for `swarm.field_brief`.
pub const I18N_KEY_SWARM_FIELD_BRIEF: &str = "swarm.field_brief";

/// Translation key for `swarm.placeholder_brief`.
pub const I18N_KEY_SWARM_PLACEHOLDER_BRIEF: &str = "swarm.placeholder_brief";

/// Translation key for `swarm.field_tasks`.
pub const I18N_KEY_SWARM_FIELD_TASKS: &str = "swarm.field_tasks";

/// Translation key for `swarm.row_ws_label`.
pub const I18N_KEY_SWARM_ROW_WS_LABEL: &str = "swarm.row_ws_label";

/// Translation key for `swarm.sec_kanban_title`.
pub const I18N_KEY_SWARM_SEC_KANBAN_TITLE: &str = "swarm.sec_kanban_title";

/// Translation key for `swarm.sec_kanban_sub`.
pub const I18N_KEY_SWARM_SEC_KANBAN_SUB: &str = "swarm.sec_kanban_sub";

/// Translation key for `swarm.sec_board_title`.
pub const I18N_KEY_SWARM_SEC_BOARD_TITLE: &str = "swarm.sec_board_title";

/// Translation key for `swarm.sec_board_sub`.
pub const I18N_KEY_SWARM_SEC_BOARD_SUB: &str = "swarm.sec_board_sub";

/// Translation key for `swarm.post_placeholder`.
pub const I18N_KEY_SWARM_POST_PLACEHOLDER: &str = "swarm.post_placeholder";

/// Translation key for `swarm.board_empty_desc`.
pub const I18N_KEY_SWARM_BOARD_EMPTY_DESC: &str = "swarm.board_empty_desc";

/// Translation key for `swarm.sec_profiles_title`.
pub const I18N_KEY_SWARM_SEC_PROFILES_TITLE: &str = "swarm.sec_profiles_title";

/// Translation key for `swarm.sec_profiles_sub`.
pub const I18N_KEY_SWARM_SEC_PROFILES_SUB: &str = "swarm.sec_profiles_sub";

/// Translation key for `swarm.sec_new_profile_title`.
pub const I18N_KEY_SWARM_SEC_NEW_PROFILE_TITLE: &str = "swarm.sec_new_profile_title";

/// Translation key for `swarm.sec_new_profile_sub`.
pub const I18N_KEY_SWARM_SEC_NEW_PROFILE_SUB: &str = "swarm.sec_new_profile_sub";

/// Translation key for `swarm.btn_tpl_researcher`.
pub const I18N_KEY_SWARM_BTN_TPL_RESEARCHER: &str = "swarm.btn_tpl_researcher";

/// Translation key for `swarm.btn_tpl_coder`.
pub const I18N_KEY_SWARM_BTN_TPL_CODER: &str = "swarm.btn_tpl_coder";

/// Translation key for `swarm.btn_tpl_reviewer`.
pub const I18N_KEY_SWARM_BTN_TPL_REVIEWER: &str = "swarm.btn_tpl_reviewer";

/// Translation key for `swarm.btn_tpl_verifier`.
pub const I18N_KEY_SWARM_BTN_TPL_VERIFIER: &str = "swarm.btn_tpl_verifier";

/// Translation key for `swarm.field_prof_name`.
pub const I18N_KEY_SWARM_FIELD_PROF_NAME: &str = "swarm.field_prof_name";

/// Translation key for `swarm.placeholder_prof_name`.
pub const I18N_KEY_SWARM_PLACEHOLDER_PROF_NAME: &str = "swarm.placeholder_prof_name";

/// Translation key for `swarm.placeholder_prof_role`.
pub const I18N_KEY_SWARM_PLACEHOLDER_PROF_ROLE: &str = "swarm.placeholder_prof_role";

/// Translation key for `swarm.field_prof_model`.
pub const I18N_KEY_SWARM_FIELD_PROF_MODEL: &str = "swarm.field_prof_model";

/// Translation key for `swarm.placeholder_prof_model`.
pub const I18N_KEY_SWARM_PLACEHOLDER_PROF_MODEL: &str = "swarm.placeholder_prof_model";

/// Translation key for `swarm.field_prof_prompt`.
pub const I18N_KEY_SWARM_FIELD_PROF_PROMPT: &str = "swarm.field_prof_prompt";

/// Translation key for `swarm.placeholder_prof_prompt`.
pub const I18N_KEY_SWARM_PLACEHOLDER_PROF_PROMPT: &str = "swarm.placeholder_prof_prompt";

/// Translation key for `swarm.row_readonly_label`.
pub const I18N_KEY_SWARM_ROW_READONLY_LABEL: &str = "swarm.row_readonly_label";

/// Translation key for `swarm.row_readonly_desc`.
pub const I18N_KEY_SWARM_ROW_READONLY_DESC: &str = "swarm.row_readonly_desc";

/// Translation key for `swarm.btn_save_profile`.
pub const I18N_KEY_SWARM_BTN_SAVE_PROFILE: &str = "swarm.btn_save_profile";

/// Translation key for `swarm.btn_spawn_short`.
pub const I18N_KEY_SWARM_BTN_SPAWN_SHORT: &str = "swarm.btn_spawn_short";

/// Translation key for `swarm.profiles_empty_title`.
pub const I18N_KEY_SWARM_PROFILES_EMPTY_TITLE: &str = "swarm.profiles_empty_title";

/// Translation key for `swarm.profiles_empty_desc`.
pub const I18N_KEY_SWARM_PROFILES_EMPTY_DESC: &str = "swarm.profiles_empty_desc";

/// Translation key for `swarm.label_inherit_model`.
pub const I18N_KEY_SWARM_LABEL_INHERIT_MODEL: &str = "swarm.label_inherit_model";

/// Translation key for `swarm.sec_collab_title`.
pub const I18N_KEY_SWARM_SEC_COLLAB_TITLE: &str = "swarm.sec_collab_title";

/// Translation key for `swarm.sec_collab_sub`.
pub const I18N_KEY_SWARM_SEC_COLLAB_SUB: &str = "swarm.sec_collab_sub";

/// Translation key for `swarm.field_collab_targets`.
pub const I18N_KEY_SWARM_FIELD_COLLAB_TARGETS: &str = "swarm.field_collab_targets";

/// Translation key for `swarm.placeholder_collab_targets`.
pub const I18N_KEY_SWARM_PLACEHOLDER_COLLAB_TARGETS: &str = "swarm.placeholder_collab_targets";

/// Translation key for `swarm.field_collab_goal`.
pub const I18N_KEY_SWARM_FIELD_COLLAB_GOAL: &str = "swarm.field_collab_goal";

/// Translation key for `swarm.placeholder_collab_goal`.
pub const I18N_KEY_SWARM_PLACEHOLDER_COLLAB_GOAL: &str = "swarm.placeholder_collab_goal";

/// Translation key for `swarm.btn_collaborate`.
pub const I18N_KEY_SWARM_BTN_COLLABORATE: &str = "swarm.btn_collaborate";

/// Translation key for `swarm.sec_tasks_title`.
pub const I18N_KEY_SWARM_SEC_TASKS_TITLE: &str = "swarm.sec_tasks_title";

/// Translation key for `swarm.sec_tasks_sub`.
pub const I18N_KEY_SWARM_SEC_TASKS_SUB: &str = "swarm.sec_tasks_sub";

/// Translation key for `swarm.tasks_empty_title`.
pub const I18N_KEY_SWARM_TASKS_EMPTY_TITLE: &str = "swarm.tasks_empty_title";

/// Translation key for `swarm.tasks_empty_desc`.
pub const I18N_KEY_SWARM_TASKS_EMPTY_DESC: &str = "swarm.tasks_empty_desc";

/// Translation key for `swarm.default_spawn_brief`.
pub const I18N_KEY_SWARM_DEFAULT_SPAWN_BRIEF: &str = "swarm.default_spawn_brief";

/// Translation key for `swarm.err_name_required`.
pub const I18N_KEY_SWARM_ERR_NAME_REQUIRED: &str = "swarm.err_name_required";

/// Translation key for `swarm.err_goal_required`.
pub const I18N_KEY_SWARM_ERR_GOAL_REQUIRED: &str = "swarm.err_goal_required";

/// Translation key for `swarm.err_no_targets`.
pub const I18N_KEY_SWARM_ERR_NO_TARGETS: &str = "swarm.err_no_targets";

/// Translation key for `swarm.msg_added_profile`.
pub const I18N_KEY_SWARM_MSG_ADDED_PROFILE: &str = "swarm.msg_added_profile";

/// Translation key for `swarm.msg_spawned`.
pub const I18N_KEY_SWARM_MSG_SPAWNED: &str = "swarm.msg_spawned";

/// Translation key for `swarm.msg_editing`.
pub const I18N_KEY_SWARM_MSG_EDITING: &str = "swarm.msg_editing";

/// Translation key for `swarm.msg_removed_profile`.
pub const I18N_KEY_SWARM_MSG_REMOVED_PROFILE: &str = "swarm.msg_removed_profile";

/// Translation key for `swarm.model_line`.
pub const I18N_KEY_SWARM_MODEL_LINE: &str = "swarm.model_line";

/// Translation key for `swarm.model_line_extra`.
pub const I18N_KEY_SWARM_MODEL_LINE_EXTRA: &str = "swarm.model_line_extra";

/// Translation key for `swarm.msg_saved_profile`.
pub const I18N_KEY_SWARM_MSG_SAVED_PROFILE: &str = "swarm.msg_saved_profile";

/// Translation key for `swarm.msg_dispatched_collab`.
pub const I18N_KEY_SWARM_MSG_DISPATCHED_COLLAB: &str = "swarm.msg_dispatched_collab";

/// Translation key for `terminal.cmd_placeholder`.
pub const I18N_KEY_TERMINAL_CMD_PLACEHOLDER: &str = "terminal.cmd_placeholder";

/// Translation key for `terminal.empty_filtered`.
pub const I18N_KEY_TERMINAL_EMPTY_FILTERED: &str = "terminal.empty_filtered";

/// Translation key for `analytics.turns_count`.
pub const I18N_KEY_ANALYTICS_TURNS_COUNT: &str = "analytics.turns_count";

/// Translation key for `analytics.threads_count`.
pub const I18N_KEY_ANALYTICS_THREADS_COUNT: &str = "analytics.threads_count";

/// Translation key for `analytics.tools_count`.
pub const I18N_KEY_ANALYTICS_TOOLS_COUNT: &str = "analytics.tools_count";

/// Translation key for `analytics.avg_value`.
pub const I18N_KEY_ANALYTICS_AVG_VALUE: &str = "analytics.avg_value";

/// Translation key for `analytics.pct_ok`.
pub const I18N_KEY_ANALYTICS_PCT_OK: &str = "analytics.pct_ok";

/// Translation key for `state.gate_title_approval`.
pub const I18N_KEY_STATE_GATE_TITLE_APPROVAL: &str = "state.gate_title_approval";

/// Translation key for `state.dyn_title_status`.
pub const I18N_KEY_STATE_DYN_TITLE_STATUS: &str = "state.dyn_title_status";

/// Translation key for `state.dyn_title_help`.
pub const I18N_KEY_STATE_DYN_TITLE_HELP: &str = "state.dyn_title_help";

/// Translation key for `state.dyn_title_progressive`.
pub const I18N_KEY_STATE_DYN_TITLE_PROGRESSIVE: &str = "state.dyn_title_progressive";

/// Translation key for `state.dyn_title_mcp`.
pub const I18N_KEY_STATE_DYN_TITLE_MCP: &str = "state.dyn_title_mcp";

/// Translation key for `state.dyn_title_code_preview`.
pub const I18N_KEY_STATE_DYN_TITLE_CODE_PREVIEW: &str = "state.dyn_title_code_preview";

/// Translation key for `state.dyn_title_file_diff`.
pub const I18N_KEY_STATE_DYN_TITLE_FILE_DIFF: &str = "state.dyn_title_file_diff";

/// Translation key for `state.dyn_title_sandbox`.
pub const I18N_KEY_STATE_DYN_TITLE_SANDBOX: &str = "state.dyn_title_sandbox";

/// Translation key for `state.dyn_title_orchestrator`.
pub const I18N_KEY_STATE_DYN_TITLE_ORCHESTRATOR: &str = "state.dyn_title_orchestrator";

/// Translation key for `state.metric_builtins`.
pub const I18N_KEY_STATE_METRIC_BUILTINS: &str = "state.metric_builtins";

/// Translation key for `state.metric_progressive_cap`.
pub const I18N_KEY_STATE_METRIC_PROGRESSIVE_CAP: &str = "state.metric_progressive_cap";

/// Translation key for `state.metric_rules`.
pub const I18N_KEY_STATE_METRIC_RULES: &str = "state.metric_rules";

/// Translation key for `state.metric_peer`.
pub const I18N_KEY_STATE_METRIC_PEER: &str = "state.metric_peer";

/// Translation key for `state.metric_prompt_epoch`.
pub const I18N_KEY_STATE_METRIC_PROMPT_EPOCH: &str = "state.metric_prompt_epoch";

/// Translation key for `state.default_thread_title`.
pub const I18N_KEY_STATE_DEFAULT_THREAD_TITLE: &str = "state.default_thread_title";

/// Translation key for `state.model_unconfigured`.
pub const I18N_KEY_STATE_MODEL_UNCONFIGURED: &str = "state.model_unconfigured";

/// Translation key for `state.sched_ran`.
pub const I18N_KEY_STATE_SCHED_RAN: &str = "state.sched_ran";

/// Translation key for `state.sched_triggered`.
pub const I18N_KEY_STATE_SCHED_TRIGGERED: &str = "state.sched_triggered";

/// Translation key for `state.btn_enable_plugin`.
pub const I18N_KEY_STATE_BTN_ENABLE_PLUGIN: &str = "state.btn_enable_plugin";

/// Translation key for `state.default_webview_title`.
pub const I18N_KEY_STATE_DEFAULT_WEBVIEW_TITLE: &str = "state.default_webview_title";

/// Translation key for `state.default_inline_swarm_title`.
pub const I18N_KEY_STATE_DEFAULT_INLINE_SWARM_TITLE: &str = "state.default_inline_swarm_title";

/// Translation key for `state.storage_note_survives`.
pub const I18N_KEY_STATE_STORAGE_NOTE_SURVIVES: &str = "state.storage_note_survives";

/// Translation key for `state.storage_note_sandbox`.
pub const I18N_KEY_STATE_STORAGE_NOTE_SANDBOX: &str = "state.storage_note_sandbox";

/// Translation key for `state.snapshot_before_rollback`.
pub const I18N_KEY_STATE_SNAPSHOT_BEFORE_ROLLBACK: &str = "state.snapshot_before_rollback";

/// Translation key for `state.btn_snapshot_save`.
pub const I18N_KEY_STATE_BTN_SNAPSHOT_SAVE: &str = "state.btn_snapshot_save";

/// Translation key for `state.orch_default_title`.
pub const I18N_KEY_STATE_ORCH_DEFAULT_TITLE: &str = "state.orch_default_title";

/// Translation key for `state.orch_step_one`.
pub const I18N_KEY_STATE_ORCH_STEP_ONE: &str = "state.orch_step_one";

/// Translation key for `state.orch_step_two`.
pub const I18N_KEY_STATE_ORCH_STEP_TWO: &str = "state.orch_step_two";

/// Translation key for `state.orch_step_three`.
pub const I18N_KEY_STATE_ORCH_STEP_THREE: &str = "state.orch_step_three";

/// Translation key for `chat.snapshot_trigger_manual`.
pub const I18N_KEY_CHAT_SNAPSHOT_TRIGGER_MANUAL: &str = "chat.snapshot_trigger_manual";

/// Translation key for `chat.snapshot_trigger_clear`.
pub const I18N_KEY_CHAT_SNAPSHOT_TRIGGER_CLEAR: &str = "chat.snapshot_trigger_clear";

/// Translation key for `chat.snapshot_trigger_compact`.
pub const I18N_KEY_CHAT_SNAPSHOT_TRIGGER_COMPACT: &str = "chat.snapshot_trigger_compact";

/// Translation key for `chat.snapshot_trigger_rollback`.
pub const I18N_KEY_CHAT_SNAPSHOT_TRIGGER_ROLLBACK: &str = "chat.snapshot_trigger_rollback";

/// Translation key for `chat.snapshot_unchanged`.
pub const I18N_KEY_CHAT_SNAPSHOT_UNCHANGED: &str = "chat.snapshot_unchanged";

/// Translation key for `skills.resolution_keep`.
pub const I18N_KEY_SKILLS_RESOLUTION_KEEP: &str = "skills.resolution_keep";

/// Translation key for `skills.resolution_overwrite`.
pub const I18N_KEY_SKILLS_RESOLUTION_OVERWRITE: &str = "skills.resolution_overwrite";

/// Translation key for `skills.resolution_rename`.
pub const I18N_KEY_SKILLS_RESOLUTION_RENAME: &str = "skills.resolution_rename";

/// Translation key for `skills.source_url`.
pub const I18N_KEY_SKILLS_SOURCE_URL: &str = "skills.source_url";

/// Translation key for `skills.scope_global`.
pub const I18N_KEY_SKILLS_SCOPE_GLOBAL: &str = "skills.scope_global";

/// Translation key for `sandbox.sec_title`.
pub const I18N_KEY_SANDBOX_SEC_TITLE: &str = "sandbox.sec_title";

/// Translation key for `sandbox.sec_subtitle`.
pub const I18N_KEY_SANDBOX_SEC_SUBTITLE: &str = "sandbox.sec_subtitle";

/// Translation key for `sandbox.mode_label`.
pub const I18N_KEY_SANDBOX_MODE_LABEL: &str = "sandbox.mode_label";

/// Translation key for `sandbox.mode_read_only`.
pub const I18N_KEY_SANDBOX_MODE_READ_ONLY: &str = "sandbox.mode_read_only";

/// Translation key for `sandbox.mode_workspace_write`.
pub const I18N_KEY_SANDBOX_MODE_WORKSPACE_WRITE: &str = "sandbox.mode_workspace_write";

/// Translation key for `sandbox.mode_restricted`.
pub const I18N_KEY_SANDBOX_MODE_RESTRICTED: &str = "sandbox.mode_restricted";

/// Translation key for `sandbox.mode_full_access`.
pub const I18N_KEY_SANDBOX_MODE_FULL_ACCESS: &str = "sandbox.mode_full_access";

/// Translation key for `sandbox.mode_disabled`.
pub const I18N_KEY_SANDBOX_MODE_DISABLED: &str = "sandbox.mode_disabled";

/// Translation key for `sandbox.allowed_roots_label`.
pub const I18N_KEY_SANDBOX_ALLOWED_ROOTS_LABEL: &str = "sandbox.allowed_roots_label";

/// Translation key for `sandbox.allowed_roots_placeholder`.
pub const I18N_KEY_SANDBOX_ALLOWED_ROOTS_PLACEHOLDER: &str = "sandbox.allowed_roots_placeholder";

/// Translation key for `sandbox.btn_add`.
pub const I18N_KEY_SANDBOX_BTN_ADD: &str = "sandbox.btn_add";

/// Translation key for `sandbox.btn_remove`.
pub const I18N_KEY_SANDBOX_BTN_REMOVE: &str = "sandbox.btn_remove";

/// Translation key for `sandbox.allowed_roots_empty`.
pub const I18N_KEY_SANDBOX_ALLOWED_ROOTS_EMPTY: &str = "sandbox.allowed_roots_empty";

/// Translation key for `sandbox.extra_ro_label`.
pub const I18N_KEY_SANDBOX_EXTRA_RO_LABEL: &str = "sandbox.extra_ro_label";

/// Translation key for `sandbox.extra_ro_placeholder`.
pub const I18N_KEY_SANDBOX_EXTRA_RO_PLACEHOLDER: &str = "sandbox.extra_ro_placeholder";

/// Translation key for `sandbox.extra_ro_empty`.
pub const I18N_KEY_SANDBOX_EXTRA_RO_EMPTY: &str = "sandbox.extra_ro_empty";

/// Translation key for `sandbox.extra_rw_label`.
pub const I18N_KEY_SANDBOX_EXTRA_RW_LABEL: &str = "sandbox.extra_rw_label";

/// Translation key for `sandbox.extra_rw_placeholder`.
pub const I18N_KEY_SANDBOX_EXTRA_RW_PLACEHOLDER: &str = "sandbox.extra_rw_placeholder";

/// Translation key for `sandbox.extra_rw_empty`.
pub const I18N_KEY_SANDBOX_EXTRA_RW_EMPTY: &str = "sandbox.extra_rw_empty";

/// Translation key for `sandbox.denied_paths_label`.
pub const I18N_KEY_SANDBOX_DENIED_PATHS_LABEL: &str = "sandbox.denied_paths_label";

/// Translation key for `sandbox.denied_paths_placeholder`.
pub const I18N_KEY_SANDBOX_DENIED_PATHS_PLACEHOLDER: &str = "sandbox.denied_paths_placeholder";

/// Translation key for `sandbox.net_label`.
pub const I18N_KEY_SANDBOX_NET_LABEL: &str = "sandbox.net_label";

/// Translation key for `sandbox.net_disabled`.
pub const I18N_KEY_SANDBOX_NET_DISABLED: &str = "sandbox.net_disabled";

/// Translation key for `sandbox.net_loopback_only`.
pub const I18N_KEY_SANDBOX_NET_LOOPBACK_ONLY: &str = "sandbox.net_loopback_only";

/// Translation key for `sandbox.net_allow_hosts`.
pub const I18N_KEY_SANDBOX_NET_ALLOW_HOSTS: &str = "sandbox.net_allow_hosts";

/// Translation key for `sandbox.net_enabled`.
pub const I18N_KEY_SANDBOX_NET_ENABLED: &str = "sandbox.net_enabled";

/// Translation key for `sandbox.net_hosts_placeholder`.
pub const I18N_KEY_SANDBOX_NET_HOSTS_PLACEHOLDER: &str = "sandbox.net_hosts_placeholder";

/// Translation key for `sandbox.require_os_label`.
pub const I18N_KEY_SANDBOX_REQUIRE_OS_LABEL: &str = "sandbox.require_os_label";

/// Translation key for `sandbox.require_os_desc`.
pub const I18N_KEY_SANDBOX_REQUIRE_OS_DESC: &str = "sandbox.require_os_desc";

/// Translation key for `sandbox.backend_label`.
pub const I18N_KEY_SANDBOX_BACKEND_LABEL: &str = "sandbox.backend_label";

/// Translation key for `sandbox.isolation_os_container`.
pub const I18N_KEY_SANDBOX_ISOLATION_OS_CONTAINER: &str = "sandbox.isolation_os_container";

/// Translation key for `sandbox.isolation_os_profile`.
pub const I18N_KEY_SANDBOX_ISOLATION_OS_PROFILE: &str = "sandbox.isolation_os_profile";

/// Translation key for `sandbox.isolation_rlimit`.
pub const I18N_KEY_SANDBOX_ISOLATION_RLIMIT: &str = "sandbox.isolation_rlimit";

/// Translation key for `sandbox.isolation_policy_only`.
pub const I18N_KEY_SANDBOX_ISOLATION_POLICY_ONLY: &str = "sandbox.isolation_policy_only";

/// Translation key for `sandbox.isolation_none`.
pub const I18N_KEY_SANDBOX_ISOLATION_NONE: &str = "sandbox.isolation_none";

/// Translation key for `sandbox.audit_title`.
pub const I18N_KEY_SANDBOX_AUDIT_TITLE: &str = "sandbox.audit_title";

/// Translation key for `sandbox.audit_empty`.
pub const I18N_KEY_SANDBOX_AUDIT_EMPTY: &str = "sandbox.audit_empty";

/// Translation key for `sandbox.audit_clear`.
pub const I18N_KEY_SANDBOX_AUDIT_CLEAR: &str = "sandbox.audit_clear";

/// Translation key for `sandbox.confirm_required_hint`.
pub const I18N_KEY_SANDBOX_CONFIRM_REQUIRED_HINT: &str = "sandbox.confirm_required_hint";

/// Translation key for `sandbox.err_workspace_outside_roots`.
pub const I18N_KEY_SANDBOX_ERR_WORKSPACE_OUTSIDE_ROOTS: &str =
    "sandbox.err_workspace_outside_roots";

/// Translation key for `slash.agent`.
pub const I18N_KEY_SLASH_AGENT: &str = "slash.agent";

/// Translation key for `slash.analytics`.
pub const I18N_KEY_SLASH_ANALYTICS: &str = "slash.analytics";

/// Translation key for `slash.compact`.
pub const I18N_KEY_SLASH_COMPACT: &str = "slash.compact";

/// Translation key for `slash.computer`.
pub const I18N_KEY_SLASH_COMPUTER: &str = "slash.computer";

/// Translation key for `slash.connect`.
pub const I18N_KEY_SLASH_CONNECT: &str = "slash.connect";

/// Translation key for `slash.deepsearch`.
pub const I18N_KEY_SLASH_DEEPSEARCH: &str = "slash.deepsearch";

/// Translation key for `slash.disconnect`.
pub const I18N_KEY_SLASH_DISCONNECT: &str = "slash.disconnect";

/// Translation key for `slash.edit`.
pub const I18N_KEY_SLASH_EDIT: &str = "slash.edit";

/// Translation key for `slash.effort`.
pub const I18N_KEY_SLASH_EFFORT: &str = "slash.effort";

/// Translation key for `slash.evals`.
pub const I18N_KEY_SLASH_EVALS: &str = "slash.evals";

/// Translation key for `slash.exec`.
pub const I18N_KEY_SLASH_EXEC: &str = "slash.exec";

/// Translation key for `slash.forget`.
pub const I18N_KEY_SLASH_FORGET: &str = "slash.forget";

/// Translation key for `slash.git`.
pub const I18N_KEY_SLASH_GIT: &str = "slash.git";

/// Translation key for `slash.harness`.
pub const I18N_KEY_SLASH_HARNESS: &str = "slash.harness";

/// Translation key for `slash.host`.
pub const I18N_KEY_SLASH_HOST: &str = "slash.host";

/// Translation key for `slash.listen`.
pub const I18N_KEY_SLASH_LISTEN: &str = "slash.listen";

/// Translation key for `slash.load`.
pub const I18N_KEY_SLASH_LOAD: &str = "slash.load";

/// Translation key for `slash.ls`.
pub const I18N_KEY_SLASH_LS: &str = "slash.ls";

/// Translation key for `slash.memory`.
pub const I18N_KEY_SLASH_MEMORY: &str = "slash.memory";

/// Translation key for `slash.palette`.
pub const I18N_KEY_SLASH_PALETTE: &str = "slash.palette";

/// Translation key for `slash.peers`.
pub const I18N_KEY_SLASH_PEERS: &str = "slash.peers";

/// Translation key for `slash.permissions`.
pub const I18N_KEY_SLASH_PERMISSIONS: &str = "slash.permissions";

/// Translation key for `slash.plugins`.
pub const I18N_KEY_SLASH_PLUGINS: &str = "slash.plugins";

/// Translation key for `slash.read`.
pub const I18N_KEY_SLASH_READ: &str = "slash.read";

/// Translation key for `slash.recall`.
pub const I18N_KEY_SLASH_RECALL: &str = "slash.recall";

/// Translation key for `slash.reload`.
pub const I18N_KEY_SLASH_RELOAD: &str = "slash.reload";

/// Translation key for `slash.remember`.
pub const I18N_KEY_SLASH_REMEMBER: &str = "slash.remember";

/// Translation key for `slash.replay`.
pub const I18N_KEY_SLASH_REPLAY: &str = "slash.replay";

/// Translation key for `slash.rules`.
pub const I18N_KEY_SLASH_RULES: &str = "slash.rules";

/// Translation key for `slash.schedule`.
pub const I18N_KEY_SLASH_SCHEDULE: &str = "slash.schedule";

/// Translation key for `slash.search`.
pub const I18N_KEY_SLASH_SEARCH: &str = "slash.search";

/// Translation key for `slash.speak`.
pub const I18N_KEY_SLASH_SPEAK: &str = "slash.speak";

/// Translation key for `slash.stats`.
pub const I18N_KEY_SLASH_STATS: &str = "slash.stats";

/// Translation key for `slash.stt`.
pub const I18N_KEY_SLASH_STT: &str = "slash.stt";

/// Translation key for `slash.theme`.
pub const I18N_KEY_SLASH_THEME: &str = "slash.theme";

/// Translation key for `slash.unload`.
pub const I18N_KEY_SLASH_UNLOAD: &str = "slash.unload";

/// Translation key for `slash.voice`.
pub const I18N_KEY_SLASH_VOICE: &str = "slash.voice";

/// Translation key for `common.auto`.
pub const I18N_KEY_COMMON_AUTO: &str = "common.auto";

/// Translation key for `settings.msg_a2a_server_stopped`.
pub const I18N_KEY_SETTINGS_MSG_A2A_SERVER_STOPPED: &str = "settings.msg_a2a_server_stopped";

/// Translation key for `swarm.row_ws_desc`.
pub const I18N_KEY_SWARM_ROW_WS_DESC: &str = "swarm.row_ws_desc";

/// Translation key for `swarm.task_state_completed`.
pub const I18N_KEY_SWARM_TASK_STATE_COMPLETED: &str = "swarm.task_state_completed";

/// Translation key for `swarm.task_state_timed_out`.
pub const I18N_KEY_SWARM_TASK_STATE_TIMED_OUT: &str = "swarm.task_state_timed_out";

/// Translation key for `swarm.task_state_cancelled`.
pub const I18N_KEY_SWARM_TASK_STATE_CANCELLED: &str = "swarm.task_state_cancelled";

/// Translation key for `explorer.empty_workspace`.
pub const I18N_KEY_EXPLORER_EMPTY_WORKSPACE: &str = "explorer.empty_workspace";

/// Translation key for `chat_modes.worker_singular`.
pub const I18N_KEY_CHAT_MODES_WORKER_SINGULAR: &str = "chat_modes.worker_singular";

/// Translation key for `chat_modes.worker_plural`.
pub const I18N_KEY_CHAT_MODES_WORKER_PLURAL: &str = "chat_modes.worker_plural";

/// Translation key for `chat_modes.worker_killed`.
pub const I18N_KEY_CHAT_MODES_WORKER_KILLED: &str = "chat_modes.worker_killed";

/// Translation key for `call.cat_badge_skill`.
pub const I18N_KEY_CALL_CAT_BADGE_SKILL: &str = "call.cat_badge_skill";

/// Translation key for `call.cat_badge_tool`.
pub const I18N_KEY_CALL_CAT_BADGE_TOOL: &str = "call.cat_badge_tool";

/// Translation key for `call.cat_badge_client`.
pub const I18N_KEY_CALL_CAT_BADGE_CLIENT: &str = "call.cat_badge_client";

/// Translation key for `call.cat_display_skill`.
pub const I18N_KEY_CALL_CAT_DISPLAY_SKILL: &str = "call.cat_display_skill";

/// Translation key for `call.cat_display_mcp`.
pub const I18N_KEY_CALL_CAT_DISPLAY_MCP: &str = "call.cat_display_mcp";

/// Translation key for `call.cat_display_tool`.
pub const I18N_KEY_CALL_CAT_DISPLAY_TOOL: &str = "call.cat_display_tool";

/// Translation key for `call.cat_display_client`.
pub const I18N_KEY_CALL_CAT_DISPLAY_CLIENT: &str = "call.cat_display_client";

/// Translation key for `call.status_ok`.
pub const I18N_KEY_CALL_STATUS_OK: &str = "call.status_ok";

/// Translation key for `call.status_err`.
pub const I18N_KEY_CALL_STATUS_ERR: &str = "call.status_err";

/// Translation key for `common.target`.
pub const I18N_KEY_COMMON_TARGET: &str = "common.target";

/// Translation key for `state.err_workspace_empty_path`.
pub const I18N_KEY_STATE_ERR_WORKSPACE_EMPTY_PATH: &str = "state.err_workspace_empty_path";

/// Translation key for `state.err_workspace_wasm_unsupported`.
pub const I18N_KEY_STATE_ERR_WORKSPACE_WASM_UNSUPPORTED: &str =
    "state.err_workspace_wasm_unsupported";

/// Translation key for `state.err_workspace_invalid_path`.
pub const I18N_KEY_STATE_ERR_WORKSPACE_INVALID_PATH: &str = "state.err_workspace_invalid_path";

/// Translation key for `state.err_workspace_root_forbidden`.
pub const I18N_KEY_STATE_ERR_WORKSPACE_ROOT_FORBIDDEN: &str = "state.err_workspace_root_forbidden";

/// Translation key for `state.err_workspace_home_forbidden`.
pub const I18N_KEY_STATE_ERR_WORKSPACE_HOME_FORBIDDEN: &str = "state.err_workspace_home_forbidden";

/// Translation key for `state.err_workspace_llm_escape`.
pub const I18N_KEY_STATE_ERR_WORKSPACE_LLM_ESCAPE: &str = "state.err_workspace_llm_escape";

/// Translation key for `state.msg_no_model_title`.
pub const I18N_KEY_STATE_MSG_NO_MODEL_TITLE: &str = "state.msg_no_model_title";

/// Translation key for `state.msg_no_model_desc`.
pub const I18N_KEY_STATE_MSG_NO_MODEL_DESC: &str = "state.msg_no_model_desc";

/// Translation key for `state.msg_llm_error_title`.
pub const I18N_KEY_STATE_MSG_LLM_ERROR_TITLE: &str = "state.msg_llm_error_title";

/// Translation key for `state.msg_plugin_disabled_title`.
pub const I18N_KEY_STATE_MSG_PLUGIN_DISABLED_TITLE: &str = "state.msg_plugin_disabled_title";

/// Template placeholder token for `active`.
pub const I18N_PH_ACTIVE: &str = "{active}";

/// Template placeholder token for `backoff`.
pub const I18N_PH_BACKOFF: &str = "{backoff}";

/// Template placeholder token for `bytes`.
pub const I18N_PH_BYTES: &str = "{bytes}";

/// Template placeholder token for `choice`.
pub const I18N_PH_CHOICE: &str = "{choice}";

/// Template placeholder token for `cmd`.
pub const I18N_PH_CMD: &str = "{cmd}";

/// Template placeholder token for `code`.
pub const I18N_PH_CODE: &str = "{code}";

/// Template placeholder token for `compact`.
pub const I18N_PH_COMPACT: &str = "{compact}";

/// Template placeholder token for `count`.
pub const I18N_PH_COUNT: &str = "{count}";

/// Template placeholder token for `cwd`.
pub const I18N_PH_CWD: &str = "{cwd}";

/// Template placeholder token for `detail`.
pub const I18N_PH_DETAIL: &str = "{detail}";

/// Template placeholder token for `done`.
pub const I18N_PH_DONE: &str = "{done}";

/// Template placeholder token for `duration`.
pub const I18N_PH_DURATION: &str = "{duration}";

/// Template placeholder token for `edges`.
pub const I18N_PH_EDGES: &str = "{edges}";

/// Template placeholder token for `end`.
pub const I18N_PH_END: &str = "{end}";

/// Template placeholder token for `err`.
pub const I18N_PH_ERR: &str = "{err}";

/// Template placeholder token for `extra`.
pub const I18N_PH_EXTRA: &str = "{extra}";

/// Template placeholder token for `failed`.
pub const I18N_PH_FAILED: &str = "{failed}";

/// Template placeholder token for `fails`.
pub const I18N_PH_FAILS: &str = "{fails}";

/// Template placeholder token for `failures`.
pub const I18N_PH_FAILURES: &str = "{failures}";

/// Template placeholder token for `flags`.
pub const I18N_PH_FLAGS: &str = "{flags}";

/// Template placeholder token for `folded`.
pub const I18N_PH_FOLDED: &str = "{folded}";

/// Template placeholder token for `harness`.
pub const I18N_PH_HARNESS: &str = "{harness}";

/// Template placeholder token for `id`.
pub const I18N_PH_ID: &str = "{id}";

/// Template placeholder token for `interval`.
pub const I18N_PH_INTERVAL: &str = "{interval}";

/// Template placeholder token for `key`.
pub const I18N_PH_KEY: &str = "{key}";

/// Template placeholder token for `label`.
pub const I18N_PH_LABEL: &str = "{label}";

/// Template placeholder token for `last`.
pub const I18N_PH_LAST: &str = "{last}";

/// Template placeholder token for `loops`.
pub const I18N_PH_LOOPS: &str = "{loops}";

/// Template placeholder token for `mentions`.
pub const I18N_PH_MENTIONS: &str = "{mentions}";

/// Template placeholder token for `mins`.
pub const I18N_PH_MINS: &str = "{mins}";

/// Template placeholder token for `mode`.
pub const I18N_PH_MODE: &str = "{mode}";

/// Template placeholder token for `model`.
pub const I18N_PH_MODEL: &str = "{model}";

/// Template placeholder token for `ms`.
pub const I18N_PH_MS: &str = "{ms}";

/// Template placeholder token for `name`.
pub const I18N_PH_NAME: &str = "{name}";

/// Template placeholder token for `next`.
pub const I18N_PH_NEXT: &str = "{next}";

/// Template placeholder token for `nodes`.
pub const I18N_PH_NODES: &str = "{nodes}";

/// Template placeholder token for `ok`.
pub const I18N_PH_OK: &str = "{ok}";

/// Template placeholder token for `overlap`.
pub const I18N_PH_OVERLAP: &str = "{overlap}";

/// Template placeholder token for `owner`.
pub const I18N_PH_OWNER: &str = "{owner}";

/// Template placeholder token for `path`.
pub const I18N_PH_PATH: &str = "{path}";

/// Template placeholder token for `pct`.
pub const I18N_PH_PCT: &str = "{pct}";

/// Template placeholder token for `read`.
pub const I18N_PH_READ: &str = "{read}";

/// Template placeholder token for `repaired`.
pub const I18N_PH_REPAIRED: &str = "{repaired}";

/// Template placeholder token for `retries`.
pub const I18N_PH_RETRIES: &str = "{retries}";

/// Template placeholder token for `retry`.
pub const I18N_PH_RETRY: &str = "{retry}";

/// Template placeholder token for `role`.
pub const I18N_PH_ROLE: &str = "{role}";

/// Template placeholder token for `runs`.
pub const I18N_PH_RUNS: &str = "{runs}";

/// Template placeholder token for `schema`.
pub const I18N_PH_SCHEMA: &str = "{schema}";

/// Template placeholder token for `scope`.
pub const I18N_PH_SCOPE: &str = "{scope}";

/// Template placeholder token for `secs`.
pub const I18N_PH_SECS: &str = "{secs}";

/// Template placeholder token for `source`.
pub const I18N_PH_SOURCE: &str = "{source}";

/// Template placeholder token for `start`.
pub const I18N_PH_START: &str = "{start}";

/// Template placeholder token for `state`.
pub const I18N_PH_STATE: &str = "{state}";

/// Template placeholder token for `steps`.
pub const I18N_PH_STEPS: &str = "{steps}";

/// Template placeholder token for `tag`.
pub const I18N_PH_TAG: &str = "{tag}";

/// Template placeholder token for `text`.
pub const I18N_PH_TEXT: &str = "{text}";

/// Template placeholder token for `thread`.
pub const I18N_PH_THREAD: &str = "{thread}";

/// Template placeholder token for `thresh`.
pub const I18N_PH_THRESH: &str = "{thresh}";

/// Template placeholder token for `tier`.
pub const I18N_PH_TIER: &str = "{tier}";

/// Template placeholder token for `timeout`.
pub const I18N_PH_TIMEOUT: &str = "{timeout}";

/// Template placeholder token for `tool`.
pub const I18N_PH_TOOL: &str = "{tool}";

/// Template placeholder token for `total`.
pub const I18N_PH_TOTAL: &str = "{total}";

/// Template placeholder token for `transport`.
pub const I18N_PH_TRANSPORT: &str = "{transport}";

/// Template placeholder token for `val`.
pub const I18N_PH_VAL: &str = "{val}";

/// Template placeholder token for `value`.
pub const I18N_PH_VALUE: &str = "{value}";

/// Template placeholder token for `version`.
pub const I18N_PH_VERSION: &str = "{version}";

/// Template placeholder token for `window`.
pub const I18N_PH_WINDOW: &str = "{window}";

/// Template placeholder token for `ws`.
pub const I18N_PH_WS: &str = "{ws}";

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
pub(crate) const I18N_SLASH_SWARM: &str = "/swarm";
pub(crate) const I18N_SLASH_GOAL: &str = "/goal";
pub(crate) const I18N_SLASH_LOOP: &str = "/loop";
pub(crate) const I18N_SLASH_PLAN: &str = "/plan";
pub(crate) const I18N_SLASH_YOLO: &str = "/yolo";
pub(crate) const I18N_SLASH_SENDMODE: &str = "/sendmode";
pub(crate) const I18N_SLASH_MODE: &str = "/mode";
pub(crate) const I18N_SLASH_ASK: &str = "/ask";
pub(crate) const I18N_SLASH_AUTO: &str = "/auto";
pub(crate) const I18N_SLASH_MODEL: &str = "/model";
pub(crate) const I18N_SLASH_MODELS: &str = "/models";
pub(crate) const I18N_SLASH_ATTACH: &str = "/attach";
pub(crate) const I18N_SLASH_EXPORT: &str = "/export";
pub(crate) const I18N_SLASH_MCP: &str = "/mcp";
pub(crate) const I18N_SLASH_SKILLS: &str = "/skills";
pub(crate) const I18N_SLASH_CLEAR: &str = "/clear";
pub(crate) const I18N_SLASH_NEW: &str = "/new";
pub(crate) const I18N_SLASH_STATUS: &str = "/status";
pub(crate) const I18N_SLASH_DIFF: &str = "/diff";
pub(crate) const I18N_SLASH_RUN: &str = "/run";
pub(crate) const I18N_SLASH_CLONE: &str = "/clone";
pub(crate) const I18N_SLASH_CHARTER: &str = "/charter";
pub(crate) const I18N_SLASH_COORD: &str = "/coord";
pub(crate) const I18N_SLASH_SETTINGS: &str = "/settings";
pub(crate) const I18N_SLASH_HELP: &str = "/help";
pub(crate) const I18N_SLASH_DESC_SEP: &str = " — ";
pub(crate) const I18N_SLASH_AGENT: &str = "/agent";
pub(crate) const I18N_SLASH_ANALYTICS: &str = "/analytics";
pub(crate) const I18N_SLASH_COMPACT: &str = "/compact";
pub(crate) const I18N_SLASH_COMPUTER: &str = "/computer";
pub(crate) const I18N_SLASH_CONNECT: &str = "/connect";
pub(crate) const I18N_SLASH_DEEPSEARCH: &str = "/deepsearch";
pub(crate) const I18N_SLASH_DISCONNECT: &str = "/disconnect";
pub(crate) const I18N_SLASH_EDIT: &str = "/edit";
pub(crate) const I18N_SLASH_EFFORT: &str = "/effort";
pub(crate) const I18N_SLASH_EVALS: &str = "/evals";
pub(crate) const I18N_SLASH_EXEC: &str = "/exec";
pub(crate) const I18N_SLASH_FORGET: &str = "/forget";
pub(crate) const I18N_SLASH_GIT: &str = "/git";
pub(crate) const I18N_SLASH_HARNESS: &str = "/harness";
pub(crate) const I18N_SLASH_HOST: &str = "/host";
pub(crate) const I18N_SLASH_LISTEN: &str = "/listen";
pub(crate) const I18N_SLASH_LOAD: &str = "/load";
pub(crate) const I18N_SLASH_LS: &str = "/ls";
pub(crate) const I18N_SLASH_MEMORY: &str = "/memory";
pub(crate) const I18N_SLASH_PALETTE: &str = "/palette";
pub(crate) const I18N_SLASH_PEERS: &str = "/peers";
pub(crate) const I18N_SLASH_PERMISSIONS: &str = "/permissions";
pub(crate) const I18N_SLASH_PLUGINS: &str = "/plugins";
pub(crate) const I18N_SLASH_READ: &str = "/read";
pub(crate) const I18N_SLASH_RECALL: &str = "/recall";
pub(crate) const I18N_SLASH_RELOAD: &str = "/reload";
pub(crate) const I18N_SLASH_REMEMBER: &str = "/remember";
pub(crate) const I18N_SLASH_REPLAY: &str = "/replay";
pub(crate) const I18N_SLASH_RULES: &str = "/rules";
pub(crate) const I18N_SLASH_SCHEDULE: &str = "/schedule";
pub(crate) const I18N_SLASH_SEARCH: &str = "/search";
pub(crate) const I18N_SLASH_SPEAK: &str = "/speak";
pub(crate) const I18N_SLASH_STATS: &str = "/stats";
pub(crate) const I18N_SLASH_STT: &str = "/stt";
pub(crate) const I18N_SLASH_THEME: &str = "/theme";
pub(crate) const I18N_SLASH_UNLOAD: &str = "/unload";
pub(crate) const I18N_SLASH_VOICE: &str = "/voice";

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
