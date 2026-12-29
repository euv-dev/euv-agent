use super::*;

/// Normalizes a candidate Crockford Base32 invite code (`XXXX-XXXX`), mapping `I`/`L` to `1` and `O` to `0`.
///
/// # Arguments
///
/// - `&str` - Raw user-typed or scanned join code string.
///
/// # Returns
///
/// - `Option<String>` - Normalized `XXXX-XXXX` code when valid, or `None`.
#[must_use]
pub(crate) fn normalize_signal_join_code(raw: &str) -> Option<String> {
    let mut cleaned: String = String::with_capacity(SIGNAL_JOIN_CODE_RAW_LEN);
    for ch in raw.trim().chars() {
        if ch == '-' || ch == ' ' || ch == '_' {
            continue;
        }
        let mapped: char = match ch.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        };
        if !SIGNAL_CROCKFORD_ALPHABET.contains(&(mapped as u8)) {
            return None;
        }
        cleaned.push(mapped);
    }
    if cleaned.len() != SIGNAL_JOIN_CODE_RAW_LEN {
        return None;
    }
    Some(format!("{}-{}", &cleaned[..4], &cleaned[4..]))
}

/// Converts an `http://` or `https://` signaling base URL and relative path into a `ws://` or `wss://` URL.
///
/// # Arguments
///
/// - `&str` - Signaling server HTTP or HTTPS base URL.
/// - `&str` - Relative WebSocket upgrade path (for example `/api/signal/v1/ws`).
///
/// # Returns
///
/// - `Result<String, String>` - Complete WebSocket URL or validation error.
pub(crate) fn convert_http_to_ws_url(base_url: &str, ws_path: &str) -> Result<String, String> {
    let trimmed: &str = base_url.trim().trim_end_matches('/');
    let lowered: String = trimmed.to_ascii_lowercase();
    let (ws_scheme, rest): (&str, &str) = if lowered.starts_with(SIGNAL_SCHEME_HTTPS) {
        (SIGNAL_SCHEME_WSS, &trimmed[SIGNAL_SCHEME_HTTPS.len()..])
    } else if lowered.starts_with(SIGNAL_SCHEME_HTTP) {
        (SIGNAL_SCHEME_WS, &trimmed[SIGNAL_SCHEME_HTTP.len()..])
    } else if lowered.starts_with(SIGNAL_SCHEME_WSS) {
        (SIGNAL_SCHEME_WSS, &trimmed[SIGNAL_SCHEME_WSS.len()..])
    } else if lowered.starts_with(SIGNAL_SCHEME_WS) {
        (SIGNAL_SCHEME_WS, &trimmed[SIGNAL_SCHEME_WS.len()..])
    } else {
        return Err(ERR_SIGNAL_SERVER_URL_INVALID.to_string());
    };
    if rest.trim().is_empty() {
        return Err(ERR_SIGNAL_SERVER_URL_INVALID.to_string());
    }
    let clean_rest: &str = rest.trim_end_matches('/');
    let clean_path: &str = ws_path.trim().trim_end_matches('/');
    if clean_path.is_empty() {
        return Ok(format!("{ws_scheme}{clean_rest}"));
    }
    let normalized_path: String = if clean_path.starts_with('/') {
        clean_path.to_string()
    } else {
        format!("/{clean_path}")
    };
    if clean_rest
        .to_ascii_lowercase()
        .ends_with(&normalized_path.to_ascii_lowercase())
    {
        Ok(format!("{ws_scheme}{clean_rest}"))
    } else {
        Ok(format!("{ws_scheme}{clean_rest}{normalized_path}"))
    }
}

/// Parses a snake_case topology mode token into [`SignalTopologyMode`].
///
/// # Arguments
///
/// - `&str` - Topology mode string (`direct`, `hub_spoke`, `mesh`, `hybrid`).
///
/// # Returns
///
/// - `Option<SignalTopologyMode>` - Parsed topology mode when recognized.
#[must_use]
pub(crate) fn parse_signal_topology_mode(raw: &str) -> Option<SignalTopologyMode> {
    let norm: String = raw.trim().to_ascii_lowercase().replace('-', "_");
    match norm.as_str() {
        SIGNAL_MODE_DIRECT => Some(SignalTopologyMode::Direct),
        SIGNAL_MODE_HUB_SPOKE => Some(SignalTopologyMode::HubSpoke),
        SIGNAL_MODE_MESH => Some(SignalTopologyMode::Mesh),
        SIGNAL_MODE_HYBRID => Some(SignalTopologyMode::Hybrid),
        _ => None,
    }
}

/// Parses a snake_case node role token into [`SignalNodeRole`].
///
/// # Arguments
///
/// - `&str` - Node role string (`hub`, `agent`, `worker`, `controller`, `relay`).
///
/// # Returns
///
/// - `Option<SignalNodeRole>` - Parsed node role when recognized.
#[must_use]
pub(crate) fn parse_signal_node_role(raw: &str) -> Option<SignalNodeRole> {
    let norm: String = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        SIGNAL_ROLE_HUB => Some(SignalNodeRole::Hub),
        SIGNAL_ROLE_AGENT => Some(SignalNodeRole::Agent),
        SIGNAL_ROLE_WORKER => Some(SignalNodeRole::Worker),
        SIGNAL_ROLE_CONTROLLER => Some(SignalNodeRole::Controller),
        SIGNAL_ROLE_RELAY => Some(SignalNodeRole::Relay),
        _ => None,
    }
}

/// Parses a snake_case routing scope token into [`SignalRouteScope`].
///
/// # Arguments
///
/// - `&str` - Route scope string (`unicast`, `multicast`, `broadcast`, `hub`, `role`).
///
/// # Returns
///
/// - `Option<SignalRouteScope>` - Parsed route scope when recognized.
#[must_use]
pub(crate) fn parse_signal_route_scope(raw: &str) -> Option<SignalRouteScope> {
    let norm: String = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        SIGNAL_SCOPE_UNICAST => Some(SignalRouteScope::Unicast),
        SIGNAL_SCOPE_MULTICAST => Some(SignalRouteScope::Multicast),
        SIGNAL_SCOPE_BROADCAST => Some(SignalRouteScope::Broadcast),
        SIGNAL_SCOPE_HUB => Some(SignalRouteScope::Hub),
        SIGNAL_SCOPE_ROLE => Some(SignalRouteScope::Role),
        _ => None,
    }
}
