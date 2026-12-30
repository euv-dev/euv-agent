#!/usr/bin/env python3
"""Scope the Hyperlane 23.6 capacity fix to a single ARMv7 Cargo invocation."""
from __future__ import annotations

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import tempfile
from typing import Iterator

HYPERLANE = Path(__file__).resolve().parents[2] / "hyperlane"
CAPACITIES_SHA256 = "bcf928c55514898851ad498d9a5aa4527061be7d1d811c4e6a390e314ab73332"
TYPE_BODY_CONST_SHA256 = "f2f8a3c2901ff044d5107bcb19010cfa4d032a40e52eeed09e8086c7eb9af4d9"
REQUEST_PARSER_CONST_SHA256 = "830f4b138ce4ed30bb489b56ed40ff9ded2a55a12a46397f6a25bb1ab645c8b3"
_TYPE_SIMD_CFG = '#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]'
_TYPE_SIMD_CONST = "pub(crate) const URL_ENCODED_PLUS_SPACE_XOR: u8 = URL_ENCODED_PLUS ^ URL_ENCODED_SPACE;"
_REQUEST_PTR64_CFG = '#[cfg(target_pointer_width = "64")]'
_REQUEST_PTR64_CONST = "pub(crate) const FAST_DECIMAL_MAX_DIGITS: usize = 18;"


def widen_capacities(source: str) -> str:
    """Preserve values and all representable word-sized constants."""
    return re.sub(
        r"^pub const (?:GB|TB|PB)_\d+: usize = (\d+);$",
        lambda m: m[0].replace(": usize", ": u64") if int(m[1]) > 0xFFFFFFFF else m[0],
        source,
        flags=re.MULTILINE,
    )


def _guard_const_line(source: str, cfg_attr: str, const_line: str) -> str:
    if f"{cfg_attr}\n{const_line}" in source:
        return source
    return re.sub(
        rf"^{re.escape(const_line)}$",
        f"{cfg_attr}\n{const_line}",
        source,
        count=1,
        flags=re.MULTILINE,
    )


def guard_type_body_consts(source: str) -> str:
    """Guard SIMD-only http-type body constants so 32-bit ARMv7 stays warning-free."""
    return _guard_const_line(source, _TYPE_SIMD_CFG, _TYPE_SIMD_CONST)


def guard_request_parser_consts(source: str) -> str:
    """Guard 64-bit-only http-request parser constants so 32-bit ARMv7 stays warning-free."""
    return _guard_const_line(source, _REQUEST_PTR64_CFG, _REQUEST_PTR64_CONST)


def _rewrite_workspace_dependencies(deps_section: str, sibling: Path) -> str:
    def replace_path(match: re.Match[str]) -> str:
        rel = match.group(1)
        resolved = (sibling / rel).resolve().as_posix()
        return f'path = "{resolved}"'

    return re.sub(r'path\s*=\s*"([^"]+)"', replace_path, deps_section)


def _write_if_changed(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        info = path.lstat()
        if stat.S_ISREG(info.st_mode) and info.st_size == len(data) and path.read_bytes() == data:
            return
    except FileNotFoundError:
        pass
    fd, tmp_name = tempfile.mkstemp(prefix=".tmp-", dir=path.parent)
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "wb") as handle:
            handle.write(data)
        os.replace(tmp_path, path)
    except BaseException:
        tmp_path.unlink(missing_ok=True)
        raise


def _sync_files(root: Path, expected: dict[Path, bytes]) -> None:
    if os.name == "posix":
        root.mkdir(mode=0o700, parents=True, exist_ok=True)
        info = root.lstat()
        if not stat.S_ISDIR(info.st_mode) or stat.S_ISLNK(info.st_mode) or info.st_uid != os.geteuid():
            raise ValueError(f"unsafe override directory: {root}")
    else:
        root.mkdir(parents=True, exist_ok=True)

    expected_dirs: set[Path] = {root}
    for rel_path in expected:
        current = root / rel_path
        for parent in current.parents:
            expected_dirs.add(parent)
            if parent == root:
                break

    for dirpath, dirnames, filenames in os.walk(root, topdown=False):
        current_dir = Path(dirpath)
        for filename in filenames:
            if filename.startswith(".tmp-"):
                continue
            file_path = current_dir / filename
            rel = file_path.relative_to(root)
            if rel not in expected:
                file_path.unlink(missing_ok=True)
        for dirname in dirnames:
            sub_dir = current_dir / dirname
            if sub_dir not in expected_dirs:
                shutil.rmtree(sub_dir, ignore_errors=True)

    for rel_path, data in expected.items():
        _write_if_changed(root / rel_path, data)


@contextmanager
def android_config(target: str, sibling: Path = HYPERLANE) -> Iterator[list[str]]:
    """Apply a deterministic Cargo path override only for the known broken source."""
    if target != "armv7-linux-androideabi":
        yield []
        return
    patch_specs = (
        ("constant", Path("src/common/const.rs"), widen_capacities, CAPACITIES_SHA256, "http-constant", True),
        ("type", Path("src/body/const.rs"), guard_type_body_consts, TYPE_BODY_CONST_SHA256, "http-type", False),
        (
            "request",
            Path("src/request/parser/const.rs"),
            guard_request_parser_consts,
            REQUEST_PARSER_CONST_SHA256,
            "http-request",
            False,
        ),
    )
    overrides: list[tuple[str, Path, bytes]] = []
    for member, relative, transform, expected_sha, crate_label, required in patch_specs:
        target_file = sibling / member / relative
        if not required and not target_file.is_file():
            continue
        source = target_file.read_text(encoding="utf-8")
        fixed = transform(source)
        if fixed == source:
            continue
        if hashlib.sha256(source.encode()).hexdigest() != expected_sha:
            raise ValueError(f"unrecognized {crate_label} source for ARMv7 override")
        overrides.append((member, relative, fixed.encode("utf-8")))
    if not overrides:
        yield []
        return
    # Retain upstream's manifest, including the package version and edition.
    workspace = (sibling / "Cargo.toml").read_text(encoding="utf-8")
    package = re.search(r"^\[workspace\.package\].*?(?=^\[|\Z)", workspace, re.M | re.S)
    if not package:
        raise ValueError("missing Hyperlane workspace package metadata")

    overridden_members = [member for member, _, _ in overrides]
    workspace_toml = (
        "[workspace]\n"
        f"members = {json.dumps(overridden_members, ensure_ascii=False)}\n"
        'resolver = "3"\n'
        + package[0]
    )
    if any(member != "constant" for member in overridden_members):
        deps = re.search(r"^\[workspace\.dependencies\].*?(?=^\[|\Z)", workspace, re.M | re.S)
        if not deps:
            raise ValueError("missing Hyperlane workspace dependencies metadata")
        workspace_toml += "\n" + _rewrite_workspace_dependencies(deps[0], sibling)

    expected: dict[Path, bytes] = {Path("Cargo.toml"): workspace_toml.encode("utf-8")}
    for member, relative, fixed_bytes in overrides:
        crate = sibling / member
        expected[Path(member) / "Cargo.toml"] = (crate / "Cargo.toml").read_bytes()
        src_root = crate / "src"
        for src_file in sorted(path for path in src_root.rglob("*") if path.is_file()):
            rel_in_crate = src_file.relative_to(crate)
            data = fixed_bytes if rel_in_crate == relative else src_file.read_bytes()
            expected[Path(member) / rel_in_crate] = data

    hasher = hashlib.sha256()
    for rel_path in sorted(expected):
        payload = expected[rel_path]
        hasher.update(rel_path.as_posix().encode("utf-8"))
        hasher.update(b"\0")
        hasher.update(str(len(payload)).encode("ascii"))
        hasher.update(b"\0")
        hasher.update(payload)
    digest = hasher.hexdigest()[:12]

    tmp_base = Path(os.environ.get("TMPDIR") or tempfile.gettempdir()).resolve()
    root = tmp_base / f"euv-agent-armv7-{digest}"
    _sync_files(root, expected)
    override_paths = [str(root / member) for member in overridden_members]
    yield ["--config", "paths=" + json.dumps(override_paths, ensure_ascii=False)]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Check an Android ABI with the APK dependency configuration.")
    parser.add_argument("--target", required=True)
    triple = parser.parse_args().target
    with android_config(triple) as config:
        raise SystemExit(subprocess.call(["cargo", "check", "--workspace", "--lib", "--target", triple, *config]))
