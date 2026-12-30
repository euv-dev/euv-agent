#!/usr/bin/env python3
"""Run the staged tree through the same gates as the rust PR workflow."""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import threading
import time

ANDROID_TARGETS = (
    "aarch64-linux-android",
    "armv7-linux-androideabi",
    "x86_64-linux-android",
)
AGENT_TARGETS = (*ANDROID_TARGETS, "wasm32-unknown-unknown")
COVERAGE_THRESHOLDS = (
    "--line-threshold 78",
    "--branch-threshold 58",
    "--inc-line-threshold 90",
    "--inc-branch-threshold 70",
)


class GateFailure(RuntimeError):
    def __init__(self, message: str, returncode: int = 1) -> None:
        super().__init__(message)
        self.returncode = returncode


def clean_env() -> dict[str, str]:
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    path_parts = [part for part in env.get("PATH", "").split(os.pathsep) if part]
    for extra in (str(Path.home() / ".cargo" / "bin"), str(Path.home() / ".local" / "bin")):
        if extra not in path_parts:
            path_parts.append(extra)
    env["PATH"] = os.pathsep.join(path_parts)
    env["RUSTUP_TOOLCHAIN"] = "stable"
    return env


def git(repo: Path, env: dict[str, str], *args: str, check: bool = True) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        ["git", "-C", str(repo), *args],
        cwd=str(repo),
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=check,
    )


def git_text(repo: Path, env: dict[str, str], *args: str) -> str:
    return git(repo, env, *args).stdout.decode("utf-8", "surrogateescape").strip()


def git_paths(repo: Path, env: dict[str, str], *args: str) -> list[str]:
    raw = git(repo, env, *args).stdout
    return [os.fsdecode(part) for part in raw.split(b"\0") if part]


def run_gate(label: str, argv: list[str], cwd: Path, env: dict[str, str]) -> None:
    print(f"pre-commit ({label}): {shlex.join(argv)}", flush=True)
    started = time.monotonic_ns()
    result = subprocess.run(argv, cwd=str(cwd), env=env, check=False)
    elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
    print(f"gate-time {label} {elapsed_ms}ms exit={result.returncode}", flush=True)
    if result.returncode != 0:
        raise GateFailure(f"gate failed: {label}", result.returncode)


def python_gate(label: str, script: str, cwd: Path, env: dict[str, str]) -> None:
    run_gate(label, [sys.executable, "-B", script], cwd, env)


def run_parallel_python_gates(
    fixtures: tuple[tuple[str, str], ...],
    cwd: Path,
    env: dict[str, str],
) -> None:
    output_lock = threading.Lock()

    def execute(label: str, script: str) -> tuple[str, int]:
        argv = [sys.executable, "-B", script]
        started = time.monotonic_ns()
        result = subprocess.run(
            argv,
            cwd=str(cwd),
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            check=False,
        )
        elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
        with output_lock:
            print(f"pre-commit ({label}): {shlex.join(argv)}", flush=True)
            if result.stdout:
                sys.stdout.write(result.stdout)
                if not result.stdout.endswith("\n"):
                    sys.stdout.write("\n")
                sys.stdout.flush()
            print(f"gate-time {label} {elapsed_ms}ms exit={result.returncode}", flush=True)
        return label, result.returncode

    workers = min(len(fixtures), max(1, os.cpu_count() or 1))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(execute, label, script) for label, script in fixtures]
        results = [future.result() for future in futures]

    for label, returncode in results:
        if returncode != 0:
            raise GateFailure(f"gate failed: {label}", returncode)


def is_relevant(path: str) -> bool:
    return (
        path.endswith((".rs", ".toml", ".lock"))
        or path.startswith(".githooks/")
        or path.startswith(("scripts/", ".github/actions/", ".github/workflows/"))
        or path.endswith((".tmpl", ".wgsl", ".glsl", ".hlsl", ".metal"))
    )


def is_format_source(path: str) -> bool:
    return path.endswith((".rs", ".toml"))


def resolve_base(repo: Path, env: dict[str, str]) -> str:
    for candidate in ("origin/master", "HEAD~1", "HEAD"):
        resolved = git(repo, env, "rev-parse", "--verify", "--quiet", candidate, check=False)
        if resolved.returncode == 0:
            return resolved.stdout.decode().strip()
    raise GateFailure("cannot resolve a coverage base ref")


def index_modes(repo: Path, env: dict[str, str]) -> dict[str, str]:
    modes: dict[str, str] = {}
    for record in git(repo, env, "ls-files", "--stage", "-z").stdout.split(b"\0"):
        if not record:
            continue
        header, path = record.split(b"\t", 1)
        mode = header.split()[0].decode()
        modes[os.fsdecode(path)] = mode
    return modes


def format_and_stage(repo: Path, snapshot: Path, env: dict[str, str], staged: list[str], dirty: set[str], original_tree: str, index_env: dict[str, str]) -> tuple[str, bool]:
    format_scope = {path for path in staged if is_format_source(path)}
    if not format_scope:
        return original_tree, False

    print("pre-commit (euv-agent): formatting staged snapshot ...", flush=True)
    run_gate("euv-agent format", ["cargo", "fmt", "--all"], snapshot, env)

    modified = set(git_paths(snapshot, env, "diff", "--name-only", "-z"))
    to_stage = sorted(modified & format_scope)
    if not to_stage:
        print("pre-commit: staged snapshot already formatted", flush=True)
        return original_tree, bool(modified)
    if git_text(repo, index_env, "write-tree") != original_tree:
        raise GateFailure("index changed while the hook was running; rerun the commit")

    modes = index_modes(repo, index_env)
    for path in to_stage:
        source = snapshot / path
        if not source.is_file() or source.is_symlink():
            raise GateFailure(f"formatter removed staged file: {path}")
        oid = git_text(repo, index_env, "hash-object", "-w", "--path", path, str(source))
        destination = repo / path
        update_worktree = (
            path not in dirty
            and destination.is_file()
            and not destination.is_symlink()
            and git(repo, index_env, "diff", "--quiet", "--", path, check=False).returncode == 0
        )
        git(repo, index_env, "update-index", "--add", "--cacheinfo", modes[path], oid, path)
        if update_worktree:
            destination.write_bytes(source.read_bytes())
        print(f"pre-commit: staged formatted {path}", flush=True)
    return git_text(repo, index_env, "write-tree"), True


def configure_android_linkers(env: dict[str, str], flavor: str) -> None:
    if flavor != "euv-agent":
        return
    sdk_root = env.get("ANDROID_HOME") or env.get("ANDROID_SDK_ROOT")
    ndk_dir = env.get("ANDROID_NDK_LATEST_HOME") or env.get("ANDROID_NDK_HOME")
    if not sdk_root:
        for candidate in (Path.home() / "Library" / "Android" / "sdk", Path("/usr/local/lib/android/sdk")):
            if candidate.is_dir():
                sdk_root = str(candidate)
                break
    if not ndk_dir and sdk_root:
        candidates = sorted((Path(sdk_root) / "ndk").glob("*"), reverse=True)
        if candidates:
            ndk_dir = str(candidates[0])
    if not ndk_dir:
        return
    llvm_bin = Path(ndk_dir) / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin"
    if not llvm_bin.is_dir():
        llvm_bin = Path(ndk_dir) / "toolchains" / "llvm" / "prebuilt" / "darwin-x86_64" / "bin"
    if not llvm_bin.is_dir():
        return
    api_level = env.get("ANDROID_API_LEVEL", "35")
    env["PATH"] = str(llvm_bin) + os.pathsep + env["PATH"]
    for target, prefix, env_triple, variable in (
        ("aarch64-linux-android", "aarch64-linux-android", "aarch64_linux_android", "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"),
        ("armv7-linux-androideabi", "armv7a-linux-androideabi", "armv7_linux_androideabi", "CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER"),
        ("x86_64-linux-android", "x86_64-linux-android", "x86_64_linux_android", "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER"),
    ):
        linker = llvm_bin / f"{prefix}{api_level}-clang"
        if not linker.is_file():
            matches = sorted(llvm_bin.glob(f"{prefix}*-clang"), reverse=True)
            if matches:
                linker = matches[0]
        env[variable] = str(linker)
        env[f"CC_{env_triple}"] = str(linker)
        env[f"AR_{env_triple}"] = str(llvm_bin / "llvm-ar")
        env[f"RANLIB_{env_triple}"] = str(llvm_bin / "llvm-ranlib")


def require_targets(env: dict[str, str]) -> None:
    required = AGENT_TARGETS
    result = subprocess.run(
        ["rustup", "target", "list", "--installed", "--toolchain", "stable"],
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise GateFailure(result.stderr or "cannot list installed stable Rust targets", result.returncode)
    installed = set(result.stdout.splitlines())
    missing = [target for target in required if target not in installed]
    if missing:
        raise GateFailure(
            "missing stable Rust target(s): " + ", ".join(missing)
            + ". Install with: rustup target add --toolchain stable " + " ".join(missing)
        )


def run_global_rust_gates(snapshot: Path, env: dict[str, str]) -> None:
    if env.get("GLOBAL_PRE_COMMIT_ACTIVE") == "1":
        return
    scripts = Path.home() / ".agents" / "skills" / "rust-standards" / "scripts"
    staged = git_paths(
        snapshot,
        env,
        "diff",
        "--cached",
        "--name-only",
        "--diff-filter=ACMR",
        "-z",
        "--",
        ":(exclude)target/*",
        ":(exclude)*.lock",
    )
    staged = [path for path in staged if path.endswith((".rs", ".toml"))]
    if not staged or not scripts.is_dir():
        return
    dep_check = Path.home() / ".git-hooks" / "dep_order_check.py"
    if not dep_check.is_file():
        dep_check = scripts.parent / "references" / "hooks" / "dep_order_check.py"
    if any(path.endswith(".toml") for path in staged) and dep_check.is_file():
        run_gate("rust dependency order", [sys.executable, "-B", str(dep_check), str(snapshot), str(scripts)], snapshot, env)
    staged_gate = scripts / "staged_file_gate.py"
    if staged_gate.is_file():
        run_gate("rust staged standards", [sys.executable, "-B", str(staged_gate), str(snapshot), "--staged"], snapshot, env)


def run_agent_gates(snapshot: Path, env: dict[str, str], base: str, artifacts: Path) -> None:
    print("pre-commit (euv-agent): [ci check] verifying formatting ...", flush=True)
    run_gate("ci check", ["cargo", "fmt", "--all", "--", "--check"], snapshot, env)
    python_gate("package versions", "scripts/package_version.py", snapshot, env)

    print("pre-commit (euv-agent): [ci clippy] running clippy (-D warnings) ...", flush=True)
    run_gate("ci clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], snapshot, env)

    print("pre-commit (euv-agent): [ci wasm-check] checking wasm32 ...", flush=True)
    wasm_env = dict(env)
    wasm_env["RUSTFLAGS"] = '-D warnings -C target-feature=+bulk-memory --cfg getrandom_backend="wasm_js"'
    run_gate("ci wasm-check", ["cargo", "check", "--workspace", "--lib", "--target", "wasm32-unknown-unknown"], snapshot, wasm_env)
    guest_wasm_env = dict(env)
    guest_wasm_env["RUSTFLAGS"] = "-D warnings"
    run_gate(
        "ci wasm-check (session guest-wasm)",
        [
            "cargo",
            "check",
            "-p",
            "euv-agent-session",
            "--lib",
            "--target",
            "wasm32-unknown-unknown",
            "--features",
            "guest-wasm",
        ],
        snapshot,
        guest_wasm_env,
    )
    run_gate(
        "ci wasm-check (guest-wasm)",
        [
            "cargo",
            "check",
            "-p",
            "euv-agent-app",
            "--lib",
            "--target",
            "wasm32-unknown-unknown",
            "--no-default-features",
            "--features",
            "guest-wasm",
        ],
        snapshot,
        guest_wasm_env,
    )

    print("pre-commit (euv-agent): [ci build] checking all android abis ...", flush=True)
    for target in ANDROID_TARGETS:
        android_env = dict(env)
        android_env["RUSTFLAGS"] = "-D warnings"
        run_gate("ci android", [sys.executable, "-B", "scripts/android_cargo.py", "--target", target], snapshot, android_env)

    print("pre-commit (euv-agent): [ci tests] verifying hook and package-version fixtures ...", flush=True)
    test_env = dict(env)
    test_env["EUV_GITHOOKS_SELF_TEST_ACTIVE"] = "1"
    run_parallel_python_gates(
        (
            ("hook fixtures", "scripts/test/test-githooks.py"),
            ("test-cache-cargo.py", "scripts/test/test-cache-cargo.py"),
            ("test-staged-snapshot.py", "scripts/test/test-staged-snapshot.py"),
            ("test-workspace-tests.py", "scripts/test/test-workspace-tests.py"),
            ("package-version fixtures", "scripts/test/test-package-version.py"),
            ("android fixtures", "scripts/test/test-android-cargo.py"),
            ("mobile host fixtures", "scripts/test/test-mobile-host-scripts.py"),
            ("hot-update e2e fixtures", "scripts/test/test-hot-update-e2e.py"),
            ("automation suite fixtures", "scripts/test/test-automation-suites.py"),
        ),
        snapshot,
        test_env,
    )
    run_gate(
        "UI interactions",
        [sys.executable, "-B", "../euv/scripts/test/ui_verify.py", "agent", "--agent-root", ".",
         "--suite", "quick", "--json-out", str(artifacts / "quick.json"), "--timeout", "900"],
        snapshot, env,
    )

    print("pre-commit (euv-agent): [ci automation] running parallel batch automation suites ...", flush=True)
    run_gate(
        "ci automation",
        [
            sys.executable,
            "-B",
            "scripts/test/run_automation_suites.py",
            "--mode",
            "gate",
            "--json-out",
            str(artifacts / "automation.json"),
            "--timeout",
            "900",
        ],
        snapshot,
        env,
    )

    print("pre-commit (euv-agent): [ci tests] running workspace tests and headless smoke ...", flush=True)
    run_gate("ci tests", [sys.executable, "-B", "scripts/test/workspace_tests.py", "fast"], snapshot, env)
    run_gate("ci smoke", ["cargo", "run", "--profile", "fast", "-p", "euv-agent-app", "--", "--headless", "--software", "--workspace", "."], snapshot, env)
    run_gate("ci cli smoke (version)", ["cargo", "run", "--profile", "fast", "-p", "euv-agent-cli", "--", "--version"], snapshot, env)
    run_gate("ci cli smoke (help)", ["cargo", "run", "--profile", "fast", "-p", "euv-agent-cli", "--", "--help"], snapshot, env)
    run_gate("ci cli smoke (status)", ["cargo", "run", "--profile", "fast", "-p", "euv-agent-cli", "--", "status", "--json", "--workspace", "."], snapshot, env)

    print(f"pre-commit (euv-agent): [ci coverage] running crate coverage (base: {base}) ...", flush=True)
    coverage_env = dict(env)
    coverage_env["RUSTUP_TOOLCHAIN"] = "nightly"
    coverage_env["RUST_MIN_STACK"] = "16777216"
    run_gate(
        "ci coverage",
        [
            sys.executable, "-B", "../euv/scripts/test/coverage_runner.py",
            "crate", "coverage", "--profile", "coverage",
            *[argument for threshold in COVERAGE_THRESHOLDS for argument in shlex.split(threshold)],
            "--base-ref", base, "--json-out", str(artifacts / "coverage.json"),
            "--show-missed", "--", "--test-threads=1",
        ],
        snapshot,
        coverage_env,
    )


def main() -> int:
    flavor = "euv-agent"
    started = time.monotonic_ns()
    env = clean_env()
    root = Path(git_text(Path.cwd(), env, "rev-parse", "--show-toplevel")).resolve()
    # git commit --only and -a can use a temporary index. Never export it
    # to the isolated checkout, its formatters, or a nested fixture repo.
    index_env = env.copy()
    if os.environ.get("GIT_INDEX_FILE"):
        index_env["GIT_INDEX_FILE"] = str(Path(os.environ["GIT_INDEX_FILE"]).absolute())
    staged = [
        path
        for path in git_paths(root, index_env, "diff", "--cached", "--name-only", "--no-renames", "--diff-filter=ACDMRT", "-z", "--", ":(exclude)target/*")
        if is_relevant(path)
    ]
    if not staged:
        return 0
    if shutil.which("crate", path=env["PATH"]) is None:
        raise GateFailure("'crate' not found on PATH. Install with: cargo install --force crate-cli")

    original_tree = git_text(root, index_env, "write-tree")
    head = git_text(root, env, "rev-parse", "--verify", "HEAD")
    base = resolve_base(root, env)
    dirty = set(git_paths(root, index_env, "diff", "--name-only", "-z"))
    target_dir = Path(env.get("CARGO_TARGET_DIR", str(root / "target")))
    if not target_dir.is_absolute():
        target_dir = root / target_dir
    env["CARGO_TARGET_DIR"] = str(target_dir)
    configure_android_linkers(env, flavor)
    require_targets(env)

    from staged_snapshot import SnapshotError, create_snapshot, sibling_pins

    checkout_started = time.monotonic_ns()
    try:
        pins = sibling_pins(root, env, original_tree)
        temporary, snapshot = create_snapshot(root, env, original_tree, head, flavor, pins=pins)
    except (OSError, SnapshotError) as exc:
        raise GateFailure(f"cannot isolate staged sources: {exc}") from exc
    print(f"gate-time snapshot {(time.monotonic_ns() - checkout_started) // 1_000_000}ms exit=0", flush=True)
    try:
        artifacts = Path(temporary.name) / "artifacts"
        artifacts.mkdir()
        new_tree, snapshot_dirty = format_and_stage(root, snapshot, env, staged, dirty, original_tree, index_env)
        if new_tree != original_tree or snapshot_dirty:
            git(snapshot, env, "read-tree", "--reset", "-u", new_tree)
        run_global_rust_gates(snapshot, env)
        run_agent_gates(snapshot, env, base, artifacts)
        if git_text(root, index_env, "write-tree") != new_tree:
            raise GateFailure("the index changed during validation; rerun the commit")
    finally:
        temporary.cleanup()
    elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
    print(f"pre-commit ({flavor}): all staged CI gates passed in {elapsed_ms}ms", flush=True)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except GateFailure as error:
        print(f"pre-commit: {error}", file=sys.stderr, flush=True)
        raise SystemExit(error.returncode)
    except subprocess.CalledProcessError as error:
        print(f"pre-commit: git command failed: {shlex.join(error.cmd)}", file=sys.stderr, flush=True)
        raise SystemExit(error.returncode or 1)
