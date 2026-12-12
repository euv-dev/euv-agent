#!/usr/bin/env python3
"""Verify the mobile builders use the project's Cargo version, not the UI library's."""
from __future__ import annotations

import os
import plistlib
import runpy
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path
from unittest import mock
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

    def test_generated_mobile_profiles_disable_incremental_compilation(self):
        euv_root = SCRIPTS.parent.parent / "euv"
        build_root = self.manifest.parent / "mobile-hosts"
        android_manifest = build_root / "android" / "rust" / "Cargo.toml"
        ios_manifest = build_root / "ios" / "Cargo.toml"
        with mock.patch.dict(
            ANDROID["generate_host_project"].__globals__,
            {"run_checked": lambda *args, **kwargs: None},
        ):
            ANDROID["generate_host_project"](
                self.manifest.parent, euv_root, build_root / "android", "2.7.9", 20709, "35", "auto"
            )
        with mock.patch.dict(
            APPLE["generate_ios_host_project"].__globals__,
            {"write_ios_icons": lambda *args: None},
        ):
            APPLE["generate_ios_host_project"](
                repo_root=self.manifest.parent,
                euv_root=euv_root,
                build_dir=build_root / "ios",
                app_bundle=build_root / "ios" / "EuvAgent.app",
                version="2.7.9",
                build_number="20709",
                bundle_id="dev.euv.agent",
                render_mode="hardware",
            )

        for manifest_path in (android_manifest, ios_manifest):
            with self.subTest(manifest=str(manifest_path.relative_to(build_root))):
                manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
                self.assertIs(manifest["profile"].get("dev", {}).get("incremental"), False)
                self.assertIs(manifest["profile"].get("release", {}).get("incremental"), False)

    def test_host_cargo_builds_force_incremental_off_and_preserve_environment(self):
        class CargoBuildStarted(Exception):
            pass

        def capture_cargo_env(builder, arguments, replacements):
            captured = {}

            def fake_run(cmd, **kwargs):
                if cmd[:2] != ["cargo", "build"]:
                    raise AssertionError(f"Unexpected command before Cargo build: {cmd}")
                captured.update(kwargs["env"])
                raise CargoBuildStarted

            with (
                mock.patch.dict(os.environ, {"CARGO_INCREMENTAL": "1", "EUV_PACKAGE_TEST_KEEP": "kept"}),
                mock.patch.dict(builder["main"].__globals__, replacements),
                mock.patch.object(subprocess, "run", side_effect=fake_run),
                mock.patch.object(sys, "argv", [builder["__file__"], *arguments]),
            ):
                with self.assertRaises(CargoBuildStarted):
                    builder["main"]()
            return captured

        sdk_root = self.manifest.parent / "sdk"
        for relative in (
            "platforms/android-35/android.jar",
            "build-tools/35.0.0/aapt2",
            "build-tools/35.0.0/d8",
            "build-tools/35.0.0/zipalign",
            "build-tools/35.0.0/apksigner",
        ):
            path = sdk_root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        android_env = capture_cargo_env(
            ANDROID,
            ["--abi", "arm64-v8a"],
            {
                "detect_android_sdk": lambda: sdk_root,
                "detect_android_ndk": lambda sdk: self.manifest.parent / "ndk",
                "detect_host_tag": lambda: "test-host",
                "resolve_ndk_linker": lambda *args: Path("/test/linker"),
                "generate_host_project": lambda *args, **kwargs: None,
                "read_workspace_version": lambda *args: "2.7.9",
            },
        )
        ios_env = capture_cargo_env(
            APPLE,
            [],
            {
                "platform": mock.Mock(system=mock.Mock(return_value="Darwin")),
                "generate_ios_host_project": lambda *args, **kwargs: None,
                "read_workspace_version": lambda *args: "2.7.9",
            },
        )

        for name, cargo_env in (("android", android_env), ("ios", ios_env)):
            with self.subTest(builder=name):
                self.assertEqual(cargo_env["CARGO_INCREMENTAL"], "0")
                self.assertEqual(cargo_env["EUV_PACKAGE_TEST_KEEP"], "kept")
        self.assertEqual(android_env["CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"], "/test/linker")
        self.assertEqual(android_env["CC_aarch64_linux_android"], "/test/linker")
        self.assertEqual(android_env["AR_aarch64_linux_android"], str(self.manifest.parent / "ndk/toolchains/llvm/prebuilt/test-host/bin/llvm-ar"))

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
