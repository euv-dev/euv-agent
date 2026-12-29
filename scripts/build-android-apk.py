#!/usr/bin/env python3
"""Build, align, sign, verify, and optionally install the euv-agent Android APK."""

from __future__ import annotations

import argparse
import base64
import os
import platform
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

from android_cargo import android_config
from package_version import read_workspace_version

SHERPA_ANDROID_AAR_VERSION = "1.11.3"
SHERPA_ANDROID_AAR_URL = (
    f"https://github.com/k2-fsa/sherpa-onnx/releases/download/v{SHERPA_ANDROID_AAR_VERSION}/"
    f"sherpa-onnx-{SHERPA_ANDROID_AAR_VERSION}.aar"
)
SHERPA_ANDROID_SO_NAMES = ("libonnxruntime.so", "libsherpa-onnx-c-api.so")

PACKAGE_ID = "dev.euv.agent"
APP_LABEL = "Euv Agent"
ACTIVITY_COMPONENT = ".EuvActivity"
HOST_CRATE_NAME = "euv-agent-android-host"
HOST_LIB_STEM = "euv_agent_android_host"
HOST_SO_NAME = f"lib{HOST_LIB_STEM}.so"
DEFAULT_API_LEVEL = "35"
DEFAULT_BUILD_TOOLS = "35.0.0"
MIN_SDK_LEVEL = "24"
JAVA_BYTECODE_LEVEL = "11"
DEFAULT_KEYSTORE_PASS = "android"
DEFAULT_KEY_ALIAS = "androiddebugkey"
DEBUG_DNAME = "CN=Android Debug,O=Android,C=US"
RELEASE_KEYSTORE_FILENAME = "euv-agent-release.keystore"
RELEASE_KEYSTORE_ENV_FILENAME = "euv-agent-release.env"

ABI_SPECS = {
    "arm64-v8a": {
        "rust_triple": "aarch64-linux-android",
        "clang_prefix": "aarch64-linux-android",
        "env_triple": "aarch64_linux_android",
        "linker_env": "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER",
    },
    "armeabi-v7a": {
        "rust_triple": "armv7-linux-androideabi",
        "clang_prefix": "armv7a-linux-androideabi",
        "env_triple": "armv7_linux_androideabi",
        "linker_env": "CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER",
    },
    "x86_64": {
        "rust_triple": "x86_64-linux-android",
        "clang_prefix": "x86_64-linux-android",
        "env_triple": "x86_64_linux_android",
        "linker_env": "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER",
    },
}

RENDER_MODE_EXPRS = {
    "auto": "RenderMode::Auto",
    "hardware": "RenderMode::Hardware",
    "hybrid": "RenderMode::Hybrid",
    "software": "RenderMode::Software",
}

DEVTOOLS_MARKERS = [
    b"euv.ai.schema.v1",
    b"euv.ai.schema.v2",
    b"euv-verify-protocol",
    b"euv-display-snapshot",
    b"euv-event-trace",
    b"euv-runtime-telemetry",
    b"__euvAiProtocol",
    b"euv_ai_protocol_dispatch",
]

STYLES_LIGHT_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_agent_launch_bg">#FAFAFA</color>
    <style name="EuvAgentLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_agent_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
    </style>
</resources>
"""

STYLES_NIGHT_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_agent_launch_bg">#09090B</color>
    <style name="EuvAgentLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_agent_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
    </style>
</resources>
"""

STYLES_V29_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvAgentLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_agent_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"""

STYLES_NIGHT_V29_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvAgentLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_agent_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"""

STYLES_V31_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvAgentLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_agent_launch_bg</item>
        <item name="android:windowSplashScreenBackground">@color/euv_agent_launch_bg</item>
        <item name="android:windowSplashScreenAnimationDuration">0</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"""

STYLES_NIGHT_V31_XML = """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvAgentLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_agent_launch_bg</item>
        <item name="android:windowSplashScreenBackground">@color/euv_agent_launch_bg</item>
        <item name="android:windowSplashScreenAnimationDuration">0</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"""

BACKUP_RULES_XML = """<?xml version="1.0" encoding="utf-8"?>
<full-backup-content>
    <include domain="file" path="." />
    <exclude domain="file" path="exec-bin/" />
    <exclude domain="file" path=".euv-agent/models/" />
    <exclude domain="file" path=".euv-agent/cache/" />
</full-backup-content>
"""

DATA_EXTRACTION_RULES_XML = """<?xml version="1.0" encoding="utf-8"?>
<data-extraction-rules>
    <cloud-backup>
        <include domain="file" path="." />
        <exclude domain="file" path="exec-bin/" />
        <exclude domain="file" path=".euv-agent/models/" />
        <exclude domain="file" path=".euv-agent/cache/" />
    </cloud-backup>
    <device-transfer>
        <include domain="file" path="." />
        <exclude domain="file" path="exec-bin/" />
    </device-transfer>
</data-extraction-rules>
"""

NETWORK_SECURITY_CONFIG_XML = """<?xml version="1.0" encoding="utf-8"?>
<network-security-config>
    <base-config cleartextTrafficPermitted="true">
        <trust-anchors>
            <certificates src="system" />
            <certificates src="user" />
        </trust-anchors>
    </base-config>
</network-security-config>
"""


def run_checked(cmd: list[str], cwd: Path | None = None, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    proc = subprocess.run(cmd, cwd=cwd, env=merged_env, text=True, capture_output=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"Command failed ({proc.returncode}): {' '.join(cmd)}\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    return proc


def version_sort_key(raw: str) -> tuple[int, ...]:
    nums: list[int] = []
    for part in raw.replace("-", ".").split("."):
        if part.isdigit():
            nums.append(int(part))
    return tuple(nums)


def compute_version_code(version: str) -> int:
    core = version.split("-", 1)[0]
    parts = [int(p) if p.isdigit() else 0 for p in core.split(".")]
    major = parts[0] if len(parts) > 0 else 0
    minor = parts[1] if len(parts) > 1 else 0
    patch = parts[2] if len(parts) > 2 else 0
    return max(1, major * 10000 + minor * 100 + patch)


def detect_android_sdk() -> Path:
    for env_key in ("ANDROID_HOME", "ANDROID_SDK_ROOT"):
        val = os.environ.get(env_key, "").strip()
        if val and Path(val).is_dir():
            return Path(val)
    home = Path.home()
    candidates = [
        home / "Library" / "Android" / "sdk",
        home / "Android" / "Sdk",
        Path("/usr/local/lib/android/sdk"),
    ]
    for cand in candidates:
        if cand.is_dir():
            return cand
    raise FileNotFoundError("Android SDK not found (set ANDROID_HOME or ANDROID_SDK_ROOT)")


def detect_android_ndk(sdk_root: Path) -> Path:
    for env_key in ("ANDROID_NDK_LATEST_HOME", "ANDROID_NDK_HOME"):
        val = os.environ.get(env_key, "").strip()
        if val and Path(val).is_dir():
            return Path(val)
    ndk_dir = sdk_root / "ndk"
    if ndk_dir.is_dir():
        versions = [p for p in ndk_dir.iterdir() if p.is_dir()]
        if versions:
            versions.sort(key=lambda p: (version_sort_key(p.name), p.name))
            return versions[-1]
    raise FileNotFoundError(f"Android NDK not found under {ndk_dir}")


def detect_host_tag() -> str:
    sys_name = platform.system().lower()
    if sys_name == "darwin":
        return "darwin-x86_64"
    if sys_name == "windows":
        return "windows-x86_64"
    return "linux-x86_64"


def resolve_ndk_linker(ndk_llvm_bin: Path, clang_prefix: str, api_level: str) -> Path:
    exact = ndk_llvm_bin / f"{clang_prefix}{api_level}-clang"
    if exact.is_file():
        return exact
    matches: list[tuple[tuple[int, ...], Path]] = []
    for entry in ndk_llvm_bin.iterdir():
        if entry.is_file() and entry.name.startswith(clang_prefix) and entry.name.endswith("-clang"):
            api = entry.name[len(clang_prefix) : -len("-clang")]
            if api.isdigit():
                matches.append((version_sort_key(api), entry))
    if not matches:
        raise FileNotFoundError(f"NDK clang linker for {clang_prefix} not found in {ndk_llvm_bin}")
    requested = version_sort_key(api_level)
    matches.sort(key=lambda item: item[0])
    for key, path in matches:
        if key >= requested:
            return path
    return matches[0][1]


def replace_exact(source: str, old: str, new: str, label: str) -> str:
    if old not in source:
        raise RuntimeError(f"Template patch anchor missing for {label}: {old!r}")
    return source.replace(old, new)


def render_manifest_xml(version: str, version_code: int, api_level: str) -> str:
    return f"""<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{PACKAGE_ID}"
    android:versionCode="{version_code}"
    android:versionName="{version}">
    <uses-sdk android:minSdkVersion="{MIN_SDK_LEVEL}" android:targetSdkVersion="{api_level}" />
    <uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
    <uses-permission android:name="android.permission.ACCESS_WIFI_STATE" />
    <uses-permission android:name="android.permission.CHANGE_WIFI_STATE" />
    <uses-permission android:name="android.permission.CHANGE_WIFI_MULTICAST_STATE" />
    <uses-permission android:name="android.permission.CHANGE_NETWORK_STATE" />
    <uses-permission android:name="android.permission.NEARBY_WIFI_DEVICES" android:usesPermissionFlags="neverForLocation" />
    <uses-permission android:name="android.permission.BLUETOOTH" android:maxSdkVersion="30" />
    <uses-permission android:name="android.permission.BLUETOOTH_ADMIN" android:maxSdkVersion="30" />
    <uses-permission android:name="android.permission.BLUETOOTH_CONNECT" />
    <uses-permission android:name="android.permission.BLUETOOTH_SCAN" android:usesPermissionFlags="neverForLocation" />
    <uses-permission android:name="android.permission.BLUETOOTH_ADVERTISE" />
    <uses-permission android:name="android.permission.CAMERA" />
    <uses-permission android:name="android.permission.RECORD_AUDIO" />
    <uses-permission android:name="android.permission.MODIFY_AUDIO_SETTINGS" />
    <uses-permission android:name="android.permission.VIBRATE" />
    <uses-permission android:name="android.permission.WAKE_LOCK" />
    <uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
    <uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES" />
    <uses-permission android:name="android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS" />
    <uses-permission android:name="android.permission.USE_BIOMETRIC" />
    <uses-permission android:name="android.permission.ACCESS_COARSE_LOCATION" />
    <uses-permission android:name="android.permission.ACCESS_FINE_LOCATION" />
    <uses-permission android:name="android.permission.NFC" />
    <uses-permission android:name="android.permission.HIGH_SAMPLING_RATE_SENSORS" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_DATA_SYNC" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_MEDIA_PROJECTION" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_MICROPHONE" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_CAMERA" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK" />
    <uses-permission android:name="android.permission.FOREGROUND_SERVICE_CONNECTED_DEVICE" />
    <uses-permission android:name="android.permission.MANAGE_EXTERNAL_STORAGE" />
    <uses-permission android:name="android.permission.READ_EXTERNAL_STORAGE" android:maxSdkVersion="32" />
    <uses-permission android:name="android.permission.WRITE_EXTERNAL_STORAGE" android:maxSdkVersion="29" />
    <uses-permission android:name="android.permission.READ_MEDIA_IMAGES" />
    <uses-permission android:name="android.permission.READ_MEDIA_VIDEO" />
    <uses-permission android:name="android.permission.READ_MEDIA_AUDIO" />
    <uses-permission android:name="android.permission.READ_MEDIA_VISUAL_USER_SELECTED" />
    <uses-permission android:name="android.permission.ACCESS_MEDIA_LOCATION" />
    <uses-feature android:name="android.hardware.camera" android:required="false" />
    <uses-feature android:name="android.hardware.camera.any" android:required="false" />
    <uses-feature android:name="android.hardware.camera.autofocus" android:required="false" />
    <uses-feature android:name="android.hardware.camera.front" android:required="false" />
    <uses-feature android:name="android.hardware.microphone" android:required="false" />
    <uses-feature android:name="android.hardware.bluetooth" android:required="false" />
    <uses-feature android:name="android.hardware.bluetooth_le" android:required="false" />
    <uses-feature android:name="android.hardware.wifi" android:required="false" />
    <uses-feature android:name="android.hardware.wifi.direct" android:required="false" />
    <uses-feature android:name="android.hardware.location" android:required="false" />
    <uses-feature android:name="android.hardware.location.gps" android:required="false" />
    <uses-feature android:name="android.hardware.location.network" android:required="false" />
    <uses-feature android:name="android.hardware.nfc" android:required="false" />
    <uses-feature android:name="android.hardware.touchscreen" android:required="false" />
    <uses-feature android:name="android.hardware.sensor.accelerometer" android:required="false" />
    <uses-feature android:name="android.hardware.sensor.gyroscope" android:required="false" />
    <uses-feature android:name="android.hardware.biometrics.face" android:required="false" />
    <uses-feature android:name="android.hardware.fingerprint" android:required="false" />
    <queries>
        <intent>
            <action android:name="android.speech.RecognitionService" />
        </intent>
        <intent>
            <action android:name="android.intent.action.TTS_SERVICE" />
        </intent>
    </queries>
    <application
        android:label="{APP_LABEL}"
        android:allowBackup="true"
        android:hasFragileUserData="true"
        android:requestLegacyExternalStorage="true"
        android:preserveLegacyExternalStorage="true"
        android:fullBackupContent="@xml/backup_rules"
        android:dataExtractionRules="@xml/data_extraction_rules"
        android:networkSecurityConfig="@xml/network_security_config"
        android:usesCleartextTraffic="true"
        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher_round"
        android:theme="@style/EuvAgentLaunchTheme"
        android:hardwareAccelerated="true">
        <activity
            android:name="{ACTIVITY_COMPONENT}"
            android:taskAffinity="{PACKAGE_ID}"
            android:launchMode="singleTop"
            android:exported="true"
            android:windowSoftInputMode="adjustResize|stateHidden"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|density|fontScale|uiMode|locale|keyboard|keyboardHidden|navigation">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
            <intent-filter>
                <action android:name="android.intent.action.VIEW" />
                <category android:name="android.intent.category.DEFAULT" />
                <category android:name="android.intent.category.BROWSABLE" />
                <data android:scheme="euv-agent" />
            </intent-filter>
        </activity>
        <service
            android:name=".EuvBackgroundWorkService"
            android:exported="false"
            android:foregroundServiceType="dataSync" />
        <service
            android:name=".EuvScreenCaptureService"
            android:exported="false"
            android:foregroundServiceType="mediaProjection" />
    </application>
</manifest>
"""


def write_resources(res_dir: Path, euv_root: Path) -> None:
    if res_dir.exists():
        shutil.rmtree(res_dir)
    for subdir, body in (
        ("values", STYLES_LIGHT_XML),
        ("values-night", STYLES_NIGHT_XML),
        ("values-v29", STYLES_V29_XML),
        ("values-night-v29", STYLES_NIGHT_V29_XML),
        ("values-v31", STYLES_V31_XML),
        ("values-night-v31", STYLES_NIGHT_V31_XML),
    ):
        d = res_dir / subdir
        d.mkdir(parents=True, exist_ok=True)
        (d / "styles.xml").write_text(body, encoding="utf-8")
    xml_dir = res_dir / "xml"
    xml_dir.mkdir(parents=True, exist_ok=True)
    (xml_dir / "backup_rules.xml").write_text(BACKUP_RULES_XML, encoding="utf-8")
    (xml_dir / "data_extraction_rules.xml").write_text(DATA_EXTRACTION_RULES_XML, encoding="utf-8")
    (xml_dir / "network_security_config.xml").write_text(NETWORK_SECURITY_CONFIG_XML, encoding="utf-8")

    icon_gen_script = Path(__file__).resolve().parent / "generate_euv_icons.py"
    run_checked(
        [
            sys.executable,
            str(icon_gen_script),
            "--euv-root",
            str(euv_root),
            "--android-res",
            str(res_dir),
        ]
    )


def render_background_work_service_java() -> str:
    return f"""package {PACKAGE_ID};

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.Build;
import android.os.IBinder;
import android.util.Log;

public final class EuvBackgroundWorkService extends Service {{
    private static final String TAG = "euv-bg-service";
    private static final String CHANNEL_ID = "euv_agent_bg_work";
    private static final int NOTIFICATION_ID = 4101;
    private static volatile boolean running = false;

    public static void startIfNeeded(Context ctx) {{
        if (ctx == null || running) {{
            return;
        }}
        try {{
            Context appCtx = ctx.getApplicationContext();
            Intent intent = new Intent(appCtx, EuvBackgroundWorkService.class);
            if (Build.VERSION.SDK_INT >= 26) {{
                appCtx.startForegroundService(intent);
            }} else {{
                appCtx.startService(intent);
            }}
        }} catch (Throwable t) {{
            Log.w(TAG, "Foreground service start degraded gracefully: " + t.getMessage());
        }}
    }}

    public static void stopIfRunning(Context ctx) {{
        if (ctx == null) {{
            return;
        }}
        running = false;
        try {{
            Context appCtx = ctx.getApplicationContext();
            Intent intent = new Intent(appCtx, EuvBackgroundWorkService.class);
            appCtx.stopService(intent);
        }} catch (Throwable t) {{
            Log.w(TAG, "Foreground service stop skipped: " + t.getMessage());
        }}
    }}

    @Override
    public void onCreate() {{
        super.onCreate();
        promoteToForeground();
    }}

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {{
        running = true;
        promoteToForeground();
        return START_NOT_STICKY;
    }}

    @Override
    public void onDestroy() {{
        running = false;
        try {{
            stopForeground(STOP_FOREGROUND_REMOVE);
        }} catch (Throwable ignored) {{
        }}
        super.onDestroy();
    }}

    @Override
    public IBinder onBind(Intent intent) {{
        return null;
    }}

    private void promoteToForeground() {{
        try {{
            NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
            if (Build.VERSION.SDK_INT >= 26 && nm != null) {{
                NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID,
                    "Background Tasks",
                    NotificationManager.IMPORTANCE_LOW
                );
                channel.setDescription("Keeps active downloads and agent tasks running in background");
                channel.setShowBadge(false);
                nm.createNotificationChannel(channel);
            }}
            Intent launchIntent = new Intent(this, EuvActivity.class);
            launchIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            launchIntent.putExtra("euv_notification_route", "euv-agent://updates");
            int piFlags = PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE;
            PendingIntent pendingIntent = PendingIntent.getActivity(this, 0, launchIntent, piFlags);
            Notification.Builder nb = Build.VERSION.SDK_INT >= 26
                ? new Notification.Builder(this, CHANNEL_ID)
                : new Notification.Builder(this);
            Notification notification = nb
                .setSmallIcon(android.R.drawable.stat_sys_download)
                .setContentTitle("{APP_LABEL}")
                .setContentText("Background task in progress")
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setContentIntent(pendingIntent)
                .build();
            if (Build.VERSION.SDK_INT >= 29) {{
                startForeground(
                    NOTIFICATION_ID,
                    notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
                );
            }} else {{
                startForeground(NOTIFICATION_ID, notification);
            }}
            running = true;
        }} catch (Throwable t) {{
            Log.w(TAG, "promoteToForeground degraded gracefully: " + t.getMessage());
            running = false;
            try {{
                stopSelf();
            }} catch (Throwable ignored) {{
            }}
        }}
    }}
}}
"""


def render_screen_capture_service_java() -> str:
    return f"""package {PACKAGE_ID};

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.util.Log;
import java.util.concurrent.atomic.AtomicReference;

public final class EuvScreenCaptureService extends Service {{
    private static final String TAG = "euv-screen-service";
    private static final String CHANNEL_ID = "euv_agent_screen_share";
    private static final int NOTIFICATION_ID = 4102;
    private static volatile boolean running = false;
    private static final AtomicReference<Runnable> PENDING_READY_CALLBACK = new AtomicReference<>(null);

    public static boolean isRunning() {{
        return running;
    }}

    public static void startForProjection(Context ctx, Runnable onReady) {{
        if (ctx == null) {{
            return;
        }}
        if (running) {{
            if (onReady != null) {{
                new Handler(Looper.getMainLooper()).post(onReady);
            }}
            return;
        }}
        PENDING_READY_CALLBACK.set(onReady);
        try {{
            Context appCtx = ctx.getApplicationContext();
            Intent intent = new Intent(appCtx, EuvScreenCaptureService.class);
            if (Build.VERSION.SDK_INT >= 26) {{
                appCtx.startForegroundService(intent);
            }} else {{
                appCtx.startService(intent);
            }}
        }} catch (Throwable t) {{
            Log.w(TAG, "Screen capture foreground service start degraded: " + t.getMessage());
            Runnable cb = PENDING_READY_CALLBACK.getAndSet(null);
            if (cb != null) {{
                new Handler(Looper.getMainLooper()).post(cb);
            }}
        }}
    }}

    public static void stopIfRunning(Context ctx) {{
        PENDING_READY_CALLBACK.set(null);
        running = false;
        if (ctx == null) {{
            return;
        }}
        try {{
            Context appCtx = ctx.getApplicationContext();
            Intent intent = new Intent(appCtx, EuvScreenCaptureService.class);
            appCtx.stopService(intent);
        }} catch (Throwable t) {{
            Log.w(TAG, "Screen capture foreground service stop skipped: " + t.getMessage());
        }}
    }}

    @Override
    public void onCreate() {{
        super.onCreate();
        promoteToForeground();
    }}

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {{
        promoteToForeground();
        Runnable cb = PENDING_READY_CALLBACK.getAndSet(null);
        if (cb != null) {{
            new Handler(Looper.getMainLooper()).post(cb);
        }}
        return START_NOT_STICKY;
    }}

    @Override
    public void onDestroy() {{
        running = false;
        PENDING_READY_CALLBACK.set(null);
        try {{
            stopForeground(STOP_FOREGROUND_REMOVE);
        }} catch (Throwable ignored) {{
        }}
        super.onDestroy();
    }}

    @Override
    public IBinder onBind(Intent intent) {{
        return null;
    }}

    private void promoteToForeground() {{
        try {{
            NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
            if (Build.VERSION.SDK_INT >= 26 && nm != null) {{
                NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID,
                    "Screen Sharing",
                    NotificationManager.IMPORTANCE_LOW
                );
                channel.setDescription("Allows live screen sharing with the AI assistant");
                channel.setShowBadge(false);
                nm.createNotificationChannel(channel);
            }}
            Intent launchIntent = new Intent(this, EuvActivity.class);
            launchIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            launchIntent.putExtra("euv_notification_route", "euv-agent://chat");
            int piFlags = PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE;
            PendingIntent pendingIntent = PendingIntent.getActivity(this, 1, launchIntent, piFlags);
            Notification.Builder nb = Build.VERSION.SDK_INT >= 26
                ? new Notification.Builder(this, CHANNEL_ID)
                : new Notification.Builder(this);
            Notification notification = nb
                .setSmallIcon(android.R.drawable.ic_menu_view)
                .setContentTitle("{APP_LABEL}")
                .setContentText("Screen sharing active")
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setContentIntent(pendingIntent)
                .build();
            if (Build.VERSION.SDK_INT >= 29) {{
                startForeground(
                    NOTIFICATION_ID,
                    notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION
                );
            }} else {{
                startForeground(NOTIFICATION_ID, notification);
            }}
            running = true;
        }} catch (Throwable t) {{
            Log.w(TAG, "Screen capture promoteToForeground degraded: " + t.getMessage());
            running = false;
            try {{
                stopSelf();
            }} catch (Throwable ignored) {{
            }}
        }}
    }}
}}
"""


def generate_host_project(
    repo_root: Path,
    euv_root: Path,
    build_dir: Path,
    version: str,
    version_code: int,
    api_level: str,
    render_mode: str,
) -> None:
    tmpl_dir = euv_root / "cli" / "src" / "builder" / "android"
    host_lib_tmpl = (tmpl_dir / "host_lib.rs.tmpl").read_text(encoding="utf-8")
    bridge_java_tmpl = (tmpl_dir / "euv_native_bridge.java.tmpl").read_text(encoding="utf-8")
    activity_java_tmpl = (tmpl_dir / "euv_activity.java.tmpl").read_text(encoding="utf-8")

    host_lib_rs = host_lib_tmpl
    showcase_import = (
        "use euv_showcase::ShowcaseState;"
        if "use euv_showcase::ShowcaseState;" in host_lib_rs
        else "use euv_example::ShowcaseState;"
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        showcase_import,
        "use euv_agent_app::{\n    AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED, AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED,\n    AGENT_GUEST_CHANNEL_MOBILE_VISION_FRAME, AGENT_GUEST_CHANNEL_MOBILE_WORKSPACE_PICKED,\n    AgentClientState, QrCodeMatrix, VoiceEngineHandle,\n};",
        "host_lib import",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    state: ShowcaseState," if "    state: ShowcaseState," in host_lib_rs else "    _state: ShowcaseState,",
        "    state: AgentClientState,",
        "host_lib state field",
    )
    if "        _state: state," in host_lib_rs:
        host_lib_rs = replace_exact(
            host_lib_rs,
            "        _state: state,",
            "        state,",
            "host_lib state init",
        )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    let Ok((mut app, state)) = ShowcaseState::create_app_for_platform(",
        "    register_android_voice_hooks(env, cls);\n    let Ok((mut app, state)) = AgentClientState::create_app_for_mobile_host(",
        "host_lib create call",
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "impl Drop for EuvAndroidHandle {\n    fn drop(&mut self) {",
        "impl Drop for EuvAndroidHandle {\n    fn drop(&mut self) {\n        self.state.disconnect_hot_updates();\n        self.state.flush_persistent_state_for_lifecycle();\n        self.state.stop_local_peer_host();",
        "host_lib drop hook",
    )
    needs_frame_old = (
        "        || h.app.has_pending_work()\n        || h.state.has_pending_async_work()\n        || Context::is_frame_needed()"
        if "|| h.state.has_pending_async_work()" in host_lib_rs
        else "        || h.app.has_pending_work()\n        || Context::is_frame_needed()"
    )
    host_lib_rs = replace_exact(
        host_lib_rs,
        needs_frame_old,
        "        || h.app.has_pending_work()\n        || h.state.should_pump_mobile_frame()\n        || Context::is_frame_needed()",
        "host_lib needs_frame poll",
    )
    if "h.state.poll_async_loads()" in host_lib_rs:
        host_lib_rs = host_lib_rs.replace("h.state.poll_async_loads()", "h.state.poll_mobile_runtime()")
    else:
        host_lib_rs = replace_exact(
            host_lib_rs,
            "    let step_res = h.app.step_game_frame(dt.clamp(1.0e-5, 0.05));",
            "    let _: bool = h.state.poll_mobile_runtime();\n    let step_res = h.app.step_game_frame(dt.clamp(1.0e-5, 0.05));",
            "host_lib surface step poll",
        )
        host_lib_rs = replace_exact(
            host_lib_rs,
            "        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);\n        h.app.step_game_frame(dt.clamp(1.0e-5, 0.05))",
            "        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);\n        let _: bool = h.state.poll_mobile_runtime();\n        h.app.step_game_frame(dt.clamp(1.0e-5, 0.05))",
            "host_lib direct/int step poll",
        )
    host_lib_rs = replace_exact(
        host_lib_rs,
        "    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };\n    h.app.dispatch_system_event(ev);",
        (
            "    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };\n"
            "    h.app.dispatch_system_event(ev);\n"
            "    if tag == 3 {\n"
            "        let _: bool = AgentClientState::on_mobile_foreground_resume(&h.state);\n"
            "    } else if tag == 4 || tag == 5 || tag == 6 {\n"
            "        h.state.on_mobile_background_pause();\n"
            "    }"
        ),
        "host_lib foreground lifecycle flush",
    )
    if "last_guest_updater_sync: Option<GuestUpdaterSyncState>," in host_lib_rs:
        host_lib_rs = replace_exact(
            host_lib_rs,
            "    last_guest_updater_sync: Option<GuestUpdaterSyncState>,",
            "    last_guest_updater_sync: Option<(String, GuestUpdaterSyncState)>,",
            "host_lib guest updater sync field",
        )
        host_lib_rs = replace_exact(
            host_lib_rs,
            (
                "fn sync_android_guest_updater(h: &mut EuvAndroidHandle) {\n"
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
                "fn sync_android_guest_updater(h: &mut EuvAndroidHandle) {\n"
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
            "host_lib guest updater sync key",
        )
    host_lib_rs = host_lib_rs + """

static VOICE_PLAY_WAV_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_STOP_WAV_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_TTS_SPEAK_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_TTS_STOP_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_IS_SPEAKING_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_STT_FILE_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_GET_AUDIO_ROUTE_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_SET_AUDIO_ROUTE_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_PCM_START_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_PCM_READ_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static VOICE_PCM_STOP_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

fn with_android_voice_jni<T, F>(f: F) -> Option<T>
where
    F: FnOnce(JniEnv, JClass) -> T,
{
    let cls_ptr: JClass = BRIDGE_CLASS_REF.load(Ordering::Acquire);
    if cls_ptr.is_null() {
        return None;
    }
    let active_env: *mut c_void = ACTIVE_JNI_ENV.with(Cell::get);
    if !active_env.is_null() {
        return Some(f(active_env.cast(), cls_ptr));
    }
    let vm_raw: *mut c_void = JAVA_VM_REF.load(Ordering::Acquire);
    if vm_raw.is_null() {
        return None;
    }
    let vm: *mut *const JniInvokeInterface = vm_raw.cast();
    unsafe {
        let invoke: &JniInvokeInterface = &*(*vm);
        let mut env_out: *mut c_void = std::ptr::null_mut();
        let status: i32 = (invoke.get_env)(vm, &mut env_out, JNI_VERSION_1_6);
        if status == JNI_OK && !env_out.is_null() {
            return Some(f(env_out.cast(), cls_ptr));
        }
        if status == JNI_EDETACHED {
            let mut attached_env: JniEnv = std::ptr::null_mut();
            if (invoke.attach_current_thread)(vm, &mut attached_env, std::ptr::null_mut()) == JNI_OK
                && !attached_env.is_null()
            {
                let res: T = f(attached_env, cls_ptr);
                let _: i32 = (invoke.detach_current_thread)(vm);
                return Some(res);
            }
        }
    }
    None
}

fn android_voice_play_wav_hook(audio_path: &std::path::Path) -> Result<(), String> {
    let mid: JMethodId = VOICE_PLAY_WAV_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return Err("Android playAndroidWavFile JNI hook unavailable".to_string());
    }
    let path_str: String = audio_path.to_string_lossy().into_owned();
    let c_path: CString = CString::new(path_str).map_err(|err| err.to_string())?;
    let played: bool = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let j_path: JObject = (table.new_string_utf)(env, c_path.as_ptr());
        if jni_clear_pending_exception(env) || j_path.is_null() {
            return false;
        }
        let args: [JValue; 1] = [JValue { l: j_path }];
        let ok: u8 = (table.call_static_boolean_method_a)(env, cls, mid, args.as_ptr());
        let threw: bool = jni_clear_pending_exception(env);
        (table.delete_local_ref)(env, j_path);
        !threw && ok != 0
    })
    .unwrap_or(false);
    if played {
        Ok(())
    } else {
        Err("Android MediaPlayer failed to play synthesized audio".to_string())
    }
}

fn android_voice_tts_speak_hook(text: &str, voice: &str, rate: f32) -> Result<(), String> {
    let mid: JMethodId = VOICE_TTS_SPEAK_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return Err("Android TextToSpeech JNI hook unavailable".to_string());
    }
    let c_text: CString = CString::new(text).map_err(|err| err.to_string())?;
    let c_voice: CString = CString::new(voice).map_err(|err| err.to_string())?;
    let spoke: bool = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let j_text: JObject = (table.new_string_utf)(env, c_text.as_ptr());
        if jni_clear_pending_exception(env) || j_text.is_null() {
            return false;
        }
        let j_voice: JObject = (table.new_string_utf)(env, c_voice.as_ptr());
        if jni_clear_pending_exception(env) || j_voice.is_null() {
            (table.delete_local_ref)(env, j_text);
            return false;
        }
        let args: [JValue; 3] = [
            JValue { l: j_text },
            JValue { l: j_voice },
            JValue { f: rate },
        ];
        let ok: u8 = (table.call_static_boolean_method_a)(env, cls, mid, args.as_ptr());
        let threw: bool = jni_clear_pending_exception(env);
        (table.delete_local_ref)(env, j_text);
        (table.delete_local_ref)(env, j_voice);
        !threw && ok != 0
    })
    .unwrap_or(false);
    if spoke {
        Ok(())
    } else {
        Err("Android TextToSpeech failed to speak utterance".to_string())
    }
}

fn android_voice_stop_hook() {
    let stop_tts_mid: JMethodId = VOICE_TTS_STOP_METHOD.load(Ordering::Acquire);
    let stop_wav_mid: JMethodId = VOICE_STOP_WAV_METHOD.load(Ordering::Acquire);
    let _: Option<()> = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        if !stop_tts_mid.is_null() {
            let _: u8 = (table.call_static_boolean_method_a)(env, cls, stop_tts_mid, std::ptr::null());
            let _: bool = jni_clear_pending_exception(env);
        }
        if !stop_wav_mid.is_null() {
            let _: u8 = (table.call_static_boolean_method_a)(env, cls, stop_wav_mid, std::ptr::null());
            let _: bool = jni_clear_pending_exception(env);
        }
    });
}

fn android_voice_is_speaking_hook() -> bool {
    let mid: JMethodId = VOICE_IS_SPEAKING_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return false;
    }
    with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let ok: u8 = (table.call_static_boolean_method_a)(env, cls, mid, std::ptr::null());
        let threw: bool = jni_clear_pending_exception(env);
        !threw && ok != 0
    })
    .unwrap_or(false)
}

fn android_voice_stt_transcribe_hook(
    audio_path: &std::path::Path,
    language: &str,
) -> Result<String, String> {
    let mid: JMethodId = VOICE_STT_FILE_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return Err("Android SpeechRecognizer JNI hook unavailable".to_string());
    }
    let path_str: String = audio_path.to_string_lossy().into_owned();
    let c_path: CString = CString::new(path_str).map_err(|err| err.to_string())?;
    let c_lang: CString = CString::new(language).map_err(|err| err.to_string())?;
    let raw_bytes: Vec<u8> = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let j_path: JObject = (table.new_string_utf)(env, c_path.as_ptr());
        if jni_clear_pending_exception(env) || j_path.is_null() {
            return Vec::new();
        }
        let j_lang: JObject = (table.new_string_utf)(env, c_lang.as_ptr());
        if jni_clear_pending_exception(env) || j_lang.is_null() {
            (table.delete_local_ref)(env, j_path);
            return Vec::new();
        }
        let args: [JValue; 2] = [JValue { l: j_path }, JValue { l: j_lang }];
        let arr: JByteArray = (table.call_static_object_method_a)(env, cls, mid, args.as_ptr());
        let threw: bool = jni_clear_pending_exception(env);
        (table.delete_local_ref)(env, j_path);
        (table.delete_local_ref)(env, j_lang);
        if threw || arr.is_null() {
            return Vec::new();
        }
        let len: i32 = (table.get_array_length)(env, arr);
        let mut buf: Vec<u8> = Vec::new();
        if len > 0 {
            buf.resize(len as usize, 0);
            (table.get_byte_array_region)(env, arr, 0, len, buf.as_mut_ptr().cast::<i8>());
            let _: bool = jni_clear_pending_exception(env);
        }
        (table.delete_local_ref)(env, arr);
        buf
    })
    .unwrap_or_default();
    let payload: String = String::from_utf8_lossy(&raw_bytes).into_owned();
    if let Some(ok_text) = payload.strip_prefix("OK:") {
        Ok(ok_text.trim().to_string())
    } else if let Some(err_text) = payload.strip_prefix("ERR:") {
        Err(err_text.trim().to_string())
    } else {
        Err("Android SpeechRecognizer returned empty response".to_string())
    }
}

unsafe fn jni_read_utf_string(env: JniEnv, j_str: JObject) -> String {
    if env.is_null() || j_str.is_null() {
        return String::new();
    }
    unsafe {
        let vtable: *const *const std::ffi::c_void = (*env).cast::<*const std::ffi::c_void>();
        let get_utf_ptr: *const std::ffi::c_void = *vtable.add(169);
        let release_utf_ptr: *const std::ffi::c_void = *vtable.add(170);
        if get_utf_ptr.is_null() || release_utf_ptr.is_null() {
            return String::new();
        }
        let get_utf: unsafe extern "C" fn(JniEnv, JObject, *mut u8) -> *const std::ffi::c_char =
            std::mem::transmute(get_utf_ptr);
        let release_utf: unsafe extern "C" fn(JniEnv, JObject, *const std::ffi::c_char) =
            std::mem::transmute(release_utf_ptr);
        let chars: *const std::ffi::c_char = get_utf(env, j_str, std::ptr::null_mut());
        if chars.is_null() {
            return String::new();
        }
        let text: String = std::ffi::CStr::from_ptr(chars)
            .to_string_lossy()
            .trim()
            .to_string();
        release_utf(env, j_str, chars);
        text
    }
}

fn android_voice_get_audio_route_hook() -> Option<String> {
    let mid: JMethodId = VOICE_GET_AUDIO_ROUTE_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return None;
    }
    let route: String = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let j_str: JObject = (table.call_static_object_method_a)(env, cls, mid, std::ptr::null());
        let threw: bool = jni_clear_pending_exception(env);
        if threw || j_str.is_null() {
            return String::new();
        }
        let out: String = jni_read_utf_string(env, j_str);
        (table.delete_local_ref)(env, j_str);
        out
    })
    .unwrap_or_default();
    if route.is_empty() {
        None
    } else {
        Some(route)
    }
}

fn android_voice_set_audio_route_hook(route: &str) -> Option<String> {
    let mid: JMethodId = VOICE_SET_AUDIO_ROUTE_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return None;
    }
    let c_route: CString = CString::new(route).ok()?;
    let applied: String = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let j_route: JObject = (table.new_string_utf)(env, c_route.as_ptr());
        if jni_clear_pending_exception(env) || j_route.is_null() {
            return String::new();
        }
        let args: [JValue; 1] = [JValue { l: j_route }];
        let j_res: JObject = (table.call_static_object_method_a)(env, cls, mid, args.as_ptr());
        let threw: bool = jni_clear_pending_exception(env);
        (table.delete_local_ref)(env, j_route);
        if threw || j_res.is_null() {
            return String::new();
        }
        let out: String = jni_read_utf_string(env, j_res);
        (table.delete_local_ref)(env, j_res);
        out
    })
    .unwrap_or_default();
    if applied.is_empty() {
        Some(route.to_string())
    } else {
        Some(applied)
    }
}

fn android_voice_pcm_start_hook() -> Result<(), String> {
    let mid: JMethodId = VOICE_PCM_START_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return Err("Android live AudioRecord PCM hook unavailable".to_string());
    }
    let ok: bool = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let res: u8 = (table.call_static_boolean_method_a)(env, cls, mid, std::ptr::null());
        let threw: bool = jni_clear_pending_exception(env);
        !threw && res != 0
    })
    .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err("Android AudioRecord failed to start live microphone capture (check RECORD_AUDIO permission)".to_string())
    }
}

fn android_voice_pcm_read_hook(max_samples: usize) -> Result<Vec<i16>, String> {
    let mid: JMethodId = VOICE_PCM_READ_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return Err("Android live AudioRecord PCM read hook unavailable".to_string());
    }
    let cap: i32 = max_samples.clamp(1, 8192) as i32;
    let raw_bytes: Vec<u8> = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let args: [JValue; 1] = [JValue { i: cap }];
        let arr: JByteArray = (table.call_static_object_method_a)(env, cls, mid, args.as_ptr());
        let threw: bool = jni_clear_pending_exception(env);
        if threw || arr.is_null() {
            return Vec::new();
        }
        let len: i32 = (table.get_array_length)(env, arr);
        let mut buf: Vec<u8> = Vec::new();
        if len > 0 {
            buf.resize(len as usize, 0);
            (table.get_byte_array_region)(env, arr, 0, len, buf.as_mut_ptr().cast::<i8>());
            let _: bool = jni_clear_pending_exception(env);
        }
        (table.delete_local_ref)(env, arr);
        buf
    })
    .unwrap_or_default();
    let sample_count: usize = raw_bytes.len() / 2;
    let mut out: Vec<i16> = Vec::with_capacity(sample_count);
    for pair in raw_bytes[..sample_count * 2].chunks_exact(2) {
        out.push(i16::from_le_bytes([pair[0], pair[1]]));
    }
    Ok(out)
}

fn android_voice_pcm_stop_hook() {
    let mid: JMethodId = VOICE_PCM_STOP_METHOD.load(Ordering::Acquire);
    if mid.is_null() {
        return;
    }
    let _: Option<()> = with_android_voice_jni(|env: JniEnv, cls: JClass| unsafe {
        let table: &JniNativeInterface = &*(*env);
        let _: u8 = (table.call_static_boolean_method_a)(env, cls, mid, std::ptr::null());
        let _: bool = jni_clear_pending_exception(env);
    });
}

fn register_android_voice_hooks(env: JniEnv, cls: JClass) {
    if env.is_null() || cls.is_null() {
        return;
    }
    let global_cls: JClass = BRIDGE_CLASS_REF.load(Ordering::Acquire);
    let target_cls: JClass = if global_cls.is_null() { cls } else { global_cls };
    unsafe {
        let table: &JniNativeInterface = &*(*env);
        let play_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"playAndroidWavFile".as_ptr(),
            c"(Ljava/lang/String;)Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let stop_wav_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"stopAndroidWavPlayback".as_ptr(),
            c"()Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let speak_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"speakAndroidTts".as_ptr(),
            c"(Ljava/lang/String;Ljava/lang/String;F)Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let stop_tts_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"stopAndroidTts".as_ptr(),
            c"()Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let is_spk_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"isAndroidVoiceSpeaking".as_ptr(),
            c"()Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let stt_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"transcribeAndroidAudioFile".as_ptr(),
            c"(Ljava/lang/String;Ljava/lang/String;)[B".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let get_route_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"getActiveAudioOutputRoute".as_ptr(),
            c"()Ljava/lang/String;".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let set_route_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"setAudioOutputRoute".as_ptr(),
            c"(Ljava/lang/String;)Ljava/lang/String;".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let pcm_start_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"startAndroidLivePcmCapture".as_ptr(),
            c"()Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let pcm_read_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"readAndroidLivePcmFrame".as_ptr(),
            c"(I)[B".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        let pcm_stop_mid: JMethodId = (table.get_static_method_id)(
            env,
            target_cls,
            c"stopAndroidLivePcmCapture".as_ptr(),
            c"()Z".as_ptr(),
        );
        let _: bool = jni_clear_pending_exception(env);
        if !play_mid.is_null() {
            VOICE_PLAY_WAV_METHOD.store(play_mid, Ordering::Release);
        }
        if !stop_wav_mid.is_null() {
            VOICE_STOP_WAV_METHOD.store(stop_wav_mid, Ordering::Release);
        }
        if !speak_mid.is_null() {
            VOICE_TTS_SPEAK_METHOD.store(speak_mid, Ordering::Release);
        }
        if !stop_tts_mid.is_null() {
            VOICE_TTS_STOP_METHOD.store(stop_tts_mid, Ordering::Release);
        }
        if !is_spk_mid.is_null() {
            VOICE_IS_SPEAKING_METHOD.store(is_spk_mid, Ordering::Release);
        }
        if !stt_mid.is_null() {
            VOICE_STT_FILE_METHOD.store(stt_mid, Ordering::Release);
        }
        if !get_route_mid.is_null() {
            VOICE_GET_AUDIO_ROUTE_METHOD.store(get_route_mid, Ordering::Release);
        }
        if !set_route_mid.is_null() {
            VOICE_SET_AUDIO_ROUTE_METHOD.store(set_route_mid, Ordering::Release);
        }
        if !pcm_start_mid.is_null() {
            VOICE_PCM_START_METHOD.store(pcm_start_mid, Ordering::Release);
        }
        if !pcm_read_mid.is_null() {
            VOICE_PCM_READ_METHOD.store(pcm_read_mid, Ordering::Release);
        }
        if !pcm_stop_mid.is_null() {
            VOICE_PCM_STOP_METHOD.store(pcm_stop_mid, Ordering::Release);
        }
    }
    VoiceEngineHandle::register_native_bridge_hooks(
        Some(std::sync::Arc::new(android_voice_play_wav_hook)),
        Some(std::sync::Arc::new(android_voice_tts_speak_hook)),
        Some(std::sync::Arc::new(android_voice_stop_hook)),
    );
    VoiceEngineHandle::register_native_extended_hooks(
        Some(std::sync::Arc::new(android_voice_is_speaking_hook)),
        Some(std::sync::Arc::new(android_voice_stt_transcribe_hook)),
    );
    VoiceEngineHandle::register_platform_audio_output_route_hooks_str(
        Some(std::sync::Arc::new(android_voice_get_audio_route_hook)),
        Some(std::sync::Arc::new(android_voice_set_audio_route_hook)),
    );
    VoiceEngineHandle::register_native_mic_pcm_hooks(
        Some(std::sync::Arc::new(android_voice_pcm_start_hook)),
        Some(std::sync::Arc::new(android_voice_pcm_read_hook)),
        Some(std::sync::Arc::new(android_voice_pcm_stop_hook)),
    );
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeHasActiveBackgroundWork(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
        if AgentClientState::has_mobile_background_work(&h.state) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeOnForegroundResume(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        if AgentClientState::on_mobile_foreground_resume(&h.state) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativePollBackgroundWork(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        let _: bool = h.state.poll_mobile_runtime();
        if AgentClientState::has_mobile_background_work(&h.state) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeOnWorkspaceDirectoryPicked(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    utf8_bytes: JByteArray,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        let picked: String = read_jni_utf8(env, utf8_bytes).unwrap_or_default();
        if h.app.is_guest_hot_swap_active() {
            let _: bool = h.app.push_guest_custom_event(
                AGENT_GUEST_CHANNEL_MOBILE_WORKSPACE_PICKED,
                picked.as_bytes().to_vec(),
            );
        }
        if AgentClientState::on_mobile_workspace_directory_picked(&h.state, &picked) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeOnQrCodeScanned(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    utf8_bytes: JByteArray,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        let payload: String = read_jni_utf8(env, utf8_bytes).unwrap_or_default();
        if h.app.is_guest_hot_swap_active() {
            let _: bool = h.app.push_guest_custom_event(
                AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED,
                payload.as_bytes().to_vec(),
            );
        }
        if AgentClientState::on_mobile_qr_code_scanned(&h.state, &payload) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeOnPersistentStorageReady(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    utf8_bytes: JByteArray,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        let persistent_home: String = read_jni_utf8(env, utf8_bytes).unwrap_or_default();
        if AgentClientState::on_mobile_persistent_storage_ready(&h.state, &persistent_home) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeOnVisionFrameCaptured(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    source_bytes: JByteArray,
    facing_bytes: JByteArray,
    base64_jpeg_bytes: JByteArray,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        let source: String = read_jni_utf8(env, source_bytes).unwrap_or_default();
        let facing: String = read_jni_utf8(env, facing_bytes).unwrap_or_default();
        let base64_jpeg: String = read_jni_utf8(env, base64_jpeg_bytes).unwrap_or_default();
        if h.app.is_guest_hot_swap_active() {
            let combined: String = format!("{source}\n{facing}\n{base64_jpeg}");
            let _: bool = h.app.push_guest_custom_event(
                AGENT_GUEST_CHANNEL_MOBILE_VISION_FRAME,
                combined.into_bytes(),
            );
        }
        if AgentClientState::on_mobile_vision_frame_captured(&h.state, &source, &facing, &base64_jpeg) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeOnAttachmentPicked(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    path_bytes: JByteArray,
) -> i32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if ptr == 0 {
            return 0;
        }
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
        let path: String = read_jni_utf8(env, path_bytes).unwrap_or_default();
        if h.app.is_guest_hot_swap_active() {
            let _: bool = h.app.push_guest_custom_event(
                AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED,
                path.as_bytes().to_vec(),
            );
        }
        if AgentClientState::on_mobile_attachment_picked(&h.state, &path) {
            1
        } else {
            0
        }
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_dev_euv_showcase_EuvNativeBridge_nativeDecodeQrLumaFrame(
    env: JniEnv,
    _cls: JObject,
    width: i32,
    height: i32,
    y_bytes: JByteArray,
) -> JObject {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if env.is_null() || y_bytes.is_null() || width <= 0 || height <= 0 {
            return std::ptr::null_mut();
        }
        let table: &JniNativeInterface = unsafe { &*(*env) };
        let len: i32 = unsafe { (table.get_array_length)(env, y_bytes) };
        let need: usize = (width as usize).saturating_mul(height as usize);
        if len <= 0 || (len as usize) < need {
            return std::ptr::null_mut();
        }
        let mut buf: Vec<u8> = vec![0u8; need];
        unsafe {
            (table.get_byte_array_region)(env, y_bytes, 0, need as i32, buf.as_mut_ptr().cast::<i8>());
            let _: bool = jni_clear_pending_exception(env);
        }
        let Some(decoded) = QrCodeMatrix::decode_luma_u8(width as usize, height as usize, &buf) else {
            return std::ptr::null_mut();
        };
        let Ok(c_str) = CString::new(decoded) else {
            return std::ptr::null_mut();
        };
        unsafe { (table.new_string_utf)(env, c_str.as_ptr()) }
    }))
    .unwrap_or(std::ptr::null_mut())
}
"""
    jni_pkg_prefix = f"Java_{PACKAGE_ID.replace('.', '_')}_EuvNativeBridge_"
    host_lib_rs = host_lib_rs.replace("Java_dev_euv_showcase_EuvNativeBridge_", jni_pkg_prefix)

    for forbidden in ("euv_example", "euv_showcase", "ShowcaseState", "create_showcase_app_for_platform", "Java_dev_euv_showcase_"):
        if forbidden in host_lib_rs:
            raise RuntimeError(f"Unpatched showcase symbol {forbidden!r} remained in generated host lib.rs")

    bridge_java = bridge_java_tmpl
    bridge_java = replace_exact(bridge_java, "package dev.euv.showcase;", f"package {PACKAGE_ID};", "bridge package")
    bridge_java = replace_exact(
        bridge_java,
        'System.loadLibrary("euv_android_host");',
        f'System.loadLibrary("{HOST_LIB_STEM}");',
        "bridge loadLibrary",
    )
    bridge_java = bridge_java.replace('"Euv Studio"', f'"{APP_LABEL}"')
    bridge_java = replace_exact(
        bridge_java,
        "    public static boolean requestFrameWakeup() {",
        (
            "    public static boolean hasRecordAudioPermission() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).hasRecordAudioPermission();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean requestRecordAudioPermission() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            EuvActivity host = (EuvActivity) act;\n"
            "            host.runOnUiThread(host::ensureRecordAudioPermission);\n"
            "            return true;\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean requestAndroidAttachmentPicker() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            EuvActivity host = (EuvActivity) act;\n"
            "            host.runOnUiThread(host::launchAttachmentPicker);\n"
            "            return true;\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static String pollAndroidPickedAttachmentPath() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).pollPickedAttachmentPath();\n"
            "        }\n"
            '        return "";\n'
            "    }\n\n"
            "    public static boolean shareTextOrFile(String title, String content, String filePath) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            EuvActivity host = (EuvActivity) act;\n"
            "            host.runOnUiThread(() -> host.shareTextOrFile(title, content, filePath));\n"
            "            return true;\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean startAndroidMicRecording(String wavPath) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).startAndroidMicRecording(wavPath);\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean stopAndroidMicRecording() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).stopAndroidMicRecording();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean playAndroidWavFile(String wavPath) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).playAndroidWavFile(wavPath);\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean stopAndroidWavPlayback() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).stopAndroidWavPlayback();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean speakAndroidTts(String text, String voice, float rate) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).speakAndroidTts(text, voice, rate);\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean stopAndroidTts() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).stopAndroidTts();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean isAndroidVoiceSpeaking() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).isAndroidVoiceSpeaking();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static byte[] transcribeAndroidAudioFile(String wavPath, String lang) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).transcribeAndroidAudioFile(wavPath, lang);\n"
            "        }\n"
            '        return "ERR:Android activity unavailable for speech recognition".getBytes(java.nio.charset.StandardCharsets.UTF_8);\n'
            "    }\n\n"
            "    public static String getActiveAudioOutputRoute() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).getActiveAudioOutputRoute();\n"
            "        }\n"
            '        return "speaker";\n'
            "    }\n\n"
            "    public static String setAudioOutputRoute(String route) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).setAudioOutputRoute(route);\n"
            "        }\n"
            '        return "speaker";\n'
            "    }\n\n"
            "    public static boolean startAndroidLivePcmCapture() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).startAndroidLivePcmCapture();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static byte[] readAndroidLivePcmFrame(int maxSamples) {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).readAndroidLivePcmFrame(maxSamples);\n"
            "        }\n"
            "        return new byte[0];\n"
            "    }\n\n"
            "    public static boolean stopAndroidLivePcmCapture() {\n"
            "        Activity act = currentHostActivity();\n"
            "        if (act instanceof EuvActivity && !act.isFinishing() && !act.isDestroyed()) {\n"
            "            return ((EuvActivity) act).stopAndroidLivePcmCapture();\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    public static boolean requestFrameWakeup() {"
        ),
        "bridge audio permission helpers",
    )
    bridge_java = replace_exact(
        bridge_java,
        '                    case "permission": {',
        (
            '                    case "record_audio": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).ensureRecordAudioPermission();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "pick_directory": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).launchWorkspaceDirectoryPicker();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "scan_qr": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).launchQrCodeScanner();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "euv.agent.grant_persistent_storage":\n'
            '                    case "grant_persistent_storage": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).requestPersistentStorageAccess();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "capture_camera": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).captureCameraFrame(arg1);\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "capture_screen": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).captureScreenFrame();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "pick_attachment": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).launchAttachmentPicker();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "share_text": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            '                            ((EuvActivity) act).shareTextOrFile(arg1, arg2, "");\n'
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "mic_record_start": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).startAndroidMicRecording(arg1);\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "mic_record_stop": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).stopAndroidMicRecording();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "play_wav": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).playAndroidWavFile(arg1);\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "stop_wav": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).stopAndroidWavPlayback();\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "set_audio_route": {\n'
            "                        if (act instanceof EuvActivity) {\n"
            "                            ((EuvActivity) act).setAudioOutputRoute(arg1);\n"
            "                        }\n"
            "                        break;\n"
            "                    }\n"
            '                    case "permission": {'
        ),
        "bridge record_audio and pick_directory actions",
    )
    bridge_java = replace_exact(
        bridge_java,
        "    public static native int nativeGetHeight(long handle);\n}",
        (
            "    public static native int nativeGetHeight(long handle);\n"
            "    public static native int nativeHasActiveBackgroundWork(long handle);\n"
            "    public static native int nativeOnForegroundResume(long handle);\n"
            "    public static native int nativePollBackgroundWork(long handle);\n"
            "    public static native int nativeOnWorkspaceDirectoryPicked(long handle, byte[] utf8Bytes);\n"
            "    public static native int nativeOnQrCodeScanned(long handle, byte[] utf8Bytes);\n"
            "    public static native int nativeOnPersistentStorageReady(long handle, byte[] utf8Bytes);\n"
            "    public static native int nativeOnVisionFrameCaptured(long handle, byte[] sourceUtf8, byte[] facingUtf8, byte[] base64JpegUtf8);\n"
            "    public static native int nativeOnAttachmentPicked(long handle, byte[] pathUtf8);\n"
            "    public static native String nativeDecodeQrLumaFrame(int width, int height, byte[] yBytes);\n"
            "}"
        ),
        "bridge background/resume/picker native declarations",
    )
    for imp in (
        "import android.app.PendingIntent;",
        "import android.content.pm.PackageInstaller;",
        "import java.io.FileInputStream;",
        "import java.io.FileOutputStream;",
        "import java.io.InputStream;",
        "import java.io.OutputStream;",
        "import java.net.HttpURLConnection;",
        "import java.net.URL;",
    ):
        if imp not in bridge_java:
            bridge_java = replace_exact(
                bridge_java,
                "import java.io.File;",
                f"{imp}\nimport java.io.File;",
                f"bridge import {imp}",
            )
    if "DOWNLOAD_CHANNEL_ID" not in bridge_java:
        bridge_java = replace_exact(
            bridge_java,
            '    private static final String CHANNEL_ID = "euv_native_alerts";',
            '    private static final String CHANNEL_ID = "euv_native_alerts";\n    private static final String DOWNLOAD_CHANNEL_ID = "euv_downloads";',
            "bridge download channel id",
        )
    if 'case "notify_progress":' not in bridge_java:
        bridge_java = replace_exact(
            bridge_java,
            '                    case "permission": {',
            (
                '                    case "notify_progress": {\n'
                "                        NotificationManager nm = (NotificationManager) act.getSystemService(Context.NOTIFICATION_SERVICE);\n"
                "                        if (nm == null) { break; }\n"
                '                        String[] parts = a1.split("\\\\|", 5);\n'
                '                        String rawId = (parts.length > 0 && !parts[0].isEmpty()) ? parts[0] : "euv-update";\n'
                "                        int pct = -1;\n"
                "                        if (parts.length > 1) {\n"
                "                            try { pct = Integer.parseInt(parts[1]); } catch (NumberFormatException ignored) { pct = -1; }\n"
                "                        }\n"
                '                        String state = (parts.length > 2) ? parts[2] : "active";\n'
                '                        String targetRoute = (parts.length > 4) ? parts[3] : "";\n'
                '                        String title = (parts.length > 4 && !parts[4].isEmpty()) ? parts[4] : ((parts.length > 3 && !parts[3].isEmpty()) ? parts[3] : "Updating");\n'
                "                        int nid = 40000 + (rawId.hashCode() & 0x0FFF);\n"
                '                        if ("cancel".equals(state)) { nm.cancel(nid); break; }\n'
                '                        if (Build.VERSION.SDK_INT >= 26) {\n'
                '                            NotificationChannel ch = new NotificationChannel(DOWNLOAD_CHANNEL_ID, "Downloads & Updates", NotificationManager.IMPORTANCE_LOW);\n'
                "                            ch.setSound(null, null);\n"
                "                            ch.enableVibration(false);\n"
                "                            nm.createNotificationChannel(ch);\n"
                "                        }\n"
                '                        boolean ongoing = "active".equals(state);\n'
                "                        int icon = ongoing ? android.R.drawable.stat_sys_download : android.R.drawable.stat_sys_download_done;\n"
                "                        Intent launchIntent = new Intent(act, EuvActivity.class);\n"
                "                        launchIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);\n"
                '                        if (targetRoute != null && !targetRoute.isEmpty()) { launchIntent.putExtra("euv_notification_route", targetRoute); }\n'
                "                        int piFlags = PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE;\n"
                "                        PendingIntent pi = PendingIntent.getActivity(act, nid, launchIntent, piFlags);\n"
                "                        Notification.Builder b = (Build.VERSION.SDK_INT >= 26\n"
                "                            ? new Notification.Builder(act, DOWNLOAD_CHANNEL_ID)\n"
                "                            : new Notification.Builder(act))\n"
                "                            .setSmallIcon(icon).setContentTitle(title).setContentText(a2)\n"
                "                            .setContentIntent(pi)\n"
                "                            .setOnlyAlertOnce(true).setOngoing(ongoing).setAutoCancel(!ongoing);\n"
                "                        if (ongoing) { b.setProgress(100, pct >= 0 ? Math.min(100, pct) : 0, pct < 0); }\n"
                "                        nm.notify(nid, b.build());\n"
                "                        break;\n"
                "                    }\n"
                '                    case "permission": {'
            ),
            "bridge notify_progress fallback",
        )
    if 'case "install_package":' not in bridge_java:
        bridge_java = replace_exact(
            bridge_java,
            '                    case "permission": {',
            (
                '                    case "install_package": {\n'
                '                        if (!a1.toLowerCase().endsWith(".apk")) { break; }\n'
                "                        File apkFile = new File(a1);\n"
                "                        if (!apkFile.isFile()) { break; }\n"
                "                        if (Build.VERSION.SDK_INT >= 26 && !act.getPackageManager().canRequestPackageInstalls()) {\n"
                '                            Intent permIntent = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + act.getPackageName()));\n'
                "                            permIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);\n"
                "                            act.startActivity(permIntent);\n"
                '                            Toast.makeText(act, "Allow app installs, then tap Install Now", Toast.LENGTH_LONG).show();\n'
                "                            break;\n"
                "                        }\n"
                "                        final Activity installAct = act;\n"
                "                        final File sourceApk = apkFile;\n"
                "                        Thread installerThread = new Thread(() -> {\n"
                "                            PackageInstaller.Session session = null;\n"
                "                            boolean committed = false;\n"
                "                            try {\n"
                "                                PackageInstaller pi = installAct.getPackageManager().getPackageInstaller();\n"
                "                                PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);\n"
                "                                params.setSize(sourceApk.length());\n"
                "                                session = pi.openSession(pi.createSession(params));\n"
                "                                try (InputStream in = new FileInputStream(sourceApk);\n"
                '                                     OutputStream out = session.openWrite("base.apk", 0, sourceApk.length())) {\n'
                "                                    byte[] buf = new byte[32768];\n"
                "                                    int n;\n"
                "                                    while ((n = in.read(buf)) >= 0) { out.write(buf, 0, n); }\n"
                "                                    session.fsync(out);\n"
                "                                }\n"
                "                                Intent cb = new Intent(installAct, installAct.getClass());\n"
                '                                cb.setAction(installAct.getPackageName() + ".INSTALL_RESULT");\n'
                "                                cb.addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_NEW_TASK);\n"
                "                                int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);\n"
                "                                session.commit(PendingIntent.getActivity(installAct, 4099, cb, flags).getIntentSender());\n"
                "                                committed = true;\n"
                "                            } catch (Throwable err) {\n"
                '                                Log.w("euv-native", "APK install failed: " + err.getMessage());\n'
                "                            } finally {\n"
                "                                if (session != null) {\n"
                "                                    if (!committed) { try { session.abandon(); } catch (Throwable ignored) {} }\n"
                "                                    try { session.close(); } catch (Throwable ignored) {}\n"
                "                                }\n"
                "                            }\n"
                '                        }, "euv-apk-installer");\n'
                "                        installerThread.setDaemon(true);\n"
                "                        installerThread.start();\n"
                "                        break;\n"
                "                    }\n"
                '                    case "permission": {'
            ),
            "bridge install_package fallback",
        )
    if "public static byte[] httpDownloadResult(" not in bridge_java:
        raise RuntimeError(
            "Template missing euv v0.73.31 httpDownloadResult in euv_native_bridge.java.tmpl"
        )

    activity_java = activity_java_tmpl
    activity_java = replace_exact(activity_java, "package dev.euv.showcase;", f"package {PACKAGE_ID};", "activity package")
    activity_java = replace_exact(
        activity_java,
        "import android.view.WindowInsets;",
        (
            "import android.Manifest;\n"
            "import android.app.AlertDialog;\n"
            "import android.content.pm.PackageManager;\n"
            "import android.database.Cursor;\n"
            "import android.graphics.Bitmap;\n"
            "import android.graphics.ImageFormat;\n"
            "import android.hardware.camera2.CameraCaptureSession;\n"
            "import android.hardware.camera2.CameraCharacteristics;\n"
            "import android.hardware.camera2.CameraDevice;\n"
            "import android.hardware.camera2.CameraManager;\n"
            "import android.hardware.camera2.CaptureRequest;\n"
            "import android.hardware.display.DisplayManager;\n"
            "import android.hardware.display.VirtualDisplay;\n"
            "import android.app.AlertDialog;\n"
            "import android.content.SharedPreferences;\n"
            "import android.media.AudioAttributes;\n"
            "import android.media.AudioDeviceCallback;\n"
            "import android.media.AudioDeviceInfo;\n"
            "import android.media.AudioFocusRequest;\n"
            "import android.media.AudioFormat;\n"
            "import android.media.AudioManager;\n"
            "import android.media.AudioRecord;\n"
            "import android.media.audiofx.AcousticEchoCanceler;\n"
            "import android.media.audiofx.AutomaticGainControl;\n"
            "import android.media.audiofx.NoiseSuppressor;\n"
            "import android.media.Image;\n"
            "import android.media.ImageReader;\n"
            "import android.media.MediaPlayer;\n"
            "import android.media.MediaRecorder;\n"
            "import android.media.projection.MediaProjection;\n"
            "import android.media.projection.MediaProjectionManager;\n"
            "import android.net.Uri;\n"
            "import android.os.Environment;\n"
            "import android.os.Bundle;\n"
            "import android.os.Handler;\n"
            "import android.os.HandlerThread;\n"
            "import android.os.ParcelFileDescriptor;\n"
            "import android.provider.DocumentsContract;\n"
            "import android.provider.OpenableColumns;\n"
            "import android.provider.Settings;\n"
            "import android.speech.RecognitionListener;\n"
            "import android.speech.RecognizerIntent;\n"
            "import android.speech.SpeechRecognizer;\n"
            "import android.speech.tts.TextToSpeech;\n"
            "import android.speech.tts.Voice;\n"
            "import android.util.Base64;\n"
            "import android.util.DisplayMetrics;\n"
            "import android.view.PixelCopy;\n"
            "import android.view.SurfaceHolder;\n"
            "import android.view.SurfaceView;\n"
            "import android.view.WindowInsets;\n"
            "import android.view.WindowInsetsAnimation;\n"
            "import android.widget.EditText;\n"
            "import android.widget.LinearLayout;\n"
            "import java.io.ByteArrayOutputStream;\n"
            "import java.io.File;\n"
            "import java.io.FileInputStream;\n"
            "import java.io.FileOutputStream;\n"
            "import java.io.InputStream;\n"
            "import java.io.RandomAccessFile;\n"
            "import java.nio.ByteBuffer;\n"
            "import java.nio.charset.StandardCharsets;\n"
            "import java.util.ArrayList;\n"
            "import java.util.Collections;\n"
            "import java.util.List;\n"
            "import java.util.Locale;\n"
            "import java.util.Set;\n"
            "import java.util.concurrent.CountDownLatch;\n"
            "import java.util.concurrent.TimeUnit;\n"
            "import java.util.concurrent.atomic.AtomicBoolean;\n"
            "import java.util.concurrent.atomic.AtomicReference;"
        ),
        "activity window insets animation, picker and permission imports",
    )
    activity_java = activity_java.replace(
        "import android.view.WindowInsetsAnimation;\nimport android.view.WindowInsetsAnimation;\n",
        "import android.view.WindowInsetsAnimation;\n",
    )
    activity_java = replace_exact(
        activity_java,
        "    private static final long LAUNCH_HOLD_TIMEOUT_MS = 1200L;",
        (
            "    private static final long LAUNCH_HOLD_TIMEOUT_MS = 1200L;\n"
            "    private static final int REQ_RECORD_AUDIO_PERMISSION = 203;\n"
            "    private static final int REQ_PICK_WORKSPACE_DIR = 204;\n"
            "    private static final int REQ_CAMERA_FOR_QR_SCAN = 205;\n"
            "    private static final int REQ_SCAN_QR_CODE = 206;\n"
            "    private static final int REQ_LEGACY_STORAGE_PERMISSION = 207;\n"
            "    private static final int REQ_CAMERA_FOR_VISION = 208;\n"
            "    private static final int REQ_MEDIA_PROJECTION = 209;\n"
            "    private static final int REQ_PICK_ATTACHMENT = 210;\n"
            "    private static final int MAX_PICKED_ATTACHMENT_BYTES = 32 * 1024 * 1024;\n"
            '    private volatile String pendingVisionCameraFacing = "front";\n'
            "    private volatile String queuedVisionCameraFacing = null;\n"
            "    private final AtomicBoolean visionCameraBusy = new AtomicBoolean(false);\n"
            "    private final AtomicBoolean visionScreenBusy = new AtomicBoolean(false);\n"
            "    private MediaProjection activeMediaProjection = null;\n"
            "    private int mediaProjectionResultCode = 0;\n"
            "    private Intent mediaProjectionResultData = null;\n"
            "    private volatile boolean mediaProjectionRequestPending = false;\n"
            "    private volatile boolean mediaProjectionDeclined = false;\n"
            '    private final AtomicReference<String> pendingPickedAttachmentPath = new AtomicReference<>("");\n'
            "    private final Object micRecordLock = new Object();\n"
            "    private AudioRecord activeMicRecorder = null;\n"
            "    private final Object livePcmLock = new Object();\n"
            "    private AudioRecord activeLivePcmRecorder = null;\n"
            "    private AcousticEchoCanceler activeLiveAec = null;\n"
            "    private NoiseSuppressor activeLiveNs = null;\n"
            "    private AutomaticGainControl activeLiveAgc = null;\n"
            "    private volatile boolean livePcmActive = false;\n"
            "    private Thread activeMicThread = null;\n"
            "    private volatile boolean micRecordingActive = false;\n"
            "    private volatile String pendingMicWavPath = null;\n"
            "    private final Object wavPlayerLock = new Object();\n"
            "    private MediaPlayer activeWavPlayer = null;\n"
            "    private final Object androidTtsLock = new Object();\n"
            "    private final Object speechRecognizerLock = new Object();\n"
            "    private TextToSpeech androidTts = null;\n"
            "    private volatile boolean androidTtsReady = false;\n"
            "    private volatile CountDownLatch androidTtsInitLatch = null;\n"
            "    private Object activeAudioFocusRequest = null;\n"
            "    private AudioDeviceCallback activeAudioDeviceCallback = null;\n"
            "    private final AudioManager.OnAudioFocusChangeListener safeAudioFocusListener = focusChange -> {\n"
            "        try {\n"
            "            if (focusChange == AudioManager.AUDIOFOCUS_LOSS || focusChange == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {\n"
            "                stopAndroidWavPlayback();\n"
            "            }\n"
            "            EuvNativeBridge.requestFrameWakeup();\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "Audio focus callback handled safely: " + t.getMessage());\n'
            "        }\n"
            "    };\n"
            "    private static final long FOREGROUND_RESUME_FOLLOWUP_MS = 80L;\n"
            "    private static final long BACKGROUND_WORK_POLL_MS = 500L;\n"
            "    private volatile boolean persistentStorageActive = false;\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    private File canonicalPersistentRoot() {\n"
            "        File docsDir = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOCUMENTS);\n"
            '        return new File(docsDir, "EuvAgent");\n'
            "    }\n\n"
            "    public boolean hasPersistentStorageAccess() {\n"
            "        try {\n"
            "            if (Build.VERSION.SDK_INT >= 30) {\n"
            "                return Environment.isExternalStorageManager();\n"
            "            }\n"
            "            return checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;\n"
            "        } catch (Throwable ignored) {\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    private void copyFileAtomic(File src, File dst, byte[] buf) throws java.io.IOException {\n"
            '        File tmp = new File(dst.getParentFile(), dst.getName() + ".migrate.tmp");\n'
            "        try (FileInputStream in = new FileInputStream(src);\n"
            "             FileOutputStream out = new FileOutputStream(tmp)) {\n"
            "            int read;\n"
            "            while ((read = in.read(buf)) > 0) {\n"
            "                out.write(buf, 0, read);\n"
            "            }\n"
            "            out.flush();\n"
            "            try {\n"
            "                out.getFD().sync();\n"
            "            } catch (Throwable ignored) {}\n"
            "        } catch (java.io.IOException ioe) {\n"
            "            tmp.delete();\n"
            "            throw ioe;\n"
            "        }\n"
            "        long srcMtime = src.lastModified();\n"
            "        if (srcMtime > 0L) {\n"
            "            tmp.setLastModified(srcMtime);\n"
            "        }\n"
            "        if (!tmp.renameTo(dst)) {\n"
            "            tmp.delete();\n"
            '            throw new java.io.IOException("rename failed for " + dst.getName());\n'
            "        }\n"
            "    }\n\n"
            "    private void migrateDirectoryNonDestructive(File src, File dst) {\n"
            "        if (src == null || dst == null || !src.exists() || !src.isDirectory()) {\n"
            "            return;\n"
            "        }\n"
            "        if (src.getAbsolutePath().equals(dst.getAbsolutePath())) {\n"
            "            return;\n"
            "        }\n"
            "        if (!dst.exists() && !dst.mkdirs()) {\n"
            "            return;\n"
            "        }\n"
            "        File[] children = src.listFiles();\n"
            "        if (children == null) {\n"
            "            return;\n"
            "        }\n"
            "        byte[] buf = new byte[16384];\n"
            "        for (File child : children) {\n"
            "            if (child == null) {\n"
            "                continue;\n"
            "            }\n"
            "            String name = child.getName();\n"
            "            File target = new File(dst, name);\n"
            "            if (child.isDirectory()) {\n"
            "                migrateDirectoryNonDestructive(child, target);\n"
            "            } else if (child.isFile()) {\n"
            '                if (name.endsWith(".tmp") || name.endsWith(".part") || name.endsWith(".bak")) {\n'
            "                    continue;\n"
            "                }\n"
            "                if (target.exists() && target.isFile() && target.length() > 0L) {\n"
            "                    continue;\n"
            "                }\n"
            "                if (child.length() == 0L && target.exists() && target.isFile()) {\n"
            "                    continue;\n"
            "                }\n"
            "                try {\n"
            "                    copyFileAtomic(child, target, buf);\n"
            "                } catch (Throwable t) {\n"
            '                    Log.w("euv-storage", "Migration copy skipped for " + name + ": " + t.getMessage());\n'
            "                }\n"
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    private boolean canAccessAndWritePersistentDir(File dir) {\n"
            "        try {\n"
            "            if (dir == null) {\n"
            "                return false;\n"
            "            }\n"
            "            if (!dir.isDirectory() && !dir.mkdirs()) {\n"
            "                return false;\n"
            "            }\n"
            '            String[] criticalFiles = new String[] { "config.json", "secrets.json", "threads.json" };\n'
            "            for (String relName : criticalFiles) {\n"
            "                File existing = new File(dir, relName);\n"
            "                if (existing.exists() && existing.isFile()) {\n"
            "                    try (FileInputStream in = new FileInputStream(existing)) {\n"
            "                        in.read();\n"
            "                    }\n"
            '                    try (java.io.RandomAccessFile raf = new java.io.RandomAccessFile(existing, "rw")) {\n'
            "                        raf.length();\n"
            "                    }\n"
            "                }\n"
            "            }\n"
            '            File probe = new File(dir, ".euv_probe.tmp");\n'
            '            File probeDst = new File(dir, ".euv_probe.ok");\n'
            "            try (FileOutputStream seed = new FileOutputStream(probeDst)) {\n"
            "                seed.write(1);\n"
            "                seed.flush();\n"
            "            }\n"
            "            try (FileOutputStream out = new FileOutputStream(probe)) {\n"
            "                out.write(new byte[] { 2, 3 });\n"
            "                out.flush();\n"
            "                try {\n"
            "                    out.getFD().sync();\n"
            "                } catch (Throwable ignored) {}\n"
            "            }\n"
            "            boolean renamed = probe.renameTo(probeDst) && probeDst.exists() && probeDst.length() == 2L;\n"
            "            probe.delete();\n"
            "            probeDst.delete();\n"
            "            return renamed;\n"
            "        } catch (Throwable ignored) {\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    private void exportStorageRootEnv(String rootPath, String workspacePath) {\n"
            "        try {\n"
            '            File dataDir = new File(rootPath, ".euv-agent");\n'
            '            File xdgData = new File(rootPath, ".local/share");\n'
            '            File xdgConfig = new File(rootPath, ".config");\n'
            "            if (!dataDir.exists()) { dataDir.mkdirs(); }\n"
            "            if (!xdgData.exists()) { xdgData.mkdirs(); }\n"
            "            if (!xdgConfig.exists()) { xdgConfig.mkdirs(); }\n"
            '            android.system.Os.setenv("EUV_AGENT_HOME", rootPath, true);\n'
            '            android.system.Os.setenv("HOME", rootPath, true);\n'
            '            android.system.Os.setenv("EUV_AGENT_DATA_DIR", dataDir.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("XDG_DATA_HOME", xdgData.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("XDG_CONFIG_HOME", xdgConfig.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("EUV_AGENT_WORKSPACE", workspacePath, true);\n'
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-storage", "Failed to export storage root env: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    private void extractBundledVoiceModelsIfPresent(File dataDir) {\n"
            "        try {\n"
            "            android.content.res.AssetManager assets = getAssets();\n"
            '            String[] subdirs = assets.list("models/voice");\n'
            "            if (subdirs == null || subdirs.length == 0) {\n"
            "                return;\n"
            "            }\n"
            '            File dstRoot = new File(dataDir, "models/voice");\n'
            "            for (String sub : subdirs) {\n"
            '                String assetSub = "models/voice/" + sub;\n'
            "                String[] files = assets.list(assetSub);\n"
            "                if (files == null || files.length == 0) {\n"
            "                    continue;\n"
            "                }\n"
            "                File dstSub = new File(dstRoot, sub);\n"
            "                if (!dstSub.isDirectory() && !dstSub.mkdirs()) {\n"
            "                    continue;\n"
            "                }\n"
            "                for (String fname : files) {\n"
            '                    String assetPath = assetSub + "/" + fname;\n'
            "                    File outFile = new File(dstSub, fname);\n"
            "                    long expectedLen = -1L;\n"
            "                    try (android.content.res.AssetFileDescriptor afd = assets.openFd(assetPath)) {\n"
            "                        expectedLen = afd.getLength();\n"
            "                    } catch (Throwable ignored) {}\n"
            "                    if (outFile.isFile() && outFile.length() > 0 && (expectedLen < 0 || outFile.length() == expectedLen)) {\n"
            "                        continue;\n"
            "                    }\n"
            '                    File tmpFile = new File(dstSub, fname + ".tmp");\n'
            "                    try (java.io.InputStream in = assets.open(assetPath);\n"
            "                         java.io.FileOutputStream out = new java.io.FileOutputStream(tmpFile)) {\n"
            "                        byte[] buf = new byte[65536];\n"
            "                        int read;\n"
            "                        while ((read = in.read(buf)) > 0) {\n"
            "                            out.write(buf, 0, read);\n"
            "                        }\n"
            "                        out.flush();\n"
            "                    }\n"
            "                    if (outFile.exists()) {\n"
            "                        outFile.delete();\n"
            "                    }\n"
            "                    if (!tmpFile.renameTo(outFile)) {\n"
            "                        tmpFile.delete();\n"
            "                    }\n"
            "                }\n"
            "            }\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-voice", "Bundled voice model extraction skipped: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    private String preparePersistentStorageEnvironment() {\n"
            "        File appFiles = getFilesDir();\n"
            "        String appFilesDir = appFiles.getAbsolutePath();\n"
            "        File cacheDir = getCacheDir();\n"
            "        if (cacheDir == null) {\n"
            '            cacheDir = new File(appFiles, "cache");\n'
            "        }\n"
            "        if (!cacheDir.exists()) {\n"
            "            cacheDir.mkdirs();\n"
            "        }\n"
            '        File updatesDir = new File(appFiles, "euv-updates");\n'
            "        if (!updatesDir.exists()) {\n"
            "            updatesDir.mkdirs();\n"
            "        }\n"
            '        File execBinDir = new File(appFiles, "exec-bin");\n'
            "        if (!execBinDir.exists()) {\n"
            "            execBinDir.mkdirs();\n"
            "        }\n"
            "        try {\n"
            '            android.system.Os.setenv("TMPDIR", cacheDir.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("XDG_CACHE_HOME", cacheDir.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("EUV_UPDATES_DIR", updatesDir.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("EUV_AGENT_APP_FILES_DIR", appFilesDir, true);\n'
            '            android.system.Os.setenv("EUV_AGENT_EXEC_DIR", execBinDir.getAbsolutePath(), true);\n'
            '            android.system.Os.setenv("EUV_AGENT_LOCALE", java.util.Locale.getDefault().toLanguageTag(), true);\n'
            "            String nativeLibDir = getApplicationInfo() != null ? getApplicationInfo().nativeLibraryDir : null;\n"
            "            if (nativeLibDir != null && !nativeLibDir.isEmpty()) {\n"
            '                android.system.Os.setenv("EUV_AGENT_NATIVE_LIB_DIR", nativeLibDir, true);\n'
            "            }\n"
            "        } catch (Throwable ignored) {}\n"
            "        SharedPreferences storagePrefs = getSharedPreferences(\"euv_agent_storage_prefs\", MODE_PRIVATE);\n"
            "        String lastRoot = storagePrefs.getString(\"last_storage_root_v1\", null);\n"
            "        File persistentRoot = canonicalPersistentRoot();\n"
            '        File dataDir = new File(persistentRoot, ".euv-agent");\n'
            '        File workspaceDir = new File(persistentRoot, "workspace");\n'
            '        File agentsDir = new File(persistentRoot, ".agents");\n'
            "        if (hasPersistentStorageAccess() && canAccessAndWritePersistentDir(dataDir)) {\n"
            "            try {\n"
            "                boolean dataReady = dataDir.isDirectory() || dataDir.mkdirs();\n"
            "                boolean wsReady = workspaceDir.isDirectory() || workspaceDir.mkdirs();\n"
            "                if (dataReady && wsReady && canAccessAndWritePersistentDir(dataDir)) {\n"
            '                    migrateDirectoryNonDestructive(new File(appFiles, ".euv-agent"), dataDir);\n'
            '                    migrateDirectoryNonDestructive(new File(appFiles, ".agents"), agentsDir);\n'
            "                    String rootPath = persistentRoot.getAbsolutePath();\n"
            "                    if (lastRoot != null && !lastRoot.isEmpty() && !lastRoot.equals(rootPath) && !lastRoot.equals(appFilesDir)) {\n"
            "                        File prevRoot = new File(lastRoot);\n"
            '                        migrateDirectoryNonDestructive(new File(prevRoot, ".euv-agent"), dataDir);\n'
            '                        migrateDirectoryNonDestructive(new File(prevRoot, ".agents"), agentsDir);\n'
            "                    }\n"
            '                    storagePrefs.edit().putString("last_storage_root_v1", rootPath).commit();\n'
            "                    exportStorageRootEnv(rootPath, workspaceDir.getAbsolutePath());\n"
            "                    extractBundledVoiceModelsIfPresent(dataDir);\n"
            "                    persistentStorageActive = true;\n"
            "                    return rootPath;\n"
            "                }\n"
            "            } catch (Throwable t) {\n"
            '                Log.w("euv-storage", "Persistent shared storage init fell back to app sandbox: " + t.getMessage());\n'
            "            }\n"
            "        }\n"
            "        boolean prevReadable = true;\n"
            "        if (lastRoot != null && !lastRoot.isEmpty() && !lastRoot.equals(appFilesDir)) {\n"
            "            File prevData = new File(lastRoot, \".euv-agent\");\n"
            "            prevReadable = prevData.isDirectory() && prevData.canRead();\n"
            "            if (prevReadable) {\n"
            '                migrateDirectoryNonDestructive(prevData, new File(appFiles, ".euv-agent"));\n'
            '                migrateDirectoryNonDestructive(new File(lastRoot, ".agents"), new File(appFiles, ".agents"));\n'
            "            } else {\n"
            '                Log.w("euv-storage", "Previous storage root unreadable on cold start; preserving root guard: " + lastRoot);\n'
            "            }\n"
            "        }\n"
            "        if (lastRoot == null || lastRoot.isEmpty() || prevReadable) {\n"
            '            storagePrefs.edit().putString("last_storage_root_v1", appFilesDir).commit();\n'
            "        }\n"
            "        exportStorageRootEnv(appFilesDir, appFilesDir);\n"
            '        extractBundledVoiceModelsIfPresent(new File(appFiles, ".euv-agent"));\n'
            "        persistentStorageActive = false;\n"
            "        return null;\n"
            "    }\n\n"
            "    private void maybePromptPersistentStorageOnce() {\n"
            "        if (persistentStorageActive || Build.VERSION.SDK_INT < 30 || activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            '            SharedPreferences prefs = getSharedPreferences("euv_agent_storage_prefs", MODE_PRIVATE);\n'
            '            if (prefs.getBoolean("storage_prompt_shown_v1", false)) {\n'
            "                return;\n"
            "            }\n"
            '            prefs.edit().putBoolean("storage_prompt_shown_v1", true).apply();\n'
            "            runOnUiThread(() -> {\n"
            "                if (activityDestroyed || isDestroyed() || persistentStorageActive) {\n"
            "                    return;\n"
            "                }\n"
            "                try {\n"
            "                    new AlertDialog.Builder(EuvActivity.this)\n"
            '                        .setTitle("Preserve Models & Configs")\n'
            '                        .setMessage("Allow access to Documents/EuvAgent so model configurations and downloaded voice models survive uninstall and are reused automatically on reinstall.")\n'
            '                        .setPositiveButton("Enable", (dialog, which) -> requestPersistentStorageAccess())\n'
            '                        .setNegativeButton("Later", null)\n'
            "                        .show();\n"
            "                } catch (Throwable ignored) {}\n"
            "            });\n"
            "        } catch (Throwable ignored) {}\n"
            "    }\n\n"
            "    public void requestPersistentStorageAccess() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        if (hasPersistentStorageAccess()) {\n"
            "            String persistentHome = preparePersistentStorageEnvironment();\n"
            "            if (persistentHome != null && canvasView != null) {\n"
            "                canvasView.dispatchPersistentStorageReady(persistentHome);\n"
            "            }\n"
            "            return;\n"
            "        }\n"
            "        if (Build.VERSION.SDK_INT >= 30) {\n"
            "            try {\n"
            "                Intent appIntent = new Intent(\n"
            "                    Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,\n"
            '                    Uri.parse("package:" + getPackageName())\n'
            "                );\n"
            "                startActivity(appIntent);\n"
            "                return;\n"
            "            } catch (Throwable t) {\n"
            '                Log.w("euv-storage", "Per-app All Files Access settings intent failed, trying general settings: " + t.getMessage());\n'
            "            }\n"
            "            try {\n"
            "                Intent allIntent = new Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION);\n"
            "                startActivity(allIntent);\n"
            "            } catch (Throwable t) {\n"
            '                Log.w("euv-storage", "All Files Access settings intent unavailable: " + t.getMessage());\n'
            "            }\n"
            "        } else {\n"
            "            try {\n"
            "                requestPermissions(\n"
            "                    new String[] {\n"
            "                        Manifest.permission.WRITE_EXTERNAL_STORAGE,\n"
            "                        Manifest.permission.READ_EXTERNAL_STORAGE\n"
            "                    },\n"
            "                    REQ_LEGACY_STORAGE_PERMISSION\n"
            "                );\n"
            "            } catch (Throwable t) {\n"
            '                Log.w("euv-storage", "Legacy storage permission request failed: " + t.getMessage());\n'
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    public boolean hasRecordAudioPermission() {\n"
            "        try {\n"
            "            return checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED;\n"
            "        } catch (Throwable ignored) {\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    public void ensureRecordAudioPermission() {\n"
            "        if (activityDestroyed || isDestroyed() || hasRecordAudioPermission()) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            requestPermissions(new String[] { Manifest.permission.RECORD_AUDIO }, REQ_RECORD_AUDIO_PERMISSION);\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "RECORD_AUDIO permission request skipped: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    public void launchWorkspaceDirectoryPicker() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);\n"
            "            intent.addFlags(\n"
            "                Intent.FLAG_GRANT_READ_URI_PERMISSION\n"
            "                | Intent.FLAG_GRANT_WRITE_URI_PERMISSION\n"
            "                | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION\n"
            "                | Intent.FLAG_GRANT_PREFIX_URI_PERMISSION\n"
            "            );\n"
            '            intent.putExtra("android.content.extra.SHOW_ADVANCED", true);\n'
            "            if (Build.VERSION.SDK_INT >= 26) {\n"
            '                Uri initialUri = DocumentsContract.buildDocumentUri("com.android.externalstorage.documents", "primary:");\n'
            "                intent.putExtra(DocumentsContract.EXTRA_INITIAL_URI, initialUri);\n"
            "            }\n"
            "            startActivityForResult(intent, REQ_PICK_WORKSPACE_DIR);\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-picker", "Directory picker launch failed: " + t.getMessage());\n'
            "            if (canvasView != null) {\n"
            '                canvasView.dispatchWorkspaceDirectoryPicked("");\n'
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    private String resolveDocumentTreePath(Uri treeUri) {\n"
            "        if (treeUri == null) {\n"
            '            return "";\n'
            "        }\n"
            "        try {\n"
            "            String docId = DocumentsContract.getTreeDocumentId(treeUri);\n"
            "            if (docId == null || docId.isEmpty()) {\n"
            '                return "";\n'
            "            }\n"
            '            if (docId.startsWith("raw:")) {\n'
            "                return docId.substring(4);\n"
            "            }\n"
            "            int colonIdx = docId.indexOf(':');\n"
            "            if (colonIdx < 0) {\n"
            "                return docId;\n"
            "            }\n"
            "            String volume = docId.substring(0, colonIdx);\n"
            "            String rel = docId.substring(colonIdx + 1);\n"
            '            while (rel.startsWith("/")) {\n'
            "                rel = rel.substring(1);\n"
            "            }\n"
            '            if ("primary".equalsIgnoreCase(volume)) {\n'
            '                return rel.isEmpty() ? "/storage/emulated/0" : "/storage/emulated/0/" + rel;\n'
            "            }\n"
            '            if ("home".equalsIgnoreCase(volume)) {\n'
            '                return rel.isEmpty() ? "/storage/emulated/0/Documents" : "/storage/emulated/0/Documents/" + rel;\n'
            "            }\n"
            '            return rel.isEmpty() ? ("/storage/" + volume) : ("/storage/" + volume + "/" + rel);\n'
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-picker", "Failed to resolve picked tree URI: " + t.getMessage());\n'
            '            return "";\n'
            "        }\n"
            "    }\n\n"
            "    public boolean hasCameraPermission() {\n"
            "        try {\n"
            "            return checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED;\n"
            "        } catch (Throwable ignored) {\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    public void launchQrCodeScanner() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        if (!hasCameraPermission()) {\n"
            "            try {\n"
            "                requestPermissions(new String[] { Manifest.permission.CAMERA }, REQ_CAMERA_FOR_QR_SCAN);\n"
            "                return;\n"
            "            } catch (Throwable t) {\n"
            '                Log.w("euv-qr", "CAMERA permission request failed, opening manual dialog: " + t.getMessage());\n'
            "                showManualPairUriDialog();\n"
            "                return;\n"
            "            }\n"
            "        }\n"
            "        startQrScannerIntentOrFallback();\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    private void startQrScannerIntentOrFallback() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        if (hasCameraPermission() && showInAppCameraQrScannerDialog()) {\n"
            "            return;\n"
            "        }\n"
            "        if (launchExternalQrScannerIntent()) {\n"
            "            return;\n"
            "        }\n"
            "        showManualPairUriDialog();\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    private boolean launchExternalQrScannerIntent() {\n"
            "        try {\n"
            "            PackageManager pm = getPackageManager();\n"
            '            Intent zxing = new Intent("com.google.zxing.client.android.SCAN");\n'
            '            zxing.putExtra("SCAN_MODE", "QR_CODE_MODE");\n'
            "            if (pm != null && zxing.resolveActivity(pm) != null) {\n"
            "                startActivityForResult(zxing, REQ_SCAN_QR_CODE);\n"
            "                return true;\n"
            "            }\n"
            '            Intent qrDroid = new Intent("la.droid.qr.scan");\n'
            '            qrDroid.putExtra("la.droid.qr.complete", true);\n'
            "            if (pm != null && qrDroid.resolveActivity(pm) != null) {\n"
            "                startActivityForResult(qrDroid, REQ_SCAN_QR_CODE);\n"
            "                return true;\n"
            "            }\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-qr", "External QR scanner intent unavailable: " + t.getMessage());\n'
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    private boolean showInAppCameraQrScannerDialog() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return false;\n"
            "        }\n"
            "        try {\n"
            "            CameraManager manager = (CameraManager) getSystemService(Context.CAMERA_SERVICE);\n"
            "            if (manager == null) {\n"
            "                return false;\n"
            "            }\n"
            "            String[] ids = manager.getCameraIdList();\n"
            "            if (ids == null || ids.length == 0) {\n"
            "                return false;\n"
            "            }\n"
            "            String backId = ids[0];\n"
            "            for (String cid : ids) {\n"
            "                CameraCharacteristics chars = manager.getCameraCharacteristics(cid);\n"
            "                Integer lens = chars.get(CameraCharacteristics.LENS_FACING);\n"
            "                if (lens != null && lens == CameraCharacteristics.LENS_FACING_BACK) {\n"
            "                    backId = cid;\n"
            "                    break;\n"
            "                }\n"
            "            }\n"
            "            final String chosenCamId = backId;\n"
            "            float density = getResources().getDisplayMetrics().density;\n"
            "            int padPx = Math.round(16f * density);\n"
            "            int previewH = Math.round(240f * density);\n"
            "            LinearLayout container = new LinearLayout(this);\n"
            "            container.setOrientation(LinearLayout.VERTICAL);\n"
            "            container.setPadding(padPx, padPx / 2, padPx, 0);\n"
            "            SurfaceView previewView = new SurfaceView(this);\n"
            "            LinearLayout.LayoutParams pvParams = new LinearLayout.LayoutParams(\n"
            "                LinearLayout.LayoutParams.MATCH_PARENT,\n"
            "                previewH\n"
            "            );\n"
            "            pvParams.bottomMargin = Math.round(12f * density);\n"
            "            previewView.setLayoutParams(pvParams);\n"
            "            EditText input = new EditText(this);\n"
            "            input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);\n"
            '            input.setHint("euv-pair://v1?...");\n'
            "            container.addView(previewView);\n"
            "            container.addView(input);\n"
            '            HandlerThread qrCamThread = new HandlerThread("euv-qr-camera");\n'
            "            qrCamThread.start();\n"
            "            Handler qrCamHandler = new Handler(qrCamThread.getLooper());\n"
            "            final CameraDevice[] openDev = new CameraDevice[1];\n"
            "            final CameraCaptureSession[] openSess = new CameraCaptureSession[1];\n"
            "            final ImageReader[] openQrReader = new ImageReader[1];\n"
            "            final AlertDialog[] openDlg = new AlertDialog[1];\n"
            "            final AtomicBoolean closed = new AtomicBoolean(false);\n"
            "            final AtomicBoolean decodedOnce = new AtomicBoolean(false);\n"
            "            final long[] lastDecodeMs = new long[]{0L};\n"
            "            Runnable closeCam = () -> {\n"
            "                if (!closed.compareAndSet(false, true)) {\n"
            "                    return;\n"
            "                }\n"
            "                try { if (openSess[0] != null) openSess[0].close(); } catch (Throwable ignored) {}\n"
            "                try { if (openDev[0] != null) openDev[0].close(); } catch (Throwable ignored) {}\n"
            "                try { if (openQrReader[0] != null) openQrReader[0].close(); } catch (Throwable ignored) {}\n"
            "                try { qrCamThread.quitSafely(); } catch (Throwable ignored) {}\n"
            "            };\n"
            "            ImageReader qrReader = ImageReader.newInstance(640, 480, ImageFormat.YUV_420_888, 2);\n"
            "            openQrReader[0] = qrReader;\n"
            "            qrReader.setOnImageAvailableListener(reader -> {\n"
            "                Image img = null;\n"
            "                try {\n"
            "                    img = reader.acquireLatestImage();\n"
            "                    if (img == null || closed.get() || decodedOnce.get()) {\n"
            "                        return;\n"
            "                    }\n"
            "                    long now = System.currentTimeMillis();\n"
            "                    if (now - lastDecodeMs[0] < 160L) {\n"
            "                        return;\n"
            "                    }\n"
            "                    lastDecodeMs[0] = now;\n"
            "                    int w = img.getWidth();\n"
            "                    int h = img.getHeight();\n"
            "                    Image.Plane yPlane = img.getPlanes()[0];\n"
            "                    ByteBuffer yBuf = yPlane.getBuffer();\n"
            "                    int rowStride = yPlane.getRowStride();\n"
            "                    int pixelStride = yPlane.getPixelStride();\n"
            "                    byte[] luma = new byte[w * h];\n"
            "                    if (pixelStride == 1 && rowStride == w) {\n"
            "                        yBuf.get(luma, 0, w * h);\n"
            "                    } else {\n"
            "                        byte[] row = new byte[rowStride];\n"
            "                        for (int r = 0; r < h; r++) {\n"
            "                            int avail = Math.min(rowStride, yBuf.remaining());\n"
            "                            yBuf.get(row, 0, avail);\n"
            "                            if (pixelStride == 1) {\n"
            "                                System.arraycopy(row, 0, luma, r * w, Math.min(w, avail));\n"
            "                            } else {\n"
            "                                for (int c = 0; c < w && c * pixelStride < avail; c++) {\n"
            "                                    luma[r * w + c] = row[c * pixelStride];\n"
            "                                }\n"
            "                            }\n"
            "                        }\n"
            "                    }\n"
            "                    String decoded = EuvNativeBridge.nativeDecodeQrLumaFrame(w, h, luma);\n"
            "                    if (decoded != null && !decoded.trim().isEmpty() && decodedOnce.compareAndSet(false, true)) {\n"
            "                        final String payload = decoded.trim();\n"
            "                        closeCam.run();\n"
            "                        runOnUiThread(() -> {\n"
            "                            try { if (openDlg[0] != null) openDlg[0].dismiss(); } catch (Throwable ignored) {}\n"
            "                            if (canvasView != null) {\n"
            "                                canvasView.dispatchQrCodeScanned(payload);\n"
            "                            }\n"
            "                        });\n"
            "                    }\n"
            "                } catch (Throwable ignored) {\n"
            "                } finally {\n"
            "                    if (img != null) {\n"
            "                        try { img.close(); } catch (Throwable ignored) {}\n"
            "                    }\n"
            "                }\n"
            "            }, qrCamHandler);\n"
            "            previewView.getHolder().addCallback(new SurfaceHolder.Callback() {\n"
            "                @Override\n"
            "                public void surfaceCreated(SurfaceHolder holder) {\n"
            "                    if (closed.get() || !hasCameraPermission()) {\n"
            "                        return;\n"
            "                    }\n"
            "                    try {\n"
            "                        manager.openCamera(chosenCamId, new CameraDevice.StateCallback() {\n"
            "                            @Override\n"
            "                            public void onOpened(CameraDevice camera) {\n"
            "                                if (closed.get()) {\n"
            "                                    try { camera.close(); } catch (Throwable ignored) {}\n"
            "                                    return;\n"
            "                                }\n"
            "                                openDev[0] = camera;\n"
            "                                try {\n"
            "                                    android.view.Surface surf = holder.getSurface();\n"
            "                                    android.view.Surface qrSurf = qrReader.getSurface();\n"
            "                                    CaptureRequest.Builder req = camera.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);\n"
            "                                    req.addTarget(surf);\n"
            "                                    req.addTarget(qrSurf);\n"
            "                                    req.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_PICTURE);\n"
            "                                    List<android.view.Surface> targets = new ArrayList<>();\n"
            "                                    targets.add(surf);\n"
            "                                    targets.add(qrSurf);\n"
            "                                    camera.createCaptureSession(\n"
            "                                        targets,\n"
            "                                        new CameraCaptureSession.StateCallback() {\n"
            "                                            @Override\n"
            "                                            public void onConfigured(CameraCaptureSession session) {\n"
            "                                                if (closed.get()) {\n"
            "                                                    try { session.close(); } catch (Throwable ignored) {}\n"
            "                                                    return;\n"
            "                                                }\n"
            "                                                openSess[0] = session;\n"
            "                                                try {\n"
            "                                                    session.setRepeatingRequest(req.build(), null, qrCamHandler);\n"
            "                                                } catch (Throwable t) {\n"
            '                                                    Log.w("euv-qr", "QR preview request failed: " + t.getMessage());\n'
            "                                                }\n"
            "                                            }\n"
            "                                            @Override\n"
            "                                            public void onConfigureFailed(CameraCaptureSession session) {}\n"
            "                                        },\n"
            "                                        qrCamHandler\n"
            "                                    );\n"
            "                                } catch (Throwable t) {\n"
            '                                    Log.w("euv-qr", "QR preview session failed: " + t.getMessage());\n'
            "                                }\n"
            "                            }\n"
            "                            @Override\n"
            "                            public void onDisconnected(CameraDevice camera) { closeCam.run(); }\n"
            "                            @Override\n"
            "                            public void onError(CameraDevice camera, int error) { closeCam.run(); }\n"
            "                        }, qrCamHandler);\n"
            "                    } catch (Throwable t) {\n"
            '                        Log.w("euv-qr", "Camera2 open failed: " + t.getMessage());\n'
            "                    }\n"
            "                }\n"
            "                @Override\n"
            "                public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {}\n"
            "                @Override\n"
            "                public void surfaceDestroyed(SurfaceHolder holder) { closeCam.run(); }\n"
            "            });\n"
            "            AlertDialog dlg = new AlertDialog.Builder(this)\n"
            '                .setTitle("Scan QR / Pair With Device")\n'
            '                .setMessage("Point camera at device QR code or paste euv-pair:// URI below.")\n'
            "                .setView(container)\n"
            '                .setPositiveButton("Pair", (dialog, which) -> {\n'
            "                    closeCam.run();\n"
            "                    CharSequence text = input.getText();\n"
            '                    String raw = text != null ? text.toString().trim() : "";\n'
            "                    if (canvasView != null) {\n"
            "                        canvasView.dispatchQrCodeScanned(raw);\n"
            "                    }\n"
            "                })\n"
            '                .setNeutralButton("External Scanner", (dialog, which) -> {\n'
            "                    closeCam.run();\n"
            "                    if (!launchExternalQrScannerIntent()) {\n"
            "                        showManualPairUriDialog();\n"
            "                    }\n"
            "                })\n"
            '                .setNegativeButton("Cancel", (dialog, which) -> {\n'
            "                    closeCam.run();\n"
            "                    if (canvasView != null) {\n"
            '                        canvasView.dispatchQrCodeScanned("");\n'
            "                    }\n"
            "                })\n"
            "                .setOnDismissListener(dialog -> closeCam.run())\n"
            "                .create();\n"
            "            openDlg[0] = dlg;\n"
            "            dlg.show();\n"
            "            return true;\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-qr", "In-app Camera2 QR scanner failed: " + t.getMessage());\n'
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    private void showManualPairUriDialog() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            EditText input = new EditText(this);\n"
            "            input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);\n"
            '            input.setHint("euv-pair://v1?...");\n'
            "            new AlertDialog.Builder(this)\n"
            '                .setTitle("Pair With Device")\n'
            '                .setMessage("Paste the euv-pair:// URI from your device Settings > Peer tab.")\n'
            "                .setView(input)\n"
            '                .setPositiveButton("Pair", (dialog, which) -> {\n'
            "                    CharSequence text = input.getText();\n"
            '                    String raw = text != null ? text.toString().trim() : "";\n'
            "                    if (canvasView != null) {\n"
            "                        canvasView.dispatchQrCodeScanned(raw);\n"
            "                    }\n"
            "                })\n"
            '                .setNegativeButton("Cancel", (dialog, which) -> {\n'
            "                    if (canvasView != null) {\n"
            '                        canvasView.dispatchQrCodeScanned("");\n'
            "                    }\n"
            "                })\n"
            "                .setOnCancelListener(dialog -> {\n"
            "                    if (canvasView != null) {\n"
            '                        canvasView.dispatchQrCodeScanned("");\n'
            "                    }\n"
            "                })\n"
            "                .show();\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-qr", "Manual pair URI dialog failed: " + t.getMessage());\n'
            "            if (canvasView != null) {\n"
            '                canvasView.dispatchQrCodeScanned("");\n'
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    private void handleAgentPermissionResult(int requestCode, String[] permissions, int[] grantResults) {\n"
            "        if (requestCode == REQ_CAMERA_FOR_QR_SCAN) {\n"
            "            boolean granted = grantResults != null\n"
            "                && grantResults.length > 0\n"
            "                && grantResults[0] == PackageManager.PERMISSION_GRANTED;\n"
            "            if (granted) {\n"
            "                startQrScannerIntentOrFallback();\n"
            "            } else {\n"
            "                showManualPairUriDialog();\n"
            "            }\n"
            "        } else if (requestCode == REQ_LEGACY_STORAGE_PERMISSION) {\n"
            "            if (!persistentStorageActive && hasPersistentStorageAccess()) {\n"
            "                String persistentHome = preparePersistentStorageEnvironment();\n"
            "                if (persistentHome != null && canvasView != null) {\n"
            "                    canvasView.dispatchPersistentStorageReady(persistentHome);\n"
            "                }\n"
            "            }\n"
            "        } else if (requestCode == REQ_CAMERA_FOR_VISION) {\n"
            "            boolean granted = grantResults != null\n"
            "                && grantResults.length > 0\n"
            "                && grantResults[0] == PackageManager.PERMISSION_GRANTED;\n"
            "            if (granted) {\n"
            "                captureCameraFrame(pendingVisionCameraFacing);\n"
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    public void captureCameraFrame(String requestedFacing) {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            '        final String normalizedFacing = "back".equalsIgnoreCase(requestedFacing) ? "back" : "front";\n'
            "        if (!hasCameraPermission()) {\n"
            "            pendingVisionCameraFacing = normalizedFacing;\n"
            "            try {\n"
            "                requestPermissions(new String[] { Manifest.permission.CAMERA }, REQ_CAMERA_FOR_VISION);\n"
            "            } catch (Throwable t) {\n"
            '                Log.w("euv-vision", "CAMERA permission request failed: " + t.getMessage());\n'
            "            }\n"
            "            return;\n"
            "        }\n"
            "        if (!visionCameraBusy.compareAndSet(false, true)) {\n"
            "            queuedVisionCameraFacing = normalizedFacing;\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            CameraManager manager = (CameraManager) getSystemService(Context.CAMERA_SERVICE);\n"
            "            if (manager == null) {\n"
            "                releaseCameraBusyAndDrainQueue();\n"
            "                return;\n"
            "            }\n"
            "            int wantLens = \"back\".equals(normalizedFacing)\n"
            "                ? CameraCharacteristics.LENS_FACING_BACK\n"
            "                : CameraCharacteristics.LENS_FACING_FRONT;\n"
            "            String chosenId = null;\n"
            "            String resolvedFacing = normalizedFacing;\n"
            "            String[] ids = manager.getCameraIdList();\n"
            "            for (String cid : ids) {\n"
            "                CameraCharacteristics chars = manager.getCameraCharacteristics(cid);\n"
            "                Integer lens = chars.get(CameraCharacteristics.LENS_FACING);\n"
            "                if (lens != null && lens == wantLens) {\n"
            "                    chosenId = cid;\n"
            "                    break;\n"
            "                }\n"
            "            }\n"
            "            if (chosenId == null && ids.length > 0) {\n"
            "                chosenId = ids[0];\n"
            "                CameraCharacteristics chars = manager.getCameraCharacteristics(chosenId);\n"
            "                Integer lens = chars.get(CameraCharacteristics.LENS_FACING);\n"
            '                resolvedFacing = (lens != null && lens == CameraCharacteristics.LENS_FACING_BACK) ? "back" : "front";\n'
            "            }\n"
            "            if (chosenId == null) {\n"
            "                releaseCameraBusyAndDrainQueue();\n"
            "                return;\n"
            "            }\n"
            "            final String finalFacing = resolvedFacing;\n"
            '            HandlerThread camThread = new HandlerThread("euv-vision-camera");\n'
            "            camThread.start();\n"
            "            Handler camHandler = new Handler(camThread.getLooper());\n"
            "            ImageReader reader = ImageReader.newInstance(640, 480, ImageFormat.JPEG, 2);\n"
            "            final AtomicBoolean finished = new AtomicBoolean(false);\n"
            "            final CameraDevice[] openDevice = new CameraDevice[1];\n"
            "            Runnable cleanup = () -> {\n"
            "                if (!finished.compareAndSet(false, true)) {\n"
            "                    return;\n"
            "                }\n"
            "                try {\n"
            "                    try { if (openDevice[0] != null) openDevice[0].close(); } catch (Throwable ignored) {}\n"
            "                    try { reader.close(); } catch (Throwable ignored) {}\n"
            "                    try { camThread.quitSafely(); } catch (Throwable ignored) {}\n"
            "                } finally {\n"
            "                    releaseCameraBusyAndDrainQueue();\n"
            "                }\n"
            "            };\n"
            "            camHandler.postDelayed(cleanup, 6000L);\n"
            "            reader.setOnImageAvailableListener(r -> {\n"
            "                Image img = null;\n"
            "                try {\n"
            "                    img = r.acquireLatestImage();\n"
            "                    if (img != null && img.getPlanes().length > 0) {\n"
            "                        ByteBuffer buf = img.getPlanes()[0].getBuffer();\n"
            "                        byte[] jpeg = new byte[buf.remaining()];\n"
            "                        buf.get(jpeg);\n"
            "                        String b64 = Base64.encodeToString(jpeg, Base64.NO_WRAP);\n"
            "                        if (canvasView != null && !b64.isEmpty()) {\n"
            '                            canvasView.dispatchVisionFrameCaptured("camera", finalFacing, b64);\n'
            "                        }\n"
            "                    }\n"
            "                } catch (Throwable t) {\n"
            '                    Log.w("euv-vision", "Camera frame decode failed: " + t.getMessage());\n'
            "                } finally {\n"
            "                    if (img != null) {\n"
            "                        try { img.close(); } catch (Throwable ignored) {}\n"
            "                    }\n"
            "                    cleanup.run();\n"
            "                }\n"
            "            }, camHandler);\n"
            "            manager.openCamera(chosenId, new CameraDevice.StateCallback() {\n"
            "                @Override\n"
            "                public void onOpened(CameraDevice camera) {\n"
            "                    openDevice[0] = camera;\n"
            "                    try {\n"
            "                        camera.createCaptureSession(\n"
            "                            Collections.singletonList(reader.getSurface()),\n"
            "                            new CameraCaptureSession.StateCallback() {\n"
            "                                @Override\n"
            "                                public void onConfigured(CameraCaptureSession session) {\n"
            "                                    try {\n"
            "                                        CaptureRequest.Builder req = camera.createCaptureRequest(CameraDevice.TEMPLATE_STILL_CAPTURE);\n"
            "                                        req.addTarget(reader.getSurface());\n"
            "                                        req.set(CaptureRequest.JPEG_QUALITY, (byte) 80);\n"
            "                                        session.capture(req.build(), null, camHandler);\n"
            "                                    } catch (Throwable t) {\n"
            '                                        Log.w("euv-vision", "Camera capture request failed: " + t.getMessage());\n'
            "                                        cleanup.run();\n"
            "                                    }\n"
            "                                }\n"
            "                                @Override\n"
            "                                public void onConfigureFailed(CameraCaptureSession session) {\n"
            "                                    cleanup.run();\n"
            "                                }\n"
            "                            },\n"
            "                            camHandler\n"
            "                        );\n"
            "                    } catch (Throwable t) {\n"
            '                        Log.w("euv-vision", "Camera session setup failed: " + t.getMessage());\n'
            "                        cleanup.run();\n"
            "                    }\n"
            "                }\n"
            "                @Override\n"
            "                public void onDisconnected(CameraDevice camera) {\n"
            "                    cleanup.run();\n"
            "                }\n"
            "                @Override\n"
            "                public void onError(CameraDevice camera, int error) {\n"
            "                    cleanup.run();\n"
            "                }\n"
            "            }, camHandler);\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-vision", "Camera capture failed: " + t.getMessage());\n'
            "            releaseCameraBusyAndDrainQueue();\n"
            "        }\n"
            "    }\n\n"
            "    private void releaseCameraBusyAndDrainQueue() {\n"
            "        visionCameraBusy.set(false);\n"
            "        String queued = queuedVisionCameraFacing;\n"
            "        queuedVisionCameraFacing = null;\n"
            "        if (queued != null && !activityDestroyed && !isDestroyed()) {\n"
            "            runOnUiThread(() -> captureCameraFrame(queued));\n"
            "        }\n"
            "    }\n\n"
            "    private void encodeAndDispatchScreenBitmap(Bitmap raw) {\n"
            "        if (raw == null || canvasView == null) {\n"
            "            return;\n"
            "        }\n"
            "        int w = raw.getWidth();\n"
            "        int h = raw.getHeight();\n"
            "        if (w <= 0 || h <= 0) {\n"
            "            return;\n"
            "        }\n"
            "        Bitmap scaled = raw;\n"
            "        int maxDim = 1280;\n"
            "        if (w > maxDim || h > maxDim) {\n"
            "            float ratio = Math.min((float) maxDim / (float) w, (float) maxDim / (float) h);\n"
            "            int sw = Math.max(1, Math.round(w * ratio));\n"
            "            int sh = Math.max(1, Math.round(h * ratio));\n"
            "            scaled = Bitmap.createScaledBitmap(raw, sw, sh, true);\n"
            "        }\n"
            "        try {\n"
            "            ByteArrayOutputStream out = new ByteArrayOutputStream();\n"
            "            scaled.compress(Bitmap.CompressFormat.JPEG, 76, out);\n"
            "            byte[] jpegBytes = out.toByteArray();\n"
            "            if (jpegBytes.length > 500 * 1024) {\n"
            "                ByteArrayOutputStream compact = new ByteArrayOutputStream();\n"
            "                scaled.compress(Bitmap.CompressFormat.JPEG, 56, compact);\n"
            "                jpegBytes = compact.toByteArray();\n"
            "            }\n"
            "            String b64 = Base64.encodeToString(jpegBytes, Base64.NO_WRAP);\n"
            "            if (canvasView != null && !b64.isEmpty()) {\n"
            '                canvasView.dispatchVisionFrameCaptured("screen", "", b64);\n'
            "            }\n"
            "        } finally {\n"
            "            if (scaled != raw) {\n"
            "                scaled.recycle();\n"
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    private void releaseMediaProjection() {\n"
            "        MediaProjection proj = activeMediaProjection;\n"
            "        activeMediaProjection = null;\n"
            "        if (proj != null) {\n"
            "            try { proj.stop(); } catch (Throwable ignored) {}\n"
            "        }\n"
            "        EuvScreenCaptureService.stopIfRunning(this);\n"
            "    }\n\n"
            "    private void initializeMediaProjectionFromGrant() {\n"
            "        if (activityDestroyed || isDestroyed() || mediaProjectionResultCode != Activity.RESULT_OK || mediaProjectionResultData == null) {\n"
            "            captureScreenFrameViaPixelCopyFallback();\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            MediaProjectionManager mpm = (MediaProjectionManager) getSystemService(Context.MEDIA_PROJECTION_SERVICE);\n"
            "            if (mpm == null) {\n"
            "                captureScreenFrameViaPixelCopyFallback();\n"
            "                return;\n"
            "            }\n"
            "            MediaProjection proj = mpm.getMediaProjection(mediaProjectionResultCode, mediaProjectionResultData);\n"
            "            if (proj == null) {\n"
            "                captureScreenFrameViaPixelCopyFallback();\n"
            "                return;\n"
            "            }\n"
            "            proj.registerCallback(new MediaProjection.Callback() {\n"
            "                @Override\n"
            "                public void onStop() {\n"
            "                    activeMediaProjection = null;\n"
            "                    EuvScreenCaptureService.stopIfRunning(EuvActivity.this);\n"
            "                }\n"
            "            }, new Handler(getMainLooper()));\n"
            "            activeMediaProjection = proj;\n"
            "            captureScreenFrameViaMediaProjection(proj);\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-vision", "MediaProjection init fell back to PixelCopy: " + t.getMessage());\n'
            "            captureScreenFrameViaPixelCopyFallback();\n"
            "        }\n"
            "    }\n\n"
            "    private void captureScreenFrameViaMediaProjection(MediaProjection proj) {\n"
            "        if (proj == null || activityDestroyed || isDestroyed() || canvasView == null) {\n"
            "            captureScreenFrameViaPixelCopyFallback();\n"
            "            return;\n"
            "        }\n"
            "        if (!visionScreenBusy.compareAndSet(false, true)) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            DisplayMetrics metrics = getResources().getDisplayMetrics();\n"
            "            int screenW = Math.max(1, metrics.widthPixels);\n"
            "            int screenH = Math.max(1, metrics.heightPixels);\n"
            "            int densityDpi = Math.max(120, metrics.densityDpi);\n"
            "            int capW = screenW;\n"
            "            int capH = screenH;\n"
            "            int maxCap = 1280;\n"
            "            if (capW > maxCap || capH > maxCap) {\n"
            "                float ratio = Math.min((float) maxCap / (float) capW, (float) maxCap / (float) capH);\n"
            "                capW = Math.max(2, Math.round(capW * ratio));\n"
            "                capH = Math.max(2, Math.round(capH * ratio));\n"
            "            }\n"
            "            final int finalW = capW;\n"
            "            final int finalH = capH;\n"
            '            HandlerThread capThread = new HandlerThread("euv-vision-mp-screen");\n'
            "            capThread.start();\n"
            "            Handler capHandler = new Handler(capThread.getLooper());\n"
            "            ImageReader reader = ImageReader.newInstance(finalW, finalH, PixelFormat.RGBA_8888, 2);\n"
            "            final VirtualDisplay[] vdHolder = new VirtualDisplay[1];\n"
            "            final AtomicBoolean finished = new AtomicBoolean(false);\n"
            "            Runnable cleanup = () -> {\n"
            "                if (!finished.compareAndSet(false, true)) {\n"
            "                    return;\n"
            "                }\n"
            "                try { if (vdHolder[0] != null) vdHolder[0].release(); } catch (Throwable ignored) {}\n"
            "                try { reader.close(); } catch (Throwable ignored) {}\n"
            "                try { capThread.quitSafely(); } catch (Throwable ignored) {}\n"
            "                visionScreenBusy.set(false);\n"
            "            };\n"
            "            capHandler.postDelayed(() -> {\n"
            "                if (!finished.get()) {\n"
            "                    cleanup.run();\n"
            "                    runOnUiThread(this::captureScreenFrameViaPixelCopyFallback);\n"
            "                }\n"
            "            }, 3000L);\n"
            "            reader.setOnImageAvailableListener(r -> {\n"
            "                Image img = null;\n"
            "                Bitmap fullBmp = null;\n"
            "                Bitmap cropped = null;\n"
            "                try {\n"
            "                    img = r.acquireLatestImage();\n"
            "                    if (img == null) {\n"
            "                        return;\n"
            "                    }\n"
            "                    Image.Plane[] planes = img.getPlanes();\n"
            "                    if (planes.length == 0) {\n"
            "                        return;\n"
            "                    }\n"
            "                    ByteBuffer buf = planes[0].getBuffer();\n"
            "                    int pixelStride = Math.max(4, planes[0].getPixelStride());\n"
            "                    int rowStride = planes[0].getRowStride();\n"
            "                    int rowPadding = Math.max(0, rowStride - pixelStride * finalW);\n"
            "                    int bmpW = finalW + (rowPadding / pixelStride);\n"
            "                    fullBmp = Bitmap.createBitmap(bmpW, finalH, Bitmap.Config.ARGB_8888);\n"
            "                    fullBmp.copyPixelsFromBuffer(buf);\n"
            "                    cropped = (bmpW == finalW) ? fullBmp : Bitmap.createBitmap(fullBmp, 0, 0, finalW, finalH);\n"
            "                    encodeAndDispatchScreenBitmap(cropped);\n"
            "                } catch (Throwable t) {\n"
            '                    Log.w("euv-vision", "MediaProjection frame decode failed: " + t.getMessage());\n'
            "                } finally {\n"
            "                    if (cropped != null && cropped != fullBmp) {\n"
            "                        cropped.recycle();\n"
            "                    }\n"
            "                    if (fullBmp != null) {\n"
            "                        fullBmp.recycle();\n"
            "                    }\n"
            "                    if (img != null) {\n"
            "                        try { img.close(); } catch (Throwable ignored) {}\n"
            "                    }\n"
            "                    cleanup.run();\n"
            "                }\n"
            "            }, capHandler);\n"
            "            vdHolder[0] = proj.createVirtualDisplay(\n"
            '                "euv-agent-screen-share",\n'
            "                finalW,\n"
            "                finalH,\n"
            "                densityDpi,\n"
            "                DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR,\n"
            "                reader.getSurface(),\n"
            "                null,\n"
            "                capHandler\n"
            "            );\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-vision", "MediaProjection capture failed, using PixelCopy fallback: " + t.getMessage());\n'
            "            visionScreenBusy.set(false);\n"
            "            captureScreenFrameViaPixelCopyFallback();\n"
            "        }\n"
            "    }\n\n"
            "    private void captureScreenFrameViaPixelCopyFallback() {\n"
            "        if (activityDestroyed || isDestroyed() || canvasView == null) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            int w = Math.max(1, canvasView.getWidth());\n"
            "            int h = Math.max(1, canvasView.getHeight());\n"
            "            Bitmap raw = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);\n"
            '            HandlerThread copyThread = new HandlerThread("euv-vision-screen");\n'
            "            copyThread.start();\n"
            "            Handler copyHandler = new Handler(copyThread.getLooper());\n"
            "            PixelCopy.OnPixelCopyFinishedListener listener = copyResult -> {\n"
            "                try {\n"
            "                    if (copyResult == PixelCopy.SUCCESS) {\n"
            "                        encodeAndDispatchScreenBitmap(raw);\n"
            "                    }\n"
            "                } catch (Throwable t) {\n"
            '                    Log.w("euv-vision", "Screen frame encode failed: " + t.getMessage());\n'
            "                } finally {\n"
            "                    raw.recycle();\n"
            "                    try { copyThread.quitSafely(); } catch (Throwable ignored) {}\n"
            "                }\n"
            "            };\n"
            "            Surface surf = canvasView.getHolder() != null ? canvasView.getHolder().getSurface() : null;\n"
            "            if (surf != null && surf.isValid()) {\n"
            "                PixelCopy.request(surf, raw, listener, copyHandler);\n"
            "            } else if (getWindow() != null) {\n"
            "                PixelCopy.request(getWindow(), raw, listener, copyHandler);\n"
            "            } else {\n"
            "                raw.recycle();\n"
            "                try { copyThread.quitSafely(); } catch (Throwable ignored) {}\n"
            "            }\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-vision", "Screen PixelCopy fallback failed: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    public void captureScreenFrame() {\n"
            "        if (activityDestroyed || isDestroyed() || canvasView == null) {\n"
            "            return;\n"
            "        }\n"
            "        if (activeMediaProjection != null) {\n"
            "            captureScreenFrameViaMediaProjection(activeMediaProjection);\n"
            "            return;\n"
            "        }\n"
            "        if (mediaProjectionResultCode == Activity.RESULT_OK && mediaProjectionResultData != null) {\n"
            "            EuvScreenCaptureService.startForProjection(this, this::initializeMediaProjectionFromGrant);\n"
            "            return;\n"
            "        }\n"
            "        captureScreenFrameViaPixelCopyFallback();\n"
            "        if (!mediaProjectionRequestPending && !mediaProjectionDeclined) {\n"
            "            try {\n"
            "                MediaProjectionManager mpm = (MediaProjectionManager) getSystemService(Context.MEDIA_PROJECTION_SERVICE);\n"
            "                if (mpm != null) {\n"
            "                    mediaProjectionRequestPending = true;\n"
            "                    startActivityForResult(mpm.createScreenCaptureIntent(), REQ_MEDIA_PROJECTION);\n"
            "                }\n"
            "            } catch (Throwable t) {\n"
            "                mediaProjectionRequestPending = false;\n"
            '                Log.w("euv-vision", "MediaProjection permission prompt unavailable: " + t.getMessage());\n'
            "            }\n"
            "        }\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    public void launchAttachmentPicker() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            "            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);\n"
            "            intent.addCategory(Intent.CATEGORY_OPENABLE);\n"
            '            intent.setType("*/*");\n'
            "            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);\n"
            "            startActivityForResult(intent, REQ_PICK_ATTACHMENT);\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-attach", "Attachment picker launch failed: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    public String pollPickedAttachmentPath() {\n"
            '        String path = pendingPickedAttachmentPath.getAndSet("");\n'
            '        return path != null ? path : "";\n'
            "    }\n\n"
            "    private String copyPickedDocumentUriToAttachments(Uri docUri) {\n"
            "        if (docUri == null) {\n"
            '            return "";\n'
            "        }\n"
            '        String displayName = "attachment.bin";\n'
            "        Cursor cursor = null;\n"
            "        try {\n"
            "            cursor = getContentResolver().query(docUri, new String[] { OpenableColumns.DISPLAY_NAME }, null, null, null);\n"
            "            if (cursor != null && cursor.moveToFirst()) {\n"
            "                int col = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);\n"
            "                if (col >= 0) {\n"
            "                    String rawName = cursor.getString(col);\n"
            "                    if (rawName != null && !rawName.trim().isEmpty()) {\n"
            "                        displayName = rawName.trim();\n"
            "                    }\n"
            "                }\n"
            "            }\n"
            "        } catch (Throwable ignored) {\n"
            "        } finally {\n"
            "            if (cursor != null) {\n"
            "                try { cursor.close(); } catch (Throwable ignored) {}\n"
            "            }\n"
            "        }\n"
            '        String safeName = displayName.replaceAll("[^A-Za-z0-9._-]", "_");\n'
            '        if (safeName.isEmpty() || ".".equals(safeName) || "..".equals(safeName)) {\n'
            '            safeName = "attachment.bin";\n'
            "        }\n"
            "        File baseDir = persistentStorageActive ? canonicalPersistentRoot() : getFilesDir();\n"
            '        File attachDir = new File(baseDir, "attachments");\n'
            "        if (!attachDir.isDirectory() && !attachDir.mkdirs()) {\n"
            '            attachDir = new File(getFilesDir(), "attachments");\n'
            "            attachDir.mkdirs();\n"
            "        }\n"
            '        File outFile = new File(attachDir, System.currentTimeMillis() + "-" + safeName);\n'
            "        try (InputStream in = getContentResolver().openInputStream(docUri);\n"
            "             FileOutputStream out = new FileOutputStream(outFile)) {\n"
            "            if (in == null) {\n"
            '                return "";\n'
            "            }\n"
            "            byte[] buf = new byte[16384];\n"
            "            int total = 0;\n"
            "            int read;\n"
            "            while ((read = in.read(buf)) > 0) {\n"
            "                if (total + read > MAX_PICKED_ATTACHMENT_BYTES) {\n"
            "                    int allow = MAX_PICKED_ATTACHMENT_BYTES - total;\n"
            "                    if (allow > 0) {\n"
            "                        out.write(buf, 0, allow);\n"
            "                    }\n"
            "                    break;\n"
            "                }\n"
            "                out.write(buf, 0, read);\n"
            "                total += read;\n"
            "            }\n"
            "            out.flush();\n"
            "            return outFile.getAbsolutePath();\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-attach", "Copying picked document failed: " + t.getMessage());\n'
            "            try { outFile.delete(); } catch (Throwable ignored) {}\n"
            '            return "";\n'
            "        }\n"
            "    }\n\n"
            "    public void shareTextOrFile(String title, String content, String filePath) {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return;\n"
            "        }\n"
            "        try {\n"
            '            String shareTitle = (title != null && !title.trim().isEmpty()) ? title.trim() : "Euv Agent Export";\n'
            '            String body = content != null ? content : "";\n'
            "            if (body.isEmpty() && filePath != null && !filePath.trim().isEmpty()) {\n"
            "                File f = new File(filePath.trim());\n"
            "                if (f.isFile() && f.length() > 0 && f.length() <= 512 * 1024) {\n"
            "                    try (FileInputStream fis = new FileInputStream(f)) {\n"
            "                        byte[] bytes = new byte[(int) f.length()];\n"
            "                        int off = 0;\n"
            "                        while (off < bytes.length) {\n"
            "                            int r = fis.read(bytes, off, bytes.length - off);\n"
            "                            if (r <= 0) break;\n"
            "                            off += r;\n"
            "                        }\n"
            "                        body = new String(bytes, 0, off, StandardCharsets.UTF_8);\n"
            "                    } catch (Throwable ignored) {\n"
            "                        body = filePath.trim();\n"
            "                    }\n"
            "                } else {\n"
            "                    body = filePath.trim();\n"
            "                }\n"
            "            }\n"
            "            Intent send = new Intent(Intent.ACTION_SEND);\n"
            '            send.setType("text/plain");\n'
            "            send.putExtra(Intent.EXTRA_SUBJECT, shareTitle);\n"
            "            send.putExtra(Intent.EXTRA_TEXT, body);\n"
            "            Intent chooser = Intent.createChooser(send, shareTitle);\n"
            "            startActivity(chooser);\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-share", "Share chooser failed: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    private static void writeLeInt(byte[] buf, int off, int value) {\n"
            "        buf[off] = (byte) (value & 0xFF);\n"
            "        buf[off + 1] = (byte) ((value >> 8) & 0xFF);\n"
            "        buf[off + 2] = (byte) ((value >> 16) & 0xFF);\n"
            "        buf[off + 3] = (byte) ((value >> 24) & 0xFF);\n"
            "    }\n\n"
            "    private static void writeLeShort(byte[] buf, int off, short value) {\n"
            "        buf[off] = (byte) (value & 0xFF);\n"
            "        buf[off + 1] = (byte) ((value >> 8) & 0xFF);\n"
            "    }\n\n"
            "    private static byte[] buildPcmWavHeader(int sampleRate, int channels, int bitsPerSample, int dataBytes) {\n"
            "        byte[] hdr = new byte[44];\n"
            "        int byteRate = sampleRate * channels * (bitsPerSample / 8);\n"
            "        short blockAlign = (short) (channels * (bitsPerSample / 8));\n"
            "        hdr[0] = 'R'; hdr[1] = 'I'; hdr[2] = 'F'; hdr[3] = 'F';\n"
            "        writeLeInt(hdr, 4, 36 + dataBytes);\n"
            "        hdr[8] = 'W'; hdr[9] = 'A'; hdr[10] = 'V'; hdr[11] = 'E';\n"
            "        hdr[12] = 'f'; hdr[13] = 'm'; hdr[14] = 't'; hdr[15] = ' ';\n"
            "        writeLeInt(hdr, 16, 16);\n"
            "        writeLeShort(hdr, 20, (short) 1);\n"
            "        writeLeShort(hdr, 22, (short) channels);\n"
            "        writeLeInt(hdr, 24, sampleRate);\n"
            "        writeLeInt(hdr, 28, byteRate);\n"
            "        writeLeShort(hdr, 32, blockAlign);\n"
            "        writeLeShort(hdr, 34, (short) bitsPerSample);\n"
            "        hdr[36] = 'd'; hdr[37] = 'a'; hdr[38] = 't'; hdr[39] = 'a';\n"
            "        writeLeInt(hdr, 40, dataBytes);\n"
            "        return hdr;\n"
            "    }\n\n"
            "    private AudioAttributes buildVoiceAudioAttributes() {\n"
            "        return new AudioAttributes.Builder()\n"
            "            .setUsage(AudioAttributes.USAGE_MEDIA)\n"
            "            .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)\n"
            "            .build();\n"
            "    }\n\n"
            "    private void ensureAudioDeviceCallbackRegistered() {\n"
            "        try {\n"
            "            if (activeAudioDeviceCallback != null) {\n"
            "                return;\n"
            "            }\n"
            "            AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);\n"
            "            if (am == null) {\n"
            "                return;\n"
            "            }\n"
            "            AudioDeviceCallback cb = new AudioDeviceCallback() {\n"
            "                @Override\n"
            "                @SuppressWarnings(\"deprecation\")\n"
            "                public void onAudioDevicesAdded(AudioDeviceInfo[] addedDevices) {\n"
            "                    try {\n"
            "                        if (addedDevices != null) {\n"
            "                            for (AudioDeviceInfo dev : addedDevices) {\n"
            "                                int k = dev.getType();\n"
            "                                if (k == AudioDeviceInfo.TYPE_BLUETOOTH_A2DP || k == AudioDeviceInfo.TYPE_BLUETOOTH_SCO || k == 26 || k == 27 || k == AudioDeviceInfo.TYPE_WIRED_HEADSET || k == AudioDeviceInfo.TYPE_WIRED_HEADPHONES || k == AudioDeviceInfo.TYPE_USB_HEADSET) {\n"
            "                                    if (Build.VERSION.SDK_INT >= 31) { am.clearCommunicationDevice(); } else { am.setSpeakerphoneOn(false); }\n"
            "                                    break;\n"
            "                                }\n"
            "                            }\n"
            "                        }\n"
            "                        EuvNativeBridge.requestFrameWakeup();\n"
            "                    } catch (Throwable ignored) {}\n"
            "                }\n"
            "                @Override\n"
            "                public void onAudioDevicesRemoved(AudioDeviceInfo[] removedDevices) {\n"
            "                    try { EuvNativeBridge.requestFrameWakeup(); } catch (Throwable ignored) {}\n"
            "                }\n"
            "            };\n"
            "            am.registerAudioDeviceCallback(cb, new Handler(android.os.Looper.getMainLooper()));\n"
            "            activeAudioDeviceCallback = cb;\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "registerAudioDeviceCallback skipped: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    private void requestVoiceCallAudioFocus() {\n"
            "        try {\n"
            "            ensureAudioDeviceCallbackRegistered();\n"
            "            AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);\n"
            "            if (am == null) {\n"
            "                return;\n"
            "            }\n"
            "            if (Build.VERSION.SDK_INT >= 26) {\n"
            "                AudioFocusRequest req = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK)\n"
            "                    .setAudioAttributes(buildVoiceAudioAttributes())\n"
            "                    .setAcceptsDelayedFocusGain(true)\n"
            "                    .setWillPauseWhenDucked(false)\n"
            "                    .setOnAudioFocusChangeListener(safeAudioFocusListener)\n"
            "                    .build();\n"
            "                activeAudioFocusRequest = req;\n"
            "                am.requestAudioFocus(req);\n"
            "            } else {\n"
            "                am.requestAudioFocus(safeAudioFocusListener, AudioManager.STREAM_VOICE_CALL, AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK);\n"
            "            }\n"
            "            try { am.setMode(AudioManager.MODE_IN_COMMUNICATION); } catch (Throwable ignored) {}\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "requestVoiceCallAudioFocus degraded safely: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    private void abandonVoiceCallAudioFocus() {\n"
            "        try {\n"
            "            AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);\n"
            "            if (am != null) {\n"
            "                if (Build.VERSION.SDK_INT >= 26 && activeAudioFocusRequest instanceof AudioFocusRequest) {\n"
            "                    am.abandonAudioFocusRequest((AudioFocusRequest) activeAudioFocusRequest);\n"
            "                } else if (Build.VERSION.SDK_INT < 26) {\n"
            "                    am.abandonAudioFocus(safeAudioFocusListener);\n"
            "                }\n"
            "                activeAudioFocusRequest = null;\n"
            "            }\n"
            "            if (am != null) {\n"
            "                try { am.setMode(AudioManager.MODE_NORMAL); } catch (Throwable ignored) {}\n"
            "            }\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "abandonVoiceCallAudioFocus skipped: " + t.getMessage());\n'
            "        }\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    public String getActiveAudioOutputRoute() {\n"
            "        try {\n"
            "            ensureAudioDeviceCallbackRegistered();\n"
            "            AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);\n"
            "            if (am == null) {\n"
            '                return "speaker";\n'
            "            }\n"
            "            AudioDeviceInfo[] outputs = am.getDevices(AudioManager.GET_DEVICES_OUTPUTS);\n"
            "            if (outputs != null) {\n"
            "                for (AudioDeviceInfo dev : outputs) {\n"
            "                    int kind = dev.getType();\n"
            "                    if (kind == AudioDeviceInfo.TYPE_BLUETOOTH_A2DP\n"
            "                        || kind == AudioDeviceInfo.TYPE_BLUETOOTH_SCO\n"
            "                        || kind == 26\n"
            "                        || kind == 27) {\n"
            '                        return "bluetooth";\n'
            "                    }\n"
            "                }\n"
            "                for (AudioDeviceInfo dev : outputs) {\n"
            "                    int kind = dev.getType();\n"
            "                    if (kind == AudioDeviceInfo.TYPE_WIRED_HEADSET\n"
            "                        || kind == AudioDeviceInfo.TYPE_WIRED_HEADPHONES\n"
            "                        || kind == AudioDeviceInfo.TYPE_USB_HEADSET\n"
            "                        || kind == AudioDeviceInfo.TYPE_USB_DEVICE) {\n"
            '                        return "headphones";\n'
            "                    }\n"
            "                }\n"
            "            }\n"
            "            if (Build.VERSION.SDK_INT >= 31) {\n"
            "                AudioDeviceInfo comm = am.getCommunicationDevice();\n"
            "                if (comm != null) {\n"
            "                    int kind = comm.getType();\n"
            "                    if (kind == AudioDeviceInfo.TYPE_BUILTIN_EARPIECE) {\n"
            '                        return "earpiece";\n'
            "                    }\n"
            "                    if (kind == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER) {\n"
            '                        return "speaker";\n'
            "                    }\n"
            "                }\n"
            "            }\n"
            '            return am.isSpeakerphoneOn() ? "speaker" : "earpiece";\n'
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "getActiveAudioOutputRoute fallback: " + t.getMessage());\n'
            '            return "speaker";\n'
            "        }\n"
            "    }\n\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    public String setAudioOutputRoute(String route) {\n"
            "        try {\n"
            "            ensureAudioDeviceCallbackRegistered();\n"
            "            AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);\n"
            "            if (am == null) {\n"
            '                return "speaker";\n'
            "            }\n"
            '            String norm = route == null ? "auto" : route.trim().toLowerCase();\n'
            '            boolean wantSpeaker = "speaker".equals(norm);\n'
            '            boolean wantEarpiece = "earpiece".equals(norm);\n'
            '            boolean wantBluetooth = "bluetooth".equals(norm);\n'
            '            boolean wantHeadphones = "headphones".equals(norm);\n'
            "            if (Build.VERSION.SDK_INT >= 31) {\n"
            "                List<AudioDeviceInfo> avail = am.getAvailableCommunicationDevices();\n"
            "                if (avail != null) {\n"
            "                    if (wantBluetooth) {\n"
            "                        for (AudioDeviceInfo dev : avail) {\n"
            "                            int kind = dev.getType();\n"
            "                            if (kind == 26 || kind == AudioDeviceInfo.TYPE_BLUETOOTH_SCO) {\n"
            "                                am.setCommunicationDevice(dev);\n"
            "                                EuvNativeBridge.requestFrameWakeup();\n"
            '                                return "bluetooth";\n'
            "                            }\n"
            "                        }\n"
            "                        am.clearCommunicationDevice();\n"
            "                        EuvNativeBridge.requestFrameWakeup();\n"
            "                        return getActiveAudioOutputRoute();\n"
            "                    }\n"
            "                    if (wantHeadphones) {\n"
            "                        for (AudioDeviceInfo dev : avail) {\n"
            "                            int kind = dev.getType();\n"
            "                            if (kind == AudioDeviceInfo.TYPE_WIRED_HEADSET || kind == AudioDeviceInfo.TYPE_USB_HEADSET) {\n"
            "                                am.setCommunicationDevice(dev);\n"
            "                                EuvNativeBridge.requestFrameWakeup();\n"
            '                                return "headphones";\n'
            "                            }\n"
            "                        }\n"
            "                        am.clearCommunicationDevice();\n"
            "                        EuvNativeBridge.requestFrameWakeup();\n"
            "                        return getActiveAudioOutputRoute();\n"
            "                    }\n"
            "                    for (AudioDeviceInfo dev : avail) {\n"
            "                        int kind = dev.getType();\n"
            "                        if (wantSpeaker && kind == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER) {\n"
            "                            am.setCommunicationDevice(dev);\n"
            "                            EuvNativeBridge.requestFrameWakeup();\n"
            '                            return "speaker";\n'
            "                        }\n"
            "                        if (wantEarpiece && kind == AudioDeviceInfo.TYPE_BUILTIN_EARPIECE) {\n"
            "                            am.setCommunicationDevice(dev);\n"
            "                            EuvNativeBridge.requestFrameWakeup();\n"
            '                            return "earpiece";\n'
            "                        }\n"
            "                    }\n"
            "                }\n"
            "                if (!wantSpeaker && !wantEarpiece) {\n"
            "                    am.clearCommunicationDevice();\n"
            "                }\n"
            "            } else {\n"
            "                if (wantBluetooth) {\n"
            "                    am.setSpeakerphoneOn(false);\n"
            "                    try { am.startBluetoothSco(); am.setBluetoothScoOn(true); } catch (Throwable ignored) {}\n"
            "                } else {\n"
            "                    try { am.stopBluetoothSco(); am.setBluetoothScoOn(false); } catch (Throwable ignored) {}\n"
            "                    am.setSpeakerphoneOn(wantSpeaker);\n"
            "                }\n"
            "            }\n"
            "            EuvNativeBridge.requestFrameWakeup();\n"
            "            return getActiveAudioOutputRoute();\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "setAudioOutputRoute degraded safely: " + t.getMessage());\n'
            "            return getActiveAudioOutputRoute();\n"
            "        }\n"
            "    }\n\n"
            "    public boolean playAndroidWavFile(String wavPath) {\n"
            "        if (activityDestroyed || isDestroyed() || wavPath == null || wavPath.trim().isEmpty()) {\n"
            "            return false;\n"
            "        }\n"
            "        File wavFile = new File(wavPath.trim());\n"
            "        if (!wavFile.isFile() || wavFile.length() == 0L) {\n"
            "            return false;\n"
            "        }\n"
            "        stopAndroidWavPlayback();\n"
            "        requestVoiceCallAudioFocus();\n"
            "        MediaPlayer mp = null;\n"
            "        try {\n"
            "            mp = new MediaPlayer();\n"
            "            mp.setAudioAttributes(buildVoiceAudioAttributes());\n"
            "            mp.setDataSource(wavFile.getAbsolutePath());\n"
            "            mp.setOnCompletionListener(player -> {\n"
            "                try { player.release(); } catch (Throwable ignored) {}\n"
            "                synchronized (wavPlayerLock) {\n"
            "                    if (activeWavPlayer == player) { activeWavPlayer = null; }\n"
            "                }\n"
            "            });\n"
            "            mp.setOnErrorListener((player, what, extra) -> {\n"
            '                Log.w("euv-audio", "MediaPlayer error what=" + what + " extra=" + extra);\n'
            "                try { player.release(); } catch (Throwable ignored) {}\n"
            "                synchronized (wavPlayerLock) {\n"
            "                    if (activeWavPlayer == player) { activeWavPlayer = null; }\n"
            "                }\n"
            "                return true;\n"
            "            });\n"
            "            mp.prepare();\n"
            "            synchronized (wavPlayerLock) {\n"
            "                activeWavPlayer = mp;\n"
            "            }\n"
            "            mp.start();\n"
            "            return true;\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "playAndroidWavFile failed safely: " + t.getMessage());\n'
            "            if (mp != null) {\n"
            "                try { mp.release(); } catch (Throwable ignored) {}\n"
            "            }\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    public boolean stopAndroidWavPlayback() {\n"
            "        MediaPlayer mp;\n"
            "        synchronized (wavPlayerLock) {\n"
            "            mp = activeWavPlayer;\n"
            "            activeWavPlayer = null;\n"
            "        }\n"
            "        if (mp != null) {\n"
            "            try { if (mp.isPlaying()) { mp.stop(); } } catch (Throwable ignored) {}\n"
            "            try { mp.reset(); } catch (Throwable ignored) {}\n"
            "            try { mp.release(); } catch (Throwable ignored) {}\n"
            "            return true;\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    private static boolean androidTextContainsCjk(String text) {\n"
            "        if (text == null) { return false; }\n"
            "        for (int i = 0; i < text.length(); i++) {\n"
            "            char ch = text.charAt(i);\n"
            "            if ((ch >= 0x4E00 && ch <= 0x9FFF) || (ch >= 0x3400 && ch <= 0x4DBF)) {\n"
            "                return true;\n"
            "            }\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    private TextToSpeech ensureAndroidTtsReady() {\n"
            "        CountDownLatch latch;\n"
            "        synchronized (androidTtsLock) {\n"
            "            if (androidTts != null && androidTtsReady) {\n"
            "                return androidTts;\n"
            "            }\n"
            "            if (androidTts == null) {\n"
            "                androidTtsReady = false;\n"
            "                final CountDownLatch initLatch = new CountDownLatch(1);\n"
            "                androidTtsInitLatch = initLatch;\n"
            "                androidTts = new TextToSpeech(getApplicationContext(), status -> {\n"
            "                    androidTtsReady = (status == TextToSpeech.SUCCESS);\n"
            "                    initLatch.countDown();\n"
            "                });\n"
            "            }\n"
            "            latch = androidTtsInitLatch;\n"
            "        }\n"
            "        if (latch != null) {\n"
            "            try { latch.await(3000L, TimeUnit.MILLISECONDS); } catch (Throwable ignored) {}\n"
            "        }\n"
            "        synchronized (androidTtsLock) {\n"
            "            return androidTtsReady ? androidTts : null;\n"
            "        }\n"
            "    }\n\n"
            "    public boolean speakAndroidTts(String text, String voice, float rate) {\n"
            "        if (activityDestroyed || isDestroyed() || text == null || text.trim().isEmpty()) {\n"
            "            return false;\n"
            "        }\n"
            "        stopAndroidWavPlayback();\n"
            "        requestVoiceCallAudioFocus();\n"
            "        TextToSpeech tts = ensureAndroidTtsReady();\n"
            "        if (tts == null) {\n"
            "            return false;\n"
            "        }\n"
            "        try {\n"
            "            tts.setAudioAttributes(buildVoiceAudioAttributes());\n"
            "            float safeRate = Math.max(0.5f, Math.min(2.0f, rate > 0.0f ? rate : 1.0f));\n"
            "            tts.setSpeechRate(safeRate);\n"
            "            String rawVoice = voice != null ? voice.trim() : \"\";\n"
            "            String lower = rawVoice.toLowerCase(Locale.US);\n"
            "            Locale targetLocale = androidTextContainsCjk(text) ? Locale.SIMPLIFIED_CHINESE : Locale.US;\n"
            '            if (lower.contains("zh-tw") || lower.contains("breeze2")) { targetLocale = Locale.TRADITIONAL_CHINESE; }\n'
            '            else if (lower.startsWith("zh") || lower.contains("zh_cn") || lower.contains("zh-cn")) { targetLocale = Locale.SIMPLIFIED_CHINESE; }\n'
            '            else if (lower.startsWith("en") || lower.contains("en_us") || lower.contains("en-us")) { targetLocale = Locale.US; }\n'
            '            else if (lower.startsWith("ja") || lower.contains("ja_jp")) { targetLocale = Locale.JAPAN; }\n'
            "            float mappedPitch = 1.0f;\n"
            "            int preferredSlot = 0;\n"
            '            if (lower.contains("breeze2")) { mappedPitch = 1.08f; preferredSlot = 1; }\n'
            '            else if (lower.contains("kokoro")) { mappedPitch = 1.02f; preferredSlot = 2; }\n'
            '            else if (lower.contains("huayan") || lower.contains("piper-zh")) { mappedPitch = 1.12f; preferredSlot = 3; }\n'
            '            else if (lower.contains("matcha")) { mappedPitch = 0.92f; preferredSlot = 4; }\n'
            '            else if (lower.contains("lessac") || lower.contains("piper-en")) { mappedPitch = 0.96f; preferredSlot = 5; }\n'
            "            else if (!lower.isEmpty() && !lower.equals(\"auto\") && !lower.contains(\"system-native\")) {\n"
            "                int h = Math.abs(lower.hashCode());\n"
            "                preferredSlot = h;\n"
            "                mappedPitch = 0.90f + ((h % 5) * 0.05f);\n"
            "            }\n"
            "            tts.setLanguage(targetLocale);\n"
            "            tts.setPitch(mappedPitch);\n"
            "            try {\n"
            "                Set<Voice> allVoices = tts.getVoices();\n"
            "                if (allVoices != null && !allVoices.isEmpty()) {\n"
            "                    String targetLang = targetLocale.getLanguage();\n"
            "                    List<Voice> matching = new ArrayList<>();\n"
            "                    Voice exactMatch = null;\n"
            "                    for (Voice v : allVoices) {\n"
            "                        if (v == null || v.getName() == null) { continue; }\n"
            "                        String vn = v.getName().toLowerCase(Locale.US);\n"
            "                        if (!lower.isEmpty() && (vn.equals(lower) || lower.contains(vn))) {\n"
            "                            exactMatch = v;\n"
            "                            break;\n"
            "                        }\n"
            "                        if (v.getLocale() != null && targetLang.equalsIgnoreCase(v.getLocale().getLanguage())) {\n"
            "                            matching.add(v);\n"
            "                        }\n"
            "                    }\n"
            "                    if (exactMatch != null) {\n"
            "                        tts.setVoice(exactMatch);\n"
            "                    } else if (!matching.isEmpty()) {\n"
            "                        Collections.sort(matching, (a, b) -> {\n"
            "                            int netCmp = Boolean.compare(a.isNetworkConnectionRequired(), b.isNetworkConnectionRequired());\n"
            "                            if (netCmp != 0) { return netCmp; }\n"
            "                            int qCmp = Integer.compare(b.getQuality(), a.getQuality());\n"
            "                            if (qCmp != 0) { return qCmp; }\n"
            "                            return a.getName().compareTo(b.getName());\n"
            "                        });\n"
            "                        Voice chosen = matching.get(preferredSlot % matching.size());\n"
            "                        tts.setVoice(chosen);\n"
            "                    }\n"
            "                }\n"
            "            } catch (Throwable ignored) {}\n"
            '            int rc = tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "euv-tts-" + System.currentTimeMillis());\n'
            "            EuvNativeBridge.requestFrameWakeup();\n"
            "            return rc == TextToSpeech.SUCCESS;\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "speakAndroidTts failed: " + t.getMessage());\n'
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    public boolean stopAndroidTts() {\n"
            "        boolean stoppedWav = stopAndroidWavPlayback();\n"
            "        TextToSpeech tts;\n"
            "        synchronized (androidTtsLock) {\n"
            "            tts = androidTts;\n"
            "        }\n"
            "        boolean stoppedTts = false;\n"
            "        if (tts != null) {\n"
            "            try { tts.stop(); stoppedTts = true; } catch (Throwable ignored) {}\n"
            "        }\n"
            "        return stoppedWav || stoppedTts;\n"
            "    }\n\n"
            "    public boolean isAndroidVoiceSpeaking() {\n"
            "        boolean wavPlaying = false;\n"
            "        synchronized (wavPlayerLock) {\n"
            "            try {\n"
            "                wavPlaying = activeWavPlayer != null && activeWavPlayer.isPlaying();\n"
            "            } catch (Throwable ignored) {}\n"
            "        }\n"
            "        boolean ttsPlaying = false;\n"
            "        synchronized (androidTtsLock) {\n"
            "            try {\n"
            "                ttsPlaying = androidTts != null && androidTtsReady && androidTts.isSpeaking();\n"
            "            } catch (Throwable ignored) {}\n"
            "        }\n"
            "        return wavPlaying || ttsPlaying;\n"
            "    }\n\n"
            "    private byte[] extractRawPcm16FromWavFile(File wavFile) {\n"
            "        try (FileInputStream in = new FileInputStream(wavFile)) {\n"
            "            ByteArrayOutputStream out = new ByteArrayOutputStream();\n"
            "            byte[] buf = new byte[8192];\n"
            "            int n;\n"
            "            while ((n = in.read(buf)) > 0) {\n"
            "                out.write(buf, 0, n);\n"
            "            }\n"
            "            byte[] all = out.toByteArray();\n"
            "            if (all.length <= 44) {\n"
            "                return new byte[0];\n"
            "            }\n"
            "            int dataOffset = 44;\n"
            "            int dataLen = all.length - 44;\n"
            "            if (all[0] == 'R' && all[1] == 'I' && all[2] == 'F' && all[3] == 'F') {\n"
            "                int pos = 12;\n"
            "                while (pos + 8 <= all.length) {\n"
            "                    int chunkSize = (all[pos + 4] & 0xFF)\n"
            "                        | ((all[pos + 5] & 0xFF) << 8)\n"
            "                        | ((all[pos + 6] & 0xFF) << 16)\n"
            "                        | ((all[pos + 7] & 0xFF) << 24);\n"
            "                    if (all[pos] == 'd' && all[pos + 1] == 'a' && all[pos + 2] == 't' && all[pos + 3] == 'a') {\n"
            "                        dataOffset = pos + 8;\n"
            "                        dataLen = Math.max(0, Math.min(chunkSize, all.length - dataOffset));\n"
            "                        break;\n"
            "                    }\n"
            "                    pos += 8 + Math.max(0, chunkSize) + (chunkSize & 1);\n"
            "                }\n"
            "            }\n"
            "            byte[] pcm = new byte[dataLen];\n"
            "            System.arraycopy(all, dataOffset, pcm, 0, dataLen);\n"
            "            return pcm;\n"
            "        } catch (Throwable ignored) {\n"
            "            return new byte[0];\n"
            "        }\n"
            "    }\n\n"
            "    private String runAndroidSpeechRecognizerOnce(final byte[] pcmBytes, final String langTag, final boolean preferOnDevice) {\n"
            "        synchronized (speechRecognizerLock) {\n"
            "            final AtomicReference<String> outcome = new AtomicReference<>(\"ERR:Android SpeechRecognizer timed out\");\n"
            "            final CountDownLatch doneLatch = new CountDownLatch(1);\n"
            "            final CountDownLatch readyLatch = new CountDownLatch(1);\n"
            "            runOnUiThread(() -> {\n"
            "                SpeechRecognizer recognizer = null;\n"
            "                ParcelFileDescriptor readPfd = null;\n"
            "                ParcelFileDescriptor writePfd = null;\n"
            "                try {\n"
            "                    if (preferOnDevice && Build.VERSION.SDK_INT >= 31 && SpeechRecognizer.isOnDeviceRecognitionAvailable(this)) {\n"
            "                        recognizer = SpeechRecognizer.createOnDeviceSpeechRecognizer(this);\n"
            "                    } else if (SpeechRecognizer.isRecognitionAvailable(this)) {\n"
            "                        recognizer = SpeechRecognizer.createSpeechRecognizer(this);\n"
            "                    }\n"
            "                    if (recognizer == null) {\n"
            '                        outcome.set("ERR:Android SpeechRecognizer unavailable on device");\n'
            "                        readyLatch.countDown();\n"
            "                        doneLatch.countDown();\n"
            "                        return;\n"
            "                    }\n"
            "                    ParcelFileDescriptor[] pipe = ParcelFileDescriptor.createPipe();\n"
            "                    readPfd = pipe[0];\n"
            "                    writePfd = pipe[1];\n"
            "                    final SpeechRecognizer activeRec = recognizer;\n"
            "                    final ParcelFileDescriptor activeReadPfd = readPfd;\n"
            "                    final ParcelFileDescriptor activeWritePfd = writePfd;\n"
            "                    final AtomicReference<String> bestPartial = new AtomicReference<>(\"\");\n"
            "                    activeRec.setRecognitionListener(new RecognitionListener() {\n"
            "                        private void finishWith(String msg) {\n"
            "                            outcome.set(msg);\n"
            "                            readyLatch.countDown();\n"
            "                            try { activeRec.destroy(); } catch (Throwable ignored) {}\n"
            "                            try { activeReadPfd.close(); } catch (Throwable ignored) {}\n"
            "                            try { activeWritePfd.close(); } catch (Throwable ignored) {}\n"
            "                            doneLatch.countDown();\n"
            "                        }\n"
            "                        @Override public void onReadyForSpeech(Bundle params) { readyLatch.countDown(); }\n"
            "                        @Override public void onBeginningOfSpeech() {}\n"
            "                        @Override public void onRmsChanged(float rmsdB) {}\n"
            "                        @Override public void onBufferReceived(byte[] buffer) {}\n"
            "                        @Override public void onEndOfSpeech() {}\n"
            "                        @Override public void onError(int error) {\n"
            "                            String partial = bestPartial.get();\n"
            "                            if (partial != null && !partial.trim().isEmpty()) {\n"
            '                                finishWith("OK:" + partial.trim());\n'
            "                            } else {\n"
            '                                finishWith("ERR:Android SpeechRecognizer error code " + error);\n'
            "                            }\n"
            "                        }\n"
            "                        @Override public void onResults(Bundle results) {\n"
            "                            ArrayList<String> matches = results != null ? results.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION) : null;\n"
            "                            String text = (matches != null && !matches.isEmpty()) ? matches.get(0) : bestPartial.get();\n"
            "                            if (text != null && !text.trim().isEmpty()) {\n"
            '                                finishWith("OK:" + text.trim());\n'
            "                            } else {\n"
            '                                finishWith("ERR:Android SpeechRecognizer produced empty transcript");\n'
            "                            }\n"
            "                        }\n"
            "                        @Override public void onPartialResults(Bundle partialResults) {\n"
            "                            ArrayList<String> matches = partialResults != null ? partialResults.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION) : null;\n"
            "                            if (matches != null && !matches.isEmpty() && matches.get(0) != null && !matches.get(0).trim().isEmpty()) {\n"
            "                                bestPartial.set(matches.get(0).trim());\n"
            "                            }\n"
            "                        }\n"
            "                        @Override public void onEvent(int eventType, Bundle params) {}\n"
            "                    });\n"
            "                    Intent intent = new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE, langTag);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_AUDIO_SOURCE, activeReadPfd);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_AUDIO_SOURCE_CHANNEL_COUNT, 1);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_AUDIO_SOURCE_ENCODING, AudioFormat.ENCODING_PCM_16BIT);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_AUDIO_SOURCE_SAMPLING_RATE, 16000);\n"
            "                    activeRec.startListening(intent);\n"
            "                    Thread feedThread = new Thread(() -> {\n"
            "                        try { readyLatch.await(800L, TimeUnit.MILLISECONDS); } catch (Throwable ignored) {}\n"
            "                        try (ParcelFileDescriptor.AutoCloseOutputStream out = new ParcelFileDescriptor.AutoCloseOutputStream(activeWritePfd)) {\n"
            "                            int offset = 0;\n"
            "                            int chunk = 3200;\n"
            "                            while (offset < pcmBytes.length) {\n"
            "                                int len = Math.min(chunk, pcmBytes.length - offset);\n"
            "                                out.write(pcmBytes, offset, len);\n"
            "                                out.flush();\n"
            "                                offset += len;\n"
            "                            }\n"
            "                        } catch (Throwable ignored) {}\n"
            '                    }, "euv-stt-pipe");\n'
            "                    feedThread.setDaemon(true);\n"
            "                    feedThread.start();\n"
            "                } catch (Throwable t) {\n"
            '                    outcome.set("ERR:Android SpeechRecognizer launch failed: " + t.getMessage());\n'
            "                    readyLatch.countDown();\n"
            "                    if (recognizer != null) { try { recognizer.destroy(); } catch (Throwable ignored) {} }\n"
            "                    if (readPfd != null) { try { readPfd.close(); } catch (Throwable ignored) {} }\n"
            "                    if (writePfd != null) { try { writePfd.close(); } catch (Throwable ignored) {} }\n"
            "                    doneLatch.countDown();\n"
            "                }\n"
            "            });\n"
            "            try { doneLatch.await(15000L, TimeUnit.MILLISECONDS); } catch (Throwable ignored) {}\n"
            "            return outcome.get();\n"
            "        }\n"
            "    }\n\n"
            "    private String runAndroidLiveMicSpeechRecognizerOnce(final String langTag, final boolean preferOnDevice) {\n"
            "        if (!hasRecordAudioPermission()) {\n"
            "            runOnUiThread(this::ensureRecordAudioPermission);\n"
            '            return "ERR:Android RECORD_AUDIO permission not granted";\n'
            "        }\n"
            "        synchronized (speechRecognizerLock) {\n"
            "            final AtomicReference<String> outcome = new AtomicReference<>(\"ERR:Android live SpeechRecognizer timed out\");\n"
            "            final CountDownLatch doneLatch = new CountDownLatch(1);\n"
            "            runOnUiThread(() -> {\n"
            "                SpeechRecognizer recognizer = null;\n"
            "                try {\n"
            "                    if (preferOnDevice && Build.VERSION.SDK_INT >= 31 && SpeechRecognizer.isOnDeviceRecognitionAvailable(this)) {\n"
            "                        recognizer = SpeechRecognizer.createOnDeviceSpeechRecognizer(this);\n"
            "                    } else if (SpeechRecognizer.isRecognitionAvailable(this)) {\n"
            "                        recognizer = SpeechRecognizer.createSpeechRecognizer(this);\n"
            "                    }\n"
            "                    if (recognizer == null) {\n"
            '                        outcome.set("ERR:Android SpeechRecognizer unavailable on device");\n'
            "                        doneLatch.countDown();\n"
            "                        return;\n"
            "                    }\n"
            "                    final SpeechRecognizer activeRec = recognizer;\n"
            "                    final AtomicReference<String> bestPartial = new AtomicReference<>(\"\");\n"
            "                    activeRec.setRecognitionListener(new RecognitionListener() {\n"
            "                        private void finishWith(String msg) {\n"
            "                            outcome.set(msg);\n"
            "                            try { activeRec.destroy(); } catch (Throwable ignored) {}\n"
            "                            doneLatch.countDown();\n"
            "                        }\n"
            "                        @Override public void onReadyForSpeech(Bundle params) {}\n"
            "                        @Override public void onBeginningOfSpeech() {}\n"
            "                        @Override public void onRmsChanged(float rmsdB) {}\n"
            "                        @Override public void onBufferReceived(byte[] buffer) {}\n"
            "                        @Override public void onEndOfSpeech() {}\n"
            "                        @Override public void onError(int error) {\n"
            "                            String partial = bestPartial.get();\n"
            "                            if (partial != null && !partial.trim().isEmpty()) {\n"
            '                                finishWith("OK:" + partial.trim());\n'
            "                            } else {\n"
            '                                finishWith("ERR:Android live SpeechRecognizer error code " + error);\n'
            "                            }\n"
            "                        }\n"
            "                        @Override public void onResults(Bundle results) {\n"
            "                            ArrayList<String> matches = results != null ? results.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION) : null;\n"
            "                            String text = (matches != null && !matches.isEmpty()) ? matches.get(0) : bestPartial.get();\n"
            "                            if (text != null && !text.trim().isEmpty()) {\n"
            '                                finishWith("OK:" + text.trim());\n'
            "                            } else {\n"
            '                                finishWith("OK:");\n'
            "                            }\n"
            "                        }\n"
            "                        @Override public void onPartialResults(Bundle partialResults) {\n"
            "                            ArrayList<String> matches = partialResults != null ? partialResults.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION) : null;\n"
            "                            if (matches != null && !matches.isEmpty() && matches.get(0) != null && !matches.get(0).trim().isEmpty()) {\n"
            "                                bestPartial.set(matches.get(0).trim());\n"
            "                            }\n"
            "                        }\n"
            "                        @Override public void onEvent(int eventType, Bundle params) {}\n"
            "                    });\n"
            "                    Intent intent = new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE, langTag);\n"
            "                    intent.putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true);\n"
            "                    activeRec.startListening(intent);\n"
            "                } catch (Throwable t) {\n"
            '                    outcome.set("ERR:Android live SpeechRecognizer launch failed: " + t.getMessage());\n'
            "                    if (recognizer != null) { try { recognizer.destroy(); } catch (Throwable ignored) {} }\n"
            "                    doneLatch.countDown();\n"
            "                }\n"
            "            });\n"
            "            try { doneLatch.await(10000L, TimeUnit.MILLISECONDS); } catch (Throwable ignored) {}\n"
            "            return outcome.get();\n"
            "        }\n"
            "    }\n\n"
            "    public byte[] transcribeAndroidAudioFile(String wavPath, String lang) {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            '            return "ERR:Android activity unavailable for speech recognition".getBytes(StandardCharsets.UTF_8);\n'
            "        }\n"
            "        final String langTag = (lang != null && !lang.trim().isEmpty() && !lang.trim().equalsIgnoreCase(\"auto\"))\n"
            "            ? lang.trim()\n"
            '            : Locale.getDefault().toLanguageTag();\n'
            "        if (wavPath == null || wavPath.trim().isEmpty()) {\n"
            "            String liveFirst = runAndroidLiveMicSpeechRecognizerOnce(langTag, true);\n"
            '            if (liveFirst != null && liveFirst.startsWith("OK:")) {\n'
            "                return liveFirst.getBytes(StandardCharsets.UTF_8);\n"
            "            }\n"
            "            if (SpeechRecognizer.isRecognitionAvailable(this)) {\n"
            "                String liveSecond = runAndroidLiveMicSpeechRecognizerOnce(langTag, false);\n"
            "                if (liveSecond != null && !liveSecond.isEmpty()) {\n"
            "                    return liveSecond.getBytes(StandardCharsets.UTF_8);\n"
            "                }\n"
            "            }\n"
            '            return (liveFirst != null ? liveFirst : "ERR:Android live SpeechRecognizer failed").getBytes(StandardCharsets.UTF_8);\n'
            "        }\n"
            "        File wavFile = new File(wavPath.trim());\n"
            "        if (!wavFile.isFile() || wavFile.length() <= 44L) {\n"
            '            return "ERR:Recorded Android audio file is empty".getBytes(StandardCharsets.UTF_8);\n'
            "        }\n"
            "        if (Build.VERSION.SDK_INT < 33) {\n"
            '            return "ERR:Android file SpeechRecognizer requires API 33+ or configured OpenAI STT fallback".getBytes(StandardCharsets.UTF_8);\n'
            "        }\n"
            "        byte[] pcmBytes = extractRawPcm16FromWavFile(wavFile);\n"
            "        if (pcmBytes.length < 32) {\n"
            '            return "ERR:Recorded Android audio file has no PCM frames".getBytes(StandardCharsets.UTF_8);\n'
            "        }\n"
            "        String first = runAndroidSpeechRecognizerOnce(pcmBytes, langTag, true);\n"
            '        if (first != null && first.startsWith("OK:")) {\n'
            "            return first.getBytes(StandardCharsets.UTF_8);\n"
            "        }\n"
            "        if (SpeechRecognizer.isRecognitionAvailable(this)) {\n"
            "            String second = runAndroidSpeechRecognizerOnce(pcmBytes, langTag, false);\n"
            '            if (second != null && second.startsWith("OK:")) {\n'
            "                return second.getBytes(StandardCharsets.UTF_8);\n"
            "            }\n"
            "            if (second != null && !second.isEmpty()) {\n"
            "                return second.getBytes(StandardCharsets.UTF_8);\n"
            "            }\n"
            "        }\n"
            '        return (first != null ? first : "ERR:Android SpeechRecognizer failed").getBytes(StandardCharsets.UTF_8);\n'
            "    }\n\n"
            "    public boolean startAndroidMicRecording(String wavPath) {\n"
            "        if (activityDestroyed || isDestroyed() || wavPath == null || wavPath.trim().isEmpty()) {\n"
            "            return false;\n"
            "        }\n"
            "        if (!hasRecordAudioPermission()) {\n"
            "            pendingMicWavPath = wavPath.trim();\n"
            "            runOnUiThread(this::ensureRecordAudioPermission);\n"
            "            return false;\n"
            "        }\n"
            "        stopAndroidMicRecording();\n"
            "        requestVoiceCallAudioFocus();\n"
            "        final int sampleRate = 16000;\n"
            "        final int channelCfg = AudioFormat.CHANNEL_IN_MONO;\n"
            "        final int audioFmt = AudioFormat.ENCODING_PCM_16BIT;\n"
            "        int minBuf = AudioRecord.getMinBufferSize(sampleRate, channelCfg, audioFmt);\n"
            "        int bufSize = Math.max(minBuf > 0 ? minBuf * 2 : 4096, 4096);\n"
            "        AudioRecord rec = null;\n"
            "        try {\n"
            "            int[] sources = new int[] {\n"
            "                MediaRecorder.AudioSource.VOICE_COMMUNICATION,\n"
            "                MediaRecorder.AudioSource.VOICE_RECOGNITION,\n"
            "                MediaRecorder.AudioSource.MIC\n"
            "            };\n"
            "            for (int src : sources) {\n"
            "                AudioRecord candidate = null;\n"
            "                try {\n"
            "                    candidate = new AudioRecord(src, sampleRate, channelCfg, audioFmt, bufSize);\n"
            "                    if (candidate.getState() == AudioRecord.STATE_INITIALIZED) {\n"
            "                        rec = candidate;\n"
            "                        break;\n"
            "                    }\n"
            "                } catch (Throwable ignored) {}\n"
            "                if (candidate != null) {\n"
            "                    try { candidate.release(); } catch (Throwable ignored) {}\n"
            "                }\n"
            "            }\n"
            "            if (rec == null || rec.getState() != AudioRecord.STATE_INITIALIZED) {\n"
            "                if (rec != null) { try { rec.release(); } catch (Throwable ignored) {} }\n"
            "                return false;\n"
            "            }\n"
            "            final AudioRecord recorder = rec;\n"
            "            final File outFile = new File(wavPath.trim());\n"
            "            File parent = outFile.getParentFile();\n"
            "            if (parent != null && !parent.exists()) {\n"
            "                parent.mkdirs();\n"
            "            }\n"
            "            recorder.startRecording();\n"
            "            if (recorder.getRecordingState() != AudioRecord.RECORDSTATE_RECORDING) {\n"
            "                try { recorder.release(); } catch (Throwable ignored) {}\n"
            "                return false;\n"
            "            }\n"
            "            micRecordingActive = true;\n"
            "            Thread worker = new Thread(() -> {\n"
            "                int totalPcmBytes = 0;\n"
            "                try (FileOutputStream fos = new FileOutputStream(outFile)) {\n"
            "                    fos.write(buildPcmWavHeader(sampleRate, 1, 16, 0));\n"
            "                    byte[] pcmBuf = new byte[bufSize];\n"
            "                    while (micRecordingActive) {\n"
            "                        int n;\n"
            "                        try {\n"
            "                            n = recorder.read(pcmBuf, 0, pcmBuf.length);\n"
            "                        } catch (Throwable readErr) {\n"
            '                            Log.w("euv-audio", "AudioRecord read interrupted safely: " + readErr.getMessage());\n'
            "                            break;\n"
            "                        }\n"
            "                        if (n > 0) {\n"
            "                            fos.write(pcmBuf, 0, n);\n"
            "                            totalPcmBytes += n;\n"
            "                        } else if (n < 0) {\n"
            "                            break;\n"
            "                        }\n"
            "                    }\n"
            "                    fos.flush();\n"
            "                } catch (Throwable t) {\n"
            '                    Log.w("euv-audio", "AudioRecord capture write failed: " + t.getMessage());\n'
            "                } finally {\n"
            "                    try {\n"
            "                        if (outFile.isFile() && outFile.length() >= 44) {\n"
            '                            try (RandomAccessFile raf = new RandomAccessFile(outFile, "rw")) {\n'
            "                                raf.seek(0);\n"
            "                                raf.write(buildPcmWavHeader(sampleRate, 1, 16, totalPcmBytes));\n"
            "                            }\n"
            "                        }\n"
            "                    } catch (Throwable ignored) {}\n"
            "                }\n"
            '            }, "euv-mic-wav");\n'
            "            synchronized (micRecordLock) {\n"
            "                activeMicRecorder = recorder;\n"
            "                activeMicThread = worker;\n"
            "            }\n"
            "            worker.start();\n"
            "            return true;\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "startAndroidMicRecording failed: " + t.getMessage());\n'
            "            micRecordingActive = false;\n"
            "            if (rec != null) {\n"
            "                try { rec.release(); } catch (Throwable ignored) {}\n"
            "            }\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    public boolean stopAndroidMicRecording() {\n"
            "        AudioRecord rec;\n"
            "        Thread worker;\n"
            "        synchronized (micRecordLock) {\n"
            "            micRecordingActive = false;\n"
            "            rec = activeMicRecorder;\n"
            "            worker = activeMicThread;\n"
            "            activeMicRecorder = null;\n"
            "            activeMicThread = null;\n"
            "        }\n"
            "        if (rec != null) {\n"
            "            try { rec.stop(); } catch (Throwable ignored) {}\n"
            "        }\n"
            "        if (worker != null) {\n"
            "            try { worker.join(1500L); } catch (Throwable ignored) {}\n"
            "        }\n"
            "        if (rec != null) {\n"
            "            try { rec.release(); } catch (Throwable ignored) {}\n"
            "        }\n"
            "        abandonVoiceCallAudioFocus();\n"
            "        return rec != null;\n"
            "    }\n\n"
            "    public boolean startAndroidLivePcmCapture() {\n"
            "        if (activityDestroyed || isDestroyed()) {\n"
            "            return false;\n"
            "        }\n"
            "        if (!hasRecordAudioPermission()) {\n"
            "            runOnUiThread(this::ensureRecordAudioPermission);\n"
            "            return false;\n"
            "        }\n"
            "        stopAndroidLivePcmCapture();\n"
            "        requestVoiceCallAudioFocus();\n"
            "        final int sampleRate = 16000;\n"
            "        final int channelCfg = AudioFormat.CHANNEL_IN_MONO;\n"
            "        final int audioFmt = AudioFormat.ENCODING_PCM_16BIT;\n"
            "        int minBuf = AudioRecord.getMinBufferSize(sampleRate, channelCfg, audioFmt);\n"
            "        int bufSize = Math.max(minBuf > 0 ? minBuf * 2 : 4096, 4096);\n"
            "        AudioRecord rec = null;\n"
            "        try {\n"
            "            int[] sources = new int[] {\n"
            "                MediaRecorder.AudioSource.VOICE_COMMUNICATION,\n"
            "                MediaRecorder.AudioSource.VOICE_RECOGNITION,\n"
            "                MediaRecorder.AudioSource.MIC\n"
            "            };\n"
            "            for (int src : sources) {\n"
            "                AudioRecord cand = null;\n"
            "                try {\n"
            "                    cand = new AudioRecord(src, sampleRate, channelCfg, audioFmt, bufSize);\n"
            "                    if (cand.getState() == AudioRecord.STATE_INITIALIZED) {\n"
            "                        rec = cand;\n"
            "                        break;\n"
            "                    }\n"
            "                } catch (Throwable ignored) {}\n"
            "                if (cand != null) { try { cand.release(); } catch (Throwable ignored) {} }\n"
            "            }\n"
            "            if (rec == null || rec.getState() != AudioRecord.STATE_INITIALIZED) {\n"
            "                if (rec != null) { try { rec.release(); } catch (Throwable ignored) {} }\n"
            "                return false;\n"
            "            }\n"
            "            rec.startRecording();\n"
            "            if (rec.getRecordingState() != AudioRecord.RECORDSTATE_RECORDING) {\n"
            "                try { rec.release(); } catch (Throwable ignored) {}\n"
            "                return false;\n"
            "            }\n"
            "            int sessionId = rec.getAudioSessionId();\n"
            "            AcousticEchoCanceler aec = null;\n"
            "            NoiseSuppressor ns = null;\n"
            "            AutomaticGainControl agc = null;\n"
            "            try {\n"
            "                if (AcousticEchoCanceler.isAvailable()) {\n"
            "                    aec = AcousticEchoCanceler.create(sessionId);\n"
            "                    if (aec != null) { aec.setEnabled(true); }\n"
            "                }\n"
            "            } catch (Throwable ignored) {}\n"
            "            try {\n"
            "                if (NoiseSuppressor.isAvailable()) {\n"
            "                    ns = NoiseSuppressor.create(sessionId);\n"
            "                    if (ns != null) { ns.setEnabled(true); }\n"
            "                }\n"
            "            } catch (Throwable ignored) {}\n"
            "            try {\n"
            "                if (AutomaticGainControl.isAvailable()) {\n"
            "                    agc = AutomaticGainControl.create(sessionId);\n"
            "                    if (agc != null) { agc.setEnabled(true); }\n"
            "                }\n"
            "            } catch (Throwable ignored) {}\n"
            "            synchronized (livePcmLock) {\n"
            "                activeLivePcmRecorder = rec;\n"
            "                activeLiveAec = aec;\n"
            "                activeLiveNs = ns;\n"
            "                activeLiveAgc = agc;\n"
            "                livePcmActive = true;\n"
            "            }\n"
            "            return true;\n"
            "        } catch (Throwable t) {\n"
            '            Log.w("euv-audio", "startAndroidLivePcmCapture failed: " + t.getMessage());\n'
            "            if (rec != null) { try { rec.release(); } catch (Throwable ignored) {} }\n"
            "            return false;\n"
            "        }\n"
            "    }\n\n"
            "    public byte[] readAndroidLivePcmFrame(int maxSamples) {\n"
            "        AudioRecord rec;\n"
            "        synchronized (livePcmLock) {\n"
            "            if (!livePcmActive || activeLivePcmRecorder == null) { return new byte[0]; }\n"
            "            rec = activeLivePcmRecorder;\n"
            "        }\n"
            "        int wantBytes = Math.max(2, Math.min(maxSamples, 8192) * 2);\n"
            "        byte[] buf = new byte[wantBytes];\n"
            "        try {\n"
            "            int n = rec.read(buf, 0, wantBytes);\n"
            "            if (n <= 0) { return new byte[0]; }\n"
            "            int even = n - (n & 1);\n"
            "            if (even == buf.length) { return buf; }\n"
            "            byte[] trimmed = new byte[even];\n"
            "            System.arraycopy(buf, 0, trimmed, 0, even);\n"
            "            return trimmed;\n"
            "        } catch (Throwable ignored) {\n"
            "            return new byte[0];\n"
            "        }\n"
            "    }\n\n"
            "    public boolean stopAndroidLivePcmCapture() {\n"
            "        AudioRecord rec;\n"
            "        AcousticEchoCanceler aec;\n"
            "        NoiseSuppressor ns;\n"
            "        AutomaticGainControl agc;\n"
            "        synchronized (livePcmLock) {\n"
            "            livePcmActive = false;\n"
            "            rec = activeLivePcmRecorder;\n"
            "            activeLivePcmRecorder = null;\n"
            "            aec = activeLiveAec;\n"
            "            activeLiveAec = null;\n"
            "            ns = activeLiveNs;\n"
            "            activeLiveNs = null;\n"
            "            agc = activeLiveAgc;\n"
            "            activeLiveAgc = null;\n"
            "        }\n"
            "        if (aec != null) { try { aec.release(); } catch (Throwable ignored) {} }\n"
            "        if (ns != null) { try { ns.release(); } catch (Throwable ignored) {} }\n"
            "        if (agc != null) { try { agc.release(); } catch (Throwable ignored) {} }\n"
            "        if (rec != null) {\n"
            "            try { rec.stop(); } catch (Throwable ignored) {}\n"
            "            try { rec.release(); } catch (Throwable ignored) {}\n"
            "            abandonVoiceCallAudioFocus();\n"
            "            return true;\n"
            "        }\n"
            "        return false;\n"
            "    }\n\n"
            "    @Override\n"
            "    @SuppressWarnings(\"deprecation\")\n"
            "    protected void onActivityResult(int requestCode, int resultCode, Intent data) {\n"
            "        super.onActivityResult(requestCode, resultCode, data);\n"
            "        if (canvasView == null) {\n"
            "            return;\n"
            "        }\n"
            "        if (requestCode == REQ_SCAN_QR_CODE) {\n"
            "            if (resultCode != Activity.RESULT_OK || data == null) {\n"
            '                canvasView.dispatchQrCodeScanned("");\n'
            "                return;\n"
            "            }\n"
            '            String scanned = data.getStringExtra("SCAN_RESULT");\n'
            "            if (scanned == null || scanned.trim().isEmpty()) {\n"
            '                scanned = data.getStringExtra("la.droid.qr.result");\n'
            "            }\n"
            "            if (scanned == null || scanned.trim().isEmpty()) {\n"
            '                scanned = data.getStringExtra("SCAN_RESULT_TEXT");\n'
            "            }\n"
            "            if (scanned == null || scanned.trim().isEmpty()) {\n"
            "                scanned = data.getDataString();\n"
            "            }\n"
            '            canvasView.dispatchQrCodeScanned(scanned != null ? scanned.trim() : "");\n'
            "            return;\n"
            "        }\n"
            "        if (requestCode == REQ_MEDIA_PROJECTION) {\n"
            "            mediaProjectionRequestPending = false;\n"
            "            if (resultCode == Activity.RESULT_OK && data != null) {\n"
            "                mediaProjectionResultCode = resultCode;\n"
            "                mediaProjectionResultData = data;\n"
            "                mediaProjectionDeclined = false;\n"
            "                EuvScreenCaptureService.startForProjection(this, this::initializeMediaProjectionFromGrant);\n"
            "            } else {\n"
            "                mediaProjectionDeclined = true;\n"
            "                captureScreenFrameViaPixelCopyFallback();\n"
            "            }\n"
            "            return;\n"
            "        }\n"
            "        if (requestCode == REQ_PICK_ATTACHMENT) {\n"
            "            if (resultCode == Activity.RESULT_OK && data != null && data.getData() != null) {\n"
            "                Uri docUri = data.getData();\n"
            "                new Thread(() -> {\n"
            "                    String copied = copyPickedDocumentUriToAttachments(docUri);\n"
            "                    if (copied != null && !copied.isEmpty()) {\n"
            "                        pendingPickedAttachmentPath.set(copied);\n"
            "                        if (canvasView != null) {\n"
            "                            canvasView.dispatchAttachmentPicked(copied);\n"
            "                        }\n"
            "                        EuvNativeBridge.requestFrameWakeup();\n"
            "                    }\n"
            '                }, "euv-attach-copy").start();\n'
            "            }\n"
            "            return;\n"
            "        }\n"
            "        if (requestCode != REQ_PICK_WORKSPACE_DIR) {\n"
            "            return;\n"
            "        }\n"
            "        if (resultCode != Activity.RESULT_OK || data == null || data.getData() == null) {\n"
            '            canvasView.dispatchWorkspaceDirectoryPicked("");\n'
            "            return;\n"
            "        }\n"
            "        Uri treeUri = data.getData();\n"
            "        try {\n"
            "            int takeFlags = data.getFlags()\n"
            "                & (Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);\n"
            "            if (takeFlags == 0) {\n"
            "                takeFlags = Intent.FLAG_GRANT_READ_URI_PERMISSION;\n"
            "            }\n"
            "            getContentResolver().takePersistableUriPermission(treeUri, takeFlags);\n"
            "        } catch (Throwable ignored) {\n"
            "        }\n"
            "        String resolvedPath = resolveDocumentTreePath(treeUri);\n"
            "        canvasView.dispatchWorkspaceDirectoryPicked(resolvedPath);\n"
            "    }"
        ),
        "activity audio permission and workspace picker helpers",
    )
    activity_java = replace_exact(
        activity_java,
        "        super.onCreate(savedInstanceState);",
        (
            "        super.onCreate(savedInstanceState);\n"
            "        preparePersistentStorageEnvironment();\n"
            "        maybePromptPersistentStorageOnce();"
        ),
        "activity workspace env init",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "    @Override\n"
            "    protected void onStop() {\n"
            "        if (canvasView != null) {\n"
            "            canvasView.cancelAllTouches();\n"
            "            canvasView.dispatchSystemLifecycle(5);\n"
            "        }\n"
            "        super.onStop();\n"
            "    }"
        ),
        (
            "    @Override\n"
            "    protected void onStop() {\n"
            "        if (canvasView != null) {\n"
            "            canvasView.cancelAllTouches();\n"
            "            canvasView.dispatchSystemLifecycleSync(5);\n"
            "            canvasView.onActivityStopped(this);\n"
            "        }\n"
            "        super.onStop();\n"
            "    }"
        ),
        "activity onStop background continuity",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "    @Override\n"
            "    protected void onResume() {\n"
            "        super.onResume();\n"
            "        EuvNativeBridge.activateHostActivity(this, sessionGen);"
        ),
        (
            "    @Override\n"
            "    protected void onResume() {\n"
            "        super.onResume();\n"
            "        EuvBackgroundWorkService.stopIfRunning(this);\n"
            "        if (!persistentStorageActive && hasPersistentStorageAccess()) {\n"
            "            String persistentHome = preparePersistentStorageEnvironment();\n"
            "            if (persistentHome != null && canvasView != null) {\n"
            "                canvasView.dispatchPersistentStorageReady(persistentHome);\n"
            "            }\n"
            "        }\n"
            "        EuvNativeBridge.activateHostActivity(this, sessionGen);"
        ),
        "activity onResume stop bg service",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "            } else {\n"
            "                selectHighestRefreshMode(getWindow());\n"
            "                canvasView.requestSafeAreaRefresh();\n"
            "                canvasView.requestFocus();\n"
            "            }"
        ),
        (
            "            } else {\n"
            "                EuvBackgroundWorkService.stopIfRunning(this);\n"
            "                selectHighestRefreshMode(getWindow());\n"
            "                canvasView.requestSafeAreaRefresh();\n"
            "                canvasView.requestFocus();\n"
            "                canvasView.requestForegroundResumeSync();\n"
            "            }"
        ),
        "activity onWindowFocusChanged foreground sync",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "        EuvNativeBridge.clearHostActivity(this, sessionGen);\n"
            "        if (canvasView != null) {\n"
            "            canvasView.shutdown();\n"
            "            canvasView = null;\n"
            "        }"
        ),
        (
            "        stopAndroidLivePcmCapture();\n"
            "        stopAndroidMicRecording();\n"
            "        stopAndroidTts();\n"
            "        synchronized (androidTtsLock) {\n"
            "            if (androidTts != null) {\n"
            "                try { androidTts.shutdown(); } catch (Throwable ignored) {}\n"
            "                androidTts = null;\n"
            "                androidTtsReady = false;\n"
            "            }\n"
            "        }\n"
            "        abandonVoiceCallAudioFocus();\n"
            "        try {\n"
            "            if (activeAudioDeviceCallback != null) {\n"
            "                AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);\n"
            "                if (am != null) { am.unregisterAudioDeviceCallback(activeAudioDeviceCallback); }\n"
            "                activeAudioDeviceCallback = null;\n"
            "            }\n"
            "        } catch (Throwable ignored) {}\n"
            "        releaseMediaProjection();\n"
            "        EuvBackgroundWorkService.stopIfRunning(this);\n"
            "        EuvNativeBridge.clearHostActivity(this, sessionGen);\n"
            "        if (canvasView != null) {\n"
            "            canvasView.shutdown();\n"
            "            canvasView = null;\n"
            "        }"
        ),
        "activity onDestroy stop bg service",
    )
    activity_java = replace_exact(
        activity_java,
        "        private final Runnable idleSettleRunnable = this::runIdleSettleOnRenderThread;",
        (
            "        private final Runnable idleSettleRunnable = this::runIdleSettleOnRenderThread;\n"
            "        private Context bgServiceAppContext = null;\n"
            "        private final Runnable foregroundResumeFollowupRunnable = () -> {\n"
            "            if (destroyed || !activityResumed || handle == 0) {\n"
            "                return;\n"
            "            }\n"
            "            int changed = EuvNativeBridge.nativeOnForegroundResume(handle);\n"
            "            if (surfaceReady && (changed != 0 || EuvNativeBridge.nativeNeedsFrame(handle) != 0)) {\n"
            "                scheduleNextFrameOnRenderThread(true);\n"
            "            }\n"
            "        };\n"
            "        private final Runnable backgroundWorkPollRunnable = new Runnable() {\n"
            "            @Override\n"
            "            public void run() {\n"
            "                if (destroyed || activityResumed || handle == 0) {\n"
            "                    return;\n"
            "                }\n"
            "                int active = EuvNativeBridge.nativePollBackgroundWork(handle);\n"
            "                if (active != 0) {\n"
            "                    renderHandler.postDelayed(this, BACKGROUND_WORK_POLL_MS);\n"
            "                } else if (bgServiceAppContext != null) {\n"
            "                    EuvBackgroundWorkService.stopIfRunning(bgServiceAppContext);\n"
            "                }\n"
            "            }\n"
            "        };\n\n"
            "        void dispatchWorkspaceDirectoryPicked(String resolvedPath) {\n"
            "            if (destroyed) return;\n"
            '            byte[] utf8 = (resolvedPath != null ? resolvedPath : "").getBytes(StandardCharsets.UTF_8);\n'
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || handle == 0) return;\n"
            "                EuvNativeBridge.nativeOnWorkspaceDirectoryPicked(handle, utf8);\n"
            "                if (surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "            });\n"
            "        }\n\n"
            "        void dispatchQrCodeScanned(String rawPayload) {\n"
            "            if (destroyed) return;\n"
            '            byte[] utf8 = (rawPayload != null ? rawPayload : "").getBytes(StandardCharsets.UTF_8);\n'
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || handle == 0) return;\n"
            "                EuvNativeBridge.nativeOnQrCodeScanned(handle, utf8);\n"
            "                if (surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "            });\n"
            "        }\n\n"
            "        void dispatchPersistentStorageReady(String persistentHome) {\n"
            "            if (destroyed || persistentHome == null || persistentHome.isEmpty()) return;\n"
            "            byte[] utf8 = persistentHome.getBytes(StandardCharsets.UTF_8);\n"
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || handle == 0) return;\n"
            "                EuvNativeBridge.nativeOnPersistentStorageReady(handle, utf8);\n"
            "                if (surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "            });\n"
            "        }\n\n"
            "        void dispatchVisionFrameCaptured(String source, String facing, String base64Jpeg) {\n"
            "            if (destroyed || base64Jpeg == null || base64Jpeg.isEmpty()) return;\n"
            '            byte[] srcBytes = (source != null ? source : "camera").getBytes(StandardCharsets.UTF_8);\n'
            '            byte[] facingBytes = (facing != null ? facing : "").getBytes(StandardCharsets.UTF_8);\n'
            "            byte[] b64Bytes = base64Jpeg.getBytes(StandardCharsets.UTF_8);\n"
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || handle == 0) return;\n"
            "                EuvNativeBridge.nativeOnVisionFrameCaptured(handle, srcBytes, facingBytes, b64Bytes);\n"
            "                if (surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "            });\n"
            "        }\n\n"
            "        void dispatchAttachmentPicked(String localPath) {\n"
            "            if (destroyed || localPath == null || localPath.isEmpty()) return;\n"
            "            byte[] utf8 = localPath.getBytes(StandardCharsets.UTF_8);\n"
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || handle == 0) return;\n"
            "                EuvNativeBridge.nativeOnAttachmentPicked(handle, utf8);\n"
            "                if (surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "            });\n"
            "        }\n\n"
            "        void requestForegroundResumeSync() {\n"
            "            if (destroyed) return;\n"
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || handle == 0) return;\n"
            "                renderHandler.removeCallbacks(backgroundWorkPollRunnable);\n"
            "                renderHandler.removeCallbacks(foregroundResumeFollowupRunnable);\n"
            "                EuvNativeBridge.nativeOnForegroundResume(handle);\n"
            "                if (surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "                renderHandler.postDelayed(foregroundResumeFollowupRunnable, FOREGROUND_RESUME_FOLLOWUP_MS);\n"
            "            });\n"
            "        }\n\n"
            "        void onActivityStopped(Context hostCtx) {\n"
            "            if (destroyed || hostCtx == null) return;\n"
            "            Context appCtx = hostCtx.getApplicationContext();\n"
            "            renderHandler.post(() -> {\n"
            "                if (destroyed || activityResumed || handle == 0) return;\n"
            "                bgServiceAppContext = appCtx;\n"
            "                renderHandler.removeCallbacks(backgroundWorkPollRunnable);\n"
            "                if (EuvNativeBridge.nativeHasActiveBackgroundWork(handle) != 0) {\n"
            "                    EuvBackgroundWorkService.startIfNeeded(appCtx);\n"
            "                    renderHandler.postDelayed(backgroundWorkPollRunnable, BACKGROUND_WORK_POLL_MS);\n"
            "                } else {\n"
            "                    EuvBackgroundWorkService.stopIfRunning(appCtx);\n"
            "                }\n"
            "            });\n"
            "        }"
        ),
        "activity canvas background poll and foreground sync runnables",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "                EuvNativeBridge.nativeSetSurface(handle, surface, width, height, scale);\n"
            "                surfaceReady = true;\n"
            "                float initDt = 1.0f / Math.max(60.0f, targetFps);\n"
            "                stepAndPresentOnRenderThread(initDt, true);"
        ),
        (
            "                EuvNativeBridge.nativeSetSurface(handle, surface, width, height, scale);\n"
            "                surfaceReady = true;\n"
            "                float initDt = 1.0f / Math.max(60.0f, targetFps);\n"
            "                stepAndPresentOnRenderThread(initDt, true);\n"
            "                renderHandler.removeCallbacks(foregroundResumeFollowupRunnable);\n"
            "                renderHandler.post(foregroundResumeFollowupRunnable);"
        ),
        "activity surfaceCreated foreground flush",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "                if (handle != 0) {\n"
            "                    EuvNativeBridge.nativeSystemLifecycle(handle, 3);\n"
            "                }\n"
            "                startLoopOnRenderThread();\n"
            "                if (handle != 0 && surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }"
        ),
        (
            "                renderHandler.removeCallbacks(backgroundWorkPollRunnable);\n"
            "                renderHandler.removeCallbacks(foregroundResumeFollowupRunnable);\n"
            "                if (handle != 0) {\n"
            "                    EuvNativeBridge.nativeSystemLifecycle(handle, 3);\n"
            "                }\n"
            "                startLoopOnRenderThread();\n"
            "                if (handle != 0 && surfaceReady) {\n"
            "                    scheduleNextFrameOnRenderThread(true);\n"
            "                }\n"
            "                if (handle != 0) {\n"
            "                    renderHandler.post(foregroundResumeFollowupRunnable);\n"
            "                }"
        ),
        "activity onActivityResumed immediate flush and followup",
    )
    activity_java = replace_exact(
        activity_java,
        (
            "            boolean posted = renderHandler.post(() -> {\n"
            "                stopLoopOnRenderThread();"
        ),
        (
            "            boolean posted = renderHandler.post(() -> {\n"
            "                renderHandler.removeCallbacks(backgroundWorkPollRunnable);\n"
            "                renderHandler.removeCallbacks(foregroundResumeFollowupRunnable);\n"
            "                stopLoopOnRenderThread();"
        ),
        "activity shutdown cleanup background runnables",
    )
    if "setWindowInsetsAnimationCallback" not in activity_java:
        activity_java = replace_exact(
            activity_java,
            "        private boolean imeWasVisible = false;",
            (
                "        private boolean imeWasVisible = false;\n"
                "        private volatile boolean imeAnimating = false;"
            ),
            "activity ime animating flag",
        )
        activity_java = replace_exact(
            activity_java,
            (
                "            setOnApplyWindowInsetsListener((v, insets) -> {\n"
                "                applyWindowInsets(insets);\n"
                "                return insets;\n"
                "            });"
            ),
            (
                "            setOnApplyWindowInsetsListener((v, insets) -> {\n"
                "                if (!imeAnimating) {\n"
                "                    applyWindowInsets(insets);\n"
                "                }\n"
                "                return insets;\n"
                "            });\n"
                "            if (Build.VERSION.SDK_INT >= 30) {\n"
                "                setWindowInsetsAnimationCallback(new WindowInsetsAnimation.Callback(\n"
                "                    WindowInsetsAnimation.Callback.DISPATCH_MODE_CONTINUE_ON_SUBTREE\n"
                "                ) {\n"
                "                    @Override\n"
                "                    public void onPrepare(WindowInsetsAnimation animation) {\n"
                "                        if ((animation.getTypeMask() & WindowInsets.Type.ime()) != 0) {\n"
                "                            imeAnimating = true;\n"
                "                        }\n"
                "                    }\n"
                "                    @Override\n"
                "                    public WindowInsets onProgress(WindowInsets insets, List<WindowInsetsAnimation> running) {\n"
                "                        applyWindowInsets(insets);\n"
                "                        return insets;\n"
                "                    }\n"
                "                    @Override\n"
                "                    public void onEnd(WindowInsetsAnimation animation) {\n"
                "                        if ((animation.getTypeMask() & WindowInsets.Type.ime()) != 0) {\n"
                "                            imeAnimating = false;\n"
                "                            if (hostWindow != null && hostWindow.getDecorView() != null) {\n"
                "                                WindowInsets live = hostWindow.getDecorView().getRootWindowInsets();\n"
                "                                if (live != null) {\n"
                "                                    applyWindowInsets(live);\n"
                "                                }\n"
                "                            }\n"
                "                        }\n"
                "                    }\n"
                "                });\n"
                "            }"
            ),
            "activity ime animation insets callback",
        )
    if "pendingImeShowRunnable" not in activity_java:
        activity_java = replace_exact(
            activity_java,
            "        private boolean imeWasVisible = false;",
            (
                "        private boolean imeWasVisible = false;\n"
                "        private volatile Runnable pendingImeShowRunnable = null;"
            ),
            "activity pendingImeShowRunnable field",
        )
        if "boolean imeShrinking = false;" not in activity_java and "imeHeight = rawImeHeight;" in activity_java:
            activity_java = replace_exact(
                activity_java,
                "            boolean imeHiddenNow;\n",
                "            boolean imeHiddenNow;\n            boolean imeShrinking = false;\n",
                "activity imeShrinking decl",
            )
            activity_java = replace_exact(
                activity_java,
                "                    imeHeight = rawImeHeight;",
                "                    imeShrinking = rawImeHeight < cachedImeHeight;\n                    imeHeight = rawImeHeight;",
                "activity imeShrinking update",
            )
            activity_java = replace_exact(
                activity_java,
                "            if (!shouldSync) {",
                "            if (imeHiddenNow || imeShrinking) {\n                cancelPendingImeShow();\n            }\n            if (!shouldSync) {",
                "activity imeShrinking cancel",
            )
        if "private void cancelPendingImeShow()" not in activity_java:
            activity_java = replace_exact(
                activity_java,
                "        void setSoftKeyboardVisible(boolean show) {",
                (
                    "        private void cancelPendingImeShow() {\n"
                    "            Runnable pending = pendingImeShowRunnable;\n"
                    "            pendingImeShowRunnable = null;\n"
                    "            if (pending != null) {\n"
                    "                removeCallbacks(pending);\n"
                    "            }\n"
                    "        }\n\n"
                    "        void setSoftKeyboardVisible(boolean show) {"
                ),
                "activity cancelPendingImeShow helper",
            )
        if "cancelPendingImeShow();" in activity_java and "alreadyVisible && hasFocus()" not in activity_java:
            activity_java = replace_exact(
                activity_java,
                "                if (show) {\n                    requestFocus();",
                (
                    "                cancelPendingImeShow();\n"
                    "                if (show) {\n"
                    "                    boolean alreadyVisible;\n"
                    "                    synchronized (safeLock) {\n"
                    "                        alreadyVisible = lastSyncedImeVisible;\n"
                    "                    }\n"
                    "                    if (alreadyVisible && hasFocus()) {\n"
                    "                        return;\n"
                    "                    }\n"
                    "                    requestFocus();"
                ),
                "activity setSoftKeyboardVisible guard",
            )
        if "stopLoopOnRenderThread();" in activity_java:
            activity_java = activity_java.replace(
                "                stopLoopOnRenderThread();",
                "                cancelPendingImeShow();\n                stopLoopOnRenderThread();",
                1,
            )
    ime_hide_legacy = "                imm.hideSoftInputFromWindow(getWindowToken(), 0);\n            }\n        }"
    ime_hide_v64 = (
        "                    android.os.IBinder token = getWindowToken();\n"
        "                    if (token != null) {\n"
        "                        imm.hideSoftInputFromWindow(token, 0);\n"
        "                    }\n"
        "                }\n"
        "            } catch (Throwable ignored) {\n"
        "            }\n"
        "        }"
    )
    if ime_hide_legacy in activity_java:
        activity_java = replace_exact(
            activity_java,
            ime_hide_legacy,
            (
                "                imm.hideSoftInputFromWindow(getWindowToken(), 0);\n"
                "                postDelayed(() -> {\n"
                "                    if (!destroyed && !imeAnimating) {\n"
                "                        requestSafeAreaRefresh();\n"
                "                    }\n"
                "                }, 240L);\n"
                "            }\n"
                "        }"
            ),
            "activity ime post-hide insets sync",
        )
    else:
        activity_java = replace_exact(
            activity_java,
            ime_hide_v64,
            (
                "                    android.os.IBinder token = getWindowToken();\n"
                "                    if (token != null) {\n"
                "                        imm.hideSoftInputFromWindow(token, 0);\n"
                "                    }\n"
                "                    postDelayed(() -> {\n"
                "                        if (!destroyed && !imeAnimating) {\n"
                "                            requestSafeAreaRefresh();\n"
                "                        }\n"
                "                    }, 240L);\n"
                "                }\n"
                "            } catch (Throwable ignored) {\n"
                "            }\n"
                "        }"
            ),
            "activity ime post-hide insets sync",
        )

    rust_dir = build_dir / "rust"
    rust_src = rust_dir / "src"
    java_pkg_dir = build_dir / "java" / Path(*PACKAGE_ID.split("."))
    res_dir = build_dir / "res"
    rust_src.mkdir(parents=True, exist_ok=True)
    java_pkg_dir.mkdir(parents=True, exist_ok=True)

    render_expr = RENDER_MODE_EXPRS[render_mode]
    host_config_rs = (
        "use euv::{PlatformKind, RenderMode};\n\n"
        "pub const HOST_PLATFORM_KIND: PlatformKind = PlatformKind::Android;\n"
        f"pub const HOST_RENDER_MODE: RenderMode = {render_expr};\n"
        "pub const HOST_IS_WEAROS: bool = false;\n"
    )
    euv_root_toml = str(euv_root.resolve()).replace("\\", "/")
    euv_dep_line = f'euv = {{ path = "{euv_root_toml}" }}'
    euv_crates_io_ver = ""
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
                euv_crates_io_ver = dep_val.strip().strip('"').strip("'")
                break
    sibling_euv_patch = ""
    sibling_euv_manifest = euv_root / "Cargo.toml"
    if euv_crates_io_ver and sibling_euv_manifest.is_file():
        sibling_text = sibling_euv_manifest.read_text(encoding="utf-8")
        if f'version = "{euv_crates_io_ver}"' in sibling_text:
            sibling_euv_patch = (
                "\n[patch.crates-io]\n"
                f'euv = {{ path = "{euv_root_toml}" }}\n'
                f'euv-core = {{ path = "{euv_root_toml}/core" }}\n'
                f'euv-ui = {{ path = "{euv_root_toml}/ui" }}\n'
                f'euv-automation = {{ path = "{euv_root_toml}/automation" }}\n'
            )
    app_path_toml = str((repo_root / "app").resolve()).replace("\\", "/")
    cargo_toml = (
        "[workspace]\n\n"
        "[package]\n"
        f'name = "{HOST_CRATE_NAME}"\n'
        f'version = "{version}"\n'
        'edition = "2024"\n\n'
        "[lib]\n"
        'crate-type = ["cdylib"]\n\n'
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
        'strip = "symbols"\n'
        f"{sibling_euv_patch}"
    )

    (rust_dir / "Cargo.toml").write_text(cargo_toml, encoding="utf-8")
    root_lock = repo_root / "Cargo.lock"
    host_lock = rust_dir / "Cargo.lock"
    if root_lock.is_file() and not host_lock.is_file():
        shutil.copyfile(root_lock, host_lock)
    (rust_src / "host_config.rs").write_text(host_config_rs, encoding="utf-8")
    (rust_src / "lib.rs").write_text(host_lib_rs, encoding="utf-8")
    (java_pkg_dir / "EuvNativeBridge.java").write_text(bridge_java, encoding="utf-8")
    (java_pkg_dir / "EuvBackgroundWorkService.java").write_text(render_background_work_service_java(), encoding="utf-8")
    (java_pkg_dir / "EuvScreenCaptureService.java").write_text(render_screen_capture_service_java(), encoding="utf-8")
    if ".INSTALL_RESULT" not in activity_java:
        if "import android.content.pm.PackageInstaller;" not in activity_java:
            activity_java = replace_exact(
                activity_java,
                "import android.content.pm.PackageManager;",
                "import android.content.pm.PackageInstaller;\nimport android.content.pm.PackageManager;",
                "activity PackageInstaller import",
            )
        activity_java = replace_exact(
            activity_java,
            "        forwardIntentDeepLink(intent);",
            (
                '        if (intent != null && (getPackageName() + ".INSTALL_RESULT").equals(intent.getAction())) {\n'
                "            int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);\n"
                "            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {\n"
                "                Intent confirm = (Build.VERSION.SDK_INT >= 33)\n"
                "                    ? intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent.class)\n"
                "                    : intent.getParcelableExtra(Intent.EXTRA_INTENT);\n"
                "                if (confirm != null) {\n"
                "                    confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);\n"
                "                    startActivity(confirm);\n"
                "                }\n"
                "            } else if (status == PackageInstaller.STATUS_FAILURE_ABORTED) {\n"
                '                Log.i("euv-native", "APK install aborted by user; cached APK retained.");\n'
                '                Toast.makeText(this, "Install cancelled. Cached update kept for next install.", Toast.LENGTH_SHORT).show();\n'
                "            } else if (status != PackageInstaller.STATUS_SUCCESS) {\n"
                "                String msg = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE);\n"
                '                Log.w("euv-native", "APK install status=" + status + " msg=" + msg);\n'
                "            }\n"
                "            return;\n"
                "        }\n"
                "        forwardIntentDeepLink(intent);"
            ),
            "activity INSTALL_RESULT handler fallback",
        )
    elif "STATUS_FAILURE_ABORTED" not in activity_java:
        old_install_tail = (
            "                if (confirm != null) {\n"
            "                    confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);\n"
            "                    startActivity(confirm);\n"
            "                }\n"
            "            }\n"
            "            return;\n"
            "        }\n"
            "        forwardIntentDeepLink(intent);"
        )
        new_install_tail = (
            "                if (confirm != null) {\n"
            "                    confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);\n"
            "                    startActivity(confirm);\n"
            "                }\n"
            "            } else if (status == PackageInstaller.STATUS_FAILURE_ABORTED) {\n"
            '                Log.i("euv-native", "APK install aborted by user; cached APK retained.");\n'
            '                Toast.makeText(this, "Install cancelled. Cached update kept for next install.", Toast.LENGTH_SHORT).show();\n'
            "            } else if (status != PackageInstaller.STATUS_SUCCESS) {\n"
            "                String msg = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE);\n"
            '                Log.w("euv-native", "APK install status=" + status + " msg=" + msg);\n'
            "            }\n"
            "            return;\n"
            "        }\n"
            "        forwardIntentDeepLink(intent);"
        )
        if old_install_tail in activity_java:
            activity_java = activity_java.replace(old_install_tail, new_install_tail, 1)
    base_perm_marker = (
        "    @Override\n"
        "    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {\n"
        "        super.onRequestPermissionsResult(requestCode, permissions, grantResults);\n"
    )
    if base_perm_marker in activity_java:
        activity_java = activity_java.replace(
            base_perm_marker,
            base_perm_marker + "        handleAgentPermissionResult(requestCode, permissions, grantResults);\n",
            1,
        )
    else:
        agent_perm_sig = (
            "    private void handleAgentPermissionResult(int requestCode, String[] permissions, int[] grantResults) {\n"
        )
        if agent_perm_sig in activity_java:
            activity_java = activity_java.replace(
                agent_perm_sig,
                base_perm_marker
                + "        handleAgentPermissionResult(requestCode, permissions, grantResults);\n"
                + "    }\n\n"
                + agent_perm_sig,
                1,
            )
    (java_pkg_dir / "EuvActivity.java").write_text(activity_java, encoding="utf-8")
    (build_dir / "AndroidManifest.xml").write_text(render_manifest_xml(version, version_code, api_level), encoding="utf-8")
    write_resources(res_dir, euv_root)


def verify_release_so_clean(so_path: Path) -> None:
    data = so_path.read_bytes()
    leaks = {marker.decode("ascii"): data.count(marker) for marker in DEVTOOLS_MARKERS if data.count(marker) > 0}
    if leaks:
        raise RuntimeError(f"Release binary {so_path} leaked dev-only AI/devtools markers: {leaks}")


def append_stored_entries(apk_path: Path, entries: list[tuple[str, bytes]]) -> None:
    with zipfile.ZipFile(apk_path, mode="a", compression=zipfile.ZIP_STORED) as zf:
        for arcname, payload in entries:
            info = zipfile.ZipInfo(arcname)
            info.compress_type = zipfile.ZIP_STORED
            zf.writestr(info, payload, compress_type=zipfile.ZIP_STORED)


def parse_signing_env_file(path: Path) -> dict[str, str]:
    values: dict[str, str] = {}
    if not path.is_file():
        return values
    for raw_line in path.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, val = line.split("=", 1)
        key = key.strip()
        val = val.strip()
        if len(val) >= 2 and val[0] == val[-1] and val[0] in ("'", '"'):
            val = val[1:-1]
        if key and val:
            values[key] = val
    return values


def resolve_signing_spec(
    staging_dir: Path,
    cli_keystore: Path | None = None,
    cli_keystore_pass: str | None = None,
    cli_key_pass: str | None = None,
    cli_key_alias: str | None = None,
    require_release: bool = False,
) -> tuple[Path, str, str, str, Path | None]:
    env_require = os.environ.get("EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE", "").strip().lower() in (
        "1",
        "true",
        "yes",
    )
    must_use_release = require_release or env_require
    local_env: dict[str, str] = {}
    temp_ks: Path | None = None
    env_ks = (
        os.environ.get("EUV_AGENT_ANDROID_KEYSTORE", "").strip()
        or os.environ.get("EUV_ANDROID_KEYSTORE", "").strip()
    )
    env_b64 = (
        os.environ.get("EUV_AGENT_ANDROID_KEYSTORE_BASE64", "").strip()
        or os.environ.get("EUV_ANDROID_KEYSTORE_BASE64", "").strip()
    )
    if cli_keystore is not None:
        ks_path = cli_keystore.expanduser().resolve()
    elif env_ks:
        ks_path = Path(env_ks).expanduser()
    elif env_b64:
        decoded = base64.b64decode("".join(env_b64.split()), validate=True)
        if not decoded:
            raise RuntimeError("EUV_ANDROID_KEYSTORE_BASE64 decoded to empty keystore bytes")
        staging_dir.mkdir(parents=True, exist_ok=True)
        temp_ks = staging_dir / "euv-agent-signing.keystore"
        temp_ks.write_bytes(decoded)
        try:
            temp_ks.chmod(0o600)
        except OSError:
            pass
        ks_path = temp_ks
    else:
        release_ks = Path.home() / ".android" / RELEASE_KEYSTORE_FILENAME
        if release_ks.is_file():
            local_env = parse_signing_env_file(Path.home() / ".android" / RELEASE_KEYSTORE_ENV_FILENAME)
            ks_path = release_ks
        elif must_use_release:
            raise RuntimeError(
                "Release Android signing keystore is required "
                "(set EUV_AGENT_ANDROID_KEYSTORE_BASE64 or EUV_ANDROID_KEYSTORE_BASE64)"
            )
        else:
            ks_path = Path.home() / ".android" / "euv-agent-debug.keystore"
    ks_pass = (
        (cli_keystore_pass or "").strip()
        or os.environ.get("EUV_AGENT_ANDROID_KEYSTORE_PASS", "").strip()
        or os.environ.get("EUV_ANDROID_KEYSTORE_PASS", "").strip()
        or local_env.get("EUV_AGENT_ANDROID_KEYSTORE_PASS", "")
        or local_env.get("EUV_ANDROID_KEYSTORE_PASS", "")
        or DEFAULT_KEYSTORE_PASS
    )
    key_pass = (
        (cli_key_pass or "").strip()
        or os.environ.get("EUV_AGENT_ANDROID_KEY_PASS", "").strip()
        or os.environ.get("EUV_ANDROID_KEY_PASS", "").strip()
        or local_env.get("EUV_AGENT_ANDROID_KEY_PASS", "")
        or local_env.get("EUV_ANDROID_KEY_PASS", "")
        or ks_pass
    )
    key_alias = (
        (cli_key_alias or "").strip()
        or os.environ.get("EUV_AGENT_ANDROID_KEY_ALIAS", "").strip()
        or os.environ.get("EUV_ANDROID_KEY_ALIAS", "").strip()
        or local_env.get("EUV_AGENT_ANDROID_KEY_ALIAS", "")
        or local_env.get("EUV_ANDROID_KEY_ALIAS", "")
        or DEFAULT_KEY_ALIAS
    )
    return ks_path, ks_pass, key_pass, key_alias, temp_ks


def ensure_keystore(keystore_path: Path, store_pass: str, key_pass: str, alias: str) -> None:
    if keystore_path.is_file():
        return
    keystore_path.parent.mkdir(parents=True, exist_ok=True)
    run_checked(
        [
            "keytool",
            "-genkeypair",
            "-v",
            "-keystore",
            str(keystore_path),
            "-storepass",
            store_pass,
            "-alias",
            alias,
            "-keypass",
            key_pass,
            "-keyalg",
            "RSA",
            "-keysize",
            "2048",
            "-validity",
            "10000",
            "-dname",
            DEBUG_DNAME,
        ]
    )


def load_android_sherpa_capi_libs(abi: str, offline: bool) -> list[tuple[str, bytes]]:
    if os.environ.get("EUV_SKIP_ANDROID_SHERPA_BUNDLE", "").strip().lower() in ("1", "true", "yes"):
        return []
    cache_dir = Path.home() / ".cache" / "euv-agent"
    aar_path = cache_dir / f"sherpa-onnx-{SHERPA_ANDROID_AAR_VERSION}.aar"
    if not aar_path.is_file():
        if offline:
            print(f"      Skipping sherpa-onnx Android C-API bundle in --offline mode ({aar_path} missing)")
            return []
        cache_dir.mkdir(parents=True, exist_ok=True)
        tmp_path = aar_path.with_suffix(".aar.tmp")
        try:
            print(f"      Downloading sherpa-onnx Android C-API runtime ({SHERPA_ANDROID_AAR_VERSION})...")
            urllib.request.urlretrieve(SHERPA_ANDROID_AAR_URL, tmp_path)
            tmp_path.replace(aar_path)
        except Exception as exc:
            tmp_path.unlink(missing_ok=True)
            print(f"      Warning: sherpa-onnx Android C-API download skipped: {exc}")
            return []
    bundled: list[tuple[str, bytes]] = []
    try:
        with zipfile.ZipFile(aar_path, "r") as zf:
            for so_name in SHERPA_ANDROID_SO_NAMES:
                entry = f"jni/{abi}/{so_name}"
                if entry in zf.namelist():
                    data = zf.read(entry)
                    llvm_strip = shutil.which("llvm-strip")
                    if llvm_strip and data:
                        stripped_tmp = cache_dir / f"{abi}-{so_name}.strip.tmp"
                        try:
                            stripped_tmp.write_bytes(data)
                            res = subprocess.run(
                                [llvm_strip, "--strip-unneeded", str(stripped_tmp)],
                                stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL,
                                check=False,
                            )
                            if res.returncode == 0 and stripped_tmp.is_file():
                                data = stripped_tmp.read_bytes()
                        finally:
                            stripped_tmp.unlink(missing_ok=True)
                    bundled.append((f"lib/{abi}/{so_name}", data))
                    print(f"      Bundled Android native voice library lib/{abi}/{so_name} ({len(data):,} bytes)")
    except Exception as exc:
        print(f"      Warning: failed to read {aar_path}: {exc}")
    return bundled


def list_online_devices(adb_bin: Path) -> list[str]:
    proc = run_checked([str(adb_bin), "devices"])
    serials: list[str] = []
    for line in proc.stdout.splitlines()[1:]:
        parts = line.split()
        if len(parts) >= 2 and parts[1] == "device":
            serials.append(parts[0])
    return serials


def stage_bundled_stt_model_entry(stt_model_path: Path) -> tuple[str, bytes]:
    """Validate and stage an optional Cohere Transcribe 2.0 Nano GGUF asset entry for APK packaging."""
    stt_src = stt_model_path.expanduser().resolve()
    if not stt_src.is_file():
        raise FileNotFoundError(f"Bundled STT model file not found: {stt_src}")
    stt_bytes = stt_src.read_bytes()
    if len(stt_bytes) < 4 or stt_bytes[:4] != b"GGUF":
        raise ValueError(f"Bundled STT model {stt_src} is not a valid GGUF checkpoint")
    stt_subdir = (
        "cohere-transcribe-2.0-nano-q8"
        if "q8" in stt_src.name.lower()
        else "cohere-transcribe-2.0-nano"
    )
    return f"assets/models/voice/{stt_subdir}/{stt_src.name}", stt_bytes


def main() -> int:
    global PACKAGE_ID
    parser = argparse.ArgumentParser(description="Build and optionally install the euv-agent Android APK.")
    parser.add_argument("--debug", action="store_true", help="Build debug APK instead of release APK.")
    parser.add_argument("--release", action="store_true", help="Build release APK (default).")
    parser.add_argument("--render", choices=tuple(RENDER_MODE_EXPRS.keys()), default="auto", help="Android render mode.")
    parser.add_argument("--abi", action="append", choices=tuple(ABI_SPECS.keys()), help="Target Android ABI(s).")
    parser.add_argument("--api-level", default=os.environ.get("ANDROID_API_LEVEL", DEFAULT_API_LEVEL))
    parser.add_argument("--build-tools", default=os.environ.get("ANDROID_BUILD_TOOLS", DEFAULT_BUILD_TOOLS))
    parser.add_argument("--version", help="Require this version to match the workspace.")
    parser.add_argument("--version-code", type=int, help="Explicit monotonic Android versionCode override.")
    parser.add_argument("--keystore", type=Path, help="Explicit Android signing keystore path.")
    parser.add_argument("--keystore-pass", help="Explicit Android keystore password.")
    parser.add_argument("--key-pass", help="Explicit Android signing key password.")
    parser.add_argument("--key-alias", help="Explicit Android signing key alias.")
    parser.add_argument(
        "--require-release-keystore",
        action="store_true",
        help="Fail instead of falling back to an ephemeral debug keystore.",
    )
    parser.add_argument(
        "--package-id",
        default=PACKAGE_ID,
        help="Android application package ID (default: dev.euv.agent; must not be dev.euv.showcase).",
    )
    parser.add_argument("--out", "--out-file", dest="out", type=Path, help="Output APK path.")
    parser.add_argument("--install", action="store_true", help="Install APK via adb onto connected device(s).")
    parser.add_argument("--serial", help="Specific adb device serial to install/launch onto.")
    parser.add_argument("--no-launch", action="store_true", help="Do not launch Activity after installing.")
    parser.add_argument("--offline", action="store_true", help="Pass --offline to cargo build.")
    parser.add_argument(
        "--bundle-stt-model",
        type=Path,
        help="Optional Cohere Transcribe 2.0 Nano GGUF checkpoint to bundle inside APK assets/models/voice/ for offline first-launch STT.",
    )
    args = parser.parse_args()

    PACKAGE_ID = args.package_id.strip()
    if not PACKAGE_ID or PACKAGE_ID == "dev.euv.showcase" or "showcase" in PACKAGE_ID.lower():
        raise RuntimeError(f"Forbidden Android package ID {PACKAGE_ID!r}; euv-agent must remain distinct from euv-example")

    release = not args.debug
    abis = args.abi if args.abi else ["arm64-v8a"]
    repo_root = Path(__file__).resolve().parent.parent
    euv_root = (repo_root.parent / "euv").resolve()
    if not (euv_root / "cli" / "src" / "builder" / "android" / "host_lib.rs.tmpl").is_file():
        raise FileNotFoundError(f"Sibling euv checkout not found at {euv_root}")

    version = read_workspace_version(repo_root / "Cargo.toml", args.version)
    env_vc = (
        os.environ.get("EUV_AGENT_ANDROID_VERSION_CODE", "").strip()
        or os.environ.get("EUV_ANDROID_VERSION_CODE", "").strip()
    )
    if args.version_code is not None:
        version_code = max(1, int(args.version_code))
    elif env_vc.isdigit():
        version_code = max(1, int(env_vc))
    else:
        version_code = compute_version_code(version)

    sdk_root = detect_android_sdk()
    ndk_root = detect_android_ndk(sdk_root)
    ndk_llvm_bin = ndk_root / "toolchains" / "llvm" / "prebuilt" / detect_host_tag() / "bin"
    android_jar = sdk_root / "platforms" / f"android-{args.api_level}" / "android.jar"
    bt_dir = sdk_root / "build-tools" / args.build_tools
    aapt2 = bt_dir / "aapt2"
    d8 = bt_dir / "d8"
    zipalign = bt_dir / "zipalign"
    apksigner = bt_dir / "apksigner"
    adb = sdk_root / "platform-tools" / "adb"

    for req_file in (android_jar, aapt2, d8, zipalign, apksigner):
        if not req_file.is_file():
            raise FileNotFoundError(f"Required Android SDK tool/file missing: {req_file}")

    build_dir = repo_root / "target" / "mobile-hosts" / "android-host"
    apk_name = "EuvAgent-release.apk" if release else "EuvAgent-debug.apk"
    apk_out = args.out.resolve() if args.out else (repo_root / "dist" / "android" / apk_name)
    apk_out.parent.mkdir(parents=True, exist_ok=True)

    print(f"[1/6] Generating Android host project ({PACKAGE_ID} v{version}, render={args.render}, release={release})...")
    generate_host_project(repo_root, euv_root, build_dir, version, version_code, args.api_level, args.render)

    rust_dir = build_dir / "rust"
    llvm_ar = ndk_llvm_bin / "llvm-ar"
    staged_entries: list[tuple[str, bytes]] = []

    print(f"[2/6] Compiling Rust native library for {', '.join(abis)}...")
    for abi in abis:
        spec = ABI_SPECS[abi]
        linker = resolve_ndk_linker(ndk_llvm_bin, spec["clang_prefix"], MIN_SDK_LEVEL)
        cargo_cmd = ["cargo", "build", "--target", spec["rust_triple"]]
        if release:
            cargo_cmd.append("--release")
        if args.offline:
            cargo_cmd.append("--offline")
        cargo_env = {
            "CARGO_INCREMENTAL": "0",
            "EUV_BUILD_VERSION": version,
            spec["linker_env"]: str(linker),
            f"CC_{spec['env_triple']}": str(linker),
            f"AR_{spec['env_triple']}": str(llvm_ar),
        }
        with android_config(spec["rust_triple"]) as config:
            run_checked([*cargo_cmd, *config], cwd=rust_dir, env=cargo_env)
        profile_dir = "release" if release else "debug"
        so_path = rust_dir / "target" / spec["rust_triple"] / profile_dir / HOST_SO_NAME
        if release:
            verify_release_so_clean(so_path)
        staged_entries.append((f"lib/{abi}/{HOST_SO_NAME}", so_path.read_bytes()))
        print(f"      Built {so_path} ({so_path.stat().st_size:,} bytes, devtools_markers=0)")
        staged_entries.extend(load_android_sherpa_capi_libs(abi, args.offline))

    if args.bundle_stt_model is not None:
        stt_asset, stt_bytes = stage_bundled_stt_model_entry(args.bundle_stt_model)
        staged_entries.append((stt_asset, stt_bytes))
        print(f"      Bundled offline Cohere STT model -> {stt_asset} ({len(stt_bytes):,} bytes)")

    print("[3/6] Compiling Android Java bridge and Activity to classes.dex...")
    classes_dir = build_dir / "classes"
    dex_dir = build_dir / "dex"
    shutil.rmtree(classes_dir, ignore_errors=True)
    shutil.rmtree(dex_dir, ignore_errors=True)
    classes_dir.mkdir(parents=True, exist_ok=True)
    dex_dir.mkdir(parents=True, exist_ok=True)
    java_pkg_dir = build_dir / "java" / Path(*PACKAGE_ID.split("."))
    run_checked(
        [
            "javac",
            "-source",
            JAVA_BYTECODE_LEVEL,
            "-target",
            JAVA_BYTECODE_LEVEL,
            "-classpath",
            str(android_jar),
            "-d",
            str(classes_dir),
            str(java_pkg_dir / "EuvNativeBridge.java"),
            str(java_pkg_dir / "EuvBackgroundWorkService.java"),
            str(java_pkg_dir / "EuvScreenCaptureService.java"),
            str(java_pkg_dir / "EuvActivity.java"),
        ]
    )
    class_files = sorted(str(p) for p in classes_dir.rglob("*.class"))
    run_checked(
        [
            str(d8),
            "--min-api",
            MIN_SDK_LEVEL,
            "--lib",
            str(android_jar),
            "--output",
            str(dex_dir),
            *class_files,
        ]
    )
    dex_bytes = (dex_dir / "classes.dex").read_bytes()

    print("[4/6] Packaging resources and aligning APK (16 KiB page-aligned)...")
    res_zip = build_dir / "res.zip"
    unaligned_apk = build_dir / "unaligned.apk"
    aligned_apk = build_dir / "aligned.apk"
    for tmp in (res_zip, unaligned_apk, aligned_apk, apk_out):
        if tmp.exists():
            tmp.unlink()

    run_checked([str(aapt2), "compile", "--dir", str(build_dir / "res"), "-o", str(res_zip)])
    run_checked(
        [
            str(aapt2),
            "link",
            "-I",
            str(android_jar),
            "--manifest",
            str(build_dir / "AndroidManifest.xml"),
            "--auto-add-overlay",
            "-R",
            str(res_zip),
            "-o",
            str(unaligned_apk),
        ]
    )
    append_stored_entries(unaligned_apk, [("classes.dex", dex_bytes), *staged_entries])
    run_checked([str(zipalign), "-f", "-P", "16", "4", str(unaligned_apk), str(aligned_apk)])

    print("[5/6] Signing and verifying APK...")
    ks_path, ks_pass, key_pass, key_alias, temp_ks = resolve_signing_spec(
        build_dir,
        cli_keystore=args.keystore,
        cli_keystore_pass=args.keystore_pass,
        cli_key_pass=args.key_pass,
        cli_key_alias=args.key_alias,
        require_release=args.require_release_keystore,
    )
    try:
        ensure_keystore(ks_path, ks_pass, key_pass, key_alias)
        run_checked(
            [
                str(apksigner),
                "sign",
                "--v1-signing-enabled",
                "true",
                "--v2-signing-enabled",
                "true",
                "--v3-signing-enabled",
                "true",
                "--ks",
                str(ks_path),
                "--ks-pass",
                f"pass:{ks_pass}",
                "--key-pass",
                f"pass:{key_pass}",
                "--ks-key-alias",
                key_alias,
                "--out",
                str(apk_out),
                str(aligned_apk),
            ]
        )
    finally:
        if temp_ks is not None and temp_ks.exists():
            temp_ks.unlink(missing_ok=True)
    verify_out = run_checked([str(apksigner), "verify", "--print-certs", str(apk_out)]).stdout
    for cert_line in verify_out.splitlines():
        if "DN:" in cert_line or "SHA-256 digest:" in cert_line:
            print(f"      {cert_line.strip()}")
    badging = run_checked([str(aapt2), "dump", "badging", str(apk_out)]).stdout
    expected_pkg_marker = f"package: name='{PACKAGE_ID}'"
    if expected_pkg_marker not in badging:
        raise RuntimeError(f"APK badging verification failed: expected {expected_pkg_marker!r}")
    for forbidden_badging in ("dev.euv.showcase", "EuvShowcase"):
        if forbidden_badging in badging:
            raise RuntimeError(f"APK badging verification failed: forbidden marker {forbidden_badging!r} detected")
    print(f"      Signed APK ready: {apk_out} ({apk_out.stat().st_size:,} bytes, pkg={PACKAGE_ID})")

    if args.install:
        print("[6/6] Installing APK onto connected ADB device(s)...")
        run_checked([str(adb), "start-server"])
        serials = [args.serial] if args.serial else list_online_devices(adb)
        if not serials:
            raise RuntimeError("No online ADB device found")
        component = f"{PACKAGE_ID}/{ACTIVITY_COMPONENT}"
        for serial in serials:
            run_checked([str(adb), "-s", serial, "install", "-r", str(apk_out)])
            print(f"      Installed {PACKAGE_ID} onto {serial}")
            subprocess.run(
                [str(adb), "-s", serial, "shell", "appops", "set", PACKAGE_ID, "MANAGE_EXTERNAL_STORAGE", "allow"],
                text=True,
                capture_output=True,
                check=False,
            )
            if not args.no_launch:
                run_checked([str(adb), "-s", serial, "shell", "am", "start", "-n", component])
                print(f"      Launched {component} on {serial}")
    else:
        print("[6/6] Skipping ADB install (pass --install to deploy).")

    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        sys.exit(1)
