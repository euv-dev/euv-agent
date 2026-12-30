#!/usr/bin/env python3
"""Exercise the ARMv7 dependency override without altering a sibling checkout."""
from __future__ import annotations

import json
import os
from pathlib import Path
import re
import subprocess
import runpy
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
HELPERS = runpy.run_path(str(ROOT / "scripts/android_cargo.py"))
android_config = HELPERS["android_config"]
widen_capacities = HELPERS["widen_capacities"]
guard_type_body_consts = HELPERS["guard_type_body_consts"]
guard_request_parser_consts = HELPERS["guard_request_parser_consts"]


class AndroidCargoTests(unittest.TestCase):
    def test_only_out_of_range_capacity_literals_change_type(self):
        source = "pub const GB_3: usize = 3221225472;\npub const GB_4: usize = 4294967296;\npub const PB_1024: usize = 1152921504606846976;\n"
        fixed = widen_capacities(source)
        self.assertEqual(fixed, "pub const GB_3: usize = 3221225472;\npub const GB_4: u64 = 4294967296;\npub const PB_1024: u64 = 1152921504606846976;\n")
        self.assertEqual(widen_capacities(fixed), fixed)
        self.assertEqual(widen_capacities("pub const OTHER: usize = 4294967296;"), "pub const OTHER: usize = 4294967296;")

    def test_wide_targets_require_no_override(self):
        for target in ("aarch64-linux-android", "x86_64-linux-android"):
            with android_config(target, ROOT / "missing") as args:
                self.assertEqual(args, [])

    def test_fixed_upstream_passes_through_and_unknown_overflow_is_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            sibling = Path(temp)
            path = sibling / "constant/src/common/const.rs"
            path.parent.mkdir(parents=True)
            path.write_text("pub const GB_4: u64 = 4294967296;", encoding="utf-8")
            with android_config("armv7-linux-androideabi", sibling) as args:
                self.assertEqual(args, [])
            path.write_text("pub const GB_4: usize = 4294967296;", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "unrecognized"):
                with android_config("armv7-linux-androideabi", sibling):
                    self.fail("unknown source was overridden")

    def test_armv7_unused_const_guards_are_idempotent_and_reject_unknown_sources(self):
        type_src = (
            "/// Delta.\n"
            "pub(crate) const URL_ENCODED_PLUS_SPACE_XOR: u8 = URL_ENCODED_PLUS ^ URL_ENCODED_SPACE;\n"
        )
        guarded_type = guard_type_body_consts(type_src)
        self.assertIn(
            '#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]\n'
            "pub(crate) const URL_ENCODED_PLUS_SPACE_XOR: u8 = URL_ENCODED_PLUS ^ URL_ENCODED_SPACE;",
            guarded_type,
        )
        self.assertEqual(guard_type_body_consts(guarded_type), guarded_type)

        req_src = "/// Digits.\npub(crate) const FAST_DECIMAL_MAX_DIGITS: usize = 18;\n"
        guarded_req = guard_request_parser_consts(req_src)
        self.assertIn(
            '#[cfg(target_pointer_width = "64")]\n'
            "pub(crate) const FAST_DECIMAL_MAX_DIGITS: usize = 18;",
            guarded_req,
        )
        self.assertEqual(guard_request_parser_consts(guarded_req), guarded_req)

        with tempfile.TemporaryDirectory() as temp:
            sibling = Path(temp)
            (sibling / "constant/src/common").mkdir(parents=True)
            (sibling / "constant/src/common/const.rs").write_text("pub const GB_4: u64 = 4294967296;", encoding="utf-8")
            (sibling / "type/src/body").mkdir(parents=True)
            (sibling / "type/src/body/const.rs").write_text(type_src, encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "unrecognized"):
                with android_config("armv7-linux-androideabi", sibling):
                    self.fail("unknown http-type source was overridden")

    def test_cargo_resolves_the_real_dependency_and_reuses_deterministic_override(self):
        sibling = ROOT.parent / "hyperlane"
        path = sibling / "constant/src/common/const.rs"
        original = path.read_bytes()
        target = "armv7-linux-androideabi"
        with tempfile.TemporaryDirectory(prefix="android-cargo-test-tmp-") as tmp_root:
            with mock.patch.dict(os.environ, {"TMPDIR": tmp_root}):
                overridden = None
                manifest_mtime = None
                const_mtime = None
                with self.assertRaisesRegex(RuntimeError, "test cleanup"):
                    with android_config(target, sibling) as args:
                        resolved = subprocess.check_output(
                            ["cargo", "tree", "--target", target, "-i", "http-constant", "--depth", "1", *args],
                            text=True, cwd=ROOT,
                        )
                        if args:
                            self.assertEqual(args[0], "--config")
                            overridden = Path(json.loads(args[1].split("=", 1)[1])[0])
                            self.assertRegex(overridden.parent.name, r"^euv-agent-armv7-[0-9a-f]{12}$")
                            self.assertIn(str(overridden.resolve()), resolved)
                            self.assertNotEqual(overridden.resolve(), (sibling / "constant").resolve())
                            fixed = (overridden / "src/common/const.rs").read_text(encoding="utf-8")
                            self.assertIn("pub const GB_3: usize = 3221225472;", fixed)
                            self.assertIn("pub const GB_4: u64 = 4294967296;", fixed)
                            self.assertIn("pub const PB_1024: u64 = 1152921504606846976;", fixed)
                            self.assertEqual(len(re.findall(r"pub const (?:GB|TB|PB)_\d+: u64 = ", fixed)), 3069)
                            manifest_mtime = (overridden / "Cargo.toml").stat().st_mtime_ns
                            const_mtime = (overridden / "src/common/const.rs").stat().st_mtime_ns
                        else:
                            self.assertIn(str((sibling / "constant").resolve()), resolved)
                            self.assertNotIn(b"GB_4: usize = 4294967296;", original)
                        raise RuntimeError("test cleanup")
                if overridden is not None:
                    self.assertTrue(overridden.is_dir())
                    with android_config(target, sibling) as second_args:
                        second = Path(json.loads(second_args[1].split("=", 1)[1])[0])
                        self.assertEqual(second, overridden)
                        self.assertEqual((second / "Cargo.toml").stat().st_mtime_ns, manifest_mtime)
                        self.assertEqual((second / "src/common/const.rs").stat().st_mtime_ns, const_mtime)
                    stale = overridden / "src/stale.rs"
                    stale.write_text("stale\n", encoding="utf-8")
                    (overridden / "src/common/const.rs").write_text("corrupted\n", encoding="utf-8")
                    with android_config(target, sibling) as repaired_args:
                        repaired = Path(json.loads(repaired_args[1].split("=", 1)[1])[0])
                        self.assertEqual(repaired, overridden)
                        self.assertFalse(stale.exists())
                        self.assertIn("pub const GB_4: u64 = 4294967296;", (repaired / "src/common/const.rs").read_text(encoding="utf-8"))
        self.assertEqual(path.read_bytes(), original)


if __name__ == "__main__":
    unittest.main()
