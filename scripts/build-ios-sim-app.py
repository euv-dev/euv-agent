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
    "UIKit",
    "WebKit",
    "UserNotifications",
    "CoreMotion",
    "Metal",
    "CoreGraphics",
    "QuartzCore",
    "CoreText",
    "CoreFoundation",
    "Foundation",
)

APPLE_IOS_ICON_FILES = (
    ("AppIcon60x60@2x.png", 120),
    ("AppIcon60x60@3x.png", 180),
    ("AppIcon76x76@2x.png", 152),
    ("AppIcon83.5x83.5@2x.png", 167),
    ("AppIcon.png", 1024),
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


def read_workspace_version(cargo_toml: Path) -> str:
    in_ws_pkg = False
    for raw_line in cargo_toml.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if line.startswith("[") and line.endswith("]"):
            in_ws_pkg = line == "[workspace.package]"
            continue
        if in_ws_pkg:
            match = re.match(r'^version\s*=\s*"([^"]+)"', line)
            if match:
                return match.group(1)
    return "0.1.0"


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
    <key>UIDeviceFamily</key>
    <array>
        <integer>1</integer>
        <integer>2</integer>
    </array>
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
    icon_master = euv_root / "cli" / "assets" / "euv-icon-1024.png"
    icon_src = icon_master if icon_master.is_file() else (euv_root / "ui" / "assets" / "euv-brand-256.png")
    if not icon_src.is_file():
        raise FileNotFoundError(f"Canonical Euv brand icon not found at {icon_master}")

    try:
        from PIL import Image
    except ImportError:
        Image = None

    if Image is not None:
        base_img = Image.open(icon_src).convert("RGBA")
        bbox = base_img.getbbox()
        if bbox is not None:
            base_img = base_img.crop(bbox)
        for icon_name, size_px in APPLE_IOS_ICON_FILES:
            emblem_px = max(8, int(round(size_px * 0.68)))
            emblem = base_img.resize((emblem_px, emblem_px), Image.Resampling.LANCZOS)
            offset = ((size_px - emblem_px) // 2, (size_px - emblem_px) // 2)
            card = Image.new("RGBA", (size_px, size_px), (255, 255, 255, 255))
            card.alpha_composite(emblem, offset)
            card.convert("RGB").save(app_bundle / icon_name, format="PNG")
        return

    sips_bin = shutil.which("sips")
    for icon_name, size_px in APPLE_IOS_ICON_FILES:
        dst = app_bundle / icon_name
        shutil.copyfile(icon_src, dst)
        if sips_bin is not None:
            run_checked([sips_bin, "-z", str(size_px), str(size_px), "-s", "format", "png", str(dst), "--out", str(dst)])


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
            "    on_mobile_foreground_resume,\n"
            "};"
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
            "    if tag == 3 {\n"
            "        let _: bool = on_mobile_foreground_resume(&h.state);\n"
            "    }\n"
            "    h.app.dispatch_system_event(ev);"
        ),
        "ios host_lib foreground lifecycle flush",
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
            "    let _: bool = h.state.poll_mobile_runtime();\n"
            "    let Ok(stats) = h.app.step_game_frame(normalize_ios_dt(dt)) else {"
        ),
        "ios host_lib step frame runtime poll",
    )

    main_m = replace_exact(
        main_m_tmpl,
        '@"Euv Studio"',
        f'@"{APP_DISPLAY_NAME}"',
        "ios main.m fallback notification title",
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
            "        return UIApplicationMain(argc, argv, nil, NSStringFromClass([EuvAppDelegate class]));"
        ),
        "ios main.m startup locale export",
    )

    src_dir = build_dir / "src"
    src_dir.mkdir(parents=True, exist_ok=True)

    render_expr = RENDER_MODE_EXPRS[render_mode]
    host_config_rs = f"use euv::RenderMode;\n\npub const HOST_RENDER_MODE: RenderMode = {render_expr};\n"

    euv_path_toml = str(euv_root.resolve()).replace("\\", "/")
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
        f'euv = {{ path = "{euv_path_toml}" }}\n'
        f'euv-agent-app = {{ path = "{app_path_toml}" }}\n\n'
        "[profile.release]\n"
        "opt-level = 3\n"
        'lto = "thin"\n'
        "codegen-units = 1\n"
        'panic = "abort"\n'
    )

    info_plist = render_info_plist(version, build_number, bundle_id)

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
    parser.add_argument("--version", help="Explicit semantic version override.")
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

    release = not args.debug
    repo_root = Path(__file__).resolve().parent.parent
    euv_root = (repo_root.parent / "euv").resolve()
    if not (euv_root / "cli" / "src" / "builder" / "apple" / "ios_host_lib.rs.tmpl").is_file():
        raise FileNotFoundError(f"Sibling euv checkout not found at {euv_root}")

    version = args.version.strip() if args.version and args.version.strip() else read_workspace_version(repo_root / "Cargo.toml")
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
    run_checked(cargo_cmd, cwd=build_dir)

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
