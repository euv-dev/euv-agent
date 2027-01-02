use super::*;

#[cfg(target_os = "macos")]
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    /// Returns whether the current macOS process holds Accessibility trust without prompting.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Accessibility trust is active.
    fn AXIsProcessTrusted() -> bool;
    /// Queries macOS Accessibility trust with an options dictionary (such as `kAXTrustedCheckOptionPrompt`).
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - CoreFoundation dictionary pointer of prompt options.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Accessibility trust is active.
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// Returns whether the current macOS process holds Screen Recording trust without prompting.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Screen Recording permission is active.
    fn CGPreflightScreenCaptureAccess() -> bool;
    /// Registers the current macOS process and requests Screen Recording permission when missing.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Screen Recording permission is already granted.
    fn CGRequestScreenCaptureAccess() -> bool;
}

#[cfg(target_os = "macos")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// Creates an immutable CoreFoundation dictionary from parallel key and value pointer arrays.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Allocator pointer (`null` for default allocator).
    /// - `*const *const c_void` - Pointer to array of dictionary keys.
    /// - `*const *const c_void` - Pointer to array of dictionary values.
    /// - `isize` - Number of key/value entries.
    /// - `*const c_void` - Key callbacks table pointer.
    /// - `*const c_void` - Value callbacks table pointer.
    ///
    /// # Returns
    ///
    /// - `*const c_void` - Retained `CFDictionaryRef` or null on allocation failure.
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        num_values: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
    /// Releases a retained CoreFoundation object reference.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Non-null CoreFoundation object pointer.
    fn CFRelease(cf: *const c_void);
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    /// Queries a BSD/Darwin kernel sysctl parameter by ASCII name.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - NUL-terminated sysctl key name.
    /// - `*mut c_void` - Output buffer pointer or null for size query.
    /// - `*mut usize` - In/out buffer length in bytes.
    /// - `*mut c_void` - Optional new value pointer (`null` for read-only).
    /// - `usize` - Byte length of `newp`.
    ///
    /// # Returns
    ///
    /// - `c_int` - `0` on success, non-zero on failure.
    fn sysctlbyname(
        name: *const c_char,
        oldp: *mut c_void,
        oldlenp: *mut usize,
        newp: *mut c_void,
        newlen: usize,
    ) -> c_int;
}

/// Returns the process-shared snapshot cache used for lock-free Computer Use tool and workbench execution.
///
/// # Returns
///
/// - `&'static Mutex<ComputerUseSnapshotCache>` - Shared bounded snapshot cache mutex.
#[must_use]
pub(crate) fn shared_computer_use_cache() -> &'static Mutex<ComputerUseSnapshotCache> {
    COMPUTER_USE_SHARED_CACHE.get_or_init(|| Mutex::new(ComputerUseSnapshotCache::default()))
}

/// Acquires the process-shared Computer Use snapshot cache guard, recovering cleanly from poison states.
///
/// # Returns
///
/// - `MutexGuard<'static, ComputerUseSnapshotCache>` - Locked guard for brief read/update operations outside OS IPC.
pub(crate) fn lock_shared_computer_use_cache() -> MutexGuard<'static, ComputerUseSnapshotCache> {
    shared_computer_use_cache().lock().unwrap_or_else(
        |poisoned: PoisonError<MutexGuard<'_, ComputerUseSnapshotCache>>| poisoned.into_inner(),
    )
}

/// Parses a macOS `kern.osproductversion` string (such as `"27.3.1"`) into its leading major version number.
///
/// # Arguments
///
/// - `&str` - Raw OS version string.
///
/// # Returns
///
/// - `u32` - Parsed major version, or `0` when unparseable.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn parse_macos_major_version(raw: &str) -> u32 {
    raw.trim()
        .split('.')
        .next()
        .and_then(|part: &str| part.parse::<u32>().ok())
        .unwrap_or(0)
}

/// Reads the live macOS major version via `sysctlbyname("kern.osproductversion")`.
///
/// # Returns
///
/// - `u32` - Detected macOS major version, or `0` when unavailable.
#[cfg(target_os = "macos")]
#[must_use]
fn detect_macos_major_version() -> u32 {
    let mut len: usize = 0;
    let name_ptr: *const c_char = CU_MACOS_SYSCTL_OS_VERSION.as_ptr().cast::<c_char>();
    let size_rc: c_int = unsafe { sysctlbyname(name_ptr, null_mut(), &mut len, null_mut(), 0) };
    if size_rc != 0 || len == 0 || len > 128 {
        return 0;
    }
    let mut buf: Vec<u8> = vec![0u8; len];
    let read_rc: c_int = unsafe {
        sysctlbyname(
            name_ptr,
            buf.as_mut_ptr().cast::<c_void>(),
            &mut len,
            null_mut(),
            0,
        )
    };
    if read_rc != 0 {
        return 0;
    }
    buf.truncate(len.min(buf.len()));
    let Ok(c_str) = CStr::from_bytes_until_nul(&buf) else {
        return 0;
    };
    c_str.to_str().map(parse_macos_major_version).unwrap_or(0)
}

/// Queries live desktop accessibility and screen-recording trust without displaying OS prompts.
///
/// # Returns
///
/// - `ComputerUsePermissionStatus` - Non-prompting host permission status.
#[must_use]
pub(crate) fn query_computer_use_permissions() -> ComputerUsePermissionStatus {
    #[cfg(target_os = "macos")]
    {
        let major: u32 = detect_macos_major_version();
        let sr_required: bool = major == 0 || major >= CU_MACOS_MIN_SCREEN_REC_MAJOR;
        let ax_ok: bool = unsafe { AXIsProcessTrusted() };
        let sr_ok: bool = unsafe { CGPreflightScreenCaptureAccess() };
        ComputerUsePermissionStatus::new(ax_ok, sr_ok, sr_required, major)
    }
    #[cfg(not(target_os = "macos"))]
    {
        ComputerUsePermissionStatus::new(true, true, false, 0)
    }
}

/// Triggers native macOS Accessibility and (on macOS 26+) Screen Recording registration/trust prompts when missing.
///
/// # Returns
///
/// - `ComputerUsePermissionStatus` - Refreshed permission status after triggering missing prompts.
#[must_use]
pub(crate) fn request_computer_use_permissions() -> ComputerUsePermissionStatus {
    #[cfg(target_os = "macos")]
    {
        let initial: ComputerUsePermissionStatus = query_computer_use_permissions();
        if !initial.get_accessibility_trusted() {
            unsafe {
                let keys: [*const c_void; 1] = [kAXTrustedCheckOptionPrompt];
                let values: [*const c_void; 1] = [kCFBooleanTrue];
                let dict: *const c_void = CFDictionaryCreate(
                    null(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    1,
                    &raw const kCFTypeDictionaryKeyCallBacks,
                    &raw const kCFTypeDictionaryValueCallBacks,
                );
                if !dict.is_null() {
                    let _: bool = AXIsProcessTrustedWithOptions(dict);
                    CFRelease(dict);
                }
            }
        }
        if initial.get_screen_recording_required() && !initial.get_screen_recording_trusted() {
            let _: bool = unsafe { CGRequestScreenCaptureAccess() };
        }
        query_computer_use_permissions()
    }
    #[cfg(not(target_os = "macos"))]
    {
        query_computer_use_permissions()
    }
}

/// Selects the most relevant macOS System Settings privacy deep link for the given permission posture.
///
/// # Arguments
///
/// - `ComputerUsePermissionStatus` - Live accessibility and screen-recording trust status.
///
/// # Returns
///
/// - `&'static str` - macOS `x-apple.systempreferences:` URI targeting the missing permission pane.
#[must_use]
pub(crate) fn recommended_macos_settings_url(status: ComputerUsePermissionStatus) -> &'static str {
    if !status.get_accessibility_trusted() {
        CU_MACOS_URL_ACCESSIBILITY
    } else if status.get_screen_recording_required() && !status.get_screen_recording_trusted() {
        CU_MACOS_URL_SCREEN_CAPTURE
    } else {
        CU_MACOS_URL_ACCESSIBILITY
    }
}

/// Formats a [`ComputerUsePermissionStatus`] snapshot into a structured [`ComputerUseReport`].
///
/// # Arguments
///
/// - `ComputerUsePermissionStatus` - Live accessibility and screen-recording permission posture.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured status report indicating whether desktop automation is ready.
#[must_use]
pub(crate) fn format_permission_status_report(
    status: ComputerUsePermissionStatus,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    let ready: bool = status.get_accessibility_trusted()
        && (!status.get_screen_recording_required() || status.get_screen_recording_trusted());
    let summary: String = if ready {
        format!(
            "Desktop accessibility permissions are active (accessibility={}, screen_recording={}, macos_major={}).",
            status.get_accessibility_trusted(),
            status.get_screen_recording_trusted(),
            status.get_macos_major_version()
        )
    } else {
        let mut missing: Vec<&str> = Vec::new();
        if !status.get_accessibility_trusted() {
            if status.get_macos_major_version() >= 27 {
                missing.push(CU_MISSING_A11Y_MACOS27);
            } else {
                missing.push(CU_MISSING_A11Y_LEGACY);
            }
        }
        if status.get_screen_recording_required() && !status.get_screen_recording_trusted() {
            missing.push(CU_MISSING_SCREEN_REC);
        }
        format!(
            "Missing desktop automation permission(s): {}.",
            missing.join(CU_MISSING_JOIN_SEP)
        )
    };
    ComputerUseReport::new(
        ready,
        backend,
        String::new(),
        summary,
        Vec::new(),
        Vec::new(),
        false,
    )
}

/// Normalizes PascalCase or camelCase accessibility role labels into `xa11y` canonical `snake_case`.
///
/// # Arguments
///
/// - `&str` - Raw role string (for example `"TextField"`, `"text_field"`, or `"Button"`).
///
/// # Returns
///
/// - `String` - Canonical lowercase `snake_case` role string accepted by `xa11y::Selector::parse`.
#[must_use]
pub(crate) fn normalize_cu_role_name(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains('_') || trimmed.chars().all(|ch: char| !ch.is_ascii_uppercase()) {
        return trimmed.to_ascii_lowercase();
    }
    if trimmed
        .as_bytes()
        .get(..2)
        .is_some_and(|head: &[u8]| head.eq_ignore_ascii_case(CU_ROLE_PREFIX_AX.as_bytes()))
        && trimmed
            .chars()
            .nth(2)
            .is_some_and(|ch: char| ch.is_ascii_uppercase())
    {
        return trimmed.to_string();
    }
    let mut out: String = String::with_capacity(trimmed.len() + 4);
    let chars: Vec<char> = trimmed.chars().collect();
    for (idx, ch) in chars.iter().enumerate() {
        if ch.is_ascii_uppercase() {
            let prev_lower: bool = idx > 0 && chars[idx - 1].is_ascii_lowercase();
            let next_lower: bool = idx + 1 < chars.len() && chars[idx + 1].is_ascii_lowercase();
            if idx > 0 && (prev_lower || next_lower) && !out.ends_with('_') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(*ch);
        }
    }
    out
}

/// Builds a quote-safe `xa11y` accessibility selector without unsupported backslash escapes.
///
/// # Arguments
///
/// - `&str` - Normalized accessibility role name.
/// - `&str` - Accessible element name or label.
///
/// # Returns
///
/// - `String` - Valid `xa11y` selector (`role`, `role[name='...']`, `role[name="..."]`, or `role[name*='...']`).
#[must_use]
pub(crate) fn build_cu_selector(role: &str, name: &str) -> String {
    let norm_role: String = normalize_cu_role_name(role);
    if name.is_empty() {
        return norm_role;
    }
    if !name.contains('\'') {
        return format!("{norm_role}[name='{name}']");
    }
    if !name.contains('"') {
        return format!("{norm_role}[name=\"{name}\"]");
    }
    let best_seg: &str = name
        .split(['\'', '"'])
        .map(str::trim)
        .filter(|seg: &&str| !seg.is_empty())
        .max_by_key(|seg: &&str| seg.len())
        .unwrap_or("");
    if best_seg.is_empty() {
        norm_role
    } else {
        format!("{norm_role}[name*='{best_seg}']")
    }
}

/// Selects the best matching application index from a list of running app names using case-insensitive exact then substring matching.
///
/// # Arguments
///
/// - `&[String]` - Running accessible application names.
/// - `&str` - User or LLM supplied target application query.
///
/// # Returns
///
/// - `Option<usize>` - Index of the best matching application when found.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn select_app_name_match(app_names: &[String], query: &str) -> Option<usize> {
    let trimmed: &str = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = app_names
        .iter()
        .position(|name: &String| name.eq_ignore_ascii_case(trimmed))
    {
        return Some(exact);
    }
    let query_lower: String = trimmed.to_ascii_lowercase();
    app_names
        .iter()
        .position(|name: &String| name.to_ascii_lowercase().contains(query_lower.as_str()))
}

/// Returns the active compile-target OS accessibility backend description.
///
/// # Returns
///
/// - `&'static str` - Human-readable platform accessibility backend name.
#[must_use]
pub(crate) fn computer_use_backend_label() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        CU_BACKEND_MACOS
    }
    #[cfg(target_os = "windows")]
    {
        CU_BACKEND_WINDOWS
    }
    #[cfg(target_os = "linux")]
    {
        CU_BACKEND_LINUX
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        CU_BACKEND_UNSUPPORTED
    }
}

/// Parses a snake_case or alias action string into a [`ComputerUseActionKind`].
///
/// # Arguments
///
/// - `&str` - Raw action name supplied by a slash command or LLM tool call.
///
/// # Returns
///
/// - `Option<ComputerUseActionKind>` - Parsed native accessibility action verb.
#[must_use]
pub(crate) fn parse_computer_use_action(raw: &str) -> Option<ComputerUseActionKind> {
    let normalized: String = raw.trim().to_ascii_lowercase().replace('-', "_");
    match normalized.as_str() {
        CU_ACT_PRESS | CU_ACT_CLICK => Some(ComputerUseActionKind::Press),
        CU_ACT_FOCUS => Some(ComputerUseActionKind::Focus),
        CU_ACT_BLUR => Some(ComputerUseActionKind::Blur),
        CU_ACT_TOGGLE => Some(ComputerUseActionKind::Toggle),
        CU_ACT_SELECT => Some(ComputerUseActionKind::Select),
        CU_ACT_EXPAND => Some(ComputerUseActionKind::Expand),
        CU_ACT_COLLAPSE => Some(ComputerUseActionKind::Collapse),
        CU_ACT_SHOW_MENU => Some(ComputerUseActionKind::ShowMenu),
        CU_ACT_INCREMENT => Some(ComputerUseActionKind::Increment),
        CU_ACT_DECREMENT => Some(ComputerUseActionKind::Decrement),
        CU_ACT_SCROLL_INTO_VIEW => Some(ComputerUseActionKind::ScrollIntoView),
        CU_ACT_ACTIVATE => Some(ComputerUseActionKind::Activate),
        CU_ACT_SET_VALUE => Some(ComputerUseActionKind::SetValue),
        CU_ACT_TYPE_TEXT => Some(ComputerUseActionKind::TypeText),
        _ => None,
    }
}

/// Builds a failure [`ComputerUseReport`] with empty app/node lists.
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Target application name (or empty string).
/// - `String` - Actionable error summary.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured error report.
#[must_use]
pub(crate) fn computer_use_error_report(
    backend: String,
    target_app: String,
    summary: String,
) -> ComputerUseReport {
    ComputerUseReport::new(
        false,
        backend,
        target_app,
        summary,
        Vec::new(),
        Vec::new(),
        false,
    )
}

/// Formats a successful desktop application list into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `Vec<ComputerUseAppInfo>` - Discovered accessible application rows.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_apps_report(
    backend: String,
    rows: Vec<ComputerUseAppInfo>,
) -> ComputerUseReport {
    let summary: String = format!(
        "Discovered {} accessible desktop application(s) via {backend} (zero screenshots).",
        rows.len()
    );
    ComputerUseReport::new(
        true,
        backend,
        String::new(),
        summary,
        rows,
        Vec::new(),
        false,
    )
}

/// Formats a captured accessibility tree into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `usize` - Clamped maximum depth requested.
/// - `Vec<ComputerUseNodeInfo>` - Summarized accessibility nodes.
/// - `bool` - Whether traversal hit node or child truncation bounds.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured capture report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_capture_report(
    backend: String,
    target_name: String,
    clamped_depth: usize,
    nodes: Vec<ComputerUseNodeInfo>,
    truncated: bool,
) -> ComputerUseReport {
    let summary: String = format!(
        "Captured {} accessibility node(s) from `{target_name}` (depth<={clamped_depth}, truncated={truncated}) via {backend}.",
        nodes.len()
    );
    ComputerUseReport::new(
        true,
        backend,
        target_name,
        summary,
        Vec::new(),
        nodes,
        truncated,
    )
}

/// Formats selector match results into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `&str` - Trimmed accessibility selector.
/// - `usize` - Total matched element count before limit truncation.
/// - `Vec<ComputerUseNodeInfo>` - Summarized matched nodes up to limit.
/// - `bool` - Whether `total > limit`.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured lookup report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_find_report(
    backend: String,
    target_name: String,
    trimmed_sel: &str,
    total: usize,
    nodes: Vec<ComputerUseNodeInfo>,
    truncated: bool,
) -> ComputerUseReport {
    let summary: String = format!(
        "Matched {total} element(s) for `{trimmed_sel}` in `{target_name}` (showing {}).",
        nodes.len()
    );
    ComputerUseReport::new(
        true,
        backend,
        target_name,
        summary,
        Vec::new(),
        nodes,
        truncated,
    )
}

/// Formats a native accessibility action outcome into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `&str` - Trimmed accessibility selector.
/// - `ComputerUseActionKind` - Executed action verb.
/// - `Result<(), String>` - Action execution result.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured execution verdict.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_action_report(
    backend: String,
    target_name: String,
    trimmed_sel: &str,
    action: ComputerUseActionKind,
    outcome: Result<(), String>,
) -> ComputerUseReport {
    match outcome {
        Ok(()) => ComputerUseReport::new(
            true,
            backend,
            target_name.clone(),
            format!(
                "Executed native accessibility action `{action:?}` on `{trimmed_sel}` in `{target_name}`."
            ),
            Vec::new(),
            Vec::new(),
            false,
        ),
        Err(err) => computer_use_error_report(
            backend,
            target_name,
            format!("Accessibility action `{action:?}` on `{trimmed_sel}` failed: {err}"),
        ),
    }
}

/// Summarizes raw accessibility node fields into a bounded [`ComputerUseNodeInfo`].
///
/// # Arguments
///
/// - `usize` - Node depth relative to root.
/// - `String` - Formatted accessibility role name.
/// - `(Option<&str>, Option<&str>)` - `(name, description)` pair.
/// - `(Option<&str>, Option<&str>)` - `(value, placeholder)` pair.
/// - `&[String]` - Supported action names.
/// - `&str` - Formatted accessibility state set.
///
/// # Returns
///
/// - `ComputerUseNodeInfo` - Bounded serializable node metadata.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn summarize_element_fields(
    depth: usize,
    role: String,
    label_pair: (Option<&str>, Option<&str>),
    value_pair: (Option<&str>, Option<&str>),
    actions: &[String],
    states_raw: &str,
) -> ComputerUseNodeInfo {
    let resolved_name: String = label_pair
        .0
        .or(label_pair.1)
        .map(truncate_cu_field)
        .unwrap_or_default();
    let resolved_val: String = value_pair
        .0
        .or(value_pair.1)
        .map(truncate_cu_field)
        .unwrap_or_default();
    let bounded_actions: Vec<String> = actions
        .iter()
        .take(6)
        .map(|act: &String| truncate_cu_field(act.as_str()))
        .collect();
    let states: Vec<String> = if states_raw.is_empty() {
        Vec::new()
    } else {
        vec![truncate_cu_field(states_raw)]
    };
    ComputerUseNodeInfo::new(
        depth,
        role,
        resolved_name,
        resolved_val,
        bounded_actions,
        states,
    )
}

/// Finalizes an application enumeration result into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `Result<Vec<ComputerUseAppInfo>, String>` - Enumerated application rows or OS error.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success or error report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn finalize_apps_list_result(
    backend: String,
    result: Result<Vec<ComputerUseAppInfo>, String>,
) -> ComputerUseReport {
    match result {
        Ok(rows) => format_apps_report(backend, rows),
        Err(err) => computer_use_error_report(
            backend,
            String::new(),
            format!("Accessibility app enumeration failed: {err}"),
        ),
    }
}

/// Finalizes a tree capture result into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `usize` - Clamped maximum depth requested.
/// - `Result<(Vec<ComputerUseNodeInfo>, bool), String>` - Captured `(nodes, truncated)` or OS error.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success or error report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn finalize_capture_result(
    backend: String,
    target_name: String,
    clamped_depth: usize,
    result: Result<(Vec<ComputerUseNodeInfo>, bool), String>,
) -> ComputerUseReport {
    match result {
        Ok((nodes, truncated)) => {
            format_capture_report(backend, target_name, clamped_depth, nodes, truncated)
        }
        Err(err) => computer_use_error_report(
            backend,
            target_name,
            format!("Accessibility tree capture failed: {err}"),
        ),
    }
}

/// Finalizes a selector lookup result into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `&str` - Trimmed accessibility selector.
/// - `usize` - Clamped maximum returned elements.
/// - `Result<(usize, Vec<ComputerUseNodeInfo>), String>` - `(total_matches, bounded_nodes)` or OS error.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success or error report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn finalize_find_result(
    backend: String,
    target_name: String,
    trimmed_sel: &str,
    clamped_limit: usize,
    result: Result<(usize, Vec<ComputerUseNodeInfo>), String>,
) -> ComputerUseReport {
    match result {
        Ok((total, nodes)) => format_find_report(
            backend,
            target_name,
            trimmed_sel,
            total,
            nodes,
            total > clamped_limit,
        ),
        Err(err) => computer_use_error_report(
            backend,
            target_name,
            format!("Selector `{trimmed_sel}` lookup failed: {err}"),
        ),
    }
}

/// Lists running desktop applications visible through the native OS accessibility API.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured list of accessible applications or platform diagnostic.
#[must_use]
pub(crate) fn list_accessible_apps() -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let res: Result<Vec<ComputerUseAppInfo>, String> = map_xa11y_result(
            CU_ERR_CTX_LIST_APPS,
            xa11y::App::list().map(|apps: Vec<xa11y::App>| {
                apps.iter()
                    .map(|app: &xa11y::App| {
                        let wins: usize = app.windows().map(|w: Vec<Element>| w.len()).unwrap_or(0);
                        ComputerUseAppInfo::new(truncate_cu_field(app.name.as_str()), app.pid, wins)
                    })
                    .collect()
            }),
        );
        finalize_apps_list_result(backend, res)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        computer_use_error_report(
            backend,
            String::new(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Captures a bounded OS accessibility tree snapshot for the target or foreground desktop application.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name (defaults to foreground app when `None`).
/// - `Option<u32>` - Optional process ID override.
/// - `usize` - Maximum tree depth (`1..=16`).
/// - `usize` - Maximum captured nodes (`1..=300`).
///
/// # Returns
///
/// - `ComputerUseReport` - Bounded accessibility tree node list without screenshots.
#[must_use]
pub(crate) fn inspect_accessibility_tree(
    app_name: Option<&str>,
    pid: Option<u32>,
    max_depth: usize,
    max_nodes: usize,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let clamped_depth: usize = max_depth.clamp(1, MAX_CU_DEPTH);
        let clamped_nodes: usize = max_nodes.clamp(1, MAX_CU_NODES);
        let app: xa11y::App = match resolve_target_app(app_name, pid) {
            Ok(found) => found,
            Err(msg) => {
                return computer_use_error_report(
                    backend,
                    app_name.unwrap_or_default().to_string(),
                    msg,
                );
            }
        };
        let target_name: String = truncate_cu_field(app.name.as_str());
        let target_pid: Option<u32> = app.pid;
        let opts: CaptureOptions = CaptureOptions::new()
            .max_depth(clamped_depth)
            .max_nodes(clamped_nodes);
        let res: Result<(Vec<ComputerUseNodeInfo>, bool), String> = match app.capture(&opts) {
            Ok(cap) => {
                let trunc: bool = cap.nodes.len() >= clamped_nodes
                    || cap
                        .nodes
                        .iter()
                        .any(|n: &CapturedNode| n.children_truncated);
                let nodes: Vec<ComputerUseNodeInfo> = cap
                    .nodes
                    .iter()
                    .map(|n: &CapturedNode| summarize_xa11y_element(n.depth, &n.element))
                    .collect();
                Ok((nodes, trunc))
            }
            Err(err) => Err(format_xa11y_error(CU_ERR_CTX_CAPTURE_TREE, &err)),
        };
        let mut report: ComputerUseReport =
            finalize_capture_result(backend, target_name, clamped_depth, res);
        let _: &mut ComputerUseReport = report.set_target_pid(target_pid);
        report
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _: (Option<u32>, usize, usize) = (pid, max_depth, max_nodes);
        computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Finds accessibility elements matching `selector` inside the target or foreground desktop application.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name.
/// - `Option<u32>` - Optional process ID override.
/// - `&str` - CSS-like accessibility selector (e.g. `button[name='Save']`).
/// - `usize` - Maximum matches returned (`1..=100`).
///
/// # Returns
///
/// - `ComputerUseReport` - Matched element list or diagnostic error.
#[must_use]
pub(crate) fn find_accessibility_elements(
    app_name: Option<&str>,
    pid: Option<u32>,
    selector: &str,
    limit: usize,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    let trimmed_sel: &str = selector.trim();
    if trimmed_sel.is_empty() {
        return computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_EMPTY_SELECTOR.to_string(),
        );
    }
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let clamped_limit: usize = limit.clamp(1, MAX_CU_FIND_LIMIT);
        let app: xa11y::App = match resolve_target_app(app_name, pid) {
            Ok(found) => found,
            Err(msg) => {
                return computer_use_error_report(
                    backend,
                    app_name.unwrap_or_default().to_string(),
                    msg,
                );
            }
        };
        let target_name: String = truncate_cu_field(app.name.as_str());
        let res: Result<(usize, Vec<ComputerUseNodeInfo>), String> = map_xa11y_result(
            CU_ERR_CTX_FIND_ELEMENTS,
            app.locator(trimmed_sel)
                .elements()
                .map(|els: Vec<Element>| {
                    let total: usize = els.len();
                    let nodes: Vec<ComputerUseNodeInfo> = els
                        .iter()
                        .take(clamped_limit)
                        .map(|el: &Element| summarize_xa11y_element(0, el))
                        .collect();
                    (total, nodes)
                }),
        );
        finalize_find_result(backend, target_name, trimmed_sel, clamped_limit, res)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _: (Option<u32>, usize) = (pid, limit);
        computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Executes a native OS accessibility action on the element matched by `selector`.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name.
/// - `Option<u32>` - Optional process ID override.
/// - `&str` - CSS-like accessibility selector.
/// - `ComputerUseActionKind` - Native accessibility action verb.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
/// - `PermissionMode` - Active host permission policy (`PlanReadOnly` blocks mutations).
///
/// # Returns
///
/// - `ComputerUseReport` - Execution verdict and summary.
#[must_use]
pub(crate) fn execute_accessibility_action(
    app_name: Option<&str>,
    pid: Option<u32>,
    selector: &str,
    action: ComputerUseActionKind,
    value: Option<&str>,
    permission_mode: PermissionMode,
) -> ComputerUseReport {
    execute_accessibility_action_checked(
        app_name,
        pid,
        selector,
        action,
        value,
        permission_mode,
        false,
    )
}

/// Executes a native OS accessibility action with optional explicit confirmation for 3-boundary safety escalations.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name.
/// - `Option<u32>` - Optional process ID override.
/// - `&str` - CSS-like accessibility selector.
/// - `ComputerUseActionKind` - Native accessibility action verb.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
/// - `PermissionMode` - Active host permission policy (`PlanReadOnly` blocks mutations).
/// - `bool` - Whether explicit user confirmation was supplied for a safety boundary escalation.
///
/// # Returns
///
/// - `ComputerUseReport` - Execution verdict, escalation payload, or diagnostic summary.
#[must_use]
pub(crate) fn execute_accessibility_action_checked(
    app_name: Option<&str>,
    pid: Option<u32>,
    selector: &str,
    action: ComputerUseActionKind,
    value: Option<&str>,
    permission_mode: PermissionMode,
    confirmed: bool,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    if permission_mode == PermissionMode::PlanReadOnly {
        return computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_READ_ONLY_MODE.to_string(),
        );
    }
    let trimmed_sel: &str = selector.trim();
    if trimmed_sel.is_empty() {
        return computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_EMPTY_SELECTOR.to_string(),
        );
    }
    if !confirmed
        && !permission_mode.is_yolo()
        && let Some(escalation) = classify_cu_safety_boundary(trimmed_sel, action, None)
    {
        return computer_use_escalation_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            escalation,
        );
    }
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let app: xa11y::App = match resolve_target_app(app_name, pid) {
            Ok(found) => found,
            Err(msg) => {
                return computer_use_error_report(
                    backend,
                    app_name.unwrap_or_default().to_string(),
                    msg,
                );
            }
        };
        let target_name: String = truncate_cu_field(app.name.as_str());
        let locator: Locator = app.locator(trimmed_sel);
        let outcome: Result<(), String> = dispatch_computer_use_action_with(
            action,
            value,
            |kind: ComputerUseActionKind, txt: Option<&str>| {
                map_xa11y_result(
                    CU_ERR_CTX_ACTION,
                    dispatch_xa11y_locator_action(&locator, kind, txt),
                )
            },
        );
        format_action_report(backend, target_name, trimmed_sel, action, outcome)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _: (Option<u32>, ComputerUseActionKind, Option<&str>) = (pid, action, value);
        computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Dispatches a [`ComputerUseActionKind`] through a caller-supplied operation handler.
///
/// # Arguments
///
/// - `ComputerUseActionKind` - Action verb to invoke.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
/// - `F` - Callback receiving `(canonical_verb, optional_text)`.
///
/// # Returns
///
/// - `Result<(), String>` - Handler execution outcome.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) fn dispatch_computer_use_action_with<F>(
    action: ComputerUseActionKind,
    value: Option<&str>,
    mut exec: F,
) -> Result<(), String>
where
    F: FnMut(ComputerUseActionKind, Option<&str>) -> Result<(), String>,
{
    let text_arg: Option<&str> = match action {
        ComputerUseActionKind::SetValue | ComputerUseActionKind::TypeText => {
            Some(value.unwrap_or_default())
        }
        _ => None,
    };
    exec(action, text_arg)
}

/// Dispatches a [`ComputerUseActionKind`] against a live `xa11y::Locator`.
///
/// # Arguments
///
/// - `&Locator` - Target accessibility element locator.
/// - `ComputerUseActionKind` - Action verb to invoke.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
///
/// # Returns
///
/// - `Result<(), xa11y::Error>` - Native OS accessibility invocation result.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn dispatch_xa11y_locator_action(
    locator: &Locator,
    action: ComputerUseActionKind,
    value: Option<&str>,
) -> Result<(), xa11y::Error> {
    let text_val: &str = value.unwrap_or_default();
    match action {
        ComputerUseActionKind::Press => locator.press(),
        ComputerUseActionKind::Focus => locator.focus(),
        ComputerUseActionKind::Blur => locator.blur(),
        ComputerUseActionKind::Toggle => locator.toggle(),
        ComputerUseActionKind::Select => locator.select(),
        ComputerUseActionKind::Expand => locator.expand(),
        ComputerUseActionKind::Collapse => locator.collapse(),
        ComputerUseActionKind::ShowMenu => locator.show_menu(),
        ComputerUseActionKind::Increment => locator.increment(),
        ComputerUseActionKind::Decrement => locator.decrement(),
        ComputerUseActionKind::ScrollIntoView => locator.scroll_into_view(),
        ComputerUseActionKind::Activate => locator.activate(),
        ComputerUseActionKind::SetValue => locator.set_value(text_val),
        ComputerUseActionKind::TypeText => locator.type_text(text_val),
    }
}

/// Renders a [`ComputerUseReport`] into structured native [`DynamicUiBlock`] cards for the workbench and chat.
///
/// # Arguments
///
/// - `&ComputerUseReport` - Completed accessibility report.
///
/// # Returns
///
/// - `Vec<DynamicUiBlock>` - MetricGrid, DataTable (when rows exist), and Callout summary.
#[must_use]
pub(crate) fn build_computer_use_blocks(report: &ComputerUseReport) -> Vec<DynamicUiBlock> {
    let mut blocks: Vec<DynamicUiBlock> = Vec::new();
    let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
        title: CU_METRIC_TITLE.to_string(),
        items: vec![
            DynamicMetricItem::new(
                CU_LABEL_BACKEND.to_string(),
                report.get_backend().clone(),
                CU_DELTA_LIVE.to_string(),
                DynamicTone::Primary,
            ),
            DynamicMetricItem::new(
                CU_LABEL_MODE.to_string(),
                CU_VALUE_NO_SCREENSHOT.to_string(),
                CU_DELTA_NATIVE_TREE.to_string(),
                DynamicTone::Success,
            ),
            DynamicMetricItem::new(
                CU_LABEL_APPS.to_string(),
                report.get_apps().len().to_string(),
                CU_DELTA_LIVE.to_string(),
                DynamicTone::Neutral,
            ),
            DynamicMetricItem::new(
                CU_LABEL_NODES.to_string(),
                report.get_nodes().len().to_string(),
                CU_DELTA_BOUNDED.to_string(),
                DynamicTone::Neutral,
            ),
        ],
    };
    blocks.push(metrics);
    if !report.get_apps().is_empty() {
        let rows: Vec<Vec<String>> = report
            .get_apps()
            .iter()
            .map(|app: &ComputerUseAppInfo| {
                let pid_str: String = app
                    .get_pid()
                    .map(|p: u32| p.to_string())
                    .unwrap_or_else(|| CU_DASH.to_string());
                vec![
                    app.get_name().clone(),
                    pid_str,
                    app.get_window_count().to_string(),
                ]
            })
            .collect();
        blocks.push(DynamicUiBlock::DataTable {
            title: CU_TABLE_APPS_TITLE.to_string(),
            columns: vec![
                CU_COL_APP.to_string(),
                CU_COL_PID.to_string(),
                CU_COL_WINDOWS.to_string(),
            ],
            rows,
        });
    } else if !report.get_nodes().is_empty() {
        let rows: Vec<Vec<String>> = report
            .get_nodes()
            .iter()
            .map(|node: &ComputerUseNodeInfo| {
                let val_or_act: String = if !node.get_value().is_empty() {
                    node.get_value().clone()
                } else if !node.get_actions().is_empty() {
                    node.get_actions().join(CU_ACTION_JOIN_SEP)
                } else {
                    CU_DASH.to_string()
                };
                vec![
                    node.get_depth().to_string(),
                    node.get_role().clone(),
                    node.get_name().clone(),
                    val_or_act,
                ]
            })
            .collect();
        blocks.push(DynamicUiBlock::DataTable {
            title: CU_TABLE_NODES_TITLE.to_string(),
            columns: vec![
                CU_COL_DEPTH.to_string(),
                CU_COL_ROLE.to_string(),
                CU_COL_NAME.to_string(),
                CU_COL_VALUE.to_string(),
            ],
            rows,
        });
    }
    let tone: DynamicTone = if report.get_ok() {
        DynamicTone::Success
    } else {
        DynamicTone::Warning
    };
    blocks.push(DynamicUiBlock::Callout {
        title: CU_CALLOUT_TITLE.to_string(),
        description: report.get_summary().clone(),
        tone,
    });
    blocks
}

/// Formats a typed [`xa11y::Error`] into an actionable diagnostic, distinguishing macOS Screen Recording from Accessibility trust and disabled app bridges.
///
/// # Arguments
///
/// - `&str` - Context prefix describing the accessibility operation.
/// - `&xa11y::Error` - Typed error returned by `xa11y`.
///
/// # Returns
///
/// - `String` - Actionable diagnostic message.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_xa11y_error(context: &str, err: &xa11y::Error) -> String {
    match err {
        xa11y::Error::PermissionDenied { instructions } => {
            let trimmed: &str = instructions.trim();
            #[cfg(target_os = "macos")]
            {
                let lower: String = trimmed.to_ascii_lowercase();
                if lower.contains(CU_ERR_MARKER_SCREEN_REC)
                    || lower.contains(CU_ERR_MARKER_SCREEN_AUDIO)
                {
                    return format!(
                        "{context}: Permission denied: {trimmed} {CU_MACOS_SCREEN_REC_RESTART_TIP}"
                    );
                }
                format!("{context}: Permission denied: {trimmed} {CU_MACOS_STALE_GRANT_TIP}")
            }
            #[cfg(not(target_os = "macos"))]
            {
                format!("{context}: Permission denied: {trimmed}")
            }
        }
        xa11y::Error::AccessibilityNotEnabled { app, instructions } => {
            format!(
                "{context}: Accessibility tree is disabled for `{app}` (enable `AXManualAccessibility` or the app's accessibility bridge). {instructions}"
            )
        }
        other => format!("{context}: {other}"),
    }
}

/// Normalizes OS accessibility lookup results via [`format_xa11y_error`].
///
/// # Arguments
///
/// - `&str` - Context prefix describing the lookup operation.
/// - `Result<T, xa11y::Error>` - Raw accessibility lookup result returned by `xa11y`.
///
/// # Returns
///
/// - `Result<T, String>` - Unwrapped accessibility handle or actionable diagnostic message.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn map_xa11y_result<T>(context: &str, res: Result<T, xa11y::Error>) -> Result<T, String> {
    res.map_err(|err: xa11y::Error| format_xa11y_error(context, &err))
}

/// Resolves the target desktop application by PID, exact or fuzzy name, or current foreground focus.
///
/// # Arguments
///
/// - `Option<&str>` - Optional desktop application name (exact, case-insensitive, or substring).
/// - `Option<u32>` - Optional operating system process identifier.
///
/// # Returns
///
/// - `Result<xa11y::App, String>` - Matched accessible application handle or diagnostic message.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn resolve_target_app(app_name: Option<&str>, pid: Option<u32>) -> Result<xa11y::App, String> {
    let lookup_timeout: Duration = Duration::from_millis(250);
    if let Some(target_pid) = pid {
        return map_xa11y_result(
            &format!("Could not resolve app pid={target_pid}"),
            xa11y::App::by_pid(target_pid, lookup_timeout),
        );
    }
    if let Some(raw_name) = app_name {
        let trimmed: &str = raw_name.trim();
        if !trimmed.is_empty() {
            let ctx: String = format!("Could not resolve app `{trimmed}`");
            let try_exact: bool = !trimmed.contains('"');
            if try_exact {
                match xa11y::App::by_name(trimmed, lookup_timeout) {
                    Ok(found) => return Ok(found),
                    Err(xa11y::Error::SelectorNotMatched { .. }) => {}
                    Err(other) => return Err(format_xa11y_error(&ctx, &other)),
                }
            }
            let apps: Vec<xa11y::App> = map_xa11y_result(&ctx, xa11y::App::list())?;
            let names: Vec<String> = apps
                .iter()
                .map(|item: &xa11y::App| item.name.clone())
                .collect();
            if let Some(idx) = select_app_name_match(&names, trimmed)
                && let Some(found) = apps.into_iter().nth(idx)
            {
                return Ok(found);
            }
            let available: String = names
                .iter()
                .take(CU_MAX_SUGGESTED_APPS)
                .map(String::as_str)
                .collect::<Vec<&str>>()
                .join(CU_ACTION_JOIN_SEP);
            return Err(format!(
                "{ctx}: application not found. Accessible apps: [{available}]"
            ));
        }
    }
    map_xa11y_result(
        CU_ERR_CTX_FOREGROUND,
        xa11y::App::foreground(Duration::ZERO),
    )
}

/// Converts a live `xa11y::Element` into a bounded, serializable [`ComputerUseNodeInfo`].
///
/// # Arguments
///
/// - `usize` - Depth of the element relative to the inspected application root.
/// - `&Element` - Live accessibility element reference.
///
/// # Returns
///
/// - `ComputerUseNodeInfo` - Sanitized node metadata summary.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn summarize_xa11y_element(depth: usize, el: &Element) -> ComputerUseNodeInfo {
    let states_raw: String = format!("{:?}", el.states);
    summarize_element_fields(
        depth,
        el.role.to_snake_case().to_string(),
        (el.name.as_deref(), el.description.as_deref()),
        (el.value.as_deref(), el.placeholder.as_deref()),
        el.actions.as_slice(),
        states_raw.as_str(),
    )
}

/// Trims and bounds free-text accessibility fields to [`MAX_CU_FIELD_CHARS`] characters.
///
/// # Arguments
///
/// - `&str` - Raw field text read from the OS accessibility API.
///
/// # Returns
///
/// - `String` - Bounded field string with trailing ellipsis when truncated.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) fn truncate_cu_field(input: &str) -> String {
    let trimmed: &str = input.trim();
    if trimmed.chars().count() <= MAX_CU_FIELD_CHARS {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(MAX_CU_FIELD_CHARS).collect();
    out.push_str(CU_ELLIPSIS);
    out
}

/// Sanitizes an inline string for single-line compact accessibility tree rendering.
///
/// # Arguments
///
/// - `&str` - Raw node text.
///
/// # Returns
///
/// - `String` - Single-line text with newlines normalized to spaces and double quotes softened.
#[must_use]
pub(crate) fn escape_cu_inline(input: &str) -> String {
    input.replace(['\r', '\n'], " ").replace('"', "'")
}

/// Trims, collapses newlines, and bounds an accessibility value to [`MAX_CU_COMPACT_VALUE_CHARS`].
///
/// # Arguments
///
/// - `&str` - Raw element value string.
///
/// # Returns
///
/// - `String` - Bounded single-line value with trailing ellipsis when truncated.
#[must_use]
pub(crate) fn truncate_cu_compact_value(input: &str) -> String {
    let cleaned: String = escape_cu_inline(input.trim());
    if cleaned.chars().count() <= MAX_CU_COMPACT_VALUE_CHARS {
        return cleaned;
    }
    let mut out: String = cleaned.chars().take(MAX_CU_COMPACT_VALUE_CHARS).collect();
    out.push_str(CU_ELLIPSIS);
    out
}

/// Extracts only decision-relevant accessibility state tokens from raw state strings.
///
/// # Arguments
///
/// - `&[String]` - Raw accessibility state labels or debug-formatted state sets.
///
/// # Returns
///
/// - `Vec<String>` - Deterministically ordered decision-relevant state names.
#[must_use]
pub(crate) fn filter_cu_decision_states(states: &[String]) -> Vec<String> {
    let joined: String = states.join(" ").to_ascii_lowercase();
    let mut kept: Vec<String> = Vec::new();
    for token in CU_COMPACT_DECISION_STATES.iter() {
        if joined.contains(*token) {
            kept.push((*token).to_string());
        }
    }
    kept
}

/// Finds the first matching keyword from `keywords` inside a lowercase haystack string.
///
/// # Arguments
///
/// - `&str` - Lowercase search text.
/// - `&[&str]` - Candidate lowercase keyword list.
///
/// # Returns
///
/// - `Option<&'static str>` - First matching keyword when found.
fn find_cu_boundary_keyword(haystack: &str, keywords: &[&'static str]) -> Option<&'static str> {
    for kw in keywords.iter() {
        if haystack.contains(*kw) {
            return Some(*kw);
        }
    }
    None
}

/// Classifies whether an accessibility action crosses an authentication, payment, or irreversible boundary.
///
/// # Arguments
///
/// - `&str` - Target CSS-like selector or reference string.
/// - `ComputerUseActionKind` - Requested accessibility action verb.
/// - `Option<&ComputerUseNodeInfo>` - Optional resolved accessibility node metadata.
///
/// # Returns
///
/// - `Option<ComputerUseEscalation>` - Structured escalation when explicit confirmation is required.
#[must_use]
pub(crate) fn classify_cu_safety_boundary(
    selector: &str,
    action: ComputerUseActionKind,
    target_node: Option<&ComputerUseNodeInfo>,
) -> Option<ComputerUseEscalation> {
    let is_non_mutating: bool = matches!(
        action,
        ComputerUseActionKind::Focus
            | ComputerUseActionKind::Blur
            | ComputerUseActionKind::ScrollIntoView
            | ComputerUseActionKind::Expand
            | ComputerUseActionKind::Collapse
            | ComputerUseActionKind::ShowMenu
            | ComputerUseActionKind::Activate
    );
    if is_non_mutating {
        return None;
    }
    let mut haystack: String = selector.to_ascii_lowercase();
    if let Some(node) = target_node {
        haystack.push(' ');
        haystack.push_str(&node.get_role().to_ascii_lowercase());
        haystack.push(' ');
        haystack.push_str(&node.get_name().to_ascii_lowercase());
        haystack.push(' ');
        haystack.push_str(&node.get_states().join(" ").to_ascii_lowercase());
    }
    if let Some(kw) = find_cu_boundary_keyword(&haystack, CU_BOUNDARY_AUTH_KEYWORDS) {
        return Some(ComputerUseEscalation::new(
            ComputerUseSafetyBoundary::Authentication,
            CU_STATUS_REQUIRES_CONFIRMATION.to_string(),
            kw.to_string(),
            selector.to_string(),
            action.as_str().to_string(),
            CU_BOUNDARY_REASON_AUTH.to_string(),
        ));
    }
    if let Some(kw) = find_cu_boundary_keyword(&haystack, CU_BOUNDARY_PAYMENT_KEYWORDS) {
        return Some(ComputerUseEscalation::new(
            ComputerUseSafetyBoundary::Payment,
            CU_STATUS_REQUIRES_CONFIRMATION.to_string(),
            kw.to_string(),
            selector.to_string(),
            action.as_str().to_string(),
            CU_BOUNDARY_REASON_PAYMENT.to_string(),
        ));
    }
    let is_commit_verb: bool = matches!(
        action,
        ComputerUseActionKind::Press
            | ComputerUseActionKind::Toggle
            | ComputerUseActionKind::Select
    );
    if is_commit_verb
        && let Some(kw) = find_cu_boundary_keyword(&haystack, CU_BOUNDARY_IRREVERSIBLE_KEYWORDS)
    {
        return Some(ComputerUseEscalation::new(
            ComputerUseSafetyBoundary::IrreversibleAction,
            CU_STATUS_REQUIRES_CONFIRMATION.to_string(),
            kw.to_string(),
            selector.to_string(),
            action.as_str().to_string(),
            CU_BOUNDARY_REASON_IRREVERSIBLE.to_string(),
        ));
    }
    None
}

/// Builds a [`ComputerUseReport`] representing a paused 3-boundary safety escalation.
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Target application name.
/// - `ComputerUseEscalation` - Structured escalation payload.
///
/// # Returns
///
/// - `ComputerUseReport` - Escalation report with `ok = false` and `requires_confirmation = true`.
#[must_use]
pub(crate) fn computer_use_escalation_report(
    backend: String,
    target_app: String,
    escalation: ComputerUseEscalation,
) -> ComputerUseReport {
    let summary: String = escalation.get_reason().clone();
    let mut report: ComputerUseReport = computer_use_error_report(backend, target_app, summary);
    let _: &mut ComputerUseReport = report
        .set_requires_confirmation(true)
        .set_escalation(Some(escalation));
    report
}

/// Bounds-clamps a requested zoom crop rectangle and integer scale against `(frame_width, frame_height)`.
///
/// # Arguments
///
/// - `(u32, u32, u32, u32)` - Requested `(x, y, width, height)` rectangle (`0` width/height takes remaining extent).
/// - `(u32, u32)` - Total source `(frame_width, frame_height)` in pixels.
/// - `u32` - Requested integer magnification factor (`1..=4`).
///
/// # Returns
///
/// - `Option<ComputerUseZoomBounds>` - Clamped zoom bounds, or `None` when either frame dimension is zero.
#[must_use]
pub(crate) fn clamp_cu_zoom_bounds(
    rect: (u32, u32, u32, u32),
    frame: (u32, u32),
    requested_scale: u32,
) -> Option<ComputerUseZoomBounds> {
    let (req_x, req_y, req_w, req_h): (u32, u32, u32, u32) = rect;
    let (frame_w, frame_h): (u32, u32) = frame;
    if frame_w == 0 || frame_h == 0 {
        return None;
    }
    let clamped_x: u32 = req_x.min(frame_w - 1);
    let clamped_y: u32 = req_y.min(frame_h - 1);
    let avail_w: u32 = frame_w - clamped_x;
    let avail_h: u32 = frame_h - clamped_y;
    let clamped_w: u32 = if req_w == 0 {
        avail_w
    } else {
        req_w.min(avail_w)
    };
    let clamped_h: u32 = if req_h == 0 {
        avail_h
    } else {
        req_h.min(avail_h)
    };
    let mut scale: u32 = requested_scale.clamp(CU_ZOOM_MIN_SCALE, CU_ZOOM_MAX_SCALE);
    while scale > CU_ZOOM_MIN_SCALE
        && (clamped_w.saturating_mul(scale) > CU_ZOOM_MAX_EDGE_PX
            || clamped_h.saturating_mul(scale) > CU_ZOOM_MAX_EDGE_PX)
    {
        scale -= 1;
    }
    let out_w: u32 = clamped_w.saturating_mul(scale);
    let out_h: u32 = clamped_h.saturating_mul(scale);
    let mut bounds: ComputerUseZoomBounds = ComputerUseZoomBounds::new(
        clamped_x, clamped_y, clamped_w, clamped_h, out_w, out_h, scale,
    );
    let _: &mut ComputerUseZoomBounds = bounds.set_frame_width(frame_w).set_frame_height(frame_h);
    Some(bounds)
}

/// Reads an optional boolean field from a parsed JSON arguments object.
///
/// # Arguments
///
/// - `&Value` - Parsed JSON object.
/// - `&str` - Field key name.
///
/// # Returns
///
/// - `bool` - Field value when present as a JSON boolean, otherwise `false`.
#[must_use]
pub(crate) fn json_value_bool(root: &Value, key: &str) -> bool {
    root.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Reads an optional non-negative `u32` field from a parsed JSON object using saturating conversion.
///
/// # Arguments
///
/// - `&Value` - Parsed JSON object.
/// - `&str` - Field key name.
///
/// # Returns
///
/// - `u32` - Field value saturated to `u32::MAX`, or `0` when absent.
#[must_use]
pub(crate) fn json_value_u32(root: &Value, key: &str) -> u32 {
    root.get(key)
        .and_then(Value::as_u64)
        .map(|v: u64| v.min(u64::from(u32::MAX)) as u32)
        .unwrap_or(0)
}

/// Parses `computer_use_batch` JSON arguments into ordered [`ComputerUseBatchStep`] entries and capture limits.
///
/// # Arguments
///
/// - `&str` - Raw JSON tool arguments string.
///
/// # Returns
///
/// - `Result<ParsedComputerUseBatchArgs, String>` - Parsed batch inputs or validation error.
pub(crate) fn parse_cu_batch_args(args_json: &str) -> Result<ParsedComputerUseBatchArgs, String> {
    let root: Value =
        from_str::<Value>(args_json).map_err(|_| CU_ERR_INVALID_ARGS_JSON.to_string())?;
    let Some(raw_steps) = root.get(CU_JSON_KEY_STEPS).and_then(Value::as_array) else {
        return Err(CU_ERR_MISSING_STEPS.to_string());
    };
    let mut steps: Vec<ComputerUseBatchStep> = Vec::with_capacity(raw_steps.len());
    for (idx, item) in raw_steps.iter().enumerate() {
        let Some(action_raw) = item.get(CU_JSON_KEY_ACTION).and_then(Value::as_str) else {
            return Err(format!(
                "Step {idx} is missing `{CU_JSON_KEY_ACTION}` argument."
            ));
        };
        let Some(action_kind) = parse_computer_use_action(action_raw) else {
            return Err(format!(
                "Step {idx} has unsupported accessibility action `{action_raw}`."
            ));
        };
        let selector: String = item
            .get(CU_JSON_KEY_SELECTOR)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let ref_id: String = item
            .get(CU_JSON_KEY_REF)
            .or_else(|| item.get(CU_JSON_KEY_REF_ID))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let value_opt: Option<String> = item
            .get(CU_JSON_KEY_VALUE)
            .and_then(Value::as_str)
            .map(str::to_string);
        let wait_ms: u64 = item
            .get(CU_JSON_KEY_WAIT_MS)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let confirmed: bool = json_value_bool(item, CU_JSON_KEY_CONFIRMED);
        let mut step: ComputerUseBatchStep =
            ComputerUseBatchStep::new(selector, ref_id, action_kind);
        let _: &mut ComputerUseBatchStep = step
            .set_value(value_opt)
            .set_wait_ms(wait_ms)
            .set_confirmed(confirmed);
        steps.push(step);
    }
    let app_opt: Option<String> = root
        .get(CU_JSON_KEY_APP_NAME)
        .and_then(Value::as_str)
        .map(str::to_string);
    let pid_opt: Option<u32> = root
        .get(CU_JSON_KEY_PID)
        .and_then(Value::as_u64)
        .map(|v: u64| v.min(u64::from(u32::MAX)) as u32);
    let max_depth: usize = root
        .get(CU_JSON_KEY_MAX_DEPTH)
        .and_then(Value::as_u64)
        .map(|v: u64| v as usize)
        .unwrap_or(DEFAULT_CU_MAX_DEPTH);
    let max_nodes: usize = root
        .get(CU_JSON_KEY_MAX_NODES)
        .and_then(Value::as_u64)
        .map(|v: u64| v as usize)
        .unwrap_or(DEFAULT_CU_MAX_NODES);
    Ok((steps, app_opt, pid_opt, max_depth, max_nodes))
}
