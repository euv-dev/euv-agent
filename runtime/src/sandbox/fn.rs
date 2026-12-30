use super::*;

/// Returns the current Unix epoch timestamp in milliseconds across native and WebAssembly targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch timestamp in milliseconds.
#[must_use]
pub(crate) fn sandbox_now_ms() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|dur: Duration| dur.as_millis() as u64)
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        current_runtime_epoch_ms()
    }
}

/// Returns whether OS-enforced sandbox isolation is required by default on the current host platform (`true` on macOS and Linux).
///
/// # Returns
///
/// - `bool` - `true` on desktop platforms with native OS sandbox wrappers (`macos`, `linux`).
#[must_use]
pub(crate) fn default_require_os_isolation() -> bool {
    SB_DEFAULT_REQUIRE_OS_ISOLATION
}

/// Generates a collision-resistant per-process token combining PID, epoch nanoseconds, and a monotonic atomic sequence number.
///
/// # Returns
///
/// - `String` - Unique ASCII token safe for temporary directory and staging file names.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn next_unique_temp_token() -> String {
    let pid: u32 = process::id();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|dur: Duration| dur.as_nanos())
        .unwrap_or(0);
    let seq: u64 = SB_UNIQUE_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{pid}-{stamp}-{seq}")
}

/// Creates a private, owner-only temporary directory for a single sandboxed command execution.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Canonicalized private temporary directory path or creation error.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) fn create_private_sandbox_temp_dir() -> Result<PathBuf, String> {
    let candidate: PathBuf =
        env::temp_dir().join(format!("{SB_TEMP_DIR_PREFIX}-{}", next_unique_temp_token()));
    fs::create_dir(&candidate)
        .map_err(|err: io::Error| format!("{SB_ERR_TEMP_DIR_CREATE}: {err}"))?;
    let perms: fs::Permissions = PermissionsExt::from_mode(0o700);
    if let Err(err) = fs::set_permissions(&candidate, perms) {
        let _: Result<(), io::Error> = fs::remove_dir_all(&candidate);
        return Err(format!("{SB_ERR_TEMP_DIR_CREATE}: {err}"));
    }
    Ok(fs::canonicalize(&candidate).unwrap_or(candidate))
}

/// Strips Windows verbatim path prefixes (`\\?\` and `\\?\UNC\`) so prefix containment comparisons remain consistent.
///
/// # Arguments
///
/// - `&Path` - Candidate path.
///
/// # Returns
///
/// - `PathBuf` - Path without a Windows verbatim prefix.
#[must_use]
fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    if let Some(rest) = text.strip_prefix(SB_WIN_VERBATIM_UNC_PREFIX) {
        return PathBuf::from(format!("\\\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(SB_WIN_VERBATIM_PREFIX) {
        return PathBuf::from(rest);
    }
    path.to_path_buf()
}

/// Compares two path components using platform case semantics (case-insensitive on macOS and Windows, exact elsewhere).
///
/// # Arguments
///
/// - `&Component<'_>` - Left path component.
/// - `&Component<'_>` - Right path component.
///
/// # Returns
///
/// - `bool` - `true` when the components match under platform rules.
#[must_use]
fn path_component_eq_normalized(left: &Component<'_>, right: &Component<'_>) -> bool {
    if SB_CASE_INSENSITIVE_PATHS
        && let (Some(l_str), Some(r_str)) = (left.as_os_str().to_str(), right.as_os_str().to_str())
    {
        return l_str.to_lowercase() == r_str.to_lowercase();
    }
    left == right
}

/// Checks whether `target` is equal to or nested inside `root` using component-aware, platform-case-normalized matching.
///
/// # Arguments
///
/// - `&Path` - Canonicalized target path.
/// - `&Path` - Canonicalized ancestor root path.
///
/// # Returns
///
/// - `bool` - `true` when every component of `root` matches the corresponding leading component of `target`.
#[must_use]
pub(crate) fn path_starts_with_normalized(target: &Path, root: &Path) -> bool {
    let mut target_iter: Components<'_> = target.components();
    for root_comp in root.components() {
        let Some(target_comp) = target_iter.next() else {
            return false;
        };
        if !path_component_eq_normalized(&target_comp, &root_comp) {
            return false;
        }
    }
    true
}

/// Checks whether two canonicalized paths denote the same location using platform-case-normalized component comparison.
///
/// # Arguments
///
/// - `&Path` - First canonicalized path.
/// - `&Path` - Second canonicalized path.
///
/// # Returns
///
/// - `bool` - `true` when both paths have identical component counts and matching components.
#[must_use]
pub(crate) fn paths_equal_normalized(left: &Path, right: &Path) -> bool {
    let mut l_iter: Components<'_> = left.components();
    let mut r_iter: Components<'_> = right.components();
    loop {
        match (l_iter.next(), r_iter.next()) {
            (Some(lc), Some(rc)) => {
                if !path_component_eq_normalized(&lc, &rc) {
                    return false;
                }
            }
            (None, None) => return true,
            _ => return false,
        }
    }
}

/// Rejects writing through an existing hard-linked file (`nlink > 1` on Unix) so confined writes cannot mutate an outside alias.
///
/// # Arguments
///
/// - `&Path` - Resolved destination path about to be overwritten or mutated.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when the file does not exist or has link count `<= 1`, or an error when hard-linked.
pub(crate) fn reject_hardlink_on_write(path: &Path) -> Result<(), String> {
    #[cfg(all(not(target_arch = "wasm32"), unix))]
    {
        if let Ok(meta) = fs::symlink_metadata(path)
            && meta.file_type().is_file()
            && MetadataExt::nlink(&meta) > 1
        {
            return Err(SB_ERR_HARDLINK.to_string());
        }
    }
    #[cfg(not(all(not(target_arch = "wasm32"), unix)))]
    let _: &Path = path;
    Ok(())
}

/// Checks whether a directory entry (resolving any symlink) remains inside `canon_root`.
///
/// # Arguments
///
/// - `&Path` - Canonicalized workspace root directory.
/// - `&Path` - Candidate directory entry path visited during traversal.
///
/// # Returns
///
/// - `bool` - `true` when the entry is a non-symlink child or resolves strictly inside `canon_root`.
#[must_use]
pub(crate) fn is_path_within_canon_root(canon_root: &Path, candidate: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(candidate) else {
        return false;
    };
    if !meta.file_type().is_symlink() {
        return true;
    }
    match canonicalize_with_leaf(canon_root, candidate) {
        Ok(resolved) => path_starts_with_normalized(&resolved, canon_root),
        Err(_) => false,
    }
}

/// Returns the normalized platform name matching compile-time target configuration.
///
/// # Returns
///
/// - `&'static str` - Normalized target platform identifier.
#[must_use]
pub(crate) fn current_platform_name() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        SB_PLAT_WASM32
    } else if cfg!(target_os = "macos") {
        SB_PLAT_MACOS
    } else if cfg!(target_os = "linux") {
        SB_PLAT_LINUX
    } else if cfg!(target_os = "windows") {
        SB_PLAT_WINDOWS
    } else if cfg!(target_os = "android") {
        SB_PLAT_ANDROID
    } else if cfg!(target_os = "ios") {
        SB_PLAT_IOS
    } else {
        SB_BACK_UNSUPPORTED
    }
}

/// Probes the local filesystem for a Linux executable in `PATH` or standard system directories.
///
/// # Arguments
///
/// - `&str` - Binary filename to locate.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching existing file path when found.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
#[must_use]
pub(crate) fn find_linux_binary(name: &str) -> Option<PathBuf> {
    if let Ok(path_env) = env::var(SB_ENV_PATH) {
        for dir in env::split_paths(&path_env) {
            let candidate: PathBuf = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    for dir in SB_LINUX_SEARCH_DIRS {
        let candidate: PathBuf = Path::new(dir).join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Checks whether a path contains an embedded NUL byte.
///
/// # Arguments
///
/// - `&Path` - Path to inspect.
///
/// # Returns
///
/// - `bool` - `true` when any encoded byte is `0`.
#[must_use]
pub(crate) fn path_has_nul(path: &Path) -> bool {
    path.as_os_str().as_encoded_bytes().contains(&SB_NUL_BYTE)
}

/// Resolves the current user's home directory from standard environment variables.
///
/// # Returns
///
/// - `Option<PathBuf>` - Non-empty home directory path when available.
#[must_use]
pub(crate) fn resolve_home_dir() -> Option<PathBuf> {
    let raw: Option<String> = env::var(SB_ENV_HOME)
        .ok()
        .filter(|v: &String| !v.trim().is_empty())
        .or_else(|| {
            env::var(SB_ENV_USERPROFILE)
                .ok()
                .filter(|v: &String| !v.trim().is_empty())
        });
    raw.map(PathBuf::from)
}

/// Converts a [`Path`] into an owned sequence of [`PathToken`] segments, dropping `.` entries.
///
/// # Arguments
///
/// - `&Path` - Path to split into tokens.
///
/// # Returns
///
/// - `Vec<PathToken>` - Ordered owned tokens.
#[must_use]
fn tokenize_path(path: &Path) -> Vec<PathToken> {
    let mut tokens: Vec<PathToken> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(pref) => {
                tokens.push(PathToken::Prefix(PathBuf::from(pref.as_os_str())))
            }
            Component::RootDir => tokens.push(PathToken::Root(PathBuf::from(comp.as_os_str()))),
            Component::CurDir => {}
            Component::ParentDir => tokens.push(PathToken::Parent),
            Component::Normal(seg) => tokens.push(PathToken::Normal(PathBuf::from(seg))),
        }
    }
    tokens
}

/// Expands a leading `~` or `~/` prefix using [`resolve_home_dir`].
///
/// # Arguments
///
/// - `&Path` - Candidate path.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Expanded path or error if the home directory is unavailable.
fn expand_tilde(raw: &Path) -> Result<PathBuf, String> {
    let Some(text) = raw.to_str() else {
        return Ok(raw.to_path_buf());
    };
    if text == "~" {
        return resolve_home_dir().ok_or_else(|| SB_ERR_NO_HOME.to_string());
    }
    if let Some(rest) = text.strip_prefix("~/").or_else(|| text.strip_prefix("~\\")) {
        let home: PathBuf = resolve_home_dir().ok_or_else(|| SB_ERR_NO_HOME.to_string())?;
        return Ok(home.join(rest));
    }
    Ok(raw.to_path_buf())
}

/// Resolves `raw` relative to `base` while expanding symlinks, resolving nonexistent leaves, and rejecting NUL bytes or symlink loops.
///
/// # Arguments
///
/// - `&Path` - Base directory for relative inputs.
/// - `&Path` - Target path to canonicalize.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Canonicalized path or validation error.
pub(crate) fn canonicalize_with_leaf(base: &Path, raw: &Path) -> Result<PathBuf, String> {
    if path_has_nul(base) || path_has_nul(raw) {
        return Err(SB_ERR_NUL_BYTE.to_string());
    }
    let expanded: PathBuf = strip_windows_verbatim_prefix(&expand_tilde(raw)?);
    let expanded_base: PathBuf = strip_windows_verbatim_prefix(&expand_tilde(base)?);
    let mut joined: PathBuf = if expanded.as_os_str().is_empty() {
        expanded_base
    } else if expanded.is_absolute() {
        expanded
    } else {
        expanded_base.join(expanded)
    };
    if !joined.is_absolute()
        && let Ok(cwd) = env::current_dir()
    {
        joined = cwd.join(joined);
    }
    let mut queue: VecDeque<PathToken> = VecDeque::from(tokenize_path(&joined));
    let mut resolved: PathBuf = PathBuf::new();
    let mut has_root: bool = false;
    let mut normal_depth: usize = 0;
    let mut symlink_hops: usize = 0;
    while let Some(token) = queue.pop_front() {
        match token {
            PathToken::Prefix(pref) => resolved.push(pref),
            PathToken::Root(root) => {
                resolved.push(root);
                has_root = true;
            }
            PathToken::Parent => {
                if normal_depth > 0 {
                    let _: bool = resolved.pop();
                    normal_depth -= 1;
                } else if !has_root {
                    return Err(SB_ERR_ESCAPES_ROOT.to_string());
                }
            }
            PathToken::Normal(part) => {
                let next: PathBuf = resolved.join(&part);
                match fs::symlink_metadata(&next) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        symlink_hops = symlink_hops.saturating_add(1);
                        if symlink_hops > SB_MAX_SYMLINK_DEPTH {
                            return Err(SB_ERR_SYMLINK_LOOP.to_string());
                        }
                        let target: PathBuf = fs::read_link(&next)
                            .map_err(|_: io::Error| SB_ERR_SYMLINK_READ.to_string())?;
                        if path_has_nul(&target) {
                            return Err(SB_ERR_NUL_BYTE.to_string());
                        }
                        let clean_target: PathBuf = strip_windows_verbatim_prefix(&target);
                        let target_is_abs: bool = clean_target.is_absolute();
                        let mut target_tokens: Vec<PathToken> = tokenize_path(&clean_target);
                        target_tokens.reverse();
                        for tok in target_tokens {
                            queue.push_front(tok);
                        }
                        if target_is_abs {
                            resolved.clear();
                            has_root = false;
                            normal_depth = 0;
                        }
                    }
                    Ok(_) => {
                        resolved = next;
                        normal_depth = normal_depth.saturating_add(1);
                    }
                    Err(err) => match err.kind() {
                        io::ErrorKind::NotFound => {
                            resolved = next;
                            normal_depth = normal_depth.saturating_add(1);
                        }
                        io::ErrorKind::PermissionDenied => {
                            return Err(SB_ERR_PATH_PERMISSION.to_string());
                        }
                        io::ErrorKind::NotADirectory => {
                            return Err(SB_ERR_NOT_A_DIR.to_string());
                        }
                        _ => {
                            return Err(format!("{SB_ERR_PATH_IO}: {err}"));
                        }
                    },
                }
            }
        }
    }
    Ok(resolved)
}

/// Resolves the optional `EUV_AGENT_DATA_DIR` environment directory path when configured.
///
/// # Returns
///
/// - `Option<PathBuf>` - Canonicalized data directory path when non-empty.
#[must_use]
pub(crate) fn resolve_agent_data_dir() -> Option<PathBuf> {
    let raw: String = env::var(SB_ENV_EUV_AGENT_DATA_DIR).ok()?;
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path: PathBuf = PathBuf::from(trimmed);
    Some(canonicalize_with_leaf(&path, Path::new("")).unwrap_or(path))
}

/// Returns `true` when `canonical` targets a `.git/config` file (matched case-insensitively).
///
/// # Arguments
///
/// - `&Path` - Canonicalized path to inspect.
///
/// # Returns
///
/// - `bool` - `true` when the final two segments are `.git` and `config`.
#[must_use]
pub(crate) fn is_git_config_path(canonical: &Path) -> bool {
    let Some(file_name) = canonical.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    if !file_name.eq_ignore_ascii_case(SB_GIT_CONFIG_SEG) {
        return false;
    }
    canonical
        .parent()
        .and_then(Path::file_name)
        .and_then(OsStr::to_str)
        .is_some_and(|parent_name: &str| parent_name.eq_ignore_ascii_case(SB_GIT_DIR))
}

/// Checks whether a canonicalized path hits any default-denied sensitive directory, filename, or extension.
///
/// # Arguments
///
/// - `&Path` - Canonicalized path to inspect.
///
/// # Returns
///
/// - `bool` - `true` when the path matches a default sensitive rule.
#[must_use]
pub(crate) fn is_default_sensitive_path(canonical: &Path) -> bool {
    for abs in SB_DEFAULT_DENIED_ABS_PATHS {
        if path_starts_with_normalized(canonical, Path::new(abs)) {
            return true;
        }
    }
    if let Some(data_dir) = resolve_agent_data_dir()
        && path_starts_with_normalized(canonical, &data_dir)
    {
        return true;
    }
    if let Some(home) = resolve_home_dir() {
        let base_home: PathBuf = canonicalize_with_leaf(&home, Path::new("")).unwrap_or(home);
        for sub in SB_DEFAULT_DENIED_HOME_SUBPATHS {
            if path_starts_with_normalized(canonical, &base_home.join(sub)) {
                return true;
            }
        }
    }
    let mut prev_is_git: bool = false;
    for comp in canonical.components() {
        if let Component::Normal(seg) = comp
            && let Some(name) = seg.to_str()
        {
            if prev_is_git && name.eq_ignore_ascii_case(SB_GIT_HOOKS_SEG) {
                return true;
            }
            if SB_DEFAULT_DENIED_COMPONENTS
                .iter()
                .any(|denied: &&str| denied.eq_ignore_ascii_case(name))
            {
                return true;
            }
            prev_is_git = name.eq_ignore_ascii_case(SB_GIT_DIR);
        } else {
            prev_is_git = false;
        }
    }
    if let Some(file_name) = canonical.file_name().and_then(|s: &OsStr| s.to_str()) {
        let lower: String = file_name.to_ascii_lowercase();
        let is_safe_dotenv_template: bool = SB_DOTENV_SAFE_EXEMPTIONS.contains(&lower.as_str());
        if !is_safe_dotenv_template
            && (lower.starts_with(SB_DOTENV_PREFIX)
                || SB_DEFAULT_DENIED_FILENAMES.contains(&lower.as_str()))
        {
            return true;
        }
    }
    if let Some(ext) = canonical.extension().and_then(|s: &OsStr| s.to_str()) {
        let lower_ext: String = ext.to_ascii_lowercase();
        if SB_DEFAULT_DENIED_EXTENSIONS.contains(&lower_ext.as_str()) {
            return true;
        }
    }
    false
}

/// Extracts the lowercased executable basename without directory separators or a trailing `.exe`.
///
/// # Arguments
///
/// - `&str` - Raw executable path or command token.
///
/// # Returns
///
/// - `String` - Normalized command basename.
#[must_use]
pub(crate) fn normalize_command_name(raw: &str) -> String {
    let trimmed: &str = raw.trim().trim_matches(['"', '\'']);
    let leaf: &str = trimmed.rsplit(['/', '\\']).next().unwrap_or("");
    let lower: String = leaf.to_ascii_lowercase();
    lower
        .strip_suffix(SB_EXE_SUFFIX)
        .unwrap_or(&lower)
        .to_string()
}

/// Checks whether an environment variable name is a secret or dangerous loader-injection key.
///
/// # Arguments
///
/// - `&str` - Environment variable name.
/// - `&[String]` - Configured uppercased secret suffixes.
///
/// # Returns
///
/// - `bool` - `true` when the variable must be scrubbed.
#[must_use]
pub(crate) fn is_scrubbed_env_key(key: &str, suffixes: &[String]) -> bool {
    let upper: String = key.trim().to_ascii_uppercase();
    if SB_DANGEROUS_ENV_KEYS.contains(&upper.as_str())
        || SB_DEFAULT_SECRET_EXACT.contains(&upper.as_str())
    {
        return true;
    }
    suffixes
        .iter()
        .any(|suf: &String| !suf.is_empty() && upper.ends_with(&suf.to_ascii_uppercase()))
}

/// Extracts the lowercase hostname portion from a URL string when a recognized scheme prefix is present.
///
/// # Arguments
///
/// - `&str` - Candidate command argument.
///
/// # Returns
///
/// - `Option<String>` - Extracted hostname (with port stripped) or `None` if not a URL.
#[must_use]
pub(crate) fn extract_url_host(token: &str) -> Option<String> {
    let trimmed: &str = token.trim().trim_matches(['"', '\'']);
    let lower: String = trimmed.to_ascii_lowercase();
    let mut after_scheme: Option<&str> = None;
    for scheme in SB_URL_SCHEMES {
        if let Some(rest) = lower.strip_prefix(scheme) {
            after_scheme = Some(rest);
            break;
        }
    }
    let rest: &str = after_scheme?;
    let authority: &str = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port: &str = authority.rsplit('@').next().unwrap_or("");
    if host_port.starts_with('[') {
        let end: usize = host_port.find(']')?;
        return Some(host_port[..=end].to_string());
    }
    let host: &str = host_port.split(':').next().unwrap_or("");
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

/// Scans a raw shell command line for disallowed injection tokens using POSIX quoting rules (rejecting newlines anywhere, command or parameter expansions outside single quotes, and `;` outside quotes).
///
/// # Arguments
///
/// - `&str` - Trimmed raw shell command line.
///
/// # Returns
///
/// - `Option<&'static str>` - First matching forbidden token from `SB_SHELL_INJECTION_TOKENS`, or `None` when none appear in executable context.
#[must_use]
pub(crate) fn find_shell_injection_token(line: &str) -> Option<&'static str> {
    let bytes: &[u8] = line.as_bytes();
    let mut in_single: bool = false;
    let mut in_double: bool = false;
    let mut escaped: bool = false;
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let byte: u8 = bytes[idx];
        if byte == b'\n' {
            return Some(SB_SHELL_INJECTION_TOKENS[4]);
        }
        if byte == b'\r' {
            return Some(SB_SHELL_INJECTION_TOKENS[5]);
        }
        if in_single {
            if byte == b'\'' {
                in_single = false;
            }
            idx += 1;
            continue;
        }
        if escaped {
            escaped = false;
            idx += 1;
            continue;
        }
        if byte == b'\\' {
            escaped = true;
            idx += 1;
            continue;
        }
        if byte == b'\'' && !in_double {
            in_single = true;
            idx += 1;
            continue;
        }
        if byte == b'"' {
            in_double = !in_double;
            idx += 1;
            continue;
        }
        if byte == b'`' {
            return Some(SB_SHELL_INJECTION_TOKENS[2]);
        }
        if byte == b'$'
            && let Some(&next) = bytes.get(idx + 1)
        {
            if next == b'(' {
                return Some(SB_SHELL_INJECTION_TOKENS[0]);
            }
            if next == b'{' {
                return Some(SB_SHELL_INJECTION_TOKENS[1]);
            }
        }
        if byte == b';' && !in_double {
            return Some(SB_SHELL_INJECTION_TOKENS[3]);
        }
        idx += 1;
    }
    None
}

/// Escapes a path or literal for safe inclusion inside a double-quoted macOS Seatbelt SBPL string.
///
/// # Arguments
///
/// - `&str` - Raw input text.
///
/// # Returns
///
/// - `Result<String, String>` - Escaped SBPL literal content (without surrounding quotes) or error on NUL.
pub(crate) fn escape_sbpl_literal(raw: &str) -> Result<String, String> {
    if raw.as_bytes().contains(&SB_NUL_BYTE) {
        return Err(SB_ERR_NUL_BYTE.to_string());
    }
    let mut out: String = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    Ok(out)
}

/// Returns the expected UTF-8 byte sequence length for a leading byte (`0` for continuation or invalid bytes).
///
/// # Arguments
///
/// - `u8` - Candidate UTF-8 leading byte.
///
/// # Returns
///
/// - `usize` - Sequence length `1..=4`, or `0` when not a valid UTF-8 lead byte.
#[must_use]
fn utf8_lead_len(byte: u8) -> usize {
    if byte < 0x80 {
        1
    } else if (0xC0..=0xDF).contains(&byte) {
        2
    } else if (0xE0..=0xEF).contains(&byte) {
        3
    } else if (0xF0..=0xF7).contains(&byte) {
        4
    } else {
        0
    }
}

/// Truncates `bytes` to at most `max_bytes` without splitting a trailing multi-byte UTF-8 sequence.
///
/// # Arguments
///
/// - `&[u8]` - Captured output byte buffer.
/// - `usize` - Maximum retained byte length.
/// - `bool` - Whether the upstream stream already dropped bytes beyond `bytes`.
///
/// # Returns
///
/// - `(String, bool)` - Lossy UTF-8 string and `true` if truncation occurred.
#[must_use]
pub(crate) fn truncate_utf8_safe(
    bytes: &[u8],
    max_bytes: usize,
    upstream_truncated: bool,
) -> (String, bool) {
    let mut end: usize = max_bytes.min(bytes.len());
    let truncated: bool = upstream_truncated || bytes.len() > max_bytes;
    if end == 0 {
        return (String::new(), truncated);
    }
    if truncated {
        let mut lead: usize = end - 1;
        let mut walked: usize = 0;
        while lead > 0 && walked < 3 && (bytes[lead] & SB_UTF8_CONT_MASK) == SB_UTF8_CONT_TAG {
            lead -= 1;
            walked += 1;
        }
        let expected: usize = utf8_lead_len(bytes[lead]);
        if expected > 0 && end - lead < expected {
            end = lead;
        }
    }
    (
        String::from_utf8_lossy(&bytes[..end]).into_owned(),
        truncated,
    )
}

/// Reads at most `max_bytes` from `reader` while draining remaining bytes so the child cannot block on a full pipe.
///
/// # Arguments
///
/// - `R` - Readable stdout or stderr child pipe.
/// - `usize` - Maximum retained byte count.
///
/// # Returns
///
/// - `(Vec<u8>, bool)` - Retained prefix bytes and whether additional bytes were discarded.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn drain_bounded_pipe<R>(mut reader: R, max_bytes: usize) -> (Vec<u8>, bool)
where
    R: Read,
{
    let mut retained: Vec<u8> = Vec::new();
    let mut buf: [u8; SB_READ_CHUNK_BYTES] = [0u8; SB_READ_CHUNK_BYTES];
    let mut truncated: bool = false;
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                if retained.len() < max_bytes {
                    let room: usize = max_bytes - retained.len();
                    let take_n: usize = room.min(count);
                    retained.extend_from_slice(&buf[..take_n]);
                    if count > take_n {
                        truncated = true;
                    }
                } else {
                    truncated = true;
                }
            }
        }
    }
    (retained, truncated)
}

/// Forcefully terminates a running child process and any child-process descendants on timeout or cancellation.
///
/// # Arguments
///
/// - `&mut Child` - Active child process handle to terminate and reap.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn kill_sandbox_child_tree(child: &mut Child) {
    let pid_text: String = child.id().to_string();
    #[cfg(unix)]
    {
        let pgid_arg: String = format!("-{pid_text}");
        let _: Result<ExitStatus, io::Error> = Command::new(SB_BIN_KILL)
            .args(["-s", SB_KILL_SIG_NAME, "--", &pgid_arg])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(target_os = "windows")]
    {
        let _: Result<ExitStatus, io::Error> = Command::new(SB_BIN_TASKKILL)
            .args(["/F", "/T", SB_TASKKILL_PID, &pid_text])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(any(unix, target_os = "windows")))]
    let _: String = pid_text;
    let _: Result<(), io::Error> = child.kill();
    let _: Result<ExitStatus, io::Error> = child.wait();
}

/// Converts a static slice of string literals into an owned `Vec<String>`.
///
/// # Arguments
///
/// - `&[&str]` - Static string slice.
///
/// # Returns
///
/// - `Vec<String>` - Owned string vector preserving order.
#[must_use]
pub(crate) fn to_owned_list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s: &&str| (*s).to_string()).collect()
}

/// Returns `true` when `raw` names a standard POSIX safe device node (`/dev/null`, `/dev/zero`, `/dev/tty`, `/dev/stdout`, `/dev/stderr`).
///
/// # Arguments
///
/// - `&str` - Candidate path token.
///
/// # Returns
///
/// - `bool` - `true` when `raw` matches a whitelisted safe device path.
#[must_use]
pub(crate) fn is_safe_device_path(raw: &str) -> bool {
    let trimmed: &str = raw.trim();
    SB_SAFE_DEVICE_PATHS.contains(&trimmed)
}

/// Returns `true` when `rule` is a sandbox denial code that should escalate to interactive user approval.
///
/// # Arguments
///
/// - `&str` - Machine-readable sandbox denial rule code.
///
/// # Returns
///
/// - `bool` - `true` when `rule` belongs to [`SB_ESCALATABLE_RULES`].
#[must_use]
pub(crate) fn is_escalatable_sandbox_rule(rule: &str) -> bool {
    SB_ESCALATABLE_RULES.contains(&rule.trim())
}

/// Extracts the sandbox rule identifier from a formatted `"sandbox denied (<rule>): ..."` error message.
///
/// # Arguments
///
/// - `&str` - Formatted error message string.
///
/// # Returns
///
/// - `Option<&str>` - Extracted sandbox rule code when the error matches the sandbox denial format.
#[must_use]
pub(crate) fn extract_sandbox_denied_rule(err: &str) -> Option<&str> {
    let rest: &str = err.trim().strip_prefix(SB_DENIED_ERR_PREFIX)?;
    let (rule, _): (&str, &str) = rest.split_once(')')?;
    let clean: &str = rule.trim();
    if clean.is_empty() { None } else { Some(clean) }
}

/// Discovers canonical enclosing Git metadata directories (including linked worktree `gitdir` and `commondir`) for `workspace_root`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory (possibly a nested subdirectory or Git worktree).
///
/// # Returns
///
/// - `Vec<PathBuf>` - Deduplicated canonical `.git` metadata and common directories outside or enclosing `workspace_root`.
#[must_use]
pub(crate) fn resolve_enclosing_git_dirs(workspace_root: &Path) -> Vec<PathBuf> {
    let Ok(canon_ws) = fs::canonicalize(workspace_root) else {
        return Vec::new();
    };
    let os_home: Option<PathBuf> =
        resolve_home_dir().and_then(|dir: PathBuf| fs::canonicalize(dir).ok());
    let tmp_root: Option<PathBuf> = fs::canonicalize(env::temp_dir()).ok();
    let mut dirs: Vec<PathBuf> = Vec::new();
    for ancestor in canon_ws.ancestors() {
        if ancestor.parent().is_none() {
            break;
        }
        if os_home.as_deref() == Some(ancestor) || tmp_root.as_deref() == Some(ancestor) {
            continue;
        }
        let dot_git: PathBuf = ancestor.join(SB_GIT_DIR);
        if dot_git.is_dir() {
            if let Ok(canon_git) = fs::canonicalize(&dot_git) {
                if !dirs.iter().any(|p: &PathBuf| p == &canon_git) {
                    dirs.push(canon_git.clone());
                }
                let common_file: PathBuf = canon_git.join(SB_GIT_COMMONDIR_FILE);
                if common_file.is_file()
                    && let Ok(raw_common) = fs::read_to_string(&common_file)
                {
                    let trimmed_common: &str = raw_common.trim();
                    if !trimmed_common.is_empty() {
                        let common_cand: PathBuf = if Path::new(trimmed_common).is_absolute() {
                            PathBuf::from(trimmed_common)
                        } else {
                            canon_git.join(trimmed_common)
                        };
                        if let Ok(canon_common) = fs::canonicalize(&common_cand)
                            && !dirs.iter().any(|p: &PathBuf| p == &canon_common)
                        {
                            dirs.push(canon_common);
                        }
                    }
                }
            }
            break;
        }
        if dot_git.is_file() {
            if let Ok(raw_gitfile) = fs::read_to_string(&dot_git) {
                let first_line: &str = raw_gitfile.lines().next().unwrap_or("").trim();
                let lower_prefix_ok: bool = first_line
                    .get(..SB_GIT_GITDIR_PREFIX.len())
                    .is_some_and(|p: &str| p.eq_ignore_ascii_case(SB_GIT_GITDIR_PREFIX));
                if lower_prefix_ok {
                    let raw_target: &str = first_line[SB_GIT_GITDIR_PREFIX.len()..].trim();
                    if !raw_target.is_empty() {
                        let gitdir_cand: PathBuf = if Path::new(raw_target).is_absolute() {
                            PathBuf::from(raw_target)
                        } else {
                            ancestor.join(raw_target)
                        };
                        if let Ok(canon_gitdir) = fs::canonicalize(&gitdir_cand) {
                            if !dirs.iter().any(|p: &PathBuf| p == &canon_gitdir) {
                                dirs.push(canon_gitdir.clone());
                            }
                            let common_file: PathBuf = canon_gitdir.join(SB_GIT_COMMONDIR_FILE);
                            if common_file.is_file()
                                && let Ok(raw_common) = fs::read_to_string(&common_file)
                            {
                                let trimmed_common: &str = raw_common.trim();
                                if !trimmed_common.is_empty() {
                                    let common_cand: PathBuf =
                                        if Path::new(trimmed_common).is_absolute() {
                                            PathBuf::from(trimmed_common)
                                        } else {
                                            canon_gitdir.join(trimmed_common)
                                        };
                                    if let Ok(canon_common) = fs::canonicalize(&common_cand)
                                        && !dirs.iter().any(|p: &PathBuf| p == &canon_common)
                                    {
                                        dirs.push(canon_common);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            break;
        }
    }
    dirs
}

/// Splits a raw shell script into tokens while separating unquoted `;`, `\n`, `&&`, `||`, and `|` command separators.
///
/// # Arguments
///
/// - `&str` - Raw shell command line or multi-line script.
///
/// # Returns
///
/// - `Vec<String>` - Ordered shell words and standalone control separators.
#[must_use]
pub(crate) fn split_shell_tokens(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens: Vec<String> = Vec::new();
    let mut current: String = String::new();
    let mut quote: Option<char> = None;
    let mut escaped: bool = false;
    let mut idx: usize = 0;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if let Some(active) = quote {
            if active == '\'' {
                if ch == '\'' {
                    quote = None;
                } else {
                    current.push(ch);
                }
            } else if escaped {
                current.push(ch);
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quote = None;
            } else {
                current.push(ch);
            }
            idx += 1;
            continue;
        }
        if escaped {
            current.push(ch);
            escaped = false;
            idx += 1;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            idx += 1;
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
            idx += 1;
            continue;
        }
        if ch == '\n' || ch == ';' {
            if !current.is_empty() {
                tokens.push(take(&mut current));
            }
            tokens.push(ch.to_string());
            idx += 1;
            continue;
        }
        if ch == '|' {
            if !current.is_empty() {
                tokens.push(take(&mut current));
            }
            if chars.get(idx + 1) == Some(&'|') {
                tokens.push("||".to_string());
                idx += 2;
            } else {
                tokens.push("|".to_string());
                idx += 1;
            }
            continue;
        }
        if ch == '&' && chars.get(idx + 1) == Some(&'&') {
            if !current.is_empty() {
                tokens.push(take(&mut current));
            }
            tokens.push("&&".to_string());
            idx += 2;
            continue;
        }
        if ch.is_whitespace() {
            if !current.is_empty() {
                tokens.push(take(&mut current));
            }
            idx += 1;
            continue;
        }
        current.push(ch);
        idx += 1;
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Returns `true` when `token` is a POSIX variable assignment (`NAME=VALUE`) preceding a command.
///
/// # Arguments
///
/// - `&str` - Candidate command-position shell token.
///
/// # Returns
///
/// - `bool` - `true` when `token` begins with a valid POSIX identifier followed by `=`.
#[must_use]
pub(crate) fn is_shell_env_assignment(token: &str) -> bool {
    let Some((lhs, _)) = token.split_once('=') else {
        return false;
    };
    let bytes: &[u8] = lhs.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    (bytes[0].is_ascii_alphabetic() || bytes[0] == b'_')
        && bytes[1..]
            .iter()
            .all(|b: &u8| b.is_ascii_alphanumeric() || *b == b'_')
}

/// Extracts the destination target from an attached shell write redirection token (such as `2>/dev/null` or `>/tmp/out`), returning `Some("")` for file-descriptor duplications like `2>&1`.
///
/// # Arguments
///
/// - `&str` - Single shell token.
///
/// # Returns
///
/// - `Option<&str>` - Attached redirection target path, `Some("")` for fd dup, or `None` when not an attached write redirection.
#[must_use]
pub(crate) fn extract_attached_redirection_target(token: &str) -> Option<&str> {
    let prefixes: [&str; 8] = ["&>>", "&>", "1>>", "2>>", "1>", "2>", ">>", ">"];
    for pref in prefixes {
        if let Some(rest) = token.strip_prefix(pref)
            && !rest.is_empty()
        {
            if rest.starts_with('&') {
                return Some("");
            }
            return Some(rest);
        }
    }
    None
}

/// Returns `true` when `candidate` looks like a `sed`/`awk` expression, regular expression, SSH remote spec, or relative wildcard glob rather than a local filesystem path.
///
/// # Arguments
///
/// - `&str` - Trimmed candidate argument value.
///
/// # Returns
///
/// - `bool` - `true` when `candidate` should be skipped by path-argument validation.
#[must_use]
fn is_non_path_pattern_or_expr(candidate: &str) -> bool {
    if candidate.contains("://")
        && !candidate
            .to_ascii_lowercase()
            .starts_with(SB_FILE_SCHEME_PREFIX)
    {
        return true;
    }
    if !candidate.starts_with('/')
        && !candidate.starts_with('\\')
        && !candidate.starts_with('~')
        && !candidate.starts_with('.')
        && let Some((lhs, _)) = candidate.split_once(':')
        && lhs.contains('@')
        && !lhs.contains('/')
        && !lhs.contains('\\')
    {
        return true;
    }
    let addr_trimmed: &str = candidate.trim_start_matches(|c: char| {
        c.is_ascii_digit() || matches!(c, ',' | '$' | '.' | '+' | '-' | '!')
    });
    let addr_bytes: &[u8] = addr_trimmed.as_bytes();
    if addr_bytes.len() >= 3
        && b"sy".contains(&addr_bytes[0])
        && b"/|#@".contains(&addr_bytes[1])
        && addr_bytes[2..].contains(&addr_bytes[1])
    {
        return true;
    }
    if candidate.starts_with('/')
        && candidate.contains("/s/")
        && candidate.matches('/').count() >= 3
    {
        return true;
    }
    if candidate.chars().any(|c: char| {
        matches!(
            c,
            '^' | '$' | '|' | '(' | ')' | '{' | '}' | '?' | '+' | '[' | ']'
        )
    }) {
        return true;
    }
    let bytes: &[u8] = candidate.as_bytes();
    let mut b_idx: usize = 0;
    while b_idx + 1 < bytes.len() {
        if bytes[b_idx] == b'\\'
            && matches!(
                bytes[b_idx + 1],
                b'd' | b'D'
                    | b'w'
                    | b'W'
                    | b's'
                    | b'S'
                    | b'b'
                    | b'B'
                    | b'.'
                    | b'/'
                    | b'('
                    | b')'
                    | b'['
                    | b']'
                    | b'+'
                    | b'*'
                    | b'?'
            )
        {
            return true;
        }
        b_idx += 1;
    }
    if let Some(after_lead) = candidate.strip_prefix('/')
        && let Some((mid, tail)) = after_lead.split_once('/')
        && !mid.is_empty()
        && !tail.contains('/')
        && tail.len() <= 2
        && tail
            .chars()
            .all(|c: char| matches!(c, 'd' | 'p' | 'q' | 'n' | 'g' | 'i' | 'm' | 'x'))
    {
        let root_probe: String = format!("/{mid}");
        if !Path::new(&root_probe).is_dir() {
            return true;
        }
    }
    candidate.contains('*')
        && !candidate.starts_with('/')
        && !candidate.starts_with('\\')
        && !candidate.starts_with('~')
        && !candidate.starts_with("./")
        && !candidate.starts_with("../")
}

/// Returns whether a shell argument looks like a local filesystem path rather than a URL, regex, `sed` expression, safe device node, or non-path CLI flag.
///
/// # Arguments
///
/// - `&str` - Raw argument token.
///
/// # Returns
///
/// - `Option<&str>` - Extracted path substring when the token references a filesystem path.
#[must_use]
pub(crate) fn extract_path_like_arg(arg: &str) -> Option<&str> {
    let trimmed: &str = arg.trim();
    if trimmed.is_empty() || extract_url_host(trimmed).is_some() || is_safe_device_path(trimmed) {
        return None;
    }
    let candidate: &str = if trimmed.starts_with('-') {
        let (flag_name, val): (&str, &str) = trimmed.split_once('=')?;
        let flag_lower: String = flag_name.trim().to_ascii_lowercase();
        if SB_NON_PATH_FLAGS.contains(&flag_lower.as_str()) {
            return None;
        }
        val.trim()
    } else {
        trimmed
    };
    if candidate.is_empty()
        || extract_url_host(candidate).is_some()
        || is_safe_device_path(candidate)
        || is_non_path_pattern_or_expr(candidate)
    {
        return None;
    }
    let lower: String = candidate.to_ascii_lowercase();
    let is_safe_dotenv_template: bool = SB_DOTENV_SAFE_EXEMPTIONS.contains(&lower.as_str());
    let looks_like_path: bool = candidate.starts_with('/')
        || candidate.starts_with('\\')
        || candidate.starts_with('~')
        || candidate.starts_with("./")
        || candidate.starts_with("../")
        || candidate.contains('/')
        || candidate.contains('\\')
        || candidate == ".."
        || (!is_safe_dotenv_template
            && (lower.starts_with(SB_DOTENV_PREFIX)
                || SB_DEFAULT_DENIED_FILENAMES.contains(&lower.as_str())));
    looks_like_path.then_some(candidate)
}

/// Checks whether a normalized command basename is permitted in [`SandboxMode::ReadOnly`].
///
/// # Arguments
///
/// - `&str` - Normalized lowercased command basename.
///
/// # Returns
///
/// - `bool` - `true` when the command is on the built-in read-only list.
#[must_use]
pub(crate) fn is_builtin_read_only_command(cmd_name: &str) -> bool {
    READ_ONLY_SHELL_PREFIXES.contains(&cmd_name) || SB_EXTRA_READ_ONLY_COMMANDS.contains(&cmd_name)
}

/// Checks whether a normalized command basename is a known shell interpreter wrapper.
///
/// # Arguments
///
/// - `&str` - Normalized lowercased command basename.
///
/// # Returns
///
/// - `bool` - `true` when the binary invokes an inline shell command string.
#[must_use]
pub(crate) fn is_shell_wrapper(cmd_name: &str) -> bool {
    cmd_name == SB_PWSH_BIN || SB_SHELL_WRAPPERS.contains(&cmd_name)
}

/// Extracts the inline command string argument from a shell wrapper invocation (`sh -c ...`, `cmd /C ...`, `pwsh -Command ...`).
///
/// # Arguments
///
/// - `&[String]` - Argument vector passed to the shell interpreter.
///
/// # Returns
///
/// - `Option<&str>` - Inline script payload when present.
#[must_use]
pub(crate) fn extract_shell_wrapper_payload(args: &[String]) -> Option<&str> {
    let mut iter_idx: usize = 0;
    while iter_idx < args.len() {
        let lower: String = args[iter_idx].to_ascii_lowercase();
        if (lower == POSIX_SHELL_FLAG
            || lower == "-lc"
            || lower == "/c"
            || lower == SB_PWSH_COMMAND_FLAG)
            && iter_idx + 1 < args.len()
        {
            return Some(args[iter_idx + 1].as_str());
        }
        iter_idx += 1;
    }
    None
}
