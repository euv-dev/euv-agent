#!/usr/bin/env python3
"""Build-once + parallel batch automation suite orchestrator for euv-agent.

Phases:
  Phase 0: Build required Rust lib test binaries once (`cargo test --profile fast
           --no-run --message-format=json -p ... --lib`) and optionally build the
           real Full-App Guest WASM artifact once (`--with-guest-wasm`).
  Phase 1: Execute all parallel lanes concurrently via ThreadPoolExecutor in
           isolated POSIX process groups (`start_new_session=True`, `os.killpg`
           on timeout/abort) with isolated per-lane HOME, EUV_AGENT_HOME, TMPDIR,
           XDG_*, RUST_TEST_THREADS=1, and CARGO_INCREMENTAL=0.
  Phase 2: Execute timing-sensitive serial perf/budget lanes cleanly without CPU
           contention.

Fail-closed invariants:
  - Any lane that exits non-zero, times out, or runs 0 tests fails the entire run.
  - Zero selected/executed lanes fails the entire run.
  - Always emits a deterministic structured JSON report (`schema_version: 1`) when
    `--json-out` is provided.
"""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import asdict, dataclass, field
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from typing import Any


SCHEMA_VERSION = 1
DEFAULT_TIMEOUT_SECONDS = 1800
TIMEOUT_EXIT_CODE = 124
VALID_MODES = ("quick", "gate", "ci", "full")
VALID_KINDS = ("cargo_lib_test", "python_script")
VALID_PHASES = ("parallel", "serial")
LIB_TARGET_KINDS = frozenset({"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"})
DEFAULT_GUEST_WASM_PACKAGE = "euv-agent-app"
DEFAULT_GUEST_WASM_TARGET = "wasm32-unknown-unknown"
DEFAULT_GUEST_WASM_FEATURE = "guest-wasm"
DEFAULT_CLI_PACKAGE = "euv-agent-cli"
DEFAULT_CLI_BIN_NAME = "euv-agent-cli"

_LIBTEST_SUMMARY_RE = re.compile(
    r"test result:\s+(ok|FAILED)\.\s+(\d+)\s+passed;\s+(\d+)\s+failed;\s+(\d+)\s+ignored"
)
_UNITTEST_RAN_RE = re.compile(r"(?m)^Ran\s+(\d+)\s+tests?\s+in\s+")
_SAFE_NAME_RE = re.compile(r"[^a-zA-Z0-9._-]+")


class ManifestError(ValueError):
    """Raised when a suite manifest JSON file fails schema validation."""


@dataclass(frozen=True)
class LaneSpec:
    id: str
    suite: str
    kind: str
    phase: str
    modes: tuple[str, ...]
    timeout_sec: int
    min_tests: int = 1
    requires_guest_wasm: bool = False
    requires_cli_bin: bool = False
    package: str | None = None
    filters: tuple[str, ...] = ()
    script: str | None = None
    args: tuple[str, ...] = ()
    env: dict[str, str] = field(default_factory=dict)


@dataclass
class LaneResult:
    id: str
    suite: str
    kind: str
    phase: str
    status: str
    exit_code: int
    timed_out: bool
    duration_sec: float
    tests_passed: int
    tests_failed: int
    tests_ignored: int
    tests_executed: int
    min_tests: int
    package: str | None = None
    filters: list[str] = field(default_factory=list)
    script: str | None = None
    error: str | None = None
    isolated_env: dict[str, str] = field(default_factory=dict)
    output_tail: str = ""


def utc_now_iso() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def positive_int(value: str) -> int:
    try:
        parsed = int(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("must be an integer") from exc
    if parsed < 1:
        raise argparse.ArgumentTypeError("must be >= 1")
    return parsed


def parse_workers(value: str) -> int:
    if value.strip().upper() == "AUTO":
        return min(6, max(1, os.cpu_count() or 1))
    return positive_int(value)


def default_repo_root() -> Path:
    return Path(__file__).resolve().parents[2]


def find_euv_cli_binary(repo_root: Path) -> Path | None:
    exe_name = "euv.exe" if os.name == "nt" else "euv"
    env_bin = os.environ.get("EUV_CLI_BIN", "").strip()
    if env_bin:
        cand = Path(env_bin).expanduser().resolve()
        if cand.is_file() and os.access(cand, os.X_OK):
            return cand
    for parent_dir in (repo_root.parent, repo_root.parent.parent):
        euv_dir = parent_dir / "euv"
        if not euv_dir.is_dir():
            continue
        for rel in (
            f"target/cli-fast/{exe_name}",
            f"target/release/{exe_name}",
            f"target/debug/{exe_name}",
        ):
            cand = euv_dir / rel
            if cand.is_file() and os.access(cand, os.X_OK):
                return cand
    which_bin = shutil.which(exe_name)
    if which_bin:
        return Path(which_bin).resolve()
    return None


def load_suite_manifests(suites_dir: Path) -> list[LaneSpec]:
    if not suites_dir.is_dir():
        raise ManifestError(f"suites directory not found: {suites_dir}")
    manifest_paths = sorted(suites_dir.glob("*.json"))
    if not manifest_paths:
        raise ManifestError(f"no suite manifests (*.json) found in {suites_dir}")

    lanes: list[LaneSpec] = []
    seen_ids: set[str] = set()
    for manifest_path in manifest_paths:
        try:
            raw = json.loads(manifest_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            raise ManifestError(f"invalid JSON in {manifest_path}: {exc}") from exc
        if not isinstance(raw, dict):
            raise ManifestError(f"{manifest_path}: top-level JSON must be an object")
        if raw.get("schema_version") != SCHEMA_VERSION:
            raise ManifestError(
                f"{manifest_path}: unsupported schema_version {raw.get('schema_version')!r}"
            )
        suite_name = raw.get("suite")
        if not isinstance(suite_name, str) or not suite_name.strip():
            raise ManifestError(f"{manifest_path}: missing non-empty 'suite'")
        raw_lanes = raw.get("lanes")
        if not isinstance(raw_lanes, list) or not raw_lanes:
            raise ManifestError(f"{manifest_path}: 'lanes' must be a non-empty list")

        for idx, item in enumerate(raw_lanes):
            if not isinstance(item, dict):
                raise ManifestError(f"{manifest_path}: lanes[{idx}] must be an object")
            lane_id = item.get("id")
            if not isinstance(lane_id, str) or not lane_id.strip():
                raise ManifestError(f"{manifest_path}: lanes[{idx}] missing 'id'")
            if lane_id in seen_ids:
                raise ManifestError(f"{manifest_path}: duplicate lane id {lane_id!r}")
            seen_ids.add(lane_id)

            kind = item.get("kind")
            if kind not in VALID_KINDS:
                raise ManifestError(
                    f"{manifest_path}: lane {lane_id!r} invalid kind {kind!r}"
                )
            phase = item.get("phase", "parallel")
            if phase not in VALID_PHASES:
                raise ManifestError(
                    f"{manifest_path}: lane {lane_id!r} invalid phase {phase!r}"
                )
            modes_raw = item.get("modes")
            if (
                not isinstance(modes_raw, list)
                or not modes_raw
                or any(m not in VALID_MODES for m in modes_raw)
            ):
                raise ManifestError(
                    f"{manifest_path}: lane {lane_id!r} invalid modes {modes_raw!r}"
                )
            timeout_sec = item.get("timeout_sec", 240)
            if not isinstance(timeout_sec, int) or timeout_sec < 1:
                raise ManifestError(
                    f"{manifest_path}: lane {lane_id!r} invalid timeout_sec {timeout_sec!r}"
                )
            min_tests = item.get("min_tests", 1)
            if not isinstance(min_tests, int) or min_tests < 1:
                raise ManifestError(
                    f"{manifest_path}: lane {lane_id!r} min_tests must be >= 1"
                )
            requires_guest_wasm = bool(item.get("requires_guest_wasm", False))
            requires_cli_bin = bool(item.get("requires_cli_bin", False))
            env_raw = item.get("env", {})
            if not isinstance(env_raw, dict) or any(
                not isinstance(k, str) or not isinstance(v, str)
                for k, v in env_raw.items()
            ):
                raise ManifestError(
                    f"{manifest_path}: lane {lane_id!r} env must map strings to strings"
                )

            package: str | None = None
            filters: tuple[str, ...] = ()
            script: str | None = None
            args_tuple: tuple[str, ...] = ()
            if kind == "cargo_lib_test":
                package_raw = item.get("package")
                filters_raw = item.get("filters")
                if not isinstance(package_raw, str) or not package_raw.strip():
                    raise ManifestError(
                        f"{manifest_path}: lane {lane_id!r} requires non-empty 'package'"
                    )
                if (
                    not isinstance(filters_raw, list)
                    or not filters_raw
                    or any(not isinstance(f, str) or not f.strip() for f in filters_raw)
                ):
                    raise ManifestError(
                        f"{manifest_path}: lane {lane_id!r} requires non-empty 'filters'"
                    )
                package = package_raw.strip()
                filters = tuple(f.strip() for f in filters_raw)
            else:
                script_raw = item.get("script")
                args_raw = item.get("args", [])
                if not isinstance(script_raw, str) or not script_raw.strip():
                    raise ManifestError(
                        f"{manifest_path}: lane {lane_id!r} requires non-empty 'script'"
                    )
                if not isinstance(args_raw, list) or any(
                    not isinstance(a, str) for a in args_raw
                ):
                    raise ManifestError(
                        f"{manifest_path}: lane {lane_id!r} 'args' must be a list of strings"
                    )
                script = script_raw.strip()
                args_tuple = tuple(args_raw)

            lanes.append(
                LaneSpec(
                    id=lane_id.strip(),
                    suite=suite_name.strip(),
                    kind=kind,
                    phase=phase,
                    modes=tuple(modes_raw),
                    timeout_sec=timeout_sec,
                    min_tests=min_tests,
                    requires_guest_wasm=requires_guest_wasm,
                    requires_cli_bin=requires_cli_bin,
                    package=package,
                    filters=filters,
                    script=script,
                    args=args_tuple,
                    env=dict(env_raw),
                )
            )
    return lanes


def select_lanes(
    all_lanes: list[LaneSpec],
    *,
    mode: str,
    with_guest_wasm: bool,
    suite_filters: set[str] | None = None,
) -> list[LaneSpec]:
    selected: list[LaneSpec] = []
    for lane in all_lanes:
        if suite_filters and lane.suite not in suite_filters and lane.id not in suite_filters:
            continue
        if mode in lane.modes:
            if lane.requires_guest_wasm and not with_guest_wasm:
                continue
            selected.append(lane)
        elif with_guest_wasm and lane.requires_guest_wasm:
            selected.append(lane)
    return selected


def isolated_lane_env(
    base_env: dict[str, str],
    lane_root: Path,
    extra_env: dict[str, str] | None = None,
) -> dict[str, str]:
    tmp_dir = lane_root / "tmp"
    home_dir = lane_root / "home"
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
    env["PYTHONDONTWRITEBYTECODE"] = "1"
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
    if os.name == "posix" and sys.executable:
        shim_bin = lane_root / "pybin"
        shim_bin.mkdir(parents=True, exist_ok=True)
        py3_shim = shim_bin / "python3"
        if not py3_shim.exists():
            try:
                py3_shim.symlink_to(sys.executable)
            except OSError:
                pass
        if py3_shim.exists():
            existing_path = env.get("PATH", "")
            env["PATH"] = (
                f"{shim_bin}{os.pathsep}{existing_path}" if existing_path else str(shim_bin)
            )
    if extra_env:
        env.update(extra_env)
    return env


def parse_lib_test_executables_by_package(
    stdout: str,
    packages: list[str],
) -> dict[str, str]:
    norm_to_pkg = {pkg.replace("-", "_"): pkg for pkg in packages}
    mapping: dict[str, str] = {}
    for line in stdout.splitlines():
        text = line.strip()
        if not text.startswith("{"):
            continue
        try:
            message = json.loads(text)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-artifact":
            continue
        if message.get("profile", {}).get("test") is not True:
            continue
        executable = message.get("executable")
        if not executable:
            continue
        target = message.get("target", {})
        kinds = set(target.get("kind", []))
        if not (kinds & LIB_TARGET_KINDS):
            continue
        target_name = str(target.get("name", ""))
        matched_pkg: str | None = None
        if target_name in norm_to_pkg:
            matched_pkg = norm_to_pkg[target_name]
        else:
            pkg_id = str(message.get("package_id", ""))
            for pkg in packages:
                if (
                    pkg_id.startswith(f"{pkg} ")
                    or f"/{pkg}#" in pkg_id
                    or f"#{pkg}@" in pkg_id
                    or pkg_id == pkg
                ):
                    matched_pkg = pkg
                    break
        if matched_pkg is not None:
            mapping[matched_pkg] = str(executable)
    return mapping


def parse_wasm_artifact_from_cargo_json(stdout: str) -> Path | None:
    for line in stdout.splitlines():
        text = line.strip()
        if not text.startswith("{"):
            continue
        try:
            message = json.loads(text)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-artifact":
            continue
        for filename in message.get("filenames", []):
            if isinstance(filename, str) and filename.endswith(".wasm"):
                candidate = Path(filename)
                if candidate.is_file():
                    return candidate
    return None


def parse_bin_executable_from_cargo_json(stdout: str, bin_name: str) -> Path | None:
    fallback: Path | None = None
    for line in stdout.splitlines():
        text = line.strip()
        if not text.startswith("{"):
            continue
        try:
            message = json.loads(text)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-artifact":
            continue
        if message.get("profile", {}).get("test") is True:
            continue
        executable = message.get("executable")
        if not isinstance(executable, str) or not executable:
            continue
        target = message.get("target", {})
        kinds = set(target.get("kind", []))
        if "bin" not in kinds:
            continue
        candidate = Path(executable)
        if not candidate.is_file():
            continue
        if str(target.get("name", "")) == bin_name:
            return candidate
        if fallback is None:
            fallback = candidate
    return fallback


def parse_libtest_counts(output: str) -> tuple[bool, int, int, int]:
    matches = list(_LIBTEST_SUMMARY_RE.finditer(output))
    if not matches:
        return False, 0, 0, 0
    passed = sum(int(m.group(2)) for m in matches)
    failed = sum(int(m.group(3)) for m in matches)
    ignored = sum(int(m.group(4)) for m in matches)
    return True, passed, failed, ignored


def parse_python_unittest_count(output: str) -> int | None:
    matches = list(_UNITTEST_RAN_RE.finditer(output))
    if not matches:
        return None
    return sum(int(m.group(1)) for m in matches)


def terminate_process_group(process: subprocess.Popen[bytes]) -> None:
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
        process.wait()
        return
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        process.wait(timeout=1.0)
    except subprocess.TimeoutExpired:
        pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait()


def spawn_isolated(
    command: list[str],
    cwd: Path,
    env: dict[str, str],
    *,
    stdout: int | None = subprocess.PIPE,
    stderr: int | None = subprocess.STDOUT,
) -> subprocess.Popen[bytes]:
    if os.name == "posix":
        return subprocess.Popen(
            command,
            cwd=cwd,
            env=env,
            stdout=stdout,
            stderr=stderr,
            start_new_session=True,
        )
    return subprocess.Popen(
        command,
        cwd=cwd,
        env=env,
        stdout=stdout,
        stderr=stderr,
        creationflags=subprocess.CREATE_NEW_PROCESS_GROUP,
    )


class ProcessGroupRegistry:
    """Tracks active isolated subprocesses and terminates every group cleanly."""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._procs: set[subprocess.Popen[bytes]] = set()
        self.aborted = threading.Event()

    def run_captured(
        self,
        command: list[str],
        *,
        cwd: Path,
        env: dict[str, str],
        timeout_sec: float,
        merge_stderr: bool = True,
    ) -> tuple[int, bool, str, str]:
        if self.aborted.is_set():
            return TIMEOUT_EXIT_CODE, False, "", ""
        if timeout_sec <= 0:
            return TIMEOUT_EXIT_CODE, True, "", "timeout budget exhausted before start"
        proc = spawn_isolated(
            command,
            cwd,
            env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT if merge_stderr else subprocess.PIPE,
        )
        with self._lock:
            if self.aborted.is_set():
                terminate_process_group(proc)
                return TIMEOUT_EXIT_CODE, False, "", ""
            self._procs.add(proc)
        try:
            out_bytes, err_bytes = proc.communicate(timeout=timeout_sec)
            out_text = out_bytes.decode("utf-8", "replace") if out_bytes else ""
            err_text = err_bytes.decode("utf-8", "replace") if err_bytes else ""
            code = 128 - proc.returncode if proc.returncode < 0 else proc.returncode
            return code, False, out_text, err_text
        except subprocess.TimeoutExpired:
            terminate_process_group(proc)
            return TIMEOUT_EXIT_CODE, True, "", f"timed out after {timeout_sec:.1f}s"
        finally:
            with self._lock:
                self._procs.discard(proc)

    def abort_all(self) -> None:
        self.aborted.set()
        with self._lock:
            procs = list(self._procs)
        for proc in procs:
            terminate_process_group(proc)


def tail_lines(text: str, limit: int = 30) -> str:
    lines = text.splitlines()
    if len(lines) <= limit:
        return text.strip()
    return "\n".join(lines[-limit:]).strip()


def run_phase0_build(
    *,
    repo_root: Path,
    packages: list[str],
    profile: str,
    with_guest_wasm: bool,
    guest_wasm_path_override: str | None,
    guest_wasm_profile: str,
    build_cli_bin: bool = False,
    base_env: dict[str, str],
    registry: ProcessGroupRegistry,
    deadline: float,
) -> tuple[bool, dict[str, Any], dict[str, str], Path | None, Path | None]:
    started = time.monotonic()
    build_env = dict(base_env)
    build_env["CARGO_INCREMENTAL"] = "0"
    executables: dict[str, str] = {}
    phase0_info: dict[str, Any] = {
        "status": "passed",
        "duration_sec": 0.0,
        "packages": list(packages),
        "executables": {},
        "error": None,
        "guest_wasm": {
            "requested": bool(with_guest_wasm or guest_wasm_path_override),
            "status": "skipped",
            "path": None,
            "duration_sec": 0.0,
            "error": None,
        },
        "cli_bin": {
            "requested": bool(build_cli_bin),
            "status": "skipped",
            "path": None,
            "duration_sec": 0.0,
            "error": None,
        },
    }

    if packages:
        cmd = ["cargo", "test", "--profile", profile, "--no-run", "--message-format=json"]
        for pkg in packages:
            cmd.extend(["-p", pkg])
        cmd.append("--lib")
        print(f"\n==> [phase0] {shlex.join(cmd)}", flush=True)
        rem = deadline - time.monotonic()
        code, timed_out, stdout, stderr = registry.run_captured(
            cmd,
            cwd=repo_root,
            env=build_env,
            timeout_sec=rem,
            merge_stderr=False,
        )
        if timed_out or code != 0:
            phase0_info["status"] = "timed_out" if timed_out else "failed"
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            phase0_info["error"] = (
                f"phase0 cargo build timed out"
                if timed_out
                else f"phase0 cargo build failed (exit {code}): {tail_lines(stderr or stdout)}"
            )
            if stderr:
                sys.stderr.write(stderr)
                sys.stderr.flush()
            return False, phase0_info, {}, None, None

        executables = parse_lib_test_executables_by_package(stdout, packages)
        missing = [pkg for pkg in packages if pkg not in executables]
        if missing:
            phase0_info["status"] = "failed"
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            phase0_info["error"] = (
                f"phase0 cargo build did not emit lib test executable(s) for: {', '.join(missing)}"
            )
            return False, phase0_info, executables, None, None
        phase0_info["executables"] = dict(executables)

    resolved_guest_wasm: Path | None = None
    if guest_wasm_path_override:
        candidate = Path(guest_wasm_path_override).resolve()
        if not candidate.is_file():
            phase0_info["status"] = "failed"
            phase0_info["guest_wasm"]["status"] = "failed"
            phase0_info["guest_wasm"]["error"] = f"guest wasm path not found: {candidate}"
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            return False, phase0_info, executables, None, None
        resolved_guest_wasm = candidate
        phase0_info["guest_wasm"]["status"] = "reused"
        phase0_info["guest_wasm"]["path"] = str(candidate)
    elif with_guest_wasm:
        wasm_started = time.monotonic()
        wasm_cmd = [
            "cargo",
            "build",
            "-p",
            DEFAULT_GUEST_WASM_PACKAGE,
            "--lib",
            "--target",
            DEFAULT_GUEST_WASM_TARGET,
            "--no-default-features",
            "--features",
            DEFAULT_GUEST_WASM_FEATURE,
            "--message-format=json",
        ]
        if guest_wasm_profile == "release":
            wasm_cmd.append("--release")
        elif guest_wasm_profile != "dev":
            wasm_cmd.extend(["--profile", guest_wasm_profile])
        print(f"\n==> [phase0 guest-wasm] {shlex.join(wasm_cmd)}", flush=True)
        rem = deadline - time.monotonic()
        code, timed_out, stdout, stderr = registry.run_captured(
            wasm_cmd,
            cwd=repo_root,
            env=build_env,
            timeout_sec=rem,
            merge_stderr=False,
        )
        wasm_elapsed = round(time.monotonic() - wasm_started, 3)
        phase0_info["guest_wasm"]["duration_sec"] = wasm_elapsed
        if timed_out or code != 0:
            phase0_info["status"] = "timed_out" if timed_out else "failed"
            phase0_info["guest_wasm"]["status"] = "timed_out" if timed_out else "failed"
            phase0_info["guest_wasm"]["error"] = (
                "guest wasm build timed out"
                if timed_out
                else f"guest wasm build failed (exit {code}): {tail_lines(stderr or stdout)}"
            )
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            if stderr:
                sys.stderr.write(stderr)
                sys.stderr.flush()
            return False, phase0_info, executables, None, None
        resolved_guest_wasm = parse_wasm_artifact_from_cargo_json(stdout)
        target_root = Path(
            build_env.get("CARGO_TARGET_DIR", str(repo_root / "target"))
        )
        prof_dir = "debug" if guest_wasm_profile == "dev" else guest_wasm_profile
        if resolved_guest_wasm is None:
            fallback = (
                target_root
                / DEFAULT_GUEST_WASM_TARGET
                / prof_dir
                / "euv_agent_app.wasm"
            )
            if fallback.is_file():
                resolved_guest_wasm = fallback
        if resolved_guest_wasm is None or not resolved_guest_wasm.is_file():
            phase0_info["status"] = "failed"
            phase0_info["guest_wasm"]["status"] = "failed"
            phase0_info["guest_wasm"]["error"] = (
                "guest wasm build succeeded but no .wasm artifact was found"
            )
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            return False, phase0_info, executables, None, None
        if (repo_root / "Cargo.toml").is_file() and resolved_guest_wasm.stat().st_size > 64:
            euv_bin = find_euv_cli_binary(repo_root)
            if euv_bin is None:
                phase0_info["status"] = "failed"
                phase0_info["guest_wasm"]["status"] = "failed"
                phase0_info["guest_wasm"]["error"] = (
                    "euv CLI binary not found; `euv update build-guest` is required to strip dead wasm-bindgen imports"
                )
                phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
                return False, phase0_info, executables, None, None
            stripped_out = target_root / "guest-wasm" / prof_dir / "euv_agent_app.wasm"
            stripped_out.parent.mkdir(parents=True, exist_ok=True)
            strip_cmd = [
                str(euv_bin),
                "update",
                "build-guest",
                "--input-wasm",
                str(resolved_guest_wasm),
                "--out",
                str(stripped_out),
                "--skip-wasm-opt",
                "--json",
            ]
            print(f"\n==> [phase0 guest-wasm strip] {shlex.join(strip_cmd)}", flush=True)
            rem = deadline - time.monotonic()
            strip_code, strip_timed_out, strip_stdout, strip_stderr = registry.run_captured(
                strip_cmd,
                cwd=repo_root,
                env=build_env,
                timeout_sec=rem,
                merge_stderr=False,
            )
            phase0_info["guest_wasm"]["duration_sec"] = round(time.monotonic() - wasm_started, 3)
            if strip_timed_out or strip_code != 0 or not stripped_out.is_file():
                phase0_info["status"] = "timed_out" if strip_timed_out else "failed"
                phase0_info["guest_wasm"]["status"] = "timed_out" if strip_timed_out else "failed"
                phase0_info["guest_wasm"]["error"] = (
                    "guest wasm strip timed out"
                    if strip_timed_out
                    else f"euv update build-guest strip failed (exit {strip_code}): {tail_lines(strip_stderr or strip_stdout)}"
                )
                phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
                if strip_stderr:
                    sys.stderr.write(strip_stderr)
                    sys.stderr.flush()
                return False, phase0_info, executables, None, None
            resolved_guest_wasm = stripped_out
        phase0_info["guest_wasm"]["status"] = "passed"
        phase0_info["guest_wasm"]["path"] = str(resolved_guest_wasm)

    resolved_cli_bin: Path | None = None
    if build_cli_bin:
        cli_started = time.monotonic()
        cli_cmd = [
            "cargo",
            "build",
            "--profile",
            profile,
            "-p",
            DEFAULT_CLI_PACKAGE,
            "--bin",
            DEFAULT_CLI_BIN_NAME,
            "--message-format=json",
        ]
        print(f"\n==> [phase0 cli-bin] {shlex.join(cli_cmd)}", flush=True)
        rem = deadline - time.monotonic()
        code, timed_out, stdout, stderr = registry.run_captured(
            cli_cmd,
            cwd=repo_root,
            env=build_env,
            timeout_sec=rem,
            merge_stderr=False,
        )
        phase0_info["cli_bin"]["duration_sec"] = round(time.monotonic() - cli_started, 3)
        if timed_out or code != 0:
            phase0_info["status"] = "timed_out" if timed_out else "failed"
            phase0_info["cli_bin"]["status"] = "timed_out" if timed_out else "failed"
            phase0_info["cli_bin"]["error"] = (
                "cli binary build timed out"
                if timed_out
                else f"cli binary build failed (exit {code}): {tail_lines(stderr or stdout)}"
            )
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            if stderr:
                sys.stderr.write(stderr)
                sys.stderr.flush()
            return False, phase0_info, executables, resolved_guest_wasm, None
        resolved_cli_bin = parse_bin_executable_from_cargo_json(stdout, DEFAULT_CLI_BIN_NAME)
        if resolved_cli_bin is None:
            target_root = Path(
                build_env.get("CARGO_TARGET_DIR", str(repo_root / "target"))
            )
            prof_dir = "debug" if profile == "dev" else profile
            exe_name = f"{DEFAULT_CLI_BIN_NAME}.exe" if os.name == "nt" else DEFAULT_CLI_BIN_NAME
            fallback = target_root / prof_dir / exe_name
            if fallback.is_file():
                resolved_cli_bin = fallback
        if resolved_cli_bin is None or not resolved_cli_bin.is_file():
            phase0_info["status"] = "failed"
            phase0_info["cli_bin"]["status"] = "failed"
            phase0_info["cli_bin"]["error"] = (
                "cli binary build succeeded but no euv-agent-cli executable was found"
            )
            phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
            return False, phase0_info, executables, resolved_guest_wasm, None
        phase0_info["cli_bin"]["status"] = "passed"
        phase0_info["cli_bin"]["path"] = str(resolved_cli_bin)

    phase0_info["duration_sec"] = round(time.monotonic() - started, 3)
    return True, phase0_info, executables, resolved_guest_wasm, resolved_cli_bin


def execute_lane(
    lane: LaneSpec,
    *,
    repo_root: Path,
    executables: dict[str, str],
    guest_wasm_path: Path | None,
    cli_bin_path: Path | None = None,
    base_env: dict[str, str],
    registry: ProcessGroupRegistry,
    deadline: float,
    output_lock: threading.Lock,
    fail_fast: bool,
) -> LaneResult:
    if registry.aborted.is_set():
        return LaneResult(
            id=lane.id,
            suite=lane.suite,
            kind=lane.kind,
            phase=lane.phase,
            status="skipped",
            exit_code=0,
            timed_out=False,
            duration_sec=0.0,
            tests_passed=0,
            tests_failed=0,
            tests_ignored=0,
            tests_executed=0,
            min_tests=lane.min_tests,
            package=lane.package,
            filters=list(lane.filters),
            script=lane.script,
            error="skipped due to --fail-fast or abort",
        )

    started = time.monotonic()
    safe_id = _SAFE_NAME_RE.sub("-", lane.id)[:48]
    with tempfile.TemporaryDirectory(prefix=f"euv-auto-{safe_id}-") as temp_dir:
        extra_env = dict(lane.env)
        if guest_wasm_path is not None:
            extra_env["EUV_AGENT_E2E_GUEST_WASM"] = str(guest_wasm_path)
            extra_env["EUV_AGENT_REQUIRE_REAL_GUEST_WASM"] = "1"
        if cli_bin_path is not None:
            extra_env["EUV_AGENT_CLI_BIN"] = str(cli_bin_path)
        lane_env = isolated_lane_env(base_env, Path(temp_dir), extra_env=extra_env)
        env_snapshot = {
            "HOME": lane_env["HOME"],
            "EUV_AGENT_HOME": lane_env["EUV_AGENT_HOME"],
            "TMPDIR": lane_env["TMPDIR"],
            "XDG_CONFIG_HOME": lane_env["XDG_CONFIG_HOME"],
            "XDG_DATA_HOME": lane_env["XDG_DATA_HOME"],
            "XDG_CACHE_HOME": lane_env["XDG_CACHE_HOME"],
            "RUST_TEST_THREADS": lane_env["RUST_TEST_THREADS"],
            "CARGO_INCREMENTAL": lane_env["CARGO_INCREMENTAL"],
        }
        if cli_bin_path is not None:
            env_snapshot["EUV_AGENT_CLI_BIN"] = lane_env["EUV_AGENT_CLI_BIN"]

        if lane.kind == "cargo_lib_test":
            assert lane.package is not None
            exe = executables[lane.package]
            command = [exe, "--nocapture", "--test-threads=1", *lane.filters]
        else:
            assert lane.script is not None
            script_path = Path(lane.script)
            if not script_path.is_absolute():
                script_path = repo_root / script_path
            command = [sys.executable, "-B", str(script_path), *lane.args]

        rem = max(0.0, deadline - time.monotonic())
        effective_timeout = min(float(lane.timeout_sec), rem)
        code, timed_out, output, err_msg = registry.run_captured(
            command,
            cwd=repo_root,
            env=lane_env,
            timeout_sec=effective_timeout,
            merge_stderr=True,
        )
        duration_sec = round(time.monotonic() - started, 3)

        tests_passed = 0
        tests_failed = 0
        tests_ignored = 0
        tests_executed = 0
        error: str | None = None
        status = "passed"

        if timed_out:
            status = "timed_out"
            error = err_msg or f"lane timed out after {effective_timeout:.1f}s"
        elif code != 0:
            status = "failed"
            if lane.kind == "cargo_lib_test":
                matched, p_cnt, f_cnt, i_cnt = parse_libtest_counts(output)
                if matched:
                    tests_passed, tests_failed, tests_ignored = p_cnt, f_cnt, i_cnt
                    tests_executed = p_cnt + f_cnt
                error = f"lane exited with status {code}"
            else:
                ran = parse_python_unittest_count(output)
                if ran is not None:
                    tests_executed = ran
                if ran == 0 and lane.min_tests > 0:
                    error = (
                        f"zero-test guard failed: executed=0, passed=0, "
                        f"min_tests={lane.min_tests} (exit {code})"
                    )
                else:
                    error = f"lane exited with status {code}"
        else:
            if lane.kind == "cargo_lib_test":
                matched, p_cnt, f_cnt, i_cnt = parse_libtest_counts(output)
                tests_passed, tests_failed, tests_ignored = p_cnt, f_cnt, i_cnt
                tests_executed = p_cnt + f_cnt
                if not matched or tests_executed == 0 or tests_passed < lane.min_tests:
                    status = "failed"
                    code = 1
                    error = (
                        f"zero-test guard failed: executed={tests_executed}, "
                        f"passed={tests_passed}, min_tests={lane.min_tests}"
                    )
            else:
                ran = parse_python_unittest_count(output)
                if ran is None:
                    status = "failed"
                    code = 1
                    error = (
                        f"zero-test guard failed: python script emitted no unittest "
                        f"'Ran N tests' summary (min_tests={lane.min_tests})"
                    )
                else:
                    tests_passed = ran
                    tests_executed = ran
                    if tests_executed == 0 or tests_passed < lane.min_tests:
                        status = "failed"
                        code = 1
                        error = (
                            f"zero-test guard failed: executed={tests_executed}, "
                            f"passed={tests_passed}, min_tests={lane.min_tests}"
                        )

        with output_lock:
            print(
                f"\n==> [{lane.phase}] {lane.suite}/{lane.id} "
                f"status={status} tests={tests_passed}/{tests_executed} "
                f"duration={duration_sec:.2f}s",
                flush=True,
            )
            if status != "passed" and output:
                sys.stdout.write(output)
                if not output.endswith("\n"):
                    sys.stdout.write("\n")
                sys.stdout.flush()
            if error:
                print(f"    error: {error}", flush=True)

        if status != "passed" and (fail_fast or timed_out and time.monotonic() >= deadline):
            registry.abort_all()

        return LaneResult(
            id=lane.id,
            suite=lane.suite,
            kind=lane.kind,
            phase=lane.phase,
            status=status,
            exit_code=code,
            timed_out=timed_out,
            duration_sec=duration_sec,
            tests_passed=tests_passed,
            tests_failed=tests_failed,
            tests_ignored=tests_ignored,
            tests_executed=tests_executed,
            min_tests=lane.min_tests,
            package=lane.package,
            filters=list(lane.filters),
            script=lane.script,
            error=error,
            isolated_env=env_snapshot,
            output_tail=tail_lines(output) if status != "passed" else "",
        )


def write_json_report(report: dict[str, Any], path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(report, indent=2, sort_keys=False) + "\n", encoding="utf-8")


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Run modular euv-agent automation suites (build-once + parallel batch + serial phase)."
    )
    parser.add_argument(
        "--mode",
        choices=VALID_MODES,
        default="gate",
        help="Execution mode selecting lanes from suite manifests (default: gate).",
    )
    parser.add_argument(
        "--workers",
        default="AUTO",
        help="Max concurrent workers for Phase 1 parallel lanes ('AUTO' or positive integer).",
    )
    parser.add_argument(
        "--with-guest-wasm",
        action="store_true",
        help="Build real euv-agent-app guest WASM once in Phase 0 and enforce guest WASM smoke lanes.",
    )
    parser.add_argument(
        "--guest-wasm-path",
        default=None,
        help="Optional pre-built real guest .wasm path (implies EUV_AGENT_REQUIRE_REAL_GUEST_WASM=1).",
    )
    parser.add_argument(
        "--guest-wasm-profile",
        default="fast",
        help="Cargo profile for Phase 0 guest WASM build (default: fast).",
    )
    parser.add_argument(
        "--profile",
        default="fast",
        help="Cargo test build profile for Phase 0 (default: fast).",
    )
    parser.add_argument(
        "--fail-fast",
        action="store_true",
        help="Abort running and remaining lanes immediately upon first failure.",
    )
    parser.add_argument(
        "--json-out",
        default=None,
        help="Write structured schema_version=1 JSON report to this path.",
    )
    parser.add_argument(
        "--timeout",
        type=positive_int,
        default=DEFAULT_TIMEOUT_SECONDS,
        help=f"Overall run timeout in seconds (default: {DEFAULT_TIMEOUT_SECONDS}).",
    )
    parser.add_argument(
        "--suites-dir",
        default=None,
        help="Directory containing modular suite manifest JSON files.",
    )
    parser.add_argument(
        "--suite",
        action="append",
        default=None,
        help="Optional repeatable suite or lane ID filter.",
    )
    parser.add_argument(
        "--repo-root",
        default=None,
        help="Repository root directory (defaults to workspace root).",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    try:
        workers = parse_workers(str(args.workers))
    except argparse.ArgumentTypeError as exc:
        print(f"run_automation_suites: invalid --workers: {exc}", file=sys.stderr, flush=True)
        return 2

    repo_root = Path(args.repo_root).resolve() if args.repo_root else default_repo_root()
    suites_dir = (
        Path(args.suites_dir).resolve()
        if args.suites_dir
        else (repo_root / "scripts" / "test" / "automation_suites")
    )
    with_guest_wasm = bool(args.with_guest_wasm or args.guest_wasm_path)
    started_at = utc_now_iso()
    started_mono = time.monotonic()
    deadline = started_mono + float(args.timeout)

    try:
        all_lanes = load_suite_manifests(suites_dir)
    except ManifestError as exc:
        print(f"run_automation_suites: {exc}", file=sys.stderr, flush=True)
        return 2

    suite_filters = set(args.suite) if args.suite else None
    selected = select_lanes(
        all_lanes,
        mode=args.mode,
        with_guest_wasm=with_guest_wasm,
        suite_filters=suite_filters,
    )
    if not selected:
        report = {
            "schema_version": SCHEMA_VERSION,
            "ok": False,
            "mode": args.mode,
            "workers": workers,
            "with_guest_wasm": with_guest_wasm,
            "fail_fast": bool(args.fail_fast),
            "timeout_sec": args.timeout,
            "started_at": started_at,
            "finished_at": utc_now_iso(),
            "duration_sec": round(time.monotonic() - started_mono, 3),
            "repo_root": str(repo_root),
            "suites_dir": str(suites_dir),
            "error": "zero lanes selected for execution",
            "phase0_build": {"status": "skipped", "duration_sec": 0.0, "packages": [], "executables": {}},
            "lanes": [],
            "totals": {
                "lanes_total": 0,
                "lanes_passed": 0,
                "lanes_failed": 0,
                "lanes_timed_out": 0,
                "lanes_skipped": 0,
                "tests_passed": 0,
                "tests_failed": 0,
                "tests_ignored": 0,
                "tests_executed": 0,
            },
        }
        if args.json_out:
            write_json_report(report, Path(args.json_out))
        print("run_automation_suites: zero lanes selected", file=sys.stderr, flush=True)
        return 1

    packages: list[str] = []
    for lane in selected:
        if lane.kind == "cargo_lib_test" and lane.package and lane.package not in packages:
            packages.append(lane.package)
    needs_cli_bin = any(lane.requires_cli_bin or lane.suite == "cli_e2e" for lane in selected)

    registry = ProcessGroupRegistry()
    output_lock = threading.Lock()
    base_env = os.environ.copy()
    base_env["CARGO_INCREMENTAL"] = "0"

    def handle_sigterm(signum: int, _frame: Any) -> None:
        registry.abort_all()
        raise SystemExit(128 + signum)

    previous_sigterm = signal.signal(signal.SIGTERM, handle_sigterm)
    lane_results_by_id: dict[str, LaneResult] = {}
    phase0_ok = False
    phase0_info: dict[str, Any] = {}
    try:
        phase0_ok, phase0_info, executables, guest_wasm_path, cli_bin_path = run_phase0_build(
            repo_root=repo_root,
            packages=packages,
            profile=args.profile,
            with_guest_wasm=with_guest_wasm,
            guest_wasm_path_override=args.guest_wasm_path,
            guest_wasm_profile=args.guest_wasm_profile,
            build_cli_bin=needs_cli_bin,
            base_env=base_env,
            registry=registry,
            deadline=deadline,
        )
        if phase0_ok:
            parallel_lanes = [lane for lane in selected if lane.phase == "parallel"]
            serial_lanes = [lane for lane in selected if lane.phase == "serial"]

            if parallel_lanes:
                pool_size = min(workers, len(parallel_lanes))
                with ThreadPoolExecutor(max_workers=pool_size) as pool:
                    future_map = {
                        pool.submit(
                            execute_lane,
                            lane,
                            repo_root=repo_root,
                            executables=executables,
                            guest_wasm_path=guest_wasm_path,
                            cli_bin_path=cli_bin_path,
                            base_env=base_env,
                            registry=registry,
                            deadline=deadline,
                            output_lock=output_lock,
                            fail_fast=bool(args.fail_fast),
                        ): lane
                        for lane in parallel_lanes
                    }
                    for future in as_completed(future_map):
                        res = future.result()
                        lane_results_by_id[res.id] = res

            for lane in serial_lanes:
                res = execute_lane(
                    lane,
                    repo_root=repo_root,
                    executables=executables,
                    guest_wasm_path=guest_wasm_path,
                    cli_bin_path=cli_bin_path,
                    base_env=base_env,
                    registry=registry,
                    deadline=deadline,
                    output_lock=output_lock,
                    fail_fast=bool(args.fail_fast),
                )
                lane_results_by_id[res.id] = res
    except KeyboardInterrupt:
        registry.abort_all()
        return 130
    finally:
        registry.abort_all()
        signal.signal(signal.SIGTERM, previous_sigterm)

    ordered_results = [
        lane_results_by_id[lane.id]
        for lane in selected
        if lane.id in lane_results_by_id
    ]
    lanes_passed = sum(1 for r in ordered_results if r.status == "passed")
    lanes_failed = sum(1 for r in ordered_results if r.status == "failed")
    lanes_timed_out = sum(1 for r in ordered_results if r.status == "timed_out")
    lanes_skipped = sum(1 for r in ordered_results if r.status == "skipped")
    tests_passed = sum(r.tests_passed for r in ordered_results)
    tests_failed = sum(r.tests_failed for r in ordered_results)
    tests_ignored = sum(r.tests_ignored for r in ordered_results)
    tests_executed = sum(r.tests_executed for r in ordered_results)

    overall_ok = (
        phase0_ok
        and len(ordered_results) == len(selected)
        and lanes_failed == 0
        and lanes_timed_out == 0
        and lanes_skipped == 0
        and lanes_passed == len(selected)
        and tests_executed > 0
    )

    report = {
        "schema_version": SCHEMA_VERSION,
        "ok": overall_ok,
        "mode": args.mode,
        "workers": workers,
        "with_guest_wasm": with_guest_wasm,
        "fail_fast": bool(args.fail_fast),
        "timeout_sec": args.timeout,
        "started_at": started_at,
        "finished_at": utc_now_iso(),
        "duration_sec": round(time.monotonic() - started_mono, 3),
        "repo_root": str(repo_root),
        "suites_dir": str(suites_dir),
        "phase0_build": phase0_info,
        "lanes": [asdict(r) for r in ordered_results],
        "totals": {
            "lanes_total": len(selected),
            "lanes_passed": lanes_passed,
            "lanes_failed": lanes_failed,
            "lanes_timed_out": lanes_timed_out,
            "lanes_skipped": lanes_skipped,
            "tests_passed": tests_passed,
            "tests_failed": tests_failed,
            "tests_ignored": tests_ignored,
            "tests_executed": tests_executed,
        },
    }

    if args.json_out:
        write_json_report(report, Path(args.json_out))

    if not phase0_ok:
        phase0_err = (
            phase0_info.get("error")
            or phase0_info.get("guest_wasm", {}).get("error")
            or phase0_info.get("cli_bin", {}).get("error")
            or "phase0 build failed"
        )
        print(f"run_automation_suites: phase0 failed: {phase0_err}", file=sys.stderr, flush=True)
    print(
        f"\nautomation-suites ({args.mode}): ok={overall_ok} "
        f"lanes={lanes_passed}/{len(selected)} tests={tests_passed} "
        f"duration={report['duration_sec']:.2f}s",
        flush=True,
    )
    if not overall_ok:
        if lanes_timed_out > 0 or phase0_info.get("status") == "timed_out":
            return TIMEOUT_EXIT_CODE
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
