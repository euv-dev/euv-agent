#!/usr/bin/env python3
"""Zero-dependency canonical Euv brand icon generator aligned 1-to-1 with euv-cli.

Implements the exact optical bounding-box cropping, separable linear-light
premultiplied Lanczos-3 resampling, luminous white-to-pearl studio radial
backdrop (#FFFFFF -> #F3F6FA), hairline strokes, and platform safe-zone
composition specified in `euv/cli/src/builder/icon/{const,fn}.rs`.
"""

from __future__ import annotations

import argparse
import base64
import math
import operator
import re
import struct
import sys
import zlib
from dataclasses import dataclass
from pathlib import Path

PNG_DATA_URI_PREFIX = "data:image/png;base64,"
ICON_DATA_URI_SIZE = 192
_EUV_DATA_URI_RE = re.compile(
    r'pub\s+const\s+DEFAULT_BRAND_LOGO_DATA_URI:\s*&str\s*=\s*"(data:image/png;base64,[A-Za-z0-9+/=]+)"\s*;'
)
_HTML_ICON_LINK_RE = re.compile(
    r'(<link\s+[^>]*rel="icon"[^>]*href=")([^"]*)("[^>]*>)',
    re.IGNORECASE,
)
_HTML_LOADER_IMG_RE = re.compile(
    r'(<div\s+class="euv-wl-mark"[^>]*>\s*<img\s+[^>]*src=")([^"]*)(")',
    re.IGNORECASE | re.DOTALL,
)

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
PNG_CHUNK_IHDR = b"IHDR"
PNG_CHUNK_PLTE = b"PLTE"
PNG_CHUNK_TRNS = b"tRNS"
PNG_CHUNK_IDAT = b"IDAT"
PNG_CHUNK_IEND = b"IEND"

LANCZOS3_RADIUS = 3.0
LANCZOS3_PI = math.pi
LANCZOS3_EPSILON = 1e-12
LANCZOS3_ALPHA_CUTOFF = 1e-9

ICON_ALPHA_BBOX_THRESHOLD = 8
ICON_BBOX_DENOISE_MIN_DIM = 64
ICON_BBOX_MIN_EDGE_PIXELS = 3

IOS_ICON_SAFE_ZONE_PCT = 70
ANDROID_LEGACY_ICON_INSET_PCT = 68
ANDROID_ADAPTIVE_SAFE_ZONE_PCT = 54
ANDROID_ADAPTIVE_SAFE_RADIUS_RATIO = 0.285
ANDROID_ADAPTIVE_CIRCLE_LIMIT_RATIO = 33.0 / 108.0
ANDROID_ROUND_INSET_PCT = 62
ANDROID_ROUND_MAX_RADIUS_RATIO = 0.44

STUDIO_BADGE_TILE_RATIO = 0.92
STUDIO_BADGE_CORNER_RATIO = 0.22
STUDIO_BADGE_EMBLEM_PCT = 68

ICON_STUDIO_LIGHT_BG_RGB = (255, 255, 255)
ICON_STUDIO_PEARL_EDGE_RGB = (243, 246, 250)
STUDIO_HAIRLINE_RGB = (148, 163, 184)
STUDIO_HAIRLINE_ALPHA = 0.14
STUDIO_RADIAL_MAX_NORM = math.sqrt(0.5)

ANDROID_MIPMAP_SPECS: tuple[tuple[str, int], ...] = (
    ("mipmap-mdpi", 48),
    ("mipmap-hdpi", 72),
    ("mipmap-xhdpi", 96),
    ("mipmap-xxhdpi", 144),
    ("mipmap-xxxhdpi", 192),
)

ANDROID_ADAPTIVE_FOREGROUND_SPECS: tuple[tuple[str, int], ...] = (
    ("mipmap-mdpi", 108),
    ("mipmap-hdpi", 162),
    ("mipmap-xhdpi", 216),
    ("mipmap-xxhdpi", 324),
    ("mipmap-xxxhdpi", 432),
)

IOS_BUNDLE_ICON_SPECS: tuple[tuple[str, int], ...] = (
    ("AppIcon60x60@2x.png", 120),
    ("AppIcon60x60@3x.png", 180),
    ("AppIcon76x76@2x.png", 152),
    ("AppIcon83.5x83.5@2x.png", 167),
    ("AppIcon.png", 1024),
)

WEB_ICON_SPECS: tuple[tuple[str, int, bool], ...] = (
    ("favicon.png", 64, False),
    ("apple-touch-icon.png", 180, True),
    ("icon-64.png", 64, False),
    ("icon-180.png", 180, True),
    ("icon-192.png", 192, True),
    ("icon-512.png", 512, True),
)

ANDROID_ADAPTIVE_BG_XML_BODY = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_ic_launcher_bg">#FFFFFF</color>
</resources>
"""

ANDROID_ADAPTIVE_ICON_XML_BODY = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/euv_ic_launcher_bg" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
"""


@dataclass(frozen=True)
class RgbaImage:
    """In-memory straight-alpha RGBA8 raster buffer."""

    width: int
    height: int
    pixels: bytes


def _build_srgb_to_linear_lut() -> tuple[float, ...]:
    lut: list[float] = [0.0] * 256
    for idx in range(256):
        s = idx / 255.0
        lut[idx] = s / 12.92 if s <= 0.04045 else ((s + 0.055) / 1.055) ** 2.4
    return tuple(lut)


SRGB_TO_LINEAR_LUT: tuple[float, ...] = _build_srgb_to_linear_lut()


def _round_half_away(value: float) -> int:
    if value >= 0.0:
        return int(math.floor(value + 0.5))
    return -int(math.floor(-value + 0.5))


def _clamp_u8(value: float) -> int:
    rounded = _round_half_away(value)
    if rounded <= 0:
        return 0
    if rounded >= 255:
        return 255
    return rounded


def linear_f64_to_srgb_u8(linear: float) -> int:
    """Encodes a linear-light intensity in [0.0, 1.0] to an 8-bit IEC 61966-2-1 sRGB byte."""
    if linear <= 0.0:
        return 0
    if linear >= 1.0:
        return 255
    if linear <= 0.0031308:
        srgb = linear * 12.92
    else:
        srgb = 1.055 * (linear ** (1.0 / 2.4)) - 0.055
    return _clamp_u8(srgb * 255.0)


def _paeth_predictor(left: int, up: int, up_left: int) -> int:
    pred = left + up - up_left
    dl = abs(pred - left)
    du = abs(pred - up)
    dul = abs(pred - up_left)
    if dl <= du and dl <= dul:
        return left
    if du <= dul:
        return up
    return up_left


def _unfilter_scanline(
    filter_type: int,
    src: memoryview,
    prev: bytearray,
    bpp: int,
) -> bytearray:
    n = len(src)
    if filter_type == 0:
        return bytearray(src)
    dst = bytearray(n)
    if filter_type == 1:
        for i in range(n):
            left = dst[i - bpp] if i >= bpp else 0
            dst[i] = (src[i] + left) & 0xFF
    elif filter_type == 2:
        for i in range(n):
            dst[i] = (src[i] + prev[i]) & 0xFF
    elif filter_type == 3:
        for i in range(n):
            left = dst[i - bpp] if i >= bpp else 0
            dst[i] = (src[i] + ((left + prev[i]) >> 1)) & 0xFF
    elif filter_type == 4:
        for i in range(n):
            left = dst[i - bpp] if i >= bpp else 0
            up = prev[i]
            up_left = prev[i - bpp] if i >= bpp else 0
            dst[i] = (src[i] + _paeth_predictor(left, up, up_left)) & 0xFF
    else:
        raise ValueError(f"Unsupported PNG scanline filter type: {filter_type}")
    return dst


def _extract_packed_sample(row: bytearray, col: int, bit_depth: int) -> int:
    if bit_depth == 8:
        return row[col]
    samples_per_byte = 8 // bit_depth
    byte_idx = col // samples_per_byte
    sub_idx = col % samples_per_byte
    shift = 8 - bit_depth * (sub_idx + 1)
    mask = (1 << bit_depth) - 1
    return (row[byte_idx] >> shift) & mask


def decode_png_rgba(png_bytes: bytes) -> RgbaImage:
    """Decodes a non-interlaced PNG (color types 0, 2, 3, 4, 6; bit depth 1/2/4/8) to RgbaImage."""
    if len(png_bytes) < 33 or not png_bytes.startswith(PNG_SIGNATURE):
        raise ValueError("Invalid PNG header signature")

    pos = len(PNG_SIGNATURE)
    width = 0
    height = 0
    bit_depth = 0
    color_type = 0
    seen_ihdr = False
    palette: list[tuple[int, int, int]] = []
    trns = b""
    idat_chunks: list[bytes] = []

    while pos + 12 <= len(png_bytes):
        chunk_len, tag = struct.unpack_from(">I4s", png_bytes, pos)
        data_start = pos + 8
        data_end = data_start + chunk_len
        crc_end = data_end + 4
        if crc_end > len(png_bytes):
            raise ValueError("Truncated PNG chunk")
        chunk_data = png_bytes[data_start:data_end]
        if tag == PNG_CHUNK_IHDR:
            if chunk_len != 13:
                raise ValueError("Invalid PNG IHDR chunk length")
            width, height, bit_depth, color_type, comp, filt, interlace = struct.unpack(
                ">IIBBBBB", chunk_data
            )
            if (
                width == 0
                or height == 0
                or comp != 0
                or filt != 0
                or interlace != 0
                or bit_depth not in (1, 2, 4, 8)
            ):
                raise ValueError(
                    f"Unsupported PNG format (w={width}, h={height}, bd={bit_depth}, ct={color_type}, interlace={interlace})"
                )
            seen_ihdr = True
        elif tag == PNG_CHUNK_PLTE:
            if chunk_len % 3 != 0:
                raise ValueError("Invalid PNG PLTE length")
            palette = [
                (chunk_data[i], chunk_data[i + 1], chunk_data[i + 2])
                for i in range(0, chunk_len, 3)
            ]
        elif tag == PNG_CHUNK_TRNS:
            trns = chunk_data
        elif tag == PNG_CHUNK_IDAT:
            idat_chunks.append(chunk_data)
        elif tag == PNG_CHUNK_IEND:
            break
        pos = crc_end

    if not seen_ihdr or not idat_chunks:
        raise ValueError("PNG missing IHDR or IDAT chunks")

    samples_map = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}
    if color_type not in samples_map:
        raise ValueError(f"Unsupported PNG color type: {color_type}")
    samples_per_pixel = samples_map[color_type]
    bits_per_pixel = samples_per_pixel * bit_depth
    stride = (width * bits_per_pixel + 7) // 8
    filter_bpp = max(1, (bits_per_pixel + 7) // 8)
    expected_len = (stride + 1) * height

    raw_scanlines = zlib.decompress(b"".join(idat_chunks))
    if len(raw_scanlines) < expected_len:
        raise ValueError("Decompressed PNG payload shorter than expected")

    raw_view = memoryview(raw_scanlines)
    prev_row = bytearray(stride)
    rgba = bytearray(width * height * 4)

    palette_rgba: list[bytes] = []
    if color_type == 3:
        for idx, (r, g, b) in enumerate(palette):
            a = trns[idx] if idx < len(trns) else 255
            palette_rgba.append(bytes((r, g, b, a)))

    for y in range(height):
        row_start = y * (stride + 1)
        filter_type = raw_scanlines[row_start]
        src_row = raw_view[row_start + 1 : row_start + 1 + stride]
        curr_row = _unfilter_scanline(filter_type, src_row, prev_row, filter_bpp)
        dst_base = y * width * 4

        if color_type == 6:
            if bit_depth != 8:
                raise ValueError("Unsupported RGBA PNG bit depth")
            rgba[dst_base : dst_base + width * 4] = curr_row[: width * 4]
        elif color_type == 2:
            if bit_depth != 8:
                raise ValueError("Unsupported RGB PNG bit depth")
            has_key = len(trns) >= 6
            kr, kg, kb = (trns[1], trns[3], trns[5]) if has_key else (0, 0, 0)
            for x in range(width):
                so = x * 3
                do = dst_base + x * 4
                r = curr_row[so]
                g = curr_row[so + 1]
                b = curr_row[so + 2]
                rgba[do] = r
                rgba[do + 1] = g
                rgba[do + 2] = b
                rgba[do + 3] = 0 if (has_key and r == kr and g == kg and b == kb) else 255
        elif color_type == 4:
            if bit_depth != 8:
                raise ValueError("Unsupported gray+alpha PNG bit depth")
            for x in range(width):
                so = x * 2
                do = dst_base + x * 4
                gray = curr_row[so]
                rgba[do] = gray
                rgba[do + 1] = gray
                rgba[do + 2] = gray
                rgba[do + 3] = curr_row[so + 1]
        elif color_type == 3:
            if bit_depth == 8:
                for x in range(width):
                    do = dst_base + x * 4
                    rgba[do : do + 4] = palette_rgba[curr_row[x]]
            else:
                for x in range(width):
                    idx = _extract_packed_sample(curr_row, x, bit_depth)
                    do = dst_base + x * 4
                    rgba[do : do + 4] = palette_rgba[idx]
        elif color_type == 0:
            max_sample = (1 << bit_depth) - 1
            has_key = len(trns) >= 2
            key_gray = trns[1] if has_key else 0
            for x in range(width):
                raw_val = _extract_packed_sample(curr_row, x, bit_depth)
                gray = raw_val if bit_depth == 8 else (raw_val * 255) // max_sample
                do = dst_base + x * 4
                rgba[do] = gray
                rgba[do + 1] = gray
                rgba[do + 2] = gray
                rgba[do + 3] = 0 if (has_key and raw_val == key_gray) else 255

        prev_row = curr_row

    return RgbaImage(width=width, height=height, pixels=bytes(rgba))


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag)
    crc = zlib.crc32(data, crc) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def _encode_png_raw(width: int, height: int, color_type: int, raw_pixels: bytes, bpp: int) -> bytes:
    stride = width * bpp
    scanlines = bytearray((stride + 1) * height)
    for y in range(height):
        src_off = y * stride
        dst_off = y * (stride + 1)
        scanlines[dst_off] = 0
        scanlines[dst_off + 1 : dst_off + 1 + stride] = raw_pixels[src_off : src_off + stride]
    compressed = zlib.compress(bytes(scanlines), level=6)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, color_type, 0, 0, 0)
    return (
        PNG_SIGNATURE
        + _png_chunk(PNG_CHUNK_IHDR, ihdr)
        + _png_chunk(PNG_CHUNK_IDAT, compressed)
        + _png_chunk(PNG_CHUNK_IEND, b"")
    )


def encode_png_rgba(image: RgbaImage) -> bytes:
    """Encodes an RgbaImage as an 8-bit RGBA PNG (color_type=6)."""
    return _encode_png_raw(image.width, image.height, 6, image.pixels, 4)


def encode_png_rgb(image: RgbaImage) -> bytes:
    """Encodes an opaque RgbaImage as a 24-bit RGB PNG (color_type=2, zero alpha channel)."""
    px = image.pixels
    rgb = bytearray(image.width * image.height * 3)
    rgb[0::3] = px[0::4]
    rgb[1::3] = px[1::4]
    rgb[2::3] = px[2::4]
    return _encode_png_raw(image.width, image.height, 2, bytes(rgb), 3)


def _find_axis_bounds(
    row_counts: list[int],
    col_counts: list[int],
    min_count: int,
) -> tuple[int, int, int, int] | None:
    min_y = next((i for i, c in enumerate(row_counts) if c >= min_count), None)
    if min_y is None:
        return None
    max_y = next(i for i in range(len(row_counts) - 1, -1, -1) if row_counts[i] >= min_count)
    min_x = next((i for i, c in enumerate(col_counts) if c >= min_count), None)
    if min_x is None:
        return None
    max_x = next(i for i in range(len(col_counts) - 1, -1, -1) if col_counts[i] >= min_count)
    return (min_x, max_x, min_y, max_y)


def crop_icon_optical_bounds(source: RgbaImage) -> RgbaImage:
    """Crops an RgbaImage to the tight optical bounding box of visible pixels (alpha > 8)."""
    w = source.width
    h = source.height
    if w == 0 or h == 0:
        return source

    alphas = source.pixels[3::4]
    row_counts = [0] * h
    col_counts = [0] * w
    thresh = ICON_ALPHA_BBOX_THRESHOLD
    for y in range(h):
        row_slice = alphas[y * w : (y + 1) * w]
        rc = 0
        for x, a in enumerate(row_slice):
            if a > thresh:
                rc += 1
                col_counts[x] += 1
        row_counts[y] = rc

    min_edge_px = (
        ICON_BBOX_MIN_EDGE_PIXELS
        if w >= ICON_BBOX_DENOISE_MIN_DIM and h >= ICON_BBOX_DENOISE_MIN_DIM
        else 1
    )
    bounds = _find_axis_bounds(row_counts, col_counts, min_edge_px)
    if bounds is None:
        bounds = _find_axis_bounds(row_counts, col_counts, 1)
    if bounds is None:
        return source

    min_x, max_x, min_y, max_y = bounds
    if min_x == 0 and max_x + 1 == w and min_y == 0 and max_y + 1 == h:
        return source

    crop_w = max_x - min_x + 1
    crop_h = max_y - min_y + 1
    cropped = bytearray(crop_w * crop_h * 4)
    row_bytes = crop_w * 4
    src_px = source.pixels
    for dy in range(crop_h):
        src_start = ((min_y + dy) * w + min_x) * 4
        dst_start = dy * row_bytes
        cropped[dst_start : dst_start + row_bytes] = src_px[src_start : src_start + row_bytes]
    return RgbaImage(width=crop_w, height=crop_h, pixels=bytes(cropped))


def compute_optical_circumradius_ratio(cropped: RgbaImage) -> float:
    """Computes max radial distance of visible pixels normalized by half the longest side."""
    w = cropped.width
    h = cropped.height
    if w == 0 or h == 0:
        return 1.0
    half_max = max(w, h) * 0.5
    cx = w * 0.5
    cy = h * 0.5
    alphas = cropped.pixels[3::4]
    thresh = ICON_ALPHA_BBOX_THRESHOLD
    hypot = math.hypot
    max_ratio = 0.0
    for y in range(h):
        dy = (y + 0.5) - cy
        row_slice = alphas[y * w : (y + 1) * w]
        for x, a in enumerate(row_slice):
            if a > thresh:
                ratio = hypot((x + 0.5) - cx, dy) / half_max
                if ratio > max_ratio:
                    max_ratio = ratio
    return 1.0 if max_ratio <= 0.0 else max_ratio


def _lanczos3_weight(offset: float) -> float:
    abs_x = abs(offset)
    if abs_x < LANCZOS3_EPSILON:
        return 1.0
    if abs_x >= LANCZOS3_RADIUS:
        return 0.0
    pi_x = LANCZOS3_PI * abs_x
    pi_x_over_a = pi_x / LANCZOS3_RADIUS
    return (math.sin(pi_x) / pi_x) * (math.sin(pi_x_over_a) / pi_x_over_a)


def _build_lanczos3_taps(src_dim: int, dst_dim: int) -> list[tuple[int, int, tuple[float, ...]]]:
    ratio = src_dim / dst_dim
    filter_scale = max(ratio, 1.0)
    support = LANCZOS3_RADIUS * filter_scale
    max_idx = max(0, src_dim - 1)
    taps: list[tuple[int, int, tuple[float, ...]]] = []
    for dst_idx in range(dst_dim):
        center = (dst_idx + 0.5) * ratio - 0.5
        start_u = max(0, min(max_idx, int(math.floor(center - support))))
        end_u = max(0, min(max_idx, int(math.ceil(center + support))))
        weights = [
            _lanczos3_weight((src_idx - center) / filter_scale)
            for src_idx in range(start_u, end_u + 1)
        ]
        weight_sum = sum(weights)
        if abs(weight_sum) > LANCZOS3_EPSILON:
            inv_sum = 1.0 / weight_sum
            weights = [wt * inv_sum for wt in weights]
        taps.append((start_u, end_u + 1, tuple(weights)))
    return taps


def resize_rgba_lanczos3(image: RgbaImage, target_width: int, target_height: int) -> RgbaImage:
    """Resizes an RgbaImage using separable 2-pass linear-light premultiplied Lanczos-3."""
    dw = max(1, target_width)
    dh = max(1, target_height)
    sw = image.width
    sh = image.height
    if sw == dw and sh == dh:
        return image

    lut = SRGB_TO_LINEAR_LUT
    mul = operator.mul
    x_taps = _build_lanczos3_taps(sw, dw)
    y_taps = x_taps if (sw == sh and dw == dh) else _build_lanczos3_taps(sh, dh)

    px = image.pixels
    inter_r: list[list[float]] = []
    inter_g: list[list[float]] = []
    inter_b: list[list[float]] = []
    inter_a: list[list[float]] = []

    for sy in range(sh):
        base = sy * sw * 4
        r_row = [0.0] * sw
        g_row = [0.0] * sw
        b_row = [0.0] * sw
        a_row = [0.0] * sw
        for sx in range(sw):
            off = base + sx * 4
            a_byte = px[off + 3]
            if a_byte:
                alpha = a_byte / 255.0
                r_row[sx] = lut[px[off]] * alpha
                g_row[sx] = lut[px[off + 1]] * alpha
                b_row[sx] = lut[px[off + 2]] * alpha
                a_row[sx] = alpha
        inter_r.append([sum(map(mul, r_row[s:e], w)) for s, e, w in x_taps])
        inter_g.append([sum(map(mul, g_row[s:e], w)) for s, e, w in x_taps])
        inter_b.append([sum(map(mul, b_row[s:e], w)) for s, e, w in x_taps])
        inter_a.append([sum(map(mul, a_row[s:e], w)) for s, e, w in x_taps])

    cols_r = list(zip(*inter_r))
    cols_g = list(zip(*inter_g))
    cols_b = list(zip(*inter_b))
    cols_a = list(zip(*inter_a))

    dst = bytearray(dw * dh * 4)
    to_srgb = linear_f64_to_srgb_u8
    cutoff = LANCZOS3_ALPHA_CUTOFF

    for dx in range(dw):
        cr = cols_r[dx]
        cg = cols_g[dx]
        cb = cols_b[dx]
        ca = cols_a[dx]
        for dy, (s, e, w) in enumerate(y_taps):
            alpha_out = sum(map(mul, ca[s:e], w))
            if alpha_out < 0.0:
                alpha_out = 0.0
            elif alpha_out > 1.0:
                alpha_out = 1.0
            if alpha_out > cutoff:
                inv_a = 1.0 / alpha_out
                r_lin = sum(map(mul, cr[s:e], w)) * inv_a
                g_lin = sum(map(mul, cg[s:e], w)) * inv_a
                b_lin = sum(map(mul, cb[s:e], w)) * inv_a
                off = (dy * dw + dx) * 4
                dst[off] = to_srgb(r_lin)
                dst[off + 1] = to_srgb(g_lin)
                dst[off + 2] = to_srgb(b_lin)
                dst[off + 3] = _clamp_u8(alpha_out * 255.0)

    return RgbaImage(width=dw, height=dh, pixels=bytes(dst))


def fit_cropped_icon_to_canvas(
    cropped: RgbaImage,
    canvas_size: int,
    max_fill_pct: int,
    max_radius_ratio: float | None,
    circum_ratio: float | None = None,
) -> tuple[RgbaImage, int, int]:
    """Scales cropped artwork to fit within max_fill_pct and optional circular radius cap."""
    dim = max(1, canvas_size)
    crop_w = max(1, cropped.width)
    crop_h = max(1, cropped.height)
    max_side_f = dim * (max_fill_pct / 100.0)
    if max_radius_ratio is not None:
        cr = circum_ratio if circum_ratio is not None else compute_optical_circumradius_ratio(cropped)
        radius_limited_side = (dim * max_radius_ratio * 2.0) / cr
        if radius_limited_side < max_side_f:
            max_side_f = radius_limited_side
    max_inner = max(1, min(dim, _round_half_away(max_side_f)))
    if crop_w >= crop_h:
        fit_w = max_inner
        fit_h = max(1, (crop_h * max_inner + crop_w // 2) // crop_w)
    else:
        fit_w = max(1, (crop_w * max_inner + crop_h // 2) // crop_h)
        fit_h = max_inner
    scaled = resize_rgba_lanczos3(cropped, fit_w, fit_h)
    offset_x = max(0, dim - fit_w) // 2
    offset_y = max(0, dim - fit_h) // 2
    return scaled, offset_x, offset_y


def sample_studio_light_rgb(norm_dx: float, norm_dy: float) -> tuple[int, int, int]:
    """Evaluates the luminous white-to-pearl radial studio backdrop (#FFFFFF -> #F3F6FA)."""
    dist_norm = math.hypot(norm_dx, norm_dy) / STUDIO_RADIAL_MAX_NORM
    if dist_norm < 0.0:
        dist_norm = 0.0
    elif dist_norm > 1.0:
        dist_norm = 1.0
    t = dist_norm * dist_norm
    inv_t = 1.0 - t
    r = _clamp_u8(ICON_STUDIO_LIGHT_BG_RGB[0] * inv_t + ICON_STUDIO_PEARL_EDGE_RGB[0] * t)
    g = _clamp_u8(ICON_STUDIO_LIGHT_BG_RGB[1] * inv_t + ICON_STUDIO_PEARL_EDGE_RGB[1] * t)
    b = _clamp_u8(ICON_STUDIO_LIGHT_BG_RGB[2] * inv_t + ICON_STUDIO_PEARL_EDGE_RGB[2] * t)
    return (r, g, b)


def _rounded_rect_sdf(
    px: float,
    py: float,
    cx: float,
    cy: float,
    half_size: float,
    radius: float,
) -> float:
    inner = max(0.0, half_size - radius)
    qx = abs(px - cx) - inner
    qy = abs(py - cy) - inner
    return math.hypot(max(0.0, qx), max(0.0, qy)) + min(0.0, max(qx, qy)) - radius


def _blend_hairline_rgb(base_rgb: tuple[int, int, int], rim_weight: float) -> tuple[int, int, int]:
    if rim_weight <= 0.0:
        return base_rgb
    a = min(1.0, max(0.0, rim_weight * STUDIO_HAIRLINE_ALPHA))
    inv_a = 1.0 - a
    lut = SRGB_TO_LINEAR_LUT
    r_lin = lut[STUDIO_HAIRLINE_RGB[0]] * a + lut[base_rgb[0]] * inv_a
    g_lin = lut[STUDIO_HAIRLINE_RGB[1]] * a + lut[base_rgb[1]] * inv_a
    b_lin = lut[STUDIO_HAIRLINE_RGB[2]] * a + lut[base_rgb[2]] * inv_a
    return (
        linear_f64_to_srgb_u8(r_lin),
        linear_f64_to_srgb_u8(g_lin),
        linear_f64_to_srgb_u8(b_lin),
    )


def composite_layer_over_canvas(
    canvas: bytearray,
    canvas_dim: int,
    layer: RgbaImage,
    offset_x: int,
    offset_y: int,
) -> None:
    """Composites straight-alpha layer onto a square RGBA8 canvas in linear light."""
    layer_w = layer.width
    layer_h = layer.height
    src_px = layer.pixels
    lut = SRGB_TO_LINEAR_LUT
    to_srgb = linear_f64_to_srgb_u8

    for ly in range(layer_h):
        dst_y = offset_y + ly
        if dst_y >= canvas_dim:
            break
        src_row_base = ly * layer_w * 4
        dst_row_base = dst_y * canvas_dim * 4
        for lx in range(layer_w):
            dst_x = offset_x + lx
            if dst_x >= canvas_dim:
                break
            src_off = src_row_base + lx * 4
            src_a_u8 = src_px[src_off + 3]
            if src_a_u8 == 0:
                continue
            dst_off = dst_row_base + dst_x * 4
            dst_a_u8 = canvas[dst_off + 3]
            if src_a_u8 == 255 or dst_a_u8 == 0:
                canvas[dst_off] = src_px[src_off]
                canvas[dst_off + 1] = src_px[src_off + 1]
                canvas[dst_off + 2] = src_px[src_off + 2]
                canvas[dst_off + 3] = src_a_u8
            else:
                sa = src_a_u8 / 255.0
                da = dst_a_u8 / 255.0
                da_wt = da * (1.0 - sa)
                out_a = sa + da_wt
                inv_out_a = 1.0 / out_a
                r_lin = (lut[src_px[src_off]] * sa + lut[canvas[dst_off]] * da_wt) * inv_out_a
                g_lin = (lut[src_px[src_off + 1]] * sa + lut[canvas[dst_off + 1]] * da_wt) * inv_out_a
                b_lin = (lut[src_px[src_off + 2]] * sa + lut[canvas[dst_off + 2]] * da_wt) * inv_out_a
                canvas[dst_off] = to_srgb(r_lin)
                canvas[dst_off + 1] = to_srgb(g_lin)
                canvas[dst_off + 2] = to_srgb(b_lin)
                canvas[dst_off + 3] = _clamp_u8(out_a * 255.0)


def compose_studio_card_from_cropped(
    cropped: RgbaImage,
    size: int,
    fill_pct: int,
) -> RgbaImage:
    """Composes an opaque luminous white/pearl studio card with optical safe-zone inset."""
    dim = max(1, size)
    dim_f = float(dim)
    canvas = bytearray(dim * dim * 4)
    sample = sample_studio_light_rgb
    for y in range(dim):
        ny = (y + 0.5) / dim_f - 0.5
        row_base = y * dim * 4
        for x in range(dim):
            nx = (x + 0.5) / dim_f - 0.5
            r, g, b = sample(nx, ny)
            off = row_base + x * 4
            canvas[off] = r
            canvas[off + 1] = g
            canvas[off + 2] = b
            canvas[off + 3] = 255
    scaled, off_x, off_y = fit_cropped_icon_to_canvas(cropped, dim, fill_pct, None)
    composite_layer_over_canvas(canvas, dim, scaled, off_x, off_y)
    return RgbaImage(width=dim, height=dim, pixels=bytes(canvas))


def compose_rounded_studio_tile_from_cropped(
    cropped: RgbaImage,
    size: int,
    tile_ratio: float = STUDIO_BADGE_TILE_RATIO,
    corner_ratio: float = STUDIO_BADGE_CORNER_RATIO,
    emblem_pct: int = STUDIO_BADGE_EMBLEM_PCT,
) -> RgbaImage:
    """Composes a rounded-square luminous white/pearl studio badge on a transparent canvas."""
    dim = max(1, size)
    dim_f = float(dim)
    center = dim_f * 0.5
    tile_size = dim_f * tile_ratio
    half_tile = tile_size * 0.5
    corner_rad = tile_size * corner_ratio
    hairline_w = min(1.5, max(0.75, dim_f / 512.0))
    canvas = bytearray(dim * dim * 4)

    for y in range(dim):
        py = y + 0.5
        row_base = y * dim * 4
        for x in range(dim):
            px = x + 0.5
            sdf = _rounded_rect_sdf(px, py, center, center, half_tile, corner_rad)
            tile_cov = min(1.0, max(0.0, 0.5 - sdf))
            if tile_cov > 0.0:
                base_rgb = sample_studio_light_rgb(
                    (px - center) / tile_size,
                    (py - center) / tile_size,
                )
                if sdf > -hairline_w:
                    rim_wt = min(1.0, max(0.0, (sdf + hairline_w) / hairline_w))
                else:
                    rim_wt = 0.0
                r, g, b = _blend_hairline_rgb(base_rgb, rim_wt)
                off = row_base + x * 4
                canvas[off] = r
                canvas[off + 1] = g
                canvas[off + 2] = b
                canvas[off + 3] = 255 if tile_cov >= 1.0 else _clamp_u8(tile_cov * 255.0)

    scaled, off_x, off_y = fit_cropped_icon_to_canvas(cropped, dim, emblem_pct, None)
    composite_layer_over_canvas(canvas, dim, scaled, off_x, off_y)
    return RgbaImage(width=dim, height=dim, pixels=bytes(canvas))


def compose_android_adaptive_foreground_from_cropped(
    cropped: RgbaImage,
    layer_size: int,
    circum_ratio: float | None = None,
) -> RgbaImage:
    """Composes an Android 108dp adaptive foreground strictly inside the 66dp circular safe zone."""
    dim = max(1, layer_size)
    scaled, off_x, off_y = fit_cropped_icon_to_canvas(
        cropped,
        dim,
        ANDROID_ADAPTIVE_SAFE_ZONE_PCT,
        ANDROID_ADAPTIVE_SAFE_RADIUS_RATIO,
        circum_ratio=circum_ratio,
    )
    canvas = bytearray(dim * dim * 4)
    composite_layer_over_canvas(canvas, dim, scaled, off_x, off_y)

    center = dim * 0.5
    safe_limit = dim * ANDROID_ADAPTIVE_CIRCLE_LIMIT_RATIO
    hypot = math.hypot
    for y in range(dim):
        dy = (y + 0.5) - center
        row_base = y * dim * 4
        for x in range(dim):
            dx = (x + 0.5) - center
            if hypot(dx, dy) > safe_limit:
                off = row_base + x * 4
                canvas[off] = 0
                canvas[off + 1] = 0
                canvas[off + 2] = 0
                canvas[off + 3] = 0
    return RgbaImage(width=dim, height=dim, pixels=bytes(canvas))


def compose_android_round_from_cropped(
    cropped: RgbaImage,
    size: int,
    circum_ratio: float | None = None,
) -> RgbaImage:
    """Composes an anti-aliased circular Android round launcher icon on a luminous studio disc."""
    dim = max(1, size)
    dim_f = float(dim)
    center = dim_f * 0.5
    radius = center - 0.5
    hairline_w = min(1.5, max(0.75, dim_f / 512.0))
    canvas = bytearray(dim * dim * 4)
    hypot = math.hypot

    for y in range(dim):
        dy = (y + 0.5) - center
        row_base = y * dim * 4
        for x in range(dim):
            dx = (x + 0.5) - center
            sdf = hypot(dx, dy) - radius
            cov = min(1.0, max(0.0, 0.5 - sdf))
            if cov > 0.0:
                base_rgb = sample_studio_light_rgb(dx / dim_f, dy / dim_f)
                rim_wt = min(1.0, max(0.0, (sdf + hairline_w) / hairline_w)) if sdf > -hairline_w else 0.0
                r, g, b = _blend_hairline_rgb(base_rgb, rim_wt)
                off = row_base + x * 4
                canvas[off] = r
                canvas[off + 1] = g
                canvas[off + 2] = b
                canvas[off + 3] = _clamp_u8(cov * 255.0)

    scaled, off_x, off_y = fit_cropped_icon_to_canvas(
        cropped,
        dim,
        ANDROID_ROUND_INSET_PCT,
        ANDROID_ROUND_MAX_RADIUS_RATIO,
        circum_ratio=circum_ratio,
    )
    composite_layer_over_canvas(canvas, dim, scaled, off_x, off_y)
    return RgbaImage(width=dim, height=dim, pixels=bytes(canvas))


def verify_android_adaptive_safe_zone(fg_img: RgbaImage) -> None:
    """Asserts zero non-transparent pixels exist outside Android's 66/108 circular safe zone."""
    dim = fg_img.width
    if fg_img.height != dim or dim == 0:
        raise ValueError(f"Expected square adaptive foreground image, got {fg_img.width}x{fg_img.height}")
    center = dim * 0.5
    safe_limit = dim * ANDROID_ADAPTIVE_CIRCLE_LIMIT_RATIO
    alphas = fg_img.pixels[3::4]
    hypot = math.hypot
    outside = 0
    for y in range(dim):
        dy = (y + 0.5) - center
        row_slice = alphas[y * dim : (y + 1) * dim]
        for x, a in enumerate(row_slice):
            if a > 0 and hypot((x + 0.5) - center, dy) > safe_limit:
                outside += 1
    if outside > 0:
        raise AssertionError(
            f"Android adaptive foreground {dim}x{dim} has {outside} non-transparent pixels outside 66/108 safe zone"
        )


def resolve_icon_source(euv_root: Path | None = None, source_override: Path | None = None) -> Path:
    """Resolves the canonical Euv 1024x1024 master PNG (with 256x256 fallback)."""
    if source_override is not None:
        resolved = source_override.resolve()
        if not resolved.is_file():
            raise FileNotFoundError(f"Custom icon source PNG not found: {resolved}")
        return resolved

    if euv_root is None:
        repo_root = Path(__file__).resolve().parent.parent
        euv_root = (repo_root.parent / "euv").resolve()

    candidates = (
        euv_root / "cli" / "assets" / "euv-icon-1024.png",
        euv_root / "ui" / "assets" / "euv-brand-256.png",
    )
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    raise FileNotFoundError(
        f"Canonical Euv brand icon not found under {euv_root} "
        f"(checked {', '.join(str(p) for p in candidates)})"
    )


def _write_bytes(path: Path, data: bytes) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return path


def load_cropped_master(icon_source: Path) -> tuple[RgbaImage, float]:
    """Decodes the canonical master PNG once and returns (cropped_rgba, circumradius_ratio)."""
    source_img = decode_png_rgba(icon_source.read_bytes())
    cropped = crop_icon_optical_bounds(source_img)
    circum_ratio = compute_optical_circumradius_ratio(cropped)
    return cropped, circum_ratio


def generate_android_icons(
    res_dir: Path,
    cropped: RgbaImage,
    circum_ratio: float | None = None,
) -> list[Path]:
    """Generates all 15 Android mipmap PNGs plus adaptive XML resources under res_dir."""
    cr = circum_ratio if circum_ratio is not None else compute_optical_circumradius_ratio(cropped)
    written: list[Path] = []
    for density, size in ANDROID_MIPMAP_SPECS:
        legacy_img = compose_studio_card_from_cropped(cropped, size, ANDROID_LEGACY_ICON_INSET_PCT)
        written.append(_write_bytes(res_dir / density / "ic_launcher.png", encode_png_rgba(legacy_img)))

        round_img = compose_android_round_from_cropped(cropped, size, circum_ratio=cr)
        written.append(_write_bytes(res_dir / density / "ic_launcher_round.png", encode_png_rgba(round_img)))

    for density, layer_size in ANDROID_ADAPTIVE_FOREGROUND_SPECS:
        fg_img = compose_android_adaptive_foreground_from_cropped(cropped, layer_size, circum_ratio=cr)
        verify_android_adaptive_safe_zone(fg_img)
        written.append(
            _write_bytes(res_dir / density / "ic_launcher_foreground.png", encode_png_rgba(fg_img))
        )

    written.append(
        _write_bytes(
            res_dir / "values" / "ic_launcher_background.xml",
            ANDROID_ADAPTIVE_BG_XML_BODY.encode("utf-8"),
        )
    )
    written.append(
        _write_bytes(
            res_dir / "mipmap-anydpi-v26" / "ic_launcher.xml",
            ANDROID_ADAPTIVE_ICON_XML_BODY.encode("utf-8"),
        )
    )
    written.append(
        _write_bytes(
            res_dir / "mipmap-anydpi-v26" / "ic_launcher_round.xml",
            ANDROID_ADAPTIVE_ICON_XML_BODY.encode("utf-8"),
        )
    )
    return written


def generate_ios_icons(app_bundle: Path, cropped: RgbaImage) -> list[Path]:
    """Generates all 5 opaque 24-bit RGB iOS/iPadOS AppIcon PNGs inside app_bundle."""
    written: list[Path] = []
    for filename, size in IOS_BUNDLE_ICON_SPECS:
        card = compose_studio_card_from_cropped(cropped, size, IOS_ICON_SAFE_ZONE_PCT)
        written.append(_write_bytes(app_bundle / filename, encode_png_rgb(card)))
    return written


def generate_web_icons(web_dir: Path, cropped: RgbaImage) -> list[Path]:
    """Generates all 6 canonical Web/PWA PNG icons inside web_dir."""
    cache: dict[tuple[int, bool], bytes] = {}
    written: list[Path] = []
    for filename, size, is_opaque_card in WEB_ICON_SPECS:
        key = (size, is_opaque_card)
        if key not in cache:
            if is_opaque_card:
                card = compose_studio_card_from_cropped(cropped, size, IOS_ICON_SAFE_ZONE_PCT)
                cache[key] = encode_png_rgb(card)
            else:
                badge = compose_rounded_studio_tile_from_cropped(
                    cropped,
                    size,
                    STUDIO_BADGE_TILE_RATIO,
                    STUDIO_BADGE_CORNER_RATIO,
                    STUDIO_BADGE_EMBLEM_PCT,
                )
                cache[key] = encode_png_rgba(badge)
        written.append(_write_bytes(web_dir / filename, cache[key]))
    return written


def resolve_icon_data_uri(
    euv_root: Path | None = None,
    source_override: Path | None = None,
    cropped: RgbaImage | None = None,
) -> str:
    """Resolves a self-contained 192x192 studio badge PNG data URI matching euv-cli 1-to-1."""
    if source_override is None:
        resolved_euv = euv_root
        if resolved_euv is None:
            repo_root = Path(__file__).resolve().parent.parent
            resolved_euv = (repo_root.parent / "euv").resolve()
        const_rs = resolved_euv / "cli" / "src" / "builder" / "icon" / "const.rs"
        if const_rs.is_file():
            match = _EUV_DATA_URI_RE.search(const_rs.read_text(encoding="utf-8"))
            if match is not None:
                uri = match.group(1)
                raw_png = base64.b64decode(uri[len(PNG_DATA_URI_PREFIX) :])
                decoded = decode_png_rgba(raw_png)
                if decoded.width == ICON_DATA_URI_SIZE and decoded.height == ICON_DATA_URI_SIZE:
                    return uri

    if cropped is None:
        icon_source = resolve_icon_source(euv_root=euv_root, source_override=source_override)
        cropped, _ = load_cropped_master(icon_source)
    badge = compose_rounded_studio_tile_from_cropped(
        cropped,
        ICON_DATA_URI_SIZE,
        STUDIO_BADGE_TILE_RATIO,
        STUDIO_BADGE_CORNER_RATIO,
        STUDIO_BADGE_EMBLEM_PCT,
    )
    encoded = base64.b64encode(encode_png_rgba(badge)).decode("ascii")
    return f"{PNG_DATA_URI_PREFIX}{encoded}"


def embed_logo_in_web_html(html_path: Path, logo_data_uri: str) -> Path:
    """Embeds the canonical inline PNG data URI into a Web HTML favicon and splash loader."""
    html = html_path.read_text(encoding="utf-8")
    if "__EUV_BRAND_LOGO_DATA_URI__" in html:
        updated = html.replace("__EUV_BRAND_LOGO_DATA_URI__", logo_data_uri)
    else:
        updated, icon_subs = _HTML_ICON_LINK_RE.subn(
            lambda m: f"{m.group(1)}{logo_data_uri}{m.group(3)}",
            html,
            count=1,
        )
        updated, img_subs = _HTML_LOADER_IMG_RE.subn(
            lambda m: f"{m.group(1)}{logo_data_uri}{m.group(3)}",
            updated,
            count=1,
        )
        if icon_subs != 1 or img_subs != 1:
            raise ValueError(
                f"Failed to locate favicon link (subs={icon_subs}) or splash loader img (subs={img_subs}) in {html_path}"
            )
    html_path.write_text(updated, encoding="utf-8")
    return html_path


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Generate canonical Euv brand icons for Android, iOS, and Web using pure Python stdlib."
    )
    parser.add_argument(
        "--euv-root",
        type=Path,
        default=None,
        help="Path to sibling euv repository root (defaults to ../euv).",
    )
    parser.add_argument(
        "--source",
        type=Path,
        default=None,
        help="Optional explicit PNG master icon path override.",
    )
    parser.add_argument(
        "--android-res",
        type=Path,
        default=None,
        help="Output Android res/ directory for mipmap PNGs and adaptive XML files.",
    )
    parser.add_argument(
        "--ios-bundle",
        type=Path,
        default=None,
        help="Output iOS/iPadOS .app bundle directory for opaque 24-bit RGB AppIcon PNGs.",
    )
    parser.add_argument(
        "--web-dir",
        type=Path,
        default=None,
        help="Output Web distribution directory for favicon and PWA PNG icons.",
    )
    parser.add_argument(
        "--embed-web-html",
        type=Path,
        action="append",
        default=[],
        help="HTML file to update with canonical inline 192x192 PNG studio badge data URI (repeatable).",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    if (
        args.android_res is None
        and args.ios_bundle is None
        and args.web_dir is None
        and not args.embed_web_html
    ):
        print(
            "Error: specify at least one output target (--android-res, --ios-bundle, --web-dir, or --embed-web-html).",
            file=sys.stderr,
        )
        return 2

    need_raster = (
        args.android_res is not None
        or args.ios_bundle is not None
        or args.web_dir is not None
        or args.source is not None
    )
    icon_source: Path | None = None
    cropped: RgbaImage | None = None
    circum_ratio: float | None = None
    if need_raster:
        icon_source = resolve_icon_source(euv_root=args.euv_root, source_override=args.source)
        cropped, circum_ratio = load_cropped_master(icon_source)

    total_written = 0
    if args.android_res is not None:
        assert cropped is not None
        paths = generate_android_icons(args.android_res, cropped, circum_ratio=circum_ratio)
        total_written += len(paths)
        print(f"Generated {len(paths)} Android icon resources in {args.android_res}")
    if args.ios_bundle is not None:
        assert cropped is not None
        paths = generate_ios_icons(args.ios_bundle, cropped)
        total_written += len(paths)
        print(f"Generated {len(paths)} iOS bundle icons in {args.ios_bundle}")
    if args.web_dir is not None:
        assert cropped is not None
        paths = generate_web_icons(args.web_dir, cropped)
        total_written += len(paths)
        print(f"Generated {len(paths)} Web/PWA icons in {args.web_dir}")
    if args.embed_web_html:
        logo_uri = resolve_icon_data_uri(
            euv_root=args.euv_root,
            source_override=args.source,
            cropped=cropped,
        )
        for html_path in args.embed_web_html:
            embed_logo_in_web_html(html_path, logo_uri)
            total_written += 1
            print(f"Embedded canonical 192x192 inline PNG brand logo in {html_path}")

    source_desc = str(icon_source) if icon_source is not None else "canonical euv data URI"
    print(f"Canonical icon generation complete ({total_written} files from {source_desc})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
