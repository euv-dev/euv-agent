use super::*;

#[cfg(all(not(target_arch = "wasm32"), unix))]
unsafe extern "C" {
    /// Opens a shared library on Unix platforms via the dynamic linker.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - NUL-terminated library path.
    /// - `c_int` - Dynamic loader binding flags (`RTLD_NOW | RTLD_GLOBAL`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Opaque library handle or null on failure.
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    /// Resolves a C symbol pointer from an already-opened Unix shared library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Non-null library handle returned by `dlopen`.
    /// - `*const c_char` - NUL-terminated ASCII C symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Symbol address or null when not found.
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Loads a Windows dynamic-link library (DLL) from a UTF-16 NUL-terminated path.
    ///
    /// # Arguments
    ///
    /// - `*const u16` - UTF-16 NUL-terminated DLL file path.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Opaque module handle or null on failure.
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
    /// Resolves an exported procedure address from a loaded Windows DLL handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Non-null module handle returned by `LoadLibraryW`.
    /// - `*const c_char` - NUL-terminated ASCII export symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Exported function address or null when not found.
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
}

/// Opens a dynamic shared library (`libsherpa-onnx-c-api` / `libonnxruntime`) via platform-native FFI without external crates.
///
/// # Arguments
///
/// - `&Path` - Absolute or relative filesystem path to the shared library file.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null OS library handle on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), unix))]
fn open_dynamic_library(path: &Path) -> Result<*mut c_void, String> {
    let c_path: CString = CString::new(path.as_os_str().as_bytes())
        .map_err(|err: NulError| format!("invalid library path {}: {err}", path.display()))?;
    let handle: *mut c_void =
        unsafe { dlopen(c_path.as_ptr(), VOICE_UNIX_RTLD_NOW_GLOBAL as c_int) };
    if handle.is_null() {
        Err(format!("dlopen failed for {}", path.display()))
    } else {
        Ok(handle)
    }
}

/// Opens a dynamic shared library (`sherpa-onnx-c-api.dll` / `onnxruntime.dll`) via `LoadLibraryW` on Windows.
///
/// # Arguments
///
/// - `&Path` - Filesystem path to the DLL file.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null module handle on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn open_dynamic_library(path: &Path) -> Result<*mut c_void, String> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let handle: *mut c_void = unsafe { LoadLibraryW(wide.as_ptr()) };
    if handle.is_null() {
        Err(format!("LoadLibraryW failed for {}", path.display()))
    } else {
        Ok(handle)
    }
}

/// Fallback dynamic library opener returning unavailable on exotic non-Unix non-Windows native targets.
///
/// # Arguments
///
/// - `&Path` - Ignored library path.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Unavailable error.
#[cfg(all(not(target_arch = "wasm32"), not(unix), not(target_os = "windows")))]
fn open_dynamic_library(path: &Path) -> Result<*mut c_void, String> {
    let _: &Path = path;
    Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())
}

/// Looks up a NUL-terminated C symbol inside an already-opened Unix shared library handle.
///
/// # Arguments
///
/// - `*mut c_void` - Non-null library handle returned by `open_dynamic_library`.
/// - `&[u8]` - NUL-terminated ASCII C symbol name bytes.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null symbol address on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), unix))]
fn load_dynamic_symbol(handle: *mut c_void, sym_nul: &[u8]) -> Result<*mut c_void, String> {
    let sym_ptr: *mut c_void = unsafe { dlsym(handle, sym_nul.as_ptr() as *const c_char) };
    if sym_ptr.is_null() {
        let label: String = String::from_utf8_lossy(sym_nul)
            .trim_end_matches('\0')
            .to_string();
        Err(format!("dlsym missing symbol {label}"))
    } else {
        Ok(sym_ptr)
    }
}

/// Looks up a NUL-terminated C symbol inside an already-opened Windows DLL handle.
///
/// # Arguments
///
/// - `*mut c_void` - Non-null module handle returned by `LoadLibraryW`.
/// - `&[u8]` - NUL-terminated ASCII C symbol name bytes.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null procedure address on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn load_dynamic_symbol(handle: *mut c_void, sym_nul: &[u8]) -> Result<*mut c_void, String> {
    let sym_ptr: *mut c_void = unsafe { GetProcAddress(handle, sym_nul.as_ptr() as *const c_char) };
    if sym_ptr.is_null() {
        let label: String = String::from_utf8_lossy(sym_nul)
            .trim_end_matches('\0')
            .to_string();
        Err(format!("GetProcAddress missing symbol {label}"))
    } else {
        Ok(sym_ptr)
    }
}

/// Fallback symbol resolver on exotic non-Unix non-Windows native targets.
///
/// # Arguments
///
/// - `*mut c_void` - Ignored library handle.
/// - `&[u8]` - Ignored symbol name.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Unavailable error.
#[cfg(all(not(target_arch = "wasm32"), not(unix), not(target_os = "windows")))]
fn load_dynamic_symbol(handle: *mut c_void, sym_nul: &[u8]) -> Result<*mut c_void, String> {
    let _: (*mut c_void, &[u8]) = (handle, sym_nul);
    Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())
}

/// Recursively locates a file matching any name in `target_names` up to `max_depth` levels under `dir`.
///
/// # Arguments
///
/// - `&Path` - Root directory to search.
/// - `&[&str]` - Candidate exact filenames.
/// - `usize` - Remaining recursion depth.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching file path on disk.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn find_named_file_recursive(
    dir: &Path,
    target_names: &[&str],
    max_depth: usize,
) -> Option<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if path.is_dir() {
            subdirs.push(path);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let fname: &str = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
        if target_names
            .iter()
            .any(|candidate: &&str| fname.eq_ignore_ascii_case(candidate))
        {
            return Some(path);
        }
    }
    if max_depth == 0 {
        return None;
    }
    subdirs.sort();
    for subdir in subdirs.iter() {
        if let Some(found) = find_named_file_recursive(subdir, target_names, max_depth - 1) {
            return Some(found);
        }
    }
    None
}

/// Resolves the `libsherpa-onnx-c-api` shared library (`dylib` / `so` / `dll`) inside `bin_dir` or alongside the discovered `sherpa-onnx-offline-tts` runner.
///
/// # Arguments
///
/// - `&Path` - Local voice runner root directory (`~/.euv-agent/bin/voice/`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing path to `libsherpa-onnx-c-api` when installed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_sherpa_capi_library_in_dir(bin_dir: &Path) -> Option<PathBuf> {
    if let Some(runner_bin) = resolve_voice_runner_binary_in_dir(bin_dir, &[VOICE_CMD_SHERPA_TTS])
        && let Some(bin_parent) = runner_bin.parent()
    {
        if let Some(pkg_root) = bin_parent.parent() {
            let lib_dir: PathBuf = pkg_root.join(VOICE_SUBDIR_LIB);
            for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
                let candidate: PathBuf = lib_dir.join(lib_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
            let candidate: PathBuf = bin_parent.join(lib_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if bin_dir.is_dir() {
        return find_named_file_recursive(
            bin_dir,
            &VOICE_SHERPA_CAPI_LIB_NAMES,
            VOICE_RUNNER_SEARCH_MAX_DEPTH + 1,
        );
    }
    None
}

/// Resolves the `libsherpa-onnx-c-api` shared library from the default `~/.euv-agent/bin/voice/` installation or alongside `sherpa-onnx-offline-tts`.
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing path to `libsherpa-onnx-c-api` when available.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_sherpa_capi_library() -> Option<PathBuf> {
    if let Ok(native_dir) = env::var(VOICE_ENV_NATIVE_LIB_DIR) {
        let trimmed: &str = native_dir.trim();
        if !trimmed.is_empty() {
            let native_path: PathBuf = PathBuf::from(trimmed);
            for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
                let candidate: PathBuf = native_path.join(lib_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let default_bin: PathBuf = default_voice_bin_dir();
    if let Some(found) = resolve_sherpa_capi_library_in_dir(&default_bin) {
        return Some(found);
    }
    if let Some(runner_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_TTS])
        && let Some(bin_parent) = runner_bin.parent()
    {
        if let Some(pkg_root) = bin_parent.parent() {
            let lib_dir: PathBuf = pkg_root.join(VOICE_SUBDIR_LIB);
            for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
                let candidate: PathBuf = lib_dir.join(lib_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
            let candidate: PathBuf = bin_parent.join(lib_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Pre-loads sibling `libonnxruntime` / `onnxruntime.dll` shared libraries with global symbol visibility before opening `libsherpa-onnx-c-api`.
///
/// # Arguments
///
/// - `&Path` - Resolved path to `libsherpa-onnx-c-api`.
///
/// # Returns
///
/// - `Vec<*mut c_void>` - Loaded dependency handles kept alive for the worker thread lifetime.
#[cfg(not(target_arch = "wasm32"))]
fn preload_sibling_onnxruntime(capi_lib_path: &Path) -> Vec<*mut c_void> {
    let mut handles: Vec<*mut c_void> = Vec::new();
    let Some(lib_dir) = capi_lib_path.parent() else {
        return handles;
    };
    let Ok(entries) = fs::read_dir(lib_dir) else {
        return handles;
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if !path.is_file() {
            continue;
        }
        let name: &str = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
        let lower: String = name.to_ascii_lowercase();
        if lower.starts_with(VOICE_ORT_LIB_PREFIX) && is_voice_shared_library_name(name) {
            candidates.push(path);
        }
    }
    candidates.sort();
    for cand in candidates.iter() {
        if let Ok(handle) = open_dynamic_library(cand) {
            handles.push(handle);
            break;
        }
    }
    handles
}

/// Opens `libsherpa-onnx-c-api` (and sibling `libonnxruntime`) from disk or, on Android where `extractNativeLibs="false"` keeps `.so` files uncompressed inside the APK, via Bionic bare-SONAME `dlopen`.
///
/// # Returns
///
/// - `Result<(Vec<*mut c_void>, *mut c_void), String>` - Keep-alive handles and primary `libsherpa-onnx-c-api` handle.
#[cfg(not(target_arch = "wasm32"))]
fn open_sherpa_capi_handles() -> Result<(Vec<*mut c_void>, *mut c_void), String> {
    if let Some(lib_path) = resolve_sherpa_capi_library() {
        #[cfg(target_os = "macos")]
        if let Some(lib_dir) = lib_path.parent() {
            clear_macos_quarantine(lib_dir, true);
        }
        let mut handles: Vec<*mut c_void> = preload_sibling_onnxruntime(&lib_path);
        let main_handle: *mut c_void = open_dynamic_library(&lib_path)?;
        handles.push(main_handle);
        return Ok((handles, main_handle));
    }
    #[cfg(target_os = "android")]
    {
        let mut handles: Vec<*mut c_void> = Vec::new();
        if let Ok(ort_handle) = open_dynamic_library(Path::new(VOICE_ANDROID_ORT_SONAME)) {
            handles.push(ort_handle);
        }
        if let Ok(main_handle) = open_dynamic_library(Path::new(VOICE_ANDROID_SHERPA_CAPI_SONAME)) {
            handles.push(main_handle);
            return Ok((handles, main_handle));
        }
    }
    Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())
}

/// Returns `true` when in-process `libsherpa-onnx-c-api` is loadable on disk or via the Android APK dynamic linker.
///
/// # Returns
///
/// - `bool` - Whether in-process Sherpa-ONNX C-API voice synthesis/recognition is available.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn has_sherpa_capi_available() -> bool {
    let has_path: bool = resolve_sherpa_capi_library().is_some();
    #[cfg(target_os = "android")]
    {
        has_path || open_dynamic_library(Path::new(VOICE_ANDROID_SHERPA_CAPI_SONAME)).is_ok()
    }
    #[cfg(not(target_os = "android"))]
    {
        has_path
    }
}

/// Dynamically loads `libsherpa-onnx-c-api` and resolves all four offline TTS C-ABI function pointers.
///
/// # Returns
///
/// - `Result<SherpaCapiLibrary, String>` - Loaded C-API function table or descriptive diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn load_sherpa_capi_library() -> Result<SherpaCapiLibrary, String> {
    let (handles, main_handle): (Vec<*mut c_void>, *mut c_void) = open_sherpa_capi_handles()?;
    let create_sym: *mut c_void = load_dynamic_symbol(main_handle, VOICE_SYM_CREATE_OFFLINE_TTS)?;
    let destroy_sym: *mut c_void = load_dynamic_symbol(main_handle, VOICE_SYM_DESTROY_OFFLINE_TTS)?;
    let generate_sym: *mut c_void =
        load_dynamic_symbol(main_handle, VOICE_SYM_GENERATE_OFFLINE_TTS)?;
    let destroy_audio_sym: *mut c_void =
        load_dynamic_symbol(main_handle, VOICE_SYM_DESTROY_GENERATED_AUDIO)?;
    let create_tts: SherpaCreateOfflineTtsFn = unsafe { transmute(create_sym) };
    let destroy_tts: SherpaDestroyOfflineTtsFn = unsafe { transmute(destroy_sym) };
    let generate_tts: SherpaGenerateOfflineTtsFn = unsafe { transmute(generate_sym) };
    let destroy_audio: SherpaDestroyGeneratedAudioFn = unsafe { transmute(destroy_audio_sym) };
    Ok(SherpaCapiLibrary {
        _handles: handles,
        create_tts,
        destroy_tts,
        generate_tts,
        destroy_audio,
    })
}

/// Converts a filesystem path into a NUL-terminated UTF-8 `CString` for passing across the `sherpa-onnx` C-API boundary.
///
/// # Arguments
///
/// - `&Path` - Source path to convert.
///
/// # Returns
///
/// - `Result<CString, String>` - Valid NUL-terminated UTF-8 C string or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
fn path_to_c_string(path: &Path) -> Result<CString, String> {
    CString::new(path.to_string_lossy().as_bytes())
        .map_err(|err: NulError| format!("path contains interior NUL byte: {err}"))
}

/// Returns a raw `*const c_char` pointing to `opt`'s NUL-terminated bytes, or null when absent.
///
/// # Arguments
///
/// - `&Option<CString>` - Optional owned C string kept alive on the caller's stack.
///
/// # Returns
///
/// - `*const c_char` - Raw C string pointer or `ptr::null()`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn opt_cstr_ptr(opt: &Option<CString>) -> *const c_char {
    opt.as_ref()
        .map(|s: &CString| s.as_ptr())
        .unwrap_or(ptr::null())
}

/// Creates a live in-process `SherpaOnnxOfflineTts` handle for `spec` supporting Breeze2 (`zh-TW` VITS), Piper VITS, Matcha, and Kokoro models.
///
/// # Arguments
///
/// - `&SherpaCapiLibrary` - Loaded dynamic `libsherpa-onnx-c-api` function table.
/// - `&WarmSherpaModelSpec` - Target model paths and thread count.
///
/// # Returns
///
/// - `Result<*const c_void, String>` - Non-null opaque `SherpaOnnxOfflineTts*` pointer or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
fn create_sherpa_tts_instance(
    lib: &SherpaCapiLibrary,
    spec: &WarmSherpaModelSpec,
) -> Result<*const c_void, String> {
    let weight_dir: &Path = spec
        .weight_file
        .parent()
        .unwrap_or(spec.outer_model_dir.as_path());
    let model_id: &str = spec.model_id.as_str();
    let mut vits_model: Option<CString> = None;
    let mut vits_lexicon: Option<CString> = None;
    let mut vits_tokens: Option<CString> = None;
    let mut vits_data_dir: Option<CString> = None;
    let mut vits_dict_dir: Option<CString> = None;
    let mut matcha_acoustic: Option<CString> = None;
    let mut matcha_vocoder: Option<CString> = None;
    let mut matcha_lexicon: Option<CString> = None;
    let mut matcha_tokens: Option<CString> = None;
    let mut matcha_data_dir: Option<CString> = None;
    let mut matcha_dict_dir: Option<CString> = None;
    let mut kokoro_model: Option<CString> = None;
    let mut kokoro_voices: Option<CString> = None;
    let mut kokoro_tokens: Option<CString> = None;
    let mut kokoro_data_dir: Option<CString> = None;
    let mut kokoro_dict_dir: Option<CString> = None;
    let mut kokoro_lexicon: Option<CString> = None;
    let is_breeze2: bool = model_id == VOICE_MODEL_ID_BREEZE2_TW;
    let is_vits: bool =
        is_breeze2 || model_id == VOICE_MODEL_ID_PIPER_ZH || model_id == VOICE_MODEL_ID_PIPER_EN;
    if is_vits {
        let tokens_path: PathBuf = find_model_asset_file(
            weight_dir,
            &spec.outer_model_dir,
            VOICE_SHERPA_ARG_TOKENS_FILE,
        )
        .ok_or_else(|| format!("missing tokens.txt for VITS model `{model_id}`"))?;
        vits_model = Some(path_to_c_string(&spec.weight_file)?);
        vits_tokens = Some(path_to_c_string(&tokens_path)?);
        if let Some(lex_path) =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_ASSET_LEXICON_TXT)
        {
            vits_lexicon = Some(path_to_c_string(&lex_path)?);
        } else if is_breeze2 {
            return Err(format!(
                "missing lexicon.txt for Breeze2 model `{model_id}`"
            ));
        }
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, &spec.outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            vits_data_dir = Some(path_to_c_string(&data_dir)?);
        }
        if let Some(dict_dir) =
            find_model_dict_dir(weight_dir, &spec.outer_model_dir, &spec.models_dir)
        {
            vits_dict_dir = Some(path_to_c_string(&dict_dir)?);
        } else if is_breeze2 {
            return Err(format!(
                "missing jieba dict dir for Breeze2 model `{model_id}`"
            ));
        }
    } else if model_id == VOICE_MODEL_ID_MATCHA_ZH_EN {
        let vocoder_path: PathBuf =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_FILE_MATCHA_VOCODER)
                .ok_or_else(|| format!("missing vocoder for Matcha model `{model_id}`"))?;
        let tokens_path: PathBuf = find_model_asset_file(
            weight_dir,
            &spec.outer_model_dir,
            VOICE_SHERPA_ARG_TOKENS_FILE,
        )
        .ok_or_else(|| format!("missing tokens.txt for Matcha model `{model_id}`"))?;
        matcha_acoustic = Some(path_to_c_string(&spec.weight_file)?);
        matcha_vocoder = Some(path_to_c_string(&vocoder_path)?);
        matcha_tokens = Some(path_to_c_string(&tokens_path)?);
        if let Some(lex_path) =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_ASSET_LEXICON_TXT)
        {
            matcha_lexicon = Some(path_to_c_string(&lex_path)?);
        }
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, &spec.outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            matcha_data_dir = Some(path_to_c_string(&data_dir)?);
        }
        if let Some(dict_dir) =
            find_model_dict_dir(weight_dir, &spec.outer_model_dir, &spec.models_dir)
        {
            matcha_dict_dir = Some(path_to_c_string(&dict_dir)?);
        }
    } else {
        let voices_path: PathBuf =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_ASSET_VOICES_BIN)
                .ok_or_else(|| format!("missing voices.bin for Kokoro model `{model_id}`"))?;
        let tokens_path: PathBuf = find_model_asset_file(
            weight_dir,
            &spec.outer_model_dir,
            VOICE_SHERPA_ARG_TOKENS_FILE,
        )
        .ok_or_else(|| format!("missing tokens.txt for Kokoro model `{model_id}`"))?;
        kokoro_model = Some(path_to_c_string(&spec.weight_file)?);
        kokoro_voices = Some(path_to_c_string(&voices_path)?);
        kokoro_tokens = Some(path_to_c_string(&tokens_path)?);
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, &spec.outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            kokoro_data_dir = Some(path_to_c_string(&data_dir)?);
        }
        if let Some(dict_dir) =
            find_model_dict_dir(weight_dir, &spec.outer_model_dir, &spec.models_dir)
        {
            kokoro_dict_dir = Some(path_to_c_string(&dict_dir)?);
        }
        let mut lexicons: Vec<String> = Vec::new();
        for lex_name in [VOICE_ASSET_LEXICON_US_EN, VOICE_ASSET_LEXICON_ZH] {
            if let Some(lex_path) =
                find_model_asset_file(weight_dir, &spec.outer_model_dir, lex_name)
            {
                lexicons.push(lex_path.to_string_lossy().into_owned());
            }
        }
        if !lexicons.is_empty() {
            let joined: String = lexicons.join(",");
            kokoro_lexicon = Some(
                CString::new(joined.as_bytes())
                    .map_err(|err: NulError| format!("invalid kokoro lexicon list: {err}"))?,
            );
        }
    }
    let config: SherpaOnnxOfflineTtsConfig = SherpaOnnxOfflineTtsConfig {
        model: SherpaOnnxOfflineTtsModelConfig {
            vits: SherpaOnnxOfflineTtsVitsModelConfig {
                model: opt_cstr_ptr(&vits_model),
                lexicon: opt_cstr_ptr(&vits_lexicon),
                tokens: opt_cstr_ptr(&vits_tokens),
                data_dir: opt_cstr_ptr(&vits_data_dir),
                noise_scale: VOICE_SHERPA_VITS_NOISE_SCALE,
                noise_scale_w: VOICE_SHERPA_VITS_NOISE_SCALE_W,
                length_scale: 1.0,
                dict_dir: opt_cstr_ptr(&vits_dict_dir),
            },
            num_threads: spec.num_threads.max(1) as i32,
            debug: 0,
            provider: VOICE_SHERPA_PROVIDER_CPU.as_ptr() as *const c_char,
            matcha: SherpaOnnxOfflineTtsMatchaModelConfig {
                acoustic_model: opt_cstr_ptr(&matcha_acoustic),
                vocoder: opt_cstr_ptr(&matcha_vocoder),
                lexicon: opt_cstr_ptr(&matcha_lexicon),
                tokens: opt_cstr_ptr(&matcha_tokens),
                data_dir: opt_cstr_ptr(&matcha_data_dir),
                noise_scale: VOICE_SHERPA_VITS_NOISE_SCALE,
                length_scale: 1.0,
                dict_dir: opt_cstr_ptr(&matcha_dict_dir),
            },
            kokoro: SherpaOnnxOfflineTtsKokoroModelConfig {
                model: opt_cstr_ptr(&kokoro_model),
                voices: opt_cstr_ptr(&kokoro_voices),
                tokens: opt_cstr_ptr(&kokoro_tokens),
                data_dir: opt_cstr_ptr(&kokoro_data_dir),
                length_scale: 1.0,
                dict_dir: opt_cstr_ptr(&kokoro_dict_dir),
                lexicon: opt_cstr_ptr(&kokoro_lexicon),
            },
        },
        rule_fsts: ptr::null(),
        max_num_sentences: 1,
        rule_fars: ptr::null(),
        silence_scale: VOICE_SHERPA_SILENCE_SCALE,
    };
    let tts_ptr: *const c_void = unsafe { (lib.create_tts)(&config) };
    if tts_ptr.is_null() {
        Err(format!(
            "SherpaOnnxCreateOfflineTts returned null for `{model_id}`"
        ))
    } else {
        Ok(tts_ptr)
    }
}

/// Ensures the thread-confined `WarmSherpaWorkerState` has the shared library and target ONNX model loaded in its bounded 2-slot LRU cache, returning `(tts_ptr, cache_hit)`.
///
/// # Arguments
///
/// - `&mut WarmSherpaWorkerState` - Dedicated worker thread state.
/// - `&WarmSherpaModelSpec` - Desired model weights and thread configuration.
///
/// # Returns
///
/// - `Result<(*const c_void, bool), String>` - Opaque `SherpaOnnxOfflineTts*` pointer and `true` on warm cache hit or `false` after loading a new model.
#[cfg(not(target_arch = "wasm32"))]
fn ensure_warm_sherpa_loaded(
    state: &mut WarmSherpaWorkerState,
    spec: &WarmSherpaModelSpec,
) -> Result<(*const c_void, bool), String> {
    if state.library.is_none() {
        state.library = Some(load_sherpa_capi_library()?);
    }
    let key: WarmSherpaCacheKey = WarmSherpaCacheKey {
        model_id: spec.model_id.clone(),
        weight_file: spec.weight_file.clone(),
        num_threads: spec.num_threads,
    };
    if let Some(pos) = state
        .cached_models
        .iter()
        .position(|(k, ptr): &(WarmSherpaCacheKey, *const c_void)| k == &key && !ptr.is_null())
    {
        let entry: (WarmSherpaCacheKey, *const c_void) = state.cached_models.remove(pos);
        let ptr_val: *const c_void = entry.1;
        state.cached_models.push(entry);
        return Ok((ptr_val, true));
    }
    let Some(lib) = state.library.as_ref() else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    while state.cached_models.len() >= VOICE_WARM_SHERPA_MAX_CACHED_MODELS {
        let (_, old_ptr): (WarmSherpaCacheKey, *const c_void) = state.cached_models.remove(0);
        if !old_ptr.is_null() {
            unsafe {
                (lib.destroy_tts)(old_ptr);
            }
        }
    }
    let new_ptr: *const c_void = create_sherpa_tts_instance(lib, spec)?;
    state.cached_models.push((key, new_ptr));
    Ok((new_ptr, false))
}

/// Executes a single synthesis request inside the dedicated resident `WarmSherpaTtsWorker` OS thread with zero locks and zero process spawn.
///
/// # Arguments
///
/// - `&mut WarmSherpaWorkerState` - Thread-confined resident library and model handle.
/// - `&WarmSherpaSynthRequest` - Target model, UTF-8 text, speaker ID, and speech rate.
///
/// # Returns
///
/// - `Result<WarmSherpaPcmOutput, String>` - Raw mono `s16le` PCM output and timing telemetry.
#[cfg(not(target_arch = "wasm32"))]
fn execute_warm_sherpa_synth(
    state: &mut WarmSherpaWorkerState,
    req: &WarmSherpaSynthRequest,
) -> Result<WarmSherpaPcmOutput, String> {
    let started: Instant = Instant::now();
    let (tts_ptr, cache_hit): (*const c_void, bool) = ensure_warm_sherpa_loaded(state, &req.model)?;
    let Some(lib) = state.library.as_ref() else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    let text_cstr: CString = CString::new(req.text.as_bytes())
        .map_err(|err: NulError| format!("speech text contains NUL byte: {err}"))?;
    let safe_speed: f32 = safe_clamp_f32(req.speed, VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX);
    let audio_ptr: *const SherpaOnnxGeneratedAudio =
        unsafe { (lib.generate_tts)(tts_ptr, text_cstr.as_ptr(), req.sid, safe_speed) };
    if audio_ptr.is_null() {
        return Err(ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO.to_string());
    }
    let result: Result<(u32, Vec<u8>), String> = unsafe {
        let audio: &SherpaOnnxGeneratedAudio = &*audio_ptr;
        let out: Result<(u32, Vec<u8>), String> = if audio.samples.is_null()
            || audio.n <= 0
            || audio.n > VOICE_SHERPA_MAX_SAMPLES
            || audio.sample_rate < 8_000
        {
            Err(ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO.to_string())
        } else {
            let sample_slice: &[f32] = slice::from_raw_parts(audio.samples, audio.n as usize);
            let pcm_le: Vec<u8> = float_samples_to_pcm_le_bytes(sample_slice);
            Ok((audio.sample_rate as u32, pcm_le))
        };
        (lib.destroy_audio)(audio_ptr);
        out
    };
    let (sample_rate_hz, pcm_le_bytes): (u32, Vec<u8>) = result?;
    Ok(WarmSherpaPcmOutput::new(
        sample_rate_hz,
        pcm_le_bytes,
        started.elapsed().as_millis() as u64,
        cache_hit,
    ))
}

/// Main event loop for the dedicated resident `WarmSherpaTtsWorker` background OS thread (zero `Mutex`).
///
/// # Arguments
///
/// - `UnboundedReceiver<WarmSherpaTtsCommand>` - Command channel receiving warmup and synthesis requests.
#[cfg(not(target_arch = "wasm32"))]
fn warm_sherpa_worker_loop(mut rx: UnboundedReceiver<WarmSherpaTtsCommand>) {
    let mut state: WarmSherpaWorkerState = WarmSherpaWorkerState {
        library: None,
        cached_models: Vec::with_capacity(VOICE_WARM_SHERPA_MAX_CACHED_MODELS),
    };
    while let Some(cmd) = rx.blocking_recv() {
        match cmd {
            WarmSherpaTtsCommand::Warmup { request, reply } => {
                let outcome: Result<(), String> = match catch_unwind(AssertUnwindSafe(|| {
                    ensure_warm_sherpa_loaded(&mut state, &request)
                        .map(|_: (*const c_void, bool)| ())
                })) {
                    Ok(res) => res,
                    Err(_) => Err(ERR_VOICE_SHERPA_PANIC.to_string()),
                };
                let _: Result<(), _> = reply.send(outcome);
            }
            WarmSherpaTtsCommand::Synthesize { request, reply } => {
                let outcome: Result<WarmSherpaPcmOutput, String> =
                    match catch_unwind(AssertUnwindSafe(|| {
                        execute_warm_sherpa_synth(&mut state, &request)
                    })) {
                        Ok(res) => res,
                        Err(_) => Err(ERR_VOICE_SHERPA_PANIC.to_string()),
                    };
                let _: Result<(), _> = reply.send(outcome);
            }
        }
    }
}

/// Returns the process-wide lock-free channel sender connected to the single dedicated resident `WarmSherpaTtsWorker` OS thread.
///
/// # Returns
///
/// - `&'static UnboundedSender<WarmSherpaTtsCommand>` - Sender for dispatching warmup and synthesis requests.
#[cfg(not(target_arch = "wasm32"))]
fn warm_sherpa_worker_tx() -> &'static UnboundedSender<WarmSherpaTtsCommand> {
    WARM_SHERPA_TTS_TX.get_or_init(|| {
        let (tx, rx): (
            UnboundedSender<WarmSherpaTtsCommand>,
            UnboundedReceiver<WarmSherpaTtsCommand>,
        ) = unbounded_channel();
        let _: JoinHandle<()> = spawn(move || {
            warm_sherpa_worker_loop(rx);
        });
        tx
    })
}

/// Resolves a `WarmSherpaModelSpec` when `config` selects a supported local Sherpa-ONNX TTS model whose real ONNX weight file (`>= 4 KiB`) is installed on disk.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `&Path` - Root local voice models directory.
///
/// # Returns
///
/// - `Option<WarmSherpaModelSpec>` - Model specification ready for in-process warm C-API loading.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_warm_sherpa_model_spec(
    config: &VoiceConfig,
    models_dir: &Path,
) -> Option<WarmSherpaModelSpec> {
    let model_id: &str = config.get_active_tts_model_id().as_str();
    let supported: bool = matches!(
        model_id,
        VOICE_MODEL_ID_BREEZE2_TW
            | VOICE_MODEL_ID_KOKORO_V1
            | VOICE_MODEL_ID_PIPER_ZH
            | VOICE_MODEL_ID_PIPER_EN
            | VOICE_MODEL_ID_MATCHA_ZH_EN
    );
    if !supported {
        return None;
    }
    let spec: BuiltInVoiceModelSpec = find_voice_model_spec(model_id)?;
    let weight_file: PathBuf = resolve_voice_model_path(models_dir, &spec);
    let file_len: u64 = fs::metadata(&weight_file)
        .map(|m: Metadata| if m.is_file() { m.len() } else { 0 })
        .unwrap_or(0);
    if file_len < VOICE_MIN_REAL_ONNX_BYTES {
        return None;
    }
    Some(WarmSherpaModelSpec {
        model_id: model_id.to_string(),
        weight_file,
        outer_model_dir: models_dir.join(model_id),
        models_dir: models_dir.to_path_buf(),
        num_threads: optimal_voice_cpu_threads(),
    })
}

/// Pre-loads the active local Sherpa-ONNX TTS model into the persistent in-process `WarmSherpaTtsWorker` so the first spoken clause incurs zero model-load latency.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `&Path` - Root local voice models directory.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` once resident weights are warm in RAM, or descriptive diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn warmup_warm_sherpa_tts(
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<(), String> {
    let clean: VoiceConfig = config.sanitized();
    let Some(model_spec) = build_warm_sherpa_model_spec(&clean, models_dir) else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    let (reply_tx, reply_rx): WarmSherpaWarmupChannel = channel();
    let tx: &UnboundedSender<WarmSherpaTtsCommand> = warm_sherpa_worker_tx();
    tx.send(WarmSherpaTtsCommand::Warmup {
        request: model_spec,
        reply: reply_tx,
    })
    .map_err(|_: SendError<WarmSherpaTtsCommand>| {
        ERR_VOICE_WARM_SHERPA_CHANNEL_CLOSED.to_string()
    })?;
    match reply_rx.recv_timeout(Duration::from_secs(VOICE_SHERPA_WORKER_TIMEOUT_SECS)) {
        Ok(res) => res,
        Err(_) => Err(ERR_VOICE_SHERPA_TIMEOUT.to_string()),
    }
}

/// Synthesizes `text` directly into in-memory mono `s16le` PCM bytes via the persistent resident `libsherpa-onnx-c-api` engine (zero subprocess spawn and zero ONNX weight reload after warmup).
///
/// # Arguments
///
/// - `&str` - Spoken UTF-8 text to synthesize.
/// - `&VoiceConfig` - Active voice configuration selecting model, speaker voice, and speech rate.
/// - `&Path` - Root local voice models directory.
///
/// # Returns
///
/// - `Result<WarmSherpaPcmOutput, String>` - In-memory raw PCM output with sample rate, elapsed ms, and warm-cache hit indicator.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_warm_sherpa_pcm(
    text: &str,
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<WarmSherpaPcmOutput, String> {
    let clean: VoiceConfig = config.sanitized();
    let spoken: String = prepare_spoken_response_text(text);
    if spoken.is_empty() {
        return Err(ERR_VOICE_EMPTY_TEXT.to_string());
    }
    let Some(model_spec) = build_warm_sherpa_model_spec(&clean, models_dir) else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    let effective_text: String = if model_spec.model_id.as_str() == VOICE_MODEL_ID_BREEZE2_TW {
        normalize_breeze2_tw_text(&spoken)
    } else {
        spoken
    };
    if effective_text.is_empty() {
        return Err(ERR_VOICE_EMPTY_TEXT.to_string());
    }
    let sid: i32 = if model_spec.model_id.as_str() == VOICE_MODEL_ID_KOKORO_V1 {
        resolve_kokoro_speaker_id(clean.get_tts_voice_name().as_str(), &effective_text)
    } else {
        0
    };
    let (reply_tx, reply_rx): WarmSherpaSynthChannel = channel();
    let tx: &UnboundedSender<WarmSherpaTtsCommand> = warm_sherpa_worker_tx();
    tx.send(WarmSherpaTtsCommand::Synthesize {
        request: WarmSherpaSynthRequest {
            model: model_spec,
            text: effective_text,
            sid,
            speed: clean.get_tts_rate(),
        },
        reply: reply_tx,
    })
    .map_err(|_: SendError<WarmSherpaTtsCommand>| {
        ERR_VOICE_WARM_SHERPA_CHANNEL_CLOSED.to_string()
    })?;
    match reply_rx.recv_timeout(Duration::from_secs(VOICE_SHERPA_WORKER_TIMEOUT_SECS)) {
        Ok(res) => res,
        Err(_) => Err(ERR_VOICE_SHERPA_TIMEOUT.to_string()),
    }
}

/// Assembles a [`SherpaCapiSttLibrary`] function table by resolving all 8 required C-API symbols through `resolve`.
///
/// # Arguments
///
/// - `Vec<*mut c_void>` - Owned dynamic library handles kept alive for the lifetime of the table.
/// - `F` - Symbol loader callback mapping each null-terminated C symbol name to its raw pointer.
///
/// # Returns
///
/// - `Result<SherpaCapiSttLibrary, String>` - Loaded STT C-API table or descriptive symbol error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_sherpa_capi_stt_with_resolver<F>(
    handles: Vec<*mut c_void>,
    mut resolve: F,
) -> Result<SherpaCapiSttLibrary, String>
where
    F: FnMut(&[u8]) -> Result<*mut c_void, String>,
{
    let create_rec_sym: *mut c_void = resolve(VOICE_SYM_CREATE_OFFLINE_RECOGNIZER)?;
    let destroy_rec_sym: *mut c_void = resolve(VOICE_SYM_DESTROY_OFFLINE_RECOGNIZER)?;
    let create_stream_sym: *mut c_void = resolve(VOICE_SYM_CREATE_OFFLINE_STREAM)?;
    let destroy_stream_sym: *mut c_void = resolve(VOICE_SYM_DESTROY_OFFLINE_STREAM)?;
    let accept_sym: *mut c_void = resolve(VOICE_SYM_ACCEPT_WAVEFORM_OFFLINE)?;
    let decode_sym: *mut c_void = resolve(VOICE_SYM_DECODE_OFFLINE_STREAM)?;
    let get_res_sym: *mut c_void = resolve(VOICE_SYM_GET_OFFLINE_STREAM_RESULT)?;
    let destroy_res_sym: *mut c_void = resolve(VOICE_SYM_DESTROY_OFFLINE_RESULT)?;
    let create_recognizer: SherpaCreateOfflineRecognizerFn = unsafe { transmute(create_rec_sym) };
    let destroy_recognizer: SherpaDestroyOfflineRecognizerFn =
        unsafe { transmute(destroy_rec_sym) };
    let create_stream: SherpaCreateOfflineStreamFn = unsafe { transmute(create_stream_sym) };
    let destroy_stream: SherpaDestroyOfflineStreamFn = unsafe { transmute(destroy_stream_sym) };
    let accept_waveform: SherpaAcceptWaveformOfflineFn = unsafe { transmute(accept_sym) };
    let decode_stream: SherpaDecodeOfflineStreamFn = unsafe { transmute(decode_sym) };
    let get_result: SherpaGetOfflineStreamResultFn = unsafe { transmute(get_res_sym) };
    let destroy_result: SherpaDestroyOfflineResultFn = unsafe { transmute(destroy_res_sym) };
    Ok(SherpaCapiSttLibrary {
        _handles: handles,
        create_recognizer,
        destroy_recognizer,
        create_stream,
        destroy_stream,
        accept_waveform,
        decode_stream,
        get_result,
        destroy_result,
    })
}

/// Loads the in-process `SherpaOnnxOfflineRecognizer` C-API function table from `libsherpa-onnx-c-api`.
///
/// # Returns
///
/// - `Result<SherpaCapiSttLibrary, String>` - Loaded STT C-API table or descriptive diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_sherpa_capi_stt_library() -> Result<SherpaCapiSttLibrary, String> {
    let (handles, main_handle): (Vec<*mut c_void>, *mut c_void) = open_sherpa_capi_handles()?;
    load_sherpa_capi_stt_with_resolver(handles, |sym: &[u8]| load_dynamic_symbol(main_handle, sym))
}

/// Runs in-process `SenseVoice-Small` ONNX speech recognition via a loaded [`SherpaCapiSttLibrary`] table.
///
/// # Arguments
///
/// - `&SherpaCapiSttLibrary` - Loaded or mocked Sherpa C-API STT function table.
/// - `&Path` - Source WAV audio file path.
/// - `&Path` - Resolved SenseVoice `.onnx` model file path.
/// - `&Path` - Outer model directory containing `tokens.txt`.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_sherpa_capi_stt_with_table(
    capi: &SherpaCapiSttLibrary,
    audio_path: &Path,
    model_path: &Path,
    outer_model_dir: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let wav_bytes: Vec<u8> = fs::read(audio_path)
        .map_err(|err: io::Error| format!("read wav for in-process STT failed: {err}"))?;
    let (sample_rate, samples): (i32, Vec<f32>) = decode_wav_pcm16_mono_f32(&wav_bytes)?;
    let model_dir: &Path = model_path.parent().unwrap_or(outer_model_dir);
    let tokens_path: PathBuf =
        find_model_asset_file(model_dir, outer_model_dir, VOICE_SHERPA_ARG_TOKENS_FILE)
            .ok_or_else(|| ERR_VOICE_SHERPA_STT_NULL_HANDLE.to_string())?;
    let model_c: CString = path_to_c_string(model_path)?;
    let tokens_c: CString = path_to_c_string(&tokens_path)?;
    let lang_norm: &str =
        normalize_sensevoice_language(config.get_stt_language().as_str()).unwrap_or("");
    let lang_c: CString = CString::new(lang_norm)
        .map_err(|err: NulError| format!("invalid stt language string: {err}"))?;
    let empty_ptr: *const c_char = VOICE_SHERPA_EMPTY_CSTR.as_ptr() as *const c_char;
    let provider_ptr: *const c_char = VOICE_SHERPA_PROVIDER_CPU.as_ptr() as *const c_char;
    let decoding_ptr: *const c_char = VOICE_DECODING_GREEDY_SEARCH.as_ptr() as *const c_char;
    let rec_cfg: SherpaOnnxOfflineRecognizerConfig = SherpaOnnxOfflineRecognizerConfig {
        feat_config: SherpaOnnxFeatureConfig {
            sample_rate: 16_000,
            feature_dim: 80,
        },
        model_config: SherpaOnnxOfflineModelConfig {
            transducer: SherpaOnnxOfflineTransducerModelConfig {
                encoder: empty_ptr,
                decoder: empty_ptr,
                joiner: empty_ptr,
            },
            paraformer: SherpaOnnxOfflineParaformerModelConfig { model: empty_ptr },
            nemo_ctc: SherpaOnnxOfflineNemoEncDecCtcModelConfig { model: empty_ptr },
            whisper: SherpaOnnxOfflineWhisperModelConfig {
                encoder: empty_ptr,
                decoder: empty_ptr,
                language: empty_ptr,
                task: empty_ptr,
                tail_paddings: -1,
            },
            tdnn: SherpaOnnxOfflineTdnnModelConfig { model: empty_ptr },
            tokens: tokens_c.as_ptr(),
            num_threads: (optimal_voice_cpu_threads() as i32).max(1),
            debug: 0,
            provider: provider_ptr,
            model_type: empty_ptr,
            modeling_unit: empty_ptr,
            bpe_vocab: empty_ptr,
            telespeech_ctc: empty_ptr,
            sense_voice: SherpaOnnxOfflineSenseVoiceModelConfig {
                model: model_c.as_ptr(),
                language: lang_c.as_ptr(),
                use_itn: 1,
            },
            moonshine: SherpaOnnxOfflineMoonshineModelConfig {
                preprocessor: empty_ptr,
                encoder: empty_ptr,
                uncached_decoder: empty_ptr,
                cached_decoder: empty_ptr,
            },
            fire_red_asr: SherpaOnnxOfflineFireRedAsrModelConfig {
                encoder: empty_ptr,
                decoder: empty_ptr,
            },
            dolphin: SherpaOnnxOfflineDolphinModelConfig { model: empty_ptr },
        },
        lm_config: SherpaOnnxOfflineLMConfig {
            model: empty_ptr,
            scale: 1.0,
        },
        decoding_method: decoding_ptr,
        max_active_paths: 4,
        hotwords_file: empty_ptr,
        hotwords_score: 1.5,
        rule_fsts: empty_ptr,
        rule_fars: empty_ptr,
        blank_penalty: 0.0,
    };
    let recognizer: *const c_void = unsafe { (capi.create_recognizer)(&rec_cfg) };
    if recognizer.is_null() {
        return Err(ERR_VOICE_SHERPA_STT_NULL_HANDLE.to_string());
    }
    let stream: *const c_void = unsafe { (capi.create_stream)(recognizer) };
    if stream.is_null() {
        unsafe { (capi.destroy_recognizer)(recognizer) };
        return Err(ERR_VOICE_SHERPA_STT_NULL_HANDLE.to_string());
    }
    unsafe {
        (capi.accept_waveform)(stream, sample_rate, samples.as_ptr(), samples.len() as i32);
        (capi.decode_stream)(recognizer, stream);
    }
    let result_ptr: *const SherpaOnnxOfflineRecognizerResult = unsafe { (capi.get_result)(stream) };
    let transcript: String = if !result_ptr.is_null() {
        let text_ptr: *const c_char = unsafe { (*result_ptr).text };
        let extracted: String = if !text_ptr.is_null() {
            unsafe { CStr::from_ptr(text_ptr) }
                .to_string_lossy()
                .trim()
                .to_string()
        } else {
            String::new()
        };
        unsafe { (capi.destroy_result)(result_ptr) };
        extracted
    } else {
        String::new()
    };
    unsafe {
        (capi.destroy_stream)(stream);
        (capi.destroy_recognizer)(recognizer);
    }
    if transcript.is_empty() {
        return Err(ERR_VOICE_SHERPA_STT_EMPTY.to_string());
    }
    Ok(VoiceTranscriptionResult::new(
        config.get_active_stt_model_id().clone(),
        config.get_stt_language().clone(),
        transcript,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_LOCAL_SHERPA_CAPI_STT.to_string(),
    ))
}

/// Runs in-process `SenseVoice-Small` ONNX speech recognition via `libsherpa-onnx-c-api` without spawning any child executable.
///
/// # Arguments
///
/// - `&Path` - Source WAV audio file path.
/// - `&Path` - Resolved SenseVoice `.onnx` model file path.
/// - `&Path` - Outer model directory containing `tokens.txt`.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn transcribe_sherpa_capi_sensevoice(
    audio_path: &Path,
    model_path: &Path,
    outer_model_dir: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let capi: SherpaCapiSttLibrary = load_sherpa_capi_stt_library()?;
    run_sherpa_capi_stt_with_table(
        &capi,
        audio_path,
        model_path,
        outer_model_dir,
        config,
        started,
    )
}
