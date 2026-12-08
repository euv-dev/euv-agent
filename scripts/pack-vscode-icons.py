#!/usr/bin/env python3
"""Pack the complete official vscode-icons theme manifest, language contributions, and all SVGs into a deterministic binary asset."""

from __future__ import annotations

import argparse
import glob
import json
import os
import struct
import sys
import zlib
from pathlib import Path

BUNDLE_MAGIC = b"EVIC"
BUNDLE_VERSION = 1


def detect_default_theme_dir() -> Path:
    """Locate the newest installed vscode-icons extension directory under ~/.vscode/extensions."""
    ext_root = Path.home() / ".vscode" / "extensions"
    candidates = sorted(
        p for p in ext_root.glob("vscode-icons-team.vscode-icons-*") if p.is_dir()
    )
    if not candidates:
        raise FileNotFoundError(
            f"No vscode-icons extension directory found under {ext_root}"
        )
    return candidates[-1]


def collect_vscode_languages_json() -> bytes:
    """Collect VS Code built-in and installed extension language-ID extension/filename mappings."""
    langs: dict[str, dict[str, set[str]]] = {}
    search_roots = [
        Path("/Applications/Visual Studio Code.app/Contents/Resources/app/extensions"),
        Path("/usr/share/code/resources/app/extensions"),
        Path.home() / ".vscode" / "extensions",
    ]
    for base in search_roots:
        if not base.is_dir():
            continue
        for pkg_str in sorted(glob.glob(str(base / "*" / "package.json"))):
            try:
                data = json.loads(Path(pkg_str).read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError, UnicodeDecodeError):
                continue
            contributes = data.get("contributes")
            if not isinstance(contributes, dict):
                continue
            lang_entries = contributes.get("languages")
            if not isinstance(lang_entries, list):
                continue
            for item in lang_entries:
                if not isinstance(item, dict):
                    continue
                lid = item.get("id")
                if not isinstance(lid, str) or not lid.strip():
                    continue
                bucket = langs.setdefault(
                    lid.strip(),
                    {"extensions": set(), "filenames": set()},
                )
                for ext in item.get("extensions") or []:
                    if isinstance(ext, str) and ext.strip():
                        bucket["extensions"].add(ext.strip())
                for fname in item.get("filenames") or []:
                    if isinstance(fname, str) and fname.strip():
                        bucket["filenames"].add(fname.strip())
    payload = {
        "contributes": {
            "languages": [
                {
                    "id": lid,
                    "extensions": sorted(bucket["extensions"]),
                    "filenames": sorted(bucket["filenames"]),
                }
                for lid, bucket in sorted(langs.items())
                if bucket["extensions"] or bucket["filenames"]
            ]
        }
    }
    return json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def pack_bundle(theme_dir: Path, out_path: Path) -> None:
    """Pack manifest, language definitions, and 100% of icons/*.svg into out_path and verify round-trip."""
    manifest_path = theme_dir / "dist" / "src" / "vsicons-icon-theme.json"
    icons_dir = theme_dir / "icons"
    if not manifest_path.is_file():
        raise FileNotFoundError(f"Manifest not found: {manifest_path}")
    if not icons_dir.is_dir():
        raise FileNotFoundError(f"Icons directory not found: {icons_dir}")

    manifest_bytes = manifest_path.read_bytes()
    manifest_obj = json.loads(manifest_bytes.decode("utf-8"))
    icon_defs = manifest_obj.get("iconDefinitions")
    if not isinstance(icon_defs, dict) or not icon_defs:
        raise ValueError("Manifest iconDefinitions is missing or empty")

    svg_names = sorted(
        entry.name
        for entry in icons_dir.iterdir()
        if entry.is_file() and entry.name.endswith(".svg")
    )
    if not svg_names:
        raise ValueError(f"No .svg files found inside {icons_dir}")

    svg_map: dict[str, bytes] = {}
    for name in svg_names:
        raw_svg = (icons_dir / name).read_bytes()
        if not raw_svg or (b"<svg" not in raw_svg.lower()):
            raise ValueError(f"Invalid SVG payload in {icons_dir / name}")
        svg_map[name] = raw_svg

    missing_defs: list[tuple[str, str]] = []
    referenced_names: set[str] = set()
    for def_id, def_val in icon_defs.items():
        if not isinstance(def_val, dict):
            continue
        rel_path = def_val.get("iconPath", "")
        if not isinstance(rel_path, str) or not rel_path.strip():
            continue
        base_name = os.path.basename(rel_path.strip())
        referenced_names.add(base_name)
        if base_name not in svg_map:
            missing_defs.append((def_id, rel_path))
    if missing_defs:
        raise ValueError(
            f"Missing {len(missing_defs)} iconPath targets from {icons_dir}: {missing_defs[:5]}"
        )

    languages_bytes = collect_vscode_languages_json()

    raw_body = bytearray()
    raw_body.extend(struct.pack("<I", len(manifest_bytes)))
    raw_body.extend(manifest_bytes)
    raw_body.extend(struct.pack("<I", len(languages_bytes)))
    raw_body.extend(languages_bytes)
    raw_body.extend(struct.pack("<I", len(svg_names)))
    for name in svg_names:
        name_bytes = name.encode("utf-8")
        svg_bytes = svg_map[name]
        raw_body.extend(struct.pack("<H", len(name_bytes)))
        raw_body.extend(name_bytes)
        raw_body.extend(struct.pack("<I", len(svg_bytes)))
        raw_body.extend(svg_bytes)

    compressed = zlib.compress(bytes(raw_body), level=9)
    bundle = BUNDLE_MAGIC + struct.pack("<I", BUNDLE_VERSION) + compressed

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(bundle)

    verify_bundle(out_path, len(svg_names), len(referenced_names))
    print(
        f"Packed {out_path}: svgs={len(svg_names)} referenced={len(referenced_names)} "
        f"manifest_bytes={len(manifest_bytes)} languages_bytes={len(languages_bytes)} "
        f"raw_bytes={len(raw_body)} compressed_bytes={len(bundle)} "
        f"({len(bundle) / (1024 * 1024):.2f} MiB) missing=0"
    )


def verify_bundle(bundle_path: Path, expected_svg_count: int, expected_ref_count: int) -> None:
    """Decode bundle_path from scratch and verify 100% manifest coverage and SVG integrity."""
    data = bundle_path.read_bytes()
    if len(data) < 8 or data[:4] != BUNDLE_MAGIC:
        raise ValueError("Invalid bundle magic header")
    (version,) = struct.unpack("<I", data[4:8])
    if version != BUNDLE_VERSION:
        raise ValueError(f"Unsupported bundle version: {version}")

    body = zlib.decompress(data[8:])
    offset = 0

    def take(n: int) -> bytes:
        nonlocal offset
        if offset + n > len(body):
            raise ValueError(f"Unexpected EOF at offset {offset} (need {n} bytes)")
        chunk = body[offset : offset + n]
        offset += n
        return chunk

    (manifest_len,) = struct.unpack("<I", take(4))
    manifest_raw = take(manifest_len)
    (languages_len,) = struct.unpack("<I", take(4))
    languages_raw = take(languages_len)
    (svg_count,) = struct.unpack("<I", take(4))
    if svg_count != expected_svg_count:
        raise ValueError(f"SVG count mismatch: decoded {svg_count}, expected {expected_svg_count}")

    unpacked: dict[str, bytes] = {}
    for _ in range(svg_count):
        (name_len,) = struct.unpack("<H", take(2))
        name = take(name_len).decode("utf-8")
        (svg_len,) = struct.unpack("<I", take(4))
        svg_bytes = take(svg_len)
        if b"<svg" not in svg_bytes.lower():
            raise ValueError(f"Decoded SVG {name} missing <svg marker")
        unpacked[name] = svg_bytes

    if offset != len(body):
        raise ValueError(f"Trailing bytes in bundle payload: {len(body) - offset}")

    manifest_obj = json.loads(manifest_raw.decode("utf-8"))
    languages_obj = json.loads(languages_raw.decode("utf-8"))
    if "contributes" not in languages_obj:
        raise ValueError("Decoded languages JSON missing contributes root")

    checked_refs: set[str] = set()
    for def_id, def_val in manifest_obj.get("iconDefinitions", {}).items():
        if not isinstance(def_val, dict):
            continue
        rel_path = def_val.get("iconPath", "")
        if isinstance(rel_path, str) and rel_path.strip():
            base = os.path.basename(rel_path.strip())
            checked_refs.add(base)
            if base not in unpacked:
                raise ValueError(f"Round-trip verification failed: {def_id} -> {base} missing")
    if len(checked_refs) != expected_ref_count:
        raise ValueError(
            f"Referenced icon count mismatch: {len(checked_refs)} vs {expected_ref_count}"
        )


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--theme-dir",
        type=Path,
        default=None,
        help="Path to installed vscode-icons extension directory",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=repo_root / "app" / "assets" / "vscode_icons_bundle.bin",
        help="Output binary bundle path",
    )
    args = parser.parse_args()
    theme_dir = args.theme_dir if args.theme_dir is not None else detect_default_theme_dir()
    pack_bundle(theme_dir, args.out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
