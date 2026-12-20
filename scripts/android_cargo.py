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


def widen_capacities(source: str) -> str:
    """Preserve values and all representable word-sized constants."""
    return re.sub(
        r"^pub const (?:GB|TB|PB)_\d+: usize = (\d+);$",
        lambda m: m[0].replace(": usize", ": u64") if int(m[1]) > 0xFFFFFFFF else m[0],
        source,
        flags=re.MULTILINE,
    )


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
    crate = sibling / "constant"
    relative = Path("src/common/const.rs")
    source = (crate / relative).read_text(encoding="utf-8")
    fixed = widen_capacities(source)
    if fixed == source:
        yield []
        return
    if hashlib.sha256(source.encode()).hexdigest() != CAPACITIES_SHA256:
        raise ValueError("unrecognized http-constant source with 32-bit overflow")
    # Retain upstream's manifest, including the package version and edition.
    workspace = (sibling / "Cargo.toml").read_text(encoding="utf-8")
    package = re.search(r"^\[workspace\.package\].*?(?=^\[|\Z)", workspace, re.M | re.S)
    if not package:
        raise ValueError("missing Hyperlane workspace package metadata")

    expected: dict[Path, bytes] = {
        Path("Cargo.toml"): (
            '[workspace]\nmembers = ["constant"]\nresolver = "3"\n' + package[0]
        ).encode("utf-8"),
        Path("constant/Cargo.toml"): (crate / "Cargo.toml").read_bytes(),
    }
    src_root = crate / "src"
    for src_file in sorted(path for path in src_root.rglob("*") if path.is_file()):
        rel_in_crate = src_file.relative_to(crate)
        data = fixed.encode("utf-8") if rel_in_crate == relative else src_file.read_bytes()
        expected[Path("constant") / rel_in_crate] = data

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
    local = root / "constant"
    yield ["--config", "paths=" + json.dumps([str(local)], ensure_ascii=False)]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Check an Android ABI with the APK dependency configuration.")
    parser.add_argument("--target", required=True)
    triple = parser.parse_args().target
    with android_config(triple) as config:
        raise SystemExit(subprocess.call(["cargo", "check", "--workspace", "--lib", "--target", triple, *config]))
