use super::*;

/// Returns `true` when `raw` is a valid second-level secret vault reference (`{secret:<key_id>}`).
///
/// # Arguments
///
/// - `&str` - Candidate config value to inspect.
///
/// # Returns
///
/// - `bool` - `true` if `raw` references a non-empty secret vault key.
#[must_use]
pub(crate) fn is_secret_ref(raw: &str) -> bool {
    parse_secret_ref(raw).is_some()
}

/// Extracts the inner vault key identifier when `raw` matches `{secret:<key_id>}`.
///
/// # Arguments
///
/// - `&str` - Candidate config value to parse.
///
/// # Returns
///
/// - `Option<&str>` - Trimmed key identifier inside `{secret:...}`, or `None`.
#[must_use]
pub(crate) fn parse_secret_ref(raw: &str) -> Option<&str> {
    let trimmed: &str = raw.trim();
    let inner: &str = trimmed
        .strip_prefix(SECRET_REF_PREFIX)?
        .strip_suffix(SECRET_REF_SUFFIX)?
        .trim();
    if inner.is_empty() {
        return None;
    }
    Some(inner)
}

/// Formats a canonical second-level secret vault reference string (`{secret:<key_id>}`).
///
/// # Arguments
///
/// - `&str` - Secret key identifier inside `secrets.json`.
///
/// # Returns
///
/// - `String` - Formatted `{secret:<key_id>}` reference token.
#[must_use]
pub(crate) fn make_secret_ref(key_id: &str) -> String {
    let clean: &str = key_id.trim();
    format!("{SECRET_REF_PREFIX}{clean}{SECRET_REF_SUFFIX}")
}

/// Returns `true` when `raw` is an environment variable secret reference (`{env:VAR}` or `$VAR`).
///
/// # Arguments
///
/// - `&str` - Candidate config value to inspect.
///
/// # Returns
///
/// - `bool` - `true` when `raw` references an environment variable rather than a plaintext secret.
#[must_use]
pub(crate) fn is_env_ref(raw: &str) -> bool {
    let trimmed: &str = raw.trim();
    if let Some(inner) = trimmed
        .strip_prefix(ENV_REF_PREFIX)
        .and_then(|rest: &str| rest.strip_suffix(ENV_REF_SUFFIX))
    {
        return !inner.trim().is_empty();
    }
    parse_env_secret_reference(trimmed).is_some()
}

/// Derives the canonical `secrets.json` key identifier for a custom model profile's API key (`model.<profile_id>.api_key`).
///
/// # Arguments
///
/// - `&str` - Model provider profile identifier (e.g. `"openai"`).
///
/// # Returns
///
/// - `String` - Canonical vault key identifier.
#[must_use]
pub(crate) fn model_api_key_secret_id(profile_id: &str) -> String {
    let clean: String = profile_id
        .trim()
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let effective: &str = if clean.is_empty() {
        PRESET_ID_OPENAI
    } else {
        clean.as_str()
    };
    format!("{MODEL_SECRET_ID_PREFIX}{effective}{MODEL_SECRET_ID_SUFFIX}")
}
