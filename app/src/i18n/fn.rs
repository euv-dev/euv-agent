use super::*;

/// Parses a BCP-47 or POSIX locale tag string into a supported concrete [`AppLocale`].
///
/// # Arguments
///
/// - `&str` - Raw locale tag such as `"zh-Hans-CN"`, `"zh_TW.UTF-8"`, `"ja-JP"`, or `"en-US"`.
///
/// # Returns
///
/// - `Option<AppLocale>` - Matched concrete [`AppLocale`], or `None` when unrecognized or POSIX `"C"`.
#[must_use]
pub(crate) fn parse_locale_tag(raw: &str) -> Option<AppLocale> {
    let trimmed: &str = raw.trim().trim_matches(['"', '\'', ',', '(', ')']);
    if trimmed.is_empty() {
        return None;
    }
    let without_encoding: &str = trimmed.split('.').next().unwrap_or(trimmed);
    let without_modifier: &str = without_encoding
        .split('@')
        .next()
        .unwrap_or(without_encoding);
    let normalized: String = without_modifier.trim().to_ascii_lowercase();
    if normalized.is_empty() || normalized == I18N_LOCALE_C || normalized == I18N_LOCALE_POSIX {
        return None;
    }
    let parts: Vec<&str> = normalized
        .split(['-', '_'])
        .filter(|part: &&str| !part.is_empty())
        .collect();
    let primary: &str = parts.first()?;
    if primary == I18N_LANG_ZH {
        let is_traditional: bool = parts.iter().skip(1).any(|sub: &&str| {
            *sub == I18N_SCRIPT_HANT
                || *sub == I18N_REGION_TW
                || *sub == I18N_REGION_HK
                || *sub == I18N_REGION_MO
                || *sub == I18N_TAG_CHT
        });
        return if is_traditional {
            Some(AppLocale::ZhTw)
        } else {
            Some(AppLocale::ZhCn)
        };
    }
    if primary == I18N_LANG_EN {
        Some(AppLocale::En)
    } else if primary == I18N_LANG_JA {
        Some(AppLocale::Ja)
    } else if primary == I18N_LANG_KO {
        Some(AppLocale::Ko)
    } else if primary == I18N_LANG_ES {
        Some(AppLocale::Es)
    } else if primary == I18N_LANG_FR {
        Some(AppLocale::Fr)
    } else if primary == I18N_LANG_DE {
        Some(AppLocale::De)
    } else if primary == I18N_LANG_PT {
        Some(AppLocale::Pt)
    } else if primary == I18N_LANG_RU {
        Some(AppLocale::Ru)
    } else if primary == I18N_LANG_AR {
        Some(AppLocale::Ar)
    } else {
        None
    }
}

/// Parses a colon-separated GNU `LANGUAGE` preference list into the first supported [`AppLocale`].
///
/// # Arguments
///
/// - `&str` - Colon-separated locale preference list such as `"zh_TW:zh_CN:en"`.
///
/// # Returns
///
/// - `Option<AppLocale>` - First recognized concrete locale in preference order.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_posix_language_list(raw: &str) -> Option<AppLocale> {
    for entry in raw.split(':') {
        if let Some(locale) = parse_locale_tag(entry) {
            return Some(locale);
        }
    }
    None
}

/// Parses macOS `defaults read -g AppleLanguages` output into the highest-priority supported [`AppLocale`].
///
/// # Arguments
///
/// - `&str` - Standard output captured from `defaults read -g AppleLanguages`.
///
/// # Returns
///
/// - `Option<AppLocale>` - Highest-priority recognized concrete locale.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn parse_macos_apple_languages(raw_output: &str) -> Option<AppLocale> {
    for line in raw_output.lines() {
        if let Some(locale) = parse_locale_tag(line) {
            return Some(locale);
        }
    }
    None
}

/// Queries macOS global `AppleLanguages` defaults once and caches the parsed locale.
///
/// # Returns
///
/// - `Option<AppLocale>` - Preferred macOS UI locale when detected cleanly.
#[cfg(target_os = "macos")]
fn detect_macos_apple_languages() -> Option<AppLocale> {
    *MACOS_APPLE_LANG_CACHE.get_or_init(|| {
        let output: Output = Command::new(I18N_MACOS_DEFAULTS_BIN)
            .arg(I18N_MACOS_DEFAULTS_READ)
            .arg(I18N_MACOS_DEFAULTS_GLOBAL)
            .arg(I18N_MACOS_APPLE_LANGUAGES)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
        parse_macos_apple_languages(&stdout)
    })
}

/// Queries the active Windows user default BCP-47 locale via `kernel32.dll` FFI.
///
/// # Returns
///
/// - `Option<AppLocale>` - Matched Windows user locale when available.
#[cfg(target_os = "windows")]
fn detect_windows_user_locale() -> Option<AppLocale> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }
    let mut buf: [u16; I18N_WIN_LOCALE_NAME_MAX_LEN] = [0u16; I18N_WIN_LOCALE_NAME_MAX_LEN];
    let written: i32 =
        unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), I18N_WIN_LOCALE_NAME_MAX_LEN as i32) };
    if written <= 1 {
        return None;
    }
    let len: usize = ((written - 1) as usize).min(buf.len());
    let tag: String = String::from_utf16_lossy(&buf[..len]);
    parse_locale_tag(&tag)
}

/// Queries the Web browser's `window.navigator.language` on WebAssembly targets.
///
/// # Returns
///
/// - `Option<AppLocale>` - Matched browser locale when available.
#[cfg(target_arch = "wasm32")]
fn detect_wasm_browser_locale() -> Option<AppLocale> {
    let win: Window = window()?;
    let nav_key: JsValue = JsValue::from_str(I18N_WASM_PROP_NAVIGATOR);
    let nav: JsValue = Reflect::get(&win, &nav_key).ok()?;
    let lang_key: JsValue = JsValue::from_str(I18N_WASM_PROP_LANGUAGE);
    let lang_val: JsValue = Reflect::get(&nav, &lang_key).ok()?;
    let lang: String = lang_val.as_string()?;
    parse_locale_tag(&lang)
}

/// Detects the current host operating system language across macOS, Linux, Windows, Android, and Web.
///
/// # Returns
///
/// - `AppLocale` - Concrete supported [`AppLocale`], defaulting to [`AppLocale::En`] when unknown.
#[must_use]
pub(crate) fn detect_system_locale() -> AppLocale {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let single_vars: [&str; 4] = [
            I18N_ENV_APP_LOCALE,
            I18N_ENV_LC_ALL,
            I18N_ENV_LC_MESSAGES,
            I18N_ENV_LANG,
        ];
        for key in single_vars {
            if let Ok(value) = env::var(key)
                && let Some(locale) = parse_locale_tag(&value)
            {
                return locale;
            }
        }
        if let Ok(list) = env::var(I18N_ENV_LANGUAGE)
            && let Some(locale) = parse_posix_language_list(&list)
        {
            return locale;
        }
        #[cfg(target_os = "macos")]
        if let Some(locale) = detect_macos_apple_languages() {
            return locale;
        }
        #[cfg(target_os = "windows")]
        if let Some(locale) = detect_windows_user_locale() {
            return locale;
        }
        AppLocale::En
    }
    #[cfg(target_arch = "wasm32")]
    {
        detect_wasm_browser_locale().unwrap_or(AppLocale::En)
    }
}

/// Resolves a user locale preference into a concrete [`AppLocale`] backed by a translation catalog.
///
/// # Arguments
///
/// - `AppLocale` - Stored locale preference (`AppLocale::Auto` or a concrete language).
///
/// # Returns
///
/// - `AppLocale` - Concrete non-`Auto` [`AppLocale`] active for rendering.
#[must_use]
pub(crate) fn resolve_effective_locale(pref: AppLocale) -> AppLocale {
    match pref {
        AppLocale::Auto => detect_system_locale(),
        concrete => concrete,
    }
}

/// Encodes a concrete [`AppLocale`] into a compact atomic byte tag (`1..=11`).
///
/// # Arguments
///
/// - `AppLocale` - Concrete locale to encode.
///
/// # Returns
///
/// - `u8` - Non-zero discriminant stored in [`CURRENT_UI_LOCALE_CODE`].
fn locale_to_atomic_code(locale: AppLocale) -> u8 {
    match resolve_effective_locale(locale) {
        AppLocale::Auto | AppLocale::En => 1,
        AppLocale::ZhCn => 2,
        AppLocale::ZhTw => 3,
        AppLocale::Ja => 4,
        AppLocale::Ko => 5,
        AppLocale::Es => 6,
        AppLocale::Fr => 7,
        AppLocale::De => 8,
        AppLocale::Pt => 9,
        AppLocale::Ru => 10,
        AppLocale::Ar => 11,
    }
}

/// Updates the lock-free process-wide active UI locale used by stateless sub-components.
///
/// # Arguments
///
/// - `AppLocale` - Newly active locale (`Auto` resolves to host OS language).
pub(crate) fn set_current_ui_locale(locale: AppLocale) {
    CURRENT_UI_LOCALE_CODE.store(locale_to_atomic_code(locale), Ordering::Release);
}

/// Reads the lock-free process-wide active UI locale, falling back to host OS detection if unset.
///
/// # Returns
///
/// - `AppLocale` - Currently active concrete [`AppLocale`].
#[must_use]
pub(crate) fn current_ui_locale() -> AppLocale {
    match CURRENT_UI_LOCALE_CODE.load(Ordering::Acquire) {
        1 => AppLocale::En,
        2 => AppLocale::ZhCn,
        3 => AppLocale::ZhTw,
        4 => AppLocale::Ja,
        5 => AppLocale::Ko,
        6 => AppLocale::Es,
        7 => AppLocale::Fr,
        8 => AppLocale::De,
        9 => AppLocale::Pt,
        10 => AppLocale::Ru,
        11 => AppLocale::Ar,
        _ => detect_system_locale(),
    }
}

/// Returns the embedded raw JSON catalog text for a concrete [`AppLocale`].
///
/// # Arguments
///
/// - `AppLocale` - Target locale (`Auto` resolves to the detected system locale).
///
/// # Returns
///
/// - `&'static str` - Embedded UTF-8 JSON translation catalog text.
#[must_use]
pub(crate) fn locale_raw_json(locale: AppLocale) -> &'static str {
    match resolve_effective_locale(locale) {
        AppLocale::Auto | AppLocale::En => LOCALE_JSON_EN,
        AppLocale::ZhCn => LOCALE_JSON_ZH_CN,
        AppLocale::ZhTw => LOCALE_JSON_ZH_TW,
        AppLocale::Ja => LOCALE_JSON_JA,
        AppLocale::Ko => LOCALE_JSON_KO,
        AppLocale::Es => LOCALE_JSON_ES,
        AppLocale::Fr => LOCALE_JSON_FR,
        AppLocale::De => LOCALE_JSON_DE,
        AppLocale::Pt => LOCALE_JSON_PT,
        AppLocale::Ru => LOCALE_JSON_RU,
        AppLocale::Ar => LOCALE_JSON_AR,
    }
}

/// Parses an embedded JSON locale catalog string into a sorted key-value lookup map.
///
/// # Arguments
///
/// - `&str` - Embedded JSON catalog string.
///
/// # Returns
///
/// - `BTreeMap<String, String>` - Parsed translation entries, or empty map on malformed input.
fn parse_catalog_json(raw: &str) -> BTreeMap<String, String> {
    from_str::<BTreeMap<String, String>>(raw).unwrap_or_default()
}

/// Returns the lock-free `OnceLock`-cached translation map for the requested [`AppLocale`].
///
/// # Arguments
///
/// - `AppLocale` - Target locale (`Auto` resolves to the detected system locale).
///
/// # Returns
///
/// - `&'static BTreeMap<String, String>` - Immutable cached translation dictionary.
#[must_use]
pub(crate) fn locale_catalog(locale: AppLocale) -> &'static BTreeMap<String, String> {
    let effective: AppLocale = resolve_effective_locale(locale);
    let cell: &'static OnceLock<BTreeMap<String, String>> = match effective {
        AppLocale::Auto | AppLocale::En => &CATALOG_EN,
        AppLocale::ZhCn => &CATALOG_ZH_CN,
        AppLocale::ZhTw => &CATALOG_ZH_TW,
        AppLocale::Ja => &CATALOG_JA,
        AppLocale::Ko => &CATALOG_KO,
        AppLocale::Es => &CATALOG_ES,
        AppLocale::Fr => &CATALOG_FR,
        AppLocale::De => &CATALOG_DE,
        AppLocale::Pt => &CATALOG_PT,
        AppLocale::Ru => &CATALOG_RU,
        AppLocale::Ar => &CATALOG_AR,
    };
    cell.get_or_init(|| parse_catalog_json(locale_raw_json(effective)))
}

/// Translates `key` in `locale` with automatic fallback to English so UI strings never break.
///
/// # Arguments
///
/// - `AppLocale` - Active or preferred UI locale.
/// - `&str` - Dotted translation key present in `app/assets/locales/*.json`.
///
/// # Returns
///
/// - `&'static str` - Localized UTF-8 string slice, English fallback, or empty string if unknown.
#[must_use]
pub(crate) fn t(locale: AppLocale, key: &str) -> &'static str {
    let effective: AppLocale = resolve_effective_locale(locale);
    if let Some(value) = locale_catalog(effective).get(key)
        && !value.is_empty()
    {
        return value.as_str();
    }
    if effective != AppLocale::En
        && let Some(fallback) = locale_catalog(AppLocale::En).get(key)
        && !fallback.is_empty()
    {
        return fallback.as_str();
    }
    I18N_FALLBACK_EMPTY
}

/// Translates `key` in `locale`, falling back to English and then `default_text` if absent.
///
/// # Arguments
///
/// - `AppLocale` - Active or preferred UI locale.
/// - `&str` - Dotted translation key.
/// - `&'static str` - Static fallback string used only when key is missing from all catalogs.
///
/// # Returns
///
/// - `&'static str` - Localized string slice or `default_text`.
#[must_use]
pub(crate) fn t_or(locale: AppLocale, key: &str, default_text: &'static str) -> &'static str {
    let resolved: &'static str = t(locale, key);
    if resolved.is_empty() {
        default_text
    } else {
        resolved
    }
}

/// Translates `key` in `locale` and substitutes ordered `(placeholder, value)` pairs.
///
/// # Arguments
///
/// - `AppLocale` - Active or preferred UI locale.
/// - `&str` - Dotted translation key present in `app/assets/locales/*.json`.
/// - `&[(&str, &str)]` - Placeholder tokens (such as `I18N_PH_COUNT`) and replacement slices.
///
/// # Returns
///
/// - `String` - Localized template string with all provided placeholder tokens replaced.
#[must_use]
pub(crate) fn t_replace(locale: AppLocale, key: &str, pairs: &[(&str, &str)]) -> String {
    let mut rendered: String = t(locale, key).to_string();
    for (token, value) in pairs {
        rendered = rendered.replace(token, value);
    }
    rendered
}

/// Returns the native-script display name of a concrete [`AppLocale`] loaded from embedded JSON.
///
/// # Arguments
///
/// - `AppLocale` - Locale whose native display label is requested.
///
/// # Returns
///
/// - `&'static str` - Native display name (e.g. English, Simplified Chinese, Japanese, Arabic).
#[must_use]
pub(crate) fn locale_native_label(locale: AppLocale) -> &'static str {
    let key: &str = match locale {
        AppLocale::Auto => return t(detect_system_locale(), I18N_KEY_LOCALE_AUTO),
        AppLocale::En => I18N_KEY_NATIVE_EN,
        AppLocale::ZhCn => I18N_KEY_NATIVE_ZH_CN,
        AppLocale::ZhTw => I18N_KEY_NATIVE_ZH_TW,
        AppLocale::Ja => I18N_KEY_NATIVE_JA,
        AppLocale::Ko => I18N_KEY_NATIVE_KO,
        AppLocale::Es => I18N_KEY_NATIVE_ES,
        AppLocale::Fr => I18N_KEY_NATIVE_FR,
        AppLocale::De => I18N_KEY_NATIVE_DE,
        AppLocale::Pt => I18N_KEY_NATIVE_PT,
        AppLocale::Ru => I18N_KEY_NATIVE_RU,
        AppLocale::Ar => I18N_KEY_NATIVE_AR,
    };
    t(AppLocale::En, key)
}

/// Formats a user-facing language picker chip label for `option` in the active UI locale.
///
/// # Arguments
///
/// - `AppLocale` - Picker option (`Auto` or any concrete locale).
/// - `AppLocale` - Currently active resolved UI locale.
///
/// # Returns
///
/// - `String` - Concise label (for `Auto`, includes the auto-detected native language name).
#[must_use]
pub(crate) fn locale_picker_option_label(option: AppLocale, active_locale: AppLocale) -> String {
    match option {
        AppLocale::Auto => {
            let detected: AppLocale = detect_system_locale();
            let auto_lbl: &str = t(active_locale, I18N_KEY_LOCALE_AUTO);
            let detected_native: &str = locale_native_label(detected);
            format!("{auto_lbl} ({detected_native})")
        }
        concrete => locale_native_label(concrete).to_string(),
    }
}

/// Resolves the localized sidebar or palette title for a built-in plugin view identifier.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `&str` - Registered plugin view identifier.
/// - `&str` - Fallback manifest title preserved for custom or external plugins.
///
/// # Returns
///
/// - `String` - Localized view title for built-in views, or `fallback_title` otherwise.
#[must_use]
pub(crate) fn localized_plugin_view_title(
    locale: AppLocale,
    view_id: &str,
    fallback_title: &str,
) -> String {
    let key: Option<&str> = match view_id {
        VIEW_ID_CORE_CHAT => Some(I18N_KEY_NAV_CHAT),
        VIEW_ID_BUILTIN_SCHEDULES => Some(I18N_KEY_NAV_SCHEDULES),
        VIEW_ID_BUILTIN_TERMINAL => Some(I18N_KEY_NAV_TERMINAL),
        VIEW_ID_BUILTIN_SWARM => Some(I18N_KEY_NAV_SWARM),
        VIEW_ID_BUILTIN_SKILLS => Some(I18N_KEY_NAV_SKILLS),
        VIEW_ID_CORE_PLUGINS => Some(I18N_KEY_NAV_PLUGINS),
        VIEW_ID_ANALYTICS => Some(I18N_KEY_NAV_ANALYTICS),
        VIEW_ID_VOICE => Some(I18N_KEY_NAV_VOICE),
        VIEW_ID_MEMORY => Some(I18N_KEY_CHAT_STARTER_MEMORY_TITLE),
        VIEW_ID_DEEPSEARCH => Some(I18N_KEY_CHAT_STARTER_SEARCH_TITLE),
        VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS => Some(I18N_KEY_NAV_PEER_BRIDGE),
        VIEW_ID_REPLAY => Some(I18N_KEY_NAV_REPLAY),
        VIEW_ID_COMPUTER_USE => Some(I18N_KEY_NAV_COMPUTER_USE),
        VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL => Some(I18N_KEY_PALETTE_TITLE),
        VIEW_ID_BUILTIN_COMMAND_PALETTE_HEADER => Some(I18N_KEY_VIEW_PALETTE_HEADER),
        VIEW_ID_BUILTIN_EXPLORER_PANE => Some(I18N_KEY_VIEW_EXPLORER_PANE),
        VIEW_ID_BUILTIN_EXPLORER_VIEWER => Some(I18N_KEY_VIEW_EXPLORER_VIEWER),
        VIEW_ID_CORE_MODELS_MODAL => Some(I18N_KEY_PLUGIN_NAME_CORE_MODELS),
        VIEW_ID_CORE_MODELS_HEADER => Some(I18N_KEY_VIEW_MODELS_HEADER),
        VIEW_ID_CORE_PERMISSIONS_HEADER => Some(I18N_KEY_PERM_LABEL),
        VIEW_ID_CORE_THEME_SETTINGS => Some(I18N_KEY_VIEW_THEME_SETTINGS),
        VIEW_ID_CORE_THEME_HEADER => Some(I18N_KEY_VIEW_THEME_HEADER),
        _ => None,
    };
    if let Some(lookup_key) = key {
        let translated: &str = t(locale, lookup_key);
        if !translated.is_empty() {
            return translated.to_string();
        }
    }
    fallback_title.to_string()
}

/// Resolves the localized display name for a first-party built-in plugin identifier.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `&str` - Registered plugin manifest identifier.
/// - `&str` - Fallback manifest name preserved for custom or external plugins.
///
/// # Returns
///
/// - `String` - Localized plugin name for built-in plugins, or `fallback_name` otherwise.
#[must_use]
pub(crate) fn localized_plugin_name(
    locale: AppLocale,
    plugin_id: &str,
    fallback_name: &str,
) -> String {
    let key: Option<&str> = match plugin_id {
        PLUGIN_ID_CORE_CHAT => Some(I18N_KEY_PLUGIN_NAME_CORE_CHAT),
        PLUGIN_ID_CORE_MODELS => Some(I18N_KEY_PLUGIN_NAME_CORE_MODELS),
        PLUGIN_ID_CORE_PERMISSIONS => Some(I18N_KEY_PLUGIN_NAME_CORE_PERMISSIONS),
        PLUGIN_ID_CORE_PLUGINS => Some(I18N_KEY_PLUGIN_NAME_CORE_PLUGINS),
        PLUGIN_ID_CORE_THEME => Some(I18N_KEY_PLUGIN_NAME_CORE_THEME),
        PLUGIN_ID_BUILTIN_VOICE => Some(I18N_KEY_PLUGIN_NAME_VOICE),
        PLUGIN_ID_BUILTIN_PEER_BRIDGE => Some(I18N_KEY_PLUGIN_NAME_PEER_BRIDGE),
        PLUGIN_ID_BUILTIN_SWARM => Some(I18N_KEY_PLUGIN_NAME_SWARM),
        PLUGIN_ID_BUILTIN_SKILLS => Some(I18N_KEY_PLUGIN_NAME_SKILLS),
        PLUGIN_ID_BUILTIN_EXPLORER => Some(I18N_KEY_PLUGIN_NAME_EXPLORER),
        PLUGIN_ID_BUILTIN_TERMINAL => Some(I18N_KEY_PLUGIN_NAME_TERMINAL),
        PLUGIN_ID_BUILTIN_SCHEDULES => Some(I18N_KEY_PLUGIN_NAME_SCHEDULES),
        PLUGIN_ID_BUILTIN_COMMAND_PALETTE => Some(I18N_KEY_PLUGIN_NAME_COMMAND_PALETTE),
        PLUGIN_ID_BUILTIN_ANALYTICS => Some(I18N_KEY_PLUGIN_NAME_ANALYTICS),
        PLUGIN_ID_BUILTIN_MEMORY => Some(I18N_KEY_PLUGIN_NAME_MEMORY),
        PLUGIN_ID_BUILTIN_DEEPSEARCH => Some(I18N_KEY_PLUGIN_NAME_DEEPSEARCH),
        PLUGIN_ID_BUILTIN_REPLAY => Some(I18N_KEY_PLUGIN_NAME_REPLAY),
        PLUGIN_ID_BUILTIN_COMPUTER_USE => Some(I18N_KEY_PLUGIN_NAME_COMPUTER_USE),
        _ => None,
    };
    if let Some(lookup_key) = key {
        let translated: &str = t(locale, lookup_key);
        if !translated.is_empty() {
            return translated.to_string();
        }
    }
    fallback_name.to_string()
}

/// Resolves the localized summary description for a first-party built-in plugin identifier.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `&str` - Registered plugin manifest identifier.
/// - `&str` - Fallback manifest description preserved for custom or external plugins.
///
/// # Returns
///
/// - `String` - Localized plugin description for built-in plugins, or `fallback_desc` otherwise.
#[must_use]
pub(crate) fn localized_plugin_desc(
    locale: AppLocale,
    plugin_id: &str,
    fallback_desc: &str,
) -> String {
    let key: Option<&str> = match plugin_id {
        PLUGIN_ID_CORE_CHAT => Some(I18N_KEY_PLUGIN_DESC_CORE_CHAT),
        PLUGIN_ID_CORE_MODELS => Some(I18N_KEY_PLUGIN_DESC_CORE_MODELS),
        PLUGIN_ID_CORE_PERMISSIONS => Some(I18N_KEY_PLUGIN_DESC_CORE_PERMISSIONS),
        PLUGIN_ID_CORE_PLUGINS => Some(I18N_KEY_PLUGIN_DESC_CORE_PLUGINS),
        PLUGIN_ID_CORE_THEME => Some(I18N_KEY_PLUGIN_DESC_CORE_THEME),
        PLUGIN_ID_BUILTIN_VOICE => Some(I18N_KEY_PLUGIN_DESC_VOICE),
        PLUGIN_ID_BUILTIN_PEER_BRIDGE => Some(I18N_KEY_PLUGIN_DESC_PEER_BRIDGE),
        PLUGIN_ID_BUILTIN_SWARM => Some(I18N_KEY_PLUGIN_DESC_SWARM),
        PLUGIN_ID_BUILTIN_SKILLS => Some(I18N_KEY_PLUGIN_DESC_SKILLS),
        PLUGIN_ID_BUILTIN_EXPLORER => Some(I18N_KEY_PLUGIN_DESC_EXPLORER),
        PLUGIN_ID_BUILTIN_TERMINAL => Some(I18N_KEY_PLUGIN_DESC_TERMINAL),
        PLUGIN_ID_BUILTIN_SCHEDULES => Some(I18N_KEY_PLUGIN_DESC_SCHEDULES),
        PLUGIN_ID_BUILTIN_COMMAND_PALETTE => Some(I18N_KEY_PLUGIN_DESC_COMMAND_PALETTE),
        PLUGIN_ID_BUILTIN_ANALYTICS => Some(I18N_KEY_PLUGIN_DESC_ANALYTICS),
        PLUGIN_ID_BUILTIN_MEMORY => Some(I18N_KEY_PLUGIN_DESC_MEMORY),
        PLUGIN_ID_BUILTIN_DEEPSEARCH => Some(I18N_KEY_PLUGIN_DESC_DEEPSEARCH),
        PLUGIN_ID_BUILTIN_REPLAY => Some(I18N_KEY_PLUGIN_DESC_REPLAY),
        PLUGIN_ID_BUILTIN_COMPUTER_USE => Some(I18N_KEY_PLUGIN_DESC_COMPUTER_USE),
        _ => None,
    };
    if let Some(lookup_key) = key {
        let translated: &str = t(locale, lookup_key);
        if !translated.is_empty() {
            return translated.to_string();
        }
    }
    fallback_desc.to_string()
}

/// Resolves the localized label for a [`PluginCategory`].
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `PluginCategory` - Plugin functional category.
///
/// # Returns
///
/// - `&'static str` - Localized category label.
#[must_use]
pub(crate) fn localized_plugin_category(
    locale: AppLocale,
    category: PluginCategory,
) -> &'static str {
    let key: &str = match category {
        PluginCategory::Core => I18N_KEY_PLUGINS_CAT_CORE,
        PluginCategory::Workspace => I18N_KEY_PLUGINS_CAT_WORKSPACE,
        PluginCategory::Automation => I18N_KEY_PLUGINS_CAT_AUTOMATION,
        PluginCategory::Orchestration => I18N_KEY_PLUGINS_CAT_ORCHESTRATION,
        PluginCategory::Knowledge => I18N_KEY_PLUGINS_CAT_KNOWLEDGE,
        PluginCategory::Integration => I18N_KEY_PLUGINS_CAT_INTEGRATION,
        PluginCategory::Appearance => I18N_KEY_PLUGINS_CAT_APPEARANCE,
        PluginCategory::Custom => I18N_KEY_PLUGINS_CAT_CUSTOM,
    };
    t(locale, key)
}

/// Resolves the localized label for an [`AnalyticsGranularity`] bucket.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `AnalyticsGranularity` - Selected time bucket granularity.
///
/// # Returns
///
/// - `&'static str` - Localized short granularity label.
#[must_use]
pub(crate) fn localized_granularity_label(
    locale: AppLocale,
    gran: AnalyticsGranularity,
) -> &'static str {
    let key: &str = match gran {
        AnalyticsGranularity::Minute => I18N_KEY_ANALYTICS_GRAN_MIN,
        AnalyticsGranularity::Hour => I18N_KEY_ANALYTICS_GRAN_HOUR,
        AnalyticsGranularity::Day => I18N_KEY_ANALYTICS_GRAN_DAY,
        AnalyticsGranularity::Month => I18N_KEY_ANALYTICS_GRAN_MONTH,
        AnalyticsGranularity::Year => I18N_KEY_ANALYTICS_GRAN_YEAR,
    };
    t(locale, key)
}

/// Resolves the localized short weekday label for Monday (`0`) through Sunday (`6`).
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `usize` - Zero-based weekday index (`0 = Mon .. 6 = Sun`).
///
/// # Returns
///
/// - `&'static str` - Localized short weekday label.
#[must_use]
pub(crate) fn localized_weekday_label(locale: AppLocale, day_index: usize) -> &'static str {
    let key: &str = match day_index {
        0 => I18N_KEY_ANALYTICS_WEEKDAY_MON,
        1 => I18N_KEY_ANALYTICS_WEEKDAY_TUE,
        2 => I18N_KEY_ANALYTICS_WEEKDAY_WED,
        3 => I18N_KEY_ANALYTICS_WEEKDAY_THU,
        4 => I18N_KEY_ANALYTICS_WEEKDAY_FRI,
        5 => I18N_KEY_ANALYTICS_WEEKDAY_SAT,
        _ => I18N_KEY_ANALYTICS_WEEKDAY_SUN,
    };
    t(locale, key)
}
