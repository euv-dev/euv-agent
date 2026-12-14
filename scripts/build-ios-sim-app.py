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
MIN_IOS_SIM_FLAG = "-mios-simulator-version-min=17.0"

APPLE_IOS_FRAMEWORKS = (
    "AVFoundation",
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
    <key>UIApplicationSupportsIndirectInputEvents</key><true/>
    <key>NSMotionUsageDescription</key><string>Motion sensors support interactive physics and visual effects.</string>
    <key>NSMicrophoneUsageDescription</key><string>Microphone access enables real-time voice calls and speech transcription with Euv Agent.</string>
    <key>NSCameraUsageDescription</key><string>Camera access enables live multimodal visual assistance and QR code pairing.</string>
    <key>UIBackgroundModes</key>
    <array>
        <string>audio</string>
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
    host_lib_rs = replace_exact(
        host_lib_rs,
        "use euv_example::{ShowcaseState, create_showcase_app_for_platform};",
        (
            "use euv_agent_app::{\n"
            "    AgentClientState, create_agent_app_for_mobile_host, has_mobile_background_work,\n"
            "    on_mobile_attachment_picked, on_mobile_foreground_resume,\n"
            "};\n"
            "unsafe extern \"C\" {\n"
            "    fn euv_agent_ios_take_picked_attachment_path(out_buf: *mut u8, out_cap: usize) -> i32;\n"
            "}"
        ),
        "ios host_lib import",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    _state: ShowcaseState,",
        "    state: AgentClientState,",
        "ios host_lib state field",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "        _state: state,",
        "        state,",
        "ios host_lib state init",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "        create_showcase_app_for_platform(platform, host_config::HOST_RENDER_MODE)",
        "        create_agent_app_for_mobile_host(platform, host_config::HOST_RENDER_MODE)",
        "ios host_lib create call",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    drop(boxed);",
        "    boxed.state.stop_local_peer_host();\n    drop(boxed);",
        "ios host_lib destroy peer cleanup",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    h.app.dispatch_system_event(ev);",
        (
            "    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {\n"
            "        if tag == 3 {\n"
            "            let _: bool = on_mobile_foreground_resume(&h.state);\n"
            "        }\n"
            "        h.app.dispatch_system_event(ev);\n"
            "    }));"
        ),
        "ios host_lib panic-safe lifecycle dispatch",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    if h.width == 0 || h.height == 0 || h.app.has_pending_work() {",
        (
            "    if h.width == 0\n"
            "        || h.height == 0\n"
            "        || h.app.has_pending_work()\n"
            "        || has_mobile_background_work(&h.state)\n"
            "        || h.state.has_pending_mobile_runtime_work()\n"
            "    {"
        ),
        "ios host_lib needs_frame poll",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    let Ok(stats) = h.app.step_game_frame(normalize_ios_dt(dt)) else {",
        (
            "    let mut att_buf: [u8; 4096] = [0u8; 4096];\n"
            "    let att_len: i32 = unsafe { euv_agent_ios_take_picked_attachment_path(att_buf.as_mut_ptr(), att_buf.len()) };\n"
            "    if att_len > 0 {\n"
            "        if let Ok(path_str) = std::str::from_utf8(&att_buf[..(att_len as usize).min(att_buf.len())]) {\n"
            "            let _: bool = on_mobile_attachment_picked(&h.state, path_str);\n"
            "        }\n"
            "    }\n"
            "    let _: bool = h.state.poll_mobile_runtime();\n"
            "    let Ok(stats) = h.app.step_game_frame(normalize_ios_dt(dt)) else {"
        ),
        "ios host_lib step frame runtime poll",
    )

    main_m = replace_exact(
        main_m_tmpl,
        "#import <UIKit/UIKit.h>",
        (
            "#import <AVFoundation/AVFoundation.h>\n"
            "#import <Security/Security.h>\n"
            "#import <UIKit/UIKit.h>\n"
            "#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>\n"
            "static void euv_agent_ios_prepare_persistent_storage(void);\n"
            "static void euv_agent_ios_sync_config_to_keychain(void);\n"
            "int32_t euv_agent_ios_request_attachment_picker(void);\n"
            "int32_t euv_agent_ios_take_picked_attachment_path(char *out_buf, size_t out_cap);\n"
            "int32_t euv_agent_ios_share_text_or_file(const char *title, const char *content, const char *file_path);\n"
            "void euv_agent_ios_configure_audio_session(void);\n"
            "int32_t euv_agent_ios_get_audio_output_route(char *out_buf, size_t out_cap);\n"
            "int32_t euv_agent_ios_set_audio_output_route(const char *route_utf8);"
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
            "                | AVAudioSessionCategoryOptionAllowBluetooth\n"
            "                | AVAudioSessionCategoryOptionAllowBluetoothA2DP\n"
            "                | AVAudioSessionCategoryOptionDefaultToSpeaker;\n"
            "            [session setCategory:AVAudioSessionCategoryPlayAndRecord withOptions:opts error:&err];\n"
            "            if (err) {\n"
            '                NSLog(@"euv-ios AVAudioSession setCategory warning: %@", err);\n'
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
            "                (void)note;\n"
            "                @try {\n"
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
            "int32_t euv_agent_ios_set_audio_output_route(const char *route_utf8) {\n"
            "    euv_agent_ios_configure_audio_session();\n"
            "    @try {\n"
            "        AVAudioSession *session = [AVAudioSession sharedInstance];\n"
            '        NSString *r = (route_utf8 && route_utf8[0] != \'\\0\') ? [[NSString stringWithUTF8String:route_utf8] lowercaseString] : @"speaker";\n'
            "        NSError *err = nil;\n"
            '        if ([r isEqualToString:@"speaker"]) {\n'
            "            [session overrideOutputAudioPort:AVAudioSessionPortOverrideSpeaker error:&err];\n"
            "        } else {\n"
            "            [session overrideOutputAudioPort:AVAudioSessionPortOverrideNone error:&err];\n"
            "        }\n"
            "        euv_ios_request_frame_wakeup();\n"
            "        return err == nil ? 1 : 0;\n"
            '    } @catch (NSException *ex) { NSLog(@"euv-ios set_audio_output_route exception: %@", ex); return 0; }\n'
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
            '        setenv("EUV_AGENT_HOME", [persistentRoot.path UTF8String], 1);\n'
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
        "opt-level = 3\n"
        'lto = "thin"\n'
        "codegen-units = 1\n"
        'panic = "abort"\n'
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
    run_checked(cargo_cmd, cwd=build_dir, env={"CARGO_INCREMENTAL": "0"})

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
