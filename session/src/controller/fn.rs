use super::*;

/// Detects the current host [`DevicePlatform`] at compile time.
///
/// # Returns
///
/// - `DevicePlatform` - Host OS classification.
pub(crate) fn detect_host_platform() -> DevicePlatform {
    #[cfg(target_arch = "wasm32")]
    {
        DevicePlatform::Web
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        DevicePlatform::MacOs
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        DevicePlatform::Windows
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
    {
        DevicePlatform::Android
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "ios"))]
    {
        DevicePlatform::Ios
    }
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "macos"),
        not(target_os = "windows"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    {
        DevicePlatform::Linux
    }
}

/// Computes the highest numeric suffix across existing thread or message IDs sharing `prefix` so newly minted IDs never collide with persisted records.
///
/// # Arguments
///
/// - `&[ConversationThread]` - Restored conversation threads.
///
/// # Returns
///
/// - `(u64, u64)` - Tuple `(next_thread_seq, next_msg_seq)` strictly greater than any persisted sequence number.
pub(crate) fn compute_next_id_sequences(threads: &[ConversationThread]) -> (u64, u64) {
    let mut max_thread_seq: u64 = u64::try_from(threads.len()).unwrap_or(0);
    let mut max_msg_seq: u64 = 0;
    for t in threads.iter() {
        if let Some(tail) = t.get_id().strip_prefix(SESSION_THREAD_ID_PREFIX)
            && let Ok(parsed) = tail.parse::<u64>()
        {
            max_thread_seq = max_thread_seq.max(parsed);
        }
        for m in t.get_messages().iter() {
            if let Some(tail) = m.get_id().strip_prefix(SESSION_MSG_ID_PREFIX)
                && let Ok(parsed) = tail.parse::<u64>()
            {
                max_msg_seq = max_msg_seq.max(parsed);
            }
        }
    }
    (
        max_thread_seq.saturating_add(1),
        max_msg_seq.saturating_add(1),
    )
}

/// Builds a sanitized custom model profile identifier slug from `model_id`.
///
/// # Arguments
///
/// - `&str` - Upstream model identifier.
///
/// # Returns
///
/// - `String` - Normalized profile identifier prefixed with `"custom-"`.
pub(crate) fn slug_profile_id(model_id: &str) -> String {
    let slug: String = model_id
        .trim()
        .chars()
        .map(|c: char| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed: &str = slug.trim_matches('-');
    if trimmed.is_empty() {
        format!("{CUSTOM_PROFILE_ID_PREFIX}model")
    } else {
        format!("{CUSTOM_PROFILE_ID_PREFIX}{trimmed}")
    }
}
