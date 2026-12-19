#!/usr/bin/env python3
"""Verify Android and iOS mobile host builder script syntax and generated template invariants."""
from __future__ import annotations

import importlib.util
import py_compile
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS_DIR = ROOT / "scripts"
ANDROID_SCRIPT = SCRIPTS_DIR / "build-android-apk.py"
IOS_SCRIPT = SCRIPTS_DIR / "build-ios-sim-app.py"
SIBLING_EUV = (ROOT.parent / "euv").resolve()


def _load_module(name: str, path: Path):
    if str(SCRIPTS_DIR) not in sys.path:
        sys.path.insert(0, str(SCRIPTS_DIR))
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None and spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class MobileHostScriptsTests(unittest.TestCase):
    def test_scripts_compile_cleanly_without_writing_repo_bytecode(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            py_compile.compile(str(ANDROID_SCRIPT), cfile=str(tmp_dir / "android.pyc"), doraise=True)
            py_compile.compile(str(IOS_SCRIPT), cfile=str(tmp_dir / "ios.pyc"), doraise=True)

    def test_scripts_export_build_version_and_required_env_markers(self) -> None:
        android_src = ANDROID_SCRIPT.read_text(encoding="utf-8")
        ios_src = IOS_SCRIPT.read_text(encoding="utf-8")
        for token in (
            '"EUV_BUILD_VERSION": version',
            '"TMPDIR"',
            '"XDG_CACHE_HOME"',
            '"XDG_DATA_HOME"',
            '"XDG_CONFIG_HOME"',
            '"EUV_AGENT_DATA_DIR"',
            '"EUV_AGENT_HOME"',
            '"HOME"',
            "dispatchSystemLifecycleSync(5)",
            "STATUS_FAILURE_ABORTED",
            "euv-updater/1.0",
            "httpDownload",
            ".getFD().sync()",
            '.commit();',
        ):
            self.assertIn(token, android_src, f"missing {token!r} in build-android-apk.py")
        for token in (
            '"EUV_BUILD_VERSION": version',
            '"TMPDIR"',
            '"XDG_CACHE_HOME"',
            '"XDG_DATA_HOME"',
            '"XDG_CONFIG_HOME"',
            '"EUV_AGENT_DATA_DIR"',
            '"EUV_AGENT_HOME"',
            "euv_ios_http_download",
            "euv-updater/1.0",
        ):
            self.assertIn(token, ios_src, f"missing {token!r} in build-ios-sim-app.py")

    def test_generated_android_and_ios_hosts_when_sibling_euv_present(self) -> None:
        if not (SIBLING_EUV / "cli/src/builder/android/host_lib.rs.tmpl").is_file():
            return
        android_mod = _load_module("euv_agent_build_android_apk", ANDROID_SCRIPT)
        ios_mod = _load_module("euv_agent_build_ios_sim_app", IOS_SCRIPT)
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            android_dir = tmp_dir / "android-host"
            with mock.patch.object(android_mod, "write_resources"):
                android_mod.generate_host_project(
                    ROOT, SIBLING_EUV, android_dir, "0.6.24", 624, 34, "hardware"
                )
            pkg_dir = android_dir / "java" / Path(*android_mod.PACKAGE_ID.split("."))
            activity = (pkg_dir / "EuvActivity.java").read_text(encoding="utf-8")
            bridge = (pkg_dir / "EuvNativeBridge.java").read_text(encoding="utf-8")
            host_lib = (android_dir / "rust/src/lib.rs").read_text(encoding="utf-8")
            idx_prep = activity.index("preparePersistentStorageEnvironment();")
            idx_reg = activity.index("EuvNativeBridge.registerHostActivity(this);")
            idx_view = activity.index("new EuvCanvasView(")
            self.assertLess(idx_prep, idx_reg)
            self.assertLess(idx_prep, idx_view)
            self.assertIn('Os.setenv("TMPDIR", cacheDir.getAbsolutePath(), true);', activity)
            self.assertIn('Os.setenv("EUV_AGENT_DATA_DIR", dataDir.getAbsolutePath(), true);', activity)
            self.assertIn("canvasView.dispatchSystemLifecycleSync(5);", activity)
            self.assertIn("PackageInstaller.STATUS_FAILURE_ABORTED", activity)
            self.assertIn("public static boolean httpDownload(String urlStr, String destPath)", bridge)
            self.assertIn("euv-updater/1.0", bridge)
            self.assertIn("out.getFD().sync();", bridge)
            self.assertIn("ReleaseUpdateController::register_http_handler", host_lib)
            self.assertIn("android_http_download_handler", host_lib)

            ios_dir = tmp_dir / "ios-host"
            ios_bundle = tmp_dir / "EuvAgent.app"
            with mock.patch.object(ios_mod, "write_ios_icons"):
                ios_mod.generate_ios_host_project(
                    repo_root=ROOT,
                    euv_root=SIBLING_EUV,
                    build_dir=ios_dir,
                    app_bundle=ios_bundle,
                    version="0.6.24",
                    build_number="624",
                    bundle_id="dev.euv.agent",
                    render_mode="hardware",
                )
            main_m = (ios_dir / "main.m").read_text(encoding="utf-8")
            ios_lib = (ios_dir / "src/lib.rs").read_text(encoding="utf-8")
            self.assertLess(
                main_m.index("euv_agent_ios_prepare_persistent_storage();"),
                main_m.index("UIApplicationMain("),
            )
            self.assertIn('setenv("TMPDIR"', main_m)
            self.assertIn('setenv("EUV_AGENT_DATA_DIR"', main_m)
            self.assertIn("int32_t euv_ios_http_download(", main_m)
            self.assertIn("ReleaseUpdateController::register_http_handler", ios_lib)
            self.assertIn("ios_http_download_handler", ios_lib)


if __name__ == "__main__":
    unittest.main()
