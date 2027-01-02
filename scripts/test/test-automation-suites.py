#!/usr/bin/env python3
"""Unit fixture self-tests for scripts/test/run_automation_suites.py."""

from __future__ import annotations

import importlib.util
import json
import os
from pathlib import Path
import py_compile
import stat
import subprocess
import sys
import tempfile
import textwrap
import unittest


REPO_ROOT = Path(__file__).resolve().parents[2]
RUNNER_PATH = REPO_ROOT / "scripts" / "test" / "run_automation_suites.py"
REAL_SUITES_DIR = REPO_ROOT / "scripts" / "test" / "automation_suites"


def _load_runner():
    spec = importlib.util.spec_from_file_location("euv_agent_run_automation_suites", RUNNER_PATH)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


RUNNER = _load_runner()


def make_executable(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(textwrap.dedent(content).lstrip(), encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def write_json(path: Path, payload: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


def pid_alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True


class AutomationSuitesSelfTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="euv-agent-auto-suites-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.bin_dir = self.root / "fake-bin"
        self.bin_dir.mkdir()
        self.suites_dir = self.repo / "scripts" / "test" / "automation_suites"
        self.suites_dir.mkdir(parents=True)
        self.event_log = self.root / "events.log"
        self.cargo_log = self.root / "cargo.log"
        self.env = os.environ.copy()
        self.env["PATH"] = str(self.bin_dir) + os.pathsep + self.env.get("PATH", "")
        self.env["PYTHONDONTWRITEBYTECODE"] = "1"
        self.env["AUTO_EVENT_LOG"] = str(self.event_log)
        self.env["AUTO_CARGO_LOG"] = str(self.cargo_log)
        self.env["CARGO_TARGET_DIR"] = str(self.root / "target")
        self.env.pop("EUV_AGENT_E2E_GUEST_WASM", None)
        self.env.pop("EUV_AGENT_REQUIRE_REAL_GUEST_WASM", None)
        self.env.pop("EUV_AGENT_CLI_BIN", None)

    def _install_fake_cargo_and_bins(self) -> dict[str, Path]:
        fake_bins: dict[str, Path] = {}
        for pkg, target_name in (
            ("euv-agent-protocol", "euv_agent_protocol"),
            ("euv-agent-runtime", "euv_agent_runtime"),
            ("euv-agent-session", "euv_agent_session"),
            ("euv-agent-app", "euv_agent_app"),
            ("euv-agent-cli", "euv_agent_cli"),
        ):
            exe = self.bin_dir / f"fake-{target_name}"
            make_executable(
                exe,
                f"""
                #!/usr/bin/env python3
                import json, os, signal, subprocess, sys, time
                from pathlib import Path

                args = sys.argv[1:]
                filters = [a for a in args if not a.startswith("-")]
                log_path = Path(os.environ["AUTO_EVENT_LOG"])
                marker = "|".join(filters) or "all"
                rec = {{
                    "pkg": {pkg!r},
                    "filters": filters,
                    "pid": os.getpid(),
                    "pgrp": os.getpgrp() if hasattr(os, "getpgrp") else 0,
                    "home": os.environ.get("HOME", ""),
                    "agent_home": os.environ.get("EUV_AGENT_HOME", ""),
                    "tmpdir": os.environ.get("TMPDIR", ""),
                    "xdg_config": os.environ.get("XDG_CONFIG_HOME", ""),
                    "xdg_data": os.environ.get("XDG_DATA_HOME", ""),
                    "xdg_cache": os.environ.get("XDG_CACHE_HOME", ""),
                    "rust_threads": os.environ.get("RUST_TEST_THREADS", ""),
                    "incremental": os.environ.get("CARGO_INCREMENTAL", ""),
                    "guest_wasm": os.environ.get("EUV_AGENT_E2E_GUEST_WASM", ""),
                    "require_guest_wasm": os.environ.get("EUV_AGENT_REQUIRE_REAL_GUEST_WASM", ""),
                }}
                with log_path.open("a", encoding="utf-8") as fh:
                    fh.write(json.dumps({{"event": "START", "ts": time.time(), **rec}}) + "\\n")

                if "tests::zero_match::" in filters:
                    print("running 0 tests\\n\\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s")
                    raise SystemExit(0)

                if "tests::fail_fast_boom::" in filters:
                    time.sleep(0.08)
                    print("running 1 test\\ntest tests::fail_fast_boom::explode ... FAILED\\n\\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s")
                    raise SystemExit(101)

                if "tests::slow_hang::" in filters:
                    grandchild_pid_file = os.environ.get("AUTO_GRANDCHILD_PID_FILE")
                    if grandchild_pid_file:
                        child = subprocess.Popen(
                            [sys.executable, "-c", "import signal, time; signal.signal(signal.SIGTERM, signal.SIG_IGN); time.sleep(60)"]
                        )
                        Path(grandchild_pid_file).write_text(str(child.pid), encoding="utf-8")
                    signal.signal(signal.SIGTERM, signal.SIG_IGN)
                    time.sleep(60)
                    raise SystemExit(0)

                sleep_ms = int(os.environ.get("AUTO_LANE_SLEEP_MS", "0"))
                if sleep_ms > 0:
                    time.sleep(sleep_ms / 1000.0)

                with log_path.open("a", encoding="utf-8") as fh:
                    fh.write(json.dumps({{"event": "END", "ts": time.time(), **rec}}) + "\\n")

                print(f"running 2 tests\\ntest {{marker}}::case_a ... ok\\ntest {{marker}}::case_b ... ok\\n\\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s")
                """,
            )
            fake_bins[pkg] = exe

        fake_wasm = self.root / "target" / "wasm32-unknown-unknown" / "fast" / "euv_agent_app.wasm"
        fake_cli_bin = self.root / "target" / "fast" / "euv-agent-cli"
        cargo_stub = self.bin_dir / "cargo"
        make_executable(
            cargo_stub,
            f"""
            #!/usr/bin/env python3
            import json, os, stat, sys
            from pathlib import Path

            args = sys.argv[1:]
            with Path(os.environ["AUTO_CARGO_LOG"]).open("a", encoding="utf-8") as fh:
                fh.write(" ".join(args) + "\\n")
            if os.environ.get("CARGO_INCREMENTAL") != "0":
                sys.stderr.write("CARGO_INCREMENTAL must be 0\\n")
                raise SystemExit(91)

            if args and args[0] == "test" and "--no-run" in args:
                mapping = {{
                    "euv-agent-protocol": ("euv_agent_protocol", {str(fake_bins["euv-agent-protocol"])!r}),
                    "euv-agent-runtime": ("euv_agent_runtime", {str(fake_bins["euv-agent-runtime"])!r}),
                    "euv-agent-session": ("euv_agent_session", {str(fake_bins["euv-agent-session"])!r}),
                    "euv-agent-app": ("euv_agent_app", {str(fake_bins["euv-agent-app"])!r}),
                    "euv-agent-cli": ("euv_agent_cli", {str(fake_bins["euv-agent-cli"])!r}),
                }}
                requested = []
                idx = 0
                while idx < len(args):
                    if args[idx] == "-p" and idx + 1 < len(args):
                        requested.append(args[idx + 1])
                        idx += 2
                        continue
                    idx += 1
                for pkg in requested:
                    tname, exe = mapping[pkg]
                    print(json.dumps({{
                        "reason": "compiler-artifact",
                        "package_id": f"path+file:///repo/{{pkg}}#0.10.11",
                        "target": {{"name": tname, "kind": ["lib"]}},
                        "profile": {{"test": True}},
                        "executable": exe,
                    }}))
                raise SystemExit(0)

            if args and args[0] == "build" and "guest-wasm" in args:
                wasm_out = Path({str(fake_wasm)!r})
                wasm_out.parent.mkdir(parents=True, exist_ok=True)
                wasm_out.write_bytes(b"\\x00asm\\x01\\x00\\x00\\x00")
                print(json.dumps({{
                    "reason": "compiler-artifact",
                    "package_id": "path+file:///repo/app#0.10.11",
                    "target": {{"name": "euv_agent_app", "kind": ["cdylib", "rlib"]}},
                    "filenames": [str(wasm_out)],
                }}))
                raise SystemExit(0)

            if args and args[0] == "build" and "euv-agent-cli" in args and "--bin" in args:
                cli_out = Path({str(fake_cli_bin)!r})
                cli_out.parent.mkdir(parents=True, exist_ok=True)
                cli_out.write_text("#!/bin/sh\\necho euv-agent-cli 0.10.11\\n", encoding="utf-8")
                cli_out.chmod(cli_out.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
                print(json.dumps({{
                    "reason": "compiler-artifact",
                    "package_id": "path+file:///repo/cli#0.10.11",
                    "target": {{"name": "euv-agent-cli", "kind": ["bin"]}},
                    "profile": {{"test": False}},
                    "executable": str(cli_out),
                }}))
                raise SystemExit(0)

            sys.stderr.write(f"unexpected cargo invocation: {{args}}\\n")
            raise SystemExit(2)
            """,
        )
        return fake_bins

    def _run_runner(self, args: list[str], extra_env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
        env = dict(self.env)
        if extra_env:
            env.update(extra_env)
        return subprocess.run(
            [sys.executable, "-B", str(RUNNER_PATH), "--repo-root", str(self.repo), "--suites-dir", str(self.suites_dir), *args],
            cwd=self.repo,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=60,
            check=False,
        )

    def test_script_compiles_and_real_suite_manifests_validate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            py_compile.compile(
                str(RUNNER_PATH),
                cfile=str(Path(tmp) / "run_automation_suites.pyc"),
                doraise=True,
            )
        expected_files = {
            "protocol_security.json",
            "runtime_remote_models.json",
            "runtime_subagent_sandbox.json",
            "app_remote_models_privacy.json",
            "app_subagent_ui_redesign.json",
            "app_fullscreen_e2e.json",
            "app_updater_guest.json",
            "session_core.json",
            "cli_e2e.json",
            "script_fixtures.json",
        }
        actual_files = {p.name for p in REAL_SUITES_DIR.glob("*.json")}
        self.assertTrue(expected_files.issubset(actual_files), f"missing manifests: {expected_files - actual_files}")
        lanes = RUNNER.load_suite_manifests(REAL_SUITES_DIR)
        self.assertGreaterEqual(len(lanes), 24)
        quick_lanes = RUNNER.select_lanes(lanes, mode="quick", with_guest_wasm=False)
        gate_lanes = RUNNER.select_lanes(lanes, mode="gate", with_guest_wasm=False)
        ci_wasm_lanes = RUNNER.select_lanes(lanes, mode="ci", with_guest_wasm=True)
        full_lanes = RUNNER.select_lanes(lanes, mode="full", with_guest_wasm=True)
        self.assertGreater(len(quick_lanes), 0)
        self.assertTrue(any(l.id == "session-core-lib" for l in quick_lanes))
        self.assertTrue(any(l.id == "cli-binary-e2e" and l.requires_cli_bin for l in quick_lanes))
        self.assertGreater(len(gate_lanes), 0)
        self.assertTrue(any(l.id == "cli-binary-e2e" and l.requires_cli_bin for l in gate_lanes))
        self.assertFalse(any(l.requires_guest_wasm for l in gate_lanes))
        self.assertTrue(any(l.id == "app-guest-wasm-smoke" for l in ci_wasm_lanes))
        self.assertTrue(any(l.phase == "serial" for l in full_lanes))

    def test_parallel_fanout_isolated_env_serial_phase_and_guest_wasm_report_schema(self) -> None:
        self._install_fake_cargo_and_bins()
        py_fixture = self.repo / "scripts" / "test" / "test-sample-fixture.py"
        make_executable(
            py_fixture,
            """
            #!/usr/bin/env python3
            import os, unittest
            class SampleTests(unittest.TestCase):
                def test_isolated_env_present(self) -> None:
                    self.assertTrue(os.path.isdir(os.environ["EUV_AGENT_HOME"]))
                    self.assertTrue(os.path.isdir(os.environ["TMPDIR"]))
                    self.assertEqual(os.environ["CARGO_INCREMENTAL"], "0")
                    self.assertEqual(os.environ["RUST_TEST_THREADS"], "1")
            if __name__ == "__main__":
                unittest.main()
            """,
        )
        write_json(
            self.suites_dir / "fixture_suite.json",
            {
                "schema_version": 1,
                "suite": "fixture_suite",
                "lanes": [
                    {
                        "id": "par-protocol",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-protocol",
                        "filters": ["tests::pairing::"],
                        "phase": "parallel",
                        "modes": ["ci", "full"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                        "env": {"AUTO_LANE_SLEEP_MS": "220"},
                    },
                    {
                        "id": "par-runtime",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-runtime",
                        "filters": ["tests::bridge::"],
                        "phase": "parallel",
                        "modes": ["ci", "full"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                        "env": {"AUTO_LANE_SLEEP_MS": "220"},
                    },
                    {
                        "id": "par-guest-wasm",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-app",
                        "filters": ["tests::guest_wasm_smoke::"],
                        "phase": "parallel",
                        "modes": ["ci", "full"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                        "requires_guest_wasm": True,
                        "env": {"AUTO_LANE_SLEEP_MS": "220"},
                    },
                    {
                        "id": "par-python",
                        "kind": "python_script",
                        "script": "scripts/test/test-sample-fixture.py",
                        "phase": "parallel",
                        "modes": ["ci", "full"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                    {
                        "id": "serial-budget",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-app",
                        "filters": ["tests::perf::"],
                        "phase": "serial",
                        "modes": ["ci", "full"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                ],
            },
        )
        report_path = self.root / "out" / "report.json"
        proc = self._run_runner(
            ["--mode", "ci", "--workers", "4", "--with-guest-wasm", "--json-out", str(report_path), "--timeout", "60"]
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertTrue(report_path.is_file())

        report = json.loads(report_path.read_text(encoding="utf-8"))
        self.assertEqual(report["schema_version"], 1)
        self.assertTrue(report["ok"])
        self.assertEqual(report["mode"], "ci")
        self.assertEqual(report["workers"], 4)
        self.assertTrue(report["with_guest_wasm"])
        self.assertEqual(report["phase0_build"]["status"], "passed")
        self.assertEqual(report["phase0_build"]["guest_wasm"]["status"], "passed")
        self.assertTrue(report["phase0_build"]["guest_wasm"]["path"].endswith("euv_agent_app.wasm"))
        self.assertEqual(report["totals"]["lanes_total"], 5)
        self.assertEqual(report["totals"]["lanes_passed"], 5)
        self.assertEqual(report["totals"]["lanes_failed"], 0)
        self.assertEqual(report["totals"]["tests_passed"], 9)

        cargo_calls = self.cargo_log.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(cargo_calls), 2, f"expected 1 test build + 1 guest-wasm build, got: {cargo_calls}")
        self.assertIn("--no-run", cargo_calls[0])
        self.assertIn("guest-wasm", cargo_calls[1])

        events = [json.loads(line) for line in self.event_log.read_text(encoding="utf-8").splitlines()]
        starts = {tuple(e["filters"]): e for e in events if e["event"] == "START"}
        ends = {tuple(e["filters"]): e for e in events if e["event"] == "END"}

        # Prove genuine parallel overlap across Phase 1 cargo lanes
        p1_starts = [starts[(f,)]["ts"] for f in ("tests::pairing::", "tests::bridge::", "tests::guest_wasm_smoke::")]
        p1_ends = [ends[(f,)]["ts"] for f in ("tests::pairing::", "tests::bridge::", "tests::guest_wasm_smoke::")]
        self.assertLess(max(p1_starts), min(p1_ends), "Phase 1 parallel lanes must overlap in time")

        # Prove Phase 2 serial lane started strictly AFTER every Phase 1 lane ended
        serial_start_idx = next(
            idx
            for idx, ev in enumerate(events)
            if ev["event"] == "START" and ev["filters"] == ["tests::perf::"]
        )
        p1_end_indices = [
            idx
            for idx, ev in enumerate(events)
            if ev["event"] == "END" and ev["filters"] != ["tests::perf::"]
        ]
        self.assertEqual(len(p1_end_indices), 3)
        self.assertGreater(serial_start_idx, max(p1_end_indices), "Phase 2 serial lane must start after all Phase 1 ends")
        serial_start = starts[("tests::perf::",)]["ts"]
        self.assertGreaterEqual(serial_start, max(p1_ends) - 0.005, "Phase 2 serial lane must not overlap Phase 1")

        # Prove isolated per-lane HOME, EUV_AGENT_HOME, TMPDIR, and guest-wasm env propagation
        agent_homes = {e["agent_home"] for e in starts.values()}
        tmpdirs = {e["tmpdir"] for e in starts.values()}
        homes = {e["home"] for e in starts.values()}
        self.assertEqual(len(agent_homes), 4)
        self.assertEqual(len(tmpdirs), 4)
        self.assertEqual(len(homes), 4)
        for ev in starts.values():
            self.assertEqual(ev["rust_threads"], "1")
            self.assertEqual(ev["incremental"], "0")
            self.assertTrue(ev["guest_wasm"].endswith("euv_agent_app.wasm"))
            self.assertEqual(ev["require_guest_wasm"], "1")

    def test_zero_test_guard_fails_closed_for_cargo_and_python_lanes(self) -> None:
        self._install_fake_cargo_and_bins()
        empty_py = self.repo / "scripts" / "test" / "test-empty.py"
        make_executable(
            empty_py,
            """
            #!/usr/bin/env python3
            import unittest
            if __name__ == "__main__":
                unittest.main()
            """,
        )
        silent_py = self.repo / "scripts" / "test" / "test-silent.py"
        make_executable(
            silent_py,
            """
            #!/usr/bin/env python3
            print("pretending ok with zero tests")
            """,
        )
        write_json(
            self.suites_dir / "zero_guard.json",
            {
                "schema_version": 1,
                "suite": "zero_guard",
                "lanes": [
                    {
                        "id": "cargo-zero",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-protocol",
                        "filters": ["tests::zero_match::"],
                        "phase": "parallel",
                        "modes": ["gate"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                    {
                        "id": "python-zero",
                        "kind": "python_script",
                        "script": "scripts/test/test-empty.py",
                        "phase": "parallel",
                        "modes": ["gate"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                    {
                        "id": "python-silent-zero",
                        "kind": "python_script",
                        "script": "scripts/test/test-silent.py",
                        "phase": "parallel",
                        "modes": ["gate"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                ],
            },
        )
        report_path = self.root / "zero-report.json"
        proc = self._run_runner(["--mode", "gate", "--json-out", str(report_path)])
        self.assertNotEqual(proc.returncode, 0)
        report = json.loads(report_path.read_text(encoding="utf-8"))
        self.assertFalse(report["ok"])
        self.assertEqual(report["totals"]["lanes_failed"], 3)
        for lane in report["lanes"]:
            self.assertEqual(lane["status"], "failed")
            self.assertIn("zero-test guard", lane["error"])

    def test_fail_fast_terminates_running_siblings_and_reaps_process_groups(self) -> None:
        self._install_fake_cargo_and_bins()
        grandchild_pid_file = self.root / "grandchild.pid"
        write_json(
            self.suites_dir / "fail_fast.json",
            {
                "schema_version": 1,
                "suite": "fail_fast",
                "lanes": [
                    {
                        "id": "fast-fail",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-protocol",
                        "filters": ["tests::fail_fast_boom::"],
                        "phase": "parallel",
                        "modes": ["gate"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                    {
                        "id": "slow-sibling",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-runtime",
                        "filters": ["tests::slow_hang::"],
                        "phase": "parallel",
                        "modes": ["gate"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                        "env": {"AUTO_GRANDCHILD_PID_FILE": str(grandchild_pid_file)},
                    },
                    {
                        "id": "serial-after-fail",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-app",
                        "filters": ["tests::perf::"],
                        "phase": "serial",
                        "modes": ["gate"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                ],
            },
        )
        report_path = self.root / "fail-fast-report.json"
        proc = self._run_runner(["--mode", "gate", "--workers", "2", "--fail-fast", "--json-out", str(report_path), "--timeout", "15"])
        self.assertNotEqual(proc.returncode, 0)
        report = json.loads(report_path.read_text(encoding="utf-8"))
        self.assertFalse(report["ok"])
        by_id = {lane["id"]: lane for lane in report["lanes"]}
        self.assertEqual(by_id["fast-fail"]["status"], "failed")
        self.assertEqual(by_id["serial-after-fail"]["status"], "skipped")
        if grandchild_pid_file.is_file():
            child_pid = int(grandchild_pid_file.read_text(encoding="utf-8").strip())
            self.assertFalse(pid_alive(child_pid), f"leaked grandchild process {child_pid}")

    def test_lane_timeout_kills_process_group_and_returns_124(self) -> None:
        self._install_fake_cargo_and_bins()
        grandchild_pid_file = self.root / "timeout-grandchild.pid"
        write_json(
            self.suites_dir / "timeout_suite.json",
            {
                "schema_version": 1,
                "suite": "timeout_suite",
                "lanes": [
                    {
                        "id": "timeout-lane",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-runtime",
                        "filters": ["tests::slow_hang::"],
                        "phase": "parallel",
                        "modes": ["gate"],
                        "timeout_sec": 1,
                        "min_tests": 1,
                        "env": {"AUTO_GRANDCHILD_PID_FILE": str(grandchild_pid_file)},
                    }
                ],
            },
        )
        report_path = self.root / "timeout-report.json"
        proc = self._run_runner(["--mode", "gate", "--json-out", str(report_path), "--timeout", "10"])
        self.assertEqual(proc.returncode, 124)
        report = json.loads(report_path.read_text(encoding="utf-8"))
        self.assertFalse(report["ok"])
        self.assertEqual(report["totals"]["lanes_timed_out"], 1)
        self.assertTrue(report["lanes"][0]["timed_out"])
        if grandchild_pid_file.is_file():
            child_pid = int(grandchild_pid_file.read_text(encoding="utf-8").strip())
            self.assertFalse(pid_alive(child_pid), f"leaked timed-out grandchild {child_pid}")

    def test_requires_cli_bin_prebuilds_once_and_propagates_env(self) -> None:
        self._install_fake_cargo_and_bins()
        cli_fixture = self.repo / "scripts" / "test" / "test-cli-e2e-fixture.py"
        make_executable(
            cli_fixture,
            """
            #!/usr/bin/env python3
            import os, subprocess, unittest
            class CliBinTests(unittest.TestCase):
                def test_cli_bin_env_propagated(self) -> None:
                    cli_bin = os.environ.get("EUV_AGENT_CLI_BIN", "")
                    self.assertTrue(cli_bin.endswith("euv-agent-cli"), cli_bin)
                    self.assertTrue(os.path.isfile(cli_bin))
                    out = subprocess.check_output([cli_bin, "--version"], text=True)
                    self.assertIn("euv-agent-cli", out)
            if __name__ == "__main__":
                unittest.main()
            """,
        )
        write_json(
            self.suites_dir / "session_and_cli.json",
            {
                "schema_version": 1,
                "suite": "cli_e2e",
                "lanes": [
                    {
                        "id": "session-lib",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-session",
                        "filters": ["tests::"],
                        "phase": "parallel",
                        "modes": ["quick", "gate", "ci"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                    {
                        "id": "cli-lib",
                        "kind": "cargo_lib_test",
                        "package": "euv-agent-cli",
                        "filters": ["tests::"],
                        "phase": "parallel",
                        "modes": ["quick", "gate", "ci"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                    },
                    {
                        "id": "cli-bin-e2e",
                        "kind": "python_script",
                        "script": "scripts/test/test-cli-e2e-fixture.py",
                        "phase": "parallel",
                        "modes": ["quick", "gate", "ci"],
                        "timeout_sec": 30,
                        "min_tests": 1,
                        "requires_cli_bin": True,
                    },
                ],
            },
        )
        report_path = self.root / "cli-report.json"
        proc = self._run_runner(
            ["--mode", "quick", "--workers", "3", "--json-out", str(report_path), "--timeout", "30"]
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        report = json.loads(report_path.read_text(encoding="utf-8"))
        self.assertTrue(report["ok"])
        self.assertEqual(report["phase0_build"]["cli_bin"]["status"], "passed")
        self.assertTrue(report["phase0_build"]["cli_bin"]["path"].endswith("euv-agent-cli"))
        self.assertEqual(report["totals"]["lanes_passed"], 3)
        cargo_calls = self.cargo_log.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(cargo_calls), 2, f"expected 1 lib test build + 1 cli bin build, got: {cargo_calls}")
        self.assertIn("-p euv-agent-session", cargo_calls[0])
        self.assertIn("-p euv-agent-cli", cargo_calls[0])
        self.assertIn("build --profile fast -p euv-agent-cli --bin euv-agent-cli", cargo_calls[1])


if __name__ == "__main__":
    unittest.main(verbosity=2)
