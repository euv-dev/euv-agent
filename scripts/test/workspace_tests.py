#!/usr/bin/env python3
"""Run a complete Cargo workspace while keeping timing-sensitive tests serial.

Usage: python3.14 -B scripts/test/workspace_tests.py [cli-fast|fast] [--test-threads N] [--phase-timeout SECONDS]

The default flavor is detected from the workspace root's Cargo.toml.  Pass
``cli-fast`` or ``fast`` explicitly when a workspace defines both profiles.
Timing-sensitive phases run first and never overlap the parallel phase.
"""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import shlex
import signal
import subprocess
import sys
import tempfile
import threading
import time
import tomllib


STRICT_TEST_FILTER = "tests::video_worker_wake::"
APP_SERIAL_PATTERNS = (
    "hitch",
    "budget_compliant",
    "cached_water",
    "::perf::",
    "instant_responsive",
    "latency",
    "under_budget",
)
APP_SWEEP_PATTERNS = (
    "all_26_pages",
    "all_showcase",
    "all_23_routes",
    "responsive_five_widths",
    "all_viewports",
    "multi_viewport",
)
RUNTIME_SERIAL_FILTERS = (
    "tests::http_retry::",
    "tests::omni_tools::",
    "tests::sandbox::",
    "tests::voice::",
    "tests::voice_backends_cov::",
    "tests::voice_installer_cov::",
)
DEFAULT_PHASE_TIMEOUT_SECONDS = 900
TIMEOUT_EXIT_CODE = 124


@dataclass(frozen=True)
class Phase:
    name: str
    cargo_args: tuple[str, ...]
    test_args: tuple[str, ...]
    threads: int
    sharded_lib: bool = False


@dataclass(frozen=True)
class Flavor:
    profile: str
    all_features: bool
    lib_only: bool
    parallel_excludes: tuple[str, ...]
    serial_phases: tuple[Phase, ...]
    parallel_phases: tuple[Phase, ...] = ()


FLAVORS = {
    "cli-fast": Flavor(
        profile="cli-fast",
        all_features=True,
        lib_only=False,
        parallel_excludes=("euv-performance",),
        serial_phases=(
            Phase(
                "video worker wake (serial)",
                ("--workspace", "--exclude", "euv-performance"),
                (STRICT_TEST_FILTER,),
                1,
            ),
            Phase(
                "performance benchmarks (serial)",
                ("-p", "euv-performance"),
                (),
                1,
            ),
        ),
    ),
    "fast": Flavor(
        profile="fast",
        all_features=False,
        lib_only=True,
        parallel_excludes=("euv-agent-app", "euv-agent-runtime"),
        serial_phases=(
            Phase("agent app (sharded)", ("-p", "euv-agent-app", "--lib"), (), 0, sharded_lib=True),
            Phase(
                "agent runtime env-sensitive (serial)",
                ("-p", "euv-agent-runtime", "--lib"),
                RUNTIME_SERIAL_FILTERS,
                1,
            ),
        ),
        parallel_phases=(
            Phase(
                "agent runtime remaining (parallel)",
                ("-p", "euv-agent-runtime", "--lib"),
                tuple(arg for pattern in RUNTIME_SERIAL_FILTERS for arg in ("--skip", pattern)),
                0,
            ),
        ),
    ),
}


def find_workspace_root(start: Path) -> Path:
    for candidate in (start, *start.parents):
        manifest = candidate / "Cargo.toml"
        if not manifest.is_file():
            continue
        with manifest.open("rb") as file:
            data = tomllib.load(file)
        if "workspace" in data:
            return candidate
    raise ValueError("no Cargo workspace found in the current directory or its parents")


def detect_flavor(root: Path) -> str:
    with (root / "Cargo.toml").open("rb") as file:
        data = tomllib.load(file)
    profiles = data.get("profile", {})
    matches = [name for name in FLAVORS if name in profiles]
    if len(matches) == 1:
        return matches[0]
    if not matches:
        raise ValueError("cannot detect a supported profile; pass cli-fast or fast explicitly")
    raise ValueError("multiple supported profiles found; pass cli-fast or fast explicitly")


def cargo_command(flavor: Flavor, phase: Phase) -> list[str]:
    command = ["cargo", "test", "--profile", flavor.profile]
    if flavor.all_features:
        command.append("--all-features")
    command.extend(phase.cargo_args)
    if phase.sharded_lib:
        command.extend(("--no-run", "--message-format=json"))
        return command
    command.extend(("--", "--nocapture", f"--test-threads={phase.threads}"))
    command.extend(phase.test_args)
    return command


def partition_app_tests(names: list[str], worker_limit: int) -> tuple[list[str], list[list[str]]]:
    serial: list[str] = []
    sweeps: list[str] = []
    other: list[str] = []
    for name in names:
        if any(pattern in name for pattern in APP_SERIAL_PATTERNS):
            serial.append(name)
        elif any(pattern in name for pattern in APP_SWEEP_PATTERNS):
            sweeps.append(name)
        else:
            other.append(name)
    cases = sweeps + other
    if not cases:
        return serial, []
    count = min(max(1, worker_limit), len(cases))
    return serial, [cases[index::count] for index in range(count)]


def isolated_shard_env(base_env: dict[str, str], shard_root: Path) -> dict[str, str]:
    tmp_dir = shard_root / "tmp"
    home_dir = shard_root / "home"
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
    return env


LIB_TARGET_KINDS = frozenset({"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"})


def parse_lib_test_executables(stdout: str) -> list[str]:
    executables: list[str] = []
    for line in stdout.splitlines():
        text = line.strip()
        if not text.startswith("{"):
            continue
        try:
            message = json.loads(text)
        except json.JSONDecodeError:
            continue
        kinds = set(message.get("target", {}).get("kind", []))
        if (
            message.get("reason") == "compiler-artifact"
            and message.get("profile", {}).get("test") is True
            and message.get("executable")
            and bool(kinds & LIB_TARGET_KINDS)
        ):
            executable = str(message["executable"])
            if executable not in executables:
                executables.append(executable)
    return executables


def parse_test_inventory(stdout: str, exe: str) -> list[str]:
    rows = [line.strip() for line in stdout.splitlines() if line.strip()]
    names = [line[:-6] for line in stdout.splitlines() if line.endswith(": test")]
    if not rows or not re.fullmatch(rf"{len(names)} tests?, 0 benchmarks", rows[-1]):
        tail = rows[-1] if rows else "<empty>"
        raise ValueError(f"unexpected libtest inventory for {exe}: {tail}")
    return names


def terminate_process_group(process: subprocess.Popen[bytes]) -> None:
    if os.name != "posix":
        try:
            subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                           capture_output=True, timeout=5, check=False)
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
        process.wait(timeout=1)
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
    stdout: int | None = None,
    stderr: int | None = None,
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


def run_phase(root: Path, command: list[str], threads: int, timeout: int) -> int:
    env = os.environ.copy()
    env["CARGO_INCREMENTAL"] = "0"
    env["RUST_TEST_THREADS"] = str(threads)
    print(f"\n==> {shlex.join(command)}", flush=True)
    process = spawn_isolated(command, root, env)

    def terminate(signum, _frame):
        raise SystemExit(128 + signum)

    previous = signal.signal(signal.SIGTERM, terminate)
    try:
        returncode = process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        terminate_process_group(process)
        return TIMEOUT_EXIT_CODE
    except KeyboardInterrupt:
        terminate_process_group(process)
        return 130
    except SystemExit:
        terminate_process_group(process)
        raise
    finally:
        signal.signal(signal.SIGTERM, previous)
    if returncode < 0:
        return 128 - returncode
    return returncode


def run_sharded_phase(root: Path, build_command: list[str], workers: int, timeout: int) -> int:
    base_env = os.environ.copy()
    base_env["CARGO_INCREMENTAL"] = "0"
    base_env["RUST_TEST_THREADS"] = "1"
    deadline = time.monotonic() + timeout
    active_lock = threading.Lock()
    output_lock = threading.Lock()
    active_procs: set[subprocess.Popen[bytes]] = set()
    aborted = threading.Event()

    def terminate_all() -> None:
        aborted.set()
        with active_lock:
            procs = list(active_procs)
        for proc in procs:
            terminate_process_group(proc)

    def remaining_seconds() -> float:
        return max(0.1, deadline - time.monotonic())

    def run_captured(command: list[str], env: dict[str, str], *, merge_stderr: bool) -> tuple[int, str]:
        if aborted.is_set():
            return TIMEOUT_EXIT_CODE, ""
        proc = spawn_isolated(
            command,
            root,
            env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT if merge_stderr else None,
        )
        with active_lock:
            if aborted.is_set():
                terminate_process_group(proc)
                return TIMEOUT_EXIT_CODE, ""
            active_procs.add(proc)
        try:
            rem = deadline - time.monotonic()
            if rem <= 0:
                terminate_process_group(proc)
                return TIMEOUT_EXIT_CODE, ""
            out_bytes, _ = proc.communicate(timeout=rem)
            text = out_bytes.decode("utf-8", "replace") if out_bytes else ""
            code = 128 - proc.returncode if proc.returncode < 0 else proc.returncode
            return code, text
        except subprocess.TimeoutExpired:
            terminate_process_group(proc)
            return TIMEOUT_EXIT_CODE, ""
        finally:
            with active_lock:
                active_procs.discard(proc)

    def terminate(signum, _frame):
        raise SystemExit(128 + signum)

    previous = signal.signal(signal.SIGTERM, terminate)
    try:
        print(f"\n==> {shlex.join(build_command)}", flush=True)
        build_code, build_stdout = run_captured(build_command, base_env, merge_stderr=False)
        if build_code != 0:
            return build_code

        executables = parse_lib_test_executables(build_stdout)
        if len(executables) != 1:
            print(
                f"workspace_tests: expected 1 lib test executable from --no-run, found {len(executables)}",
                file=sys.stderr,
                flush=True,
            )
            return 1
        exe = executables[0]

        list_code, list_stdout = run_captured([exe, "--list"], base_env, merge_stderr=False)
        if list_code != 0:
            return list_code
        try:
            names = parse_test_inventory(list_stdout, exe)
        except ValueError as error:
            print(f"workspace_tests: {error}", file=sys.stderr, flush=True)
            return 1
        if not names:
            return 0

        serial, batches = partition_app_tests(names, workers)

        def run_batch(label: str, cases: list[str]) -> int:
            if aborted.is_set():
                return TIMEOUT_EXIT_CODE
            with tempfile.TemporaryDirectory(prefix="euv-agent-app-shard-") as temp_dir:
                shard_env = isolated_shard_env(base_env, Path(temp_dir))
                command = [exe, "--nocapture", "--test-threads=1", "--exact", *cases]
                code, output = run_captured(command, shard_env, merge_stderr=True)
                with output_lock:
                    print(f"\n==> [{label}] ({len(cases)} tests)", flush=True)
                    if output:
                        sys.stdout.write(output)
                        if not output.endswith("\n"):
                            sys.stdout.write("\n")
                        sys.stdout.flush()
                if code == TIMEOUT_EXIT_CODE:
                    terminate_all()
                return code

        first_failure = 0
        if serial:
            serial_code = run_batch("app serial", serial)
            if serial_code == TIMEOUT_EXIT_CODE:
                return TIMEOUT_EXIT_CODE
            if serial_code != 0 and first_failure == 0:
                first_failure = serial_code

        if batches and not aborted.is_set():
            if len(batches) == 1:
                batch_codes = [run_batch("app shard 1/1", batches[0])]
            else:
                with ThreadPoolExecutor(max_workers=len(batches)) as pool:
                    futures = [
                        pool.submit(run_batch, f"app shard {idx + 1}/{len(batches)}", batch)
                        for idx, batch in enumerate(batches)
                    ]
                    batch_codes = [future.result() for future in futures]
            for code in batch_codes:
                if code == TIMEOUT_EXIT_CODE:
                    return TIMEOUT_EXIT_CODE
                if code != 0 and first_failure == 0:
                    first_failure = code

        return first_failure
    except KeyboardInterrupt:
        terminate_all()
        return 130
    except SystemExit:
        terminate_all()
        raise
    finally:
        signal.signal(signal.SIGTERM, previous)


def positive_int(value: str) -> int:
    try:
        number = int(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError("must be an integer") from error
    if number < 1:
        raise argparse.ArgumentTypeError("must be at least 1")
    return number


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("flavor", nargs="?", choices=tuple(FLAVORS), help="profile flavor (default: autodetect)")
    parser.add_argument(
        "--test-threads",
        type=positive_int,
        default=min(4, os.cpu_count() or 1),
        help="parallel libtest threads for ordinary tests (default: min(4, CPU count))",
    )
    parser.add_argument(
        "--phase-timeout",
        type=positive_int,
        default=DEFAULT_PHASE_TIMEOUT_SECONDS,
        help=f"per-phase timeout in seconds (default: {DEFAULT_PHASE_TIMEOUT_SECONDS})",
    )
    parser.add_argument("--dry-run", action="store_true", help="print Cargo commands without running them")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    try:
        root = find_workspace_root(Path.cwd())
        flavor_name = args.flavor or detect_flavor(root)
        with (root / "Cargo.toml").open("rb") as file:
            manifest = tomllib.load(file)
        if flavor_name not in manifest.get("profile", {}):
            raise ValueError(f"workspace does not define profile {flavor_name!r}")
    except (OSError, ValueError, tomllib.TOMLDecodeError) as error:
        print(f"workspace_tests: {error}", file=sys.stderr)
        return 2

    flavor = FLAVORS[flavor_name]
    phases: list[Phase] = [
        Phase(
            phase.name,
            phase.cargo_args,
            phase.test_args,
            args.test_threads if phase.threads == 0 else phase.threads,
            sharded_lib=phase.sharded_lib,
        )
        for phase in (*flavor.serial_phases, *flavor.parallel_phases)
    ]
    parallel_args = ["--workspace"]
    for package in flavor.parallel_excludes:
        parallel_args.extend(("--exclude", package))
    if flavor.lib_only:
        parallel_args.append("--lib")
    # The same filter includes the strict suite in its serial phase and excludes
    # it here, so every selected test runs exactly once across the two phases.
    parallel_test_args = () if flavor.lib_only else ("--skip", STRICT_TEST_FILTER)
    phases.append(
        Phase(
            "remaining workspace tests (parallel)",
            tuple(parallel_args),
            parallel_test_args,
            args.test_threads,
        )
    )

    if args.dry_run:
        for phase in phases:
            print(shlex.join(cargo_command(flavor, phase)))
        return 0

    failures: list[tuple[str, int]] = []
    for phase in phases:
        if phase.sharded_lib:
            returncode = run_sharded_phase(root, cargo_command(flavor, phase), phase.threads, args.phase_timeout)
        else:
            returncode = run_phase(root, cargo_command(flavor, phase), phase.threads, args.phase_timeout)
        if returncode in (130, 143):
            return returncode
        if returncode:
            if returncode == TIMEOUT_EXIT_CODE:
                print(
                    f"workspace_tests: {phase.name} timed out after {args.phase_timeout}s",
                    file=sys.stderr,
                    flush=True,
                )
            else:
                print(
                    f"workspace_tests: {phase.name} failed with exit code {returncode}",
                    file=sys.stderr,
                    flush=True,
                )
            failures.append((phase.name, returncode))

    if failures:
        return failures[0][1]
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
