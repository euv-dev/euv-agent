use super::*;

/// Encodes raw bytes using RFC 4648 URL-safe base64 without padding (`A-Z`, `a-z`, `0-9`, `-`, `_`).
///
/// # Arguments
///
/// - `&[u8]` - Raw binary input bytes.
///
/// # Returns
///
/// - `String` - Unpadded base64url ASCII string.
#[must_use]
pub(crate) fn encode_base64url(input: &[u8]) -> String {
    let mut out: String = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut idx: usize = 0;
    while idx + 3 <= input.len() {
        let chunk: u32 = (u32::from(input[idx]) << 16)
            | (u32::from(input[idx + 1]) << 8)
            | u32::from(input[idx + 2]);
        out.push(BASE64URL_ALPHABET[((chunk >> 18) & 0x3F) as usize] as char);
        out.push(BASE64URL_ALPHABET[((chunk >> 12) & 0x3F) as usize] as char);
        out.push(BASE64URL_ALPHABET[((chunk >> 6) & 0x3F) as usize] as char);
        out.push(BASE64URL_ALPHABET[(chunk & 0x3F) as usize] as char);
        idx += 3;
    }
    let rem: usize = input.len() - idx;
    if rem == 1 {
        let chunk: u32 = u32::from(input[idx]) << 16;
        out.push(BASE64URL_ALPHABET[((chunk >> 18) & 0x3F) as usize] as char);
        out.push(BASE64URL_ALPHABET[((chunk >> 12) & 0x3F) as usize] as char);
    } else if rem == 2 {
        let chunk: u32 = (u32::from(input[idx]) << 16) | (u32::from(input[idx + 1]) << 8);
        out.push(BASE64URL_ALPHABET[((chunk >> 18) & 0x3F) as usize] as char);
        out.push(BASE64URL_ALPHABET[((chunk >> 12) & 0x3F) as usize] as char);
        out.push(BASE64URL_ALPHABET[((chunk >> 6) & 0x3F) as usize] as char);
    }
    out
}

/// Decodes an RFC 4648 URL-safe base64 byte into its 6-bit value.
///
/// # Arguments
///
/// - `u8` - ASCII base64url character byte.
///
/// # Returns
///
/// - `Option<u8>` - 6-bit numeric value `0..=63`, or `None` for invalid characters.
fn decode_base64url_val(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    }
}

/// Decodes an unpadded (or `=`-padded) RFC 4648 URL-safe base64 string into raw bytes.
///
/// # Arguments
///
/// - `&str` - Base64url ASCII payload.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decoded raw bytes or error on malformed input.
pub(crate) fn decode_base64url(input: &str) -> Result<Vec<u8>, String> {
    let trimmed: &str = input.trim().trim_end_matches('=');
    if trimmed.is_empty() || trimmed.len() % 4 == 1 {
        return Err(ERR_UNIFIED_QR_INVALID_BASE64.to_string());
    }
    let bytes: &[u8] = trimmed.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity((bytes.len() * 3) / 4);
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let rem: usize = bytes.len() - idx;
        let a: u32 = u32::from(
            decode_base64url_val(bytes[idx])
                .ok_or_else(|| ERR_UNIFIED_QR_INVALID_BASE64.to_string())?,
        );
        let b: u32 = u32::from(
            decode_base64url_val(bytes[idx + 1])
                .ok_or_else(|| ERR_UNIFIED_QR_INVALID_BASE64.to_string())?,
        );
        if rem == 2 {
            let val: u32 = (a << 18) | (b << 12);
            out.push(((val >> 16) & 0xFF) as u8);
            break;
        }
        let c: u32 = u32::from(
            decode_base64url_val(bytes[idx + 2])
                .ok_or_else(|| ERR_UNIFIED_QR_INVALID_BASE64.to_string())?,
        );
        if rem == 3 {
            let val: u32 = (a << 18) | (b << 12) | (c << 6);
            out.push(((val >> 16) & 0xFF) as u8);
            out.push(((val >> 8) & 0xFF) as u8);
            break;
        }
        let d: u32 = u32::from(
            decode_base64url_val(bytes[idx + 3])
                .ok_or_else(|| ERR_UNIFIED_QR_INVALID_BASE64.to_string())?,
        );
        let val: u32 = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((val >> 16) & 0xFF) as u8);
        out.push(((val >> 8) & 0xFF) as u8);
        out.push((val & 0xFF) as u8);
        idx += 4;
    }
    Ok(out)
}

/// Compresses and encodes a [`FullConfigTransferEnvelope`] into a self-contained `euv-agent://config-inline?z=<base64url(zlib(json))>` QR URI.
///
/// # Arguments
///
/// - `&FullConfigTransferEnvelope` - Full configuration transfer envelope to serialize and compress.
///
/// # Returns
///
/// - `Result<String, String>` - Encoded inline configuration QR URI or serialization/compression error.
pub(crate) fn encode_config_inline_qr_uri(
    envelope: &FullConfigTransferEnvelope,
) -> Result<String, String> {
    let clean: FullConfigTransferEnvelope = envelope.sanitized();
    let json_text: String = to_string(&clean)
        .map_err(|err: Error| format!("encode inline config JSON failed: {err}"))?;
    let mut encoder: ZlibEncoder<Vec<u8>> = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder
        .write_all(json_text.as_bytes())
        .map_err(|err: io::Error| format!("compress inline config failed: {err}"))?;
    let compressed: Vec<u8> = encoder
        .finish()
        .map_err(|err: io::Error| format!("finish inline config compression failed: {err}"))?;
    let encoded_z: String = encode_base64url(&compressed);
    Ok(format!(
        "{UNIFIED_QR_CONFIG_INLINE_PREFIX}?{PAIR_QUERY_KEY_INLINE_Z}={encoded_z}"
    ))
}

/// Parses and decompresses an `euv-agent://config-inline?z=...` QR URI into a validated [`FullConfigTransferEnvelope`].
///
/// # Arguments
///
/// - `&str` - Raw `euv-agent://config-inline?z=...` QR URI string.
///
/// # Returns
///
/// - `Result<FullConfigTransferEnvelope, String>` - Validated decompressed configuration envelope or error.
pub(crate) fn decode_config_inline_qr_uri(raw: &str) -> Result<FullConfigTransferEnvelope, String> {
    let trimmed: &str = raw.trim();
    let Some(after_scheme) = trimmed.strip_prefix(UNIFIED_QR_CONFIG_INLINE_PREFIX) else {
        return Err(ERR_UNIFIED_QR_UNSUPPORTED_SCHEME.to_string());
    };
    let Some(query) = after_scheme.strip_prefix('?') else {
        return Err(ERR_UNIFIED_QR_MISSING_INLINE_DATA.to_string());
    };
    let mut z_param: Option<String> = None;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let Some((raw_key, raw_val)) = pair.split_once('=') else {
            return Err(ERR_PAIR_URI_INVALID.to_string());
        };
        let key: String = PeerPairingPayload::percent_decode(raw_key)?;
        if key.as_str() == PAIR_QUERY_KEY_INLINE_Z {
            z_param = Some(PeerPairingPayload::percent_decode(raw_val)?);
        }
    }
    let Some(encoded_z) = z_param.filter(|val: &String| !val.trim().is_empty()) else {
        return Err(ERR_UNIFIED_QR_MISSING_INLINE_DATA.to_string());
    };
    let compressed: Vec<u8> = decode_base64url(&encoded_z)?;
    let decoder: ZlibDecoder<&[u8]> = ZlibDecoder::new(compressed.as_slice());
    let limit: u64 = (MAX_INLINE_CONFIG_DECOMPRESSED_BYTES as u64).saturating_add(1);
    let mut limited_reader: io::Take<ZlibDecoder<&[u8]>> = decoder.take(limit);
    let mut decompressed: Vec<u8> = Vec::new();
    limited_reader
        .read_to_end(&mut decompressed)
        .map_err(|_| ERR_UNIFIED_QR_INVALID_ZLIB.to_string())?;
    if decompressed.len() > MAX_INLINE_CONFIG_DECOMPRESSED_BYTES {
        return Err(ERR_UNIFIED_QR_INVALID_ZLIB.to_string());
    }
    let json_str: String =
        String::from_utf8(decompressed).map_err(|_| ERR_UNIFIED_QR_INVALID_ZLIB.to_string())?;
    let parsed: FullConfigTransferEnvelope = from_str::<FullConfigTransferEnvelope>(&json_str)
        .map_err(|err: Error| format!("decode inline config JSON failed: {err}"))?;
    if parsed.get_schema_version() != CLIENT_CONFIG_SCHEMA_VERSION {
        return Err(ERR_UNIFIED_QR_UNSUPPORTED_VERSION.to_string());
    }
    Ok(parsed.sanitized())
}

/// Parses any scanned QR code payload according to the unified `euv-agent://` protocol into a typed [`EuvAgentQrProtocol`] action.
///
/// # Arguments
///
/// - `&str` - Raw scanned QR code URI or legacy JSON pairing payload.
///
/// # Returns
///
/// - `Result<EuvAgentQrProtocol, String>` - Typed protocol dispatch target or crisp user-facing validation error.
pub(crate) fn parse_euv_agent_qr_protocol(raw: &str) -> Result<EuvAgentQrProtocol, String> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return Err(ERR_PAIR_URI_EMPTY.to_string());
    }
    if trimmed.starts_with(UNIFIED_QR_CONFIG_SYNC_PREFIX) {
        let payload: ConfigSyncQrPayload = ConfigSyncQrPayload::from_config_sync_uri(trimmed)?;
        return Ok(EuvAgentQrProtocol::FullConfigSyncLan(payload));
    }
    if trimmed.starts_with(UNIFIED_QR_CONFIG_INLINE_PREFIX) {
        let envelope: FullConfigTransferEnvelope = decode_config_inline_qr_uri(trimmed)?;
        return Ok(EuvAgentQrProtocol::FullConfigSyncInline(Box::new(envelope)));
    }
    if trimmed.starts_with(UNIFIED_QR_SIGNAL_PREFIX) {
        let invite: SignalInviteQrPayload = SignalInviteQrPayload::from_signal_uri(trimmed)?;
        return Ok(EuvAgentQrProtocol::DistributedSignalInvite(invite));
    }
    if trimmed.starts_with(UNIFIED_QR_PAIR_PREFIX)
        || trimmed.starts_with(PAIR_URI_SCHEME)
        || trimmed.starts_with('{')
    {
        let payload: PeerPairingPayload = PeerPairingPayload::from_pairing_uri(trimmed)?;
        return Ok(EuvAgentQrProtocol::RemoteControlPair(payload));
    }
    if let Some(norm_code) = SignalInviteQrPayload::normalize_join_code(trimmed) {
        let mut invite: SignalInviteQrPayload = SignalInviteQrPayload::default();
        let _: &mut SignalInviteQrPayload = invite
            .set_server_url(String::new())
            .set_join_code(norm_code);
        return Ok(EuvAgentQrProtocol::DistributedSignalInvite(invite));
    }
    Err(ERR_UNIFIED_QR_UNSUPPORTED_SCHEME.to_string())
}
