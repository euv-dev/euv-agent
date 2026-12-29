/// CLI flag launching a single-frame headless render smoke pass.
pub const CLI_FLAG_HEADLESS: &str = "--headless";

/// CLI flag launching the interactive native event loop.
pub const CLI_FLAG_INTERACTIVE: &str = "--interactive";

/// CLI flag selecting deterministic software rendering.
pub const CLI_FLAG_SOFTWARE: &str = "--software";

/// CLI flag selecting hardware GPU rendering.
pub const CLI_FLAG_HARDWARE: &str = "--hardware";

/// CLI flag selecting hybrid rendering.
pub const CLI_FLAG_HYBRID: &str = "--hybrid";

/// CLI flag overriding the workspace root directory.
pub const CLI_FLAG_WORKSPACE: &str = "--workspace";

/// CLI flag enabling YOLO auto-approve mode on startup.
pub const CLI_FLAG_YOLO: &str = "--yolo";

/// CLI flag starting the PC/Mobile peer interop bridge host on startup.
pub const CLI_FLAG_HOST: &str = "--host";

/// CLI flag specifying the shared pairing token for peer interop.
pub const CLI_FLAG_TOKEN: &str = "--token";

/// CLI flag connecting to a remote PC/Mobile peer bridge on startup.
pub const CLI_FLAG_CONNECT: &str = "--connect";

/// Environment variable overriding the `devtools`-gated `DevAutomationBridge` bind address.
pub const ENV_AGENT_INSPECTOR_ADDR: &str = "EUV_AGENT_INSPECTOR_ADDR";

/// Environment variable overriding the writable workspace directory on native mobile hosts.
pub const ENV_AGENT_WORKSPACE: &str = "EUV_AGENT_WORKSPACE";

/// Environment variable specifying the canonical uninstall-proof persistent home directory.
pub const ENV_AGENT_HOME: &str = "EUV_AGENT_HOME";

/// Environment variable reporting the mobile app-private sandbox files directory.
pub const ENV_AGENT_APP_FILES_DIR: &str = "EUV_AGENT_APP_FILES_DIR";

/// Environment variable specifying an executable mirror directory for runners on `noexec` storage.
pub const ENV_AGENT_EXEC_DIR: &str = "EUV_AGENT_EXEC_DIR";

/// Unix home directory environment variable key.
pub const ENV_HOME: &str = "HOME";

/// Windows user profile directory environment variable key.
pub const ENV_USERPROFILE: &str = "USERPROFILE";

/// Relative fallback workspace path when no host workspace environment variable is set.
pub const FALLBACK_WORKSPACE_DIR: &str = ".";

/// Minimum non-zero frame delta preventing division-by-zero on high-refresh displays.
pub const AGENT_MIN_FRAME_DT_SECS: f32 = 1.0e-6;

/// Millisecond throttle interval between remote peer sync polls when paired over LAN/loopback.
pub const PEER_EVENT_POLL_INTERVAL_MS: u64 = 500;

/// Millisecond wait cap while an upstream LLM agent turn is streaming on a background worker thread.
pub const LLM_STREAM_POLL_INTERVAL_MS: u32 = 30;

/// Native action bridge command name requesting the host OS directory picker on Android.
pub const NATIVE_ACTION_PICK_DIRECTORY: &str = "pick_directory";

/// Native action bridge command name requesting the host camera QR scanner on Android.
pub const NATIVE_ACTION_SCAN_QR: &str = "scan_qr";

/// Native action bridge command name requesting Android persistent shared storage permission (`MANAGE_EXTERNAL_STORAGE`).
pub const NATIVE_ACTION_GRANT_PERSISTENT_STORAGE: &str = "euv.agent.grant_persistent_storage";

/// Native action bridge command name requesting a live Android `Camera2` frame capture (`arg1` carries `"front"` or `"back"`).
pub const NATIVE_ACTION_CAPTURE_CAMERA: &str = "capture_camera";

/// Native action bridge command name requesting a live Android `MediaProjection` screen capture frame.
pub const NATIVE_ACTION_CAPTURE_SCREEN: &str = "capture_screen";

/// Native action bridge command name switching the active mobile audio output route (`speaker`, `earpiece`, `headphones`, `bluetooth`).
pub const NATIVE_ACTION_SET_AUDIO_ROUTE: &str = "set_audio_route";

/// Fixed display timestamp for the synthetic blank thread in deterministic headless smoke renders.
pub(crate) const HEADLESS_SMOKE_TIMESTAMP: &str = "00:00:00";

/// Compile-time package version fallback used by `create_agent_guest_app` when host init omits `app_version`.
pub(crate) const AGENT_GUEST_FALLBACK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Normalized guest host platform name for macOS.
pub(crate) const AGENT_GUEST_PLAT_MACOS: &str = "macos";

/// Normalized guest host platform name for Windows.
pub(crate) const AGENT_GUEST_PLAT_WINDOWS: &str = "windows";

/// Normalized guest host platform name for Linux.
pub(crate) const AGENT_GUEST_PLAT_LINUX: &str = "linux";

/// Normalized guest host platform name for Android.
pub(crate) const AGENT_GUEST_PLAT_ANDROID: &str = "android";

/// Normalized guest host platform name for iOS.
pub(crate) const AGENT_GUEST_PLAT_IOS: &str = "ios";

/// Normalized guest host platform name for iPadOS.
pub(crate) const AGENT_GUEST_PLAT_IPADOS: &str = "ipados";

/// Normalized guest host platform name for Web.
pub(crate) const AGENT_GUEST_PLAT_WEB: &str = "web";

/// Normalized guest host platform name for HarmonyOS.
pub(crate) const AGENT_GUEST_PLAT_HARMONYOS: &str = "harmonyos";

/// Normalized guest host platform name for Wearable devices.
pub(crate) const AGENT_GUEST_PLAT_WEARABLE: &str = "wearable";

/// Normalized guest host platform name for deterministic headless hosts.
pub(crate) const AGENT_GUEST_PLAT_HEADLESS: &str = "headless";

/// Minimum browser device pixel ratio enforced on WebAssembly canvases.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_AGENT_DPR_MIN: f32 = 1.0;

/// Maximum browser device pixel ratio enforced on WebAssembly canvases.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_AGENT_DPR_MAX: f32 = 4.0;

/// Minimum valid browser CSS viewport extent in logical pixels before falling back to defaults.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_AGENT_MIN_CSS_DIM: f64 = 64.0;

/// Browser `KeyboardEvent.key` sentinel indicating an active IME composition keystroke.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_PROCESS: &str = "Process";

/// Browser `KeyboardEvent.keyCode` sentinel (`229`) indicating an active IME composition keystroke.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_CODE_IME_PROCESS: u32 = 229;

/// DOM KeyboardEvent key name for Enter.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_ENTER: &str = "Enter";

/// DOM KeyboardEvent key name for Backspace.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_BACKSPACE: &str = "Backspace";

/// DOM KeyboardEvent key name for Delete.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_DELETE: &str = "Delete";

/// DOM KeyboardEvent key name for Escape.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_ESCAPE: &str = "Escape";

/// DOM KeyboardEvent key name for Tab.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_TAB: &str = "Tab";

/// DOM KeyboardEvent key name for Spacebar.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_SPACE: &str = " ";

/// DOM KeyboardEvent key name for ArrowLeft.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_ARROW_LEFT: &str = "ArrowLeft";

/// DOM KeyboardEvent key name for ArrowRight.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_ARROW_RIGHT: &str = "ArrowRight";

/// DOM KeyboardEvent key name for ArrowUp.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_ARROW_UP: &str = "ArrowUp";

/// DOM KeyboardEvent key name for ArrowDown.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_ARROW_DOWN: &str = "ArrowDown";

/// DOM KeyboardEvent key name for Home.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_HOME: &str = "Home";

/// DOM KeyboardEvent key name for End.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_END: &str = "End";

/// DOM KeyboardEvent key name for PageUp.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_PAGE_UP: &str = "PageUp";

/// DOM KeyboardEvent key name for PageDown.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_PAGE_DOWN: &str = "PageDown";

/// DOM KeyboardEvent key and code name for F3 (next/previous find match).
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_KEY_F3: &str = "F3";

/// DOM physical KeyboardEvent code for `A`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_A: &str = "KeyA";

/// DOM physical KeyboardEvent code for `C`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_C: &str = "KeyC";

/// DOM physical KeyboardEvent code for `F`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_F: &str = "KeyF";

/// DOM physical KeyboardEvent code for `K`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_K: &str = "KeyK";

/// DOM physical KeyboardEvent code for `R`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_R: &str = "KeyR";

/// DOM physical KeyboardEvent code for `V`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_V: &str = "KeyV";

/// DOM physical KeyboardEvent code for `W`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_W: &str = "KeyW";

/// DOM physical KeyboardEvent code for `X`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_X: &str = "KeyX";

/// DOM physical KeyboardEvent code for `Y`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_Y: &str = "KeyY";

/// DOM physical KeyboardEvent code for `Z`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_KEY_Z: &str = "KeyZ";

/// DOM physical KeyboardEvent code for Space.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_SPACE: &str = "Space";

/// DOM physical KeyboardEvent code for left Shift modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_SHIFT_LEFT: &str = "ShiftLeft";

/// DOM physical KeyboardEvent code for right Shift modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_SHIFT_RIGHT: &str = "ShiftRight";

/// DOM physical KeyboardEvent code for left Alt modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_ALT_LEFT: &str = "AltLeft";

/// DOM physical KeyboardEvent code for right Alt modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_ALT_RIGHT: &str = "AltRight";

/// DOM physical KeyboardEvent code for left Control modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_CONTROL_LEFT: &str = "ControlLeft";

/// DOM physical KeyboardEvent code for right Control modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_CONTROL_RIGHT: &str = "ControlRight";

/// DOM physical KeyboardEvent code for left Meta modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_META_LEFT: &str = "MetaLeft";

/// DOM physical KeyboardEvent code for right Meta modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_META_RIGHT: &str = "MetaRight";

/// DOM physical KeyboardEvent code for CapsLock modifier.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) const WEB_CODE_CAPS_LOCK: &str = "CapsLock";

/// DOM element ID for the initial HTML WebAssembly loading overlay removed after Frame 1 paints.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LOADER_ELEMENT_ID: &str = "euv-wasm-loader";

/// Browser `localStorage` key persisting the latest rendered root background hex color (`#RRGGBB`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_BG_STORAGE_KEY: &str = "euv_launch_bg";

/// Browser `localStorage` key persisting the dark-luminance flag (`"1"` or `"0"`) matching `euv_launch_bg`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_DARK_STORAGE_KEY: &str = "euv_launch_dark";

/// CSS custom property driving the initial Web document and splash loader background color.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_BG_CSS_VAR: &str = "--euv-bg";

/// Inline CSS property name updated on `document.documentElement` to keep viewport overscroll aligned with the root surface.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_BG_BODY_PROP: &str = "background";

/// CSS `color-scheme` property name updated alongside `--euv-bg`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_COLOR_SCHEME_PROP: &str = "color-scheme";

/// CSS `color-scheme` keyword for dark surfaces.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_COLOR_SCHEME_DARK: &str = "dark";

/// CSS `color-scheme` keyword for light surfaces.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LAUNCH_COLOR_SCHEME_LIGHT: &str = "light";

/// CSS selector targeting the active `euv` `<canvas>` element on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SELECTOR_CANVAS: &str = "canvas";

/// DOM event name for pointer movement.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_MOVE: &str = "pointermove";

/// DOM event name for pointer press.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_DOWN: &str = "pointerdown";

/// DOM event name for pointer release.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_UP: &str = "pointerup";

/// DOM event name for pointer cancel.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_CANCEL: &str = "pointercancel";

/// DOM event name for lost pointer capture.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_LOST_POINTER_CAPTURE: &str = "lostpointercapture";

/// DOM event name for browser context menu suppression on right-click.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_CONTEXT_MENU: &str = "contextmenu";

/// DOM event name for touch start user-activation gestures on mobile browsers.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_TOUCH_START: &str = "touchstart";

/// DOM event name for touch end user-activation gestures on iOS Safari.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_TOUCH_END: &str = "touchend";

/// DOM event name for touch cancellation.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_TOUCH_CANCEL: &str = "touchcancel";

/// DOM event name for window or input blur.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_BLUR: &str = "blur";

/// DOM event name for window or input focus.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_FOCUS: &str = "focus";

/// DOM event name for mouse/trackpad wheel scrolling.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_WHEEL: &str = "wheel";

/// DOM event name for key down.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_KEY_DOWN: &str = "keydown";

/// DOM event name for key up.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_KEY_UP: &str = "keyup";

/// DOM event name for clipboard paste.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_PASTE: &str = "paste";

/// DOM event name for file drag-over on the browser window.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_DRAG_OVER: &str = "dragover";

/// DOM event name for external file drop on the browser window.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_DROP: &str = "drop";

/// DOM event name fired when a browser `FileReader` finishes reading pasted or dropped bytes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_BOOT_EVENT_LOADEND: &str = "loadend";

/// JavaScript property name for `DragEvent.dataTransfer`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DATA_TRANSFER: &str = "dataTransfer";

/// JavaScript property name for `DataTransfer.dropEffect`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DROP_EFFECT: &str = "dropEffect";

/// Copy cursor feedback value assigned to `DataTransfer.dropEffect`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DROP_EFFECT_COPY: &str = "copy";

/// JavaScript property name for `DataTransfer.files`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_FILES: &str = "files";

/// JavaScript property name for `DataTransfer.items`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_ITEMS: &str = "items";

/// JavaScript property name for `DataTransferItem.kind`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_KIND: &str = "kind";

/// Expected `DataTransferItem.kind` value for file or media items.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ITEM_KIND_FILE: &str = "file";

/// JavaScript method name invoked on `DataTransferItem` to obtain its underlying `File`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_GET_AS_FILE: &str = "getAsFile";

/// JavaScript property name for array-like collection length.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_LENGTH: &str = "length";

/// DOM event name for window or visualViewport resize.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_RESIZE: &str = "resize";

/// DOM event name for visualViewport scroll shifts (iOS Safari soft keyboard pan).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_SCROLL: &str = "scroll";

/// DOM event name for document visibility changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_VISIBILITY_CHANGE: &str = "visibilitychange";

/// DOM event name for page restoration from back-forward cache.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_PAGE_SHOW: &str = "pageshow";

/// DOM event name for page suspension or background transition.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_PAGE_HIDE: &str = "pagehide";

/// DOM event name for browser tab unload.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_BEFORE_UNLOAD: &str = "beforeunload";

/// DOM event name for browser network online transition.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_ONLINE: &str = "online";

/// DOM event name for browser network offline transition.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_OFFLINE: &str = "offline";

/// DOM event name for hidden IME input commits.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_INPUT: &str = "input";

/// DOM event name for IME composition start.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COMPOSITION_START: &str = "compositionstart";

/// DOM event name for IME composition update.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COMPOSITION_UPDATE: &str = "compositionupdate";

/// DOM event name for IME composition end.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COMPOSITION_END: &str = "compositionend";

/// DOM event name for `MediaQueryList` changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_CHANGE: &str = "change";

/// DOM `PointerEvent.pointerType` value for touch contacts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PTR_TYPE_TOUCH: &str = "touch";

/// DOM `PointerEvent.pointerType` value for pen/stylus contacts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PTR_TYPE_PEN: &str = "pen";

/// JavaScript property name for `window.visualViewport`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_VISUAL_VIEWPORT: &str = "visualViewport";

/// JavaScript property name for `visualViewport.scale`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_SCALE: &str = "scale";

/// JavaScript property name for `visualViewport.width`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_WIDTH: &str = "width";

/// JavaScript property name for `visualViewport.height`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_HEIGHT: &str = "height";

/// JavaScript property name for `visualViewport.offsetLeft`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_OFFSET_LEFT: &str = "offsetLeft";

/// JavaScript property name for `visualViewport.offsetTop`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_OFFSET_TOP: &str = "offsetTop";

/// CSS style property name for horizontal canvas offset.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_LEFT: &str = "left";

/// CSS style property name for vertical canvas offset.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_TOP: &str = "top";

/// CSS style property name for canvas CSS width.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_WIDTH: &str = "width";

/// CSS style property name for canvas CSS height.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_HEIGHT: &str = "height";

/// JavaScript property name for `ClipboardEvent.clipboardData`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_CLIPBOARD_DATA: &str = "clipboardData";

/// JavaScript method name for `DataTransfer.getData`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_GET_DATA: &str = "getData";

/// JavaScript property name for `HTMLInputElement.value`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_VALUE: &str = "value";

/// JavaScript property name for `InputEvent.isComposing`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_IS_COMPOSING: &str = "isComposing";

/// JavaScript property name for `CompositionEvent.data`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DATA: &str = "data";

/// JavaScript option key disabling passive listeners for wheel scrolling.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_OPT_PASSIVE: &str = "passive";

/// JavaScript method name for `EventTarget.addEventListener`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_ADD_EVENT_LISTENER: &str = "addEventListener";

/// Plain text MIME type used for clipboard paste extraction.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MIME_TEXT_PLAIN: &str = "text/plain";

/// CSS media query detecting dark appearance preference on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DARK_MEDIA_QUERY: &str = "(prefers-color-scheme: dark)";

/// Pinch-zoom scale ceiling below which `visualViewport` dimensions are treated as layout viewport.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PINCH_ZOOM_THRESHOLD: f64 = 1.05;

/// Minimum vertical viewport shrink in CSS pixels considered an open browser soft keyboard.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_KEYBOARD_MIN_DELTA_PX: f32 = 120.0;

/// Minimum `requestAnimationFrame` delta time in seconds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_MIN_DT_SECS: f32 = 1.0 / 240.0;

/// Maximum `requestAnimationFrame` delta time in seconds preventing post-sleep animation jumps.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_MAX_STEP_SECS: f32 = 0.05;

/// Hidden browser IME proxy element tag name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_INPUT_TAG: &str = "input";

/// Hidden browser IME proxy element DOM ID.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_INPUT_ID: &str = "euv-agent-ime-input";

/// HTML attribute name for element ID.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_ID: &str = "id";

/// HTML attribute name for input type.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_TYPE: &str = "type";

/// HTML attribute value for text inputs.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_TEXT: &str = "text";

/// HTML attribute name for browser autocomplete control.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_AUTOCOMPLETE: &str = "autocomplete";

/// HTML attribute name for mobile autocorrect control.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_AUTOCORRECT: &str = "autocorrect";

/// HTML attribute name for mobile autocapitalize control.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_AUTOCAPITALIZE: &str = "autocapitalize";

/// HTML attribute name for spellcheck control.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_SPELLCHECK: &str = "spellcheck";

/// HTML attribute name for accessible label.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_ARIA_LABEL: &str = "aria-label";

/// HTML attribute name for inline CSS style.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_STYLE: &str = "style";

/// HTML attribute value disabling browser input helpers.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_OFF: &str = "off";

/// HTML attribute value disabling spellcheck.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_FALSE: &str = "false";

/// Accessible label for the hidden IME proxy input.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ARIA_LABEL: &str = "Euv Agent Text Input";

/// Offscreen inline CSS style keeping the hidden IME proxy input focusable without visual artifacts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_STYLE: &str = "position:fixed;left:0;top:0;width:1px;height:1px;opacity:0;border:0;padding:0;margin:0;pointer-events:none;font-size:16px;z-index:-1;";

/// Native action subcommand activating browser fullscreen mode.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FS_ACTION_ON: &str = "on";

/// Native action subcommand exiting browser fullscreen mode.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FS_ACTION_OFF: &str = "off";

/// Native action subcommand focusing the hidden IME proxy input.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ACTION_SHOW: &str = "show";

/// Native action subcommand blurring and clearing the hidden IME proxy input.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ACTION_HIDE: &str = "hide";

/// Browser `window.open` target opening external links in a new tab.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_OPEN_TARGET_BLANK: &str = "_blank";

/// Browser `window.open` security feature flags preventing reverse tabnabbing.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_OPEN_FEATURES_SAFE: &str = "noopener,noreferrer";

/// JavaScript global constructor name for `ResizeObserver`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CTOR_RESIZE_OBSERVER: &str = "ResizeObserver";

/// JavaScript method name for `ResizeObserver.observe`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_OBSERVE: &str = "observe";

/// JavaScript method name for `ResizeObserver.disconnect`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_DISCONNECT: &str = "disconnect";

/// JavaScript option key selecting the observed CSS/device pixel box on `ResizeObserver.observe`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_BOX: &str = "box";

/// `ResizeObserver` box option requesting exact integer physical canvas pixel dimensions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_BOX_DEVICE_PIXEL_CONTENT: &str = "device-pixel-content-box";

/// JavaScript property name for `ResizeObserverEntry.devicePixelContentBoxSize`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DEVICE_PIXEL_CONTENT_BOX: &str = "devicePixelContentBoxSize";

/// JavaScript property name for `ResizeObserverSize.inlineSize`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_INLINE_SIZE: &str = "inlineSize";

/// JavaScript property name for `ResizeObserverSize.blockSize`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_BLOCK_SIZE: &str = "blockSize";

/// JavaScript property name for `ResizeObserverEntry.contentRect`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_CONTENT_RECT: &str = "contentRect";

/// JavaScript property name for `document.fonts`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_FONTS: &str = "fonts";

/// JavaScript property name for `document.fonts.ready`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_READY: &str = "ready";

/// JavaScript global property name for `console`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_CONSOLE: &str = "console";

/// JavaScript method name for `console.error`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_ERROR: &str = "error";

/// DOM event name emitted when the browser WebGL context is lost.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_WEBGL_CONTEXT_LOST: &str = "webglcontextlost";

/// DOM event name emitted when the browser WebGL context is restored.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_WEBGL_CONTEXT_RESTORED: &str = "webglcontextrestored";

/// Maximum buffered browser events retained in `WEB_AGENT_DEFERRED_EVENTS` during runtime borrow contention.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AGENT_MAX_DEFERRED_EVENTS: usize = 256;

/// Maximum consecutive Web render errors tolerated before pausing the rAF spin loop until the next input/resize/restore.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AGENT_MAX_CONSECUTIVE_RENDER_ERRORS: u32 = 8;

/// Boot diagnostic returned when `window()` is unavailable on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_NO_WINDOW: &str = "browser window unavailable";

/// Boot diagnostic returned when `window.document()` is unavailable on WebAssembly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_NO_DOCUMENT: &str = "browser document unavailable";

/// Boot diagnostic returned when `create_agent_app_with_viewport` fails during Web mount.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_APP_INIT_FAILED: &str =
    "failed to initialize euv-agent WebAssembly runtime";

/// Boot diagnostic returned when no mounted `<canvas>` element is found after Frame 1.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_NO_CANVAS: &str = "mounted WebAssembly <canvas> element not found";

/// Log source tag for WebAssembly boot and frame-render diagnostics.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LOG_SOURCE: &str = "web_boot";

/// Browser DOM Event method name preventing default browser action.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_PREVENT_DEFAULT: &str = "preventDefault";

/// JavaScript property name for `window.screen`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_SCREEN: &str = "screen";

/// Legacy iOS Safari `navigator.standalone` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_STANDALONE: &str = "standalone";

/// WebKit-prefixed `document.webkitFullscreenElement` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT: &str = "webkitFullscreenElement";

/// Media query matching installed PWA standalone mode.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MEDIA_DISPLAY_STANDALONE: &str = "(display-mode: standalone)";

/// Media query matching PWA fullscreen mode.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MEDIA_DISPLAY_FULLSCREEN: &str = "(display-mode: fullscreen)";

/// Media query matching PWA minimal-ui mode.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MEDIA_DISPLAY_MINIMAL_UI: &str = "(display-mode: minimal-ui)";

/// DOM element ID for the hidden `100lvh` viewport height probe.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LVH_PROBE_ID: &str = "euv-agent-lvh-probe";

/// HTML tag name for the hidden `100lvh` probe element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_TAG_DIV: &str = "div";

/// Inline CSS style exposing `100lvh` via computed `max-height` without triggering visual layout artifacts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_LVH_PROBE_STYLE: &str = "position:fixed;top:0;left:0;width:0;height:0;max-height:100lvh;visibility:hidden;pointer-events:none;";

/// CSS property name queried on the hidden `100lvh` probe element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_MAX_HEIGHT: &str = "max-height";

/// JavaScript method name for `window.getComputedStyle`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_GET_COMPUTED_STYLE: &str = "getComputedStyle";

/// JavaScript method name for `CSSStyleDeclaration.getPropertyValue`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_GET_PROPERTY_VALUE: &str = "getPropertyValue";

/// CSS pixel unit suffix parsed from computed `max-height`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PX_SUFFIX: &str = "px";

/// JavaScript method name for `HTMLElement.focus`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_FOCUS: &str = "focus";

/// JavaScript `FocusOptions` property disabling automatic browser scroll on focus.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_PREVENT_SCROLL: &str = "preventScroll";
