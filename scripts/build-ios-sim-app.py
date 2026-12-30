#!/usr/bin/env python3
"""Build, strip, sign, verify, optionally archive, and optionally launch the euv-agent iOS Simulator .app bundle."""

from __future__ import annotations

import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

from package_version import read_workspace_version

BUNDLE_NAME = "EuvAgent.app"
EXEC_NAME = "EuvAgent"
APP_DISPLAY_NAME = "Euv Agent"
DEFAULT_BUNDLE_ID = "dev.euv.agent"
URL_SCHEME = "euv-agent"
HOST_CRATE_NAME = "euv-agent-ios-host"
HOST_STATICLIB_NAME = "libeuv_agent_ios_host.a"
RUST_TRIPLE_IOS_SIM = "aarch64-apple-ios-sim"
XCODE_SDK_IOS_SIM = "iphonesimulator"
IOS_MIN_OS_VERSION = "14.0"
MIN_IOS_SIM_FLAG = f"-mios-simulator-version-min={IOS_MIN_OS_VERSION}"

APPLE_IOS_FRAMEWORKS = (
    "AVFoundation",
    "Speech",
    "UIKit",
    "UniformTypeIdentifiers",
    "WebKit",
    "UserNotifications",
    "CoreMotion",
    "Metal",
    "AudioToolbox",
    "CoreGraphics",
    "QuartzCore",
    "CoreText",
    "CoreFoundation",
    "Foundation",
    "Security",
)

RENDER_MODE_EXPRS = {
    "auto": "RenderMode::Auto",
    "hardware": "RenderMode::Hardware",
    "hybrid": "RenderMode::Hybrid",
    "software": "RenderMode::Software",
}

DEVTOOLS_MARKERS = (
    b"euv.ai.schema.v1",
    b"euv.ai.schema.v2",
    b"euv-verify-protocol",
    b"euv-display-snapshot",
    b"euv-event-trace",
    b"euv-runtime-telemetry",
    b"__euvAiProtocol",
    b"euv_ai_protocol_dispatch",
)

UUID_RE = re.compile(r"\(([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})\)")


def run_checked(
    cmd: list[str],
    cwd: Path | None = None,
    env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    proc = subprocess.run(cmd, cwd=cwd, env=merged_env, text=True, capture_output=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"Command failed ({proc.returncode}): {' '.join(cmd)}\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    return proc


def compute_build_number(version: str) -> int:
    core = version.split("-", 1)[0]
    parts = [int(p) if p.isdigit() else 0 for p in core.split(".")]
    major = parts[0] if len(parts) > 0 else 0
    minor = parts[1] if len(parts) > 1 else 0
    patch = parts[2] if len(parts) > 2 else 0
    return max(1, major * 10000 + minor * 100 + patch)


def replace_exact(source: str, old: str, new: str, label: str) -> str:
    if old not in source:
        raise RuntimeError(f"Template patch anchor missing for {label}: {old!r}")
    return source.replace(old, new)


def render_info_plist(version: str, build_number: str, bundle_id: str) -> str:
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleDisplayName</key><string>{APP_DISPLAY_NAME}</string>
    <key>CFBundleExecutable</key><string>{EXEC_NAME}</string>
    <key>CFBundleIconFiles</key>
    <array>
        <string>AppIcon60x60@2x.png</string>
        <string>AppIcon60x60@3x.png</string>
        <string>AppIcon76x76@2x.png</string>
        <string>AppIcon83.5x83.5@2x.png</string>
        <string>AppIcon.png</string>
    </array>
    <key>CFBundleIcons</key>
    <dict>
        <key>CFBundlePrimaryIcon</key>
        <dict>
            <key>CFBundleIconFiles</key>
            <array>
                <string>AppIcon60x60</string>
            </array>
        </dict>
    </dict>
    <key>CFBundleIcons~ipad</key>
    <dict>
        <key>CFBundlePrimaryIcon</key>
        <dict>
            <key>CFBundleIconFiles</key>
            <array>
                <string>AppIcon76x76</string>
                <string>AppIcon83.5x83.5</string>
                <string>AppIcon60x60</string>
            </array>
        </dict>
    </dict>
    <key>CFBundleIdentifier</key><string>{bundle_id}</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>{APP_DISPLAY_NAME}</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{build_number}</string>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key><string>{bundle_id}</string>
            <key>CFBundleURLSchemes</key>
            <array>
                <string>{URL_SCHEME}</string>
            </array>
        </dict>
    </array>
    <key>CADisableMinimumFrameDurationOnPhone</key><true/>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>MinimumOSVersion</key><string>{IOS_MIN_OS_VERSION}</string>
    <key>NSAppTransportSecurity</key>
    <dict>
        <key>NSAllowsArbitraryLoads</key><true/>
        <key>NSAllowsLocalNetworking</key><true/>
    </dict>
    <key>UIApplicationSceneManifest</key>
    <dict>
        <key>UIApplicationSupportsMultipleScenes</key><true/>
        <key>UISceneConfigurations</key>
        <dict>
            <key>UIWindowSceneSessionRoleApplication</key>
            <array>
                <dict>
                    <key>UISceneConfigurationName</key><string>Default Configuration</string>
                    <key>UISceneDelegateClassName</key><string>EuvSceneDelegate</string>
                </dict>
            </array>
        </dict>
    </dict>
    <key>ITSAppUsesNonExemptEncryption</key><false/>
    <key>LSApplicationQueriesSchemes</key>
    <array>
        <string>https</string>
        <string>http</string>
        <string>mailto</string>
        <string>tel</string>
        <string>shortcuts</string>
        <string>{URL_SCHEME}</string>
    </array>
    <key>NSBonjourServices</key>
    <array>
        <string>_euv-agent._tcp</string>
        <string>_http._tcp</string>
        <string>_https._tcp</string>
    </array>
    <key>UIApplicationSupportsIndirectInputEvents</key><true/>
    <key>NSMotionUsageDescription</key><string>Motion sensors support interactive physics and visual effects.</string>
    <key>NSMicrophoneUsageDescription</key><string>Microphone access enables real-time voice calls and speech transcription with Euv Agent.</string>
    <key>NSSpeechRecognitionUsageDescription</key><string>Speech recognition enables on-device voice dictation in Euv Agent.</string>
    <key>NSCameraUsageDescription</key><string>Camera access enables live multimodal visual assistance and QR code pairing.</string>
    <key>NSPhotoLibraryUsageDescription</key><string>Photo Library access lets you attach images and media files to Euv Agent prompts.</string>
    <key>NSPhotoLibraryAddUsageDescription</key><string>Photo Library write access lets Euv Agent save exported images and screenshots.</string>
    <key>NSLocalNetworkUsageDescription</key><string>Local network access connects Euv Agent to your paired local device and LAN peers.</string>
    <key>NSBluetoothAlwaysUsageDescription</key><string>Bluetooth access supports audio headsets and nearby device connectivity.</string>
    <key>NSBluetoothPeripheralUsageDescription</key><string>Bluetooth peripheral access supports nearby audio and accessory connectivity.</string>
    <key>NSLocationWhenInUseUsageDescription</key><string>Location access supports local context, Wi-Fi discovery, and user-requested tools.</string>
    <key>NSFaceIDUsageDescription</key><string>Face ID protects local credentials and sensitive actions in Euv Agent.</string>
    <key>NSCalendarsUsageDescription</key><string>Calendar access supports user-requested scheduling and reminder integrations.</string>
    <key>NSContactsUsageDescription</key><string>Contacts access supports user-requested contact lookup integrations.</string>
    <key>NSRemindersUsageDescription</key><string>Reminders access supports user-requested task and schedule integrations.</string>
    <key>NFCReaderUsageDescription</key><string>NFC access supports quick pairing and tag-triggered workflows.</string>
    <key>UIBackgroundModes</key>
    <array>
        <string>audio</string>
        <string>fetch</string>
        <string>processing</string>
        <string>bluetooth-central</string>
    </array>
    <key>UIDeviceFamily</key>
    <array>
        <integer>1</integer>
        <integer>2</integer>
    </array>
    <key>UIFileSharingEnabled</key><true/>
    <key>LSSupportsOpeningDocumentsInPlace</key><true/>
    <key>UIRequiresFullScreen</key><false/>
    <key>UILaunchScreen</key><dict/>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>UISupportedInterfaceOrientations~ipad</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationPortraitUpsideDown</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
</dict>
</plist>
"""


def write_ios_icons(app_bundle: Path, euv_root: Path) -> None:
    icon_gen_script = Path(__file__).resolve().parent / "generate_euv_icons.py"
    run_checked(
        [
            sys.executable,
            str(icon_gen_script),
            "--euv-root",
            str(euv_root),
            "--ios-bundle",
            str(app_bundle),
        ]
    )


def generate_ios_host_project(
    repo_root: Path,
    euv_root: Path,
    build_dir: Path,
    app_bundle: Path,
    version: str,
    build_number: str,
    bundle_id: str,
    render_mode: str,
) -> None:
    tmpl_dir = euv_root / "cli" / "src" / "builder" / "apple"
    host_lib_tmpl = (tmpl_dir / "ios_host_lib.rs.tmpl").read_text(encoding="utf-8")
    main_m_tmpl = (tmpl_dir / "ios_main.m.tmpl").read_text(encoding="utf-8")

    host_lib_rs = host_lib_tmpl
    showcase_import = (
        "use euv_showcase::ShowcaseState;"
        if "use euv_showcase::ShowcaseState;" in host_lib_rs
        else "use euv_example::ShowcaseState;"
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        showcase_import,
        (
            "use euv_agent_app::{\n"
            "    AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED, AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED,\n"
            "    AgentClientState, VoiceEngineHandle,\n"
            "};\n"
            "unsafe extern \"C\" {\n"
            "    fn euv_agent_ios_take_picked_attachment_path(out_buf: *mut u8, out_cap: usize) -> i32;\n"
            "    fn euv_agent_ios_tts_speak(text_utf8: *const std::ffi::c_char, voice_utf8: *const std::ffi::c_char, rate: f32) -> i32;\n"
            "    fn euv_agent_ios_tts_stop();\n"
            "    fn euv_agent_ios_tts_is_speaking() -> i32;\n"
            "    fn euv_agent_ios_audio_play_file(path_utf8: *const std::ffi::c_char) -> i32;\n"
            "    fn euv_agent_ios_stt_transcribe_file(wav_path_utf8: *const std::ffi::c_char, lang_utf8: *const std::ffi::c_char, out_buf: *mut u8, out_cap: usize) -> i32;\n"
            "    fn euv_agent_ios_get_audio_output_route(out_buf: *mut u8, out_cap: usize) -> i32;\n"
            "    fn euv_agent_ios_set_audio_output_route(route_utf8: *const std::ffi::c_char) -> i32;\n"
            "    fn euv_agent_ios_mic_pcm_start() -> i32;\n"
            "    fn euv_agent_ios_mic_pcm_read(out_samples: *mut i16, max_samples: usize) -> i32;\n"
            "    fn euv_agent_ios_mic_pcm_stop();\n"
            "    fn euv_agent_ios_launch_qr_scanner() -> i32;\n"
            "    fn euv_agent_ios_take_scanned_qr_uri(out_buf: *mut u8, out_cap: usize) -> i32;\n"
            "}\n"
            "fn install_ios_native_voice_hooks() {\n"
            "    VoiceEngineHandle::register_platform_audio_output_route_hooks_str(\n"
            "        Some(Arc::new(|| -> Option<String> {\n"
            "            let mut buf: [u8; 64] = [0u8; 64];\n"
            "            let n: i32 = unsafe { euv_agent_ios_get_audio_output_route(buf.as_mut_ptr(), buf.len()) };\n"
            "            if n > 0 {\n"
            "                let s: String = unsafe { CStr::from_ptr(buf.as_ptr() as *const std::ffi::c_char) }.to_string_lossy().trim().to_string();\n"
            "                if !s.is_empty() { return Some(s); }\n"
            "            }\n"
            "            None\n"
            "        })),\n"
            "        Some(Arc::new(|route: &str| -> Option<String> {\n"
            "            if let Ok(c_route) = CString::new(route.as_bytes()) {\n"
            "                unsafe { let _: i32 = euv_agent_ios_set_audio_output_route(c_route.as_ptr()); }\n"
            "            }\n"
            "            let mut buf: [u8; 64] = [0u8; 64];\n"
            "            let n: i32 = unsafe { euv_agent_ios_get_audio_output_route(buf.as_mut_ptr(), buf.len()) };\n"
            "            if n > 0 {\n"
            "                let s: String = unsafe { CStr::from_ptr(buf.as_ptr() as *const std::ffi::c_char) }.to_string_lossy().trim().to_string();\n"
            "                if !s.is_empty() { return Some(s); }\n"
            "            }\n"
            "            Some(route.to_string())\n"
            "        })),\n"
            "    );\n"
            "    VoiceEngineHandle::register_native_mic_pcm_hooks(\n"
            "        Some(Arc::new(|| -> Result<(), String> {\n"
            "            let ok: i32 = unsafe { euv_agent_ios_mic_pcm_start() };\n"
            "            if ok != 0 { Ok(()) } else { Err(\"iOS AVAudioEngine live microphone capture unavailable or permission denied\".to_string()) }\n"
            "        })),\n"
            "        Some(Arc::new(|max_samples: usize| -> Result<Vec<i16>, String> {\n"
            "            let cap: usize = max_samples.clamp(1, 8192);\n"
            "            let mut buf: Vec<i16> = vec![0i16; cap];\n"
            "            let n: i32 = unsafe { euv_agent_ios_mic_pcm_read(buf.as_mut_ptr(), cap) };\n"
            "            if n < 0 { return Err(\"iOS AVAudioEngine live microphone capture stopped\".to_string()); }\n"
            "            buf.truncate(n as usize);\n"
            "            Ok(buf)\n"
            "        })),\n"
            "        Some(Arc::new(|| {\n"
            "            unsafe { euv_agent_ios_mic_pcm_stop(); }\n"
            "        })),\n"
            "    );\n"
            "    VoiceEngineHandle::register_native_bridge_hooks(\n"
            "        Some(Arc::new(|audio_path: &Path| -> Result<(), String> {\n"
            "            let c_path: CString = CString::new(audio_path.to_string_lossy().as_bytes())\n"
            "                .map_err(|e| format!(\"invalid audio path: {e}\"))?;\n"
            "            let ok: i32 = unsafe { euv_agent_ios_audio_play_file(c_path.as_ptr()) };\n"
            "            if ok != 0 { Ok(()) } else { Err(format!(\"AVAudioPlayer failed to play {}\", audio_path.display())) }\n"
            "        })),\n"
            "        Some(Arc::new(|text: &str, voice: &str, rate: f32| -> Result<(), String> {\n"
            "            let c_text: CString = CString::new(text.as_bytes()).map_err(|e| format!(\"invalid tts text: {e}\"))?;\n"
            "            let c_voice: CString = CString::new(voice.as_bytes()).unwrap_or_else(|_| CString::default());\n"
            "            let ok: i32 = unsafe { euv_agent_ios_tts_speak(c_text.as_ptr(), c_voice.as_ptr(), rate) };\n"
            "            if ok != 0 { Ok(()) } else { Err(\"AVSpeechSynthesizer failed to speak\".to_string()) }\n"
            "        })),\n"
            "        Some(Arc::new(|| {\n"
            "            unsafe { euv_agent_ios_tts_stop(); }\n"
            "        })),\n"
            "    );\n"
            "    VoiceEngineHandle::register_native_extended_hooks(\n"
            "        Some(Arc::new(|| -> bool {\n"
            "            unsafe { euv_agent_ios_tts_is_speaking() != 0 }\n"
            "        })),\n"
            "        Some(Arc::new(|audio_path: &Path, lang: &str| -> Result<String, String> {\n"
            "            let c_path: CString = CString::new(audio_path.to_string_lossy().as_bytes())\n"
            "                .map_err(|e| format!(\"invalid stt audio path: {e}\"))?;\n"
            "            let c_lang: CString = CString::new(lang.as_bytes()).unwrap_or_else(|_| CString::default());\n"
            "            let mut buf: [u8; 8192] = [0u8; 8192];\n"
            "            let rc: i32 = unsafe {\n"
            "                euv_agent_ios_stt_transcribe_file(c_path.as_ptr(), c_lang.as_ptr(), buf.as_mut_ptr(), buf.len())\n"
            "            };\n"
            "            let msg: String = unsafe { CStr::from_ptr(buf.as_ptr() as *const std::ffi::c_char) }\n"
            "                .to_string_lossy()\n"
            "                .trim()\n"
            "                .to_string();\n"
            "            if rc > 0 {\n"
            "                Ok(msg)\n"
            "            } else if rc == 0 {\n"
            "                Ok(String::new())\n"
            "            } else {\n"
            "                Err(if msg.is_empty() { format!(\"iOS SFSpeechRecognizer failed (code {rc})\") } else { msg })\n"
            "            }\n"
            "        })),\n"
            "    );\n"
            "}"
        ),
        "ios host_lib import",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    state: ShowcaseState," if "    state: ShowcaseState," in host_lib_rs else "    _state: ShowcaseState,",
        "    state: AgentClientState,\n    pending_foreground_sync: bool,",
        "ios host_lib state field",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "        _state: state," if "        _state: state," in host_lib_rs else "        state,",
        "        state,\n        pending_foreground_sync: false,",
        "ios host_lib state init",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "        ShowcaseState::create_app_for_platform(platform, host_config::HOST_RENDER_MODE)",
        "        ({ install_ios_native_voice_hooks(); let res = AgentClientState::create_app_for_mobile_host(platform, host_config::HOST_RENDER_MODE); if let Ok((_, ref state)) = res { state.register_android_qr_scanner_callback(|| { unsafe { let _: i32 = euv_agent_ios_launch_qr_scanner(); } }); } res })",
        "ios host_lib create call",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    drop(boxed);",
        "    boxed.state.disconnect_hot_updates();\n    boxed.state.flush_persistent_state_for_lifecycle();\n    boxed.state.stop_local_peer_host();\n    drop(boxed);",
        "ios host_lib destroy peer cleanup",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    h.app.dispatch_system_event(ev);",
        (
            "    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {\n"
            "        h.app.dispatch_system_event(ev);\n"
            "        if tag == 3 {\n"
            "            h.pending_foreground_sync = true;\n"
            "            euv::Context::notify_frame_needed();\n"
            "        } else if tag == 4 || tag == 5 || tag == 6 {\n"
            "            h.state.on_mobile_background_pause();\n"
            "        }\n"
            "    }));"
        ),
        "ios host_lib panic-safe lifecycle dispatch",
    )
    if "last_guest_updater_sync: Option<GuestUpdaterSyncState>," in host_lib_rs:
        host_lib_rs = replace_exact(
            host_lib_rs,
            "    last_guest_updater_sync: Option<GuestUpdaterSyncState>,",
            "    last_guest_updater_sync: Option<(String, GuestUpdaterSyncState)>,",
            "ios host_lib guest updater sync field",
        )
        host_lib_rs = replace_exact(
            host_lib_rs,
            (
                "fn sync_ios_guest_updater(h: &mut EuvIosHandle) {\n"
                "    if h.app.is_guest_hot_swap_active() {\n"
                "        let sync_now: GuestUpdaterSyncState = h.state.build_guest_updater_sync_state();\n"
                "        if h.last_guest_updater_sync.as_ref() != Some(&sync_now) {\n"
                "            let _: bool = h.app.push_guest_updater_sync(&sync_now);\n"
                "            h.last_guest_updater_sync = Some(sync_now);\n"
                "        }\n"
                "    } else if h.last_guest_updater_sync.is_some() {\n"
                "        h.last_guest_updater_sync = None;\n"
                "    }\n"
                "}"
            ),
            (
                "fn sync_ios_guest_updater(h: &mut EuvIosHandle) {\n"
                "    if h.app.is_guest_hot_swap_active() {\n"
                "        let guest_id: String = h.state.active_guest_sync_identity();\n"
                "        let sync_now: GuestUpdaterSyncState = h.state.build_guest_updater_sync_state();\n"
                "        let sync_key: (String, GuestUpdaterSyncState) = (guest_id, sync_now);\n"
                "        if h.last_guest_updater_sync.as_ref() != Some(&sync_key) {\n"
                "            let _: bool = h.app.push_guest_updater_sync(&sync_key.1);\n"
                "            h.last_guest_updater_sync = Some(sync_key);\n"
                "        }\n"
                "    } else if h.last_guest_updater_sync.is_some() {\n"
                "        h.last_guest_updater_sync = None;\n"
                "    }\n"
                "}"
            ),
            "ios host_lib guest updater sync key",
        )
    ios_needs_old = (
        "    if h.width == 0\n"
        "        || h.height == 0\n"
        "        || h.app.has_pending_work()\n"
        "        || h.state.has_pending_async_work()\n"
        "    {"
        if "|| h.state.has_pending_async_work()" in host_lib_rs
        else "    if h.width == 0 || h.height == 0 || h.app.has_pending_work() {"
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        ios_needs_old,
        (
            "    if h.width == 0\n"
            "        || h.height == 0\n"
            "        || h.pending_foreground_sync\n"
            "        || h.app.has_pending_work()\n"
            "        || h.state.should_pump_mobile_frame()\n"
            "    {"
        ),
        "ios host_lib needs_frame poll",
    )
    ios_step_with_sync = (
        "    let _: bool = h.state.poll_async_loads();\n"
        "    sync_ios_guest_updater(h);\n"
        "    let Ok(stats) = h.app.step_game_frame(normalize_ios_dt(dt)) else {\n"
        "        return 0;\n"
        "    };"
    )
    ios_step_legacy = (
        "    let Ok(stats) = h.app.step_game_frame(normalize_ios_dt(dt)) else {\n"
        "        return 0;\n"
        "    };"
    )
    has_ios_guest_sync = ios_step_with_sync in host_lib_rs
    ios_step_anchor = ios_step_with_sync if has_ios_guest_sync else ios_step_legacy
    if not has_ios_guest_sync and "h.state.poll_async_loads()" in host_lib_rs:
        host_lib_rs = host_lib_rs.replace("    let _: bool = h.state.poll_async_loads();\n", "")
    ios_sync_before_step = "    sync_ios_guest_updater(h);\n" if has_ios_guest_sync else ""
    ios_sync_after_fg = "        sync_ios_guest_updater(h);\n" if has_ios_guest_sync else ""
    host_lib_rs = replace_exact(
        host_lib_rs,
        ios_step_anchor,
        (
            "    let mut att_buf: [u8; 4096] = [0u8; 4096];\n"
            "    let att_len: i32 = unsafe { euv_agent_ios_take_picked_attachment_path(att_buf.as_mut_ptr(), att_buf.len()) };\n"
            "    if att_len > 0 {\n"
            "        if let Ok(path_str) = std::str::from_utf8(&att_buf[..(att_len as usize).min(att_buf.len())]) {\n"
            "            if h.app.is_guest_hot_swap_active() {\n"
            "                let _: bool = h.app.push_guest_custom_event(AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED, path_str.as_bytes().to_vec());\n"
            "            }\n"
            "            let _: bool = AgentClientState::on_mobile_attachment_picked(&h.state, path_str);\n"
            "        }\n"
            "    }\n"
            "    let mut qr_buf: [u8; 4096] = [0u8; 4096];\n"
            "    let qr_len: i32 = unsafe { euv_agent_ios_take_scanned_qr_uri(qr_buf.as_mut_ptr(), qr_buf.len()) };\n"
            "    if qr_len > 0 {\n"
            "        if let Ok(qr_str) = std::str::from_utf8(&qr_buf[..(qr_len as usize).min(qr_buf.len())]) {\n"
            "            if h.app.is_guest_hot_swap_active() {\n"
            "                let _: bool = h.app.push_guest_custom_event(AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED, qr_str.as_bytes().to_vec());\n"
            "            }\n"
            "            let _: bool = h.state.on_qr_code_scanned(qr_str);\n"
            "        }\n"
            "    }\n"
            "    let deferred_fg_sync: bool = h.pending_foreground_sync;\n"
            "    h.pending_foreground_sync = false;\n"
            "    if !deferred_fg_sync {\n"
            "        let _: bool = h.state.poll_mobile_runtime();\n"
            "    }\n"
            f"{ios_sync_before_step}"
            "    let Ok(stats) = h.app.step_game_frame(normalize_ios_dt(dt)) else {\n"
            "        return 0;\n"
            "    };\n"
            "    if deferred_fg_sync && AgentClientState::on_mobile_foreground_resume(&h.state) {\n"
            f"{ios_sync_after_fg}"
            "        euv::Context::notify_frame_needed();\n"
            "    }"
        ),
        "ios host_lib step frame runtime poll",
    )
    for forbidden in ("euv_example", "euv_showcase", "ShowcaseState", "poll_async_loads"):
        if forbidden in host_lib_rs:
            raise RuntimeError(f"Unpatched showcase symbol {forbidden!r} remained in generated iOS host lib.rs")

    main_m = replace_exact(
        main_m_tmpl,
        "#import <UIKit/UIKit.h>",
        (
            "#import <AVFoundation/AVFoundation.h>\n"
            "#import <Security/Security.h>\n"
            "#import <Speech/Speech.h>\n"
            "#import <UIKit/UIKit.h>\n"
            "#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>\n"
            "static void euv_agent_ios_prepare_persistent_storage(void);\n"
            "static void euv_agent_ios_sync_config_to_keychain(void);\n"
            "int32_t euv_agent_ios_request_attachment_picker(void);\n"
            "int32_t euv_agent_ios_take_picked_attachment_path(char *out_buf, size_t out_cap);\n"
            "int32_t euv_agent_ios_share_text_or_file(const char *title, const char *content, const char *file_path);\n"
            "void euv_agent_ios_configure_audio_session(void);\n"
            "int32_t euv_agent_ios_get_audio_output_route(char *out_buf, size_t out_cap);\n"
            "int32_t euv_agent_ios_set_audio_output_route(const char *route_utf8);\n"
            "int32_t euv_agent_ios_tts_speak(const char *text_utf8, const char *voice_utf8, float rate);\n"
            "void euv_agent_ios_tts_stop(void);\n"
            "int32_t euv_agent_ios_tts_is_speaking(void);\n"
            "int32_t euv_agent_ios_audio_play_file(const char *path_utf8);\n"
            "int32_t euv_agent_ios_mic_record_start(const char *wav_path_utf8);\n"
            "int32_t euv_agent_ios_mic_record_stop(void);\n"
            "int32_t euv_agent_ios_mic_pcm_start(void);\n"
            "int32_t euv_agent_ios_mic_pcm_read(int16_t *out_samples, size_t max_samples);\n"
            "void euv_agent_ios_mic_pcm_stop(void);\n"
            "int32_t euv_agent_ios_stt_transcribe_file(const char *wav_path_utf8, const char *lang_utf8, char *out_buf, size_t out_cap);\n"
            "int32_t euv_agent_ios_launch_qr_scanner(void);\n"
            "int32_t euv_agent_ios_take_scanned_qr_uri(char *out_buf, size_t out_cap);"
        ),
        "ios main.m AVFoundation and UTType imports",
    )
    main_m = replace_exact(
        main_m,
        '@"Euv Studio"',
        f'@"{APP_DISPLAY_NAME}"',
        "ios main.m fallback notification title",
    )
    main_m = replace_exact(
        main_m,
        "void euv_ios_request_frame_wakeup(void) {",
        (
            "static NSLock *gEuvIosPickedAttachmentLock = nil;\n"
            "static NSString *gEuvIosPickedAttachmentPath = nil;\n\n"
            "@interface EuvAttachmentPickerDelegate : NSObject <UIDocumentPickerDelegate>\n"
            "@end\n\n"
            "static EuvAttachmentPickerDelegate *gEuvIosActivePickerDelegate = nil;\n\n"
            "static UIViewController *euv_ios_top_presenter(void) {\n"
            "    UIViewController *vc = gEuvActiveViewController;\n"
            "    while (vc && vc.presentedViewController && !vc.presentedViewController.isBeingDismissed) {\n"
            "        vc = vc.presentedViewController;\n"
            "    }\n"
            "    return vc;\n"
            "}\n\n"
            "static void euv_ios_store_picked_attachment_path(NSString *path) {\n"
            "    static dispatch_once_t onceToken;\n"
            "    dispatch_once(&onceToken, ^{ gEuvIosPickedAttachmentLock = [[NSLock alloc] init]; });\n"
            "    [gEuvIosPickedAttachmentLock lock];\n"
            "    gEuvIosPickedAttachmentPath = [path copy];\n"
            "    [gEuvIosPickedAttachmentLock unlock];\n"
            "}\n\n"
            "void euv_ios_request_frame_wakeup(void);\n\n"
            "@implementation EuvAttachmentPickerDelegate\n"
            "- (void)documentPicker:(UIDocumentPickerViewController *)controller didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {\n"
            "    (void)controller;\n"
            "    NSURL *picked = urls.firstObject;\n"
            "    if (picked) {\n"
            "        NSFileManager *fm = [NSFileManager defaultManager];\n"
            "        NSArray<NSURL *> *docs = [fm URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask];\n"
            "        NSURL *docsDir = docs.firstObject;\n"
            '        NSURL *attachDir = [[docsDir URLByAppendingPathComponent:@"EuvAgent" isDirectory:YES] URLByAppendingPathComponent:@"attachments" isDirectory:YES];\n'
            "        [fm createDirectoryAtURL:attachDir withIntermediateDirectories:YES attributes:nil error:nil];\n"
            '        NSString *rawName = picked.lastPathComponent.length > 0 ? picked.lastPathComponent : @"attachment.bin";\n'
            '        NSCharacterSet *allowed = [NSCharacterSet characterSetWithCharactersInString:@"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-"];\n'
            '        NSString *safeName = [[rawName componentsSeparatedByCharactersInSet:[allowed invertedSet]] componentsJoinedByString:@"_"];\n'
            '        if (safeName.length == 0 || [safeName isEqualToString:@"."] || [safeName isEqualToString:@".."]) {\n'
            '            safeName = @"attachment.bin";\n'
            "        }\n"
            '        NSString *destName = [NSString stringWithFormat:@"%lld-%@", (long long)([[NSDate date] timeIntervalSince1970] * 1000.0), safeName];\n'
            "        NSURL *destUrl = [attachDir URLByAppendingPathComponent:destName];\n"
            "        NSError *copyErr = nil;\n"
            "        BOOL copied = [fm copyItemAtURL:picked toURL:destUrl error:&copyErr];\n"
            "        NSString *finalPath = copied ? destUrl.path : picked.path;\n"
            "        if (finalPath.length > 0) {\n"
            "            euv_ios_store_picked_attachment_path(finalPath);\n"
            "            euv_ios_request_frame_wakeup();\n"
            "        }\n"
            "    }\n"
            "    gEuvIosActivePickerDelegate = nil;\n"
            "}\n"
            "- (void)documentPickerWasCancelled:(UIDocumentPickerViewController *)controller {\n"
            "    (void)controller;\n"
            "    gEuvIosActivePickerDelegate = nil;\n"
            "}\n"
            "@end\n\n"
            "int32_t euv_agent_ios_request_attachment_picker(void) {\n"
            "    dispatch_block_t presentBlock = ^{\n"
            "        UIViewController *presenter = euv_ios_top_presenter();\n"
            "        if (!presenter) {\n"
            "            return;\n"
            "        }\n"
            "        NSArray<UTType *> *types = @[UTTypeItem];\n"
            "        UIDocumentPickerViewController *picker = [[UIDocumentPickerViewController alloc] initForOpeningContentTypes:types asCopy:YES];\n"
            "        picker.allowsMultipleSelection = NO;\n"
            "        EuvAttachmentPickerDelegate *delegate = [[EuvAttachmentPickerDelegate alloc] init];\n"
            "        gEuvIosActivePickerDelegate = delegate;\n"
            "        picker.delegate = delegate;\n"
            "        [presenter presentViewController:picker animated:YES completion:nil];\n"
            "    };\n"
            "    if ([NSThread isMainThread]) {\n"
            "        presentBlock();\n"
            "    } else {\n"
            "        dispatch_async(dispatch_get_main_queue(), presentBlock);\n"
            "    }\n"
            "    return 1;\n"
            "}\n\n"
            "int32_t euv_agent_ios_take_picked_attachment_path(char *out_buf, size_t out_cap) {\n"
            "    static dispatch_once_t onceToken;\n"
            "    dispatch_once(&onceToken, ^{ gEuvIosPickedAttachmentLock = [[NSLock alloc] init]; });\n"
            "    NSString *taken = nil;\n"
            "    [gEuvIosPickedAttachmentLock lock];\n"
            "    taken = gEuvIosPickedAttachmentPath;\n"
            "    gEuvIosPickedAttachmentPath = nil;\n"
            "    [gEuvIosPickedAttachmentLock unlock];\n"
            "    if (taken.length == 0) {\n"
            "        if (out_buf && out_cap > 0) {\n"
            "            out_buf[0] = '\\0';\n"
            "        }\n"
            "        return 0;\n"
            "    }\n"
            "    const char *utf8 = [taken UTF8String];\n"
            "    if (!utf8) {\n"
            "        return 0;\n"
            "    }\n"
            "    size_t len = strlen(utf8);\n"
            "    if (out_buf && out_cap > 0) {\n"
            "        size_t copyLen = len < (out_cap - 1) ? len : (out_cap - 1);\n"
            "        memcpy(out_buf, utf8, copyLen);\n"
            "        out_buf[copyLen] = '\\0';\n"
            "        return (int32_t)copyLen;\n"
            "    }\n"
            "    return (int32_t)len;\n"
            "}\n\n"
            "static NSLock *gEuvIosQrLock = nil;\n"
            "static NSString *gEuvIosScannedQrUri = nil;\n\n"
            "static void euv_ios_store_scanned_qr(NSString *value) {\n"
            "    static dispatch_once_t onceToken;\n"
            "    dispatch_once(&onceToken, ^{ gEuvIosQrLock = [[NSLock alloc] init]; });\n"
            "    [gEuvIosQrLock lock];\n"
            "    gEuvIosScannedQrUri = value;\n"
            "    [gEuvIosQrLock unlock];\n"
            "}\n\n"
            "static void euv_ios_show_manual_qr_alert(UIViewController *presenter) {\n"
            "    if (!presenter) { return; }\n"
            '    UIAlertController *alert = [UIAlertController alertControllerWithTitle:@"Pair With Device"\n'
            '                                                                   message:@"Paste euv-pair:// URI from Device Settings."\n'
            "                                                            preferredStyle:UIAlertControllerStyleAlert];\n"
            '    [alert addTextFieldWithConfigurationHandler:^(UITextField *tf) { tf.placeholder = @"euv-pair://v1?..."; }];\n'
            '    [alert addAction:[UIAlertAction actionWithTitle:@"Cancel" style:UIAlertActionStyleCancel handler:nil]];\n'
            '    [alert addAction:[UIAlertAction actionWithTitle:@"Pair" style:UIAlertActionStyleDefault handler:^(UIAlertAction *a) {\n'
            "        NSString *raw = alert.textFields.firstObject.text;\n"
            "        if (raw.length > 0) {\n"
            "            euv_ios_store_scanned_qr([raw stringByTrimmingCharactersInSet:[NSCharacterSet whitespaceAndNewlineCharacterSet]]);\n"
            "        }\n"
            "    }]];\n"
            "    [presenter presentViewController:alert animated:YES completion:nil];\n"
            "}\n\n"
            "@interface EuvIosQrScannerVC : UIViewController <AVCaptureMetadataOutputObjectsDelegate>\n"
            "@property (nonatomic, strong) AVCaptureSession *captureSession;\n"
            "@property (nonatomic, strong) AVCaptureVideoPreviewLayer *previewLayer;\n"
            "@property (nonatomic, assign) BOOL didScan;\n"
            "@end\n\n"
            "@implementation EuvIosQrScannerVC\n"
            "- (void)viewDidLoad {\n"
            "    [super viewDidLoad];\n"
            "    self.view.backgroundColor = [UIColor blackColor];\n"
            "    AVCaptureDevice *device = [AVCaptureDevice defaultDeviceWithMediaType:AVMediaTypeVideo];\n"
            "    NSError *err = nil;\n"
            "    AVCaptureDeviceInput *input = device ? [AVCaptureDeviceInput deviceInputWithDevice:device error:&err] : nil;\n"
            "    if (input) {\n"
            "        self.captureSession = [[AVCaptureSession alloc] init];\n"
            "        if ([self.captureSession canAddInput:input]) { [self.captureSession addInput:input]; }\n"
            "        AVCaptureMetadataOutput *output = [[AVCaptureMetadataOutput alloc] init];\n"
            "        if ([self.captureSession canAddOutput:output]) {\n"
            "            [self.captureSession addOutput:output];\n"
            "            [output setMetadataObjectsDelegate:self queue:dispatch_get_main_queue()];\n"
            "            if ([output.availableMetadataObjectTypes containsObject:AVMetadataObjectTypeQRCode]) {\n"
            "                output.metadataObjectTypes = @[AVMetadataObjectTypeQRCode];\n"
            "            }\n"
            "        }\n"
            "        self.previewLayer = [AVCaptureVideoPreviewLayer layerWithSession:self.captureSession];\n"
            "        self.previewLayer.videoGravity = AVLayerVideoGravityResizeAspectFill;\n"
            "        self.previewLayer.frame = self.view.layer.bounds;\n"
            "        [self.view.layer addSublayer:self.previewLayer];\n"
            "        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{\n"
            "            [self.captureSession startRunning];\n"
            "        });\n"
            "    }\n"
            "    UIButton *manualBtn = [UIButton buttonWithType:UIButtonTypeSystem];\n"
            '    [manualBtn setTitle:@"Manual Input" forState:UIControlStateNormal];\n'
            "    manualBtn.backgroundColor = [[UIColor blackColor] colorWithAlphaComponent:0.65];\n"
            "    [manualBtn setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];\n"
            "    manualBtn.layer.cornerRadius = 8.0;\n"
            "    manualBtn.frame = CGRectMake(20, 56, 132, 36);\n"
            "    [manualBtn addTarget:self action:@selector(onManualTap) forControlEvents:UIControlEventTouchUpInside];\n"
            "    [self.view addSubview:manualBtn];\n"
            "    UIButton *closeBtn = [UIButton buttonWithType:UIButtonTypeSystem];\n"
            '    [closeBtn setTitle:@"Close" forState:UIControlStateNormal];\n'
            "    closeBtn.backgroundColor = [[UIColor blackColor] colorWithAlphaComponent:0.65];\n"
            "    [closeBtn setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];\n"
            "    closeBtn.layer.cornerRadius = 8.0;\n"
            "    closeBtn.frame = CGRectMake(self.view.bounds.size.width - 104, 56, 84, 36);\n"
            "    closeBtn.autoresizingMask = UIViewAutoresizingFlexibleLeftMargin;\n"
            "    [closeBtn addTarget:self action:@selector(onCloseTap) forControlEvents:UIControlEventTouchUpInside];\n"
            "    [self.view addSubview:closeBtn];\n"
            "}\n"
            "- (void)viewDidLayoutSubviews {\n"
            "    [super viewDidLayoutSubviews];\n"
            "    self.previewLayer.frame = self.view.layer.bounds;\n"
            "}\n"
            "- (void)stopSession {\n"
            "    if (self.captureSession.isRunning) { [self.captureSession stopRunning]; }\n"
            "}\n"
            "- (void)onCloseTap {\n"
            "    [self stopSession];\n"
            "    [self dismissViewControllerAnimated:YES completion:nil];\n"
            "}\n"
            "- (void)onManualTap {\n"
            "    [self stopSession];\n"
            "    UIViewController *parent = self.presentingViewController;\n"
            "    [self dismissViewControllerAnimated:YES completion:^{\n"
            "        euv_ios_show_manual_qr_alert(parent);\n"
            "    }];\n"
            "}\n"
            "- (void)captureOutput:(AVCaptureOutput *)out didOutputMetadataObjects:(NSArray<__kindof AVMetadataObject *> *)objects fromConnection:(AVCaptureConnection *)conn {\n"
            "    if (self.didScan) { return; }\n"
            "    for (AVMetadataObject *obj in objects) {\n"
            "        if ([obj isKindOfClass:[AVMetadataMachineReadableCodeObject class]]) {\n"
            "            NSString *val = ((AVMetadataMachineReadableCodeObject *)obj).stringValue;\n"
            "            if (val.length > 0) {\n"
            "                self.didScan = YES;\n"
            "                [self stopSession];\n"
            "                euv_ios_store_scanned_qr(val);\n"
            "                [self dismissViewControllerAnimated:YES completion:nil];\n"
            "                return;\n"
            "            }\n"
            "        }\n"
            "    }\n"
            "}\n"
            "@end\n\n"
            "int32_t euv_agent_ios_launch_qr_scanner(void) {\n"
            "    dispatch_block_t block = ^{\n"
            "        UIViewController *presenter = euv_ios_top_presenter();\n"
            "        if (!presenter) { return; }\n"
            "        AVCaptureDevice *device = [AVCaptureDevice defaultDeviceWithMediaType:AVMediaTypeVideo];\n"
            "        if (!device) {\n"
            "            euv_ios_show_manual_qr_alert(presenter);\n"
            "            return;\n"
            "        }\n"
            "        AVAuthorizationStatus st = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo];\n"
            "        if (st == AVAuthorizationStatusAuthorized) {\n"
            "            EuvIosQrScannerVC *vc = [[EuvIosQrScannerVC alloc] init];\n"
            "            vc.modalPresentationStyle = UIModalPresentationFullScreen;\n"
            "            [presenter presentViewController:vc animated:YES completion:nil];\n"
            "        } else if (st == AVAuthorizationStatusNotDetermined) {\n"
            "            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo completionHandler:^(BOOL granted) {\n"
            "                dispatch_async(dispatch_get_main_queue(), ^{\n"
            "                    UIViewController *p2 = euv_ios_top_presenter();\n"
            "                    if (!p2) { return; }\n"
            "                    if (granted) {\n"
            "                        EuvIosQrScannerVC *vc = [[EuvIosQrScannerVC alloc] init];\n"
            "                        vc.modalPresentationStyle = UIModalPresentationFullScreen;\n"
            "                        [p2 presentViewController:vc animated:YES completion:nil];\n"
            "                    } else {\n"
            "                        euv_ios_show_manual_qr_alert(p2);\n"
            "                    }\n"
            "                });\n"
            "            }];\n"
            "        } else {\n"
            "            euv_ios_show_manual_qr_alert(presenter);\n"
            "        }\n"
            "    };\n"
            "    if ([NSThread isMainThread]) { block(); } else { dispatch_async(dispatch_get_main_queue(), block); }\n"
            "    return 1;\n"
            "}\n\n"
            "int32_t euv_agent_ios_take_scanned_qr_uri(char *out_buf, size_t out_cap) {\n"
            "    static dispatch_once_t onceToken;\n"
            "    dispatch_once(&onceToken, ^{ gEuvIosQrLock = [[NSLock alloc] init]; });\n"
            "    [gEuvIosQrLock lock];\n"
            "    NSString *taken = gEuvIosScannedQrUri;\n"
            "    gEuvIosScannedQrUri = nil;\n"
            "    [gEuvIosQrLock unlock];\n"
            "    if (taken.length == 0) {\n"
            "        if (out_buf && out_cap > 0) { out_buf[0] = '\\0'; }\n"
            "        return 0;\n"
            "    }\n"
            "    const char *utf8 = [taken UTF8String];\n"
            "    if (!utf8) { return 0; }\n"
            "    size_t len = strlen(utf8);\n"
            "    if (out_buf && out_cap > 0) {\n"
            "        size_t copyLen = len < (out_cap - 1) ? len : (out_cap - 1);\n"
            "        memcpy(out_buf, utf8, copyLen);\n"
            "        out_buf[copyLen] = '\\0';\n"
            "        return (int32_t)copyLen;\n"
            "    }\n"
            "    return (int32_t)len;\n"
            "}\n\n"
            "int32_t euv_agent_ios_share_text_or_file(const char *title, const char *content, const char *file_path) {\n"
            "    @try {\n"
            '        NSString *titleStr = (title && title[0] != \'\\0\') ? [NSString stringWithUTF8String:title] : @"";\n'
            '        NSString *contentStr = (content && content[0] != \'\\0\') ? [NSString stringWithUTF8String:content] : @"";\n'
            '        NSString *pathStr = (file_path && file_path[0] != \'\\0\') ? [NSString stringWithUTF8String:file_path] : @"";\n'
            "        dispatch_block_t shareBlock = ^{\n"
            "            @try {\n"
            "                UIViewController *presenter = euv_ios_top_presenter();\n"
            "                if (!presenter) {\n"
            "                    return;\n"
            "                }\n"
            "                NSMutableArray *items = [NSMutableArray array];\n"
            "                if (pathStr.length > 0 && [[NSFileManager defaultManager] fileExistsAtPath:pathStr]) {\n"
            "                    [items addObject:[NSURL fileURLWithPath:pathStr]];\n"
            "                }\n"
            "                if (contentStr.length > 0) {\n"
            "                    [items addObject:contentStr];\n"
            "                }\n"
            "                if (items.count == 0) {\n"
            "                    return;\n"
            "                }\n"
            "                UIActivityViewController *sheet = [[UIActivityViewController alloc] initWithActivityItems:items applicationActivities:nil];\n"
            "                if (titleStr.length > 0) {\n"
            "                    sheet.title = titleStr;\n"
            "                }\n"
            "                UIPopoverPresentationController *pop = sheet.popoverPresentationController;\n"
            "                if (pop) {\n"
            "                    pop.sourceView = presenter.view;\n"
            "                    pop.sourceRect = CGRectMake(CGRectGetMidX(presenter.view.bounds), CGRectGetMidY(presenter.view.bounds), 1.0, 1.0);\n"
            "                    pop.permittedArrowDirections = 0;\n"
            "                }\n"
            "                [presenter presentViewController:sheet animated:YES completion:nil];\n"
            '            } @catch (NSException *ex) { NSLog(@"euv-ios share exception: %@", ex); }\n'
            "        };\n"
            "        if ([NSThread isMainThread]) {\n"
            "            shareBlock();\n"
            "        } else {\n"
            "            dispatch_async(dispatch_get_main_queue(), shareBlock);\n"
            "        }\n"
            "        return 1;\n"
            '    } @catch (NSException *ex) { NSLog(@"euv-ios share setup exception: %@", ex); return 0; }\n'
            "}\n\n"
            "void euv_agent_ios_configure_audio_session(void) {\n"
            "    static dispatch_once_t audioOnceToken;\n"
            "    dispatch_once(&audioOnceToken, ^{\n"
            "        @try {\n"
            "            AVAudioSession *session = [AVAudioSession sharedInstance];\n"
            "            NSError *err = nil;\n"
            "            AVAudioSessionCategoryOptions opts = AVAudioSessionCategoryOptionMixWithOthers\n"
            "#if defined(__IPHONE_26_0) && __IPHONE_OS_VERSION_MAX_ALLOWED >= __IPHONE_26_0\n"
            "                | AVAudioSessionCategoryOptionAllowBluetoothHFP\n"
            "#else\n"
            "                | AVAudioSessionCategoryOptionAllowBluetooth\n"
            "#endif\n"
            "                | AVAudioSessionCategoryOptionAllowBluetoothA2DP\n"
            "                | AVAudioSessionCategoryOptionDefaultToSpeaker;\n"
            "            [session setCategory:AVAudioSessionCategoryPlayAndRecord withOptions:opts error:&err];\n"
            "            if (err) {\n"
            '                NSLog(@"euv-ios AVAudioSession setCategory warning: %@", err);\n'
            "            }\n"
            "            NSError *modeErr = nil;\n"
            "            [session setMode:AVAudioSessionModeVoiceChat error:&modeErr];\n"
            "            if (modeErr) {\n"
            '                NSLog(@"euv-ios AVAudioSession setMode warning: %@", modeErr);\n'
            "            }\n"
            "            NSError *actErr = nil;\n"
            "            [session setActive:YES error:&actErr];\n"
            "            [[NSNotificationCenter defaultCenter] addObserverForName:AVAudioSessionInterruptionNotification\n"
            "                                                              object:session\n"
            "                                                               queue:[NSOperationQueue mainQueue]\n"
            "                                                          usingBlock:^(NSNotification *note) {\n"
            "                @try {\n"
            "                    NSNumber *typeVal = note.userInfo[AVAudioSessionInterruptionTypeKey];\n"
            "                    if (typeVal && typeVal.unsignedIntegerValue == AVAudioSessionInterruptionTypeEnded) {\n"
            "                        NSError *resumeErr = nil;\n"
            "                        [[AVAudioSession sharedInstance] setActive:YES error:&resumeErr];\n"
            "                    }\n"
            "                    euv_ios_request_frame_wakeup();\n"
            '                } @catch (NSException *ex) { NSLog(@"euv-ios audio interruption handled: %@", ex); }\n'
            "            }];\n"
            "            [[NSNotificationCenter defaultCenter] addObserverForName:AVAudioSessionRouteChangeNotification\n"
            "                                                              object:session\n"
            "                                                               queue:[NSOperationQueue mainQueue]\n"
            "                                                          usingBlock:^(NSNotification *note) {\n"
            "                @try {\n"
            "                    NSNumber *reasonVal = note.userInfo[AVAudioSessionRouteChangeReasonKey];\n"
            "                    if (reasonVal && reasonVal.unsignedIntegerValue == AVAudioSessionRouteChangeReasonNewDeviceAvailable) {\n"
            "                        NSError *clrErr = nil;\n"
            "                        [[AVAudioSession sharedInstance] overrideOutputAudioPort:AVAudioSessionPortOverrideNone error:&clrErr];\n"
            "                    }\n"
            "                    euv_ios_request_frame_wakeup();\n"
            '                } @catch (NSException *ex) { NSLog(@"euv-ios audio route change handled: %@", ex); }\n'
            "            }];\n"
            '        } @catch (NSException *ex) { NSLog(@"euv-ios audio session init exception: %@", ex); }\n'
            "    });\n"
            "}\n\n"
            "int32_t euv_agent_ios_get_audio_output_route(char *out_buf, size_t out_cap) {\n"
            "    euv_agent_ios_configure_audio_session();\n"
            '    const char *route = "speaker";\n'
            "    @try {\n"
            "        AVAudioSessionRouteDescription *desc = [[AVAudioSession sharedInstance] currentRoute];\n"
            "        for (AVAudioSessionPortDescription *port in desc.outputs) {\n"
            "            NSString *pt = port.portType;\n"
            "            if ([pt isEqualToString:AVAudioSessionPortBluetoothA2DP]\n"
            "                || [pt isEqualToString:AVAudioSessionPortBluetoothHFP]\n"
            "                || [pt isEqualToString:AVAudioSessionPortBluetoothLE]) {\n"
            '                route = "bluetooth";\n'
            "                break;\n"
            "            }\n"
            "            if ([pt isEqualToString:AVAudioSessionPortHeadphones]\n"
            "                || [pt isEqualToString:AVAudioSessionPortUSBAudio]\n"
            "                || [pt isEqualToString:AVAudioSessionPortLineOut]) {\n"
            '                route = "headphones";\n'
            "                break;\n"
            "            }\n"
            "            if ([pt isEqualToString:AVAudioSessionPortBuiltInReceiver]) {\n"
            '                route = "earpiece";\n'
            "            }\n"
            "        }\n"
            '    } @catch (NSException *ex) { NSLog(@"euv-ios get_audio_output_route exception: %@", ex); }\n'
            "    size_t len = strlen(route);\n"
            "    if (out_buf && out_cap > 0) {\n"
            "        size_t copyLen = len < (out_cap - 1) ? len : (out_cap - 1);\n"
            "        memcpy(out_buf, route, copyLen);\n"
            "        out_buf[copyLen] = '\\0';\n"
            "        return (int32_t)copyLen;\n"
            "    }\n"
            "    return (int32_t)len;\n"
            "}\n\n"
            "static BOOL euv_agent_ios_has_external_headset_route(AVAudioSession *session) {\n"
            "    AVAudioSessionRouteDescription *desc = [session currentRoute];\n"
            "    for (AVAudioSessionPortDescription *port in desc.outputs) {\n"
            "        NSString *pt = port.portType;\n"
            "        if ([pt isEqualToString:AVAudioSessionPortBluetoothA2DP]\n"
            "            || [pt isEqualToString:AVAudioSessionPortBluetoothHFP]\n"
            "            || [pt isEqualToString:AVAudioSessionPortBluetoothLE]\n"
            "            || [pt isEqualToString:AVAudioSessionPortHeadphones]\n"
            "            || [pt isEqualToString:AVAudioSessionPortUSBAudio]\n"
            "            || [pt isEqualToString:AVAudioSessionPortLineOut]) {\n"
            "            return YES;\n"
            "        }\n"
            "    }\n"
            "    return NO;\n"
            "}\n\n"
            "int32_t euv_agent_ios_set_audio_output_route(const char *route_utf8) {\n"
            "    euv_agent_ios_configure_audio_session();\n"
            "    @try {\n"
            "        AVAudioSession *session = [AVAudioSession sharedInstance];\n"
            '        NSString *r = (route_utf8 && route_utf8[0] != \'\\0\') ? [[NSString stringWithUTF8String:route_utf8] lowercaseString] : @"auto";\n'
            "        NSError *err = nil;\n"
            '        if ([r isEqualToString:@"speaker"]) {\n'
            "            if (!euv_agent_ios_has_external_headset_route(session)) {\n"
            "                [session overrideOutputAudioPort:AVAudioSessionPortOverrideSpeaker error:&err];\n"
            "            } else {\n"
            "                [session overrideOutputAudioPort:AVAudioSessionPortOverrideNone error:&err];\n"
            "            }\n"
            "        } else {\n"
            "            [session overrideOutputAudioPort:AVAudioSessionPortOverrideNone error:&err];\n"
            "        }\n"
            "        euv_ios_request_frame_wakeup();\n"
            "        return err == nil ? 1 : 0;\n"
            '    } @catch (NSException *ex) { NSLog(@"euv-ios set_audio_output_route exception: %@", ex); return 0; }\n'
            "}\n\n"
            "static AVSpeechSynthesizer *gEuvIosTtsSynth = nil;\n"
            "static AVAudioPlayer *gEuvIosAudioPlayer = nil;\n"
            "static AVAudioRecorder *gEuvIosMicRecorder = nil;\n"
            "static NSObject *gEuvIosVoiceLock = nil;\n\n"
            "static NSObject *euv_agent_ios_voice_lock(void) {\n"
            "    static dispatch_once_t onceTok;\n"
            "    dispatch_once(&onceTok, ^{\n"
            "        gEuvIosVoiceLock = [[NSObject alloc] init];\n"
            "    });\n"
            "    return gEuvIosVoiceLock;\n"
            "}\n\n"
            "static BOOL euv_agent_ios_has_cjk(NSString *text) {\n"
            "    NSUInteger len = text.length;\n"
            "    for (NSUInteger i = 0; i < len; i++) {\n"
            "        unichar ch = [text characterAtIndex:i];\n"
            "        if ((ch >= 0x4E00 && ch <= 0x9FFF) || (ch >= 0x3400 && ch <= 0x4DBF)) {\n"
            "            return YES;\n"
            "        }\n"
            "    }\n"
            "    return NO;\n"
            "}\n\n"
            "void euv_agent_ios_tts_stop(void) {\n"
            "    @synchronized (euv_agent_ios_voice_lock()) {\n"
            "        @try {\n"
            "            if (gEuvIosTtsSynth && gEuvIosTtsSynth.isSpeaking) {\n"
            "                [gEuvIosTtsSynth stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];\n"
            "            }\n"
            "            if (gEuvIosAudioPlayer) {\n"
            "                if (gEuvIosAudioPlayer.isPlaying) {\n"
            "                    [gEuvIosAudioPlayer stop];\n"
            "                }\n"
            "                gEuvIosAudioPlayer = nil;\n"
            "            }\n"
            '        } @catch (NSException *ex) { NSLog(@"euv-ios tts_stop exception: %@", ex); }\n'
            "    }\n"
            "    euv_ios_request_frame_wakeup();\n"
            "}\n\n"
            "int32_t euv_agent_ios_tts_is_speaking(void) {\n"
            "    @synchronized (euv_agent_ios_voice_lock()) {\n"
            "        BOOL synthActive = gEuvIosTtsSynth != nil && (gEuvIosTtsSynth.isSpeaking || gEuvIosTtsSynth.isPaused);\n"
            "        BOOL playerActive = gEuvIosAudioPlayer != nil && gEuvIosAudioPlayer.isPlaying;\n"
            "        return (synthActive || playerActive) ? 1 : 0;\n"
            "    }\n"
            "}\n\n"
            "int32_t euv_agent_ios_tts_speak(const char *text_utf8, const char *voice_utf8, float rate) {\n"
            "    if (!text_utf8 || text_utf8[0] == '\\0') {\n"
            "        return 0;\n"
            "    }\n"
            "    euv_agent_ios_configure_audio_session();\n"
            "    @synchronized (euv_agent_ios_voice_lock()) {\n"
            "        @try {\n"
            "            NSString *text = [NSString stringWithUTF8String:text_utf8];\n"
            "            if (text.length == 0) {\n"
            "                return 0;\n"
            "            }\n"
            "            __block int32_t spokeOk = 0;\n"
            "            dispatch_block_t speakBlock = ^{\n"
            "                if (!gEuvIosTtsSynth) {\n"
            "                    gEuvIosTtsSynth = [[AVSpeechSynthesizer alloc] init];\n"
            "                }\n"
            "                if (gEuvIosTtsSynth.isSpeaking) {\n"
            "                    [gEuvIosTtsSynth stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];\n"
            "                }\n"
            "                if (gEuvIosAudioPlayer) {\n"
            "                    [gEuvIosAudioPlayer stop];\n"
            "                    gEuvIosAudioPlayer = nil;\n"
            "                }\n"
            "                AVSpeechUtterance *utt = [AVSpeechUtterance speechUtteranceWithString:text];\n"
            "                float clampedMult = rate < 0.5f ? 0.5f : (rate > 2.0f ? 2.0f : rate);\n"
            "                float mappedRate = AVSpeechUtteranceDefaultSpeechRate * clampedMult;\n"
            "                if (mappedRate < AVSpeechUtteranceMinimumSpeechRate) { mappedRate = AVSpeechUtteranceMinimumSpeechRate; }\n"
            "                if (mappedRate > AVSpeechUtteranceMaximumSpeechRate) { mappedRate = AVSpeechUtteranceMaximumSpeechRate; }\n"
            "                utt.rate = mappedRate;\n"
            "                AVSpeechSynthesisVoice *chosenVoice = nil;\n"
            "                NSString *vStr = (voice_utf8 && voice_utf8[0] != '\\0') ? [NSString stringWithUTF8String:voice_utf8] : @\"\";\n"
            "                NSString *lowerV = [vStr lowercaseString];\n"
            "                float pitchMult = 1.0f;\n"
            "                NSUInteger preferredSlot = 0;\n"
            '                if ([lowerV containsString:@"breeze2"]) { pitchMult = 1.08f; preferredSlot = 1; }\n'
            '                else if ([lowerV containsString:@"kokoro"]) { pitchMult = 1.02f; preferredSlot = 2; }\n'
            '                else if ([lowerV containsString:@"huayan"] || [lowerV containsString:@"piper-zh"]) { pitchMult = 1.12f; preferredSlot = 3; }\n'
            '                else if ([lowerV containsString:@"matcha"]) { pitchMult = 0.92f; preferredSlot = 4; }\n'
            '                else if ([lowerV containsString:@"lessac"] || [lowerV containsString:@"piper-en"]) { pitchMult = 0.96f; preferredSlot = 5; }\n'
            '                else if (lowerV.length > 0 && ![lowerV isEqualToString:@"auto"] && ![lowerV containsString:@"system-native"]) {\n'
            "                    NSUInteger h = [lowerV hash];\n"
            "                    preferredSlot = h;\n"
            "                    pitchMult = 0.90f + ((float)(h % 5) * 0.05f);\n"
            "                }\n"
            "                utt.pitchMultiplier = pitchMult;\n"
            "                if (vStr.length > 0) {\n"
            "                    chosenVoice = [AVSpeechSynthesisVoice voiceWithIdentifier:vStr];\n"
            "                    if (!chosenVoice) {\n"
            "                        chosenVoice = [AVSpeechSynthesisVoice voiceWithLanguage:vStr];\n"
            "                    }\n"
            "                }\n"
            "                if (!chosenVoice) {\n"
            '                    NSString *langPrefix = euv_agent_ios_has_cjk(text) ? @"zh" : @"en";\n'
            '                    if ([lowerV containsString:@"zh-tw"] || [lowerV containsString:@"breeze2"]) { langPrefix = @"zh-TW"; }\n'
            '                    else if ([lowerV containsString:@"zh_cn"] || [lowerV containsString:@"zh-cn"]) { langPrefix = @"zh-CN"; }\n'
            '                    else if ([lowerV containsString:@"en_us"] || [lowerV containsString:@"en-us"]) { langPrefix = @"en-US"; }\n'
            '                    else if ([lowerV containsString:@"ja"]) { langPrefix = @"ja"; }\n'
            "                    NSMutableArray<AVSpeechSynthesisVoice *> *candidates = [NSMutableArray array];\n"
            "                    for (AVSpeechSynthesisVoice *v in [AVSpeechSynthesisVoice speechVoices]) {\n"
            "                        if ([v.language.lowercaseString hasPrefix:langPrefix.lowercaseString]) {\n"
            "                            [candidates addObject:v];\n"
            "                        }\n"
            "                    }\n"
            '                    if (candidates.count == 0 && [langPrefix hasPrefix:@"zh"]) {\n'
            "                        for (AVSpeechSynthesisVoice *v in [AVSpeechSynthesisVoice speechVoices]) {\n"
            '                            if ([v.language.lowercaseString hasPrefix:@"zh"]) { [candidates addObject:v]; }\n'
            "                        }\n"
            "                    }\n"
            "                    if (candidates.count > 0) {\n"
            "                        [candidates sortUsingComparator:^NSComparisonResult(AVSpeechSynthesisVoice *a, AVSpeechSynthesisVoice *b) {\n"
            "                            if (a.quality != b.quality) { return a.quality > b.quality ? NSOrderedAscending : NSOrderedDescending; }\n"
            "                            return [a.identifier compare:b.identifier];\n"
            "                        }];\n"
            "                        chosenVoice = candidates[preferredSlot % candidates.count];\n"
            "                    } else {\n"
            '                        NSString *fallbackLang = euv_agent_ios_has_cjk(text) ? @"zh-CN" : @"en-US";\n'
            "                        chosenVoice = [AVSpeechSynthesisVoice voiceWithLanguage:fallbackLang];\n"
            "                    }\n"
            "                }\n"
            "                if (chosenVoice) {\n"
            "                    utt.voice = chosenVoice;\n"
            "                }\n"
            "                [gEuvIosTtsSynth speakUtterance:utt];\n"
            '                NSLog(@"euv-ios TTS speak started (chars=%lu, rate=%.2f)", (unsigned long)text.length, mappedRate);\n'
            "                spokeOk = 1;\n"
            "            };\n"
            "            if ([NSThread isMainThread]) {\n"
            "                speakBlock();\n"
            "            } else {\n"
            "                dispatch_sync(dispatch_get_main_queue(), speakBlock);\n"
            "            }\n"
            "            euv_ios_request_frame_wakeup();\n"
            "            return spokeOk;\n"
            '        } @catch (NSException *ex) { NSLog(@"euv-ios tts_speak exception: %@", ex); return 0; }\n'
            "    }\n"
            "}\n\n"
            "int32_t euv_agent_ios_audio_play_file(const char *path_utf8) {\n"
            "    if (!path_utf8 || path_utf8[0] == '\\0') {\n"
            "        return 0;\n"
            "    }\n"
            "    euv_agent_ios_configure_audio_session();\n"
            "    @synchronized (euv_agent_ios_voice_lock()) {\n"
            "        @try {\n"
            "            NSString *path = [NSString stringWithUTF8String:path_utf8];\n"
            "            if (path.length == 0 || ![[NSFileManager defaultManager] fileExistsAtPath:path]) {\n"
            "                return 0;\n"
            "            }\n"
            "            if (gEuvIosTtsSynth && gEuvIosTtsSynth.isSpeaking) {\n"
            "                [gEuvIosTtsSynth stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];\n"
            "            }\n"
            "            if (gEuvIosAudioPlayer) {\n"
            "                [gEuvIosAudioPlayer stop];\n"
            "                gEuvIosAudioPlayer = nil;\n"
            "            }\n"
            "            NSError *err = nil;\n"
            "            NSURL *url = [NSURL fileURLWithPath:path];\n"
            "            AVAudioPlayer *player = [[AVAudioPlayer alloc] initWithContentsOfURL:url error:&err];\n"
            "            if (!player || err) {\n"
            '                NSLog(@"euv-ios AVAudioPlayer init error: %@", err);\n'
            "                return 0;\n"
            "            }\n"
            "            [player prepareToPlay];\n"
            "            BOOL started = [player play];\n"
            "            if (!started) {\n"
            "                return 0;\n"
            "            }\n"
            "            gEuvIosAudioPlayer = player;\n"
            '            NSLog(@"euv-ios AVAudioPlayer started (%@)", path);\n'
            "            euv_ios_request_frame_wakeup();\n"
            "            return 1;\n"
            '        } @catch (NSException *ex) { NSLog(@"euv-ios audio_play_file exception: %@", ex); return 0; }\n'
            "    }\n"
            "}\n\n"
            "int32_t euv_agent_ios_mic_record_start(const char *wav_path_utf8) {\n"
            "    if (!wav_path_utf8 || wav_path_utf8[0] == '\\0') {\n"
            "        return 0;\n"
            "    }\n"
            "    euv_agent_ios_configure_audio_session();\n"
            "    euv_agent_ios_tts_stop();\n"
            "    @try {\n"
            "        AVAudioSession *sess = [AVAudioSession sharedInstance];\n"
            "        if (sess.recordPermission == AVAudioSessionRecordPermissionUndetermined) {\n"
            "            if ([NSThread isMainThread]) {\n"
            "                [sess requestRecordPermission:^(BOOL granted) {\n"
            "                    (void)granted;\n"
            "                    euv_ios_request_frame_wakeup();\n"
            "                }];\n"
            "                return 0;\n"
            "            }\n"
            "            dispatch_semaphore_t permSem = dispatch_semaphore_create(0);\n"
            "            [sess requestRecordPermission:^(BOOL granted) {\n"
            "                (void)granted;\n"
            "                dispatch_semaphore_signal(permSem);\n"
            "            }];\n"
            "            dispatch_semaphore_wait(permSem, dispatch_time(DISPATCH_TIME_NOW, (int64_t)(8 * NSEC_PER_SEC)));\n"
            "        }\n"
            "        if (sess.recordPermission == AVAudioSessionRecordPermissionDenied) {\n"
            "            return 0;\n"
            "        }\n"
            "    } @catch (NSException *ignored) {}\n"
            "    @synchronized (euv_agent_ios_voice_lock()) {\n"
            "        @try {\n"
            "            if (gEuvIosMicRecorder && gEuvIosMicRecorder.isRecording) {\n"
            "                [gEuvIosMicRecorder stop];\n"
            "                gEuvIosMicRecorder = nil;\n"
            "            }\n"
            "            NSString *path = [NSString stringWithUTF8String:wav_path_utf8];\n"
            "            NSURL *url = [NSURL fileURLWithPath:path];\n"
            "            NSDictionary *settings = @{\n"
            "                AVFormatIDKey: @(kAudioFormatLinearPCM),\n"
            "                AVSampleRateKey: @16000.0,\n"
            "                AVNumberOfChannelsKey: @1,\n"
            "                AVLinearPCMBitDepthKey: @16,\n"
            "                AVLinearPCMIsBigEndianKey: @NO,\n"
            "                AVLinearPCMIsFloatKey: @NO,\n"
            "            };\n"
            "            NSError *err = nil;\n"
            "            AVAudioRecorder *rec = [[AVAudioRecorder alloc] initWithURL:url settings:settings error:&err];\n"
            "            if (!rec || err) {\n"
            '                NSLog(@"euv-ios AVAudioRecorder init error: %@", err);\n'
            "                return 0;\n"
            "            }\n"
            "            [rec prepareToRecord];\n"
            "            BOOL started = [rec record];\n"
            "            if (!started) {\n"
            "                return 0;\n"
            "            }\n"
            "            gEuvIosMicRecorder = rec;\n"
            '            NSLog(@"euv-ios AVAudioRecorder started (%@)", path);\n'
            "            return 1;\n"
            '        } @catch (NSException *ex) { NSLog(@"euv-ios mic_record_start exception: %@", ex); return 0; }\n'
            "    }\n"
            "}\n\n"
            "int32_t euv_agent_ios_mic_record_stop(void) {\n"
            "    @synchronized (euv_agent_ios_voice_lock()) {\n"
            "        @try {\n"
            "            if (gEuvIosMicRecorder) {\n"
            "                [gEuvIosMicRecorder stop];\n"
            "                gEuvIosMicRecorder = nil;\n"
            '                NSLog(@"euv-ios AVAudioRecorder stopped");\n'
            "                return 1;\n"
            "            }\n"
            '        } @catch (NSException *ex) { NSLog(@"euv-ios mic_record_stop exception: %@", ex); }\n'
            "        return 0;\n"
            "    }\n"
            "}\n\n"
            "static void euv_agent_ios_copy_cstr(NSString *str, char *out_buf, size_t out_cap) {\n"
            "    if (!out_buf || out_cap == 0) { return; }\n"
            '    const char *utf8 = str ? [str UTF8String] : "";\n'
            '    if (!utf8) { utf8 = ""; }\n'
            "    size_t len = strlen(utf8);\n"
            "    size_t copyLen = len < (out_cap - 1) ? len : (out_cap - 1);\n"
            "    memcpy(out_buf, utf8, copyLen);\n"
            "    out_buf[copyLen] = '\\0';\n"
            "}\n\n"
            "static AVAudioEngine *gEuvIosLivePcmEngine = nil;\n"
            "static NSMutableData *gEuvIosLivePcmRing = nil;\n"
            "static NSCondition *gEuvIosLivePcmCond = nil;\n"
            "static BOOL gEuvIosLivePcmActive = NO;\n\n"
            "static NSCondition *euv_agent_ios_pcm_cond(void) {\n"
            "    static dispatch_once_t pcmOnceTok;\n"
            "    dispatch_once(&pcmOnceTok, ^{\n"
            "        gEuvIosLivePcmCond = [[NSCondition alloc] init];\n"
            "        gEuvIosLivePcmRing = [NSMutableData dataWithCapacity:32768];\n"
            "    });\n"
            "    return gEuvIosLivePcmCond;\n"
            "}\n\n"
            "void euv_agent_ios_mic_pcm_stop(void) {\n"
            "    NSCondition *cond = euv_agent_ios_pcm_cond();\n"
            "    [cond lock];\n"
            "    gEuvIosLivePcmActive = NO;\n"
            "    AVAudioEngine *eng = gEuvIosLivePcmEngine;\n"
            "    gEuvIosLivePcmEngine = nil;\n"
            "    [gEuvIosLivePcmRing setLength:0];\n"
            "    [cond broadcast];\n"
            "    [cond unlock];\n"
            "    if (eng) {\n"
            "        @try {\n"
            "            [[eng inputNode] removeTapOnBus:0];\n"
            "            [eng stop];\n"
            "        } @catch (NSException *ignored) {}\n"
            "    }\n"
            "}\n\n"
            "int32_t euv_agent_ios_mic_pcm_start(void) {\n"
            "    euv_agent_ios_configure_audio_session();\n"
            "    @try {\n"
            "        AVAudioSession *sess = [AVAudioSession sharedInstance];\n"
            "        if (sess.recordPermission == AVAudioSessionRecordPermissionUndetermined) {\n"
            "            dispatch_semaphore_t permSem = dispatch_semaphore_create(0);\n"
            "            [sess requestRecordPermission:^(BOOL granted) { (void)granted; dispatch_semaphore_signal(permSem); }];\n"
            "            dispatch_semaphore_wait(permSem, dispatch_time(DISPATCH_TIME_NOW, (int64_t)(8 * NSEC_PER_SEC)));\n"
            "        }\n"
            "        if (sess.recordPermission == AVAudioSessionRecordPermissionDenied) {\n"
            "            return 0;\n"
            "        }\n"
            "        euv_agent_ios_mic_pcm_stop();\n"
            "        AVAudioEngine *eng = [[AVAudioEngine alloc] init];\n"
            "        AVAudioInputNode *inputNode = [eng inputNode];\n"
            "        if (@available(iOS 13.0, *)) {\n"
            "            NSError *vpErr = nil;\n"
            "            if (![inputNode setVoiceProcessingEnabled:YES error:&vpErr] && vpErr) {\n"
            '                NSLog(@"euv-ios setVoiceProcessingEnabled warning: %@", vpErr);\n'
            "            }\n"
            "        }\n"
            "        AVAudioFormat *hwFmt = [inputNode outputFormatForBus:0];\n"
            "        AVAudioFormat *targetFmt = [[AVAudioFormat alloc] initWithCommonFormat:AVAudioPCMFormatInt16 sampleRate:16000.0 channels:1 interleaved:YES];\n"
            "        AVAudioConverter *conv = (hwFmt && targetFmt) ? [[AVAudioConverter alloc] initFromFormat:hwFmt toFormat:targetFmt] : nil;\n"
            "        if (!conv) {\n"
            "            return 0;\n"
            "        }\n"
            "        NSCondition *cond = euv_agent_ios_pcm_cond();\n"
            "        [cond lock];\n"
            "        gEuvIosLivePcmEngine = eng;\n"
            "        [gEuvIosLivePcmRing setLength:0];\n"
            "        gEuvIosLivePcmActive = YES;\n"
            "        [cond unlock];\n"
            "        [inputNode installTapOnBus:0 bufferSize:1024 format:hwFmt block:^(AVAudioPCMBuffer *buffer, AVAudioTime *when) {\n"
            "            (void)when;\n"
            "            if (!buffer || buffer.frameLength == 0) { return; }\n"
            "            double ratio = 16000.0 / (hwFmt.sampleRate > 0.0 ? hwFmt.sampleRate : 48000.0);\n"
            "            AVAudioFrameCount outFrames = (AVAudioFrameCount)ceil((double)buffer.frameLength * ratio) + 32;\n"
            "            AVAudioPCMBuffer *pcmOut = [[AVAudioPCMBuffer alloc] initWithPCMFormat:targetFmt frameCapacity:outFrames];\n"
            "            __block BOOL provided = NO;\n"
            "            NSError *convErr = nil;\n"
            "            [conv convertToBuffer:pcmOut error:&convErr withInputFromBlock:^AVAudioBuffer *(AVAudioPacketCount inPackets, AVAudioConverterInputStatus *outStatus) {\n"
            "                (void)inPackets;\n"
            "                if (provided) { *outStatus = AVAudioConverterInputStatus_NoDataNow; return nil; }\n"
            "                provided = YES;\n"
            "                *outStatus = AVAudioConverterInputStatus_HaveData;\n"
            "                return buffer;\n"
            "            }];\n"
            "            if (convErr == nil && pcmOut.frameLength > 0 && pcmOut.int16ChannelData != NULL) {\n"
            "                size_t bytes = (size_t)pcmOut.frameLength * sizeof(int16_t);\n"
            "                [cond lock];\n"
            "                if (gEuvIosLivePcmActive) {\n"
            "                    if (gEuvIosLivePcmRing.length > 65536) {\n"
            "                        [gEuvIosLivePcmRing replaceBytesInRange:NSMakeRange(0, gEuvIosLivePcmRing.length - 32768) withBytes:NULL length:0];\n"
            "                    }\n"
            "                    [gEuvIosLivePcmRing appendBytes:pcmOut.int16ChannelData[0] length:bytes];\n"
            "                    [cond signal];\n"
            "                }\n"
            "                [cond unlock];\n"
            "            }\n"
            "        }];\n"
            "        NSError *startErr = nil;\n"
            "        [eng prepare];\n"
            "        if (![eng startAndReturnError:&startErr] || startErr != nil) {\n"
            "            euv_agent_ios_mic_pcm_stop();\n"
            "            return 0;\n"
            "        }\n"
            "        return 1;\n"
            "    } @catch (NSException *ex) {\n"
            '        NSLog(@"euv-ios mic_pcm_start exception: %@", ex);\n'
            "        euv_agent_ios_mic_pcm_stop();\n"
            "        return 0;\n"
            "    }\n"
            "}\n\n"
            "int32_t euv_agent_ios_mic_pcm_read(int16_t *out_samples, size_t max_samples) {\n"
            "    if (!out_samples || max_samples == 0) { return 0; }\n"
            "    NSCondition *cond = euv_agent_ios_pcm_cond();\n"
            "    size_t wantBytes = max_samples * sizeof(int16_t);\n"
            "    [cond lock];\n"
            "    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:0.25];\n"
            "    while (gEuvIosLivePcmActive && gEuvIosLivePcmRing.length < wantBytes) {\n"
            "        if (![cond waitUntilDate:deadline]) { break; }\n"
            "    }\n"
            "    if (!gEuvIosLivePcmActive && gEuvIosLivePcmRing.length == 0) {\n"
            "        [cond unlock];\n"
            "        return -1;\n"
            "    }\n"
            "    size_t availBytes = gEuvIosLivePcmRing.length;\n"
            "    size_t copyBytes = availBytes < wantBytes ? availBytes : wantBytes;\n"
            "    copyBytes -= (copyBytes % sizeof(int16_t));\n"
            "    if (copyBytes > 0) {\n"
            "        memcpy(out_samples, gEuvIosLivePcmRing.bytes, copyBytes);\n"
            "        [gEuvIosLivePcmRing replaceBytesInRange:NSMakeRange(0, copyBytes) withBytes:NULL length:0];\n"
            "    }\n"
            "    [cond unlock];\n"
            "    return (int32_t)(copyBytes / sizeof(int16_t));\n"
            "}\n\n"
            "int32_t euv_agent_ios_stt_transcribe_file(const char *wav_path_utf8, const char *lang_utf8, char *out_buf, size_t out_cap) {\n"
            "    BOOL liveMicMode = (!wav_path_utf8 || wav_path_utf8[0] == '\\0');\n"
            "    @try {\n"
            "        SFSpeechRecognizerAuthorizationStatus auth = [SFSpeechRecognizer authorizationStatus];\n"
            "        if (auth == SFSpeechRecognizerAuthorizationStatusNotDetermined) {\n"
            "            dispatch_semaphore_t authSem = dispatch_semaphore_create(0);\n"
            "            __block SFSpeechRecognizerAuthorizationStatus nextAuth = auth;\n"
            "            [SFSpeechRecognizer requestAuthorization:^(SFSpeechRecognizerAuthorizationStatus st) {\n"
            "                nextAuth = st;\n"
            "                dispatch_semaphore_signal(authSem);\n"
            "            }];\n"
            "            dispatch_semaphore_wait(authSem, dispatch_time(DISPATCH_TIME_NOW, (int64_t)(8 * NSEC_PER_SEC)));\n"
            "            auth = nextAuth;\n"
            "        }\n"
            "        if (auth != SFSpeechRecognizerAuthorizationStatusAuthorized) {\n"
            '            euv_agent_ios_copy_cstr(@"iOS Speech Recognition permission not authorized", out_buf, out_cap);\n'
            "            return -1;\n"
            "        }\n"
            "        NSLocale *loc = [NSLocale currentLocale];\n"
            "        if (lang_utf8 && lang_utf8[0] != '\\0') {\n"
            "            NSString *ls = [[NSString stringWithUTF8String:lang_utf8] lowercaseString];\n"
            '            if ([ls hasPrefix:@"zh"]) { loc = [NSLocale localeWithLocaleIdentifier:@"zh-CN"]; }\n'
            '            else if ([ls hasPrefix:@"en"]) { loc = [NSLocale localeWithLocaleIdentifier:@"en-US"]; }\n'
            '            else if (![ls isEqualToString:@"auto"]) { loc = [NSLocale localeWithLocaleIdentifier:ls]; }\n'
            "        }\n"
            "        SFSpeechRecognizer *rec = [[SFSpeechRecognizer alloc] initWithLocale:loc];\n"
            "        if (!rec || !rec.isAvailable) {\n"
            '            euv_agent_ios_copy_cstr(@"iOS SFSpeechRecognizer unavailable for requested locale", out_buf, out_cap);\n'
            "            return -2;\n"
            "        }\n"
            "        if (liveMicMode) {\n"
            "            euv_agent_ios_configure_audio_session();\n"
            "            AVAudioEngine *liveEng = [[AVAudioEngine alloc] init];\n"
            "            AVAudioInputNode *inNode = [liveEng inputNode];\n"
            "            SFSpeechAudioBufferRecognitionRequest *bufReq = [[SFSpeechAudioBufferRecognitionRequest alloc] init];\n"
            "            bufReq.shouldReportPartialResults = YES;\n"
            "            [inNode installTapOnBus:0 bufferSize:1024 format:[inNode outputFormatForBus:0] block:^(AVAudioPCMBuffer *buffer, AVAudioTime *when) {\n"
            "                (void)when;\n"
            "                [bufReq appendAudioPCMBuffer:buffer];\n"
            "            }];\n"
            "            NSError *engErr = nil;\n"
            "            [liveEng prepare];\n"
            "            if (![liveEng startAndReturnError:&engErr] || engErr != nil) {\n"
            "                [inNode removeTapOnBus:0];\n"
            '                euv_agent_ios_copy_cstr(engErr.localizedDescription ?: @"iOS AVAudioEngine live mic start failed", out_buf, out_cap);\n'
            "                return -3;\n"
            "            }\n"
            "            dispatch_semaphore_t liveSem = dispatch_semaphore_create(0);\n"
            "            __block NSString *liveFinal = nil;\n"
            "            __block NSString *livePartial = nil;\n"
            "            __block NSError *liveErr = nil;\n"
            "            __block BOOL liveDone = NO;\n"
            "            SFSpeechRecognitionTask *liveTask = [rec recognitionTaskWithRequest:bufReq resultHandler:^(SFSpeechRecognitionResult *result, NSError *err) {\n"
            "                if (liveDone) { return; }\n"
            "                if (result) {\n"
            "                    NSString *cand = result.bestTranscription.formattedString;\n"
            "                    if (cand.length > 0) { livePartial = [cand copy]; }\n"
            "                    if (result.isFinal) { liveFinal = [cand copy]; liveDone = YES; dispatch_semaphore_signal(liveSem); }\n"
            "                } else if (err) {\n"
            "                    liveErr = err; liveDone = YES; dispatch_semaphore_signal(liveSem);\n"
            "                }\n"
            "            }];\n"
            "            long waited = dispatch_semaphore_wait(liveSem, dispatch_time(DISPATCH_TIME_NOW, (int64_t)(8 * NSEC_PER_SEC)));\n"
            "            [inNode removeTapOnBus:0];\n"
            "            [liveEng stop];\n"
            "            [bufReq endAudio];\n"
            "            if (waited != 0) { [liveTask finish]; }\n"
            "            if (liveErr && livePartial.length == 0 && liveFinal.length == 0) {\n"
            '                euv_agent_ios_copy_cstr(liveErr.localizedDescription ?: @"iOS live SFSpeechRecognizer error", out_buf, out_cap);\n'
            "                return -3;\n"
            "            }\n"
            '            NSString *liveOut = (liveFinal.length > 0 ? liveFinal : (livePartial ?: @""));\n'
            "            euv_agent_ios_copy_cstr(liveOut, out_buf, out_cap);\n"
            "            return (int32_t)strlen(out_buf ? out_buf : \"\");\n"
            "        }\n"
            "        NSURL *url = [NSURL fileURLWithPath:[NSString stringWithUTF8String:wav_path_utf8]];\n"
            "        SFSpeechURLRecognitionRequest *req = [[SFSpeechURLRecognitionRequest alloc] initWithURL:url];\n"
            "        req.shouldReportPartialResults = YES;\n"
            "        dispatch_semaphore_t sem = dispatch_semaphore_create(0);\n"
            "        __block NSString *finalText = nil;\n"
            "        __block NSString *bestPartial = nil;\n"
            "        __block NSError *finalErr = nil;\n"
            "        __block BOOL done = NO;\n"
            "        SFSpeechRecognitionTask *task = [rec recognitionTaskWithRequest:req resultHandler:^(SFSpeechRecognitionResult *result, NSError *err) {\n"
            "            if (done) { return; }\n"
            "            if (result) {\n"
            "                NSString *cand = result.bestTranscription.formattedString;\n"
            "                if (cand.length > 0) {\n"
            "                    bestPartial = [cand copy];\n"
            "                }\n"
            "                if (result.isFinal) {\n"
            "                    finalText = [cand copy];\n"
            "                    done = YES;\n"
            "                    dispatch_semaphore_signal(sem);\n"
            "                }\n"
            "            } else if (err) {\n"
            "                finalErr = err;\n"
            "                done = YES;\n"
            "                dispatch_semaphore_signal(sem);\n"
            "            }\n"
            "        }];\n"
            "        long waited = dispatch_semaphore_wait(sem, dispatch_time(DISPATCH_TIME_NOW, (int64_t)(15 * NSEC_PER_SEC)));\n"
            "        if (waited != 0) {\n"
            "            [task cancel];\n"
            "            if (bestPartial.length > 0) {\n"
            "                euv_agent_ios_copy_cstr(bestPartial, out_buf, out_cap);\n"
            "                return (int32_t)strlen(out_buf ? out_buf : \"\");\n"
            "            }\n"
            '            euv_agent_ios_copy_cstr(@"iOS SFSpeechRecognizer timed out", out_buf, out_cap);\n'
            "            return -4;\n"
            "        }\n"
            "        if (finalErr && bestPartial.length == 0) {\n"
            "            euv_agent_ios_copy_cstr(finalErr.localizedDescription ?: @\"iOS SFSpeechRecognizer error\", out_buf, out_cap);\n"
            "            return -3;\n"
            "        }\n"
            '        NSString *outStr = (finalText.length > 0 ? finalText : (bestPartial ?: @""));\n'
            "        euv_agent_ios_copy_cstr(outStr, out_buf, out_cap);\n"
            "        return (int32_t)strlen(out_buf ? out_buf : \"\");\n"
            "    } @catch (NSException *ex) {\n"
            "        euv_agent_ios_copy_cstr(ex.reason ?: @\"iOS STT exception\", out_buf, out_cap);\n"
            "        return -3;\n"
            "    }\n"
            "}\n\n"
            "static NSString *gEuvIosPersistentDataDir = nil;\n"
            'static NSString * const kEuvIosKeychainService = @"dev.euv.agent.persistent-config";\n\n'
            "static void euv_agent_ios_keychain_write(NSString *account, NSData *payload) {\n"
            "    if (account.length == 0 || payload.length == 0) {\n"
            "        return;\n"
            "    }\n"
            "    NSDictionary *query = @{\n"
            "        (__bridge id)kSecClass: (__bridge id)kSecClassGenericPassword,\n"
            "        (__bridge id)kSecAttrService: kEuvIosKeychainService,\n"
            "        (__bridge id)kSecAttrAccount: account,\n"
            "    };\n"
            "    NSDictionary *attrs = @{\n"
            "        (__bridge id)kSecValueData: payload,\n"
            "        (__bridge id)kSecAttrAccessible: (__bridge id)kSecAttrAccessibleAfterFirstUnlock,\n"
            "    };\n"
            "    OSStatus status = SecItemUpdate((__bridge CFDictionaryRef)query, (__bridge CFDictionaryRef)attrs);\n"
            "    if (status == errSecItemNotFound) {\n"
            "        NSMutableDictionary *addQuery = [query mutableCopy];\n"
            "        addQuery[(__bridge id)kSecValueData] = payload;\n"
            "        addQuery[(__bridge id)kSecAttrAccessible] = (__bridge id)kSecAttrAccessibleAfterFirstUnlock;\n"
            "        SecItemAdd((__bridge CFDictionaryRef)addQuery, NULL);\n"
            "    }\n"
            "}\n\n"
            "static NSData *euv_agent_ios_keychain_read(NSString *account) {\n"
            "    if (account.length == 0) {\n"
            "        return nil;\n"
            "    }\n"
            "    NSDictionary *query = @{\n"
            "        (__bridge id)kSecClass: (__bridge id)kSecClassGenericPassword,\n"
            "        (__bridge id)kSecAttrService: kEuvIosKeychainService,\n"
            "        (__bridge id)kSecAttrAccount: account,\n"
            "        (__bridge id)kSecReturnData: @YES,\n"
            "        (__bridge id)kSecMatchLimit: (__bridge id)kSecMatchLimitOne,\n"
            "    };\n"
            "    CFTypeRef result = NULL;\n"
            "    OSStatus status = SecItemCopyMatching((__bridge CFDictionaryRef)query, &result);\n"
            "    if (status == errSecSuccess && result != NULL) {\n"
            "        return (__bridge_transfer NSData *)result;\n"
            "    }\n"
            "    return nil;\n"
            "}\n\n"
            "static void euv_agent_ios_sync_config_to_keychain(void) {\n"
            "    if (gEuvIosPersistentDataDir.length == 0) {\n"
            "        return;\n"
            "    }\n"
            "    @try {\n"
            '        for (NSString *fname in @[@"config.json", @"secrets.json"]) {\n'
            "            NSString *fpath = [gEuvIosPersistentDataDir stringByAppendingPathComponent:fname];\n"
            "            NSData *raw = [NSData dataWithContentsOfFile:fpath];\n"
            "            if (raw.length > 0) {\n"
            "                euv_agent_ios_keychain_write(fname, raw);\n"
            "            }\n"
            "        }\n"
            "    } @catch (NSException *ignored) {}\n"
            "}\n\n"
            "static void euv_agent_ios_prepare_persistent_storage(void) {\n"
            "    @try {\n"
            "        NSFileManager *fm = [NSFileManager defaultManager];\n"
            "        NSArray<NSURL *> *docs = [fm URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask];\n"
            "        NSURL *docsDir = docs.firstObject;\n"
            "        if (!docsDir) {\n"
            "            return;\n"
            "        }\n"
            '        NSURL *persistentRoot = [docsDir URLByAppendingPathComponent:@"EuvAgent" isDirectory:YES];\n'
            '        NSURL *dataDir = [persistentRoot URLByAppendingPathComponent:@".euv-agent" isDirectory:YES];\n'
            '        NSURL *wsDir = [persistentRoot URLByAppendingPathComponent:@"workspace" isDirectory:YES];\n'
            "        [fm createDirectoryAtURL:dataDir withIntermediateDirectories:YES attributes:nil error:nil];\n"
            "        [fm createDirectoryAtURL:wsDir withIntermediateDirectories:YES attributes:nil error:nil];\n"
            '        NSString *legacyData = [NSHomeDirectory() stringByAppendingPathComponent:@".euv-agent"];\n'
            "        if ([fm fileExistsAtPath:legacyData]) {\n"
            "            NSArray<NSString *> *items = [fm contentsOfDirectoryAtPath:legacyData error:nil];\n"
            "            for (NSString *item in items) {\n"
            "                NSString *src = [legacyData stringByAppendingPathComponent:item];\n"
            "                NSString *dst = [dataDir.path stringByAppendingPathComponent:item];\n"
            "                if (![fm fileExistsAtPath:dst]) {\n"
            "                    [fm copyItemAtPath:src toPath:dst error:nil];\n"
            "                }\n"
            "            }\n"
            "        }\n"
            "        gEuvIosPersistentDataDir = [dataDir.path copy];\n"
            '        for (NSString *fname in @[@"config.json", @"secrets.json"]) {\n'
            "            NSString *fpath = [dataDir.path stringByAppendingPathComponent:fname];\n"
            "            if (![fm fileExistsAtPath:fpath]) {\n"
            "                NSData *saved = euv_agent_ios_keychain_read(fname);\n"
            "                if (saved.length > 0) {\n"
            "                    [saved writeToFile:fpath atomically:YES];\n"
            "                }\n"
            "            }\n"
            "        }\n"
            '        NSURL *xdgData = [persistentRoot URLByAppendingPathComponent:@".local/share" isDirectory:YES];\n'
            '        NSURL *xdgConfig = [persistentRoot URLByAppendingPathComponent:@".config" isDirectory:YES];\n'
            "        [fm createDirectoryAtURL:xdgData withIntermediateDirectories:YES attributes:nil error:nil];\n"
            "        [fm createDirectoryAtURL:xdgConfig withIntermediateDirectories:YES attributes:nil error:nil];\n"
            "        NSURL *cachesDir = [[fm URLsForDirectory:NSCachesDirectory inDomains:NSUserDomainMask] firstObject];\n"
            "        if (cachesDir) {\n"
            "            [fm createDirectoryAtURL:cachesDir withIntermediateDirectories:YES attributes:nil error:nil];\n"
            '            setenv("XDG_CACHE_HOME", [cachesDir.path UTF8String], 1);\n'
            "        }\n"
            "        NSString *tmpPath = NSTemporaryDirectory();\n"
            "        if (tmpPath.length == 0 && cachesDir) {\n"
            '            tmpPath = [cachesDir.path stringByAppendingPathComponent:@"tmp"];\n'
            "            [fm createDirectoryAtPath:tmpPath withIntermediateDirectories:YES attributes:nil error:nil];\n"
            "        }\n"
            "        if (tmpPath.length > 0) {\n"
            '            setenv("TMPDIR", [tmpPath UTF8String], 1);\n'
            "        }\n"
            '        setenv("EUV_AGENT_HOME", [persistentRoot.path UTF8String], 1);\n'
            '        setenv("EUV_AGENT_DATA_DIR", [dataDir.path UTF8String], 1);\n'
            '        setenv("XDG_DATA_HOME", [xdgData.path UTF8String], 1);\n'
            '        setenv("XDG_CONFIG_HOME", [xdgConfig.path UTF8String], 1);\n'
            '        setenv("EUV_AGENT_WORKSPACE", [wsDir.path UTF8String], 1);\n'
            "        [[NSNotificationCenter defaultCenter] addObserverForName:UIApplicationDidEnterBackgroundNotification\n"
            "                                                          object:nil\n"
            "                                                           queue:[NSOperationQueue mainQueue]\n"
            "                                                      usingBlock:^(NSNotification *note) {\n"
            "            (void)note;\n"
            "            euv_agent_ios_sync_config_to_keychain();\n"
            "        }];\n"
            "        [[NSNotificationCenter defaultCenter] addObserverForName:UIApplicationWillTerminateNotification\n"
            "                                                          object:nil\n"
            "                                                           queue:[NSOperationQueue mainQueue]\n"
            "                                                      usingBlock:^(NSNotification *note) {\n"
            "            (void)note;\n"
            "            euv_agent_ios_sync_config_to_keychain();\n"
            "        }];\n"
            "    } @catch (NSException *ignored) {}\n"
            "}\n\n"
            "void euv_ios_request_frame_wakeup(void) {"
        ),
        "ios main.m attachment picker and share C-ABI helpers",
    )
    main_m = replace_exact(
        main_m,
        '        } else if ([k isEqualToString:@"clipboard"]) {',
        (
            '        } else if ([k isEqualToString:@"pick_attachment"]) {\n'
            "            euv_agent_ios_request_attachment_picker();\n"
            '        } else if ([k isEqualToString:@"share_text"]) {\n'
            "            euv_agent_ios_share_text_or_file(a1.UTF8String, a2.UTF8String, \"\");\n"
            '        } else if ([k isEqualToString:@"mic_record_start"]) {\n'
            "            euv_agent_ios_mic_record_start(a1.UTF8String);\n"
            '        } else if ([k isEqualToString:@"mic_record_stop"]) {\n'
            "            euv_agent_ios_mic_record_stop();\n"
            '        } else if ([k isEqualToString:@"clipboard"]) {'
        ),
        "ios main.m native action routes for attachment picker and share",
    )
    main_m = replace_exact(
        main_m,
        "        return UIApplicationMain(argc, argv, nil, NSStringFromClass([EuvAppDelegate class]));",
        (
            "        NSString *preferredLang = [[NSLocale preferredLanguages] firstObject];\n"
            "        if (preferredLang.length == 0) {\n"
            "            preferredLang = [[NSLocale currentLocale] localeIdentifier];\n"
            "        }\n"
            "        if (preferredLang.length > 0) {\n"
            '            setenv("EUV_AGENT_LOCALE", [preferredLang UTF8String], 1);\n'
            "        }\n"
            "        euv_agent_ios_prepare_persistent_storage();\n"
            "        euv_agent_ios_configure_audio_session();\n"
            "        return UIApplicationMain(argc, argv, nil, NSStringFromClass([EuvAppDelegate class]));"
        ),
        "ios main.m startup locale export",
    )
    old_ios_accept = (
        '    if ([urlStr containsString:@"/releases/"]) {\n'
        '        [req setValue:@"application/vnd.github+json" forHTTPHeaderField:@"Accept"];\n'
        "    }"
    )
    new_ios_accept = (
        '    BOOL isApiMeta = ([urlStr containsString:@"api.github.com"] || [urlStr containsString:@"/repos/"])\n'
        '        && [urlStr containsString:@"/releases"]\n'
        '        && ![urlStr containsString:@"/releases/download/"]\n'
        '        && ![urlStr containsString:@"/releases/assets/"];\n'
        '    [req setValue:(isApiMeta ? @"application/vnd.github+json" : @"*/*") forHTTPHeaderField:@"Accept"];'
    )
    if old_ios_accept in main_m:
        main_m = main_m.replace(old_ios_accept, new_ios_accept, 1)
    if "int32_t euv_ios_http_download(" not in main_m:
        raise RuntimeError(
            "Template missing euv_ios_http_download in ios_main.m.tmpl"
        )
    if '@"notify_progress"' not in main_m:
        main_m = replace_exact(
            main_m,
            '        } else if ([k isEqualToString:@"clipboard"]) {',
            (
                '        } else if ([k isEqualToString:@"notify_progress"]) {\n'
                "            UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];\n"
                '            NSArray<NSString *> *parts = [a1 componentsSeparatedByString:@"|"];\n'
                '            NSString *rawId = (parts.count > 0 && parts[0].length > 0) ? parts[0] : @"euv-update";\n'
                '            NSString *state = (parts.count > 2) ? parts[2] : @"active";\n'
                '            NSString *targetRoute = (parts.count > 4) ? parts[3] : @"";\n'
                '            NSString *title = (parts.count > 4) ? [[parts subarrayWithRange:NSMakeRange(4, parts.count - 4)] componentsJoinedByString:@"|"] : ((parts.count > 3) ? parts[3] : @"Updating");\n'
                '            NSString *ident = [@"euv-progress-" stringByAppendingString:rawId];\n'
                '            if ([state isEqualToString:@"cancel"]) {\n'
                "                [center removeDeliveredNotificationsWithIdentifiers:@[ident]];\n"
                "                [center removePendingNotificationRequestsWithIdentifiers:@[ident]];\n"
                "            } else {\n"
                '                BOOL ongoing = [state isEqualToString:@"active"];\n'
                "                [center requestAuthorizationWithOptions:(UNAuthorizationOptionAlert | UNAuthorizationOptionSound | UNAuthorizationOptionBadge)\n"
                "                                      completionHandler:^(BOOL granted, NSError * _Nullable err) {\n"
                "                    if (granted) {\n"
                "                        UNMutableNotificationContent *content = [[UNMutableNotificationContent alloc] init];\n"
                '                        content.title = title.length > 0 ? title : @"Updating";\n'
                "                        content.body = a2;\n"
                "                        if (targetRoute.length > 0) {\n"
                '                            content.userInfo = @{ @"euv_deep_link": targetRoute };\n'
                "                        }\n"
                "                        content.sound = ongoing ? nil : [UNNotificationSound defaultSound];\n"
                "                        UNNotificationRequest *req = [UNNotificationRequest requestWithIdentifier:ident content:content trigger:nil];\n"
                "                        [center addNotificationRequest:req withCompletionHandler:nil];\n"
                "                    }\n"
                "                }];\n"
                "            }\n"
                '        } else if ([k isEqualToString:@"install_package"]) {\n'
                "            NSURL *targetUrl = [NSURL URLWithString:a1];\n"
                "            NSString *scheme = targetUrl.scheme.lowercaseString;\n"
                '            if (targetUrl && ([scheme isEqualToString:@"https"] || [scheme isEqualToString:@"http"])) {\n'
                "                [[UIApplication sharedApplication] openURL:targetUrl options:@{} completionHandler:nil];\n"
                "            } else {\n"
                "                UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];\n"
                "                UNMutableNotificationContent *content = [[UNMutableNotificationContent alloc] init];\n"
                '                content.title = @"Update Downloaded";\n'
                '                content.body = @"iOS restricts unsigned local installs. Open the GitHub release or TestFlight to install.";\n'
                '                UNNotificationRequest *req = [UNNotificationRequest requestWithIdentifier:@"euv-ios-install-note" content:content trigger:nil];\n'
                "                [center addNotificationRequest:req withCompletionHandler:nil];\n"
                "            }\n"
                '        } else if ([k isEqualToString:@"clipboard"]) {'
            ),
            "ios main.m notify_progress/install_package fallback",
        )

    src_dir = build_dir / "src"
    src_dir.mkdir(parents=True, exist_ok=True)

    render_expr = RENDER_MODE_EXPRS[render_mode]
    host_config_rs = f"use euv::RenderMode;\n\npub const HOST_RENDER_MODE: RenderMode = {render_expr};\n"

    euv_dep_line = f'euv = {{ path = "{str(euv_root.resolve()).replace(chr(92), "/")}" }}'
    in_ws_deps = False
    for raw_line in (repo_root / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        stripped = raw_line.strip()
        if stripped.startswith("["):
            in_ws_deps = stripped == "[workspace.dependencies]"
            continue
        if in_ws_deps and stripped.startswith("euv") and "=" in stripped:
            dep_key, dep_val = stripped.split("=", 1)
            if dep_key.strip() == "euv" and "path" not in dep_val:
                euv_dep_line = f"euv = {dep_val.strip()}"
                break
    app_path_toml = str((repo_root / "app").resolve()).replace("\\", "/")
    euv_root_toml = str(euv_root.resolve()).replace("\\", "/")
    patch_block = (
        "\n[patch.crates-io]\n"
        f'euv = {{ path = "{euv_root_toml}" }}\n'
        f'euv-core = {{ path = "{euv_root_toml}/core" }}\n'
        f'euv-ui = {{ path = "{euv_root_toml}/ui" }}\n'
        f'euv-automation = {{ path = "{euv_root_toml}/automation" }}\n'
    )
    cargo_toml = (
        "[workspace]\n\n"
        "[package]\n"
        f'name = "{HOST_CRATE_NAME}"\n'
        f'version = "{version}"\n'
        'edition = "2024"\n\n'
        "[lib]\n"
        'crate-type = ["staticlib"]\n\n'
        "[dependencies]\n"
        f"{euv_dep_line}\n"
        f'euv-agent-app = {{ path = "{app_path_toml}" }}\n\n'
        "[profile.dev]\n"
        "incremental = false\n\n"
        "[profile.release]\n"
        "incremental = false\n"
        'opt-level = "s"\n'
        'lto = "thin"\n'
        "codegen-units = 1\n"
        'panic = "unwind"\n'
        f"{patch_block}"
    )

    info_plist = render_info_plist(version, build_number, bundle_id)
    if "dev.euv.showcase" in info_plist or "EuvShowcase" in info_plist:
        raise RuntimeError("Generated Info.plist must not contain euv-example showcase identifiers")
    if f"<string>{bundle_id}</string>" not in info_plist or f"<string>{URL_SCHEME}</string>" not in info_plist:
        raise RuntimeError("Generated Info.plist missing expected bundle_id or URL scheme")

    (build_dir / "Cargo.toml").write_text(cargo_toml, encoding="utf-8")
    root_lock = repo_root / "Cargo.lock"
    host_lock = build_dir / "Cargo.lock"
    if root_lock.is_file() and not host_lock.is_file():
        shutil.copyfile(root_lock, host_lock)
    (src_dir / "host_config.rs").write_text(host_config_rs, encoding="utf-8")
    (src_dir / "lib.rs").write_text(host_lib_rs, encoding="utf-8")
    (build_dir / "main.m").write_text(main_m, encoding="utf-8")
    (build_dir / "Info.plist").write_text(info_plist, encoding="utf-8")

    if app_bundle.exists():
        shutil.rmtree(app_bundle)
    app_bundle.mkdir(parents=True, exist_ok=True)
    (app_bundle / "Info.plist").write_text(info_plist, encoding="utf-8")
    write_ios_icons(app_bundle, euv_root)


def verify_release_binary_clean(binary_path: Path) -> None:
    data = binary_path.read_bytes()
    leaks = {marker.decode("ascii"): data.count(marker) for marker in DEVTOOLS_MARKERS if data.count(marker) > 0}
    if leaks:
        raise RuntimeError(f"Release binary {binary_path} leaked dev-only AI/devtools markers: {leaks}")


def resolve_ios_simulator_udid(custom_udid: str | None) -> str:
    if custom_udid and custom_udid.strip():
        return custom_udid.strip()
    env_udid = os.environ.get("EUV_IOS_SIM_UDID", "").strip()
    if env_udid:
        return env_udid
    booted = run_checked(["xcrun", "simctl", "list", "devices", "booted"]).stdout
    for line in booted.splitlines():
        match = UUID_RE.search(line)
        if match:
            return match.group(1)
    avail = run_checked(["xcrun", "simctl", "list", "devices", "available"]).stdout
    for line in avail.splitlines():
        if "iPhone" in line:
            match = UUID_RE.search(line)
            if match:
                return match.group(1)
    raise RuntimeError("No available iOS Simulator device found via xcrun simctl")


def launch_in_simulator(app_bundle: Path, bundle_id: str, custom_udid: str | None) -> None:
    udid = resolve_ios_simulator_udid(custom_udid)
    subprocess.run(["xcrun", "simctl", "boot", udid], capture_output=True, text=True)
    subprocess.run(["xcrun", "simctl", "terminate", udid, bundle_id], capture_output=True, text=True)
    run_checked(["xcrun", "simctl", "install", udid, str(app_bundle)])
    run_checked(["xcrun", "simctl", "launch", udid, bundle_id])


def stage_bundled_stt_model(stt_model_path: Path, app_bundle: Path) -> Path:
    """Validate and copy an optional Cohere Transcribe 2.0 Nano GGUF checkpoint into EuvAgent.app."""
    stt_src = stt_model_path.expanduser().resolve()
    if not stt_src.is_file():
        raise FileNotFoundError(f"Bundled STT model file not found: {stt_src}")
    with stt_src.open("rb") as fh:
        magic = fh.read(4)
    if magic != b"GGUF":
        raise ValueError(f"Bundled STT model {stt_src} is not a valid GGUF checkpoint")
    stt_subdir = (
        "cohere-transcribe-2.0-nano-q8"
        if "q8" in stt_src.name.lower()
        else "cohere-transcribe-2.0-nano"
    )
    stt_dst_dir = app_bundle / "models" / "voice" / stt_subdir
    stt_dst_dir.mkdir(parents=True, exist_ok=True)
    stt_dst = stt_dst_dir / stt_src.name
    shutil.copyfile(stt_src, stt_dst)
    return stt_dst


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Build, sign, verify, and optionally archive the euv-agent iOS Simulator .app bundle."
    )
    parser.add_argument("--debug", action="store_true", help="Build debug bundle instead of release bundle.")
    parser.add_argument("--release", action="store_true", help="Build release bundle (default).")
    parser.add_argument(
        "--render",
        choices=tuple(RENDER_MODE_EXPRS.keys()),
        default="hardware",
        help="iOS render mode (default: hardware).",
    )
    parser.add_argument("--version", help="Require this version to match the workspace.")
    parser.add_argument("--bundle-id", default=DEFAULT_BUNDLE_ID, help="CFBundleIdentifier override.")
    parser.add_argument("--out-dir", type=Path, help="Output directory containing EuvAgent.app (default: dist/ios).")
    parser.add_argument("--archive", type=Path, help="Optional destination .tar.gz archive path.")
    parser.add_argument("--codesign-identity", default="-", help="codesign signing identity (default: ad-hoc '-').")
    parser.add_argument("--sim-udid", help="Explicit iOS Simulator UDID for launch.")
    parser.add_argument("--no-launch", action="store_true", help="Skip installing and launching in iOS Simulator.")
    parser.add_argument("--offline", action="store_true", help="Pass --offline to cargo build.")
    parser.add_argument(
        "--bundle-stt-model",
        type=Path,
        help="Optional Cohere Transcribe 2.0 Nano GGUF checkpoint to bundle inside EuvAgent.app/models/voice/ for offline first-launch STT.",
    )
    args = parser.parse_args()

    if platform.system().lower() != "darwin":
        raise RuntimeError("Building iOS Simulator .app bundles requires macOS with Xcode SDK")

    bundle_id = args.bundle_id.strip()
    if not bundle_id or bundle_id == "dev.euv.showcase" or "showcase" in bundle_id.lower():
        raise RuntimeError(f"Forbidden iOS bundle ID {bundle_id!r}; euv-agent must remain distinct from euv-example")
    assert BUNDLE_NAME == "EuvAgent.app", f"Unexpected bundle name: {BUNDLE_NAME}"
    assert EXEC_NAME == "EuvAgent", f"Unexpected executable name: {EXEC_NAME}"
    assert URL_SCHEME == "euv-agent", f"Unexpected URL scheme: {URL_SCHEME}"

    release = not args.debug
    repo_root = Path(__file__).resolve().parent.parent
    euv_root = (repo_root.parent / "euv").resolve()
    if not (euv_root / "cli" / "src" / "builder" / "apple" / "ios_host_lib.rs.tmpl").is_file():
        raise FileNotFoundError(f"Sibling euv checkout not found at {euv_root}")

    version = read_workspace_version(repo_root / "Cargo.toml", args.version)
    build_number = str(compute_build_number(version))

    build_dir = repo_root / "target" / "mobile-hosts" / "ios-host"
    out_dir = args.out_dir.resolve() if args.out_dir else (repo_root / "dist" / "ios")
    app_bundle = out_dir / BUNDLE_NAME
    exec_path = app_bundle / EXEC_NAME

    print(f"[1/5] Generating iOS Simulator host project ({args.bundle_id} v{version}, render={args.render}, release={release})...")
    generate_ios_host_project(
        repo_root=repo_root,
        euv_root=euv_root,
        build_dir=build_dir,
        app_bundle=app_bundle,
        version=version,
        build_number=build_number,
        bundle_id=args.bundle_id,
        render_mode=args.render,
    )

    print(f"[2/5] Compiling Rust iOS Simulator staticlib ({RUST_TRIPLE_IOS_SIM})...")
    cargo_cmd = ["cargo", "build", "--target", RUST_TRIPLE_IOS_SIM]
    if release:
        cargo_cmd.append("--release")
    if args.offline:
        cargo_cmd.append("--offline")
    run_checked(
        cargo_cmd,
        cwd=build_dir,
        env={
            "CARGO_INCREMENTAL": "0",
            "EUV_BUILD_VERSION": version,
            "IPHONEOS_DEPLOYMENT_TARGET": IOS_MIN_OS_VERSION,
        },
    )

    profile_dir = "release" if release else "debug"
    static_lib = build_dir / "target" / RUST_TRIPLE_IOS_SIM / profile_dir / HOST_STATICLIB_NAME
    if not static_lib.is_file():
        raise FileNotFoundError(f"Expected compiled Rust staticlib missing: {static_lib}")

    print("[3/5] Linking UIKit/Metal host executable and stripping symbols...")
    sdk_path = run_checked(["xcrun", "--sdk", XCODE_SDK_IOS_SIM, "--show-sdk-path"]).stdout.strip()
    if not sdk_path:
        raise RuntimeError(f"xcrun returned empty SDK path for {XCODE_SDK_IOS_SIM}")
    clang_bin = run_checked(["xcrun", "--sdk", XCODE_SDK_IOS_SIM, "--find", "clang"]).stdout.strip()

    link_cmd = [
        clang_bin,
        "-arch",
        "arm64",
        "-isysroot",
        sdk_path,
        MIN_IOS_SIM_FLAG,
        "-fobjc-arc",
        "-Wl,-dead_strip",
        str(build_dir / "main.m"),
        str(static_lib),
    ]
    for framework in APPLE_IOS_FRAMEWORKS:
        link_cmd.extend(["-framework", framework])
    link_cmd.extend(["-o", str(exec_path)])
    run_checked(link_cmd)
    run_checked(["strip", "-x", str(exec_path)])

    if release:
        verify_release_binary_clean(exec_path)

    if args.bundle_stt_model is not None:
        stt_dst = stage_bundled_stt_model(args.bundle_stt_model, app_bundle)
        print(f"      Bundled offline Cohere STT model -> {stt_dst} ({stt_dst.stat().st_size:,} bytes)")

    print("[4/5] Signing and verifying EuvAgent.app bundle...")
    run_checked(["codesign", "--force", "--sign", args.codesign_identity, str(app_bundle)])
    run_checked(["codesign", "--verify", "--deep", "--strict", str(app_bundle)])
    print(f"      Signed bundle ready: {app_bundle} ({exec_path.stat().st_size:,} bytes, devtools_markers=0)")

    if args.archive:
        archive_dst = args.archive.resolve()
        archive_dst.parent.mkdir(parents=True, exist_ok=True)
        print(f"[5/5] Archiving {BUNDLE_NAME} -> {archive_dst}...")
        run_checked(["tar", "-czf", str(archive_dst), "-C", str(app_bundle.parent), BUNDLE_NAME])
        print(f"      Archive ready: {archive_dst} ({archive_dst.stat().st_size:,} bytes)")
    else:
        print("[5/5] Skipping archive creation (pass --archive to package .tar.gz).")

    skip_env = os.environ.get("EUV_IOS_SKIP_LAUNCH", "").strip() == "1"
    if not args.no_launch and not skip_env:
        launch_in_simulator(app_bundle, args.bundle_id, args.sim_udid)
        print(f"      Launched {args.bundle_id} in iOS Simulator")

    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        sys.exit(1)
