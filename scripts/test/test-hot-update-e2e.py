#!/usr/bin/env python3
"""Unit and local protocol self-tests for scripts/test/hot_update_e2e.py."""

from __future__ import annotations

import contextlib
import gzip
import importlib.util
import io
import json
import os
from pathlib import Path
import py_compile
import socket
import struct
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPT_PATH = ROOT / "scripts/test/hot_update_e2e.py"


def _load_e2e_module():
    spec = importlib.util.spec_from_file_location("euv_agent_hot_update_e2e", SCRIPT_PATH)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


E2E = _load_e2e_module()


def _build_valid_v2_wasm(*, include_memory: bool = True, pad_bytes: int = 0) -> bytes:
    exports: list[tuple[str, str]] = [
        (name, "func") for name in E2E.REQUIRED_GUEST_ABI_V2_EXPORTS
    ]
    if include_memory:
        exports.append((E2E.GUEST_MEMORY_EXPORT, "memory"))
    wasm = E2E.build_minimal_wasm_module(exports)
    if pad_bytes > 0:
        wasm = E2E.append_wasm_custom_section(wasm, "euv.test.padding", b"\xab" * pad_bytes)
    return wasm


class WasmParserTests(unittest.TestCase):
    def test_script_compiles_cleanly_without_repo_bytecode(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            py_compile.compile(
                str(SCRIPT_PATH),
                cfile=str(Path(tmp) / "hot_update_e2e.pyc"),
                doraise=True,
            )

    def test_valid_guest_abi_v2_wasm_finds_all_10_exports_and_memory(self) -> None:
        wasm = _build_valid_v2_wasm(include_memory=True)
        inspection = E2E.validate_guest_abi_v2_wasm(wasm, require_memory=True)
        self.assertEqual(inspection.version, 1)
        self.assertEqual(inspection.size_bytes, len(wasm))
        for symbol in E2E.REQUIRED_GUEST_ABI_V2_EXPORTS:
            self.assertEqual(inspection.exports.get(symbol), "func")
        self.assertEqual(inspection.exports.get("memory"), "memory")

    def test_missing_any_required_export_fails_validation(self) -> None:
        for omitted in E2E.REQUIRED_GUEST_ABI_V2_EXPORTS:
            exports = [
                (name, "func")
                for name in E2E.REQUIRED_GUEST_ABI_V2_EXPORTS
                if name != omitted
            ]
            exports.append(("memory", "memory"))
            wasm = E2E.build_minimal_wasm_module(exports)
            with self.assertRaises(E2E.WasmValidationError) as ctx:
                E2E.validate_guest_abi_v2_wasm(wasm, require_memory=True)
            self.assertIn(omitted, str(ctx.exception))

    def test_wrong_export_kind_and_missing_memory_fail_validation(self) -> None:
        wasm_no_mem = _build_valid_v2_wasm(include_memory=False)
        # Passes when require_memory=False, fails when require_memory=True
        E2E.validate_guest_abi_v2_wasm(wasm_no_mem, require_memory=False)
        with self.assertRaises(E2E.WasmValidationError) as ctx:
            E2E.validate_guest_abi_v2_wasm(wasm_no_mem, require_memory=True)
        self.assertIn("memory", str(ctx.exception))

        # Export euv_app_init as memory instead of func
        bad_exports = [
            (name, "memory" if name == "euv_app_init" else "func")
            for name in E2E.REQUIRED_GUEST_ABI_V2_EXPORTS
        ]
        bad_wasm = E2E.build_minimal_wasm_module(bad_exports)
        with self.assertRaises(E2E.WasmValidationError) as ctx2:
            E2E.validate_guest_abi_v2_wasm(bad_wasm, require_memory=False)
        self.assertIn("wrong export kind", str(ctx2.exception))

    def test_truncated_and_non_wasm_bytes_fail(self) -> None:
        valid = _build_valid_v2_wasm(include_memory=True)
        bad_samples = [
            b"",
            b"\x00asm",
            b"NOTWASM\x00\x01\x02",
            b"\x00asm" + struct.pack("<I", 2),  # wrong WASM version
            valid[:-1],  # truncated code section
            valid[:12],  # truncated early section
            b"\x00asm\x01\x00\x00\x00\x07\x05\x01\x10bad",  # truncated export entry
            b"\x00asm\x01\x00\x00\x00\x7f\x00",  # invalid section id 127
        ]
        for sample in bad_samples:
            with self.assertRaises(E2E.WasmValidationError):
                E2E.validate_guest_abi_v2_wasm(sample, require_memory=False)

    def test_append_custom_section_preserves_exports_and_changes_sha256(self) -> None:
        v1 = _build_valid_v2_wasm(include_memory=True)
        v2 = E2E.append_wasm_custom_section(v1, "euv.e2e.revision", b"v2-payload")
        self.assertNotEqual(E2E.sha256_hex(v1), E2E.sha256_hex(v2))
        insp = E2E.validate_guest_abi_v2_wasm(v2, require_memory=True)
        self.assertIn("euv.e2e.revision", insp.custom_sections)


class MockGitHubReleaseServerTests(unittest.TestCase):
    def test_asset_catalog_prefers_wasm_gz_and_verifies_sha256sums(self) -> None:
        wasm = _build_valid_v2_wasm(include_memory=True, pad_bytes=4096)
        wasm_gz = E2E.compress_wasm_gzip(wasm)
        wasm_name = "euv-agent-99.10.11-guest.wasm"
        wasm_gz_name = "euv-agent-99.10.11-guest.wasm.gz"
        valid_sums = E2E.build_sha256sums_text(
            [(wasm_name, E2E.sha256_hex(wasm)), (wasm_gz_name, E2E.sha256_hex(wasm_gz))]
        )
        tampered_sums = E2E.build_sha256sums_text(
            [
                (wasm_name, E2E.tamper_sha256_hex(E2E.sha256_hex(wasm))),
                (wasm_gz_name, E2E.tamper_sha256_hex(E2E.sha256_hex(wasm_gz))),
            ]
        )
        srv = E2E.MockGitHubReleaseServer(
            release_version="99.10.11",
            assets={
                wasm_name: (wasm, "application/wasm"),
                wasm_gz_name: (wasm_gz, "application/gzip"),
                "SHA256SUMS.txt": (valid_sums.encode("utf-8"), "text/plain; charset=utf-8"),
            },
            tampered_checksums_bytes=tampered_sums.encode("utf-8"),
        )
        with srv:
            st, _, body = E2E.http_request_bytes(
                f"{srv.base_url}/repos/euv-dev/euv-agent/releases"
            )
            self.assertEqual(st, 200)
            releases = json.loads(body.decode("utf-8"))
            self.assertEqual(releases[0]["tag_name"], "v99.10.11")
            assets = releases[0]["assets"]
            # Even though `-guest.wasm` is listed before `-guest.wasm.gz`, selection prefers `.wasm.gz`.
            self.assertEqual(assets[0]["name"], wasm_name)
            preferred = E2E.select_preferred_guest_asset(assets)
            assert preferred is not None
            self.assertEqual(preferred["name"], wasm_gz_name)

            # Tampered releases endpoint serves tampered SHA256SUMS.txt URL
            st_t, _, body_t = E2E.http_request_bytes(
                f"{srv.base_url}/tampered/repos/euv-dev/euv-agent/releases"
            )
            self.assertEqual(st_t, 200)
            t_assets = {a["name"]: a["browser_download_url"] for a in json.loads(body_t)[0]["assets"]}
            self.assertTrue(t_assets["SHA256SUMS.txt"].endswith("SHA256SUMS.tampered.txt"))

            with tempfile.TemporaryDirectory() as tmp:
                dest = Path(tmp) / wasm_gz_name
                res = E2E.resumable_http_download(preferred["browser_download_url"], dest)
                self.assertEqual(res.attempts, 1)
                self.assertEqual(res.http_statuses, (200,))
                ok_v, _ = E2E.verify_file_against_sha256sums(dest, valid_sums)
                ok_t, _ = E2E.verify_file_against_sha256sums(dest, tampered_sums)
                self.assertTrue(ok_v)
                self.assertFalse(ok_t)
                self.assertEqual(gzip.decompress(dest.read_bytes()), wasm)

    def test_range_206_416_etag_304_and_simulated_midstream_drop_resume(self) -> None:
        payload = bytes(range(256)) * 40  # 10,240 bytes
        name = "euv-agent-99.0.1-guest.wasm.gz"
        srv = E2E.MockGitHubReleaseServer(
            release_version="99.0.1",
            assets={name: (payload, "application/gzip")},
            flaky_drop_after_bytes=2048,
        )
        with srv:
            asset_url = f"{srv.base_url}/assets/{name}"

            # Range 206 slice
            st_206, hdrs_206, body_206 = E2E.http_request_bytes(
                asset_url, headers={"Range": "bytes=100-199"}
            )
            self.assertEqual(st_206, 206)
            self.assertEqual(body_206, payload[100:200])
            self.assertEqual(hdrs_206.get("content-range"), f"bytes 100-199/{len(payload)}")

            # Suffix Range 206
            st_suf, hdrs_suf, body_suf = E2E.http_request_bytes(
                asset_url, headers={"Range": "bytes=-16"}
            )
            self.assertEqual(st_suf, 206)
            self.assertEqual(body_suf, payload[-16:])
            self.assertEqual(
                hdrs_suf.get("content-range"),
                f"bytes {len(payload) - 16}-{len(payload) - 1}/{len(payload)}",
            )

            # Out-of-bounds Range 416
            st_416, hdrs_416, _ = E2E.http_request_bytes(
                asset_url, headers={"Range": f"bytes={len(payload) + 10}-"}
            )
            self.assertEqual(st_416, 416)
            self.assertEqual(hdrs_416.get("content-range"), f"bytes */{len(payload)}")

            # ETag 304
            etag = hdrs_206.get("etag", "")
            self.assertTrue(etag)
            st_304, _, body_304 = E2E.http_request_bytes(
                asset_url, headers={"If-None-Match": etag}
            )
            self.assertEqual(st_304, 304)
            self.assertEqual(body_304, b"")

            # Simulated mid-stream connection drop on /flaky/assets/<name> + clean Range 206 resume
            with tempfile.TemporaryDirectory() as tmp:
                dest = Path(tmp) / name
                flaky_url = f"{srv.base_url}/flaky/assets/{name}"
                dl = E2E.resumable_http_download(flaky_url, dest)
                self.assertEqual(dl.attempts, 2)
                self.assertEqual(dl.resumed_from_offset, 2048)
                self.assertEqual(dl.http_statuses, (200, 206))
                self.assertEqual(dest.read_bytes(), payload)
                self.assertFalse(dest.with_name(dest.name + ".part").exists())

                # Verify request log recorded the mid-stream drop + 206 resume
                flaky_reqs = [r for r in srv.request_log if r["path"] == f"/flaky/assets/{name}"]
                self.assertEqual(len(flaky_reqs), 2)
                self.assertTrue(flaky_reqs[0]["dropped_midstream"])
                self.assertEqual(flaky_reqs[0]["bytes_sent"], 2048)
                self.assertEqual(flaky_reqs[1]["status"], 206)
                self.assertEqual(flaky_reqs[1]["range"], "bytes=2048-")

            # Stale oversized .part triggers HTTP 416 reset and clean restart from byte 0
            with tempfile.TemporaryDirectory() as tmp:
                dest2 = Path(tmp) / "oversized.wasm.gz"
                part2 = dest2.with_name(dest2.name + ".part")
                part2.write_bytes(b"X" * (len(payload) + 512))
                dl2 = E2E.resumable_http_download(asset_url, dest2)
                self.assertEqual(dl2.attempts, 2)
                self.assertEqual(dl2.http_statuses, (416, 200))
                self.assertEqual(dest2.read_bytes(), payload)

    def test_request_log_is_recorded_before_response_reaches_client(self) -> None:
        payload = bytes(range(256)) * 40
        name = "euv-agent-99.0.2-guest.wasm.gz"
        srv = E2E.MockGitHubReleaseServer(
            release_version="99.0.2",
            assets={name: (payload, "application/gzip")},
            flaky_drop_after_bytes=2048,
        )
        orig_record = srv._record_request

        def delayed_record(*args: object, **kwargs: object) -> None:
            time.sleep(0.05)
            orig_record(*args, **kwargs)

        srv._record_request = delayed_record  # type: ignore[method-assign]
        with srv:
            with tempfile.TemporaryDirectory() as tmp:
                dest = Path(tmp) / name
                flaky_url = f"{srv.base_url}/flaky/assets/{name}"
                dl = E2E.resumable_http_download(flaky_url, dest)
                self.assertEqual(dl.attempts, 2)
                flaky_reqs = [r for r in srv.request_log if r["path"] == f"/flaky/assets/{name}"]
                self.assertEqual(len(flaky_reqs), 2)
                self.assertTrue(flaky_reqs[0]["dropped_midstream"])
                self.assertEqual(flaky_reqs[1]["status"], 206)


class LiveSseHmacServerTests(unittest.TestCase):
    def test_port_collision_auto_increment_sse_replay_hmac_and_range(self) -> None:
        v1 = _build_valid_v2_wasm(include_memory=True, pad_bytes=512)
        v2 = E2E.append_wasm_custom_section(v1, "euv.e2e.revision", b"v2-live-sse")
        signing_key = b"unit-test-hmac-secret-2026"

        occupier, occupied_port = E2E.allocate_and_occupy_tcp_port("127.0.0.1")
        try:
            srv = E2E.LiveSseHmacUpdateServer(
                host="127.0.0.1",
                port=occupied_port,
                max_port_scan=32,
                signing_key=signing_key,
            )
            with srv:
                self.assertGreater(srv.port, occupied_port)
                self.assertLessEqual(srv.port, occupied_port + 32)
                resolved_port = srv.port

                # /healthz check
                st_h, _, body_h = E2E.http_request_bytes(f"{srv.base_url}/healthz")
                self.assertEqual(st_h, 200)
                self.assertEqual(json.loads(body_h)["status"], "ok")

                # Publish v1 and verify HMAC-SHA256 + bad key rejection + tamper rejection + ETag 304
                pub1 = srv.publish_release(
                    project="euv-agent", channel="dev", wasm_bytes=v1, version="0.10.11-test.1"
                )
                self.assertEqual(pub1["to_release"], 1)

                manifest_url = (
                    f"{srv.base_url}/v1/projects/euv-agent/channels/dev/manifest"
                    "?protocol=1&abi=2&scope=app"
                )
                st_m, hdrs_m, raw_m = E2E.http_request_bytes(manifest_url)
                self.assertEqual(st_m, 200)
                m1 = json.loads(raw_m.decode("utf-8"))
                self.assertTrue(E2E.verify_manifest_signature(m1, signing_key, raw_body=raw_m))
                self.assertFalse(E2E.verify_manifest_signature(m1, b"wrong-key", raw_body=raw_m))
                tampered = dict(m1)
                tampered["channel"] = "prod"
                self.assertFalse(E2E.verify_manifest_signature(tampered, signing_key))
                bad_prefix = dict(m1)
                bad_prefix["signature"] = "invalid-prefix:" + ("a" * 64)
                self.assertFalse(E2E.verify_manifest_signature(bad_prefix, signing_key))

                st_m304, _, _ = E2E.http_request_bytes(
                    manifest_url, headers={"If-None-Match": hdrs_m["etag"]}
                )
                self.assertEqual(st_m304, 304)

                # Live SSE notification on v2 push
                events_url = f"{srv.base_url}/v1/projects/euv-agent/channels/dev/events"
                with E2E.SseClientStream(events_url, connect_timeout=5.0) as stream:
                    self.assertEqual(stream.status_code, 200)
                    comment = stream.wait_connected_comment(timeout=5.0)
                    self.assertEqual(comment, "connected")
                    pub2 = srv.publish_release(
                        project="euv-agent", channel="dev", wasm_bytes=v2, version="0.10.11-test.2"
                    )
                    self.assertEqual(pub2["to_release"], 2)
                    ev = stream.read_next_event(timeout=5.0)
                    self.assertEqual(ev.event_id, "2")
                    self.assertEqual(ev.event, "release.activated")
                    ev_data = json.loads(ev.data)
                    self.assertEqual(ev_data["from_release"], 1)
                    self.assertEqual(ev_data["to_release"], 2)

                # Last-Event-ID replay from cursor 1 -> receives event 2 immediately
                with E2E.SseClientStream(events_url, last_event_id="1", connect_timeout=5.0) as replay1:
                    ev_r = replay1.read_next_event(timeout=5.0)
                    self.assertEqual(ev_r.event_id, "2")
                    self.assertEqual(json.loads(ev_r.data)["to_release"], 2)

                # Last-Event-ID replay from cursor 0 -> receives both 1 and 2 in order
                with E2E.SseClientStream(events_url, last_event_id="0", connect_timeout=5.0) as replay0:
                    ev_a = replay0.read_next_event(timeout=5.0)
                    ev_b = replay0.read_next_event(timeout=5.0)
                    self.assertEqual((ev_a.event_id, ev_b.event_id), ("1", "2"))

                # Blob Range 206 / 416 / ETag 304
                v2_sha = E2E.sha256_hex(v2)
                blob_url = f"{srv.base_url}/v1/blobs/{v2_sha}"
                st_b206, hdrs_b206, b206 = E2E.http_request_bytes(
                    blob_url, headers={"Range": "bytes=0-31"}
                )
                self.assertEqual(st_b206, 206)
                self.assertEqual(b206, v2[:32])
                st_b416, _, _ = E2E.http_request_bytes(
                    blob_url, headers={"Range": f"bytes={len(v2) + 99}-"}
                )
                self.assertEqual(st_b416, 416)
                st_b304, _, _ = E2E.http_request_bytes(
                    blob_url, headers={"If-None-Match": hdrs_b206["etag"]}
                )
                self.assertEqual(st_b304, 304)

            # After context exit, server port must be closed (zero leaked sockets/threads).
            self.assertFalse(E2E.is_tcp_port_open("127.0.0.1", resolved_port, timeout=0.2))
        finally:
            occupier.close()

    def test_sse_client_decodes_chunked_transfer_encoding(self) -> None:
        listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        port = int(listener.getsockname()[1])

        def serve_chunked() -> None:
            conn, _ = listener.accept()
            try:
                conn.recv(4096)
                headers = (
                    "HTTP/1.1 200 OK\r\n"
                    "Content-Type: text/event-stream\r\n"
                    "Transfer-Encoding: chunked\r\n"
                    "Connection: close\r\n\r\n"
                ).encode("ascii")
                chunk1 = b": connected\n\n"
                chunk2 = b'id: 7\nevent: release.activated\ndata: {"to_release":7}\n\n'
                wire = (
                    headers
                    + f"{len(chunk1):x}\r\n".encode("ascii")
                    + chunk1
                    + b"\r\n"
                    + f"{len(chunk2):x}\r\n".encode("ascii")
                    + chunk2
                    + b"\r\n0\r\n\r\n"
                )
                conn.sendall(wire)
            finally:
                conn.close()
                listener.close()

        t = threading.Thread(target=serve_chunked, daemon=True)
        t.start()
        try:
            with E2E.SseClientStream(f"http://127.0.0.1:{port}/events", connect_timeout=5.0) as sse:
                self.assertEqual(sse.status_code, 200)
                self.assertEqual(sse.wait_connected_comment(timeout=5.0), "connected")
                ev = sse.read_next_event(timeout=5.0)
                self.assertEqual(ev.event_id, "7")
                self.assertEqual(ev.event, "release.activated")
                self.assertEqual(json.loads(ev.data)["to_release"], 7)
        finally:
            t.join(timeout=3.0)


class CliAndReportTests(unittest.TestCase):
    def test_parse_args_and_json_report_serialization(self) -> None:
        args = E2E.parse_args(
            [
                "--repo-root",
                str(ROOT),
                "--json-out",
                "/tmp/e2e-report.json",
                "--skip-wasm-build",
                "--wasm-artifact",
                "/tmp/fake.wasm",
                "--with-mobile-parity",
                "--with-simulators",
                "--keep-temp",
                "--timeout",
                "120",
            ]
        )
        self.assertEqual(args.repo_root, str(ROOT))
        self.assertEqual(args.json_out, "/tmp/e2e-report.json")
        self.assertTrue(args.skip_wasm_build)
        self.assertEqual(args.wasm_artifact, "/tmp/fake.wasm")
        self.assertTrue(args.with_mobile_parity)
        self.assertTrue(args.with_simulators)
        self.assertTrue(args.keep_temp)
        self.assertEqual(args.timeout, 120)

        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            E2E.parse_args(["--timeout", "0"])

        report = E2E.SuiteReport(
            schema_version=E2E.SCHEMA_VERSION,
            ok=True,
            started_at="2026-12-29T10:00:00Z",
            finished_at="2026-12-29T10:00:05Z",
            duration_sec=5.0,
            repo_root=str(ROOT),
            euv_root=None,
            version="0.10.10",
            temp_dir="/tmp/e2e-temp",
            keep_temp=False,
            stages=[
                E2E.StageResult(
                    name="build_real_guest_wasm",
                    status="passed",
                    duration_sec=1.2,
                    metrics={"wasm_bytes": 1024},
                    checks=[{"check": "pure_python_wasm_abi_v2_exports", "ok": True}],
                ),
                E2E.StageResult(
                    name="optional_simulator_probe",
                    status="skipped",
                    duration_sec=0.0,
                    metrics={"reason": "--with-simulators not requested"},
                ),
            ],
            totals={"passed": 1, "failed": 0, "skipped": 1},
        )
        with tempfile.TemporaryDirectory() as tmp:
            out_file = Path(tmp) / "nested" / "report.json"
            E2E.write_json_report(report, out_file)
            loaded = json.loads(out_file.read_text(encoding="utf-8"))
            self.assertEqual(loaded["schema_version"], 1)
            self.assertTrue(loaded["ok"])
            self.assertEqual(loaded["totals"], {"passed": 1, "failed": 0, "skipped": 1})
            self.assertEqual(len(loaded["stages"]), 2)
            self.assertEqual(loaded["stages"][0]["metrics"]["wasm_bytes"], 1024)

    def test_end_to_end_stages_1_2_3_and_5_without_cargo(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            wasm_file = tmp_dir / "synthetic-guest-v2.wasm"
            wasm_file.write_bytes(_build_valid_v2_wasm(include_memory=True, pad_bytes=8192))
            report_file = tmp_dir / "e2e-report.json"

            tracker = E2E.ProcessTracker()
            try:
                st1, artifacts = E2E.stage_build_real_guest_wasm(
                    repo_root=ROOT,
                    version="0.10.10",
                    staging_dir=tmp_dir / "stage1",
                    tracker=tracker,
                    timeout=30.0,
                    skip_wasm_build=True,
                    wasm_artifact=str(wasm_file),
                    wasm_profile="release",
                )
                self.assertEqual(st1.status, "passed", st1.error)
                assert artifacts is not None

                st2 = E2E.stage_local_github_release_server_e2e(
                    repo_root=ROOT,
                    artifacts=artifacts,
                    work_dir=tmp_dir,
                    tracker=tracker,
                    timeout=30.0,
                    skip_cargo_tests=True,
                )
                self.assertEqual(st2.status, "passed", st2.error)

                with mock.patch.object(E2E, "find_euv_cli_binary", return_value=None):
                    st3 = E2E.stage_live_cli_sse_server_e2e(
                        euv_root=None,
                        artifacts=artifacts,
                        work_dir=tmp_dir,
                        tracker=tracker,
                        timeout=30.0,
                    )
                self.assertEqual(st3.status, "passed", st3.error)
                self.assertEqual(st3.metrics["server_backend"], "python_sse_hmac_server")

                st5 = E2E.stage_optional_simulator_probe(
                    repo_root=ROOT,
                    tracker=tracker,
                    with_simulators=False,
                )
                self.assertEqual(st5.status, "skipped")

                # Verify JSON serialization of actual stage results
                suite_rep = E2E.SuiteReport(
                    schema_version=E2E.SCHEMA_VERSION,
                    ok=True,
                    started_at="2026-12-29T10:00:00Z",
                    finished_at="2026-12-29T10:00:02Z",
                    duration_sec=2.0,
                    repo_root=str(ROOT),
                    euv_root=None,
                    version="0.10.10",
                    temp_dir=str(tmp_dir),
                    keep_temp=False,
                    stages=[st1, st2, st3, st5],
                    totals={"passed": 3, "failed": 0, "skipped": 1},
                )
                E2E.write_json_report(suite_rep, report_file)
                parsed = json.loads(report_file.read_text(encoding="utf-8"))
                self.assertTrue(parsed["ok"])
                self.assertEqual(parsed["totals"]["passed"], 3)
            finally:
                tracker.terminate_all()

    def test_wait_tcp_port_closed_waits_for_async_socket_release_and_detects_leaks(self) -> None:
        sock, port = E2E.allocate_and_occupy_tcp_port("127.0.0.1")

        def accept_loop() -> None:
            while True:
                try:
                    conn, _ = sock.accept()
                except OSError:
                    break
                conn.close()

        accepter = threading.Thread(target=accept_loop, daemon=True)
        accepter.start()
        try:
            self.assertFalse(
                E2E.wait_tcp_port_closed("127.0.0.1", port, timeout=0.2, poll_interval=0.02)
            )
            closer = threading.Timer(0.08, sock.close)
            closer.start()
            try:
                self.assertTrue(
                    E2E.wait_tcp_port_closed("127.0.0.1", port, timeout=2.0, poll_interval=0.02)
                )
            finally:
                closer.cancel()
        finally:
            sock.close()
            accepter.join(timeout=1.0)

    def test_ci_wasm_check_installs_libxkbcommon_before_hot_update_e2e(self) -> None:
        workflow = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
        self.assertIn("\n  wasm-check:\n", workflow)
        wasm_job = workflow.split("\n  wasm-check:\n", 1)[1].split("\n  package-android:\n", 1)[0]
        xkb_idx = wasm_job.find("libxkbcommon-dev")
        e2e_idx = wasm_job.find("scripts/test/hot_update_e2e.py")
        self.assertGreater(xkb_idx, -1, "wasm-check must install libxkbcommon-dev for native test linking")
        self.assertGreater(e2e_idx, xkb_idx, "libxkbcommon-dev must be installed before hot_update_e2e.py runs")

    def test_ci_wasm_check_and_default_timeout_cover_cold_stage2_compile(self) -> None:
        self.assertGreaterEqual(E2E.DEFAULT_TIMEOUT_SECONDS, 1200)
        workflow = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
        wasm_job = workflow.split("\n  wasm-check:\n", 1)[1].split("\n  package-android:\n", 1)[0]
        self.assertIn("timeout-minutes: 60", wasm_job)
        self.assertIn("--timeout 1200", wasm_job)


if __name__ == "__main__":
    unittest.main()
