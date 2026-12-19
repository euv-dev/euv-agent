use super::*;

/// Constructs a JSON object [`Value`] from ordered key-value pairs.
///
/// # Arguments
///
/// - `Vec<(&str, Value)>` - Ordered key-value entries.
///
/// # Returns
///
/// - `Value` - JSON object value.
#[must_use]
pub(crate) fn vision_json_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(entries.len());
    for (key, val) in entries.into_iter() {
        let _: Option<Value> = map.insert(key.to_string(), val);
    }
    Value::Object(map)
}

/// Normalizes an image MIME string, falling back to `image/jpeg` when blank.
///
/// # Arguments
///
/// - `&str` - Raw MIME type string.
///
/// # Returns
///
/// - `String` - Normalized lowercase MIME string.
#[must_use]
pub(crate) fn normalize_vision_mime(raw: &str) -> String {
    let trimmed: String = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        VISION_MIME_JPEG.to_string()
    } else {
        trimmed
    }
}

/// Maps a vision MIME type string onto a short canonical file extension.
///
/// # Arguments
///
/// - `&str` - MIME type string.
///
/// # Returns
///
/// - `&'static str` - Canonical lowercase extension (`"jpg"`, `"png"`, `"webp"`, or `"bmp"`).
#[must_use]
pub(crate) fn extension_for_vision_mime(mime: &str) -> &'static str {
    let lower: String = mime.trim().to_ascii_lowercase();
    if lower == VISION_MIME_PNG {
        VISION_EXT_PNG
    } else if lower == VISION_MIME_WEBP {
        VISION_EXT_WEBP
    } else if lower == VISION_MIME_BMP {
        VISION_EXT_BMP
    } else {
        VISION_EXT_JPG
    }
}

/// Returns the current Unix epoch timestamp in seconds (or `0` on WebAssembly).
///
/// # Returns
///
/// - `u64` - Whole seconds elapsed since the Unix epoch.
#[must_use]
pub(crate) fn current_vision_epoch_secs() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|dur: Duration| dur.as_secs())
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
}

/// Decodes a single RFC 4648 standard or URL-safe base64 character into its 6-bit value.
///
/// # Arguments
///
/// - `u8` - ASCII byte to decode.
///
/// # Returns
///
/// - `Option<u8>` - 6-bit sextet value (`0..64`) or `None` for non-alphabet bytes.
#[must_use]
fn base64_char_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

/// Decodes an RFC 4648 base64 string (ignoring ASCII whitespace and optional `data:...;base64,` prefix) into raw bytes.
///
/// # Arguments
///
/// - `&str` - Base64 text or inline data URI string.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decoded binary bytes or validation error.
pub(crate) fn decode_base64_standard(input: &str) -> Result<Vec<u8>, String> {
    let trimmed: &str = input.trim();
    let payload: &str = if trimmed.starts_with(VISION_DATA_URI_PREFIX)
        && let Some(idx) = trimmed.find(VISION_DATA_URI_BASE64_SEP)
    {
        &trimmed[idx + VISION_DATA_URI_BASE64_SEP.len()..]
    } else {
        trimmed
    };
    let clean: Vec<u8> = payload
        .bytes()
        .filter(|b: &u8| !b.is_ascii_whitespace())
        .collect();
    if clean.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<u8> = Vec::with_capacity((clean.len() / 4) * 3 + 3);
    let mut idx: usize = 0;
    while idx < clean.len() {
        let remaining: usize = clean.len() - idx;
        if remaining == 1 {
            return Err(ERR_VISION_INVALID_BASE64.to_string());
        }
        let c0: u8 = clean[idx];
        let c1: u8 = clean[idx + 1];
        let c2: u8 = if remaining > 2 { clean[idx + 2] } else { b'=' };
        let c3: u8 = if remaining > 3 { clean[idx + 3] } else { b'=' };
        let v0: u8 = base64_char_value(c0).ok_or_else(|| ERR_VISION_INVALID_BASE64.to_string())?;
        let v1: u8 = base64_char_value(c1).ok_or_else(|| ERR_VISION_INVALID_BASE64.to_string())?;
        out.push((v0 << 2) | (v1 >> 4));
        if c2 != b'=' {
            let v2: u8 =
                base64_char_value(c2).ok_or_else(|| ERR_VISION_INVALID_BASE64.to_string())?;
            out.push((v1 << 4) | (v2 >> 2));
            if c3 != b'=' {
                let v3: u8 =
                    base64_char_value(c3).ok_or_else(|| ERR_VISION_INVALID_BASE64.to_string())?;
                out.push((v2 << 6) | v3);
            }
        } else if c3 != b'=' {
            return Err(ERR_VISION_INVALID_BASE64.to_string());
        }
        idx += 4;
    }
    Ok(out)
}

/// Parses JPEG SOF headers to extract `(width, height)`.
///
/// # Arguments
///
/// - `&[u8]` - Raw JPEG file bytes.
///
/// # Returns
///
/// - `Option<(u32, u32)>` - Pixel dimensions when a valid SOF segment is found.
#[must_use]
fn parse_jpeg_sof_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut idx: usize = 2;
    while idx + 4 <= bytes.len() {
        if bytes[idx] != 0xFF {
            idx += 1;
            continue;
        }
        while idx < bytes.len() && bytes[idx] == 0xFF {
            idx += 1;
        }
        if idx >= bytes.len() {
            break;
        }
        let marker: u8 = bytes[idx];
        idx += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if (0xD0..=0xD8).contains(&marker) || marker == 0x01 {
            continue;
        }
        if idx + 2 > bytes.len() {
            break;
        }
        let seg_len: usize = usize::from(u16::from_be_bytes([bytes[idx], bytes[idx + 1]]));
        if seg_len < 2 || idx + seg_len > bytes.len() {
            break;
        }
        let is_sof: bool = matches!(
            marker,
            0xC0 | 0xC1
                | 0xC2
                | 0xC3
                | 0xC5
                | 0xC6
                | 0xC7
                | 0xC9
                | 0xCA
                | 0xCB
                | 0xCD
                | 0xCE
                | 0xCF
        );
        if is_sof && seg_len >= 7 {
            let h: u32 = u32::from(u16::from_be_bytes([bytes[idx + 3], bytes[idx + 4]]));
            let w: u32 = u32::from(u16::from_be_bytes([bytes[idx + 5], bytes[idx + 6]]));
            if w > 0 && h > 0 {
                return Some((w, h));
            }
        }
        idx += seg_len;
    }
    None
}

/// Parses binary headers for JPEG, PNG, WebP, or BMP image payloads returning `(mime_type, width, height)`.
///
/// # Arguments
///
/// - `&[u8]` - Raw encoded image bytes.
///
/// # Returns
///
/// - `Option<(String, u32, u32)>` - Detected MIME type and pixel dimensions when recognized.
#[must_use]
pub(crate) fn parse_vision_image_header(bytes: &[u8]) -> Option<(String, u32, u32)> {
    if bytes.len() >= 24 && bytes[0..8] == VISION_PNG_MAGIC && bytes[12..16] == VISION_PNG_IHDR_TAG
    {
        let w: u32 = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h: u32 = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        if w > 0 && h > 0 {
            return Some((VISION_MIME_PNG.to_string(), w, h));
        }
    }
    if let Some((w, h)) = parse_jpeg_sof_dimensions(bytes) {
        return Some((VISION_MIME_JPEG.to_string(), w, h));
    }
    if bytes.len() >= 30 && bytes[0..4] == VISION_RIFF_MAGIC && bytes[8..12] == VISION_WEBP_MAGIC {
        let chunk: &[u8] = &bytes[12..16];
        if chunk == VISION_WEBP_VP8X {
            let w: u32 = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]) + 1;
            let h: u32 = u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]) + 1;
            return Some((VISION_MIME_WEBP.to_string(), w, h));
        }
        if chunk == VISION_WEBP_VP8L && bytes[20] == 0x2F {
            let bits: u32 = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            let w: u32 = (bits & 0x3FFF) + 1;
            let h: u32 = ((bits >> 14) & 0x3FFF) + 1;
            return Some((VISION_MIME_WEBP.to_string(), w, h));
        }
        if chunk == VISION_WEBP_VP8 && bytes[23..26] == [0x9D, 0x01, 0x2A] {
            let w: u32 = u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF);
            let h: u32 = u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF);
            return Some((VISION_MIME_WEBP.to_string(), w, h));
        }
    }
    if bytes.len() >= 26 && bytes[0] == b'B' && bytes[1] == b'M' {
        let raw_w: i32 = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
        let raw_h: i32 = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
        let w: u32 = raw_w.unsigned_abs();
        let h: u32 = raw_h.unsigned_abs();
        if w > 0 && h > 0 {
            return Some((VISION_MIME_BMP.to_string(), w, h));
        }
    }
    None
}

/// Decodes an uncompressed 24-bit BGR or 32-bit BGRA BMP buffer into straight-RGBA8 pixels `(width, height, rgba)`.
///
/// # Arguments
///
/// - `&[u8]` - Complete BMP file bytes.
///
/// # Returns
///
/// - `Option<(u32, u32, Vec<u8>)>` - Decoded RGBA8 pixel buffer and dimensions when valid.
#[must_use]
pub(crate) fn decode_bmp_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if bytes.len() < 54 || bytes[0] != b'B' || bytes[1] != b'M' {
        return None;
    }
    let pixel_offset: usize =
        u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
    let dib_size: u32 = u32::from_le_bytes([bytes[14], bytes[15], bytes[16], bytes[17]]);
    if dib_size < 40 || pixel_offset >= bytes.len() {
        return None;
    }
    let raw_w: i32 = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
    let raw_h: i32 = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
    let bpp: u16 = u16::from_le_bytes([bytes[28], bytes[29]]);
    let compression: u32 = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);
    if raw_w <= 0 || raw_h == 0 || (bpp != 24 && bpp != 32) {
        return None;
    }
    if compression != 0 && !(compression == 3 && bpp == 32) {
        return None;
    }
    let width: u32 = raw_w as u32;
    let height: u32 = raw_h.unsigned_abs();
    let top_down: bool = raw_h < 0;
    let bytes_per_pixel: usize = usize::from(bpp / 8);
    let row_unpadded: usize = (width as usize).checked_mul(bytes_per_pixel)?;
    let row_stride: usize = (row_unpadded + 3) & !3;
    let needed: usize = pixel_offset.checked_add(row_stride.checked_mul(height as usize)?)?;
    if needed > bytes.len() {
        return None;
    }
    let total_rgba: usize = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    let mut rgba: Vec<u8> = vec![0; total_rgba];
    for y in 0..(height as usize) {
        let src_row_idx: usize = if top_down {
            y
        } else {
            (height as usize) - 1 - y
        };
        let src_row_start: usize = pixel_offset + src_row_idx * row_stride;
        let dst_row_start: usize = y * (width as usize) * 4;
        for x in 0..(width as usize) {
            let s: usize = src_row_start + x * bytes_per_pixel;
            let d: usize = dst_row_start + x * 4;
            rgba[d] = bytes[s + 2];
            rgba[d + 1] = bytes[s + 1];
            rgba[d + 2] = bytes[s];
            rgba[d + 3] = if bytes_per_pixel == 4 && bytes[s + 3] > 0 {
                bytes[s + 3]
            } else {
                255
            };
        }
    }
    Some((width, height, rgba))
}

/// Decodes a binary `P6` PPM image buffer into straight-RGBA8 pixels `(width, height, rgba)`.
///
/// # Arguments
///
/// - `&[u8]` - Complete binary PPM file bytes.
///
/// # Returns
///
/// - `Option<(u32, u32, Vec<u8>)>` - Decoded RGBA8 pixel buffer and dimensions when valid.
#[must_use]
pub(crate) fn decode_ppm_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if bytes.len() < 9 || bytes[0] != b'P' || bytes[1] != b'6' {
        return None;
    }
    let mut idx: usize = 2;
    let mut tokens: Vec<u32> = Vec::with_capacity(3);
    while tokens.len() < 3 && idx < bytes.len() {
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'#' {
            while idx < bytes.len() && bytes[idx] != b'\n' {
                idx += 1;
            }
            continue;
        }
        let start: usize = idx;
        while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() && bytes[idx] != b'#' {
            idx += 1;
        }
        let mut parsed: u32 = 0;
        if start == idx {
            return None;
        }
        for &digit in &bytes[start..idx] {
            if !digit.is_ascii_digit() {
                return None;
            }
            parsed = parsed
                .checked_mul(10)?
                .checked_add(u32::from(digit - b'0'))?;
        }
        tokens.push(parsed);
    }
    if tokens.len() != 3 || tokens[0] == 0 || tokens[1] == 0 || tokens[2] == 0 || tokens[2] > 255 {
        return None;
    }
    if idx >= bytes.len() || !bytes[idx].is_ascii_whitespace() {
        return None;
    }
    idx += 1;
    let width: u32 = tokens[0];
    let height: u32 = tokens[1];
    let pixel_count: usize = (width as usize).checked_mul(height as usize)?;
    let rgb_len: usize = pixel_count.checked_mul(3)?;
    if idx.checked_add(rgb_len)? > bytes.len() {
        return None;
    }
    let mut rgba: Vec<u8> = Vec::with_capacity(pixel_count * 4);
    let src: &[u8] = &bytes[idx..idx + rgb_len];
    for p in 0..pixel_count {
        let base: usize = p * 3;
        rgba.push(src[base]);
        rgba.push(src[base + 1]);
        rgba.push(src[base + 2]);
        rgba.push(255);
    }
    Some((width, height, rgba))
}

/// Bounds-clamps a [`VisionZoomRegion`] and integer `requested_scale` to a `(frame_w, frame_h)` frame without overflowing.
///
/// # Arguments
///
/// - `u32` - Source frame width in pixels.
/// - `u32` - Source frame height in pixels.
/// - `VisionZoomRegion` - Requested crop rectangle in source pixels.
/// - `u32` - Requested integer magnification factor (`1..=4`).
///
/// # Returns
///
/// - `Option<(VisionZoomRegion, u32)>` - Clamped `(region, effective_scale)` or `None` when the frame is empty.
#[must_use]
pub(crate) fn clamp_vision_zoom_region(
    frame_w: u32,
    frame_h: u32,
    region: VisionZoomRegion,
    requested_scale: u32,
) -> Option<(VisionZoomRegion, u32)> {
    if frame_w == 0 || frame_h == 0 {
        return None;
    }
    let clamped_x: u32 = region.get_x().min(frame_w - 1);
    let clamped_y: u32 = region.get_y().min(frame_h - 1);
    let avail_w: u32 = frame_w - clamped_x;
    let avail_h: u32 = frame_h - clamped_y;
    let clamped_w: u32 = if region.get_width() == 0 {
        avail_w
    } else {
        region.get_width().min(avail_w)
    };
    let clamped_h: u32 = if region.get_height() == 0 {
        avail_h
    } else {
        region.get_height().min(avail_h)
    };
    let mut scale: u32 = requested_scale.clamp(VISION_ZOOM_MIN_SCALE, VISION_ZOOM_MAX_SCALE);
    while scale > VISION_ZOOM_MIN_SCALE
        && (clamped_w.saturating_mul(scale) > VISION_ZOOM_MAX_OUTPUT_EDGE_PX
            || clamped_h.saturating_mul(scale) > VISION_ZOOM_MAX_OUTPUT_EDGE_PX)
    {
        scale -= 1;
    }
    Some((
        VisionZoomRegion::new(clamped_x, clamped_y, clamped_w, clamped_h),
        scale,
    ))
}

/// Crops and nearest-neighbor magnifies a straight-RGBA8 pixel buffer using bounds-clamped coordinates.
///
/// # Arguments
///
/// - `&[u8]` - Source straight-RGBA8 pixels (`frame_w * frame_h * 4` bytes).
/// - `u32` - Source frame width in pixels.
/// - `u32` - Source frame height in pixels.
/// - `VisionZoomRegion` - Requested crop rectangle in source pixels.
/// - `u32` - Requested integer magnification factor (`1..=4`).
///
/// # Returns
///
/// - `Option<VisionZoomResult>` - Magnified RGBA8 crop with reverse-mapping metadata, or `None` when input dimensions are invalid.
#[must_use]
pub(crate) fn crop_and_zoom_rgba(
    rgba: &[u8],
    frame_w: u32,
    frame_h: u32,
    region: VisionZoomRegion,
    requested_scale: u32,
) -> Option<VisionZoomResult> {
    let expected: usize = (frame_w as usize)
        .checked_mul(frame_h as usize)
        .and_then(|px: usize| px.checked_mul(4))?;
    if rgba.len() != expected {
        return None;
    }
    let (clamped, scale): (VisionZoomRegion, u32) =
        clamp_vision_zoom_region(frame_w, frame_h, region, requested_scale)?;
    let out_w: u32 = clamped.get_width().checked_mul(scale)?;
    let out_h: u32 = clamped.get_height().checked_mul(scale)?;
    let out_len: usize = (out_w as usize)
        .checked_mul(out_h as usize)
        .and_then(|px: usize| px.checked_mul(4))?;
    let mut out: Vec<u8> = vec![0_u8; out_len];
    let src_stride: usize = frame_w as usize;
    let dst_stride: usize = out_w as usize;
    let scale_usize: usize = scale as usize;
    let ox: usize = clamped.get_x() as usize;
    let oy: usize = clamped.get_y() as usize;
    for dy in 0..(out_h as usize) {
        let sy: usize = oy + (dy / scale_usize);
        for dx in 0..(out_w as usize) {
            let sx: usize = ox + (dx / scale_usize);
            let src_idx: usize = (sy * src_stride + sx) * 4;
            let dst_idx: usize = (dy * dst_stride + dx) * 4;
            out[dst_idx..dst_idx + 4].copy_from_slice(&rgba[src_idx..src_idx + 4]);
        }
    }
    let mut result: VisionZoomResult = VisionZoomResult::new(
        out,
        out_w,
        out_h,
        clamped.get_x(),
        clamped.get_y(),
        clamped.get_width(),
        clamped.get_height(),
    );
    let _: &mut VisionZoomResult = result.set_scale(scale);
    Some(result)
}

/// Downscales a straight-RGBA8 pixel buffer using bilinear filtering so its longest edge does not exceed `max_edge`.
///
/// # Arguments
///
/// - `&[u8]` - Source straight-RGBA8 pixel buffer (`src_w * src_h * 4` bytes).
/// - `u32` - Source width in pixels.
/// - `u32` - Source height in pixels.
/// - `u32` - Maximum allowed longest edge in pixels (`>= 1`).
///
/// # Returns
///
/// - `(u32, u32, Vec<u8>)` - Resized `(dst_w, dst_h, rgba_pixels)` tuple (returns empty pixels if source buffer is malformed).
#[must_use]
pub(crate) fn downscale_rgba_thumbnail(
    rgba: &[u8],
    src_w: u32,
    src_h: u32,
    max_edge: u32,
) -> (u32, u32, Vec<u8>) {
    let expected: Option<usize> = (src_w as usize)
        .checked_mul(src_h as usize)
        .and_then(|px: usize| px.checked_mul(4));
    if src_w == 0 || src_h == 0 || max_edge == 0 || expected != Some(rgba.len()) {
        return (0, 0, Vec::new());
    }
    let longest: u32 = src_w.max(src_h);
    if longest <= max_edge {
        return (src_w, src_h, rgba.to_vec());
    }
    let scale: f64 = f64::from(max_edge) / f64::from(longest);
    let dst_w: u32 = ((f64::from(src_w) * scale).round() as u32).max(1);
    let dst_h: u32 = ((f64::from(src_h) * scale).round() as u32).max(1);
    let mut out: Vec<u8> = vec![0; (dst_w as usize) * (dst_h as usize) * 4];
    let x_ratio: f64 = f64::from(src_w) / f64::from(dst_w);
    let y_ratio: f64 = f64::from(src_h) / f64::from(dst_h);
    for dy in 0..(dst_h as usize) {
        let sy_f: f64 = ((dy as f64) + 0.5) * y_ratio - 0.5;
        let sy0: usize = sy_f.floor().max(0.0) as usize;
        let sy1: usize = (sy0 + 1).min((src_h as usize) - 1);
        let wy: f64 = (sy_f - (sy0 as f64)).clamp(0.0, 1.0);
        for dx in 0..(dst_w as usize) {
            let sx_f: f64 = ((dx as f64) + 0.5) * x_ratio - 0.5;
            let sx0: usize = sx_f.floor().max(0.0) as usize;
            let sx1: usize = (sx0 + 1).min((src_w as usize) - 1);
            let wx: f64 = (sx_f - (sx0 as f64)).clamp(0.0, 1.0);
            let idx00: usize = (sy0 * (src_w as usize) + sx0) * 4;
            let idx10: usize = (sy0 * (src_w as usize) + sx1) * 4;
            let idx01: usize = (sy1 * (src_w as usize) + sx0) * 4;
            let idx11: usize = (sy1 * (src_w as usize) + sx1) * 4;
            let dst_idx: usize = (dy * (dst_w as usize) + dx) * 4;
            for ch in 0..4 {
                let top: f64 =
                    f64::from(rgba[idx00 + ch]) * (1.0 - wx) + f64::from(rgba[idx10 + ch]) * wx;
                let bot: f64 =
                    f64::from(rgba[idx01 + ch]) * (1.0 - wx) + f64::from(rgba[idx11 + ch]) * wx;
                let blended: f64 = top * (1.0 - wy) + bot * wy;
                out[dst_idx + ch] = blended.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    (dst_w, dst_h, out)
}

/// Mirrors a straight-RGBA8 pixel buffer horizontally left-to-right row by row.
///
/// # Arguments
///
/// - `&[u8]` - Source straight-RGBA8 pixel buffer (`width * height * 4` bytes).
/// - `u32` - Source image width in pixels.
/// - `u32` - Source image height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Horizontally mirrored straight-RGBA8 buffer (empty when source dimensions or length are invalid).
#[cfg(test)]
#[must_use]
pub(crate) fn flip_rgba_horizontal(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let w: usize = width as usize;
    let h: usize = height as usize;
    let expected: Option<usize> = w.checked_mul(h).and_then(|px: usize| px.checked_mul(4));
    if w == 0 || h == 0 || expected != Some(rgba.len()) {
        return Vec::new();
    }
    let mut out: Vec<u8> = vec![0; rgba.len()];
    let row_bytes: usize = w * 4;
    for y in 0..h {
        let row_off: usize = y * row_bytes;
        for x in 0..w {
            let src_idx: usize = row_off + x * 4;
            let dst_idx: usize = row_off + (w - 1 - x) * 4;
            out[dst_idx..dst_idx + 4].copy_from_slice(&rgba[src_idx..src_idx + 4]);
        }
    }
    out
}

/// Builds a validated [`LiveVisionFrame`] from raw encoded image bytes (`JPEG`/`PNG`/`WebP`/`BMP`) and optional RGBA8 preview data.
///
/// # Arguments
///
/// - `VisionCaptureSource` - Capture source (`Camera` or `Screen`).
/// - `Option<CameraFacing>` - Active camera facing when `source == Camera`, or `None` for screen frames.
/// - `&str` - Caller-provided MIME type hint (refined by header inspection when recognized).
/// - `Vec<u8>` - Raw encoded image bytes.
/// - `Option<(u32, u32, Vec<u8>)>` - Optional `(width, height, rgba_pixels)` preview buffer (automatically downscaled to `VISION_PREVIEW_MAX_EDGE_PX`).
/// - `u64` - Capture Unix epoch timestamp in seconds.
///
/// # Returns
///
/// - `Result<LiveVisionFrame, String>` - Validated live vision frame or diagnostic error.
pub(crate) fn build_live_vision_frame_from_encoded(
    source: VisionCaptureSource,
    facing: Option<CameraFacing>,
    mime_type: &str,
    encoded_bytes: Vec<u8>,
    rgba_preview: Option<(u32, u32, Vec<u8>)>,
    captured_at_epoch_secs: u64,
) -> Result<LiveVisionFrame, String> {
    if encoded_bytes.is_empty() || encoded_bytes.len() > VISION_MAX_FRAME_BYTES {
        return Err(ERR_VISION_EMPTY_OR_OVERSIZED.to_string());
    }
    let (resolved_mime, width, height): (String, u32, u32) =
        if let Some((hdr_mime, hdr_w, hdr_h)) = parse_vision_image_header(&encoded_bytes) {
            (hdr_mime, hdr_w, hdr_h)
        } else {
            (normalize_vision_mime(mime_type), 0, 0)
        };
    let effective_preview: Option<(u32, u32, Vec<u8>)> = rgba_preview
        .or_else(|| decode_bmp_rgba(&encoded_bytes).or_else(|| decode_ppm_rgba(&encoded_bytes)));
    let (prev_w, prev_h, prev_rgba): (u32, u32, Vec<u8>) =
        if let Some((pw, ph, pixels)) = effective_preview {
            downscale_rgba_thumbnail(&pixels, pw, ph, VISION_PREVIEW_MAX_EDGE_PX)
        } else {
            (0, 0, Vec::new())
        };
    let final_w: u32 = if width > 0 { width } else { prev_w };
    let final_h: u32 = if height > 0 { height } else { prev_h };
    let normalized_facing: Option<CameraFacing> = match source {
        VisionCaptureSource::Camera => Some(facing.unwrap_or(CameraFacing::Front)),
        VisionCaptureSource::Screen => None,
    };
    let mut frame: LiveVisionFrame = LiveVisionFrame::new(
        source,
        normalized_facing,
        final_w,
        final_h,
        resolved_mime,
        encoded_bytes,
    );
    let _: &mut LiveVisionFrame = frame
        .set_rgba_preview(prev_rgba)
        .set_preview_width(prev_w)
        .set_preview_height(prev_h)
        .set_captured_at_epoch_secs(captured_at_epoch_secs);
    Ok(frame)
}

/// Decodes a base64-encoded image string (or inline data URI) into a validated [`LiveVisionFrame`].
///
/// # Arguments
///
/// - `VisionCaptureSource` - Capture source (`Camera` or `Screen`).
/// - `Option<CameraFacing>` - Active camera facing when `source == Camera`.
/// - `&str` - MIME type hint (for example `"image/jpeg"`).
/// - `&str` - Base64-encoded image payload or `data:<mime>;base64,...` URI.
/// - `Option<(u32, u32, Vec<u8>)>` - Optional pre-decoded RGBA8 preview buffer.
/// - `u64` - Capture Unix epoch timestamp in seconds.
///
/// # Returns
///
/// - `Result<LiveVisionFrame, String>` - Validated live vision frame or diagnostic error.
#[cfg(test)]
pub(crate) fn build_live_vision_frame_from_base64(
    source: VisionCaptureSource,
    facing: Option<CameraFacing>,
    mime_type: &str,
    base64_payload: &str,
    rgba_preview: Option<(u32, u32, Vec<u8>)>,
    captured_at_epoch_secs: u64,
) -> Result<LiveVisionFrame, String> {
    let raw_bytes: Vec<u8> = decode_base64_standard(base64_payload)?;
    build_live_vision_frame_from_encoded(
        source,
        facing,
        mime_type,
        raw_bytes,
        rgba_preview,
        captured_at_epoch_secs,
    )
}

/// Classifies a camera hardware name and index into [`CameraFacing::Front`] or [`CameraFacing::Back`].
///
/// # Arguments
///
/// - `&str` - Hardware device name reported by the OS.
/// - `usize` - Zero-based device index in the enumerated camera list.
///
/// # Returns
///
/// - `CameraFacing` - Classified lens facing orientation.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn classify_camera_facing_from_name(name: &str, device_index: usize) -> CameraFacing {
    let lower: String = name.trim().to_ascii_lowercase();
    if FACING_BACK_KEYWORDS
        .iter()
        .any(|kw: &&str| lower.contains(*kw))
    {
        return CameraFacing::Back;
    }
    if FACING_FRONT_KEYWORDS
        .iter()
        .any(|kw: &&str| lower.contains(*kw))
    {
        return CameraFacing::Front;
    }
    if device_index == 0 {
        CameraFacing::Front
    } else {
        CameraFacing::Back
    }
}

/// Parses `system_profiler SPCameraDataType -json` stdout into [`CameraDeviceDescriptor`] records.
///
/// # Arguments
///
/// - `&str` - Raw JSON text produced by macOS `system_profiler SPCameraDataType -json`.
///
/// # Returns
///
/// - `Vec<CameraDeviceDescriptor>` - Enumerated camera descriptors with inferred facing orientations.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn parse_macos_system_profiler_cameras_json(
    json_text: &str,
) -> Vec<CameraDeviceDescriptor> {
    let Ok(root): Result<Value, Error> = from_str(json_text) else {
        return Vec::new();
    };
    let Some(items): Option<&Vec<Value>> = root
        .get(MACOS_SP_CAMERA_DATA_KEY)
        .and_then(|v: &Value| v.as_array())
    else {
        return Vec::new();
    };
    let mut devices: Vec<CameraDeviceDescriptor> = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let name: String = item
            .get(MACOS_SP_CAMERA_NAME_KEY)
            .and_then(|v: &Value| v.as_str())
            .map(|s: &str| s.trim().to_string())
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| format!("Camera {idx}"));
        let id: String = item
            .get(MACOS_SP_CAMERA_UID_KEY)
            .or_else(|| item.get(MACOS_SP_CAMERA_MODEL_KEY))
            .and_then(|v: &Value| v.as_str())
            .map(|s: &str| s.trim().to_string())
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| idx.to_string());
        let facing: CameraFacing = classify_camera_facing_from_name(&name, idx);
        devices.push(CameraDeviceDescriptor::new(id, name, facing));
    }
    devices
}

/// Parses `ffmpeg -f avfoundation -list_devices true -i ""` stderr output into physical camera descriptors.
///
/// # Arguments
///
/// - `&str` - Raw `ffmpeg` stderr text containing `AVFoundation video devices:`.
///
/// # Returns
///
/// - `Vec<CameraDeviceDescriptor>` - Enumerated AVFoundation camera descriptors (excluding `"Capture screen N"` pseudo-devices).
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn parse_ffmpeg_avfoundation_video_devices(
    stderr_text: &str,
) -> Vec<CameraDeviceDescriptor> {
    let mut in_video: bool = false;
    let mut devices: Vec<CameraDeviceDescriptor> = Vec::new();
    for line in stderr_text.lines() {
        if line.contains(FFMPEG_AVFOUNDATION_VIDEO_HEADER) {
            in_video = true;
            continue;
        }
        if line.contains(FFMPEG_AVFOUNDATION_AUDIO_HEADER) {
            break;
        }
        if !in_video {
            continue;
        }
        let Some(last_open): Option<usize> = line.rfind('[') else {
            continue;
        };
        let rest: &str = &line[last_open + 1..];
        let Some(close_rel): Option<usize> = rest.find(']') else {
            continue;
        };
        let idx_str: &str = rest[..close_rel].trim();
        if idx_str.is_empty() || !idx_str.chars().all(|ch: char| ch.is_ascii_digit()) {
            continue;
        }
        let dev_name: &str = rest[close_rel + 1..].trim();
        if dev_name.is_empty() {
            continue;
        }
        if dev_name
            .to_ascii_lowercase()
            .starts_with(FFMPEG_CAPTURE_SCREEN_PREFIX)
        {
            continue;
        }
        let facing: CameraFacing = classify_camera_facing_from_name(dev_name, devices.len());
        devices.push(CameraDeviceDescriptor::new(
            idx_str.to_string(),
            dev_name.to_string(),
            facing,
        ));
    }
    devices
}

/// Parses `ffmpeg -f dshow -list_devices true -i dummy` stderr output into Windows camera descriptors.
///
/// # Arguments
///
/// - `&str` - Raw `ffmpeg` DirectShow stderr output.
///
/// # Returns
///
/// - `Vec<CameraDeviceDescriptor>` - Enumerated DirectShow video camera descriptors.
#[cfg(any(test, target_os = "windows"))]
#[must_use]
pub(crate) fn parse_ffmpeg_dshow_video_devices(stderr_text: &str) -> Vec<CameraDeviceDescriptor> {
    let mut in_video: bool = false;
    let mut devices: Vec<CameraDeviceDescriptor> = Vec::new();
    for line in stderr_text.lines() {
        if line.contains(FFMPEG_DSHOW_VIDEO_HEADER) {
            in_video = true;
            continue;
        }
        if line.contains(FFMPEG_DSHOW_AUDIO_HEADER) {
            break;
        }
        if !in_video || line.contains(FFMPEG_DSHOW_ALT_NAME_MARKER) {
            continue;
        }
        let Some(first_q): Option<usize> = line.find('"') else {
            continue;
        };
        let after_first: &str = &line[first_q + 1..];
        let Some(second_q): Option<usize> = after_first.find('"') else {
            continue;
        };
        let dev_name: &str = after_first[..second_q].trim();
        if dev_name.is_empty() {
            continue;
        }
        let facing: CameraFacing = classify_camera_facing_from_name(dev_name, devices.len());
        devices.push(CameraDeviceDescriptor::new(
            dev_name.to_string(),
            dev_name.to_string(),
            facing,
        ));
    }
    devices
}

/// Resolves the camera device, horizontal mirror flag, and hardware-lens-switch flag for `desired` facing.
///
/// # Arguments
///
/// - `&[CameraDeviceDescriptor]` - Enumerated camera list.
/// - `CameraFacing` - Desired lens facing orientation.
///
/// # Returns
///
/// - `(Option<CameraDeviceDescriptor>, bool, bool)` - Selected device, `should_mirror_horizontal` (`true` for single-camera front mode), and `hardware_lens_switched` (`true` when distinct hardware cameras exist).
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn resolve_camera_capture_plan(
    devices: &[CameraDeviceDescriptor],
    desired: CameraFacing,
) -> (Option<CameraDeviceDescriptor>, bool, bool) {
    if devices.is_empty() {
        return (None, desired == CameraFacing::Front, false);
    }
    if devices.len() == 1 {
        return (
            Some(devices[0].clone()),
            desired == CameraFacing::Front,
            false,
        );
    }
    let exact_front: Option<usize> = devices
        .iter()
        .position(|dev: &CameraDeviceDescriptor| dev.get_facing() == CameraFacing::Front);
    let exact_back: Option<usize> = devices
        .iter()
        .position(|dev: &CameraDeviceDescriptor| dev.get_facing() == CameraFacing::Back);
    let chosen_idx: usize = match desired {
        CameraFacing::Front => match exact_front {
            Some(idx) => idx,
            None => {
                let back_idx: usize = exact_back.unwrap_or(0);
                if back_idx == 0 { 1 } else { 0 }
            }
        },
        CameraFacing::Back => match exact_back {
            Some(idx) => idx,
            None => {
                let front_idx: usize = exact_front.unwrap_or(0);
                if front_idx == 0 { 1 } else { 0 }
            }
        },
    };
    (Some(devices[chosen_idx].clone()), false, true)
}

/// Selects the best camera descriptor from `devices` matching `desired` facing, falling back cleanly when a single camera is present.
///
/// # Arguments
///
/// - `&[CameraDeviceDescriptor]` - Enumerated camera list.
/// - `CameraFacing` - Desired lens facing orientation.
///
/// # Returns
///
/// - `Option<CameraDeviceDescriptor>` - Selected camera descriptor when at least one camera is available.
#[cfg(test)]
#[must_use]
pub(crate) fn select_camera_for_facing(
    devices: &[CameraDeviceDescriptor],
    desired: CameraFacing,
) -> Option<CameraDeviceDescriptor> {
    resolve_camera_capture_plan(devices, desired).0
}

/// Formats an actionable diagnostic when macOS `screencapture` fails or produces an empty file.
///
/// # Arguments
///
/// - `&str` - Captured stderr output from `screencapture`.
/// - `bool` - `true` when the output file was missing or zero bytes.
///
/// # Returns
///
/// - `String` - Actionable error guiding the user to macOS Screen Recording permissions when applicable.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn format_macos_screen_capture_error(
    stderr_text: &str,
    file_missing_or_empty: bool,
) -> String {
    let trimmed: &str = stderr_text.trim();
    let lower: String = trimmed.to_ascii_lowercase();
    let looks_permission_denied: bool = file_missing_or_empty
        || MACOS_SCREENCAPTURE_DENIED_MARKERS
            .iter()
            .any(|marker: &&str| lower.contains(*marker));
    if looks_permission_denied {
        if trimmed.is_empty() {
            ERR_VISION_MACOS_SCREEN_RECORDING_PERMISSION.to_string()
        } else {
            format!("{ERR_VISION_MACOS_SCREEN_RECORDING_PERMISSION} ({trimmed})")
        }
    } else {
        format!("{ERR_VISION_SCREEN_CAPTURE_FAILED} ({trimmed})")
    }
}

/// Returns the `ffmpeg` scale video filter string for live camera capture, prepending `hflip` when `mirror_horizontal` is `true`.
///
/// # Arguments
///
/// - `bool` - When `true`, horizontally mirrors the captured camera frame.
///
/// # Returns
///
/// - `&'static str` - `ffmpeg` `-vf` filter specification.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn ffmpeg_camera_scale_filter(mirror_horizontal: bool) -> &'static str {
    if mirror_horizontal {
        ARG_FFMPEG_HFLIP_SCALE_FILTER_1280
    } else {
        ARG_FFMPEG_SCALE_FILTER_1280
    }
}

/// Resizes and optionally mirrors a macOS JPEG file in place via `sips`, applying a compact second pass if its byte size exceeds `max_bytes`.
///
/// # Arguments
///
/// - `&Path` - Path to the captured JPEG image on disk.
/// - `bool` - When `true`, horizontally mirrors the image via `sips -f horizontal`.
/// - `usize` - Target maximum byte budget before triggering the compact second pass.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) fn compact_macos_jpeg_for_vision(
    jpg_path: &Path,
    mirror_horizontal: bool,
    max_bytes: usize,
) {
    let mut cmd: Command = Command::new(BIN_SIPS);
    if mirror_horizontal {
        let _: &mut Command = cmd.arg("-f").arg(ARG_SIPS_HORIZONTAL);
    }
    let _: Result<Output, io::Error> = cmd
        .arg("-Z")
        .arg(VISION_MAX_DIM_ARG)
        .arg("-s")
        .arg(ARG_SIPS_FORMAT)
        .arg(ARG_SIPS_JPEG_FORMAT)
        .arg("-s")
        .arg(ARG_SIPS_FORMAT_OPTIONS)
        .arg(ARG_SIPS_JPEG_QUALITY_STD)
        .arg(jpg_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let size_after_std: usize = fs::metadata(jpg_path)
        .map(|meta: Metadata| meta.len() as usize)
        .unwrap_or(0);
    if size_after_std > max_bytes {
        let _: Result<Output, io::Error> = Command::new(BIN_SIPS)
            .arg("-Z")
            .arg(VISION_COMPACT_DIM_ARG)
            .arg("-s")
            .arg(ARG_SIPS_FORMAT)
            .arg(ARG_SIPS_JPEG_FORMAT)
            .arg("-s")
            .arg(ARG_SIPS_FORMAT_OPTIONS)
            .arg(ARG_SIPS_JPEG_QUALITY_COMPACT)
            .arg(jpg_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
    }
}

/// Allocates a unique temporary file path inside the OS temp directory for native capture commands.
///
/// # Arguments
///
/// - `&str` - File extension without leading dot (for example `"jpg"` or `"bmp"`).
///
/// # Returns
///
/// - `PathBuf` - Unique temporary file path ready for capture output.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
fn allocate_vision_temp_path(ext: &str) -> PathBuf {
    let seq: u64 = VISION_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|dur: Duration| dur.as_nanos())
        .unwrap_or(0);
    let filename: String = format!("{VISION_TMP_FILE_PREFIX}-{nanos}-{seq}.{ext}");
    env::temp_dir().join(filename)
}

/// Removes temporary capture files best-effort without propagating cleanup errors.
///
/// # Arguments
///
/// - `&[&Path]` - Temporary file paths to delete.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn cleanup_vision_temp_files(paths: &[&Path]) {
    for path in paths.iter() {
        let _: Result<(), io::Error> = fs::remove_file(path);
    }
}

/// Resolves an executable `ffmpeg` binary path on the host system.
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved `ffmpeg` path when available.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
fn resolve_ffmpeg_binary() -> Option<PathBuf> {
    let probe: Result<Output, io::Error> = Command::new(BIN_FFMPEG)
        .arg(ARG_FFMPEG_VERSION)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .output();
    if let Ok(out) = probe
        && out.status.success()
    {
        return Some(PathBuf::from(BIN_FFMPEG));
    }
    #[cfg(target_os = "macos")]
    {
        for candidate in [MACOS_HOMEBREW_FFMPEG_PATH, MACOS_USR_LOCAL_FFMPEG_PATH].iter() {
            let path: PathBuf = PathBuf::from(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// Generates an optional downscaled RGBA8 preview tuple from a captured image file using `sips` (macOS) or `ffmpeg`.
///
/// # Arguments
///
/// - `&Path` - Source captured JPEG/PNG image file path.
///
/// # Returns
///
/// - `Option<(u32, u32, Vec<u8>)>` - Decoded RGBA8 preview thumbnail when conversion succeeds.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
fn generate_rgba_preview_from_file(image_path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let bmp_path: PathBuf = allocate_vision_temp_path(VISION_EXT_BMP);
    let mut converted: bool = false;
    #[cfg(target_os = "macos")]
    {
        let sips_out: Result<Output, io::Error> = Command::new(BIN_SIPS)
            .arg("-Z")
            .arg(VISION_PREVIEW_DIM_ARG)
            .arg("-s")
            .arg(ARG_SIPS_FORMAT)
            .arg(VISION_EXT_BMP)
            .arg(image_path)
            .arg(ARG_SIPS_OUT)
            .arg(&bmp_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
        if let Ok(out) = sips_out
            && out.status.success()
            && bmp_path.is_file()
        {
            converted = true;
        }
    }
    if !converted && let Some(ffmpeg_bin) = resolve_ffmpeg_binary() {
        let ff_out: Result<Output, io::Error> = Command::new(ffmpeg_bin)
            .arg(ARG_FFMPEG_LOGLEVEL)
            .arg(ARG_FFMPEG_ERROR)
            .arg("-y")
            .arg("-i")
            .arg(image_path)
            .arg(ARG_FFMPEG_VF)
            .arg(ARG_FFMPEG_SCALE_FILTER_240)
            .arg(ARG_FFMPEG_FRAMES_V)
            .arg("1")
            .arg(&bmp_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
        if let Ok(out) = ff_out
            && out.status.success()
            && bmp_path.is_file()
        {
            converted = true;
        }
    }
    let decoded: Option<(u32, u32, Vec<u8>)> = if converted {
        fs::read(&bmp_path)
            .ok()
            .and_then(|raw: Vec<u8>| decode_bmp_rgba(&raw))
    } else {
        None
    };
    cleanup_vision_temp_files(&[bmp_path.as_path()]);
    decoded
}

/// Enumerates physical camera devices available on the active host OS with inferred front/back lens facing.
///
/// # Returns
///
/// - `Vec<CameraDeviceDescriptor>` - Ordered list of detected cameras (empty when none are found or on WebAssembly).
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn enumerate_camera_devices() -> Vec<CameraDeviceDescriptor> {
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        if let Some(ffmpeg_bin) = resolve_ffmpeg_binary()
            && let Ok(out) = Command::new(ffmpeg_bin)
                .arg("-f")
                .arg(ARG_FFMPEG_AVFOUNDATION)
                .arg(ARG_FFMPEG_LIST_DEVICES)
                .arg(ARG_FFMPEG_TRUE)
                .arg("-i")
                .arg("")
                .stdin(Stdio::null())
                .output()
        {
            let stderr_text: String = String::from_utf8_lossy(&out.stderr).to_string();
            let parsed: Vec<CameraDeviceDescriptor> =
                parse_ffmpeg_avfoundation_video_devices(&stderr_text);
            if !parsed.is_empty() {
                return parsed;
            }
        }
        if let Ok(out) = Command::new(BIN_SYSTEM_PROFILER)
            .arg(ARG_SP_CAMERA_DATA_TYPE)
            .arg(ARG_JSON_FLAG)
            .stdin(Stdio::null())
            .output()
            && out.status.success()
        {
            let stdout_text: String = String::from_utf8_lossy(&out.stdout).to_string();
            return parse_macos_system_profiler_cameras_json(&stdout_text);
        }
        Vec::new()
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
    {
        let mut nodes: Vec<(u32, String)> = Vec::new();
        if let Ok(entries) = fs::read_dir(LINUX_DEV_DIR) {
            for entry in entries.flatten() {
                let name: String = entry.file_name().to_string_lossy().to_string();
                if let Some(suffix) = name.strip_prefix(LINUX_VIDEO_DEV_PREFIX)
                    && let Ok(num) = suffix.parse::<u32>()
                {
                    nodes.push((num, name));
                }
            }
        }
        nodes.sort_by_key(|item: &(u32, String)| item.0);
        let mut devices: Vec<CameraDeviceDescriptor> = Vec::with_capacity(nodes.len());
        for (idx, (_, dev_file)) in nodes.into_iter().enumerate() {
            let dev_path: String = format!("{LINUX_DEV_DIR}/{dev_file}");
            let sys_name_path: PathBuf = Path::new(LINUX_SYS_V4L_DIR)
                .join(&dev_file)
                .join(LINUX_SYS_NAME_FILE);
            let label: String = fs::read_to_string(sys_name_path)
                .ok()
                .map(|raw: String| raw.trim().to_string())
                .filter(|s: &String| !s.is_empty())
                .unwrap_or_else(|| dev_path.clone());
            let facing: CameraFacing = classify_camera_facing_from_name(&label, idx);
            devices.push(CameraDeviceDescriptor::new(dev_path, label, facing));
        }
        devices
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        if let Some(ffmpeg_bin) = resolve_ffmpeg_binary()
            && let Ok(out) = Command::new(ffmpeg_bin)
                .arg("-f")
                .arg(ARG_FFMPEG_DSHOW)
                .arg(ARG_FFMPEG_LIST_DEVICES)
                .arg(ARG_FFMPEG_TRUE)
                .arg("-i")
                .arg(ARG_FFMPEG_DUMMY)
                .stdin(Stdio::null())
                .output()
        {
            let stderr_text: String = String::from_utf8_lossy(&out.stderr).to_string();
            return parse_ffmpeg_dshow_video_devices(&stderr_text);
        }
        Vec::new()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Vec::new()
    }
}

/// Captures a live desktop screen frame using the native OS backend, resized for multimodal LLM vision with an RGBA8 preview thumbnail.
///
/// # Returns
///
/// - `Result<LiveVisionFrame, String>` - Captured live screen frame or diagnostic error.
pub(crate) fn capture_live_screen_frame() -> Result<LiveVisionFrame, String> {
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        let jpg_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
        let cap_out: Result<Output, io::Error> = Command::new(BIN_SCREENCAPTURE)
            .arg("-x")
            .arg("-t")
            .arg(VISION_EXT_JPG)
            .arg(&jpg_path)
            .stdin(Stdio::null())
            .output();
        let (captured_ok, stderr_text, file_missing_or_empty): (bool, String, bool) = match cap_out
        {
            Ok(out) => {
                let err_s: String = String::from_utf8_lossy(&out.stderr).to_string();
                let non_empty: bool = fs::metadata(&jpg_path)
                    .map(|meta: Metadata| meta.len() > 0)
                    .unwrap_or(false);
                (out.status.success() && non_empty, err_s, !non_empty)
            }
            Err(err) => (false, err.to_string(), true),
        };
        if !captured_ok {
            cleanup_vision_temp_files(&[jpg_path.as_path()]);
            return Err(format_macos_screen_capture_error(
                &stderr_text,
                file_missing_or_empty,
            ));
        }
        compact_macos_jpeg_for_vision(&jpg_path, false, VISION_TARGET_MAX_LLM_BYTES);
        let preview: Option<(u32, u32, Vec<u8>)> = generate_rgba_preview_from_file(&jpg_path);
        let read_res: Result<Vec<u8>, io::Error> = fs::read(&jpg_path);
        cleanup_vision_temp_files(&[jpg_path.as_path()]);
        let bytes: Vec<u8> = read_res.map_err(|_| ERR_VISION_SCREEN_CAPTURE_FAILED.to_string())?;
        if bytes.is_empty() {
            return Err(format_macos_screen_capture_error("", true));
        }
        build_live_vision_frame_from_encoded(
            VisionCaptureSource::Screen,
            None,
            VISION_MIME_JPEG,
            bytes,
            preview,
            current_vision_epoch_secs(),
        )
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
    {
        let jpg_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
        let mut captured: bool = false;
        if let Ok(out) = Command::new(BIN_GRIM)
            .arg("-t")
            .arg(ARG_GRIM_JPEG)
            .arg(&jpg_path)
            .stdin(Stdio::null())
            .output()
            && out.status.success()
            && jpg_path.is_file()
        {
            captured = true;
        }
        if !captured
            && let Ok(out) = Command::new(BIN_GNOME_SCREENSHOT)
                .arg("-f")
                .arg(&jpg_path)
                .stdin(Stdio::null())
                .output()
            && out.status.success()
            && jpg_path.is_file()
        {
            captured = true;
        }
        if !captured
            && let Ok(out) = Command::new(BIN_SCROT)
                .arg(&jpg_path)
                .stdin(Stdio::null())
                .output()
            && out.status.success()
            && jpg_path.is_file()
        {
            captured = true;
        }
        if !captured && let Some(ffmpeg_bin) = resolve_ffmpeg_binary() {
            let display: String =
                env::var(ENV_DISPLAY).unwrap_or_else(|_| DEFAULT_X11_DISPLAY.to_string());
            if let Ok(out) = Command::new(ffmpeg_bin)
                .arg(ARG_FFMPEG_LOGLEVEL)
                .arg(ARG_FFMPEG_ERROR)
                .arg("-y")
                .arg("-f")
                .arg(ARG_FFMPEG_X11GRAB)
                .arg("-i")
                .arg(display)
                .arg(ARG_FFMPEG_VF)
                .arg(ARG_FFMPEG_SCALE_FILTER_1280)
                .arg(ARG_FFMPEG_FRAMES_V)
                .arg("1")
                .arg(ARG_FFMPEG_QV)
                .arg("4")
                .arg(&jpg_path)
                .stdin(Stdio::null())
                .output()
                && out.status.success()
                && jpg_path.is_file()
            {
                captured = true;
            }
        }
        if !captured {
            cleanup_vision_temp_files(&[jpg_path.as_path()]);
            return Err(ERR_VISION_SCREEN_CAPTURE_FAILED.to_string());
        }
        let linux_size: usize = fs::metadata(&jpg_path)
            .map(|meta: Metadata| meta.len() as usize)
            .unwrap_or(0);
        if linux_size > VISION_TARGET_MAX_LLM_BYTES
            && let Some(ffmpeg_bin) = resolve_ffmpeg_binary()
        {
            let compact_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
            if let Ok(out) = Command::new(ffmpeg_bin)
                .arg(ARG_FFMPEG_LOGLEVEL)
                .arg(ARG_FFMPEG_ERROR)
                .arg("-y")
                .arg("-i")
                .arg(&jpg_path)
                .arg(ARG_FFMPEG_VF)
                .arg(ARG_FFMPEG_SCALE_FILTER_960)
                .arg(ARG_FFMPEG_FRAMES_V)
                .arg("1")
                .arg(ARG_FFMPEG_QV)
                .arg("6")
                .arg(&compact_path)
                .stdin(Stdio::null())
                .output()
                && out.status.success()
                && compact_path.is_file()
            {
                let _: Result<(), io::Error> = fs::rename(&compact_path, &jpg_path);
            }
            cleanup_vision_temp_files(&[compact_path.as_path()]);
        }
        let preview: Option<(u32, u32, Vec<u8>)> = generate_rgba_preview_from_file(&jpg_path);
        let read_res: Result<Vec<u8>, io::Error> = fs::read(&jpg_path);
        cleanup_vision_temp_files(&[jpg_path.as_path()]);
        let bytes: Vec<u8> = read_res.map_err(|_| ERR_VISION_SCREEN_CAPTURE_FAILED.to_string())?;
        build_live_vision_frame_from_encoded(
            VisionCaptureSource::Screen,
            None,
            VISION_MIME_JPEG,
            bytes,
            preview,
            current_vision_epoch_secs(),
        )
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        let jpg_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
        let bmp_path: PathBuf = allocate_vision_temp_path(VISION_EXT_BMP);
        let ps_out: Result<Output, io::Error> = Command::new(BIN_POWERSHELL)
            .arg(VISION_ARG_PS_NO_PROFILE)
            .arg(VISION_ARG_PS_NON_INTERACTIVE)
            .arg(VISION_ARG_PS_COMMAND)
            .arg(WINDOWS_PS_SCREEN_CAPTURE_SCRIPT)
            .env(ENV_VISION_OUT_JPG, &jpg_path)
            .env(ENV_VISION_OUT_BMP, &bmp_path)
            .stdin(Stdio::null())
            .output();
        let captured_ok: bool = match ps_out {
            Ok(out) => out.status.success() && jpg_path.is_file(),
            Err(_) => false,
        };
        if !captured_ok {
            cleanup_vision_temp_files(&[jpg_path.as_path(), bmp_path.as_path()]);
            return Err(ERR_VISION_SCREEN_CAPTURE_FAILED.to_string());
        }
        let preview: Option<(u32, u32, Vec<u8>)> = fs::read(&bmp_path)
            .ok()
            .and_then(|raw: Vec<u8>| decode_bmp_rgba(&raw))
            .or_else(|| generate_rgba_preview_from_file(&jpg_path));
        let read_res: Result<Vec<u8>, io::Error> = fs::read(&jpg_path);
        cleanup_vision_temp_files(&[jpg_path.as_path(), bmp_path.as_path()]);
        let bytes: Vec<u8> = read_res.map_err(|_| ERR_VISION_SCREEN_CAPTURE_FAILED.to_string())?;
        build_live_vision_frame_from_encoded(
            VisionCaptureSource::Screen,
            None,
            VISION_MIME_JPEG,
            bytes,
            preview,
            current_vision_epoch_secs(),
        )
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Err(ERR_VISION_WASM_UNSUPPORTED.to_string())
    }
}

/// Attempts a single macOS AVFoundation camera frame capture via `ffmpeg` with explicit format/framerate arguments.
///
/// # Arguments
///
/// - `&Path` - Resolved `ffmpeg` executable path.
/// - `&str` - AVFoundation input selector (for example `"0:none"`).
/// - `Option<&str>` - Optional forced pixel format (`"uyvy422"` or `"nv12"`).
/// - `bool` - When `true`, passes explicit `-framerate 30 -video_size 1280x720`.
/// - `bool` - When `true`, horizontally mirrors the captured frame (`hflip`).
/// - `&Path` - Destination JPEG output path.
///
/// # Returns
///
/// - `bool` - `true` when `ffmpeg` exited cleanly and wrote a non-empty JPEG file.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
#[must_use]
fn try_macos_ffmpeg_camera_capture(
    ffmpeg_bin: &Path,
    input_spec: &str,
    pixel_format: Option<&str>,
    specify_hd_rate: bool,
    mirror_horizontal: bool,
    jpg_path: &Path,
) -> bool {
    let mut cmd: Command = Command::new(ffmpeg_bin);
    let _: &mut Command = cmd
        .arg(ARG_FFMPEG_LOGLEVEL)
        .arg(ARG_FFMPEG_ERROR)
        .arg("-y")
        .arg("-f")
        .arg(ARG_FFMPEG_AVFOUNDATION);
    if specify_hd_rate {
        let _: &mut Command = cmd
            .arg(ARG_FFMPEG_FRAMERATE)
            .arg("30")
            .arg(ARG_FFMPEG_VIDEO_SIZE)
            .arg(ARG_FFMPEG_DEFAULT_SIZE);
    }
    if let Some(pix_fmt) = pixel_format {
        let _: &mut Command = cmd.arg(ARG_FFMPEG_PIXEL_FORMAT).arg(pix_fmt);
    }
    let scale_filter: &str = ffmpeg_camera_scale_filter(mirror_horizontal);
    let out_res: Result<Output, io::Error> = cmd
        .arg("-i")
        .arg(input_spec)
        .arg(ARG_FFMPEG_VF)
        .arg(scale_filter)
        .arg(ARG_FFMPEG_FRAMES_V)
        .arg("1")
        .arg(ARG_FFMPEG_QV)
        .arg("4")
        .arg(jpg_path)
        .stdin(Stdio::null())
        .output();
    if let Ok(out) = out_res
        && out.status.success()
        && let Ok(meta) = fs::metadata(jpg_path)
    {
        return meta.len() > 0;
    }
    false
}

/// Captures a live camera frame for `facing` using the native OS backend (`AVFoundation`, `V4L2`, or `DirectShow`).
///
/// # Arguments
///
/// - `CameraFacing` - Desired front or back lens orientation.
///
/// # Returns
///
/// - `Result<LiveVisionFrame, String>` - Captured live camera frame or diagnostic error.
pub(crate) fn capture_live_camera_frame(facing: CameraFacing) -> Result<LiveVisionFrame, String> {
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        let devices: Vec<CameraDeviceDescriptor> = enumerate_camera_devices();
        let (selected_opt, should_mirror, hardware_lens_switched): (
            Option<CameraDeviceDescriptor>,
            bool,
            bool,
        ) = resolve_camera_capture_plan(&devices, facing);
        let selected: CameraDeviceDescriptor = selected_opt.unwrap_or_else(|| {
            CameraDeviceDescriptor::new(
                "0".to_string(),
                DEFAULT_CAMERA_FALLBACK_NAME.to_string(),
                facing,
            )
        });
        let jpg_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
        let mut captured: bool = false;
        if let Some(ffmpeg_bin) = resolve_ffmpeg_binary() {
            let device_idx: &str = if selected
                .get_id()
                .chars()
                .all(|ch: char| ch.is_ascii_digit())
                && !selected.get_id().is_empty()
            {
                selected.get_id().as_str()
            } else {
                "0"
            };
            let input_spec: String = format!("{device_idx}:{ARG_FFMPEG_AUDIO_NONE}");
            let attempts: [(Option<&str>, bool); 4] = [
                (None, true),
                (Some(ARG_FFMPEG_UYVY422), true),
                (Some(ARG_FFMPEG_NV12), true),
                (None, false),
            ];
            for (pix_fmt, hd_rate) in attempts {
                if try_macos_ffmpeg_camera_capture(
                    &ffmpeg_bin,
                    &input_spec,
                    pix_fmt,
                    hd_rate,
                    should_mirror,
                    &jpg_path,
                ) {
                    captured = true;
                    break;
                }
            }
        }
        if !captured {
            let mut snap_cmd: Command = Command::new(BIN_IMAGESNAP);
            let _: &mut Command = snap_cmd.arg("-w").arg("0.5");
            if !selected.get_name().is_empty()
                && selected.get_name().as_str() != DEFAULT_CAMERA_FALLBACK_NAME
            {
                let _: &mut Command = snap_cmd.arg("-d").arg(selected.get_name());
            }
            if let Ok(out) = snap_cmd.arg(&jpg_path).stdin(Stdio::null()).output()
                && out.status.success()
                && jpg_path.is_file()
            {
                compact_macos_jpeg_for_vision(
                    &jpg_path,
                    should_mirror,
                    VISION_TARGET_MAX_LLM_BYTES,
                );
                captured = true;
            }
        }
        if !captured {
            cleanup_vision_temp_files(&[jpg_path.as_path()]);
            return Err(ERR_VISION_CAMERA_CAPTURE_FAILED.to_string());
        }
        let preview: Option<(u32, u32, Vec<u8>)> = generate_rgba_preview_from_file(&jpg_path);
        let read_res: Result<Vec<u8>, io::Error> = fs::read(&jpg_path);
        cleanup_vision_temp_files(&[jpg_path.as_path()]);
        let bytes: Vec<u8> = read_res.map_err(|_| ERR_VISION_CAMERA_CAPTURE_FAILED.to_string())?;
        let mut frame: LiveVisionFrame = build_live_vision_frame_from_encoded(
            VisionCaptureSource::Camera,
            Some(facing),
            VISION_MIME_JPEG,
            bytes,
            preview,
            current_vision_epoch_secs(),
        )?;
        let _: &mut LiveVisionFrame = frame
            .set_mirrored(should_mirror)
            .set_hardware_lens_switched(hardware_lens_switched);
        Ok(frame)
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
    {
        let devices: Vec<CameraDeviceDescriptor> = enumerate_camera_devices();
        let (selected_opt, should_mirror, hardware_lens_switched): (
            Option<CameraDeviceDescriptor>,
            bool,
            bool,
        ) = resolve_camera_capture_plan(&devices, facing);
        let selected: CameraDeviceDescriptor = selected_opt.unwrap_or_else(|| {
            CameraDeviceDescriptor::new(
                format!("{LINUX_DEV_DIR}/{LINUX_VIDEO_DEV_PREFIX}0"),
                DEFAULT_CAMERA_FALLBACK_NAME.to_string(),
                facing,
            )
        });
        let jpg_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
        let mut captured: bool = false;
        let scale_filter: &str = if should_mirror {
            ARG_FFMPEG_HFLIP_SCALE_FILTER_1280
        } else {
            ARG_FFMPEG_SCALE_FILTER_1280
        };
        if let Some(ffmpeg_bin) = resolve_ffmpeg_binary()
            && let Ok(out) = Command::new(ffmpeg_bin)
                .arg(ARG_FFMPEG_LOGLEVEL)
                .arg(ARG_FFMPEG_ERROR)
                .arg("-y")
                .arg("-f")
                .arg(ARG_FFMPEG_V4L2)
                .arg("-i")
                .arg(selected.get_id())
                .arg(ARG_FFMPEG_VF)
                .arg(scale_filter)
                .arg(ARG_FFMPEG_FRAMES_V)
                .arg("1")
                .arg(ARG_FFMPEG_QV)
                .arg("4")
                .arg(&jpg_path)
                .stdin(Stdio::null())
                .output()
            && out.status.success()
            && jpg_path.is_file()
        {
            captured = true;
        }
        if !captured
            && let Ok(out) = Command::new(BIN_FSWEBCAM)
                .arg("-d")
                .arg(selected.get_id())
                .arg(ARG_FSWEBCAM_NO_BANNER)
                .arg(&jpg_path)
                .stdin(Stdio::null())
                .output()
            && out.status.success()
            && jpg_path.is_file()
        {
            captured = true;
        }
        if !captured {
            cleanup_vision_temp_files(&[jpg_path.as_path()]);
            return Err(ERR_VISION_CAMERA_CAPTURE_FAILED.to_string());
        }
        let preview: Option<(u32, u32, Vec<u8>)> = generate_rgba_preview_from_file(&jpg_path);
        let read_res: Result<Vec<u8>, io::Error> = fs::read(&jpg_path);
        cleanup_vision_temp_files(&[jpg_path.as_path()]);
        let bytes: Vec<u8> = read_res.map_err(|_| ERR_VISION_CAMERA_CAPTURE_FAILED.to_string())?;
        let mut frame: LiveVisionFrame = build_live_vision_frame_from_encoded(
            VisionCaptureSource::Camera,
            Some(facing),
            VISION_MIME_JPEG,
            bytes,
            preview,
            current_vision_epoch_secs(),
        )?;
        let _: &mut LiveVisionFrame = frame
            .set_mirrored(should_mirror)
            .set_hardware_lens_switched(hardware_lens_switched);
        Ok(frame)
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        let devices: Vec<CameraDeviceDescriptor> = enumerate_camera_devices();
        let (selected_opt, should_mirror, hardware_lens_switched): (
            Option<CameraDeviceDescriptor>,
            bool,
            bool,
        ) = resolve_camera_capture_plan(&devices, facing);
        let Some(selected): Option<CameraDeviceDescriptor> = selected_opt else {
            return Err(ERR_VISION_CAMERA_CAPTURE_FAILED.to_string());
        };
        let Some(ffmpeg_bin): Option<PathBuf> = resolve_ffmpeg_binary() else {
            return Err(ERR_VISION_CAMERA_CAPTURE_FAILED.to_string());
        };
        let jpg_path: PathBuf = allocate_vision_temp_path(VISION_EXT_JPG);
        let input_spec: String = format!("{ARG_FFMPEG_VIDEO_PREFIX}{}", selected.get_id());
        let scale_filter: &str = if should_mirror {
            ARG_FFMPEG_HFLIP_SCALE_FILTER_1280
        } else {
            ARG_FFMPEG_SCALE_FILTER_1280
        };
        let captured: bool = Command::new(ffmpeg_bin)
            .arg(ARG_FFMPEG_LOGLEVEL)
            .arg(ARG_FFMPEG_ERROR)
            .arg("-y")
            .arg("-f")
            .arg(ARG_FFMPEG_DSHOW)
            .arg("-i")
            .arg(input_spec)
            .arg(ARG_FFMPEG_VF)
            .arg(scale_filter)
            .arg(ARG_FFMPEG_FRAMES_V)
            .arg("1")
            .arg(ARG_FFMPEG_QV)
            .arg("4")
            .arg(&jpg_path)
            .stdin(Stdio::null())
            .output()
            .map(|out: Output| out.status.success() && jpg_path.is_file())
            .unwrap_or(false);
        if !captured {
            cleanup_vision_temp_files(&[jpg_path.as_path()]);
            return Err(ERR_VISION_CAMERA_CAPTURE_FAILED.to_string());
        }
        let preview: Option<(u32, u32, Vec<u8>)> = generate_rgba_preview_from_file(&jpg_path);
        let read_res: Result<Vec<u8>, io::Error> = fs::read(&jpg_path);
        cleanup_vision_temp_files(&[jpg_path.as_path()]);
        let bytes: Vec<u8> = read_res.map_err(|_| ERR_VISION_CAMERA_CAPTURE_FAILED.to_string())?;
        let mut frame: LiveVisionFrame = build_live_vision_frame_from_encoded(
            VisionCaptureSource::Camera,
            Some(facing),
            VISION_MIME_JPEG,
            bytes,
            preview,
            current_vision_epoch_secs(),
        )?;
        let _: &mut LiveVisionFrame = frame
            .set_mirrored(should_mirror)
            .set_hardware_lens_switched(hardware_lens_switched);
        Ok(frame)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: CameraFacing = facing;
        Err(ERR_VISION_WASM_UNSUPPORTED.to_string())
    }
}

/// Returns `true` when `tool_name` is one of the built-in live vision AI tools.
///
/// # Arguments
///
/// - `&str` - Tool identifier string.
///
/// # Returns
///
/// - `bool` - `true` for `capture_camera_frame`, `flip_camera`, or `capture_screen_frame`.
#[must_use]
pub(crate) fn is_vision_tool_name(tool_name: &str) -> bool {
    tool_name == TOOL_CAPTURE_CAMERA_FRAME
        || tool_name == TOOL_FLIP_CAMERA
        || tool_name == TOOL_CAPTURE_SCREEN_FRAME
}

/// Builds OpenAI-compatible JSON function tool schemas for `capture_camera_frame`, `flip_camera`, and `capture_screen_frame`.
///
/// # Returns
///
/// - `Vec<Value>` - Ordered JSON tool definitions for multimodal live vision control.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_vision_tool_schemas() -> Vec<Value> {
    let facing_prop: Value = vision_json_obj(vec![
        (VKEY_TYPE, Value::String(VVAL_STRING.to_string())),
        (
            VKEY_DESCRIPTION,
            Value::String(PARAM_DESC_CAMERA_FACING.to_string()),
        ),
        (
            VKEY_ENUM,
            Value::Array(vec![
                Value::String(CAMERA_FACING_FRONT_STR.to_string()),
                Value::String(CAMERA_FACING_BACK_STR.to_string()),
            ]),
        ),
    ]);
    let camera_schema: Value = vision_json_obj(vec![
        (VKEY_TYPE, Value::String(VVAL_FUNCTION.to_string())),
        (
            VKEY_FUNCTION,
            vision_json_obj(vec![
                (
                    VKEY_NAME,
                    Value::String(TOOL_CAPTURE_CAMERA_FRAME.to_string()),
                ),
                (
                    VKEY_DESCRIPTION,
                    Value::String(TOOL_DESC_CAPTURE_CAMERA_FRAME.to_string()),
                ),
                (
                    VKEY_PARAMETERS,
                    vision_json_obj(vec![
                        (VKEY_TYPE, Value::String(VVAL_OBJECT.to_string())),
                        (
                            VKEY_PROPERTIES,
                            vision_json_obj(vec![(VKEY_FACING, facing_prop.clone())]),
                        ),
                    ]),
                ),
            ]),
        ),
    ]);
    let flip_schema: Value = vision_json_obj(vec![
        (VKEY_TYPE, Value::String(VVAL_FUNCTION.to_string())),
        (
            VKEY_FUNCTION,
            vision_json_obj(vec![
                (VKEY_NAME, Value::String(TOOL_FLIP_CAMERA.to_string())),
                (
                    VKEY_DESCRIPTION,
                    Value::String(TOOL_DESC_FLIP_CAMERA.to_string()),
                ),
                (
                    VKEY_PARAMETERS,
                    vision_json_obj(vec![
                        (VKEY_TYPE, Value::String(VVAL_OBJECT.to_string())),
                        (
                            VKEY_PROPERTIES,
                            vision_json_obj(vec![(VKEY_FACING, facing_prop)]),
                        ),
                    ]),
                ),
            ]),
        ),
    ]);
    let screen_schema: Value = vision_json_obj(vec![
        (VKEY_TYPE, Value::String(VVAL_FUNCTION.to_string())),
        (
            VKEY_FUNCTION,
            vision_json_obj(vec![
                (
                    VKEY_NAME,
                    Value::String(TOOL_CAPTURE_SCREEN_FRAME.to_string()),
                ),
                (
                    VKEY_DESCRIPTION,
                    Value::String(TOOL_DESC_CAPTURE_SCREEN_FRAME.to_string()),
                ),
                (
                    VKEY_PARAMETERS,
                    vision_json_obj(vec![
                        (VKEY_TYPE, Value::String(VVAL_OBJECT.to_string())),
                        (VKEY_PROPERTIES, vision_json_obj(Vec::new())),
                    ]),
                ),
            ]),
        ),
    ]);
    vec![camera_schema, flip_schema, screen_schema]
}

/// Serializes a structured JSON error payload for vision tools (flagging consent denials explicitly).
///
/// # Arguments
///
/// - `&str` - Human-readable error or consent guidance message.
/// - `bool` - `true` when blocked by user consent guard.
///
/// # Returns
///
/// - `String` - Compact JSON object string.
#[must_use]
fn format_vision_tool_error_json(message: &str, consent_required: bool) -> String {
    let payload: Value = vision_json_obj(vec![
        (VKEY_OK, Value::Bool(false)),
        (VKEY_ERROR, Value::String(message.to_string())),
        (VKEY_CONSENT_REQUIRED, Value::Bool(consent_required)),
    ]);
    to_string(&payload).unwrap_or_else(|_| "{}".to_string())
}

/// Executes a vision AI tool (`capture_camera_frame`, `flip_camera`, `capture_screen_frame`) enforcing strict user consent and returning multimodal image attachments when captured.
///
/// # Arguments
///
/// - `&str` - Vision tool name.
/// - `&Value` - Parsed JSON tool arguments object.
/// - `&mut VisionSessionPermissions` - Mutable live vision consent and facing state.
/// - `Option<&LiveVisionFrame>` - Optional cached host camera frame (used as mobile/sandbox fallback when native CLI capture is unavailable).
/// - `Option<&LiveVisionFrame>` - Optional cached host screen frame (used as mobile/sandbox fallback when native CLI capture is unavailable).
///
/// # Returns
///
/// - `VisionToolExecutionOutcome` - Tool output JSON, optional multimodal attachment, optional captured frame, and optional facing update.
#[must_use]
pub(crate) fn execute_vision_tool_with_permissions(
    tool_name: &str,
    args: &Value,
    permissions: &mut VisionSessionPermissions,
    cached_camera_frame: Option<&LiveVisionFrame>,
    cached_screen_frame: Option<&LiveVisionFrame>,
) -> VisionToolExecutionOutcome {
    let requested_facing: Option<CameraFacing> = args
        .get(VKEY_FACING)
        .and_then(|v: &Value| v.as_str())
        .and_then(CameraFacing::parse_loose);
    match tool_name {
        TOOL_FLIP_CAMERA => {
            let prev: CameraFacing = permissions.get_camera_facing();
            let next: CameraFacing = match requested_facing {
                Some(explicit) => permissions.select_facing(explicit),
                None => permissions.flip_camera(),
            };
            let payload: Value = vision_json_obj(vec![
                (VKEY_OK, Value::Bool(true)),
                (
                    VKEY_PREVIOUS_FACING,
                    Value::String(prev.as_str().to_string()),
                ),
                (VKEY_ACTIVE_FACING, Value::String(next.as_str().to_string())),
                (
                    VKEY_CAMERA_ENABLED,
                    Value::Bool(permissions.get_camera_enabled()),
                ),
                (VKEY_MESSAGE, Value::String(MSG_CAMERA_FLIPPED.to_string())),
            ]);
            let json_out: String = to_string(&payload).unwrap_or_else(|_| "{}".to_string());
            let mut outcome: VisionToolExecutionOutcome = VisionToolExecutionOutcome::new(json_out);
            let _: &mut VisionToolExecutionOutcome = outcome.set_updated_facing(Some(next));
            outcome
        }
        TOOL_CAPTURE_CAMERA_FRAME => {
            if let Err(consent_err) = permissions.require_consent(VisionCaptureSource::Camera) {
                return VisionToolExecutionOutcome::new(format_vision_tool_error_json(
                    &consent_err,
                    true,
                ));
            }
            let target_facing: CameraFacing = match requested_facing {
                Some(explicit) => permissions.select_facing(explicit),
                None => permissions.get_camera_facing(),
            };
            let frame_res: Result<LiveVisionFrame, String> =
                capture_live_camera_frame(target_facing).or_else(|err_msg: String| {
                    if let Some(cached) = cached_camera_frame {
                        let mut fallback: LiveVisionFrame = cached.clone();
                        let _: &mut LiveVisionFrame = fallback.set_facing(Some(target_facing));
                        Ok(fallback)
                    } else {
                        Err(err_msg)
                    }
                });
            match frame_res {
                Ok(frame) => {
                    let meta: Value = frame.summary_metadata_json();
                    let json_out: String = to_string(&meta).unwrap_or_else(|_| "{}".to_string());
                    let att: LlmMediaAttachment = frame.to_llm_media_attachment();
                    let mut outcome: VisionToolExecutionOutcome =
                        VisionToolExecutionOutcome::new(json_out);
                    let _: &mut VisionToolExecutionOutcome = outcome
                        .set_attachment(Some(att))
                        .set_captured_frame(Some(frame))
                        .set_updated_facing(requested_facing);
                    outcome
                }
                Err(err_msg) => {
                    VisionToolExecutionOutcome::new(format_vision_tool_error_json(&err_msg, false))
                }
            }
        }
        TOOL_CAPTURE_SCREEN_FRAME => {
            if let Err(consent_err) = permissions.require_consent(VisionCaptureSource::Screen) {
                return VisionToolExecutionOutcome::new(format_vision_tool_error_json(
                    &consent_err,
                    true,
                ));
            }
            let frame_res: Result<LiveVisionFrame, String> =
                capture_live_screen_frame().or_else(|err_msg: String| {
                    if let Some(cached) = cached_screen_frame {
                        Ok(cached.clone())
                    } else {
                        Err(err_msg)
                    }
                });
            match frame_res {
                Ok(frame) => {
                    let meta: Value = frame.summary_metadata_json();
                    let json_out: String = to_string(&meta).unwrap_or_else(|_| "{}".to_string());
                    let att: LlmMediaAttachment = frame.to_llm_media_attachment();
                    let mut outcome: VisionToolExecutionOutcome =
                        VisionToolExecutionOutcome::new(json_out);
                    let _: &mut VisionToolExecutionOutcome = outcome
                        .set_attachment(Some(att))
                        .set_captured_frame(Some(frame));
                    outcome
                }
                Err(err_msg) => {
                    VisionToolExecutionOutcome::new(format_vision_tool_error_json(&err_msg, false))
                }
            }
        }
        _ => VisionToolExecutionOutcome::new(format_vision_tool_error_json(
            ERR_UNKNOWN_VISION_TOOL,
            false,
        )),
    }
}
