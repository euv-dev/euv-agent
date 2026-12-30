#!/usr/bin/env python3
"""Automated real-artifact hot-update end-to-end verification suite for euv-agent.

Stages:
  1. build_real_guest_wasm:
     Builds (or loads via --skip-wasm-build) the real `euv-agent-app` Full-App Guest
     WASM (`wasm32-unknown-unknown --no-default-features --features guest-wasm`),
     parses the WebAssembly binary export section in pure Python to verify Guest ABI v2
     exports, packages `.wasm.gz` and valid + tampered `SHA256SUMS.txt` fixtures, and
     validates gzip round-trip SHA-256 identity.
  2. local_github_release_server_e2e:
     Runs an in-process threaded HTTP server emulating GitHub Releases API and asset
     downloads with HTTP Range (`200`/`206`/`416`), simulated mid-stream TCP drop +
     Range resume, `.wasm.gz` vs `.wasm` asset preference, tampered `SHA256SUMS.txt`
     rejection, and executes targeted `euv-agent-runtime` & `euv-agent-app` Cargo tests
     with real artifact paths and mock server URL exported via environment variables.
  3. live_cli_sse_server_e2e:
     Starts a real HTTP + SSE hot-update server (using sibling `euv update serve` /
     `euv update push` when available, or the built-in protocol-compatible SSE + HMAC
     server fallback), verifies occupied-port auto-increment, publishes real compiled
     guest WASM v1 and pushes v2 over live SSE with HMAC-SHA256 signing, verifies
     `/healthz`, `Last-Event-ID` replay, Range `206`/`416`, ETag `304`, bad-HMAC
     rejection, and zero leaked child processes on teardown.
  4. mobile_host_parity:
     Runs `scripts/test/test-mobile-host-scripts.py` and validates live Android/iOS
     template patching (`build-android-apk.py`, `build-ios-sim-app.py`) against the
     sibling `euv` templates when available or requested via `--with-mobile-parity`.
  5. optional_simulator_probe:
     When `--with-simulators` is enabled, probes booted Android emulators (`adb`) and
     iOS simulators (`xcrun simctl`) for live loopback / `adb reverse` reachability to
     a local hot-update endpoint, recording honest passed/failed/skipped results.
"""

from __future__ import annotations

import argparse
from contextlib import ExitStack
from dataclasses import asdict, dataclass, field
from datetime import datetime, timezone
import gzip
import hashlib
import hmac
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.util
import json
import os
from pathlib import Path
import queue
import re
import shlex
import shutil
import signal
import socket
import socketserver
import struct
import subprocess
import sys
import tempfile
import threading
import time
from typing import Any, Callable, Sequence
from unittest import mock
from urllib.parse import parse_qs, urlsplit


SCHEMA_VERSION = 1
DEFAULT_TIMEOUT_SECONDS = 1200
DEFAULT_PORT_SCAN_LIMIT = 64
DEFAULT_REPO_SLUG = "euv-dev/euv-agent"
DEFAULT_PROJECT = "euv-agent"
DEFAULT_CHANNEL = "dev"
DEFAULT_SIGNING_KEY = "euv-e2e-hmac-secret-2026"
RELEASE_SIGNATURE_PREFIX = "euv-hmac-sha256-v1:"
WASM_MAGIC = b"\x00asm"
WASM_VERSION_1 = 1
GUEST_MEMORY_EXPORT = "memory"

REQUIRED_GUEST_ABI_V2_EXPORTS: tuple[str, ...] = (
    "euv_app_abi_version",
    "euv_app_alloc",
    "euv_app_dealloc",
    "euv_app_init",
    "euv_app_handle_event",
    "euv_app_tick",
    "euv_app_render",
    "euv_app_snapshot_state",
    "euv_app_restore_state",
    "euv_app_shutdown",
)

WASM_EXPORT_KINDS: dict[int, str] = {
    0x00: "func",
    0x01: "table",
    0x02: "memory",
    0x03: "global",
}

STAGE_NAMES: tuple[str, ...] = (
    "build_real_guest_wasm",
    "local_github_release_server_e2e",
    "live_cli_sse_server_e2e",
    "mobile_host_parity",
    "optional_simulator_probe",
)

_HEX64_RE = re.compile(r"^[0-9a-f]{64}$")
_SERVING_URL_RE = re.compile(r"url=(https?://[^\s]+)")
_PORT_SHIFT_RE = re.compile(r"port\s+(\d+)\s+occupied;\s+shifted automatically to\s+(\d+)")
_CARGO_RESULT_RE = re.compile(
    r"test result:\s+(ok|FAILED)\.\s+(\d+)\s+passed;\s+(\d+)\s+failed;\s+(\d+)\s+ignored"
)


class WasmValidationError(ValueError):
    """Raised when a WebAssembly binary fails structural or Guest ABI v2 checks."""


@dataclass(frozen=True)
class WasmInspection:
    """Parsed summary of a WebAssembly binary module."""

    version: int
    size_bytes: int
    exports: dict[str, str]
    section_counts: dict[int, int]
    custom_sections: tuple[str, ...] = ()


@dataclass(frozen=True)
class ByteRangeSpec:
    """Parsed HTTP Range header result for a single byte range."""

    kind: str  # "full", "slice", or "invalid"
    start: int = 0
    end: int = 0


@dataclass(frozen=True)
class DownloadResult:
    """Summary of a resumable streaming HTTP download."""

    dest_path: Path
    bytes_written: int
    attempts: int
    resumed_from_offset: int
    http_statuses: tuple[int, ...]
    sha256: str


@dataclass(frozen=True)
class SseEvent:
    """Single parsed Server-Sent Events frame."""

    event_id: str | None
    event: str
    data: str


@dataclass
class StageResult:
    """Structured outcome for one pipeline stage."""

    name: str
    status: str  # "passed", "failed", or "skipped"
    duration_sec: float
    metrics: dict[str, Any] = field(default_factory=dict)
    checks: list[dict[str, Any]] = field(default_factory=list)
    error: str | None = None


@dataclass
class SuiteReport:
    """Top-level structured JSON report emitted by the E2E suite."""

    schema_version: int
    ok: bool
    started_at: str
    finished_at: str
    duration_sec: float
    repo_root: str
    euv_root: str | None
    version: str
    temp_dir: str
    keep_temp: bool
    stages: list[StageResult]
    totals: dict[str, int]


@dataclass
class StagedGuestArtifacts:
    """Real compiled guest WASM artifacts produced by Stage 1."""

    version: str
    release_version: str
    wasm_path: Path
    wasm_gz_path: Path
    checksums_path: Path
    tampered_checksums_path: Path
    wasm_sha256: str
    wasm_gz_sha256: str
    wasm_size: int
    wasm_gz_size: int
    inspection: WasmInspection


# ---------------------------------------------------------------------------
# Pure-Python WebAssembly binary parser & fixture utilities
# ---------------------------------------------------------------------------


def encode_uleb128(value: int) -> bytes:
    """Encode a non-negative integer into unsigned LEB128 bytes."""
    if value < 0:
        raise ValueError("ULEB128 requires a non-negative integer")
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        if value:
            out.append(byte | 0x80)
        else:
            out.append(byte)
            return bytes(out)


def decode_uleb128(data: bytes, offset: int) -> tuple[int, int]:
    """Decode an unsigned 32-bit LEB128 integer from `data` starting at `offset`."""
    result = 0
    length = len(data)
    for shift in (0, 7, 14, 21, 28):
        if offset >= length:
            raise WasmValidationError(f"unexpected EOF decoding ULEB128 at byte {offset}")
        byte = data[offset]
        offset += 1
        if shift == 28 and (byte & 0xF0) != 0:
            raise WasmValidationError(f"ULEB128 u32 overflow at byte {offset - 1}")
        result |= (byte & 0x7F) << shift
        if (byte & 0x80) == 0:
            return result, offset
    raise WasmValidationError(f"ULEB128 exceeded 5 bytes near offset {offset}")


def parse_wasm_binary(data: bytes) -> WasmInspection:
    """Parse WebAssembly binary sections and extract the export section in pure Python."""
    total_len = len(data)
    if total_len < 8:
        raise WasmValidationError(
            f"WASM binary too short ({total_len} bytes; minimum header is 8 bytes)"
        )
    if data[:4] != WASM_MAGIC:
        raise WasmValidationError(f"invalid WASM magic {data[:4]!r}; expected {WASM_MAGIC!r}")
    (version,) = struct.unpack_from("<I", data, 4)
    if version != WASM_VERSION_1:
        raise WasmValidationError(f"unsupported WASM binary version {version}; expected 1")

    offset = 8
    exports: dict[str, str] = {}
    section_counts: dict[int, int] = {}
    custom_sections: list[str] = []
    seen_export_section = False

    while offset < total_len:
        section_id = data[offset]
        offset += 1
        if section_id > 12:
            raise WasmValidationError(
                f"invalid WASM section id {section_id} at byte {offset - 1}"
            )
        section_size, offset = decode_uleb128(data, offset)
        section_end = offset + section_size
        if section_end > total_len:
            raise WasmValidationError(
                f"truncated WASM section id={section_id}: declared {section_size} bytes "
                f"at offset {offset}, only {total_len - offset} bytes remain"
            )
        section_counts[section_id] = section_counts.get(section_id, 0) + 1

        if section_id == 0:
            name_len, pos = decode_uleb128(data, offset)
            if pos + name_len > section_end:
                raise WasmValidationError("truncated custom section name")
            try:
                section_name = data[pos : pos + name_len].decode("utf-8")
            except UnicodeDecodeError as exc:
                raise WasmValidationError(f"invalid UTF-8 custom section name: {exc}") from exc
            custom_sections.append(section_name)
        elif section_id == 7:
            if seen_export_section:
                raise WasmValidationError("duplicate WASM export section (id=7)")
            seen_export_section = True
            count, pos = decode_uleb128(data, offset)
            for idx in range(count):
                name_len, pos = decode_uleb128(data, pos)
                if pos + name_len > section_end:
                    raise WasmValidationError(f"truncated export name at entry {idx}")
                try:
                    export_name = data[pos : pos + name_len].decode("utf-8")
                except UnicodeDecodeError as exc:
                    raise WasmValidationError(
                        f"invalid UTF-8 export name at entry {idx}: {exc}"
                    ) from exc
                pos += name_len
                if pos >= section_end:
                    raise WasmValidationError(
                        f"truncated export descriptor for {export_name!r}"
                    )
                kind_byte = data[pos]
                pos += 1
                kind_name = WASM_EXPORT_KINDS.get(kind_byte)
                if kind_name is None:
                    raise WasmValidationError(
                        f"unknown export kind 0x{kind_byte:02x} for {export_name!r}"
                    )
                _, pos = decode_uleb128(data, pos)
                if pos > section_end:
                    raise WasmValidationError(
                        f"export index overruns export section for {export_name!r}"
                    )
                if export_name in exports:
                    raise WasmValidationError(f"duplicate WASM export name {export_name!r}")
                exports[export_name] = kind_name
            if pos != section_end:
                raise WasmValidationError(
                    f"export section has {section_end - pos} trailing unparsed bytes"
                )

        offset = section_end

    return WasmInspection(
        version=version,
        size_bytes=total_len,
        exports=exports,
        section_counts=section_counts,
        custom_sections=tuple(custom_sections),
    )


def validate_guest_abi_v2_wasm(
    data: bytes,
    *,
    require_memory: bool = False,
) -> WasmInspection:
    """Validate WASM binary integrity and all required Guest ABI v2 export symbols."""
    inspection = parse_wasm_binary(data)
    missing: list[str] = []
    wrong_kind: list[str] = []
    for name in REQUIRED_GUEST_ABI_V2_EXPORTS:
        kind = inspection.exports.get(name)
        if kind is None:
            missing.append(name)
        elif kind != "func":
            wrong_kind.append(f"{name} (expected func, got {kind})")
    if require_memory:
        mem_kind = inspection.exports.get(GUEST_MEMORY_EXPORT)
        if mem_kind is None:
            missing.append(GUEST_MEMORY_EXPORT)
        elif mem_kind != "memory":
            wrong_kind.append(f"{GUEST_MEMORY_EXPORT} (expected memory, got {mem_kind})")
    if missing or wrong_kind:
        details: list[str] = []
        if missing:
            details.append(f"missing exports: {', '.join(missing)}")
        if wrong_kind:
            details.append(f"wrong export kind: {', '.join(wrong_kind)}")
        raise WasmValidationError("Guest ABI v2 validation failed: " + "; ".join(details))
    return inspection


def append_wasm_custom_section(wasm_bytes: bytes, section_name: str, payload: bytes) -> bytes:
    """Append a spec-compliant WebAssembly Custom Section (id=0) to a valid WASM binary."""
    if len(wasm_bytes) < 8 or wasm_bytes[:4] != WASM_MAGIC:
        raise WasmValidationError("cannot append custom section to non-WASM bytes")
    name_bytes = section_name.encode("utf-8")
    body = encode_uleb128(len(name_bytes)) + name_bytes + payload
    return wasm_bytes + bytes([0x00]) + encode_uleb128(len(body)) + body


def build_minimal_wasm_module(exports: Sequence[tuple[str, str]]) -> bytes:
    """Construct a minimal spec-valid WebAssembly binary exporting the specified symbols.

    Each entry in `exports` is a `(name, kind)` tuple where `kind` is `"func"` or `"memory"`.
    """
    func_exports = [name for name, kind in exports if kind == "func"]
    mem_exports = [name for name, kind in exports if kind == "memory"]
    out = bytearray(WASM_MAGIC + struct.pack("<I", WASM_VERSION_1))

    def emit_section(sec_id: int, content: bytes) -> None:
        out.append(sec_id)
        out.extend(encode_uleb128(len(content)))
        out.extend(content)

    if func_exports:
        # Type section: 1 type `() -> ()`
        emit_section(1, b"\x01\x60\x00\x00")
        # Function section: N functions referencing type index 0
        func_sec = encode_uleb128(len(func_exports)) + (b"\x00" * len(func_exports))
        emit_section(3, func_sec)

    if mem_exports:
        # Memory section: 1 memory with min 1 page
        emit_section(5, b"\x01\x00\x01")

    if exports:
        exp_buf = bytearray(encode_uleb128(len(exports)))
        func_idx = 0
        for name, kind in exports:
            name_b = name.encode("utf-8")
            exp_buf.extend(encode_uleb128(len(name_b)))
            exp_buf.extend(name_b)
            if kind == "func":
                exp_buf.append(0x00)
                exp_buf.extend(encode_uleb128(func_idx))
                func_idx += 1
            elif kind == "memory":
                exp_buf.append(0x02)
                exp_buf.extend(encode_uleb128(0))
            else:
                raise ValueError(f"unsupported synthetic export kind: {kind}")
        emit_section(7, bytes(exp_buf))

    if func_exports:
        # Code section: N empty function bodies (size=2, 0 locals, 0x0b end)
        code_buf = bytearray(encode_uleb128(len(func_exports)))
        for _ in func_exports:
            code_buf.extend(b"\x02\x00\x0b")
        emit_section(10, bytes(code_buf))

    return bytes(out)


# ---------------------------------------------------------------------------
# Hashing, gzip, SHA256SUMS, and release asset helpers
# ---------------------------------------------------------------------------


def sha256_hex(data: bytes) -> str:
    """Return lowercase 64-character SHA-256 hex digest of `data`."""
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    """Stream-compute lowercase 64-character SHA-256 hex digest of a file."""
    hasher = hashlib.sha256()
    with path.open("rb") as handle:
        while True:
            chunk = handle.read(65536)
            if not chunk:
                break
            hasher.update(chunk)
    return hasher.hexdigest()


def compress_wasm_gzip(wasm_bytes: bytes) -> bytes:
    """Compress raw WASM bytes deterministically with gzip (`mtime=0`)."""
    return gzip.compress(wasm_bytes, compresslevel=9, mtime=0)


def build_sha256sums_text(entries: Sequence[tuple[str, str]]) -> str:
    """Format standard `sha256sum` lines (`<64-hex>  <filename>\\n`)."""
    return "".join(f"{digest.lower()}  {filename}\n" for filename, digest in entries)


def parse_sha256sums_text(text: str) -> dict[str, str]:
    """Parse `SHA256SUMS.txt` into a mapping from filename to lowercase 64-hex digest."""
    mapping: dict[str, str] = {}
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            continue
        digest, name = parts[0].strip().lower(), parts[1].strip().lstrip("*")
        if _HEX64_RE.fullmatch(digest) and name:
            mapping[name] = digest
    return mapping


def tamper_sha256_hex(digest: str) -> str:
    """Return a syntactically valid 64-hex digest guaranteed to differ from `digest`."""
    clean = digest.strip().lower()
    if not _HEX64_RE.fullmatch(clean):
        raise ValueError(f"invalid SHA-256 hex digest: {digest!r}")
    flipped = "0" if clean[0] != "0" else "1"
    return flipped + clean[1:]


def verify_file_against_sha256sums(
    file_path: Path,
    checksums_text: str,
    asset_name: str | None = None,
) -> tuple[bool, str]:
    """Verify `file_path` digest against an entry in `SHA256SUMS.txt`."""
    name = asset_name or file_path.name
    table = parse_sha256sums_text(checksums_text)
    expected = table.get(name)
    if expected is None:
        return False, f"asset {name!r} missing from SHA256SUMS.txt"
    actual = sha256_file(file_path)
    if not hmac.compare_digest(actual, expected):
        return False, f"SHA-256 mismatch for {name}: expected {expected}, got {actual}"
    return True, actual


def select_preferred_guest_asset(assets: Sequence[dict[str, Any]]) -> dict[str, Any] | None:
    """Select the preferred guest WASM release asset, strictly preferring `.wasm.gz` over `.wasm`."""
    suffix_priority = (
        "-guest.wasm.gz",
        "-guest.wasm",
        "-dynamic.wasm",
        ".wasm",
    )
    for suffix in suffix_priority:
        for asset in assets:
            name = str(asset.get("name", "")).lower()
            if name.endswith(suffix):
                return dict(asset)
    return None


# ---------------------------------------------------------------------------
# HMAC-SHA256 manifest signing and verification (compatible with euv-core)
# ---------------------------------------------------------------------------


def canonical_manifest_signing_bytes(manifest: dict[str, Any]) -> bytes:
    """Serialize `manifest` into compact UTF-8 JSON with `signature` cleared, preserving key order."""
    unsigned = dict(manifest)
    unsigned["signature"] = ""
    return json.dumps(unsigned, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def sign_release_payload(canonical_payload: bytes, signing_key: bytes) -> str:
    """Compute `euv-hmac-sha256-v1:<hex>` signature matching `euv-core`."""
    mac = hmac.new(signing_key, canonical_payload, hashlib.sha256).hexdigest()
    return f"{RELEASE_SIGNATURE_PREFIX}{mac}"


def sign_manifest_dict(manifest: dict[str, Any], signing_key: bytes) -> dict[str, Any]:
    """Return a copy of `manifest` signed with HMAC-SHA256."""
    signed = dict(manifest)
    payload = canonical_manifest_signing_bytes(signed)
    signed["signature"] = sign_release_payload(payload, signing_key)
    return signed


def verify_manifest_signature(
    manifest: dict[str, Any],
    verify_key: bytes,
    *,
    raw_body: bytes | None = None,
) -> bool:
    """Verify a `ReleaseManifest` HMAC-SHA256 signature in constant time."""
    signature = manifest.get("signature")
    if not isinstance(signature, str) or not signature.startswith(RELEASE_SIGNATURE_PREFIX):
        return False
    provided_hex = signature[len(RELEASE_SIGNATURE_PREFIX) :]
    if not _HEX64_RE.fullmatch(provided_hex):
        return False

    canonical = canonical_manifest_signing_bytes(manifest)
    expected_hex = hmac.new(verify_key, canonical, hashlib.sha256).hexdigest()
    if hmac.compare_digest(expected_hex, provided_hex):
        return True

    # Fallback when server serialized raw compact bytes with slightly different formatting.
    if raw_body is not None:
        token = f'"signature":"{signature}"'.encode("utf-8")
        if raw_body.count(token) == 1:
            unsigned_raw = raw_body.replace(token, b'"signature":""', 1)
            raw_expected = hmac.new(verify_key, unsigned_raw, hashlib.sha256).hexdigest()
            return hmac.compare_digest(raw_expected, provided_hex)
    return False


# ---------------------------------------------------------------------------
# HTTP Range parsing, resumable downloader, and socket utilities
# ---------------------------------------------------------------------------


def parse_http_byte_range(range_header: str | None, total_len: int) -> ByteRangeSpec:
    """Parse a single RFC 9110 `Range: bytes=...` header against `total_len`."""
    if not range_header or not range_header.strip():
        return ByteRangeSpec("full")
    raw = range_header.strip()
    if not raw.lower().startswith("bytes="):
        return ByteRangeSpec("invalid")
    spec = raw[6:].strip()
    if not spec or "," in spec or "-" not in spec:
        return ByteRangeSpec("invalid")
    if total_len <= 0:
        return ByteRangeSpec("invalid")
    start_str, end_str = spec.split("-", 1)
    start_str = start_str.strip()
    end_str = end_str.strip()
    try:
        if not start_str and not end_str:
            return ByteRangeSpec("invalid")
        if not start_str:
            suffix_len = int(end_str)
            if suffix_len <= 0:
                return ByteRangeSpec("invalid")
            start = max(0, total_len - suffix_len)
            end = total_len - 1
            return ByteRangeSpec("slice", start=start, end=end)
        start = int(start_str)
        if start < 0 or start >= total_len:
            return ByteRangeSpec("invalid")
        if not end_str:
            end = total_len - 1
        else:
            end = min(int(end_str), total_len - 1)
        if end < start:
            return ByteRangeSpec("invalid")
        return ByteRangeSpec("slice", start=start, end=end)
    except ValueError:
        return ByteRangeSpec("invalid")


def etag_matches_if_none_match(if_none_match: str | None, etag_token: str) -> bool:
    """Return True if an `If-None-Match` header matches `etag_token`."""
    if not if_none_match:
        return False
    clean_target = etag_token.strip().strip('"')
    for candidate in if_none_match.split(","):
        token = candidate.strip()
        if token == "*":
            return True
        if token.startswith("W/") or token.startswith("w/"):
            token = token[2:].strip()
        if token.strip('"') == clean_target:
            return True
    return False


def parse_content_range_header(header_val: str | None) -> tuple[int, int, int] | None:
    """Parse `Content-Range: bytes START-END/TOTAL` into `(start, end, total)`."""
    if not header_val:
        return None
    match = re.fullmatch(r"\s*bytes\s+(\d+)-(\d+)/(\d+)\s*", header_val, re.IGNORECASE)
    if not match:
        return None
    return int(match.group(1)), int(match.group(2)), int(match.group(3))


def http_request_bytes(
    url: str,
    *,
    method: str = "GET",
    headers: dict[str, str] | None = None,
    timeout: float = 15.0,
) -> tuple[int, dict[str, str], bytes]:
    """Perform a single HTTP/HTTPS request and return `(status, lower_headers, body)`."""
    parsed = urlsplit(url)
    host = parsed.hostname or "127.0.0.1"
    port = parsed.port or (443 if parsed.scheme == "https" else 80)
    path = parsed.path or "/"
    if parsed.query:
        path = f"{path}?{parsed.query}"
    conn_cls = (
        http.client.HTTPSConnection
        if parsed.scheme == "https"
        else http.client.HTTPConnection
    )
    conn = conn_cls(host, port, timeout=timeout)
    try:
        req_headers = {"Connection": "close"}
        if headers:
            req_headers.update(headers)
        conn.request(method, path, headers=req_headers)
        resp = conn.getresponse()
        resp_headers = {k.lower(): v for k, v in resp.getheaders()}
        body = b"" if method.upper() == "HEAD" else resp.read()
        return resp.status, resp_headers, body
    finally:
        conn.close()


def resumable_http_download(
    url: str,
    dest_path: Path,
    *,
    timeout: float = 30.0,
    max_attempts: int = 4,
    chunk_size: int = 16384,
) -> DownloadResult:
    """Download `url` to `dest_path` using a `.part` staging file and HTTP `Range` resume."""
    dest_path.parent.mkdir(parents=True, exist_ok=True)
    part_path = dest_path.with_name(dest_path.name + ".part")
    parsed = urlsplit(url)
    host = parsed.hostname or "127.0.0.1"
    port = parsed.port or (443 if parsed.scheme == "https" else 80)
    path = parsed.path or "/"
    if parsed.query:
        path = f"{path}?{parsed.query}"
    conn_cls = (
        http.client.HTTPSConnection
        if parsed.scheme == "https"
        else http.client.HTTPConnection
    )

    statuses: list[int] = []
    resumed_from = 0
    last_error = ""

    for attempt in range(1, max_attempts + 1):
        existing_offset = part_path.stat().st_size if part_path.exists() else 0
        headers = {"Connection": "close", "User-Agent": "euv-updater-e2e/1.0"}
        if existing_offset > 0:
            headers["Range"] = f"bytes={existing_offset}-"
            if resumed_from == 0:
                resumed_from = existing_offset

        conn = conn_cls(host, port, timeout=timeout)
        try:
            conn.request("GET", path, headers=headers)
            resp = conn.getresponse()
            statuses.append(resp.status)
            resp_headers = {k.lower(): v for k, v in resp.getheaders()}

            if resp.status == 416:
                # Stale/oversized `.part` file: reset and restart cleanly from byte 0.
                if part_path.exists():
                    part_path.unlink()
                last_error = "received HTTP 416 Range Not Satisfiable; restarting from byte 0"
                continue

            if resp.status == 206:
                content_range = parse_content_range_header(resp_headers.get("content-range"))
                if content_range is None:
                    raise RuntimeError("HTTP 206 missing valid Content-Range header")
                range_start, _, expected_total = content_range
                if range_start != existing_offset:
                    raise RuntimeError(
                        f"HTTP 206 Content-Range start {range_start} != requested {existing_offset}"
                    )
                mode = "ab"
            elif resp.status == 200:
                content_len_hdr = resp_headers.get("content-length")
                expected_total = int(content_len_hdr) if content_len_hdr is not None else None
                existing_offset = 0
                mode = "wb"
            else:
                last_error = f"unexpected HTTP status {resp.status} for {url}"
                continue

            with part_path.open(mode) as handle:
                while True:
                    try:
                        chunk = resp.read(chunk_size)
                    except (http.client.HTTPException, OSError) as read_err:
                        handle.flush()
                        last_error = f"stream interrupted: {read_err}"
                        break
                    if not chunk:
                        break
                    handle.write(chunk)
                handle.flush()

            final_size = part_path.stat().st_size if part_path.exists() else 0
            if expected_total is None or final_size == expected_total:
                os.replace(part_path, dest_path)
                digest = sha256_file(dest_path)
                return DownloadResult(
                    dest_path=dest_path,
                    bytes_written=final_size,
                    attempts=attempt,
                    resumed_from_offset=resumed_from,
                    http_statuses=tuple(statuses),
                    sha256=digest,
                )
            last_error = (
                f"incomplete download on attempt {attempt}: got {final_size}/{expected_total} bytes"
            )
        except (http.client.HTTPException, OSError) as exc:
            last_error = f"transport error on attempt {attempt}: {exc}"
        finally:
            conn.close()

    raise RuntimeError(
        f"resumable download failed after {max_attempts} attempts for {url}: {last_error}"
    )


def allocate_and_occupy_tcp_port(host: str = "127.0.0.1") -> tuple[socket.socket, int]:
    """Bind and listen on an ephemeral TCP port to force a real port collision."""
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    if os.name == "nt" and hasattr(socket, "SO_EXCLUSIVEADDRUSE"):
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
    sock.bind((host, 0))
    sock.listen(4)
    port = int(sock.getsockname()[1])
    return sock, port


def is_tcp_port_open(host: str, port: int, timeout: float = 0.25) -> bool:
    """Return True if a TCP connection succeeds to `(host, port)`."""
    try:
        with socket.create_connection((host, port), timeout=timeout):
            return True
    except OSError:
        return False


def wait_tcp_port_closed(
    host: str,
    port: int,
    *,
    timeout: float = 3.0,
    poll_interval: float = 0.05,
) -> bool:
    """Poll until `(host, port)` refuses connections, absorbing async kernel socket teardown."""
    deadline = time.monotonic() + max(0.0, timeout)
    while True:
        if not is_tcp_port_open(host, port, timeout=min(0.25, max(0.05, timeout))):
            return True
        if time.monotonic() >= deadline:
            return False
        time.sleep(max(0.01, poll_interval))


# ---------------------------------------------------------------------------
# Process lifecycle management (zero leaked child processes)
# ---------------------------------------------------------------------------


def terminate_process_group(process: subprocess.Popen[Any], grace_sec: float = 3.0) -> None:
    """Cleanly terminate `process` and its entire process group/tree without leaking children."""
    if process.poll() is not None:
        return
    if os.name != "posix":
        try:
            subprocess.run(
                ["taskkill", "/PID", str(process.pid), "/T", "/F"],
                capture_output=True,
                timeout=5,
                check=False,
            )
        except (OSError, subprocess.TimeoutExpired):
            pass
        if process.poll() is None:
            process.kill()
        try:
            process.wait(timeout=grace_sec)
        except subprocess.TimeoutExpired:
            pass
        return

    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    except PermissionError:
        process.terminate()
    try:
        process.wait(timeout=grace_sec)
        return
    except subprocess.TimeoutExpired:
        pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    except PermissionError:
        process.kill()
    try:
        process.wait(timeout=grace_sec)
    except subprocess.TimeoutExpired:
        pass


class ProcessTracker:
    """Tracks spawned child processes so every exit path terminates them cleanly."""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._procs: set[subprocess.Popen[Any]] = set()

    def spawn(
        self,
        command: Sequence[str],
        *,
        cwd: Path,
        env: dict[str, str] | None = None,
        stdout: int | None = subprocess.PIPE,
        stderr: int | None = subprocess.PIPE,
    ) -> subprocess.Popen[bytes]:
        kwargs: dict[str, Any] = {
            "cwd": cwd,
            "env": env,
            "stdout": stdout,
            "stderr": stderr,
        }
        if os.name == "posix":
            kwargs["start_new_session"] = True
        else:
            kwargs["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
        proc: subprocess.Popen[bytes] = subprocess.Popen(list(command), **kwargs)
        with self._lock:
            self._procs.add(proc)
        return proc

    def terminate(self, proc: subprocess.Popen[Any], grace_sec: float = 3.0) -> None:
        try:
            terminate_process_group(proc, grace_sec=grace_sec)
        finally:
            with self._lock:
                self._procs.discard(proc)

    def run_capture(
        self,
        command: Sequence[str],
        *,
        cwd: Path,
        env: dict[str, str] | None = None,
        timeout: float = DEFAULT_TIMEOUT_SECONDS,
        merge_stderr: bool = False,
    ) -> tuple[int, str, str]:
        proc = self.spawn(
            command,
            cwd=cwd,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT if merge_stderr else subprocess.PIPE,
        )
        try:
            out_b, err_b = proc.communicate(timeout=timeout)
            code = 128 - proc.returncode if proc.returncode < 0 else proc.returncode
            return (
                code,
                out_b.decode("utf-8", "replace") if out_b else "",
                err_b.decode("utf-8", "replace") if err_b else "",
            )
        except subprocess.TimeoutExpired as exc:
            self.terminate(proc)
            raise TimeoutError(
                f"command timed out after {timeout}s: {shlex.join(command)}"
            ) from exc
        finally:
            with self._lock:
                self._procs.discard(proc)

    def terminate_all(self) -> None:
        with self._lock:
            procs = list(self._procs)
        for proc in procs:
            self.terminate(proc)


# ---------------------------------------------------------------------------
# Stage 2 Server: Mock GitHub Releases API + Range + simulated drop server
# ---------------------------------------------------------------------------


class _QuietThreadingHTTPServer(ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = True

    def server_bind(self) -> None:
        # Avoid slow reverse-DNS `socket.getfqdn("127.0.0.1")` stalls on macOS / offline CI.
        socketserver.TCPServer.server_bind(self)
        host, port = self.server_address[:2]
        self.server_name = str(host)
        self.server_port = int(port)


class MockGitHubReleaseServer:
    """In-process threaded HTTP server mimicking GitHub Releases API and Range asset downloads."""

    def __init__(
        self,
        *,
        release_version: str,
        repo_slug: str = DEFAULT_REPO_SLUG,
        assets: dict[str, tuple[bytes, str]] | None = None,
        tampered_checksums_bytes: bytes | None = None,
        flaky_drop_after_bytes: int | None = None,
        host: str = "127.0.0.1",
        port: int = 0,
    ) -> None:
        self.release_version = release_version
        self.repo_slug = repo_slug
        self.host = host
        self._requested_port = port
        self._lock = threading.Lock()
        self.assets: dict[str, tuple[bytes, str]] = dict(assets or {})
        self.tampered_checksums_bytes = tampered_checksums_bytes
        self.flaky_drop_after_bytes = flaky_drop_after_bytes
        self.drop_once_after_bytes: dict[str, int] = {}
        self._dropped_paths: set[str] = set()
        self.tampered_checksums_mode = False
        self.request_log: list[dict[str, Any]] = []
        self._httpd: _QuietThreadingHTTPServer | None = None
        self._thread: threading.Thread | None = None

    @property
    def port(self) -> int:
        if self._httpd is None:
            raise RuntimeError("MockGitHubReleaseServer is not started")
        return int(self._httpd.server_address[1])

    @property
    def base_url(self) -> str:
        return f"http://{self.host}:{self.port}"

    def reset_drop_state(self) -> None:
        """Clear recorded one-shot drop flags so subsequent drop tests trigger cleanly."""
        with self._lock:
            self._dropped_paths.clear()

    def set_drop_once(self, path: str, after_bytes: int) -> None:
        """Configure a simulated mid-stream TCP drop after `after_bytes` on the first GET of `path`."""
        with self._lock:
            self.drop_once_after_bytes[path] = max(1, after_bytes)
            self._dropped_paths.discard(path)

    def _build_release_object(self, *, use_tampered: bool) -> dict[str, Any]:
        base = self.base_url
        tag = f"v{self.release_version}"
        asset_items: list[dict[str, Any]] = []
        with self._lock:
            snapshot = list(self.assets.items())
            tampered_len = (
                len(self.tampered_checksums_bytes)
                if self.tampered_checksums_bytes is not None
                else 0
            )
        for name, (payload, content_type) in snapshot:
            if use_tampered and name == "SHA256SUMS.txt" and tampered_len > 0:
                dl_url = f"{base}/assets/SHA256SUMS.tampered.txt"
                size = tampered_len
            else:
                dl_url = f"{base}/assets/{name}"
                size = len(payload)
            asset_items.append(
                {
                    "name": name,
                    "browser_download_url": dl_url,
                    "size": size,
                    "content_type": content_type,
                }
            )
        return {
            "tag_name": tag,
            "name": tag,
            "body": "Real-artifact hot-update E2E release fixture",
            "html_url": f"{base}/releases/tag/{tag}",
            "published_at": "2026-12-29T00:00:00Z",
            "draft": False,
            "prerelease": False,
            "assets": asset_items,
        }

    def _should_drop_midstream(self, path: str, has_range: bool, payload_len: int) -> int | None:
        if has_range or payload_len <= 1:
            return None
        with self._lock:
            if path in self._dropped_paths:
                return None
            if path in self.drop_once_after_bytes:
                self._dropped_paths.add(path)
                return min(self.drop_once_after_bytes[path], payload_len - 1)
            if path.startswith("/flaky/assets/"):
                self._dropped_paths.add(path)
                threshold = self.flaky_drop_after_bytes or max(1, min(payload_len // 3, 65536))
                return min(max(1, threshold), payload_len - 1)
        return None

    def _record_request(
        self,
        method: str,
        path: str,
        range_hdr: str | None,
        status: int,
        bytes_sent: int,
        dropped: bool,
    ) -> None:
        with self._lock:
            self.request_log.append(
                {
                    "method": method,
                    "path": path,
                    "range": range_hdr,
                    "status": status,
                    "bytes_sent": bytes_sent,
                    "dropped_midstream": dropped,
                }
            )

    def start(self) -> "MockGitHubReleaseServer":
        parent = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, format: str, *args: Any) -> None:
                return

            def _send_bytes(
                self,
                status: int,
                content_type: str,
                body: bytes,
                *,
                extra_headers: dict[str, str] | None = None,
                head_only: bool = False,
            ) -> None:
                self.send_response(status)
                self.send_header("Content-Type", content_type)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Connection", "close")
                if extra_headers:
                    for key, value in extra_headers.items():
                        self.send_header(key, value)
                self.end_headers()
                if not head_only and body:
                    self.wfile.write(body)
                self.close_connection = True

            def _handle_asset(self, filename: str, raw_path: str, *, head_only: bool) -> None:
                with parent._lock:
                    if filename == "SHA256SUMS.tampered.txt" and parent.tampered_checksums_bytes is not None:
                        entry = (parent.tampered_checksums_bytes, "text/plain; charset=utf-8")
                    else:
                        entry = parent.assets.get(filename)
                if entry is None:
                    body = b'{"error":"not_found"}'
                    self._send_bytes(404, "application/json", body, head_only=head_only)
                    parent._record_request(self.command, raw_path, None, 404, 0, False)
                    return

                payload, content_type = entry
                total_len = len(payload)
                etag = sha256_hex(payload)
                range_hdr = self.headers.get("Range")
                if_none_match = self.headers.get("If-None-Match")
                common_headers = {
                    "Accept-Ranges": "bytes",
                    "ETag": f'"{etag}"',
                    "Cache-Control": "no-cache",
                }
                if etag_matches_if_none_match(if_none_match, etag):
                    self._send_bytes(
                        304,
                        content_type,
                        b"",
                        extra_headers=common_headers,
                        head_only=True,
                    )
                    parent._record_request(self.command, raw_path, range_hdr, 304, 0, False)
                    return

                if not head_only:
                    drop_at = parent._should_drop_midstream(
                        raw_path,
                        has_range=bool(range_hdr),
                        payload_len=total_len,
                    )
                    if drop_at is not None:
                        self.send_response(200)
                        self.send_header("Content-Type", content_type)
                        self.send_header("Content-Length", str(total_len))
                        self.send_header("Accept-Ranges", "bytes")
                        self.send_header("ETag", f'"{etag}"')
                        self.send_header("Connection", "close")
                        self.end_headers()
                        self.wfile.write(payload[:drop_at])
                        self.wfile.flush()
                        self.close_connection = True
                        try:
                            self.connection.shutdown(socket.SHUT_WR)
                        except OSError:
                            pass
                        parent._record_request(
                            self.command, raw_path, range_hdr, 200, drop_at, True
                        )
                        return

                parsed_range = parse_http_byte_range(range_hdr, total_len)
                if parsed_range.kind == "invalid":
                    err_body = b'{"error":"range_not_satisfiable"}'
                    hdrs = dict(common_headers)
                    hdrs["Content-Range"] = f"bytes */{total_len}"
                    self._send_bytes(
                        416,
                        "application/json",
                        err_body,
                        extra_headers=hdrs,
                        head_only=head_only,
                    )
                    parent._record_request(self.command, raw_path, range_hdr, 416, 0, False)
                    return

                if parsed_range.kind == "slice":
                    chunk = payload[parsed_range.start : parsed_range.end + 1]
                    hdrs = dict(common_headers)
                    hdrs["Content-Range"] = (
                        f"bytes {parsed_range.start}-{parsed_range.end}/{total_len}"
                    )
                    self._send_bytes(
                        206,
                        content_type,
                        chunk,
                        extra_headers=hdrs,
                        head_only=head_only,
                    )
                    parent._record_request(
                        self.command,
                        raw_path,
                        range_hdr,
                        206,
                        0 if head_only else len(chunk),
                        False,
                    )
                    return

                self._send_bytes(
                    200,
                    content_type,
                    payload,
                    extra_headers=common_headers,
                    head_only=head_only,
                )
                parent._record_request(
                    self.command,
                    raw_path,
                    range_hdr,
                    200,
                    0 if head_only else total_len,
                    False,
                )

            def _dispatch(self, *, head_only: bool) -> None:
                parsed = urlsplit(self.path)
                raw_path = parsed.path
                if raw_path == "/healthz":
                    body = json.dumps({"status": "ok", "running": True}).encode("utf-8")
                    self._send_bytes(200, "application/json", body, head_only=head_only)
                    parent._record_request(self.command, raw_path, None, 200, len(body), False)
                    return

                if raw_path.startswith("/tampered/repos/") and raw_path.endswith("/releases"):
                    body = json.dumps([parent._build_release_object(use_tampered=True)]).encode(
                        "utf-8"
                    )
                    self._send_bytes(200, "application/json", body, head_only=head_only)
                    parent._record_request(self.command, raw_path, None, 200, len(body), False)
                    return

                if raw_path.startswith("/repos/") and raw_path.endswith("/releases"):
                    with parent._lock:
                        tampered = parent.tampered_checksums_mode
                    body = json.dumps([parent._build_release_object(use_tampered=tampered)]).encode(
                        "utf-8"
                    )
                    self._send_bytes(200, "application/json", body, head_only=head_only)
                    parent._record_request(self.command, raw_path, None, 200, len(body), False)
                    return

                if raw_path.startswith("/repos/") and raw_path.endswith("/releases/latest"):
                    with parent._lock:
                        tampered = parent.tampered_checksums_mode
                    body = json.dumps(parent._build_release_object(use_tampered=tampered)).encode(
                        "utf-8"
                    )
                    self._send_bytes(200, "application/json", body, head_only=head_only)
                    parent._record_request(self.command, raw_path, None, 200, len(body), False)
                    return

                if raw_path.startswith("/assets/"):
                    self._handle_asset(raw_path[len("/assets/") :], raw_path, head_only=head_only)
                    return

                if raw_path.startswith("/flaky/assets/"):
                    self._handle_asset(
                        raw_path[len("/flaky/assets/") :], raw_path, head_only=head_only
                    )
                    return

                body = b'{"error":"not_found"}'
                self._send_bytes(404, "application/json", body, head_only=head_only)
                parent._record_request(self.command, raw_path, None, 404, 0, False)

            def do_GET(self) -> None:
                self._dispatch(head_only=False)

            def do_HEAD(self) -> None:
                self._dispatch(head_only=True)

        self._httpd = _QuietThreadingHTTPServer((self.host, self._requested_port), Handler)
        self._thread = threading.Thread(
            target=self._httpd.serve_forever,
            kwargs={"poll_interval": 0.05},
            daemon=True,
            name="mock-github-release-server",
        )
        self._thread.start()
        return self

    def close(self) -> None:
        if self._httpd is not None:
            self._httpd.shutdown()
            self._httpd.server_close()
            self._httpd = None
        if self._thread is not None:
            self._thread.join(timeout=5.0)
            self._thread = None

    def __enter__(self) -> "MockGitHubReleaseServer":
        return self.start()

    def __exit__(self, *_exc: Any) -> None:
        self.close()


# ---------------------------------------------------------------------------
# Stage 3 Server & Client: Live HTTP + SSE + HMAC-SHA256 hot-update protocol
# ---------------------------------------------------------------------------


class _PortScanThreadingHTTPServer(ThreadingHTTPServer):
    daemon_threads = True
    allow_reuse_address = False

    def server_bind(self) -> None:
        # Avoid slow reverse-DNS `socket.getfqdn("127.0.0.1")` stalls on macOS / offline CI.
        socketserver.TCPServer.server_bind(self)
        host, port = self.server_address[:2]
        self.server_name = str(host)
        self.server_port = int(port)


def bind_http_server_with_port_scan(
    host: str,
    requested_port: int,
    handler_cls: type[BaseHTTPRequestHandler],
    *,
    max_port_scan: int = DEFAULT_PORT_SCAN_LIMIT,
) -> tuple[ThreadingHTTPServer, int]:
    """Bind a ThreadingHTTPServer, auto-incrementing past occupied ports when `requested_port > 0`."""
    if requested_port == 0:
        srv = _QuietThreadingHTTPServer((host, 0), handler_cls)
        return srv, int(srv.server_address[1])

    limit = max(1, max_port_scan)
    last_err: OSError | None = None
    for offset in range(limit):
        cand = requested_port + offset
        if cand > 65535:
            break
        try:
            srv = _PortScanThreadingHTTPServer((host, cand), handler_cls)
            return srv, cand
        except OSError as exc:
            last_err = exc
            continue
    raise OSError(
        f"no available TCP port on {host} in {requested_port}..={requested_port + limit - 1}: "
        f"{last_err}"
    )


class LiveSseHmacUpdateServer:
    """Protocol-compatible HTTP + SSE + HMAC-SHA256 OTA update server (v1/ABI v2)."""

    def __init__(
        self,
        *,
        host: str = "127.0.0.1",
        port: int = 0,
        max_port_scan: int = DEFAULT_PORT_SCAN_LIMIT,
        signing_key: bytes = DEFAULT_SIGNING_KEY.encode("utf-8"),
        heartbeat_sec: float = 15.0,
    ) -> None:
        self.host = host
        self.requested_port = port
        self.max_port_scan = max_port_scan
        self.signing_key = signing_key
        self.heartbeat_sec = heartbeat_sec
        self._lock = threading.Lock()
        self._shutdown_event = threading.Event()
        self._blobs: dict[str, bytes] = {}
        self._manifests: dict[tuple[str, str], dict[str, Any]] = {}
        self._manifest_bytes: dict[tuple[str, str], bytes] = {}
        self._events: dict[tuple[str, str], list[tuple[int, dict[str, Any]]]] = {}
        self._subscribers: dict[tuple[str, str], set[queue.Queue[tuple[int, dict[str, Any]] | None]]] = {}
        self._httpd: ThreadingHTTPServer | None = None
        self._thread: threading.Thread | None = None
        self._actual_port: int = 0

    @property
    def port(self) -> int:
        if self._httpd is None:
            raise RuntimeError("LiveSseHmacUpdateServer is not started")
        return self._actual_port

    @property
    def base_url(self) -> str:
        return f"http://{self.host}:{self.port}"

    def publish_release(
        self,
        *,
        project: str,
        channel: str,
        wasm_bytes: bytes,
        version: str = "0.10.10",
        signing_key: bytes | None = None,
    ) -> dict[str, Any]:
        """Store `wasm_bytes`, sign a monotonic ABI v2 manifest, and broadcast `release.activated`."""
        key_bytes = signing_key if signing_key is not None else self.signing_key
        blob_sha = sha256_hex(wasm_bytes)
        channel_key = (project, channel)
        with self._lock:
            self._blobs[blob_sha] = wasm_bytes
            prev_manifest = self._manifests.get(channel_key)
            prev_seq = int(prev_manifest["release_seq"]) if prev_manifest else 0
            next_seq = prev_seq + 1
            artifact_key = f"hot-update@{version}"
            manifest: dict[str, Any] = {
                "manifest_schema": 1,
                "project": project,
                "channel": channel,
                "track": "abi2-wasm",
                "release_seq": next_seq,
                "rollback_of": None,
                "delivery_mode": "WasmComponent",
                "min_host_abi": 2,
                "max_host_abi": 2,
                "required_capabilities": [],
                "artifacts": {
                    artifact_key: {
                        "module_id": "hot-update",
                        "version": version,
                        "sha256": blob_sha,
                        "size_bytes": len(wasm_bytes),
                        "kind": "WasmComponent",
                        "interface_id": "euv:full-app/v2",
                        "interface_version": 2,
                        "state_schema_version": 1,
                        "min_host_abi": 2,
                        "max_host_abi": 2,
                        "required_capabilities": [],
                        "entrypoint": "euv_app_init",
                        "dependencies": [],
                    }
                },
                "routes": {
                    "/": {
                        "route": "/",
                        "entry_module": artifact_key,
                        "slot_bindings": {},
                        "transitive_hashes": [blob_sha],
                    }
                },
                "created_at_unix": int(time.time()),
                "signature": "",
            }
            signed_manifest = sign_manifest_dict(manifest, key_bytes)
            manifest_raw = json.dumps(
                signed_manifest, separators=(",", ":"), ensure_ascii=False
            ).encode("utf-8")
            manifest_sha = sha256_hex(manifest_raw)
            self._manifests[channel_key] = signed_manifest
            self._manifest_bytes[channel_key] = manifest_raw
            server_url = self.base_url if self._httpd is not None else f"http://{self.host}:{self.requested_port}"
            event_payload = {
                "event_schema": 1,
                "project": project,
                "channel": channel,
                "track": "abi2-wasm",
                "from_release": prev_seq,
                "to_release": next_seq,
                "affected_routes": ["/"],
                "manifest_sha256": manifest_sha,
                "server_url": server_url,
                "advertised_urls": [server_url],
            }
            event_list = self._events.setdefault(channel_key, [])
            event_list.append((next_seq, event_payload))
            if len(event_list) > 256:
                del event_list[:-256]
            subscribers = list(self._subscribers.get(channel_key, ()))
        for sub_q in subscribers:
            sub_q.put((next_seq, event_payload))
        return {
            "from_release": prev_seq,
            "to_release": next_seq,
            "manifest_sha256": manifest_sha,
            "blob_sha256": blob_sha,
            "scope": "app",
            "host_abi": 2,
        }

    def start(self) -> "LiveSseHmacUpdateServer":
        parent = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, format: str, *args: Any) -> None:
                return

            def _send_bytes(
                self,
                status: int,
                content_type: str,
                body: bytes,
                *,
                extra_headers: dict[str, str] | None = None,
                head_only: bool = False,
            ) -> None:
                self.send_response(status)
                self.send_header("Content-Type", content_type)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Connection", "close")
                if extra_headers:
                    for key, value in extra_headers.items():
                        self.send_header(key, value)
                self.end_headers()
                if not head_only and body:
                    self.wfile.write(body)
                self.close_connection = True

            def _handle_sse(self, project: str, channel: str, query: dict[str, list[str]]) -> None:
                raw_cursor = self.headers.get("Last-Event-ID")
                if raw_cursor is None:
                    vals = query.get("last_event_id")
                    raw_cursor = vals[0] if vals else None
                cursor: int | None = None
                if raw_cursor is not None and raw_cursor.strip().isdigit():
                    cursor = int(raw_cursor.strip())

                channel_key = (project, channel)
                sub_q: queue.Queue[tuple[int, dict[str, Any]] | None] = queue.Queue()
                with parent._lock:
                    parent._subscribers.setdefault(channel_key, set()).add(sub_q)
                    replay = (
                        [
                            item
                            for item in parent._events.get(channel_key, [])
                            if item[0] > cursor
                        ]
                        if cursor is not None
                        else []
                    )

                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream")
                self.send_header("Cache-Control", "no-cache, no-transform")
                self.send_header("X-Accel-Buffering", "no")
                self.send_header("Connection", "close")
                self.end_headers()
                self.close_connection = True

                last_sent = 0
                try:
                    self.wfile.write(b": connected\n\n")
                    self.wfile.flush()
                    for ev_id, payload in replay:
                        frame = (
                            f"id: {ev_id}\n"
                            f"event: release.activated\n"
                            f"data: {json.dumps(payload, separators=(',', ':'))}\n\n"
                        ).encode("utf-8")
                        self.wfile.write(frame)
                        self.wfile.flush()
                        if ev_id > last_sent:
                            last_sent = ev_id

                    while not parent._shutdown_event.is_set():
                        try:
                            item = sub_q.get(timeout=min(0.25, parent.heartbeat_sec))
                        except queue.Empty:
                            continue
                        if item is None:
                            break
                        ev_id, payload = item
                        if ev_id <= last_sent:
                            continue
                        frame = (
                            f"id: {ev_id}\n"
                            f"event: release.activated\n"
                            f"data: {json.dumps(payload, separators=(',', ':'))}\n\n"
                        ).encode("utf-8")
                        self.wfile.write(frame)
                        self.wfile.flush()
                        last_sent = ev_id
                except (BrokenPipeError, ConnectionResetError, OSError):
                    pass
                finally:
                    with parent._lock:
                        subs = parent._subscribers.get(channel_key)
                        if subs is not None:
                            subs.discard(sub_q)

            def _dispatch(self, *, head_only: bool) -> None:
                parsed = urlsplit(self.path)
                path = parsed.path
                query = parse_qs(parsed.query)

                if path == "/healthz":
                    with parent._lock:
                        channels = [
                            {
                                "project": p,
                                "channel": c,
                                "active_release_seq": m["release_seq"],
                            }
                            for (p, c), m in parent._manifests.items()
                        ]
                        body = json.dumps(
                            {
                                "status": "ok",
                                "running": True,
                                "blob_count": len(parent._blobs),
                                "blob_total_bytes": sum(len(b) for b in parent._blobs.values()),
                                "channel_count": len(channels),
                                "channels": channels,
                                "timestamp_unix": int(time.time()),
                            }
                        ).encode("utf-8")
                    self._send_bytes(
                        200, "application/json; charset=utf-8", body, head_only=head_only
                    )
                    return

                if path.startswith("/v1/blobs/"):
                    blob_sha = path[len("/v1/blobs/") :]
                    if not _HEX64_RE.fullmatch(blob_sha):
                        self._send_bytes(
                            400,
                            "application/json; charset=utf-8",
                            b'{"error":"bad_request"}',
                            head_only=head_only,
                        )
                        return
                    with parent._lock:
                        blob = parent._blobs.get(blob_sha)
                    if blob is None:
                        self._send_bytes(
                            404,
                            "application/json; charset=utf-8",
                            b'{"error":"not_found"}',
                            head_only=head_only,
                        )
                        return
                    common_hdrs = {
                        "Cache-Control": "public, max-age=31536000, immutable",
                        "ETag": f'"{blob_sha}"',
                        "Accept-Ranges": "bytes",
                    }
                    if etag_matches_if_none_match(self.headers.get("If-None-Match"), blob_sha):
                        self._send_bytes(
                            304,
                            "application/octet-stream",
                            b"",
                            extra_headers=common_hdrs,
                            head_only=True,
                        )
                        return
                    parsed_range = parse_http_byte_range(self.headers.get("Range"), len(blob))
                    if parsed_range.kind == "invalid":
                        hdrs = dict(common_hdrs)
                        hdrs["Content-Range"] = f"bytes */{len(blob)}"
                        self._send_bytes(
                            416,
                            "application/json; charset=utf-8",
                            b'{"error":"range_not_satisfiable"}',
                            extra_headers=hdrs,
                            head_only=head_only,
                        )
                        return
                    if parsed_range.kind == "slice":
                        chunk = blob[parsed_range.start : parsed_range.end + 1]
                        hdrs = dict(common_hdrs)
                        hdrs["Content-Range"] = (
                            f"bytes {parsed_range.start}-{parsed_range.end}/{len(blob)}"
                        )
                        self._send_bytes(
                            206,
                            "application/octet-stream",
                            chunk,
                            extra_headers=hdrs,
                            head_only=head_only,
                        )
                        return
                    self._send_bytes(
                        200,
                        "application/octet-stream",
                        blob,
                        extra_headers=common_hdrs,
                        head_only=head_only,
                    )
                    return

                parts = [seg for seg in path.split("/") if seg]
                if len(parts) == 6 and parts[0] == "v1" and parts[1] == "projects" and parts[3] == "channels":
                    project, channel, endpoint = parts[2], parts[4], parts[5]
                    if endpoint == "manifest":
                        with parent._lock:
                            raw_manifest = parent._manifest_bytes.get((project, channel))
                        if raw_manifest is None:
                            self._send_bytes(
                                404,
                                "application/json; charset=utf-8",
                                b'{"error":"not_found"}',
                                head_only=head_only,
                            )
                            return
                        etag = sha256_hex(raw_manifest)
                        hdrs = {
                            "Cache-Control": "no-cache",
                            "ETag": f'"{etag}"',
                            "X-Euv-Update-Scope": "app",
                            "X-Euv-Host-Abi": "2",
                        }
                        if etag_matches_if_none_match(self.headers.get("If-None-Match"), etag):
                            self._send_bytes(
                                304,
                                "application/json; charset=utf-8",
                                b"",
                                extra_headers=hdrs,
                                head_only=True,
                            )
                            return
                        self._send_bytes(
                            200,
                            "application/json; charset=utf-8",
                            raw_manifest,
                            extra_headers=hdrs,
                            head_only=head_only,
                        )
                        return
                    if endpoint == "events" and not head_only:
                        self._handle_sse(project, channel, query)
                        return

                self._send_bytes(
                    404,
                    "application/json; charset=utf-8",
                    b'{"error":"not_found"}',
                    head_only=head_only,
                )

            def do_GET(self) -> None:
                self._dispatch(head_only=False)

            def do_HEAD(self) -> None:
                self._dispatch(head_only=True)

        self._shutdown_event.clear()
        self._httpd, self._actual_port = bind_http_server_with_port_scan(
            self.host,
            self.requested_port,
            Handler,
            max_port_scan=self.max_port_scan,
        )
        self._thread = threading.Thread(
            target=self._httpd.serve_forever,
            kwargs={"poll_interval": 0.05},
            daemon=True,
            name="live-sse-hmac-update-server",
        )
        self._thread.start()
        return self

    def close(self) -> None:
        self._shutdown_event.set()
        with self._lock:
            all_subs = [q for subs in self._subscribers.values() for q in subs]
        for sub_q in all_subs:
            sub_q.put(None)
        if self._httpd is not None:
            self._httpd.shutdown()
            self._httpd.server_close()
            self._httpd = None
        if self._thread is not None:
            self._thread.join(timeout=5.0)
            self._thread = None

    def __enter__(self) -> "LiveSseHmacUpdateServer":
        return self.start()

    def __exit__(self, *_exc: Any) -> None:
        self.close()


class SseClientStream:
    """Minimal raw-socket HTTP/1.1 SSE client supporting both chunked and identity streams."""

    def __init__(
        self,
        url: str,
        *,
        last_event_id: str | None = None,
        connect_timeout: float = 5.0,
    ) -> None:
        self.url = url
        self.last_event_id = last_event_id
        self.connect_timeout = connect_timeout
        self.status_code: int = 0
        self.headers: dict[str, str] = {}
        self._sock: socket.socket | None = None
        self._raw_buf = bytearray()
        self._decoded_buf = bytearray()
        self._chunked = False
        self._chunk_remaining: int | None = None
        self._eof = False

    def connect(self) -> "SseClientStream":
        parsed = urlsplit(self.url)
        host = parsed.hostname or "127.0.0.1"
        port = parsed.port or 80
        path = parsed.path or "/"
        if parsed.query:
            path = f"{path}?{parsed.query}"
        sock = socket.create_connection((host, port), timeout=self.connect_timeout)
        self._sock = sock
        req_lines = [
            f"GET {path} HTTP/1.1",
            f"Host: {host}:{port}",
            "Accept: text/event-stream",
            "Cache-Control: no-cache",
            "Connection: close",
        ]
        if self.last_event_id is not None:
            req_lines.append(f"Last-Event-ID: {self.last_event_id}")
        req_bytes = ("\r\n".join(req_lines) + "\r\n\r\n").encode("utf-8")
        sock.sendall(req_bytes)

        deadline = time.monotonic() + self.connect_timeout
        while b"\r\n\r\n" not in self._raw_buf:
            self._recv_more(deadline)
        header_end = self._raw_buf.index(b"\r\n\r\n")
        header_block = bytes(self._raw_buf[:header_end]).decode("iso-8859-1")
        del self._raw_buf[: header_end + 4]

        lines = header_block.split("\r\n")
        status_parts = lines[0].split(" ", 2)
        if len(status_parts) < 2:
            raise RuntimeError(f"malformed HTTP status line: {lines[0]!r}")
        self.status_code = int(status_parts[1])
        for line in lines[1:]:
            if ":" in line:
                k, v = line.split(":", 1)
                self.headers[k.strip().lower()] = v.strip()
        self._chunked = "chunked" in self.headers.get("transfer-encoding", "").lower()
        return self

    def _recv_more(self, deadline: float) -> None:
        if self._sock is None:
            raise EOFError("SSE socket is closed")
        rem = deadline - time.monotonic()
        if rem <= 0:
            raise TimeoutError("timed out waiting for SSE data")
        self._sock.settimeout(rem)
        try:
            chunk = self._sock.recv(4096)
        except socket.timeout as exc:
            raise TimeoutError("timed out reading SSE stream") from exc
        if not chunk:
            self._eof = True
            raise EOFError("SSE stream closed by server")
        self._raw_buf.extend(chunk)

    def _pump_decoded(self, deadline: float) -> bool:
        if not self._chunked:
            if not self._raw_buf:
                try:
                    self._recv_more(deadline)
                except EOFError:
                    return False
            self._decoded_buf.extend(self._raw_buf)
            self._raw_buf.clear()
            return True

        # Chunked transfer decoding
        while True:
            if self._chunk_remaining is None:
                crlf_idx = self._raw_buf.find(b"\r\n")
                if crlf_idx == -1:
                    try:
                        self._recv_more(deadline)
                    except EOFError:
                        return False
                    continue
                size_line = bytes(self._raw_buf[:crlf_idx]).split(b";", 1)[0].strip()
                del self._raw_buf[: crlf_idx + 2]
                if not size_line:
                    continue
                chunk_len = int(size_line, 16)
                if chunk_len == 0:
                    self._eof = True
                    return False
                self._chunk_remaining = chunk_len

            if self._chunk_remaining > 0:
                if not self._raw_buf:
                    try:
                        self._recv_more(deadline)
                    except EOFError:
                        return False
                take = min(self._chunk_remaining, len(self._raw_buf))
                self._decoded_buf.extend(self._raw_buf[:take])
                del self._raw_buf[:take]
                self._chunk_remaining -= take
                if self._chunk_remaining == 0:
                    # Consume trailing CRLF after chunk payload
                    while len(self._raw_buf) < 2:
                        try:
                            self._recv_more(deadline)
                        except EOFError:
                            break
                    if self._raw_buf[:2] == b"\r\n":
                        del self._raw_buf[:2]
                    self._chunk_remaining = None
                return True

    def _read_line(self, deadline: float) -> str | None:
        while True:
            nl = self._decoded_buf.find(b"\n")
            if nl != -1:
                line = bytes(self._decoded_buf[:nl]).rstrip(b"\r").decode("utf-8", "replace")
                del self._decoded_buf[: nl + 1]
                return line
            if self._eof:
                if self._decoded_buf:
                    line = bytes(self._decoded_buf).rstrip(b"\r").decode("utf-8", "replace")
                    self._decoded_buf.clear()
                    return line
                return None
            if not self._pump_decoded(deadline):
                if self._decoded_buf:
                    line = bytes(self._decoded_buf).rstrip(b"\r").decode("utf-8", "replace")
                    self._decoded_buf.clear()
                    return line
                return None

    def wait_connected_comment(self, timeout: float = 5.0) -> str:
        """Read until an initial SSE comment (e.g. `: connected`) arrives."""
        deadline = time.monotonic() + timeout
        while True:
            line = self._read_line(deadline)
            if line is None:
                raise EOFError("SSE stream closed before connected comment")
            if line.startswith(":"):
                return line[1:].strip()

    def read_next_event(self, timeout: float = 10.0) -> SseEvent:
        """Read the next complete SSE event frame (`id`, `event`, `data`)."""
        deadline = time.monotonic() + timeout
        event_id: str | None = None
        event_name = "message"
        data_lines: list[str] = []

        while True:
            line = self._read_line(deadline)
            if line is None:
                if data_lines:
                    return SseEvent(
                        event_id=event_id,
                        event=event_name,
                        data="\n".join(data_lines),
                    )
                raise EOFError("SSE stream closed before next event")
            if line == "":
                if data_lines:
                    return SseEvent(
                        event_id=event_id,
                        event=event_name,
                        data="\n".join(data_lines),
                    )
                continue
            if line.startswith(":"):
                continue
            if ":" in line:
                field_name, field_val = line.split(":", 1)
                if field_val.startswith(" "):
                    field_val = field_val[1:]
            else:
                field_name, field_val = line, ""
            if field_name == "id":
                event_id = field_val
            elif field_name == "event":
                event_name = field_val
            elif field_name == "data":
                data_lines.append(field_val)

    def close(self) -> None:
        if self._sock is not None:
            try:
                self._sock.close()
            except OSError:
                pass
            self._sock = None

    def __enter__(self) -> "SseClientStream":
        return self.connect()

    def __exit__(self, *_exc: Any) -> None:
        self.close()


# ---------------------------------------------------------------------------
# Workspace detection & Cargo helpers
# ---------------------------------------------------------------------------


def detect_repo_root(explicit: str | None = None) -> Path:
    """Locate the `euv-agent` workspace root directory."""
    if explicit:
        root = Path(explicit).expanduser().resolve()
        if not (root / "Cargo.toml").is_file():
            raise ValueError(f"--repo-root does not contain Cargo.toml: {root}")
        return root
    script_candidate = Path(__file__).resolve().parents[2]
    if (script_candidate / "Cargo.toml").is_file() and (script_candidate / "app").is_dir():
        return script_candidate
    cwd = Path.cwd().resolve()
    for candidate in (cwd, *cwd.parents):
        if (candidate / "Cargo.toml").is_file() and (candidate / "app/Cargo.toml").is_file():
            return candidate
    raise ValueError("unable to locate euv-agent repository root; pass --repo-root")


def detect_euv_root(repo_root: Path, explicit: str | None = None) -> Path | None:
    """Locate sibling `euv` repository root when available."""
    if explicit:
        candidate = Path(explicit).expanduser().resolve()
        if not (candidate / "Cargo.toml").is_file():
            raise ValueError(f"--euv-root does not contain Cargo.toml: {candidate}")
        return candidate
    env_val = os.environ.get("EUV_REPO_ROOT", "").strip()
    if env_val:
        candidate = Path(env_val).expanduser().resolve()
        if (candidate / "Cargo.toml").is_file():
            return candidate
    sibling = (repo_root.parent / "euv").resolve()
    if (sibling / "Cargo.toml").is_file():
        return sibling
    return None


def read_workspace_version_static(repo_root: Path) -> str:
    """Read `[workspace.package] version` from Cargo.toml without spawning Cargo (Python 3.10+)."""
    manifest_path = repo_root / "Cargo.toml"
    text = manifest_path.read_text(encoding="utf-8")
    try:
        import tomllib  # type: ignore[import-not-found]

        data = tomllib.loads(text)
        version = data.get("workspace", {}).get("package", {}).get("version")
        if isinstance(version, str) and re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
            return version
    except ImportError:
        pass
    ws_section = re.search(
        r"(?ms)^\[workspace\.package\]\s*(.*?)(?:^\[|\Z)",
        text,
    )
    if ws_section:
        ver_match = re.search(r'(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"', ws_section.group(1))
        if ver_match:
            return ver_match.group(1)
    raise ValueError(f"unable to read workspace version from {manifest_path}")


def workspace_has_profile(repo_root: Path, profile_name: str) -> bool:
    """Return True if `[profile.<profile_name>]` is declared in `<repo_root>/Cargo.toml`."""
    text = (repo_root / "Cargo.toml").read_text(encoding="utf-8")
    return bool(re.search(rf"(?m)^\[profile\.{re.escape(profile_name)}\]\s*$", text))


def bump_synthetic_release_version(current_version: str) -> str:
    """Return a strictly higher synthetic SemVer (`99.<minor>.<patch+1>`) for mock release checks."""
    parts = current_version.split(".")
    if len(parts) == 3 and all(p.isdigit() for p in parts):
        return f"99.{int(parts[1])}.{int(parts[2]) + 1}"
    return "99.0.1"


def isolated_cargo_test_env(
    base_env: dict[str, str],
    sandbox_root: Path,
    extra_env: dict[str, str] | None = None,
) -> dict[str, str]:
    """Build an isolated environment for Cargo tests without polluting user HOME or agent state."""
    tmp_dir = sandbox_root / "tmp"
    home_dir = sandbox_root / "home"
    agent_home = home_dir / ".euv-agent"
    xdg_config = home_dir / ".config"
    xdg_data = home_dir / ".local" / "share"
    xdg_cache = home_dir / ".cache"
    for directory in (tmp_dir, home_dir, agent_home, xdg_config, xdg_data, xdg_cache):
        directory.mkdir(parents=True, exist_ok=True)
    env = dict(base_env)
    if base_env.get("HOME"):
        env.setdefault("RUSTUP_HOME", str(Path(base_env["HOME"]) / ".rustup"))
        env.setdefault("CARGO_HOME", str(Path(base_env["HOME"]) / ".cargo"))
    env["CARGO_INCREMENTAL"] = "0"
    env["RUST_TEST_THREADS"] = "1"
    env["TMPDIR"] = str(tmp_dir)
    env["TEMP"] = str(tmp_dir)
    env["TMP"] = str(tmp_dir)
    env["HOME"] = str(home_dir)
    env["USERPROFILE"] = str(home_dir)
    env["EUV_AGENT_HOME"] = str(agent_home)
    env["XDG_CONFIG_HOME"] = str(xdg_config)
    env["XDG_DATA_HOME"] = str(xdg_data)
    env["XDG_CACHE_HOME"] = str(xdg_cache)
    env["APPDATA"] = str(xdg_config)
    env["LOCALAPPDATA"] = str(xdg_data)
    if extra_env:
        env.update(extra_env)
    return env


def parse_cargo_test_counts(output: str) -> dict[str, int]:
    """Extract total passed/failed/ignored counts from Cargo libtest output."""
    passed = 0
    failed = 0
    ignored = 0
    for match in _CARGO_RESULT_RE.finditer(output):
        passed += int(match.group(2))
        failed += int(match.group(3))
        ignored += int(match.group(4))
    return {"passed": passed, "failed": failed, "ignored": ignored}


def find_euv_cli_binary(euv_root: Path | None) -> Path | None:
    """Locate a pre-built `euv` CLI executable from sibling `euv` repo or PATH."""
    exe_name = "euv.exe" if os.name == "nt" else "euv"
    env_bin = os.environ.get("EUV_CLI_BIN", "").strip()
    if env_bin:
        cand = Path(env_bin).expanduser().resolve()
        if cand.is_file() and os.access(cand, os.X_OK):
            return cand
    if euv_root is not None:
        for rel in (
            f"target/cli-fast/{exe_name}",
            f"target/release/{exe_name}",
            f"target/debug/{exe_name}",
        ):
            cand = euv_root / rel
            if cand.is_file() and os.access(cand, os.X_OK):
                return cand
    which_bin = shutil.which(exe_name)
    if which_bin:
        return Path(which_bin).resolve()
    return None


def parse_cargo_wasm_artifact_from_json(stdout: str) -> Path | None:
    """Extract the compiled `.wasm` cdylib path from `cargo build --message-format=json` output."""
    for line in stdout.splitlines():
        text = line.strip()
        if not text.startswith("{"):
            continue
        try:
            msg = json.loads(text)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") != "compiler-artifact":
            continue
        target = msg.get("target", {})
        if target.get("name") not in ("euv_agent_app", "euv-agent-app"):
            continue
        for filename in msg.get("filenames", []):
            if str(filename).endswith(".wasm"):
                return Path(str(filename))
    return None


# ---------------------------------------------------------------------------
# Stage 1: Real guest WASM build + ABI v2 binary inspection + fixture staging
# ---------------------------------------------------------------------------


def stage_build_real_guest_wasm(
    *,
    repo_root: Path,
    version: str,
    staging_dir: Path,
    tracker: ProcessTracker,
    timeout: float,
    skip_wasm_build: bool,
    wasm_artifact: str | None,
    wasm_profile: str,
    euv_root: Path | None = None,
) -> tuple[StageResult, StagedGuestArtifacts | None]:
    """Build or load real `euv-agent-app` guest WASM, verify ABI v2 exports, and package fixtures."""
    started = time.monotonic()
    checks: list[dict[str, Any]] = []
    metrics: dict[str, Any] = {
        "skip_wasm_build": skip_wasm_build,
        "wasm_profile": wasm_profile,
    }
    try:
        if skip_wasm_build:
            source_wasm: Path | None = None
            if wasm_artifact:
                source_wasm = Path(wasm_artifact).expanduser().resolve()
            else:
                target_root = Path(
                    os.environ.get("CARGO_TARGET_DIR", str(repo_root / "target"))
                )
                for prof_dir in (wasm_profile, "release", "fast", "debug"):
                    cand = target_root / "wasm32-unknown-unknown" / prof_dir / "euv_agent_app.wasm"
                    if cand.is_file():
                        source_wasm = cand
                        break
            if source_wasm is None or not source_wasm.is_file():
                raise FileNotFoundError(
                    "--skip-wasm-build requested, but no pre-built guest .wasm artifact was found "
                    "(pass --wasm-artifact <path>)"
                )
            checks.append({"check": "locate_prebuilt_wasm", "ok": True, "path": str(source_wasm)})
        else:
            euv_bin = find_euv_cli_binary(euv_root)
            release_version_preview = bump_synthetic_release_version(version)
            env = os.environ.copy()
            env["CARGO_INCREMENTAL"] = "0"
            if euv_bin is not None and wasm_profile == "release":
                staging_dir.mkdir(parents=True, exist_ok=True)
                built_guest_out = staging_dir / f"euv-agent-{release_version_preview}-guest.raw.wasm"
                cmd = [
                    str(euv_bin),
                    "update",
                    "build-guest",
                    "--package",
                    "euv-agent-app",
                    "--version",
                    release_version_preview,
                    "--out",
                    str(built_guest_out),
                    "--json",
                ]
                code, stdout, stderr = tracker.run_capture(
                    cmd,
                    cwd=repo_root,
                    env=env,
                    timeout=timeout,
                )
                if code != 0:
                    tail = "\n".join((stderr or stdout).splitlines()[-25:])
                    raise RuntimeError(f"euv update build-guest failed (exit {code}):\n{tail}")
                source_wasm = built_guest_out
                if not source_wasm.is_file():
                    raise FileNotFoundError(f"built guest WASM missing at {source_wasm}")
                checks.append(
                    {
                        "check": "euv_build_guest_wasm",
                        "ok": True,
                        "command": shlex.join(cmd),
                        "artifact": str(source_wasm),
                    }
                )
            else:
                cmd = [
                    "cargo",
                    "build",
                    "-p",
                    "euv-agent-app",
                    "--lib",
                    "--no-default-features",
                    "--features",
                    "guest-wasm",
                    "--target",
                    "wasm32-unknown-unknown",
                    "--message-format=json-render-diagnostics",
                ]
                if wasm_profile == "release":
                    cmd.append("--release")
                elif wasm_profile != "dev":
                    cmd.extend(["--profile", wasm_profile])

                code, stdout, stderr = tracker.run_capture(
                    cmd,
                    cwd=repo_root,
                    env=env,
                    timeout=timeout,
                )
                if code != 0:
                    tail = "\n".join((stderr or stdout).splitlines()[-25:])
                    raise RuntimeError(f"cargo guest-wasm build failed (exit {code}):\n{tail}")
                source_wasm = parse_cargo_wasm_artifact_from_json(stdout)
                if source_wasm is None:
                    target_root = Path(
                        os.environ.get("CARGO_TARGET_DIR", str(repo_root / "target"))
                    )
                    prof_dir = "debug" if wasm_profile == "dev" else wasm_profile
                    source_wasm = (
                        target_root / "wasm32-unknown-unknown" / prof_dir / "euv_agent_app.wasm"
                    )
                if not source_wasm.is_file():
                    raise FileNotFoundError(f"built guest WASM missing at {source_wasm}")
                checks.append(
                    {
                        "check": "cargo_build_guest_wasm",
                        "ok": True,
                        "command": shlex.join(cmd),
                        "artifact": str(source_wasm),
                    }
                )

        raw_wasm = source_wasm.read_bytes()
        inspection = validate_guest_abi_v2_wasm(raw_wasm, require_memory=True)
        checks.append(
            {
                "check": "pure_python_wasm_abi_v2_exports",
                "ok": True,
                "required_exports_verified": len(REQUIRED_GUEST_ABI_V2_EXPORTS),
                "total_exports": len(inspection.exports),
                "has_memory_export": inspection.exports.get(GUEST_MEMORY_EXPORT) == "memory",
            }
        )

        release_version = bump_synthetic_release_version(version)
        staging_dir.mkdir(parents=True, exist_ok=True)
        wasm_name = f"euv-agent-{release_version}-guest.wasm"
        wasm_gz_name = f"euv-agent-{release_version}-guest.wasm.gz"
        wasm_path = staging_dir / wasm_name
        wasm_gz_path = staging_dir / wasm_gz_name
        checksums_path = staging_dir / "SHA256SUMS.txt"
        tampered_checksums_path = staging_dir / "SHA256SUMS.tampered.txt"

        wasm_path.write_bytes(raw_wasm)
        wasm_gz_bytes = compress_wasm_gzip(raw_wasm)
        wasm_gz_path.write_bytes(wasm_gz_bytes)

        # Verify gzip decompression round-trips bit-for-bit to exact SHA-256.
        decompressed = gzip.decompress(wasm_gz_path.read_bytes())
        wasm_sha = sha256_hex(raw_wasm)
        decompressed_sha = sha256_hex(decompressed)
        if decompressed_sha != wasm_sha or decompressed != raw_wasm:
            raise RuntimeError(
                f"gzip round-trip mismatch: expected {wasm_sha}, got {decompressed_sha}"
            )
        wasm_gz_sha = sha256_hex(wasm_gz_bytes)
        checks.append(
            {
                "check": "gzip_roundtrip_sha256_identity",
                "ok": True,
                "wasm_sha256": wasm_sha,
                "wasm_gz_sha256": wasm_gz_sha,
            }
        )

        valid_sums = build_sha256sums_text(
            [(wasm_name, wasm_sha), (wasm_gz_name, wasm_gz_sha)]
        )
        checksums_path.write_text(valid_sums, encoding="utf-8")

        tampered_sums = build_sha256sums_text(
            [
                (wasm_name, tamper_sha256_hex(wasm_sha)),
                (wasm_gz_name, tamper_sha256_hex(wasm_gz_sha)),
            ]
        )
        tampered_checksums_path.write_text(tampered_sums, encoding="utf-8")

        ok_valid, _ = verify_file_against_sha256sums(wasm_gz_path, valid_sums)
        ok_tampered, _ = verify_file_against_sha256sums(wasm_gz_path, tampered_sums)
        if not ok_valid or ok_tampered:
            raise RuntimeError("SHA256SUMS valid/tampered fixture sanity check failed")
        checks.append({"check": "sha256sums_valid_and_tampered_fixtures", "ok": True})

        ratio = round(len(wasm_gz_bytes) / max(1, len(raw_wasm)), 4)
        metrics.update(
            {
                "source_wasm": str(source_wasm),
                "wasm_bytes": len(raw_wasm),
                "wasm_gz_bytes": len(wasm_gz_bytes),
                "gzip_ratio": ratio,
                "wasm_sha256": wasm_sha,
                "wasm_gz_sha256": wasm_gz_sha,
                "export_count": len(inspection.exports),
                "release_version": release_version,
            }
        )
        artifacts = StagedGuestArtifacts(
            version=version,
            release_version=release_version,
            wasm_path=wasm_path,
            wasm_gz_path=wasm_gz_path,
            checksums_path=checksums_path,
            tampered_checksums_path=tampered_checksums_path,
            wasm_sha256=wasm_sha,
            wasm_gz_sha256=wasm_gz_sha,
            wasm_size=len(raw_wasm),
            wasm_gz_size=len(wasm_gz_bytes),
            inspection=inspection,
        )
        return (
            StageResult(
                name="build_real_guest_wasm",
                status="passed",
                duration_sec=round(time.monotonic() - started, 3),
                metrics=metrics,
                checks=checks,
            ),
            artifacts,
        )
    except Exception as exc:
        return (
            StageResult(
                name="build_real_guest_wasm",
                status="failed",
                duration_sec=round(time.monotonic() - started, 3),
                metrics=metrics,
                checks=checks,
                error=str(exc),
            ),
            None,
        )


# ---------------------------------------------------------------------------
# Stage 2: Local GitHub Release server + Range resume + Cargo updater tests
# ---------------------------------------------------------------------------


def stage_local_github_release_server_e2e(
    *,
    repo_root: Path,
    artifacts: StagedGuestArtifacts,
    work_dir: Path,
    tracker: ProcessTracker,
    timeout: float,
    skip_cargo_tests: bool = False,
) -> StageResult:
    """Verify GitHub Releases API, Range resume across mid-stream drop, tamper rejection, and Rust tests."""
    started = time.monotonic()
    checks: list[dict[str, Any]] = []
    metrics: dict[str, Any] = {}

    wasm_bytes = artifacts.wasm_path.read_bytes()
    wasm_gz_bytes = artifacts.wasm_gz_path.read_bytes()
    checksums_bytes = artifacts.checksums_path.read_bytes()
    tampered_bytes = artifacts.tampered_checksums_path.read_bytes()

    server = MockGitHubReleaseServer(
        release_version=artifacts.release_version,
        repo_slug=DEFAULT_REPO_SLUG,
        assets={
            artifacts.wasm_path.name: (wasm_bytes, "application/wasm"),
            artifacts.wasm_gz_path.name: (wasm_gz_bytes, "application/gzip"),
            "SHA256SUMS.txt": (checksums_bytes, "text/plain; charset=utf-8"),
        },
        tampered_checksums_bytes=tampered_bytes,
        flaky_drop_after_bytes=max(1, min(len(wasm_gz_bytes) // 3, 65536)),
    )

    try:
        with server:
            metrics["mock_server_url"] = server.base_url

            # 2a. Releases API + `.wasm.gz` preference over `.wasm`
            status, _, body = http_request_bytes(
                f"{server.base_url}/repos/{DEFAULT_REPO_SLUG}/releases"
            )
            if status != 200:
                raise RuntimeError(f"mock releases API returned HTTP {status}")
            releases = json.loads(body.decode("utf-8"))
            if not isinstance(releases, list) or not releases:
                raise RuntimeError("mock releases API returned empty list")
            release_assets = releases[0].get("assets", [])
            preferred = select_preferred_guest_asset(release_assets)
            if preferred is None or not str(preferred["name"]).endswith("-guest.wasm.gz"):
                raise RuntimeError(
                    f"expected preferred guest asset to end with -guest.wasm.gz, got {preferred!r}"
                )
            checks.append(
                {
                    "check": "releases_api_prefers_wasm_gz",
                    "ok": True,
                    "selected_asset": preferred["name"],
                    "advertised_assets": [a["name"] for a in release_assets],
                }
            )

            # 2b. Mid-stream TCP drop on attempt 1 + clean HTTP 206 Range resume on attempt 2
            dl_dir = work_dir / "stage2-downloads"
            dl_dir.mkdir(parents=True, exist_ok=True)
            flaky_url = f"{server.base_url}/flaky/assets/{artifacts.wasm_gz_path.name}"
            resumed_dest = dl_dir / artifacts.wasm_gz_path.name
            dl_res = resumable_http_download(flaky_url, resumed_dest)
            if dl_res.attempts < 2 or 206 not in dl_res.http_statuses or dl_res.resumed_from_offset <= 0:
                raise RuntimeError(
                    f"expected mid-stream drop + 206 Range resume, got {dl_res!r}"
                )
            if dl_res.sha256 != artifacts.wasm_gz_sha256:
                raise RuntimeError(
                    f"resumed .wasm.gz SHA-256 mismatch: {dl_res.sha256} != {artifacts.wasm_gz_sha256}"
                )
            decompressed = gzip.decompress(resumed_dest.read_bytes())
            if sha256_hex(decompressed) != artifacts.wasm_sha256:
                raise RuntimeError("decompressed resumed .wasm.gz does not match Stage 1 WASM")
            validate_guest_abi_v2_wasm(decompressed, require_memory=True)
            checks.append(
                {
                    "check": "midstream_drop_and_range_206_resume",
                    "ok": True,
                    "attempts": dl_res.attempts,
                    "resumed_from_offset": dl_res.resumed_from_offset,
                    "http_statuses": list(dl_res.http_statuses),
                    "bytes_written": dl_res.bytes_written,
                }
            )

            # 2c. HTTP 416 Range Not Satisfiable
            asset_url = f"{server.base_url}/assets/{artifacts.wasm_gz_path.name}"
            st_416, hdrs_416, _ = http_request_bytes(
                asset_url,
                headers={"Range": f"bytes={len(wasm_gz_bytes) + 1024}-"},
            )
            if st_416 != 416 or f"*/{len(wasm_gz_bytes)}" not in hdrs_416.get("content-range", ""):
                raise RuntimeError(
                    f"expected HTTP 416 with Content-Range bytes */{len(wasm_gz_bytes)}, "
                    f"got {st_416} {hdrs_416.get('content-range')!r}"
                )
            checks.append({"check": "http_416_range_not_satisfiable", "ok": True})

            # 2d. Valid & tampered SHA256SUMS.txt verification
            st_valid, _, valid_sums_b = http_request_bytes(
                f"{server.base_url}/assets/SHA256SUMS.txt"
            )
            st_tamp, _, tamp_sums_b = http_request_bytes(
                f"{server.base_url}/assets/SHA256SUMS.tampered.txt"
            )
            if st_valid != 200 or st_tamp != 200:
                raise RuntimeError(f"checksum fetch failed: valid={st_valid}, tampered={st_tamp}")
            ok_v, msg_v = verify_file_against_sha256sums(
                resumed_dest, valid_sums_b.decode("utf-8")
            )
            ok_t, msg_t = verify_file_against_sha256sums(
                resumed_dest, tamp_sums_b.decode("utf-8")
            )
            if not ok_v:
                raise RuntimeError(f"valid SHA256SUMS failed: {msg_v}")
            if ok_t:
                raise RuntimeError("tampered SHA256SUMS unexpectedly passed verification")
            checks.append(
                {
                    "check": "sha256sums_valid_pass_and_tampered_reject",
                    "ok": True,
                    "tamper_rejection_reason": msg_t,
                }
            )

            # 2e. Execute Rust runtime & app hot-update tests against real artifacts & mock server
            if skip_cargo_tests:
                checks.append(
                    {
                        "check": "cargo_hot_update_tests",
                        "ok": True,
                        "skipped": True,
                    }
                )
            else:
                use_fast = workspace_has_profile(repo_root, "fast")
                profile_args = ["--profile", "fast"] if use_fast else []
                extra_env = {
                    "EUV_AGENT_E2E_GUEST_WASM": str(artifacts.wasm_path),
                    "EUV_AGENT_E2E_GUEST_WASM_GZ": str(artifacts.wasm_gz_path),
                    "EUV_AGENT_E2E_CHECKSUMS_PATH": str(artifacts.checksums_path),
                    "EUV_AGENT_E2E_MOCK_RELEASE_URL": server.base_url,
                }
                cargo_suites: list[tuple[str, list[str]]] = [
                    (
                        "euv-agent-runtime::http_retry",
                        [
                            "cargo",
                            "test",
                            *profile_args,
                            "-p",
                            "euv-agent-runtime",
                            "--lib",
                            "tests::http_retry::",
                            "--",
                            "--test-threads=1",
                        ],
                    ),
                    (
                        "euv-agent-app::guest_hot_swap",
                        [
                            "cargo",
                            "test",
                            *profile_args,
                            "-p",
                            "euv-agent-app",
                            "--lib",
                            "tests::guest_hot_swap::",
                            "--",
                            "--test-threads=1",
                        ],
                    ),
                    (
                        "euv-agent-app::distributed_notify_hotupdate",
                        [
                            "cargo",
                            "test",
                            *profile_args,
                            "-p",
                            "euv-agent-app",
                            "--lib",
                            "tests::distributed_notify_hotupdate::",
                            "--",
                            "--test-threads=1",
                        ],
                    ),
                    (
                        "euv-agent-app::round8_features",
                        [
                            "cargo",
                            "test",
                            *profile_args,
                            "-p",
                            "euv-agent-app",
                            "--lib",
                            "tests::round8_features::",
                            "--",
                            "--test-threads=1",
                        ],
                    ),
                ]
                deadline = time.monotonic() + timeout
                cargo_summary: dict[str, Any] = {}
                for idx, (label, cmd) in enumerate(cargo_suites):
                    rem = deadline - time.monotonic()
                    if rem <= 1.0:
                        raise TimeoutError(
                            f"stage 2 timeout budget exhausted before running {label}"
                        )
                    sandbox = work_dir / f"cargo-sandbox-{idx}"
                    env = isolated_cargo_test_env(os.environ.copy(), sandbox, extra_env)
                    t0 = time.monotonic()
                    code, output, _ = tracker.run_capture(
                        cmd,
                        cwd=repo_root,
                        env=env,
                        timeout=rem,
                        merge_stderr=True,
                    )
                    counts = parse_cargo_test_counts(output)
                    elapsed = round(time.monotonic() - t0, 3)
                    cargo_summary[label] = {
                        "exit_code": code,
                        "duration_sec": elapsed,
                        **counts,
                    }
                    if code != 0:
                        tail = "\n".join(output.splitlines()[-40:])
                        raise RuntimeError(
                            f"Cargo test suite {label} failed (exit {code}):\n{tail}"
                        )
                    checks.append(
                        {
                            "check": f"cargo_test_{label}",
                            "ok": True,
                            "duration_sec": elapsed,
                            **counts,
                        }
                    )
                metrics["cargo_suites"] = cargo_summary

            metrics["mock_server_requests"] = len(server.request_log)
            return StageResult(
                name="local_github_release_server_e2e",
                status="passed",
                duration_sec=round(time.monotonic() - started, 3),
                metrics=metrics,
                checks=checks,
            )
    except Exception as exc:
        return StageResult(
            name="local_github_release_server_e2e",
            status="failed",
            duration_sec=round(time.monotonic() - started, 3),
            metrics=metrics,
            checks=checks,
            error=str(exc),
        )


# ---------------------------------------------------------------------------
# Stage 3: Live CLI SSE + HMAC-SHA256 server E2E (with port-collision check)
# ---------------------------------------------------------------------------


def _run_sse_protocol_checks(
    *,
    base_url: str,
    project: str,
    channel: str,
    signing_key: bytes,
    wasm_v1: bytes,
    wasm_v2: bytes,
    push_v1: Callable[[], dict[str, Any]],
    push_v2: Callable[[], dict[str, Any]],
    checks: list[dict[str, Any]],
) -> dict[str, Any]:
    """Execute full HTTP+SSE+HMAC protocol assertions against a live update server."""
    wasm_v1_sha = sha256_hex(wasm_v1)
    wasm_v2_sha = sha256_hex(wasm_v2)

    # 1. Verify /healthz
    st_h, _, body_h = http_request_bytes(f"{base_url}/healthz")
    if st_h != 200:
        raise RuntimeError(f"GET /healthz returned HTTP {st_h}")
    health_json = json.loads(body_h.decode("utf-8"))
    if health_json.get("status") != "ok":
        raise RuntimeError(f"GET /healthz reported unhealthy status: {health_json}")
    checks.append({"check": "healthz_ok", "ok": True, "health": health_json.get("status")})

    # 2. Publish real guest WASM v1
    pub_v1 = push_v1()
    checks.append(
        {
            "check": "publish_real_guest_wasm_v1",
            "ok": True,
            "to_release": pub_v1.get("to_release"),
        }
    )

    # 3. Fetch v1 manifest, verify HMAC-SHA256 + bad-HMAC rejection + ETag 304
    manifest_url = (
        f"{base_url}/v1/projects/{project}/channels/{channel}/manifest"
        "?protocol=1&abi=2&scope=app&mode=wasm_component"
    )
    st_m1, hdrs_m1, raw_m1 = http_request_bytes(manifest_url)
    if st_m1 != 200:
        raise RuntimeError(f"GET v1 manifest returned HTTP {st_m1}: {raw_m1!r}")
    manifest_v1 = json.loads(raw_m1.decode("utf-8"))
    if manifest_v1.get("release_seq") != 1:
        raise RuntimeError(f"expected v1 release_seq=1, got {manifest_v1.get('release_seq')!r}")
    if not verify_manifest_signature(manifest_v1, signing_key, raw_body=raw_m1):
        raise RuntimeError("v1 manifest failed valid HMAC-SHA256 signature verification")
    if verify_manifest_signature(manifest_v1, b"invalid-wrong-signing-key", raw_body=raw_m1):
        raise RuntimeError("v1 manifest unexpectedly accepted wrong HMAC key")
    tampered_m1 = dict(manifest_v1)
    tampered_m1["release_seq"] = 999
    if verify_manifest_signature(tampered_m1, signing_key):
        raise RuntimeError("tampered manifest unexpectedly passed HMAC verification")
    checks.append({"check": "manifest_v1_hmac_valid_and_bad_key_rejected", "ok": True})

    etag_m1 = hdrs_m1.get("etag", "")
    if not etag_m1:
        raise RuntimeError("manifest response missing ETag header")
    st_m1_304, _, _ = http_request_bytes(manifest_url, headers={"If-None-Match": etag_m1})
    if st_m1_304 != 304:
        raise RuntimeError(f"expected HTTP 304 on matching manifest ETag, got {st_m1_304}")
    checks.append({"check": "manifest_etag_304", "ok": True, "etag": etag_m1})

    # 4. Verify blob ETag 304, Range 206, and Range 416 on v1 blob
    blob_v1_url = f"{base_url}/v1/blobs/{wasm_v1_sha}"
    st_b1, hdrs_b1, body_b1 = http_request_bytes(blob_v1_url)
    if st_b1 != 200 or body_b1 != wasm_v1:
        raise RuntimeError(
            f"v1 blob fetch mismatch: status={st_b1}, len={len(body_b1)} vs {len(wasm_v1)}"
        )
    blob_etag = hdrs_b1.get("etag", f'"{wasm_v1_sha}"')
    st_b1_304, _, _ = http_request_bytes(blob_v1_url, headers={"If-None-Match": blob_etag})
    if st_b1_304 != 304:
        raise RuntimeError(f"expected HTTP 304 on blob ETag, got {st_b1_304}")

    slice_end = min(63, len(wasm_v1) - 1)
    st_206, hdrs_206, body_206 = http_request_bytes(
        blob_v1_url, headers={"Range": f"bytes=0-{slice_end}"}
    )
    if st_206 != 206 or body_206 != wasm_v1[: slice_end + 1]:
        raise RuntimeError(
            f"expected HTTP 206 partial blob [0..{slice_end}], got status={st_206}, len={len(body_206)}"
        )
    if f"bytes 0-{slice_end}/{len(wasm_v1)}" not in hdrs_206.get("content-range", ""):
        raise RuntimeError(f"unexpected Content-Range header: {hdrs_206.get('content-range')!r}")

    st_416, hdrs_416, _ = http_request_bytes(
        blob_v1_url, headers={"Range": f"bytes={len(wasm_v1) + 512}-"}
    )
    if st_416 != 416 or f"*/{len(wasm_v1)}" not in hdrs_416.get("content-range", ""):
        raise RuntimeError(f"expected HTTP 416 on out-of-bounds range, got {st_416}")
    checks.append({"check": "blob_etag_304_and_range_206_416", "ok": True})

    # 5. Open live SSE stream, push v2 while connected, assert live `release.activated` arrives
    events_url = (
        f"{base_url}/v1/projects/{project}/channels/{channel}/events"
        "?protocol=1&abi=2&mode=wasm_component"
    )
    with SseClientStream(events_url, connect_timeout=5.0) as live_sse:
        if live_sse.status_code != 200:
            raise RuntimeError(f"SSE connect returned HTTP {live_sse.status_code}")
        live_sse.wait_connected_comment(timeout=5.0)
        pub_v2 = push_v2()
        live_deadline = time.monotonic() + 10.0
        live_ev: SseEvent | None = None
        live_data: dict[str, Any] = {}
        while time.monotonic() < live_deadline:
            rem = max(0.1, live_deadline - time.monotonic())
            cand = live_sse.read_next_event(timeout=rem)
            if cand.event != "release.activated":
                continue
            cand_data = json.loads(cand.data)
            if cand_data.get("to_release") == 2:
                live_ev = cand
                live_data = cand_data
                break
        if live_ev is None or live_data.get("from_release") != 1:
            raise RuntimeError(
                f"did not receive live SSE v1->v2 release.activated event: last={live_data!r}"
            )
        checks.append(
            {
                "check": "live_sse_push_v2_received",
                "ok": True,
                "event_id": live_ev.event_id,
                "from_release": live_data.get("from_release"),
                "to_release": live_data.get("to_release"),
                "push_report_to_release": pub_v2.get("to_release"),
            }
        )

    # 6. Verify v2 manifest HMAC + v2 blob content
    st_m2, _, raw_m2 = http_request_bytes(manifest_url)
    if st_m2 != 200:
        raise RuntimeError(f"GET v2 manifest returned HTTP {st_m2}")
    manifest_v2 = json.loads(raw_m2.decode("utf-8"))
    if manifest_v2.get("release_seq") != 2:
        raise RuntimeError(f"expected v2 release_seq=2, got {manifest_v2.get('release_seq')!r}")
    if not verify_manifest_signature(manifest_v2, signing_key, raw_body=raw_m2):
        raise RuntimeError("v2 manifest failed HMAC-SHA256 verification")
    st_b2, _, body_b2 = http_request_bytes(f"{base_url}/v1/blobs/{wasm_v2_sha}")
    if st_b2 != 200 or body_b2 != wasm_v2:
        raise RuntimeError("v2 blob fetch did not match distinct v2 WASM artifact")
    checks.append({"check": "manifest_v2_hmac_and_blob_verified", "ok": True})

    # 7. Verify Last-Event-ID replay (cursor=1 replays event 2 immediately)
    with SseClientStream(events_url, last_event_id="1", connect_timeout=5.0) as replay_sse:
        if replay_sse.status_code != 200:
            raise RuntimeError(f"SSE replay connect returned HTTP {replay_sse.status_code}")
        replayed = replay_sse.read_next_event(timeout=5.0)
        replayed_data = json.loads(replayed.data)
        if replayed.event_id != "2" or replayed_data.get("to_release") != 2:
            raise RuntimeError(
                f"Last-Event-ID: 1 replay mismatch: id={replayed.event_id!r}, data={replayed_data!r}"
            )
        checks.append(
            {
                "check": "sse_last_event_id_replay",
                "ok": True,
                "cursor": "1",
                "replayed_id": replayed.event_id,
            }
        )

    return {
        "v1_sha256": wasm_v1_sha,
        "v2_sha256": wasm_v2_sha,
        "v2_bytes": len(wasm_v2),
    }


def _euv_cli_supports_update_server(
    euv_bin: Path,
    probe_store: Path,
    tracker: ProcessTracker,
) -> tuple[bool, str]:
    """Probe whether `euv_bin` has the `update-server` feature compiled in."""
    try:
        code, stdout, stderr = tracker.run_capture(
            [
                str(euv_bin),
                "update",
                "serve",
                "--store",
                str(probe_store),
                "--host",
                "127.0.0.1",
                "--port",
                "0",
                "--once",
            ],
            cwd=probe_store.parent,
            timeout=15.0,
        )
        combined = f"{stdout}\n{stderr}"
        if code == 0:
            return True, "ok"
        if "update-server" in combined and "without" in combined:
            return False, "euv binary compiled without update-server feature"
        return False, f"euv update serve --once failed (exit {code}): {combined.strip()[:240]}"
    except Exception as exc:
        return False, str(exc)


def stage_live_cli_sse_server_e2e(
    *,
    euv_root: Path | None,
    artifacts: StagedGuestArtifacts,
    work_dir: Path,
    tracker: ProcessTracker,
    timeout: float,
) -> StageResult:
    """Run live SSE + HMAC + port-collision E2E against `euv update serve` or Python fallback."""
    started = time.monotonic()
    checks: list[dict[str, Any]] = []
    metrics: dict[str, Any] = {}
    signing_key_str = DEFAULT_SIGNING_KEY
    signing_key_bytes = signing_key_str.encode("utf-8")

    try:
        wasm_v1 = artifacts.wasm_path.read_bytes()
        wasm_v2 = append_wasm_custom_section(
            wasm_v1,
            "euv.e2e.revision",
            f"v2-{artifacts.release_version}".encode("utf-8"),
        )
        validate_guest_abi_v2_wasm(wasm_v2, require_memory=True)
        if sha256_hex(wasm_v1) == sha256_hex(wasm_v2):
            raise RuntimeError("v2 WASM fixture must have a distinct SHA-256 digest from v1")

        stage3_dir = work_dir / "stage3-sse"
        stage3_dir.mkdir(parents=True, exist_ok=True)
        wasm_v1_file = stage3_dir / "guest-v1.wasm"
        wasm_v2_file = stage3_dir / "guest-v2.wasm"
        wasm_v1_file.write_bytes(wasm_v1)
        wasm_v2_file.write_bytes(wasm_v2)

        euv_bin = find_euv_cli_binary(euv_root)
        use_cli = False
        cli_probe_reason = "euv CLI binary not found"
        if euv_bin is not None:
            use_cli, cli_probe_reason = _euv_cli_supports_update_server(
                euv_bin,
                stage3_dir / "probe-store",
                tracker,
            )

        metrics["server_backend"] = "euv_cli" if use_cli else "python_sse_hmac_server"
        metrics["euv_cli_probe"] = cli_probe_reason

        with ExitStack() as stack:
            # Occupy a real ephemeral TCP port to verify port-collision auto-increment.
            occupier_sock, occupied_port = allocate_and_occupy_tcp_port("127.0.0.1")
            stack.callback(occupier_sock.close)

            if use_cli and euv_bin is not None:
                store_dir = stage3_dir / "cli-store"
                store_dir.mkdir(parents=True, exist_ok=True)
                serve_cmd = [
                    str(euv_bin),
                    "update",
                    "serve",
                    "--store",
                    str(store_dir),
                    "--host",
                    "127.0.0.1",
                    "--port",
                    str(occupied_port),
                    "--scope",
                    "app",
                    "--poll-ms",
                    "50",
                    "--heartbeat-ms",
                    "2000",
                ]
                proc = tracker.spawn(
                    serve_cmd,
                    cwd=stage3_dir,
                    env=os.environ.copy(),
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                )
                stack.callback(tracker.terminate, proc)

                stderr_lines: queue.Queue[str] = queue.Queue()
                captured_stderr: list[str] = []

                def drain_pipe(pipe: Any, target_q: queue.Queue[str] | None) -> None:
                    if pipe is None:
                        return
                    try:
                        for raw in iter(pipe.readline, b""):
                            line = raw.decode("utf-8", "replace").rstrip("\r\n")
                            if target_q is not None:
                                captured_stderr.append(line)
                                target_q.put(line)
                    finally:
                        try:
                            pipe.close()
                        except OSError:
                            pass

                t_err = threading.Thread(
                    target=drain_pipe, args=(proc.stderr, stderr_lines), daemon=True
                )
                t_out = threading.Thread(target=drain_pipe, args=(proc.stdout, None), daemon=True)
                t_err.start()
                t_out.start()

                base_url: str | None = None
                shifted_notice = False
                boot_deadline = time.monotonic() + min(20.0, timeout)
                while time.monotonic() < boot_deadline:
                    if proc.poll() is not None:
                        raise RuntimeError(
                            f"euv update serve exited prematurely (code {proc.returncode}): "
                            + "\n".join(captured_stderr[-10:])
                        )
                    try:
                        line = stderr_lines.get(timeout=0.1)
                    except queue.Empty:
                        continue
                    if _PORT_SHIFT_RE.search(line):
                        shifted_notice = True
                    url_match = _SERVING_URL_RE.search(line)
                    if url_match:
                        base_url = url_match.group(1).rstrip("/")
                        break

                if base_url is None:
                    raise TimeoutError(
                        "euv update serve did not emit serving URL before deadline: "
                        + "\n".join(captured_stderr[-10:])
                    )
                actual_port = urlsplit(base_url).port or 0
                if actual_port <= occupied_port:
                    raise RuntimeError(
                        f"expected port auto-increment > {occupied_port}, got {actual_port}"
                    )
                checks.append(
                    {
                        "check": "port_collision_auto_increment",
                        "ok": True,
                        "occupied_port": occupied_port,
                        "resolved_port": actual_port,
                        "shift_banner_logged": shifted_notice,
                    }
                )
                metrics["occupied_port"] = occupied_port
                metrics["resolved_port"] = actual_port

                def cli_push(wasm_file: Path) -> dict[str, Any]:
                    push_env = os.environ.copy()
                    push_env["EUV_UPDATE_SIGNING_KEY"] = signing_key_str
                    code, out, err = tracker.run_capture(
                        [
                            str(euv_bin),
                            "update",
                            "push",
                            "--store",
                            str(store_dir),
                            "--project",
                            DEFAULT_PROJECT,
                            "--channel",
                            DEFAULT_CHANNEL,
                            "--scope",
                            "app",
                            "--file",
                            str(wasm_file),
                        ],
                        cwd=stage3_dir,
                        env=push_env,
                        timeout=min(60.0, timeout),
                    )
                    if code != 0:
                        raise RuntimeError(
                            f"euv update push failed (exit {code}): {err or out}"
                        )
                    return json.loads(out)

                proto_metrics = _run_sse_protocol_checks(
                    base_url=base_url,
                    project=DEFAULT_PROJECT,
                    channel=DEFAULT_CHANNEL,
                    signing_key=signing_key_bytes,
                    wasm_v1=wasm_v1,
                    wasm_v2=wasm_v2,
                    push_v1=lambda: cli_push(wasm_v1_file),
                    push_v2=lambda: cli_push(wasm_v2_file),
                    checks=checks,
                )
                metrics.update(proto_metrics)

                # Explicit clean shutdown verification (zero leaked child processes).
                tracker.terminate(proc, grace_sec=5.0)
                if proc.poll() is None:
                    raise RuntimeError("euv update serve child process remained alive after teardown")
                if not wait_tcp_port_closed("127.0.0.1", actual_port, timeout=3.0):
                    raise RuntimeError(
                        f"port {actual_port} still accepting connections after server shutdown"
                    )
                checks.append(
                    {
                        "check": "clean_process_shutdown_zero_leaks",
                        "ok": True,
                        "exit_code": proc.returncode,
                    }
                )
            else:
                server = LiveSseHmacUpdateServer(
                    host="127.0.0.1",
                    port=occupied_port,
                    max_port_scan=DEFAULT_PORT_SCAN_LIMIT,
                    signing_key=signing_key_bytes,
                )
                stack.enter_context(server)
                actual_port = server.port
                if actual_port <= occupied_port:
                    raise RuntimeError(
                        f"expected port auto-increment > {occupied_port}, got {actual_port}"
                    )
                checks.append(
                    {
                        "check": "port_collision_auto_increment",
                        "ok": True,
                        "occupied_port": occupied_port,
                        "resolved_port": actual_port,
                    }
                )
                metrics["occupied_port"] = occupied_port
                metrics["resolved_port"] = actual_port

                proto_metrics = _run_sse_protocol_checks(
                    base_url=server.base_url,
                    project=DEFAULT_PROJECT,
                    channel=DEFAULT_CHANNEL,
                    signing_key=signing_key_bytes,
                    wasm_v1=wasm_v1,
                    wasm_v2=wasm_v2,
                    push_v1=lambda: server.publish_release(
                        project=DEFAULT_PROJECT,
                        channel=DEFAULT_CHANNEL,
                        wasm_bytes=wasm_v1,
                        version=f"{artifacts.version}-e2e.1",
                    ),
                    push_v2=lambda: server.publish_release(
                        project=DEFAULT_PROJECT,
                        channel=DEFAULT_CHANNEL,
                        wasm_bytes=wasm_v2,
                        version=f"{artifacts.version}-e2e.2",
                    ),
                    checks=checks,
                )
                metrics.update(proto_metrics)

                server.close()
                if not wait_tcp_port_closed("127.0.0.1", actual_port, timeout=3.0):
                    raise RuntimeError(
                        f"port {actual_port} still open after SSE server shutdown"
                    )
                checks.append({"check": "clean_server_shutdown_zero_leaks", "ok": True})

        return StageResult(
            name="live_cli_sse_server_e2e",
            status="passed",
            duration_sec=round(time.monotonic() - started, 3),
            metrics=metrics,
            checks=checks,
        )
    except Exception as exc:
        return StageResult(
            name="live_cli_sse_server_e2e",
            status="failed",
            duration_sec=round(time.monotonic() - started, 3),
            metrics=metrics,
            checks=checks,
            error=str(exc),
        )


# ---------------------------------------------------------------------------
# Stage 4: Mobile host scripts & live euv template parity validation
# ---------------------------------------------------------------------------


def _load_python_module(name: str, path: Path, extra_sys_path: Path) -> Any:
    added = False
    if str(extra_sys_path) not in sys.path:
        sys.path.insert(0, str(extra_sys_path))
        added = True
    try:
        spec = importlib.util.spec_from_file_location(name, path)
        if spec is None or spec.loader is None:
            raise ImportError(f"cannot load module from {path}")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module
    finally:
        if added and str(extra_sys_path) in sys.path:
            sys.path.remove(str(extra_sys_path))


def stage_mobile_host_parity(
    *,
    repo_root: Path,
    euv_root: Path | None,
    version: str,
    work_dir: Path,
    tracker: ProcessTracker,
    timeout: float,
    with_mobile_parity: bool,
) -> StageResult:
    """Run mobile host script tests and verify live Android/iOS template patching."""
    started = time.monotonic()
    checks: list[dict[str, Any]] = []
    metrics: dict[str, Any] = {
        "with_mobile_parity": with_mobile_parity,
        "euv_root": str(euv_root) if euv_root else None,
    }
    try:
        test_script = repo_root / "scripts/test/test-mobile-host-scripts.py"
        if not test_script.is_file():
            raise FileNotFoundError(f"missing mobile host test script: {test_script}")

        env = os.environ.copy()
        if euv_root is not None:
            env["EUV_REPO_ROOT"] = str(euv_root)
        code, output, _ = tracker.run_capture(
            [sys.executable, "-B", str(test_script)],
            cwd=repo_root,
            env=env,
            timeout=timeout,
            merge_stderr=True,
        )
        if code != 0:
            tail = "\n".join(output.splitlines()[-30:])
            raise RuntimeError(
                f"test-mobile-host-scripts.py failed (exit {code}):\n{tail}"
            )
        checks.append({"check": "test_mobile_host_scripts_unittest", "ok": True})

        android_tmpl = (
            euv_root / "cli/src/builder/android/host_lib.rs.tmpl" if euv_root else None
        )
        ios_tmpl = (
            euv_root / "cli/src/builder/apple/ios_host_lib.rs.tmpl" if euv_root else None
        )
        has_live_templates = bool(
            android_tmpl and android_tmpl.is_file() and ios_tmpl and ios_tmpl.is_file()
        )

        if with_mobile_parity and not has_live_templates:
            raise FileNotFoundError(
                "--with-mobile-parity requested, but sibling euv templates were not found "
                f"(euv_root={euv_root})"
            )

        if has_live_templates and euv_root is not None:
            scripts_dir = repo_root / "scripts"
            android_mod = _load_python_module(
                "euv_agent_e2e_android_builder",
                scripts_dir / "build-android-apk.py",
                scripts_dir,
            )
            ios_mod = _load_python_module(
                "euv_agent_e2e_ios_builder",
                scripts_dir / "build-ios-sim-app.py",
                scripts_dir,
            )

            parity_dir = work_dir / "stage4-mobile-parity"
            android_dir = parity_dir / "android-host"
            ios_dir = parity_dir / "ios-host"
            ios_bundle = parity_dir / "EuvAgent.app"
            build_num = 1011

            with mock.patch.object(android_mod, "write_resources"):
                android_mod.generate_host_project(
                    repo_root, euv_root, android_dir, version, build_num, 35, "hardware"
                )
            pkg_dir = android_dir / "java" / Path(*android_mod.PACKAGE_ID.split("."))
            android_lib = (android_dir / "rust/src/lib.rs").read_text(encoding="utf-8")
            android_activity = (pkg_dir / "EuvActivity.java").read_text(encoding="utf-8")
            android_bridge = (pkg_dir / "EuvNativeBridge.java").read_text(encoding="utf-8")
            for marker in (
                "ReleaseUpdateController::register_http_handler",
                "android_http_download_handler",
                "AgentClientState::create_app_for_mobile_host",
                "flush_persistent_state_for_lifecycle();",
            ):
                if marker not in android_lib:
                    raise RuntimeError(f"Android generated lib.rs missing marker: {marker!r}")
            if 'Os.setenv("EUV_UPDATES_DIR"' not in android_activity:
                raise RuntimeError("Android EuvActivity.java missing EUV_UPDATES_DIR export")
            if "httpDownloadResult(" not in android_bridge:
                raise RuntimeError("Android EuvNativeBridge.java missing httpDownloadResult")
            checks.append({"check": "android_live_template_patch_parity", "ok": True})

            with mock.patch.object(ios_mod, "write_ios_icons"):
                ios_mod.generate_ios_host_project(
                    repo_root=repo_root,
                    euv_root=euv_root,
                    build_dir=ios_dir,
                    app_bundle=ios_bundle,
                    version=version,
                    build_number=str(build_num),
                    bundle_id="dev.euv.agent",
                    render_mode="hardware",
                )
            ios_lib = (ios_dir / "src/lib.rs").read_text(encoding="utf-8")
            ios_main = (ios_dir / "main.m").read_text(encoding="utf-8")
            for marker in (
                "ReleaseUpdateController::register_http_handler",
                "ios_http_download_handler",
                "AgentClientState::create_app_for_mobile_host",
                "flush_persistent_state_for_lifecycle();",
            ):
                if marker not in ios_lib:
                    raise RuntimeError(f"iOS generated lib.rs missing marker: {marker!r}")
            for marker in (
                "int32_t euv_ios_http_download(",
                "euv_agent_ios_prepare_persistent_storage();",
                "euv_ios_deep_link",
            ):
                if marker not in ios_main:
                    raise RuntimeError(f"iOS generated main.m missing marker: {marker!r}")
            checks.append({"check": "ios_live_template_patch_parity", "ok": True})
            metrics["live_templates_verified"] = True
        else:
            metrics["live_templates_verified"] = False
            checks.append(
                {
                    "check": "live_template_patch_parity",
                    "ok": True,
                    "skipped": True,
                    "reason": "sibling euv templates not present",
                }
            )

        return StageResult(
            name="mobile_host_parity",
            status="passed",
            duration_sec=round(time.monotonic() - started, 3),
            metrics=metrics,
            checks=checks,
        )
    except Exception as exc:
        return StageResult(
            name="mobile_host_parity",
            status="failed",
            duration_sec=round(time.monotonic() - started, 3),
            metrics=metrics,
            checks=checks,
            error=str(exc),
        )


# ---------------------------------------------------------------------------
# Stage 5: Optional booted Android emulator / iOS Simulator probe
# ---------------------------------------------------------------------------


def detect_booted_android_devices(tracker: ProcessTracker, cwd: Path) -> list[str]:
    """Return booted Android device/emulator serials via `adb devices`."""
    adb = shutil.which("adb")
    if not adb:
        return []
    code, out, _ = tracker.run_capture([adb, "devices"], cwd=cwd, timeout=10.0)
    if code != 0:
        return []
    serials: list[str] = []
    for line in out.splitlines()[1:]:
        parts = line.strip().split()
        if len(parts) >= 2 and parts[1] == "device":
            serials.append(parts[0])
    return serials


def detect_booted_ios_simulators(tracker: ProcessTracker, cwd: Path) -> list[dict[str, str]]:
    """Return booted iOS Simulator descriptors via `xcrun simctl list devices booted -j`."""
    xcrun = shutil.which("xcrun")
    if not xcrun:
        return []
    code, out, _ = tracker.run_capture(
        [xcrun, "simctl", "list", "devices", "booted", "-j"],
        cwd=cwd,
        timeout=10.0,
    )
    if code != 0:
        return []
    try:
        payload = json.loads(out)
    except json.JSONDecodeError:
        return []
    booted: list[dict[str, str]] = []
    for runtime_name, devices in payload.get("devices", {}).items():
        if not isinstance(devices, list):
            continue
        for dev in devices:
            if dev.get("state") == "Booted" and dev.get("udid"):
                booted.append(
                    {
                        "udid": str(dev["udid"]),
                        "name": str(dev.get("name", "")),
                        "runtime": str(runtime_name),
                    }
                )
    return booted


def stage_optional_simulator_probe(
    *,
    repo_root: Path,
    tracker: ProcessTracker,
    with_simulators: bool,
) -> StageResult:
    """Optionally probe live booted Android emulators and iOS Simulators for local OTA reachability."""
    started = time.monotonic()
    if not with_simulators:
        return StageResult(
            name="optional_simulator_probe",
            status="skipped",
            duration_sec=round(time.monotonic() - started, 3),
            metrics={"reason": "--with-simulators not requested"},
            checks=[],
        )

    checks: list[dict[str, Any]] = []
    metrics: dict[str, Any] = {}
    any_probed = False
    any_failed = False
    errors: list[str] = []

    with ExitStack() as stack:
        probe_server = LiveSseHmacUpdateServer(host="127.0.0.1", port=0)
        stack.enter_context(probe_server)
        probe_port = probe_server.port
        metrics["probe_server_url"] = probe_server.base_url

        # Android emulator / device probe via `adb reverse`
        android_serials = detect_booted_android_devices(tracker, repo_root)
        if android_serials:
            any_probed = True
            serial = android_serials[0]
            adb = shutil.which("adb") or "adb"
            rev_code, _, rev_err = tracker.run_capture(
                [adb, "-s", serial, "reverse", f"tcp:{probe_port}", f"tcp:{probe_port}"],
                cwd=repo_root,
                timeout=10.0,
            )
            if rev_code == 0:
                stack.callback(
                    lambda s=serial, p=probe_port, b=adb: tracker.run_capture(
                        [b, "-s", s, "reverse", "--remove", f"tcp:{p}"],
                        cwd=repo_root,
                        timeout=10.0,
                    )
                )
            reachable = False
            probe_detail = ""
            if rev_code == 0:
                sh_cmd = (
                    f"if command -v curl >/dev/null 2>&1; then "
                    f"curl -fsS http://127.0.0.1:{probe_port}/healthz; "
                    f"elif command -v toybox >/dev/null 2>&1; then "
                    f"(printf 'GET /healthz HTTP/1.0\\r\\nHost: 127.0.0.1\\r\\n\\r\\n'; sleep 1) "
                    f"| toybox nc 127.0.0.1 {probe_port}; "
                    f"else exit 127; fi"
                )
                p_code, p_out, p_err = tracker.run_capture(
                    [adb, "-s", serial, "shell", sh_cmd],
                    cwd=repo_root,
                    timeout=15.0,
                )
                reachable = p_code == 0 and '"status"' in p_out and '"ok"' in p_out
                probe_detail = (p_out or p_err).strip()[:200]
            else:
                probe_detail = f"adb reverse failed: {rev_err.strip()}"

            dl_code, dl_out, _ = tracker.run_capture(
                [
                    adb,
                    "-s",
                    serial,
                    "shell",
                    "pm",
                    "resolve-activity",
                    "-a",
                    "android.intent.action.VIEW",
                    "-d",
                    "euv-agent://updates",
                ],
                cwd=repo_root,
                timeout=10.0,
            )
            deep_link_resolved = dl_code == 0 and "No activity found" not in dl_out
            if not reachable:
                any_failed = True
                errors.append(f"Android device {serial} failed /healthz probe: {probe_detail}")
            metrics["android"] = {
                "status": "passed" if reachable else "failed",
                "serial": serial,
                "adb_reverse_ok": rev_code == 0,
                "healthz_reachable": reachable,
                "deep_link_resolved": deep_link_resolved,
            }
            checks.append({"check": "android_emulator_reachability", "ok": reachable, "serial": serial})
        else:
            metrics["android"] = {"status": "skipped", "reason": "no booted Android device/emulator"}

        # iOS Simulator probe via host loopback + `xcrun simctl`
        ios_sims = detect_booted_ios_simulators(tracker, repo_root)
        if ios_sims:
            any_probed = True
            sim = ios_sims[0]
            udid = sim["udid"]
            xcrun = shutil.which("xcrun") or "xcrun"
            # iOS Simulator shares the macOS host loopback interface directly.
            st_loop, _, body_loop = http_request_bytes(f"{probe_server.base_url}/healthz")
            loopback_ok = st_loop == 200 and b'"status"' in body_loop and b'"ok"' in body_loop

            sim_spawn_ok = False
            if Path("/usr/bin/curl").is_file():
                s_code, s_out, _ = tracker.run_capture(
                    [
                        xcrun,
                        "simctl",
                        "spawn",
                        udid,
                        "/usr/bin/curl",
                        "-fsS",
                        f"{probe_server.base_url}/healthz",
                    ],
                    cwd=repo_root,
                    timeout=15.0,
                )
                sim_spawn_ok = s_code == 0 and '"status"' in s_out and '"ok"' in s_out

            app_code, _, _ = tracker.run_capture(
                [xcrun, "simctl", "get_app_container", udid, "dev.euv.agent"],
                cwd=repo_root,
                timeout=10.0,
            )
            ios_ok = loopback_ok
            if not ios_ok:
                any_failed = True
                errors.append(f"iOS simulator {udid} failed loopback /healthz reachability")
            metrics["ios"] = {
                "status": "passed" if ios_ok else "failed",
                "udid": udid,
                "name": sim["name"],
                "loopback_healthz_ok": loopback_ok,
                "simctl_spawn_curl_ok": sim_spawn_ok,
                "app_installed": app_code == 0,
            }
            checks.append({"check": "ios_simulator_reachability", "ok": ios_ok, "udid": udid})
        else:
            metrics["ios"] = {"status": "skipped", "reason": "no booted iOS simulator"}

    if not any_probed:
        return StageResult(
            name="optional_simulator_probe",
            status="skipped",
            duration_sec=round(time.monotonic() - started, 3),
            metrics={**metrics, "reason": "no booted Android emulator or iOS simulator detected"},
            checks=checks,
        )

    return StageResult(
        name="optional_simulator_probe",
        status="failed" if any_failed else "passed",
        duration_sec=round(time.monotonic() - started, 3),
        metrics=metrics,
        checks=checks,
        error="; ".join(errors) if errors else None,
    )


# ---------------------------------------------------------------------------
# CLI argument parsing, orchestration, and JSON reporting
# ---------------------------------------------------------------------------


def positive_int(value: str) -> int:
    try:
        parsed = int(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("must be an integer") from exc
    if parsed < 1:
        raise argparse.ArgumentTypeError("must be >= 1")
    return parsed


def parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Automated real-artifact hot-update E2E verification suite for euv-agent."
    )
    parser.add_argument(
        "--repo-root",
        default=None,
        help="Path to euv-agent repository root (default: auto-detected).",
    )
    parser.add_argument(
        "--euv-root",
        default=None,
        help="Path to sibling euv repository root (default: <repo-root>/../euv when present).",
    )
    parser.add_argument(
        "--json-out",
        default=None,
        help="Optional output path for structured JSON report.",
    )
    parser.add_argument(
        "--skip-wasm-build",
        action="store_true",
        help="Skip cargo guest-wasm build and reuse --wasm-artifact (or existing target artifact).",
    )
    parser.add_argument(
        "--wasm-artifact",
        default=None,
        help="Pre-built guest .wasm path used when --skip-wasm-build is set.",
    )
    parser.add_argument(
        "--wasm-profile",
        default="release",
        help="Cargo profile for Stage 1 guest WASM build (default: release).",
    )
    parser.add_argument(
        "--skip-cargo-tests",
        action="store_true",
        help="Skip Cargo test execution in Stage 2 (still runs live HTTP Range/tamper checks).",
    )
    parser.add_argument(
        "--with-mobile-parity",
        action="store_true",
        help="Require live Android/iOS template patching against sibling --euv-root templates.",
    )
    parser.add_argument(
        "--with-simulators",
        action="store_true",
        help="Probe booted Android emulators and iOS simulators for local update endpoint reachability.",
    )
    parser.add_argument(
        "--keep-temp",
        action="store_true",
        help="Preserve temporary staging/server directory for post-mortem debugging.",
    )
    parser.add_argument(
        "--timeout",
        type=positive_int,
        default=DEFAULT_TIMEOUT_SECONDS,
        help=f"Per-stage timeout in seconds (default: {DEFAULT_TIMEOUT_SECONDS}).",
    )
    return parser.parse_args(argv)


def suite_report_to_dict(report: SuiteReport) -> dict[str, Any]:
    """Convert a `SuiteReport` dataclass tree into a JSON-serializable dictionary."""
    return asdict(report)


def write_json_report(report: SuiteReport, path: Path) -> None:
    """Write structured JSON report atomically to `path`."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = path.with_name(path.name + ".tmp")
    tmp_path.write_text(
        json.dumps(suite_report_to_dict(report), indent=2, sort_keys=False) + "\n",
        encoding="utf-8",
    )
    os.replace(tmp_path, path)


def _utc_now_iso() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def run_suite(args: argparse.Namespace) -> SuiteReport:
    """Execute all hot-update E2E stages with guaranteed cleanup on all exit paths."""
    repo_root = detect_repo_root(args.repo_root)
    euv_root = detect_euv_root(repo_root, args.euv_root)
    version = read_workspace_version_static(repo_root)

    started_iso = _utc_now_iso()
    suite_t0 = time.monotonic()
    temp_root = Path(tempfile.mkdtemp(prefix="euv-agent-hot-update-e2e-"))
    tracker = ProcessTracker()
    stages: list[StageResult] = []

    def _handle_sigterm(signum: int, _frame: Any) -> None:
        raise SystemExit(128 + signum)

    previous_sigterm = (
        signal.signal(signal.SIGTERM, _handle_sigterm) if hasattr(signal, "SIGTERM") else None
    )
    try:
        # Stage 1: Real guest WASM build + pure-Python ABI v2 export validation + packaging
        stage1, artifacts = stage_build_real_guest_wasm(
            repo_root=repo_root,
            version=version,
            staging_dir=temp_root / "stage1-artifacts",
            tracker=tracker,
            timeout=float(args.timeout),
            skip_wasm_build=bool(args.skip_wasm_build),
            wasm_artifact=args.wasm_artifact,
            wasm_profile=str(args.wasm_profile),
            euv_root=euv_root,
        )
        stages.append(stage1)

        # Stage 2: Mock GitHub Releases HTTP server + Range resume + Rust hot-update tests
        if artifacts is not None:
            stage2 = stage_local_github_release_server_e2e(
                repo_root=repo_root,
                artifacts=artifacts,
                work_dir=temp_root,
                tracker=tracker,
                timeout=float(args.timeout),
                skip_cargo_tests=bool(args.skip_cargo_tests),
            )
        else:
            stage2 = StageResult(
                name="local_github_release_server_e2e",
                status="skipped",
                duration_sec=0.0,
                metrics={"reason": "skipped because Stage 1 failed to produce guest WASM"},
            )
        stages.append(stage2)

        # Stage 3: Live CLI SSE + HMAC + port-collision E2E
        if artifacts is not None:
            stage3 = stage_live_cli_sse_server_e2e(
                euv_root=euv_root,
                artifacts=artifacts,
                work_dir=temp_root,
                tracker=tracker,
                timeout=float(args.timeout),
            )
        else:
            stage3 = StageResult(
                name="live_cli_sse_server_e2e",
                status="skipped",
                duration_sec=0.0,
                metrics={"reason": "skipped because Stage 1 failed to produce guest WASM"},
            )
        stages.append(stage3)

        # Stage 4: Mobile host scripts & live template parity
        stage4 = stage_mobile_host_parity(
            repo_root=repo_root,
            euv_root=euv_root,
            version=version,
            work_dir=temp_root,
            tracker=tracker,
            timeout=float(args.timeout),
            with_mobile_parity=bool(args.with_mobile_parity),
        )
        stages.append(stage4)

        # Stage 5: Optional booted Android emulator / iOS Simulator probe
        stage5 = stage_optional_simulator_probe(
            repo_root=repo_root,
            tracker=tracker,
            with_simulators=bool(args.with_simulators),
        )
        stages.append(stage5)
    finally:
        tracker.terminate_all()
        if previous_sigterm is not None:
            signal.signal(signal.SIGTERM, previous_sigterm)
        if not args.keep_temp and temp_root.exists():
            shutil.rmtree(temp_root, ignore_errors=True)

    totals = {
        "passed": sum(1 for s in stages if s.status == "passed"),
        "failed": sum(1 for s in stages if s.status == "failed"),
        "skipped": sum(1 for s in stages if s.status == "skipped"),
    }
    report = SuiteReport(
        schema_version=SCHEMA_VERSION,
        ok=totals["failed"] == 0,
        started_at=started_iso,
        finished_at=_utc_now_iso(),
        duration_sec=round(time.monotonic() - suite_t0, 3),
        repo_root=str(repo_root),
        euv_root=str(euv_root) if euv_root else None,
        version=version,
        temp_dir=str(temp_root),
        keep_temp=bool(args.keep_temp),
        stages=stages,
        totals=totals,
    )
    if args.json_out:
        write_json_report(report, Path(args.json_out).expanduser().resolve())
    return report


def _print_summary(report: SuiteReport) -> None:
    print(
        f"euv-agent hot-update E2E suite (v{report.version}): "
        f"{'PASS' if report.ok else 'FAIL'} in {report.duration_sec:.2f}s",
        flush=True,
    )
    for stage in report.stages:
        tag = stage.status.upper().ljust(7)
        detail = f" — {stage.error}" if stage.error else ""
        print(f"  [{tag}] {stage.name} ({stage.duration_sec:.2f}s){detail}", flush=True)
    if report.keep_temp:
        print(f"  preserved temp dir: {report.temp_dir}", flush=True)


def main(argv: Sequence[str] | None = None) -> int:
    try:
        args = parse_args(argv)
        report = run_suite(args)
    except KeyboardInterrupt:
        print("hot_update_e2e: interrupted", file=sys.stderr, flush=True)
        return 130
    except (OSError, ValueError) as exc:
        print(f"hot_update_e2e: {exc}", file=sys.stderr, flush=True)
        return 2
    _print_summary(report)
    return 0 if report.ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
