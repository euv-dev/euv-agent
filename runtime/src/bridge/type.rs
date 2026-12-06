use super::*;

/// Decoded HTTP/1.1 request tuple `(method, path, lowercased_headers, body_bytes)`.
pub type ParsedHttpRequest = (String, String, BTreeMap<String, String>, Vec<u8>);
