#!/usr/bin/env python3
"""Verify the mobile builders use the project's Cargo version, not the UI library's."""
from __future__ import annotations

import plistlib
import runpy
import sys
import tempfile
import unittest
from pathlib import Path
from xml.etree import ElementTree

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
ANDROID = runpy.run_path(str(SCRIPTS / "build-android-apk.py"))
APPLE = runpy.run_path(str(SCRIPTS / "build-ios-sim-app.py"))


class PackageVersionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.manifest = Path(temporary.name) / "Cargo.toml"
        self.manifest.write_text(
            "[workspace]\nmembers = ['app']\n[workspace.package]\nversion = '2.7.9'\n"
            "[workspace.dependencies]\neuv = '0.72.0'\n", encoding="utf-8"
        )
        app = self.manifest.parent / "app"
        (app / "src").mkdir(parents=True)
        (app / "src/lib.rs").touch()
        (app / "Cargo.toml").write_text(
            "[package]\nname = 'euv-agent-app'\nversion.workspace = true\nedition = '2024'\n",
            encoding="utf-8",
        )

    def test_mobile_manifests_match_the_workspace(self):
        version = ANDROID["read_workspace_version"](self.manifest)
        manifest = ElementTree.fromstring(ANDROID["render_manifest_xml"](
            version, ANDROID["compute_version_code"](version), "35"
        ))
        android = "{http://schemas.android.com/apk/res/android}"
        self.assertEqual(manifest.get(android + "versionName"), "2.7.9")
        self.assertEqual(manifest.get(android + "versionCode"), "20709")
        version = APPLE["read_workspace_version"](self.manifest)
        plist = plistlib.loads(APPLE["render_info_plist"](
            version, str(APPLE["compute_build_number"](version)), "dev.euv.agent"
        ).encode())
        self.assertEqual(plist["CFBundleShortVersionString"], "2.7.9")
        self.assertEqual(plist["CFBundleVersion"], "20709")

    def test_missing_version_fails_instead_of_publishing_a_fallback(self):
        self.manifest.write_text("[workspace]\nmembers = ['app']\n", encoding="utf-8")
        for builder in (ANDROID, APPLE):
            with self.subTest(builder=builder["__file__"]), self.assertRaises(ValueError):
                builder["read_workspace_version"](self.manifest)

    def test_reject_a_stale_packaging_version(self):
        for builder in (ANDROID, APPLE):
            with self.subTest(builder=builder["__file__"]), self.assertRaises(ValueError):
                builder["read_workspace_version"](self.manifest, "2.7.8")
            self.assertEqual(builder["read_workspace_version"](self.manifest, "2.7.9"), "2.7.9")


if __name__ == "__main__":
    unittest.main()
