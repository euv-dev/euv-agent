#!/usr/bin/env python3
"""Scope the Hyperlane 23.6 capacity fix to a single ARMv7 Cargo invocation."""
from __future__ import annotations

import argparse
from contextlib import contextmanager
import hashlib
import json
from pathlib import Path
import re
import shutil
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


@contextmanager
def android_config(target: str, sibling: Path = HYPERLANE) -> Iterator[list[str]]:
    """Apply a temporary Cargo path override only for the known broken source."""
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
    with tempfile.TemporaryDirectory(prefix="euv-agent-armv7-") as directory:
        root = Path(directory).resolve()
        local = root / "constant"
        (root / "Cargo.toml").write_text(
            '[workspace]\nmembers = ["constant"]\nresolver = "3"\n' + package[0], encoding="utf-8",
        )
        shutil.copytree(crate / "src", local / "src")
        shutil.copyfile(crate / "Cargo.toml", local / "Cargo.toml")
        (local / relative).write_text(fixed, encoding="utf-8")
        yield ["--config", "paths=" + json.dumps([str(local)], ensure_ascii=False)]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Check an Android ABI with the APK dependency configuration.")
    parser.add_argument("--target", required=True)
    triple = parser.parse_args().target
    with android_config(triple) as config:
        raise SystemExit(subprocess.call(["cargo", "check", "--workspace", "--lib", "--target", triple, *config]))
