#!/usr/bin/env python3
"""Verify Android and iOS mobile host builder script syntax and generated template invariants."""
from __future__ import annotations

import importlib.util
import os
import plistlib
import py_compile
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS_DIR = ROOT / "scripts"
ANDROID_SCRIPT = SCRIPTS_DIR / "build-android-apk.py"
IOS_SCRIPT = SCRIPTS_DIR / "build-ios-sim-app.py"
_ENV_EUV = os.environ.get("EUV_REPO_ROOT", "").strip()
SIBLING_EUV = Path(_ENV_EUV).resolve() if _ENV_EUV else (ROOT.parent / "euv").resolve()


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
            '"EUV_AGENT_APP_FILES_DIR"',
            '"EUV_UPDATES_DIR"',
            'File updatesDir = new File(appFiles, "euv-updates");',
            '"EUV_AGENT_HOME"',
            '"HOME"',
            "dispatchSystemLifecycleSync(5)",
            "STATUS_FAILURE_ABORTED",
            "httpDownloadResult",
            "canAccessAndWritePersistentDir(dataDir)",
            "hasPersistentStorageAccess() && canAccessAndWritePersistentDir(dataDir)",
            "flush_persistent_state_for_lifecycle();",
            "on_mobile_background_pause();",
            "disconnect_hot_updates();",
            "euv_showcase::ShowcaseState",
            "tag == 4 || tag == 5 || tag == 6",
            "pendingImeShowRunnable",
            "cancelPendingImeShow",
            "imeShrinking",
            "network_security_config.xml",
            ".getFD().sync()",
            '.commit();',
            "extractBundledVoiceModelsIfPresent",
            "--bundle-stt-model",
        ):
            self.assertIn(token, android_src, f"missing {token!r} in build-android-apk.py")
        self.assertNotIn("public static boolean httpDownload(", android_src)
        self.assertNotIn('new File(cacheDir, "euv-updates")', android_src)
        for token in (
            '"EUV_BUILD_VERSION": version',
            '"TMPDIR"',
            '"XDG_CACHE_HOME"',
            '"XDG_DATA_HOME"',
            '"XDG_CONFIG_HOME"',
            '"EUV_AGENT_DATA_DIR"',
            '"EUV_AGENT_HOME"',
            "euv_ios_http_download",
            "flush_persistent_state_for_lifecycle();",
            "on_mobile_background_pause();",
            "disconnect_hot_updates();",
            "euv_showcase::ShowcaseState",
            "tag == 4 || tag == 5 || tag == 6",
            "ITSAppUsesNonExemptEncryption",
            "NSBonjourServices",
            "LSApplicationQueriesSchemes",
            "--bundle-stt-model",
        ):
            self.assertIn(token, ios_src, f"missing {token!r} in build-ios-sim-app.py")

    def test_manifest_and_info_plist_full_permission_supersets(self) -> None:
        android_mod = _load_module("euv_agent_build_android_apk_manifest", ANDROID_SCRIPT)
        ios_mod = _load_module("euv_agent_build_ios_sim_app_plist", IOS_SCRIPT)
        manifest_xml = android_mod.render_manifest_xml("0.6.25", 625, "35")
        ET.fromstring(manifest_xml)
        for perm in (
            "android.permission.INTERNET",
            "android.permission.ACCESS_WIFI_STATE",
            "android.permission.CHANGE_WIFI_MULTICAST_STATE",
            "android.permission.NEARBY_WIFI_DEVICES",
            "android.permission.BLUETOOTH_CONNECT",
            "android.permission.BLUETOOTH_SCAN",
            "android.permission.CAMERA",
            "android.permission.RECORD_AUDIO",
            "android.permission.POST_NOTIFICATIONS",
            "android.permission.REQUEST_INSTALL_PACKAGES",
            "android.permission.USE_BIOMETRIC",
            "android.permission.ACCESS_FINE_LOCATION",
            "android.permission.NFC",
            "android.permission.FOREGROUND_SERVICE_MICROPHONE",
            "android.permission.FOREGROUND_SERVICE_CAMERA",
            "android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK",
            "android.permission.MANAGE_EXTERNAL_STORAGE",
            "android.permission.READ_MEDIA_IMAGES",
            "android.permission.READ_MEDIA_VIDEO",
            "android.permission.READ_MEDIA_AUDIO",
            "android.permission.READ_MEDIA_VISUAL_USER_SELECTED",
        ):
            self.assertIn(perm, manifest_xml)
        for feat in (
            'android:name="android.hardware.camera" android:required="false"',
            'android:name="android.hardware.microphone" android:required="false"',
            'android:name="android.hardware.bluetooth_le" android:required="false"',
            'android:name="android.hardware.location.gps" android:required="false"',
            'android:name="android.hardware.nfc" android:required="false"',
        ):
            self.assertIn(feat, manifest_xml)
        self.assertIn('android:preserveLegacyExternalStorage="true"', manifest_xml)
        self.assertIn('android:usesCleartextTraffic="true"', manifest_xml)
        self.assertIn('android:networkSecurityConfig="@xml/network_security_config"', manifest_xml)
        self.assertNotIn("FileProvider", manifest_xml)
        net_sec_xml = android_mod.NETWORK_SECURITY_CONFIG_XML
        ET.fromstring(net_sec_xml)
        self.assertIn('<certificates src="system" />', net_sec_xml)
        self.assertIn('<certificates src="user" />', net_sec_xml)

        plist_xml = ios_mod.render_info_plist("0.6.25", "625", "dev.euv.agent")
        parsed_plist = plistlib.loads(plist_xml.encode("utf-8"))
        for key in (
            "NSCameraUsageDescription",
            "NSMicrophoneUsageDescription",
            "NSSpeechRecognitionUsageDescription",
            "NSPhotoLibraryUsageDescription",
            "NSPhotoLibraryAddUsageDescription",
            "NSLocalNetworkUsageDescription",
            "NSBluetoothAlwaysUsageDescription",
            "NSBluetoothPeripheralUsageDescription",
            "NSLocationWhenInUseUsageDescription",
            "NSFaceIDUsageDescription",
            "NSMotionUsageDescription",
            "NSCalendarsUsageDescription",
            "NSContactsUsageDescription",
            "NSRemindersUsageDescription",
            "NFCReaderUsageDescription",
        ):
            self.assertTrue(parsed_plist.get(key), f"missing {key} in Info.plist")
        self.assertIs(parsed_plist.get("ITSAppUsesNonExemptEncryption"), False)
        for mode in ("audio", "fetch", "processing", "bluetooth-central"):
            self.assertIn(mode, parsed_plist.get("UIBackgroundModes", []))
        self.assertIn("_euv-agent._tcp", parsed_plist.get("NSBonjourServices", []))
        for scheme in ("https", "http", "mailto", "tel", "shortcuts", "euv-agent"):
            self.assertIn(scheme, parsed_plist.get("LSApplicationQueriesSchemes", []))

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
                    ROOT, SIBLING_EUV, android_dir, "0.6.25", 625, 35, "hardware"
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
            self.assertIn('Os.setenv("EUV_AGENT_APP_FILES_DIR", appFilesDir, true);', activity)
            self.assertIn('File updatesDir = new File(appFiles, "euv-updates");', activity)
            self.assertIn('Os.setenv("EUV_UPDATES_DIR", updatesDir.getAbsolutePath(), true);', activity)
            self.assertNotIn('new File(cacheDir, "euv-updates")', activity)
            self.assertIn("if (hasPersistentStorageAccess() && canAccessAndWritePersistentDir(dataDir))", activity)
            self.assertIn("if (target.exists() && target.isFile() && target.length() > 0L)", activity)
            self.assertIn("pendingImeShowRunnable", activity)
            self.assertIn("cancelPendingImeShow()", activity)
            self.assertIn("imeShrinking", activity)
            self.assertIn("canvasView.dispatchSystemLifecycleSync(5);", activity)
            self.assertIn("PackageInstaller.STATUS_FAILURE_ABORTED", activity)
            self.assertIn("public static byte[] httpDownloadResult(String urlStr, String destPath)", bridge)
            self.assertIn("euv-updater/1.0", bridge)
            self.assertIn("out.getFD().sync();", bridge)
            self.assertIn("ReleaseUpdateController::register_http_handler", host_lib)
            self.assertIn("android_http_download_handler", host_lib)
            self.assertIn("self.state.disconnect_hot_updates();", host_lib)
            self.assertIn("self.state.flush_persistent_state_for_lifecycle();", host_lib)
            self.assertIn("h.state.on_mobile_background_pause();", host_lib)
            self.assertIn("else if tag == 4 || tag == 5 || tag == 6", host_lib)
            self.assertTrue(
                "guest_swap_generation()" in host_lib or "active_guest_sync_identity()" in host_lib
            )
            self.assertNotIn("euv_showcase", host_lib)
            self.assertNotIn("euv_example", host_lib)

            ios_dir = tmp_dir / "ios-host"
            ios_bundle = tmp_dir / "EuvAgent.app"
            with mock.patch.object(ios_mod, "write_ios_icons"):
                ios_mod.generate_ios_host_project(
                    repo_root=ROOT,
                    euv_root=SIBLING_EUV,
                    build_dir=ios_dir,
                    app_bundle=ios_bundle,
                    version="0.6.25",
                    build_number="625",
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
            self.assertIn('containsString:@"/releases"', main_m)
            self.assertIn("ReleaseUpdateController::register_http_handler", ios_lib)
            self.assertIn("ios_http_download_handler", ios_lib)
            self.assertIn("boxed.state.disconnect_hot_updates();", ios_lib)
            self.assertIn("boxed.state.flush_persistent_state_for_lifecycle();", ios_lib)
            self.assertIn("h.state.on_mobile_background_pause();", ios_lib)
            self.assertIn("else if tag == 4 || tag == 5 || tag == 6", ios_lib)
            self.assertTrue(
                "guest_swap_generation()" in ios_lib or "active_guest_sync_identity()" in ios_lib
            )
            self.assertNotIn("euv_showcase", ios_lib)
            self.assertNotIn("euv_example", ios_lib)
            self.assertNotIn("poll_async_loads", ios_lib)
            self.assertEqual(
                ios_lib.count("h.state.poll_mobile_runtime();"),
                3,
                "iOS step functions must poll mobile runtime exactly once per step",
            )
            self.assertIn(
                "if !deferred_fg_sync {\n        let _: bool = h.state.poll_mobile_runtime();\n    }\n    sync_ios_guest_updater(h);",
                ios_lib,
            )
            self.assertIn("register_platform_audio_output_route_hooks_str(", ios_lib)
            self.assertIn("register_native_mic_pcm_hooks(", ios_lib)
            self.assertIn("euv_agent_ios_mic_pcm_start", main_m)
            self.assertIn("euv_agent_ios_has_external_headset_route", main_m)
            self.assertIn("SFSpeechAudioBufferRecognitionRequest", main_m)
            self.assertIn("AVAudioSessionRouteChangeReasonNewDeviceAvailable", main_m)
            self.assertIn("register_platform_audio_output_route_hooks_str(", host_lib)
            self.assertIn("register_native_mic_pcm_hooks(", host_lib)
            self.assertIn("AudioAttributes.USAGE_MEDIA", activity)
            self.assertIn("startAndroidLivePcmCapture", activity)
            self.assertIn("readAndroidLivePcmFrame", activity)
            self.assertIn("runAndroidLiveMicSpeechRecognizerOnce", activity)
            self.assertIn("startAndroidLivePcmCapture", bridge)
            self.assertIn("readAndroidLivePcmFrame", bridge)
            self.assertIn("extractBundledVoiceModelsIfPresent", activity)
            bg_service = (pkg_dir / "EuvBackgroundWorkService.java").read_text(encoding="utf-8")
            self.assertIn('"euv_notification_route", "euv-agent://updates"', bg_service)
            self.assertIn("nativeDeepLink", bridge)
            self.assertIn("dispatchDeepLink", activity)
            self.assertEqual(
                activity.count("public void onRequestPermissionsResult("),
                1,
                "EuvActivity.java must define exactly one onRequestPermissionsResult override",
            )
            self.assertIn("handleAgentPermissionResult(requestCode, permissions, grantResults);", activity)
            self.assertIn("canvasView.dispatchPermissionChanged(perm, granted);", activity)
            self.assertIn("euv_ios_deep_link", main_m)
            self.assertIn("euv_ios_deep_link", ios_lib)
            self.assertIn('@"euv_deep_link"', main_m)

    def test_bundle_stt_model_staging_and_validation(self) -> None:
        android_mod = _load_module("euv_agent_build_android_apk_stt", ANDROID_SCRIPT)
        ios_mod = _load_module("euv_agent_build_ios_sim_app_stt", IOS_SCRIPT)
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            q4_file = tmp_dir / "cohere-transcribe-2.0-nano-Q4_K_M.gguf"
            q8_file = tmp_dir / "cohere-transcribe-2.0-nano-Q8_0.gguf"
            bad_file = tmp_dir / "corrupt.gguf"
            q4_file.write_bytes(b"GGUF\x03\x00\x00\x00q4-payload")
            q8_file.write_bytes(b"GGUF\x03\x00\x00\x00q8-payload")
            bad_file.write_bytes(b"NOPE1234")

            asset_q4, payload_q4 = android_mod.stage_bundled_stt_model_entry(q4_file)
            self.assertEqual(
                asset_q4,
                "assets/models/voice/cohere-transcribe-2.0-nano/cohere-transcribe-2.0-nano-Q4_K_M.gguf",
            )
            self.assertEqual(payload_q4, q4_file.read_bytes())

            asset_q8, _ = android_mod.stage_bundled_stt_model_entry(q8_file)
            self.assertEqual(
                asset_q8,
                "assets/models/voice/cohere-transcribe-2.0-nano-q8/cohere-transcribe-2.0-nano-Q8_0.gguf",
            )
            with self.assertRaises(ValueError):
                android_mod.stage_bundled_stt_model_entry(bad_file)
            with self.assertRaises(FileNotFoundError):
                android_mod.stage_bundled_stt_model_entry(tmp_dir / "missing.gguf")

            ios_bundle = tmp_dir / "EuvAgent.app"
            staged_q4 = ios_mod.stage_bundled_stt_model(q4_file, ios_bundle)
            self.assertEqual(
                staged_q4,
                ios_bundle
                / "models"
                / "voice"
                / "cohere-transcribe-2.0-nano"
                / "cohere-transcribe-2.0-nano-Q4_K_M.gguf",
            )
            self.assertEqual(staged_q4.read_bytes(), q4_file.read_bytes())
            staged_q8 = ios_mod.stage_bundled_stt_model(q8_file, ios_bundle)
            self.assertEqual(
                staged_q8,
                ios_bundle
                / "models"
                / "voice"
                / "cohere-transcribe-2.0-nano-q8"
                / "cohere-transcribe-2.0-nano-Q8_0.gguf",
            )
            with self.assertRaises(ValueError):
                ios_mod.stage_bundled_stt_model(bad_file, ios_bundle)
            with self.assertRaises(FileNotFoundError):
                ios_mod.stage_bundled_stt_model(tmp_dir / "missing.gguf", ios_bundle)


if __name__ == "__main__":
    unittest.main()
