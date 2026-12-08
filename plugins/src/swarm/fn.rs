use super::*;

/// Parses a boolean field from a JSON object string, returning `default_val` when absent.
///
/// # Arguments
///
/// - `&str` - Raw JSON object string.
/// - `&str` - Field key name.
/// - `bool` - Fallback value when missing or non-boolean.
///
/// # Returns
///
/// - `bool` - Parsed boolean flag.
pub(crate) fn extract_json_bool(raw_json: &str, key: &str, default_val: bool) -> bool {
    from_str::<Value>(raw_json)
        .ok()
        .and_then(|val: Value| val.get(key).and_then(Value::as_bool))
        .unwrap_or(default_val)
}

/// Parses an unsigned integer field from a JSON object string, returning `default_val` when absent.
///
/// # Arguments
///
/// - `&str` - Raw JSON object string.
/// - `&str` - Field key name.
/// - `u64` - Fallback value when missing or non-integer.
///
/// # Returns
///
/// - `u64` - Parsed unsigned integer value.
pub(crate) fn extract_json_u64(raw_json: &str, key: &str, default_val: u64) -> u64 {
    from_str::<Value>(raw_json)
        .ok()
        .and_then(|val: Value| val.get(key).and_then(Value::as_u64))
        .unwrap_or(default_val)
}

/// Parses a string array field from a JSON object string.
///
/// # Arguments
///
/// - `&str` - Raw JSON object string.
/// - `&str` - Field key name.
///
/// # Returns
///
/// - `Vec<String>` - Extracted string elements (empty when missing).
pub(crate) fn extract_json_string_array(raw_json: &str, key: &str) -> Vec<String> {
    from_str::<Value>(raw_json)
        .ok()
        .and_then(|val: Value| {
            val.get(key)
                .and_then(Value::as_array)
                .map(|arr: &Vec<Value>| {
                    arr.iter()
                        .filter_map(|item: &Value| item.as_str().map(str::to_string))
                        .collect()
                })
        })
        .unwrap_or_default()
}
