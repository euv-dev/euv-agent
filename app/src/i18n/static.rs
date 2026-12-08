use super::*;

pub(crate) static CATALOG_EN: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_ZH_CN: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_ZH_TW: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_JA: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_KO: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_ES: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_FR: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_DE: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_PT: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_RU: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CATALOG_AR: OnceLock<BTreeMap<String, String>> = OnceLock::new();

pub(crate) static CURRENT_UI_LOCALE_CODE: AtomicU8 = AtomicU8::new(0);

#[cfg(target_os = "macos")]
pub(crate) static MACOS_APPLE_LANG_CACHE: OnceLock<Option<AppLocale>> = OnceLock::new();
