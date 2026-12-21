use super::*;

/// Reads a little-endian `u16` from `bytes` at `cursor` and advances `cursor`.
///
/// # Arguments
///
/// - `&[u8]` - Decompressed embedded bundle payload slice.
/// - `&mut usize` - Current byte cursor updated on success.
///
/// # Returns
///
/// - `Option<u16>` - Decoded `u16` value, or `None` on bounds overflow.
#[must_use]
fn read_bundle_u16_le(bytes: &[u8], cursor: &mut usize) -> Option<u16> {
    let end: usize = cursor.checked_add(2)?;
    let slice: &[u8] = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

/// Reads a little-endian `u32` from `bytes` at `cursor` and advances `cursor`.
///
/// # Arguments
///
/// - `&[u8]` - Decompressed embedded bundle payload slice.
/// - `&mut usize` - Current byte cursor updated on success.
///
/// # Returns
///
/// - `Option<u32>` - Decoded `u32` value, or `None` on bounds overflow.
#[must_use]
fn read_bundle_u32_le(bytes: &[u8], cursor: &mut usize) -> Option<u32> {
    let end: usize = cursor.checked_add(4)?;
    let slice: &[u8] = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Reads a contiguous `len`-byte slice from `bytes` at `cursor` and advances `cursor`.
///
/// # Arguments
///
/// - `&'a [u8]` - Decompressed embedded bundle payload slice.
/// - `&mut usize` - Current byte cursor updated on success.
/// - `usize` - Number of bytes to read.
///
/// # Returns
///
/// - `Option<&'a [u8]>` - Borrowed subslice, or `None` on bounds overflow.
#[must_use]
fn read_bundle_slice<'a>(bytes: &'a [u8], cursor: &mut usize, len: usize) -> Option<&'a [u8]> {
    let end: usize = cursor.checked_add(len)?;
    let slice: &'a [u8] = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(slice)
}

/// Resolves a writable native cache directory for lazily materialized embedded `vscode-icons` SVGs.
///
/// # Returns
///
/// - `PathBuf` - Cache root directory containing `icons/` (preferring `$EUV_AGENT_HOME/.euv-agent/cache/vscode-icons-13.0.0`, then `$HOME`/`$USERPROFILE`, then `$EUV_AGENT_APP_FILES_DIR`, falling back to `env::temp_dir()`).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn resolve_vscode_icons_cache_root() -> PathBuf {
    if let Some(home) = env::var_os(VSCODE_ICONS_ENV_AGENT_HOME)
        .filter(|val: &OsString| !val.is_empty())
        .or_else(|| env::var_os(VSCODE_ICONS_ENV_HOME).filter(|val: &OsString| !val.is_empty()))
        .or_else(|| {
            env::var_os(VSCODE_ICONS_ENV_USERPROFILE).filter(|val: &OsString| !val.is_empty())
        })
        .or_else(|| {
            env::var_os(VSCODE_ICONS_ENV_APP_FILES_DIR).filter(|val: &OsString| !val.is_empty())
        })
    {
        let candidate: PathBuf = PathBuf::from(home)
            .join(VSCODE_ICONS_CACHE_ROOT_DIR)
            .join(VSCODE_ICONS_CACHE_SUBDIR)
            .join(VSCODE_ICONS_CACHE_THEME_DIR);
        if fs::create_dir_all(candidate.join(VSCODE_ICONS_SUBDIR_NAME)).is_ok() {
            return candidate;
        }
    }
    let fallback: PathBuf = env::temp_dir().join(VSCODE_ICONS_TEMP_DIR_NAME);
    let _: Result<(), io::Error> = fs::create_dir_all(fallback.join(VSCODE_ICONS_SUBDIR_NAME));
    fallback
}

/// WebAssembly placeholder cache root path (icons are never written to disk on WebAssembly).
///
/// # Returns
///
/// - `PathBuf` - Virtual manifest base path.
#[cfg(target_arch = "wasm32")]
#[must_use]
fn resolve_vscode_icons_cache_root() -> PathBuf {
    PathBuf::from(VSCODE_ICONS_CACHE_THEME_DIR)
}

/// Decodes the compiled-in `vscode-icons` binary bundle rooted at `cache_root` so every `iconPath` resolves to `<cache_root>/icons/<name>.svg`.
///
/// # Arguments
///
/// - `&Path` - Root directory where `<cache_root>/dist/src` anchors relative `../../icons/<name>.svg` paths.
///
/// # Returns
///
/// - `Option<AgentEmbeddedVscodeIconsBundle>` - Decoded theme, manifest JSON, and all 1,664 SVG payloads, or `None` if corrupt.
#[must_use]
pub(crate) fn agent_decode_embedded_vscode_icons_bundle_into(
    cache_root: &Path,
) -> Option<AgentEmbeddedVscodeIconsBundle> {
    let header: &[u8] = AGENT_VSCODE_ICONS_BUNDLE_BYTES.get(..VSCODE_ICONS_BUNDLE_HEADER_LEN)?;
    if header[0..4] != AGENT_VSCODE_ICONS_BUNDLE_MAGIC {
        return None;
    }
    let version: u32 = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    if version != AGENT_VSCODE_ICONS_BUNDLE_VERSION {
        return None;
    }
    let compressed: &[u8] =
        AGENT_VSCODE_ICONS_BUNDLE_BYTES.get(VSCODE_ICONS_BUNDLE_HEADER_LEN..)?;
    let mut decoder: ZlibDecoder<&[u8]> = ZlibDecoder::new(compressed);
    let mut raw: Vec<u8> = Vec::new();
    let _: usize = decoder.read_to_end(&mut raw).ok()?;
    let mut cursor: usize = 0;
    let manifest_len: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
    let manifest_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, manifest_len)?;
    let manifest_json: String = String::from_utf8(manifest_slice.to_vec()).ok()?;
    let languages_len: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
    let languages_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, languages_len)?;
    let languages_json: String = String::from_utf8(languages_slice.to_vec()).ok()?;
    let svg_count: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
    let mut svg_by_name: HashMap<String, Vec<u8>> = HashMap::with_capacity(svg_count);
    for _ in 0..svg_count {
        let name_len: usize = usize::from(read_bundle_u16_le(&raw, &mut cursor)?);
        let name_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, name_len)?;
        let name: String = String::from_utf8(name_slice.to_vec()).ok()?;
        let svg_len: usize = read_bundle_u32_le(&raw, &mut cursor)? as usize;
        let svg_slice: &[u8] = read_bundle_slice(&raw, &mut cursor, svg_len)?;
        let _: Option<Vec<u8>> = svg_by_name.insert(name, svg_slice.to_vec());
    }
    let manifest_dir: PathBuf = cache_root
        .join(VSCODE_ICONS_MANIFEST_DIST_DIR)
        .join(VSCODE_ICONS_MANIFEST_SRC_DIR);
    let mut theme: VscodeIconTheme = VscodeIconTheme::from_manifest_json(
        AGENT_VSCODE_ICONS_THEME_ID,
        &manifest_dir,
        &manifest_json,
    );
    theme.ingest_package_languages_json(&languages_json);
    Some(AgentEmbeddedVscodeIconsBundle {
        theme: Arc::new(theme),
        manifest_json,
        svg_by_name,
        icons_dir: cache_root.join(VSCODE_ICONS_SUBDIR_NAME),
    })
}

/// Returns the process-wide lazily decoded embedded `vscode-icons` bundle (lock-free after initialization).
///
/// # Returns
///
/// - `&'static AgentEmbeddedVscodeIconsBundle` - Static reference to the decoded bundle and parsed icon theme.
#[must_use]
pub(crate) fn agent_embedded_vscode_icons_bundle() -> &'static AgentEmbeddedVscodeIconsBundle {
    EMBEDDED_VSCODE_ICONS_BUNDLE.get_or_init(|| {
        let cache_root: PathBuf = resolve_vscode_icons_cache_root();
        agent_decode_embedded_vscode_icons_bundle_into(&cache_root).unwrap_or_else(|| {
            AgentEmbeddedVscodeIconsBundle {
                theme: Arc::new(VscodeIconTheme::with_builtin_languages(
                    AGENT_VSCODE_ICONS_THEME_ID,
                )),
                manifest_json: String::new(),
                svg_by_name: HashMap::new(),
                icons_dir: cache_root.join(VSCODE_ICONS_SUBDIR_NAME),
            }
        })
    })
}

/// Returns the shared embedded official `vscode-icons` `VscodeIconTheme` requiring zero external VS Code installation.
///
/// # Returns
///
/// - `Arc<VscodeIconTheme>` - Parsed `vscode-icons` theme with full folder, file, extension, light override, and language mappings.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn agent_embedded_vscode_icon_theme() -> Arc<VscodeIconTheme> {
    Arc::clone(agent_embedded_vscode_icons_bundle().get_theme())
}

/// Lazily writes a single resolved SVG icon from `bundle` to `svg_path` on native targets if not already cached on disk.
///
/// # Arguments
///
/// - `&AgentEmbeddedVscodeIconsBundle` - Decoded embedded `vscode-icons` bundle holding all SVG bytes.
/// - `&Path` - Resolved destination `.svg` path returned by `VscodeIconTheme`.
///
/// # Returns
///
/// - `bool` - `true` when `svg_path` exists on disk and is ready for `resvg` rasterization.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn materialize_vscode_icon_from_bundle(
    bundle: &AgentEmbeddedVscodeIconsBundle,
    svg_path: &Path,
) -> bool {
    let init_cache: fn() -> Mutex<HashSet<PathBuf>> =
        || -> Mutex<HashSet<PathBuf>> { Mutex::new(HashSet::new()) };
    let cache: &Mutex<HashSet<PathBuf>> = MATERIALIZED_VSCODE_ICONS.get_or_init(init_cache);
    if cache
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(svg_path)
    {
        return true;
    }
    let ready: bool = if svg_path.is_file() {
        true
    } else {
        let Some(file_name): Option<&str> = svg_path.file_name().and_then(OsStr::to_str) else {
            return false;
        };
        let Some(svg_bytes): Option<&Vec<u8>> = bundle.get_svg_by_name().get(file_name) else {
            return false;
        };
        if let Some(parent) = svg_path.parent() {
            let _: Result<(), io::Error> = fs::create_dir_all(parent);
        }
        let seq: u64 = VSCODE_ICON_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid: u32 = process::id();
        let tmp_name: String = format!("{file_name}.{pid}.{seq}.{VSCODE_ICONS_TMP_EXT}");
        let tmp_path: PathBuf = svg_path
            .parent()
            .map(|parent: &Path| parent.join(&tmp_name))
            .unwrap_or_else(|| PathBuf::from(&tmp_name));
        let renamed: bool =
            fs::write(&tmp_path, svg_bytes).is_ok() && fs::rename(&tmp_path, svg_path).is_ok();
        if !renamed {
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
        }
        renamed || svg_path.is_file() || fs::write(svg_path, svg_bytes).is_ok()
    };
    if ready {
        let _: bool = cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(svg_path.to_path_buf());
    }
    ready
}

/// WebAssembly stub returning `false` because local filesystem icon caching is unavailable in browsers.
///
/// # Arguments
///
/// - `&AgentEmbeddedVscodeIconsBundle` - Unused embedded bundle reference on WebAssembly.
/// - `&Path` - Unused SVG path on WebAssembly.
///
/// # Returns
///
/// - `bool` - Always `false` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn materialize_vscode_icon_from_bundle(
    _bundle: &AgentEmbeddedVscodeIconsBundle,
    _svg_path: &Path,
) -> bool {
    false
}

/// Lazily materializes only the `.svg` files required by the currently visible Explorer `rows` for `mode`.
///
/// # Arguments
///
/// - `&[EuvVscodeExplorerRow]` - Visible flattened workspace rows about to be mounted.
/// - `ThemeMode` - Active light or dark theme polarity.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn agent_materialize_embedded_vscode_icons_for_rows(
    rows: &[EuvVscodeExplorerRow],
    mode: ThemeMode,
) {
    let bundle: &AgentEmbeddedVscodeIconsBundle = agent_embedded_vscode_icons_bundle();
    let theme: &VscodeIconTheme = bundle.get_theme().as_ref();
    for row in rows {
        let svg_path: Option<&PathBuf> = if row.get_is_dir() {
            theme.resolve_folder_icon_path(
                row.get_display_name(),
                row.get_is_expanded(),
                false,
                mode,
            )
        } else {
            theme.resolve_file_icon_path(row.get_display_name(), mode)
        };
        if let Some(path) = svg_path {
            let _: bool = materialize_vscode_icon_from_bundle(bundle, path);
        }
    }
}

/// Resolves, materializes, and rasterizes an official `vscode-icons` SVG for a file basename.
///
/// # Arguments
///
/// - `&str` - File basename (e.g. `"Cargo.toml"`, `"main.rs"`, `"SKILL.md"`).
/// - `ThemeMode` - Active light or dark theme mode.
/// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`, or `None` on WebAssembly.
#[must_use]
pub(crate) fn agent_embedded_vscode_file_raster_icon(
    filename: &str,
    mode: ThemeMode,
    dimmed: bool,
) -> Option<VscodeRasterIcon> {
    let bundle: &AgentEmbeddedVscodeIconsBundle = agent_embedded_vscode_icons_bundle();
    let svg_path: &PathBuf = bundle.get_theme().resolve_file_icon_path(filename, mode)?;
    if !materialize_vscode_icon_from_bundle(bundle, svg_path) {
        return None;
    }
    VscodeIconTheme::rasterize_svg_icon(svg_path, VSCODE_EXPLORER_ICON_RASTER_PX, dimmed)
}

/// Resolves, materializes, and rasterizes an official `vscode-icons` SVG for a directory basename.
///
/// # Arguments
///
/// - `&str` - Directory basename (e.g. `"src"`, `".github"`, `"tests"`).
/// - `bool` - `true` when the folder is currently expanded.
/// - `bool` - `true` when rendering the workspace root folder header icon.
/// - `ThemeMode` - Active light or dark theme mode.
/// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
///
/// # Returns
///
/// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`, or `None` on WebAssembly.
#[must_use]
pub(crate) fn agent_embedded_vscode_folder_raster_icon(
    folder_name: &str,
    expanded: bool,
    is_root: bool,
    mode: ThemeMode,
    dimmed: bool,
) -> Option<VscodeRasterIcon> {
    let bundle: &AgentEmbeddedVscodeIconsBundle = agent_embedded_vscode_icons_bundle();
    let svg_path: &PathBuf =
        bundle
            .get_theme()
            .resolve_folder_icon_path(folder_name, expanded, is_root, mode)?;
    if !materialize_vscode_icon_from_bundle(bundle, svg_path) {
        return None;
    }
    VscodeIconTheme::rasterize_svg_icon(svg_path, VSCODE_EXPLORER_ICON_RASTER_PX, dimmed)
}

/// Extracts a concise folder display name from a canonical workspace directory path.
///
/// # Arguments
///
/// - `&str` - Workspace directory path string.
///
/// # Returns
///
/// - `String` - Final directory segment, or the trimmed path when no segment is available.
#[must_use]
fn workspace_chip_label(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(OsStr::to_str)
        .filter(|name: &&str| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| path.to_string())
}

/// Returns `true` when `ext_lower` matches any item inside `candidates`.
///
/// # Arguments
///
/// - `&str` - Lowercase file extension or filename token.
/// - `&[&str]` - Static candidate extension slice.
///
/// # Returns
///
/// - `bool` - `true` on exact match.
#[cfg(target_arch = "wasm32")]
#[must_use]
fn matches_ext_slice(ext_lower: &str, candidates: &[&str]) -> bool {
    candidates.contains(&ext_lower)
}

/// Paints a compiled-in pure-Rust GPU vector folder icon (closed or open) with zero disk I/O and 100% theme tokens.
///
/// # Arguments
///
/// - `bool` - `true` when the folder is expanded.
/// - `bool` - `true` when the entry is git-ignored or dimmed.
/// - `Rect` - Target logical icon bounds.
/// - `&mut DisplayList` - Destination vector display list.
/// - `ThemePalette` - Live theme palette providing semantic accent colors.
/// - `VscodeExplorerPalette` - Active Explorer palette for dimmed/neutral tones.
fn draw_builtin_folder_icon(
    is_expanded: bool,
    is_dimmed: bool,
    bounds: Rect,
    dl: &mut DisplayList,
    pal: ThemePalette,
    vsc: VscodeExplorerPalette,
) {
    let bx: f32 = bounds.get_x();
    let by: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width();
    let bh: f32 = bounds.get_height();
    let base_col: Color = if is_dimmed {
        vsc.get_git_ignored()
    } else if is_expanded {
        pal.get_primary()
    } else {
        pal.get_warning()
    };
    let back_col: Color = base_col.with_alpha(if is_dimmed { 140 } else { 205 });
    let front_col: Color = base_col.with_alpha(if is_dimmed { 165 } else { 242 });
    let tab_w: f32 = (bw * 0.44).max(4.5);
    let tab_h: f32 = (bh * 0.18).max(2.4);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(bx + 1.5, by + 2.2, tab_w, tab_h + 1.0),
        color: back_col,
        radius: CornerRadius::all(1.2),
        border: Border::default(),
    });
    let body_y: f32 = by + 2.2 + tab_h * 0.72;
    let body_h: f32 = (bh - (body_y - by) - 2.0).max(6.0);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(bx + 1.5, body_y, (bw - 3.0).max(8.0), body_h),
        color: back_col,
        radius: CornerRadius::all(1.6),
        border: Border::default(),
    });
    if is_expanded {
        let flap_y: f32 = body_y + body_h * 0.30;
        let flap_h: f32 = (body_h * 0.70).max(4.5);
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(bx + 2.4, flap_y, (bw - 4.0).max(7.0), flap_h),
            color: front_col,
            radius: CornerRadius::all(1.4),
            border: Border::default(),
        });
        dl.push(DrawCommand::Line {
            from: Point::new(bx + 3.2, flap_y + 1.2),
            to: Point::new(bx + bw - 3.2, flap_y + 1.2),
            color: pal.get_background().with_alpha(120),
            width: 1.0,
        });
    } else {
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                bx + 1.5,
                body_y + 1.6,
                (bw - 3.0).max(8.0),
                (body_h - 1.6).max(5.0),
            ),
            color: front_col,
            radius: CornerRadius::all(1.6),
            border: Border::default(),
        });
    }
}

/// Paints a compiled-in pure-Rust GPU vector file-type icon classified by filename/extension with zero disk I/O.
///
/// # Arguments
///
/// - `&str` - Display filename of the workspace entry.
/// - `bool` - `true` when the entry is git-ignored or dimmed.
/// - `Rect` - Target logical icon bounds.
/// - `&mut DisplayList` - Destination vector display list.
/// - `ThemePalette` - Live theme palette providing semantic accent colors.
/// - `VscodeExplorerPalette` - Active Explorer palette for neutral and dimmed tones.
#[cfg(target_arch = "wasm32")]
fn draw_builtin_file_icon(
    file_name: &str,
    is_dimmed: bool,
    bounds: Rect,
    dl: &mut DisplayList,
    pal: ThemePalette,
    vsc: VscodeExplorerPalette,
) {
    let bx: f32 = bounds.get_x();
    let by: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width();
    let bh: f32 = bounds.get_height();
    let lower_name: String = file_name.to_ascii_lowercase();
    let ext_lower: String = Path::new(&lower_name)
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_string();
    let is_rust: bool = matches_ext_slice(&ext_lower, &EXP_EXT_RUST);
    let is_config: bool = matches_ext_slice(&ext_lower, &EXP_EXT_CONFIG)
        || matches_ext_slice(&lower_name, &EXP_SPECIAL_CONFIG_NAMES);
    let is_doc: bool = matches_ext_slice(&ext_lower, &EXP_EXT_DOCS)
        || matches_ext_slice(&lower_name, &EXP_SPECIAL_DOC_NAMES);
    let is_script: bool = matches_ext_slice(&ext_lower, &EXP_EXT_SCRIPT);
    let is_web: bool = matches_ext_slice(&ext_lower, &EXP_EXT_WEB);
    let is_code: bool = matches_ext_slice(&ext_lower, &EXP_EXT_CODE);
    let is_image: bool = matches_ext_slice(&ext_lower, &EXP_EXT_IMAGE);
    let accent: Color = if is_dimmed {
        vsc.get_git_ignored()
    } else if is_rust {
        pal.get_warning()
    } else if is_config {
        pal.get_primary()
    } else if is_script {
        pal.get_success()
    } else if is_web || is_code {
        pal.get_primary()
    } else if is_image {
        pal.get_warning()
    } else if is_doc {
        pal.get_foreground()
    } else {
        vsc.get_muted_fg()
    };
    let sheet_x: f32 = bx + 2.5;
    let sheet_y: f32 = by + 1.5;
    let sheet_w: f32 = (bw - 5.0).max(7.0);
    let sheet_h: f32 = (bh - 3.0).max(9.0);
    let sheet_bg: Color = accent.with_alpha(if is_dimmed { 28 } else { 42 });
    let sheet_border: Color = accent.with_alpha(if is_dimmed { 145 } else { 225 });
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(sheet_x, sheet_y, sheet_w, sheet_h),
        color: sheet_bg,
        radius: CornerRadius::all(2.0),
        border: Border::new(1.1, sheet_border),
    });
    let cx: f32 = sheet_x + sheet_w * 0.5;
    let cy: f32 = sheet_y + sheet_h * 0.52;
    if is_rust {
        dl.push(DrawCommand::Circle {
            center: Point::new(cx, cy),
            radius: (sheet_w * 0.28).max(2.6),
            color: sheet_border,
        });
        dl.push(DrawCommand::Circle {
            center: Point::new(cx, cy),
            radius: (sheet_w * 0.13).max(1.2),
            color: vsc.get_sidebar_bg(),
        });
    } else if is_config {
        let y1: f32 = sheet_y + sheet_h * 0.36;
        let y2: f32 = sheet_y + sheet_h * 0.66;
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.2, y1),
            to: Point::new(sheet_x + sheet_w - 2.2, y1),
            color: sheet_border,
            width: 1.1,
        });
        dl.push(DrawCommand::Circle {
            center: Point::new(sheet_x + sheet_w * 0.36, y1),
            radius: 1.5,
            color: sheet_border,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.2, y2),
            to: Point::new(sheet_x + sheet_w - 2.2, y2),
            color: sheet_border,
            width: 1.1,
        });
        dl.push(DrawCommand::Circle {
            center: Point::new(sheet_x + sheet_w * 0.66, y2),
            radius: 1.5,
            color: sheet_border,
        });
    } else if is_script {
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.4, cy - 2.2),
            to: Point::new(cx - 0.2, cy),
            color: sheet_border,
            width: 1.2,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(cx - 0.2, cy),
            to: Point::new(sheet_x + 2.4, cy + 2.2),
            color: sheet_border,
            width: 1.2,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(cx + 0.8, cy + 2.0),
            to: Point::new(sheet_x + sheet_w - 2.2, cy + 2.0),
            color: sheet_border,
            width: 1.2,
        });
    } else if is_web || is_code {
        dl.push(DrawCommand::Line {
            from: Point::new(cx - 1.2, cy - 2.3),
            to: Point::new(sheet_x + 2.2, cy),
            color: sheet_border,
            width: 1.1,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.2, cy),
            to: Point::new(cx - 1.2, cy + 2.3),
            color: sheet_border,
            width: 1.1,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(cx + 1.2, cy - 2.3),
            to: Point::new(sheet_x + sheet_w - 2.2, cy),
            color: sheet_border,
            width: 1.1,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + sheet_w - 2.2, cy),
            to: Point::new(cx + 1.2, cy + 2.3),
            color: sheet_border,
            width: 1.1,
        });
    } else if is_image {
        dl.push(DrawCommand::Circle {
            center: Point::new(sheet_x + sheet_w * 0.34, sheet_y + sheet_h * 0.34),
            radius: 1.4,
            color: sheet_border,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.0, sheet_y + sheet_h - 2.4),
            to: Point::new(cx, cy + 0.2),
            color: sheet_border,
            width: 1.1,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(cx, cy + 0.2),
            to: Point::new(sheet_x + sheet_w - 2.0, sheet_y + sheet_h - 2.4),
            color: sheet_border,
            width: 1.1,
        });
    } else {
        let l1_y: f32 = sheet_y + sheet_h * 0.34;
        let l2_y: f32 = sheet_y + sheet_h * 0.54;
        let l3_y: f32 = sheet_y + sheet_h * 0.74;
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.4, l1_y),
            to: Point::new(sheet_x + sheet_w - 2.4, l1_y),
            color: sheet_border,
            width: 1.0,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.4, l2_y),
            to: Point::new(sheet_x + sheet_w - 2.4, l2_y),
            color: sheet_border,
            width: 1.0,
        });
        dl.push(DrawCommand::Line {
            from: Point::new(sheet_x + 2.4, l3_y),
            to: Point::new(sheet_x + sheet_w * 0.66, l3_y),
            color: sheet_border,
            width: 1.0,
        });
    }
}

/// Mounts compiled-in pure-Rust GPU vector Explorer tree rows with zero external disk icon dependencies, vertical indent guides, vector chevrons, file-type icons, and Git status badges.
///
/// # Arguments
///
/// - `&[EuvVscodeExplorerRow]` - Flattened visible Explorer rows in display order.
/// - `Option<&str>` - Workspace-relative path of the currently selected file or folder.
/// - `ThemePalette` - Live theme palette for semantic vector icon colors.
/// - `VscodeExplorerPalette` - Resolved Eva Explorer palette.
/// - `OnClick` - Callback invoked with `(rel_path, is_dir)` when the user clicks a row.
///
/// # Returns
///
/// - `Vec<NodeId>` - Mounted Explorer row handles ready for the scrollable tree column.
#[cfg(target_arch = "wasm32")]
#[must_use]
fn mount_builtin_explorer_rows<OnClick>(
    rows: &[EuvVscodeExplorerRow],
    selected_path: Option<&str>,
    pal: ThemePalette,
    palette: VscodeExplorerPalette,
    on_row_click: OnClick,
) -> Vec<NodeId>
where
    OnClick: Fn(&str, bool) + Clone + 'static,
{
    let scene_handle: SceneHandle = Context::current().get_scene().clone();
    let mut out: Vec<NodeId> = Vec::with_capacity(rows.len());
    for row_data in rows {
        let rel_path: String = row_data.get_rel_path().clone();
        let display_name: String = row_data.get_display_name().clone();
        let parent_dir: String = row_data.get_parent_dir().clone();
        let depth: usize = row_data.get_depth();
        let is_dir: bool = row_data.get_is_dir();
        let is_expanded: bool = row_data.get_is_expanded();
        let git_status: VscodeGitStatus = row_data.get_git_status();
        let is_selected: bool = selected_path == Some(rel_path.as_str());
        let clamped_depth: usize = depth.min(VSCODE_EXPLORER_MAX_INDENT_DEPTH);
        let indent_w: f32 =
            VSCODE_EXPLORER_BASE_PAD_LEFT + (clamped_depth as f32) * VSCODE_EXPLORER_INDENT_STEP;
        let row_bg: Color = if is_selected {
            palette.get_inactive_sel_bg()
        } else {
            COLOR_TRANSPARENT
        };
        let effective_row_bg: Color = if is_selected {
            palette.get_inactive_sel_bg()
        } else {
            palette.get_sidebar_bg()
        };
        let label_fg: Color = if git_status != VscodeGitStatus::Clean {
            palette.color_for_git_status(git_status)
        } else if is_selected {
            palette.get_active_fg()
        } else {
            palette.get_row_fg()
        };
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Start)
            Space::Padding(Edges::new(0.0, 6.0, 0.0, 0.0))
            Paint::Radius(Length::Number(VSCODE_EXPLORER_ROW_RADIUS))
            Paint::Background(row_bg)
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Text::SelectMode(TextSelectMode::None)
            Flex::Shrink(FlexFactor::None)
        };
        let indent_style: Style = style! {
            Width::Size(Length::Number(indent_w))
            Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let guide_color: Color = palette.get_indent_guide();
        let paint_guides = move |bounds: Rect, dl: &mut DisplayList| {
            VscodeIconTheme::draw_indent_guides(depth, bounds, dl, guide_color);
        };
        let chevron_style: Style = style! {
            Width::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Height::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Space::Margin(Edges::new(0.0, VSCODE_EXPLORER_CHEVRON_GAP, 0.0, 0.0))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Interact::PointerEvents(PointerEvents::None)
        };
        let chevron_color: Color = if git_status.is_dimmed() {
            palette.get_git_ignored()
        } else {
            palette.get_chevron_fg()
        };
        let chevron_node: NodeId = if is_dir {
            let paint_chevron = move |bounds: Rect, dl: &mut DisplayList| {
                EuvIcon::draw_disclosure_chevron(is_expanded, bounds, dl, chevron_color);
            };
            view! {
                canvas {
                    style: chevron_style
                    painter: paint_chevron
                }
            }
        } else {
            view! {
                view {
                    style: chevron_style
                }
            }
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Height::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Space::Margin(Edges::new(0.0, VSCODE_EXPLORER_ICON_GAP, 0.0, 0.0))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Interact::PointerEvents(PointerEvents::None)
        };
        let icon_name: String = display_name.clone();
        let is_dimmed: bool = git_status.is_dimmed();
        let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
            if is_dir {
                draw_builtin_folder_icon(is_expanded, is_dimmed, bounds, dl, pal, palette);
            } else {
                draw_builtin_file_icon(&icon_name, is_dimmed, bounds, dl, pal, palette);
            }
        };
        let label_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(VSCODE_EXPLORER_FONT_SIZE))
            Text::Weight(FontWeight::Normal)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::None)
            Text::Color(label_fg)
            Interact::PointerEvents(PointerEvents::None)
        };
        let label_node: NodeId = view! {
            text {
                style: label_style
                { display_name }
            }
        };
        let parent_node_opt: Option<NodeId> = if parent_dir.is_empty() {
            None
        } else {
            let parent_style: Style = style! {
                Text::Size(Length::Number(VSCODE_EXPLORER_HEADER_FONT_SIZE))
                Text::Weight(FontWeight::Normal)
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::SelectMode(TextSelectMode::None)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Margin(Edges::new(0.0, 4.0, 0.0, 6.0))
                Text::Color(palette.get_muted_fg())
                Interact::PointerEvents(PointerEvents::None)
            };
            Some(view! {
                text {
                    style: parent_style
                    { parent_dir }
                }
            })
        };
        let git_trailing_opt: Option<NodeId> = if is_dir && git_status.has_folder_dot() {
            let raw_git_col: Color = palette.color_for_git_status(git_status);
            let dot_col: Color = ThemeTokens::blend_over(
                raw_git_col.with_alpha(VSCODE_EXPLORER_DOT_ALPHA),
                effective_row_bg,
            );
            let dot_style: Style = style! {
                Width::Size(Length::Number(VSCODE_EXPLORER_BADGE_SLOT_W))
                Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let paint_dot = move |bounds: Rect, dl: &mut DisplayList| {
                dl.push(DrawCommand::Circle {
                    center: Point::new(
                        bounds.get_x() + bounds.get_width() - 5.0,
                        bounds.get_y() + bounds.get_height() * 0.5,
                    ),
                    radius: VSCODE_EXPLORER_DOT_SIZE * 0.5,
                    color: dot_col,
                });
            };
            Some(view! {
                canvas {
                    style: dot_style
                    painter: paint_dot
                }
            })
        } else if !is_dir {
            git_status.badge_label().map(|badge_str: &'static str| {
                let badge_col: Color = palette.color_for_git_status(git_status);
                let badge_style: Style = style! {
                    Width::Min(Length::Number(VSCODE_EXPLORER_BADGE_SLOT_W))
                    Text::Size(Length::Number(VSCODE_EXPLORER_BADGE_FONT_SIZE))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Align(TextAlign::Right)
                    Text::SelectMode(TextSelectMode::None)
                    Flex::Shrink(FlexFactor::None)
                    Text::Color(badge_col)
                    Interact::PointerEvents(PointerEvents::None)
                };
                view! {
                    text {
                        style: badge_style
                        { badge_str }
                    }
                }
            })
        } else {
            None
        };
        let click_cb: OnClick = on_row_click.clone();
        let click_path: String = rel_path.clone();
        let on_click = move |_event: &Event| {
            click_cb(&click_path, is_dir);
        };
        let row_id: NodeId = view! {
            row {
                style: row_style
                role: A11yRole::Button
                a11y_label: rel_path
                on_click: on_click
                canvas {
                    style: indent_style
                    painter: paint_guides
                }
                { chevron_node }
                canvas {
                    style: icon_style
                    painter: paint_icon
                }
                { label_node }
            }
        };
        let mut hov_paint: PaintStyle = row_style.get_paint();
        let _: &mut PaintStyle = hov_paint.set_background(Some(palette.get_hover_bg()));
        scene_handle.with_write(
            |tree: &mut SceneTree| {
                if let Some(parent_node) = parent_node_opt {
                    tree.append_child(row_id, parent_node);
                }
                if let Some(git_node) = git_trailing_opt {
                    tree.append_child(row_id, git_node);
                }
                if let Some(scene_node) = tree.get_node_mut(row_id) {
                    let _: &mut SceneNode = scene_node.set_hover_style(Some(hov_paint));
                }
            },
            (),
        );
        out.push(row_id);
    }
    out
}

/// Mounts the VS Code-style Explorer directory tree pane backed by 100% compiled-in pure-Rust GPU vector file/folder icons, direct OS native directory switching on `Switch`, and live Git decorations.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Explorer tree pane handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_code_tree_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        CodeTreePane {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the VS Code Explorer file tree pane backing [`CodeTreePane`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted file tree pane handle.
#[must_use]
pub(crate) fn render_code_tree_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let tree_sig: Signal<FileTreeNode> = state.get_workspace_tree();
    let git_sig: Signal<BTreeMap<String, VscodeGitStatus>> = state.get_git_statuses();
    let expanded_sig: Signal<BTreeSet<String>> = state.get_expanded_dirs();
    let filter_sig: Signal<String> = state.get_tree_filter_query();
    let selected_path_sig: Signal<Option<String>> = state.get_selected_file_path();
    let ws_path_sig: Signal<String> = state.get_workspace_path();
    let exp_locale_sig: Signal<AppLocale> = state.get_active_locale();
    let st_pane: AgentClientState = state.clone();
    let build_explorer_content = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = theme_sig.get();
        let mode: ThemeMode = live_tok.get_mode();
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let surface_bg: Color = lp.get_background();
        let vsc: VscodeExplorerPalette =
            VscodeExplorerPalette::eva_defaults(mode).with_surface_bg(surface_bg, mode);
        let exp_loc: AppLocale = exp_locale_sig.get();
        let st_refresh: AgentClientState = st_pane.clone();
        let on_refresh = move |_: &Event| {
            st_refresh.refresh_workspace_tree();
        };
        let refresh_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Refresh,
            t(exp_loc, I18N_KEY_EXPLORER_BTN_REFRESH),
            SHELL_ICON_BTN_SIZE_PX,
            live_tok,
            on_refresh,
        );
        let top_title_style: Style = style! {
            Text::Size(Length::Number(VSCODE_EXPLORER_HEADER_FONT_SIZE))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(vsc.get_section_fg())
            Text::Overflow(TextOverflow::Clip)
        };
        let actions_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(4.0))
            Flex::Shrink(FlexFactor::None)
        };
        let top_bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(EXP_TOP_BAR_HEIGHT_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Padding(Edges::new(0.0, 8.0, 0.0, 12.0))
            Paint::Background(vsc.get_sidebar_bg())
            Flex::Shrink(FlexFactor::None)
        };
        let exp_title: &str = t(exp_loc, I18N_KEY_EXPLORER_TITLE);
        let top_bar: NodeId = view! {
            row {
                style: top_bar_style
                text {
                    style: top_title_style
                    { exp_title }
                }
                row {
                    style: actions_style
                    { refresh_btn }
                }
            }
        };
        let section_icon_style: Style = style! {
            Width::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Height::Size(Length::Number(VSCODE_EXPLORER_ICON_SIZE))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let sec_folder_raster: Option<VscodeRasterIcon> =
            agent_embedded_vscode_folder_raster_icon("", true, true, mode, false);
        let paint_sec_folder = move |bounds: Rect, dl: &mut DisplayList| {
            if let Some(icon) = &sec_folder_raster {
                dl.push(DrawCommand::SharedImage {
                    rect: bounds,
                    opacity: 1.0,
                    width: icon.get_width(),
                    height: icon.get_height(),
                    pixels: icon.get_pixels().clone(),
                    radius: CornerRadius::all(0.0),
                });
            } else {
                let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(live_tok);
                let cur_mode: ThemeMode = cur_tok.get_mode();
                let cur_pal: ThemePalette = cur_tok.get_palette();
                let cur_vsc: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(cur_mode)
                    .with_surface_bg(cur_pal.get_background(), cur_mode);
                draw_builtin_folder_icon(true, false, bounds, dl, cur_pal, cur_vsc);
            }
        };
        let build_ws_name = move || -> Vec<NodeId> {
            let cur_path: String = ws_path_sig.get();
            let ws_upper: String = workspace_chip_label(&cur_path).to_ascii_uppercase();
            let section_title_style: Style = style! {
                Text::Size(Length::Number(VSCODE_EXPLORER_HEADER_FONT_SIZE))
                Text::Weight(FontWeight::Bold)
                Text::Color(vsc.get_section_fg())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Interact::PointerEvents(PointerEvents::None)
            };
            let title_node: NodeId = view! {
                text {
                    style: section_title_style
                    { ws_upper }
                }
            };
            vec![title_node]
        };
        let ws_name_host_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
        };
        let ws_name_host: NodeId = view! {
            row {
                style: ws_name_host_style
                bind_children: build_ws_name
            }
        };
        let switch_pill_style: Style = style! {
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(EXP_SWITCH_PILL_H))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let switch_pill_txt_style: Style = style! {
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(vsc.get_muted_fg())
            Text::Overflow(TextOverflow::Clip)
            Interact::PointerEvents(PointerEvents::None)
        };
        let st_switch: AgentClientState = st_pane.clone();
        let on_switch_workspace = move |_: &Event| {
            st_switch.pick_workspace_directory_native();
        };
        let section_hdr_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(VSCODE_EXPLORER_ROW_HEIGHT + 8.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(6.0))
            Space::Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
            Paint::Background(vsc.get_section_bg())
            Paint::Border(Border::new(1.0, vsc.get_border()))
            Interact::Cursor(CursorIcon::Pointer)
            Flex::Shrink(FlexFactor::None)
        };
        let section_hdr_hover: Style = style! {
            Paint::Background(lp.get_accent())
            Paint::Border(Border::new(1.0, vsc.get_border()))
        };
        let switch_lbl: &str = t(exp_loc, I18N_KEY_EXPLORER_SWITCH);
        let section_header: NodeId = view! {
            row {
                style: section_hdr_style
                role: A11yRole::Button
                a11y_label: t(exp_loc, I18N_KEY_EXPLORER_A11Y_SWITCH_WS).to_string()
                on_click: on_switch_workspace
                canvas {
                    style: section_icon_style
                    painter: paint_sec_folder
                }
                { ws_name_host }
                row {
                    style: switch_pill_style
                    text {
                        style: switch_pill_txt_style
                        { switch_lbl }
                    }
                }
            }
        };
        let hdr_hover_paint: PaintStyle = section_hdr_hover.get_paint();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(section_header) {
                    let _: &mut SceneNode = node.set_hover_style(Some(hdr_hover_paint));
                }
            },
            (),
        );
        let filter_icon_fg: Color = lp.get_muted_foreground();
        let filter_icon_style: Style = style! {
            Width::Size(Length::Number(EXP_SEARCH_ICON_SIZE_PX))
            Height::Size(Length::Number(EXP_SEARCH_ICON_SIZE_PX))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let paint_filter_search = move |bounds: Rect, dl: &mut DisplayList| {
            let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(live_tok);
            let fg: Color = UiThemeState::remap_color(filter_icon_fg, live_tok, cur_tok);
            draw_app_icon_glyph(AppIconGlyph::Search, bounds, dl, fg);
        };
        let filter_search_icon: NodeId = view! {
            canvas {
                style: filter_icon_style
                painter: paint_filter_search
            }
        };
        let filter_input: NodeId = view! {
            EuvInput {
                value: st_pane.get_tree_filter_query()
                placeholder: t(exp_loc, I18N_KEY_EXPLORER_FILTER).to_string()
                leading: filter_search_icon
                tokens: live_tok
            }
        };
        let filter_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
            Paint::Background(vsc.get_sidebar_bg())
            Flex::Shrink(FlexFactor::None)
        };
        let filter_bar: NodeId = view! {
            column {
                style: filter_wrap_style
                { filter_input }
            }
        };
        let hairline_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Paint::Background(vsc.get_border())
            Flex::Shrink(FlexFactor::None)
        };
        let top_hairline: NodeId = view! {
            view {
                style: hairline_style
            }
        };
        let mounted_tree_rows: Rc<RefCell<Vec<(String, NodeId)>>> =
            Rc::new(RefCell::new(Vec::new()));
        let mounted_rows_build: Rc<RefCell<Vec<(String, NodeId)>>> = Rc::clone(&mounted_tree_rows);
        let mounted_sel_bg: Color = vsc.get_inactive_sel_bg();
        let prev_sel_path: Rc<RefCell<Option<String>>> =
            Rc::new(RefCell::new(selected_path_sig.get_untracked()));
        let prev_sel_build: Rc<RefCell<Option<String>>> = Rc::clone(&prev_sel_path);
        let st_rows: AgentClientState = st_pane.clone();
        let build_tree_rows = move || -> Vec<NodeId> {
            let is_empty_tree: bool = tree_sig.with_ref(|root_node: &FileTreeNode| {
                root_node.get_name().is_empty() && root_node.get_children().is_empty()
            });
            if is_empty_tree {
                if let Ok(mut slot) = mounted_rows_build.try_borrow_mut() {
                    slot.clear();
                }
                let empty: NodeId = view! {
                    EuvEmpty {
                        title: t(exp_loc, I18N_KEY_EXPLORER_EMPTY_WORKSPACE).to_string()
                        description: t(exp_loc, I18N_KEY_EXPLORER_EMPTY_DESC).to_string()
                        tokens: live_tok
                    }
                };
                return vec![empty];
            }
            let active_sel: Option<String> = selected_path_sig.get_untracked();
            if let Ok(mut prev_slot) = prev_sel_build.try_borrow_mut() {
                *prev_slot = active_sel.clone();
            }
            let flat_rows: Vec<CodeTreeVisibleRow> =
                tree_sig.with_ref(|root_node: &FileTreeNode| {
                    expanded_sig.with_ref(|expanded: &BTreeSet<String>| {
                        filter_sig.with_ref(|query: &String| {
                            flatten_visible_tree_rows(root_node, expanded, query)
                        })
                    })
                });
            if flat_rows.is_empty() {
                if let Ok(mut slot) = mounted_rows_build.try_borrow_mut() {
                    slot.clear();
                }
                let no_match_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Color(vsc.get_muted_fg())
                    Space::Padding(Edges::all(SPACE_SM))
                };
                let no_match_lbl: &str = t(exp_loc, I18N_KEY_EXPLORER_NO_MATCHES);
                let no_match: NodeId = view! {
                    text {
                        style: no_match_style
                        { no_match_lbl }
                    }
                };
                return vec![no_match];
            }
            let vscode_rows: Vec<EuvVscodeExplorerRow> =
                git_sig.with_ref(|git_map: &BTreeMap<String, VscodeGitStatus>| {
                    flat_rows
                        .into_iter()
                        .map(|entry: CodeTreeVisibleRow| {
                            let rel: String = entry.get_rel_path().clone();
                            let status: VscodeGitStatus =
                                git_map.get(&rel).copied().unwrap_or(VscodeGitStatus::Clean);
                            EuvVscodeExplorerRow::new(
                                rel,
                                entry.get_display_name().clone(),
                                entry.get_parent_dir().clone(),
                                entry.get_depth(),
                                entry.get_is_dir(),
                                entry.get_is_expanded(),
                                status,
                            )
                        })
                        .collect()
                });
            let st_click: AgentClientState = st_rows.clone();
            let row_nodes: Vec<NodeId> = {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    agent_materialize_embedded_vscode_icons_for_rows(&vscode_rows, mode);
                    let icon_theme: Arc<VscodeIconTheme> = agent_embedded_vscode_icon_theme();
                    VscodeIconTheme::mount_explorer_rows(
                        &vscode_rows,
                        active_sel.as_deref(),
                        mode,
                        vsc,
                        icon_theme.as_ref(),
                        move |path: &str, is_dir: bool| {
                            if is_dir {
                                st_click.toggle_tree_dir(path);
                            } else {
                                st_click.open_file_preview(path);
                            }
                        },
                    )
                }
                #[cfg(target_arch = "wasm32")]
                {
                    mount_builtin_explorer_rows(
                        &vscode_rows,
                        active_sel.as_deref(),
                        lp,
                        vsc,
                        move |path: &str, is_dir: bool| {
                            if is_dir {
                                st_click.toggle_tree_dir(path);
                            } else {
                                st_click.open_file_preview(path);
                            }
                        },
                    )
                }
            };
            if let Ok(mut slot) = mounted_rows_build.try_borrow_mut() {
                slot.clear();
                slot.reserve(vscode_rows.len().min(row_nodes.len()));
                for (row_meta, node_id) in vscode_rows.iter().zip(row_nodes.iter().copied()) {
                    slot.push((row_meta.get_rel_path().clone(), node_id));
                }
            }
            row_nodes
        };
        let tree_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::new(2.0, VSCODE_EXPLORER_ROW_INSET_X, 4.0, VSCODE_EXPLORER_ROW_INSET_X))
            Paint::Background(vsc.get_sidebar_bg())
            Flex::Shrink(FlexFactor::None)
        };
        let tree_list: NodeId = view! {
            column {
                style: tree_col_style
                bind_children: build_tree_rows
            }
        };
        let ctx_sel: Context = Context::current();
        let scene_sel: SceneHandle = ctx_sel.get_scene().clone();
        let rows_sel: Rc<RefCell<Vec<(String, NodeId)>>> = Rc::clone(&mounted_tree_rows);
        let prev_sel_eff: Rc<RefCell<Option<String>>> = Rc::clone(&prev_sel_path);
        let (sel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_sel: Option<String> = selected_path_sig.get();
                let old_sel: Option<String> = prev_sel_eff.try_borrow_mut().ok().and_then(
                    |mut slot: RefMut<'_, Option<String>>| {
                        let prev: Option<String> = slot.clone();
                        *slot = next_sel.clone();
                        prev
                    },
                );
                if old_sel == next_sel {
                    return;
                }
                let Ok(rows_ref) = rows_sel.try_borrow() else {
                    return;
                };
                if rows_ref.is_empty() {
                    return;
                }
                scene_sel.with_write(
                    |tree: &mut SceneTree| {
                        for (rel_path, node_id) in rows_ref.iter() {
                            let was_selected: bool = old_sel.as_deref() == Some(rel_path.as_str());
                            let is_now_selected: bool =
                                next_sel.as_deref() == Some(rel_path.as_str());
                            if was_selected == is_now_selected {
                                continue;
                            }
                            if let Some(scene_node) = tree.get_node_mut(*node_id) {
                                let bg: Color = if is_now_selected {
                                    mounted_sel_bg
                                } else {
                                    COLOR_TRANSPARENT
                                };
                                let _: &mut PaintStyle = scene_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg));
                                tree.mark_dirty(*node_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx_sel.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(tree_list, sel_scope);
            },
            (),
        );
        let footer_hairline: NodeId = view! {
            view {
                style: hairline_style
            }
        };
        let build_footer_path = move || -> Vec<NodeId> {
            let footer_text: String = selected_path_sig
                .get()
                .filter(|s: &String| !s.is_empty())
                .unwrap_or_else(|| t(exp_loc, I18N_KEY_EXPLORER_FOOTER).to_string());
            let txt_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.0))
                Text::Color(vsc.get_muted_fg())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let node: NodeId = view! {
                text {
                    style: txt_style
                    { footer_text }
                }
            };
            vec![node]
        };
        let footer_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(24.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(0.0, 8.0, 0.0, 10.0))
            Paint::Background(vsc.get_sidebar_bg())
            Flex::Shrink(FlexFactor::None)
        };
        let footer_bar: NodeId = view! {
            row {
                style: footer_style
                bind_children: build_footer_path
            }
        };
        let safe_bottom_exp: f32 = Context::current()
            .get_safe_area()
            .get()
            .get_bottom()
            .max(0.0);
        let inner_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Percent(100.0))
            Space::Padding(Edges::new(0.0, 0.0, safe_bottom_exp, 0.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(vsc.get_sidebar_bg())
            Flex::Shrink(FlexFactor::None)
        };
        let inner_pane_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(vsc.get_sidebar_bg())
            Layout::Overflow(Overflow::Scroll)
        };
        let inner_pane: NodeId = view! {
            scroll {
                style: inner_pane_style
                column {
                    style: inner_col_style
                    { top_bar }
                    { section_header }
                    { filter_bar }
                    { top_hairline }
                    { tree_list }
                    { footer_hairline }
                    { footer_bar }
                }
            }
        };
        vec![inner_pane]
    };
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let outer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: outer_style
            bind_children: build_explorer_content
        }
    }
}

/// Mounts the VS Code-style full-height read-only Code & Git Diff editor pane reused directly to the right of the File Tree on Desktop/Tablet and full-screen on Mobile.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when mounted inside the Mobile direct full-screen view.
///
/// # Returns
///
/// - `NodeId` - Mounted full-height read-only code editor surface handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_code_editor_surface(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_mobile: bool,
) -> NodeId {
    view! {
        CodeEditorSurface {
            state: state.clone()
            tokens: tokens
            is_mobile: is_mobile
        }
    }
}

/// Appends a single trailing ASCII space to lines containing `\` and ending with a multi-byte UTF-8 character so `euv-ui` 0.72.0 never slices mid-character in unterminated string escapes.
///
/// # Arguments
///
/// - `&str` - Raw preview source text.
///
/// # Returns
///
/// - `String` - Preview text safe for `EuvCodeBlock` syntax highlighting.
#[must_use]
pub(crate) fn sanitize_code_preview_utf8_boundaries(raw: &str) -> String {
    if !raw.contains('\\') || raw.is_ascii() {
        return raw.to_string();
    }
    raw.split('\n')
        .map(|line: &str| {
            let trimmed: &str = line.trim_end_matches('\r');
            if trimmed.contains('\\')
                && trimmed
                    .chars()
                    .next_back()
                    .is_some_and(|ch: char| ch.len_utf8() > 1)
            {
                format!("{trimmed} ")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// Formats a byte count into a concise human-readable unit string (`B`, `KiB`, or `MiB`).
///
/// # Arguments
///
/// - `u64` - Raw byte length.
///
/// # Returns
///
/// - `String` - Formatted byte label.
#[must_use]
fn format_preview_byte_label(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        let mib: f64 = bytes as f64 / (1024.0 * 1024.0);
        format!("{mib:.1} {EXP_BYTES_UNIT_MIB}")
    } else if bytes >= 1024 {
        let kib: f64 = bytes as f64 / 1024.0;
        format!("{kib:.1} {EXP_BYTES_UNIT_KIB}")
    } else {
        format!("{bytes} {EXP_BYTES_UNIT_B}")
    }
}

/// Returns the longest valid UTF-8 prefix of `raw` whose byte length is at most `max_bytes`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string slice.
/// - `usize` - Maximum prefix length in UTF-8 bytes.
///
/// # Returns
///
/// - `&str` - Valid UTF-8 prefix slice bounded by `max_bytes`.
#[must_use]
fn clip_utf8_prefix_bytes(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end: usize = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    raw.get(..end).unwrap_or("")
}

/// Bounds a raw preview string by line count, total bytes, and per-line byte length on valid UTF-8 boundaries, then sanitizes trailing escape edges for `EuvCodeBlock`.
///
/// # Arguments
///
/// - `&str` - Raw preview source text.
///
/// # Returns
///
/// - `(String, bool, usize, bool)` - Tuple of `(bounded_code, truncated, shown_lines, any_line_clipped)`.
#[must_use]
pub(crate) fn bound_code_preview_for_render(raw: &str) -> (String, bool, usize, bool) {
    let mut out_lines: Vec<String> = Vec::new();
    let mut emitted_bytes: usize = 0;
    let mut truncated: bool = false;
    let mut any_line_clipped: bool = false;
    for raw_line in raw.split('\n') {
        if out_lines.len() >= EXP_PREVIEW_MAX_LINES {
            truncated = true;
            break;
        }
        let clipped_line: String = if raw_line.len() > EXP_PREVIEW_MAX_LINE_BYTES {
            any_line_clipped = true;
            let prefix: &str = clip_utf8_prefix_bytes(raw_line, EXP_PREVIEW_MAX_LINE_BYTES);
            format!("{prefix}{EXP_PREVIEW_LINE_CLIP_SUFFIX}")
        } else {
            raw_line.to_string()
        };
        let extra_bytes: usize = clipped_line.len() + usize::from(!out_lines.is_empty());
        if emitted_bytes + extra_bytes > EXP_PREVIEW_MAX_BYTES {
            if out_lines.is_empty() {
                let first_cap: usize = EXP_PREVIEW_MAX_BYTES.min(EXP_PREVIEW_MAX_LINE_BYTES);
                let prefix: &str = clip_utf8_prefix_bytes(raw_line, first_cap);
                out_lines.push(format!("{prefix}{EXP_PREVIEW_LINE_CLIP_SUFFIX}"));
                any_line_clipped = true;
            }
            truncated = true;
            break;
        }
        emitted_bytes += extra_bytes;
        out_lines.push(clipped_line);
    }
    let shown_lines: usize = out_lines.len().max(1);
    let joined: String = out_lines.join("\n");
    let safe_code: String = sanitize_code_preview_utf8_boundaries(&joined);
    (safe_code, truncated, shown_lines, any_line_clipped)
}

/// Renders a slim localized preview banner (truncation or clipped-line notice) above the code viewer.
///
/// # Arguments
///
/// - `&str` - Localized banner text.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted banner node handle.
#[must_use]
fn mount_preview_notice_banner(message: &str, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
        Paint::Background(pal.get_muted())
        Flex::Shrink(FlexFactor::None)
    };
    let text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_muted_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let msg_owned: String = message.to_string();
    view! {
        row {
            style: bar_style
            text {
                style: text_style
                { msg_owned }
            }
        }
    }
}

/// Renders a compact top close bar paired with a localized `EuvEmpty` state inside the Code Viewer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when rendered inside the compact mobile full-screen sheet.
/// - `&str` - Localized heading text.
/// - `&str` - Localized description text.
///
/// # Returns
///
/// - `Vec<NodeId>` - Header bar and empty-state card nodes.
#[must_use]
fn mount_code_viewer_empty_nodes(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_mobile: bool,
    title: &str,
    description: &str,
) -> Vec<NodeId> {
    let lp: ThemePalette = tokens.get_palette();
    let stage_loc: AppLocale = state.active_locale_untracked();
    let st_close: AgentClientState = state.clone();
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        t(stage_loc, I18N_KEY_EXPLORER_CLOSE),
        SHELL_ICON_BTN_SIZE_PX,
        tokens,
        move |_: &Event| {
            st_close.close_overlay(OverlayLayer::CodeViewer);
        },
    );
    let hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(if is_mobile { EXP_CODE_HDR_MOBILE_H } else { EXP_CODE_HDR_DESKTOP_H }))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::End)
        Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
        Paint::Background(lp.get_card())
        Flex::Shrink(FlexFactor::None)
    };
    let empty: NodeId = view! {
        EuvEmpty {
            title: title.to_string()
            description: description.to_string()
            tokens: tokens
        }
    };
    vec![
        view! {
            row {
                style: hdr_style
                { close_btn }
            }
        },
        empty,
    ]
}

/// Renders the code viewer and editor surface backing [`CodeEditorSurface`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when rendered inside a compact mobile sheet.
///
/// # Returns
///
/// - `NodeId` - Mounted code editor surface handle.
#[must_use]
pub(crate) fn render_code_editor_surface(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_mobile: bool,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let mode_sig: Signal<CodeStageMode> = state.get_code_stage_mode();
    let diff_sig: Signal<Option<FileDiffPayload>> = state.get_latest_diff();
    let has_diff_changes_memo: Memo<bool> = Memo::new(move || {
        diff_sig.with_ref(|opt: &Option<FileDiffPayload>| {
            opt.as_ref()
                .is_some_and(|d: &FileDiffPayload| d.get_old_text() != d.get_new_text())
        })
    });
    let preview_sig: Signal<Option<FilePreviewPayload>> = state.get_file_preview();
    let stage_locale_sig: Signal<AppLocale> = state.get_active_locale();
    let st_content: AgentClientState = state.clone();
    let st_fallback: AgentClientState = state.clone();
    let body_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(0.0))
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let eb_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let mut boundary: EuvErrorBoundary =
        EuvErrorBoundary::new(EB_NAME_CODE_VIEWER.to_string(), init_tok)
            .content(move || {
                let st_stage: AgentClientState = st_content.clone();
                let build_stage_body = move || -> Vec<NodeId> {
                    let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
                    let lp: ThemePalette = live_tok.get_palette();
                    let stage_loc: AppLocale = stage_locale_sig.get();
                    let active_mode: CodeStageMode = mode_sig.get();
                    let has_changes: bool = has_diff_changes_memo.get();
                    let Some(preview) = preview_sig.get() else {
                        return mount_code_viewer_empty_nodes(
                            &st_stage,
                            live_tok,
                            is_mobile,
                            t(stage_loc, I18N_KEY_EXPLORER_EMPTY_TITLE),
                            t(stage_loc, I18N_KEY_EXPLORER_EMPTY_DESC),
                        );
                    };
                    if preview.get_language().as_str() == EXP_PREVIEW_BINARY_SENTINEL {
                        let byte_label: String = format_preview_byte_label(preview.get_size_bytes());
                        let desc: String = t_replace(
                            stage_loc,
                            I18N_KEY_EXPLORER_PREVIEW_BINARY_DESC,
                            &[
                                (I18N_PH_PATH, preview.get_rel_path().as_str()),
                                (I18N_PH_BYTES, byte_label.as_str()),
                            ],
                        );
                        return mount_code_viewer_empty_nodes(
                            &st_stage,
                            live_tok,
                            is_mobile,
                            t(stage_loc, I18N_KEY_EXPLORER_PREVIEW_BINARY_TITLE),
                            &desc,
                        );
                    }
                    if preview.get_language().as_str() == EXP_PREVIEW_ERROR_SENTINEL {
                        let localized_err: String =
                            I18nLabels::localize_runtime_error(stage_loc, preview.get_content());
                        let desc: String = t_replace(
                            stage_loc,
                            I18N_KEY_EXPLORER_PREVIEW_READ_ERROR_DESC,
                            &[
                                (I18N_PH_PATH, preview.get_rel_path().as_str()),
                                (I18N_PH_ERR, localized_err.as_str()),
                            ],
                        );
                        return mount_code_viewer_empty_nodes(
                            &st_stage,
                            live_tok,
                            is_mobile,
                            t(stage_loc, I18N_KEY_EXPLORER_PREVIEW_READ_ERROR_TITLE),
                            &desc,
                        );
                    }
                    match active_mode {
                        CodeStageMode::Preview => {
                            let (safe_code, render_truncated, shown_lines, any_line_clipped): (
                                String,
                                bool,
                                usize,
                                bool,
                            ) = bound_code_preview_for_render(preview.get_content());
                            let mut header_actions: Vec<EuvCodeBlockAction> = Vec::with_capacity(2);
                            if has_changes {
                                let st_diff_btn: AgentClientState = st_stage.clone();
                                header_actions.push(EuvCodeBlockAction::text(
                                    t(stage_loc, I18N_KEY_EXPLORER_DIFF).to_string(),
                                    move |_: &Event| {
                                        st_diff_btn.refresh_active_file_git_diff();
                                        let _: bool = st_diff_btn
                                            .get_code_stage_mode()
                                            .set_if_changed(CodeStageMode::Diff);
                                    },
                                ));
                            }
                            let st_close_preview: AgentClientState = st_stage.clone();
                            header_actions.push(EuvCodeBlockAction::icon(
                                EuvIconName::Close,
                                t(stage_loc, I18N_KEY_EXPLORER_CLOSE).to_string(),
                                move |_: &Event| {
                                    st_close_preview.close_overlay(OverlayLayer::CodeViewer);
                                },
                            ));
                            let mut out_nodes: Vec<NodeId> = Vec::with_capacity(3);
                            if render_truncated || preview.get_truncated() {
                                let lines_str: String = shown_lines.to_string();
                                let shown_bytes_str: String =
                                    format_preview_byte_label(safe_code.len() as u64);
                                let total_bytes_str: String =
                                    format_preview_byte_label(preview.get_size_bytes());
                                let trunc_msg: String = t_replace(
                                    stage_loc,
                                    I18N_KEY_EXPLORER_PREVIEW_TRUNCATED,
                                    &[
                                        (I18N_PH_LINES, lines_str.as_str()),
                                        (I18N_PH_BYTES, shown_bytes_str.as_str()),
                                        (I18N_PH_TOTAL, total_bytes_str.as_str()),
                                    ],
                                );
                                out_nodes.push(mount_preview_notice_banner(&trunc_msg, live_tok));
                            } else if any_line_clipped {
                                let limit_str: String =
                                    format_preview_byte_label(EXP_PREVIEW_MAX_LINE_BYTES as u64);
                                let clip_msg: String = t_replace(
                                    stage_loc,
                                    I18N_KEY_EXPLORER_PREVIEW_LINE_CLIPPED,
                                    &[(I18N_PH_BYTES, limit_str.as_str())],
                                );
                                out_nodes.push(mount_preview_notice_banner(&clip_msg, live_tok));
                            }
                            let code_block: NodeId = view! {
                                EuvCodeBlock {
                                    code: safe_code
                                    tokens: live_tok
                                    language: preview.get_language().clone()
                                    show_line_numbers: true
                                    show_collapse_button: false
                                    show_fullscreen_button: false
                                    header_actions: header_actions
                                    size_mode: EuvCodeBlockSizeMode::Fixed
                                    fill_height: true
                                }
                            };
                            let ctx_cb: Context = Context::current();
                            let reduced_stage: bool =
                                st_stage.get_reduced_motion().get_untracked();
                            ctx_cb.get_scene().with_write(
                                |tree: &mut SceneTree| {
                                    if let Some(cb_node) = tree.get_node_mut(code_block) {
                                        let _: &mut LayoutStyle = cb_node
                                            .get_mut_style()
                                            .get_mut_layout()
                                            .set_width(Length::Percent(100.0))
                                            .set_height(Length::Auto)
                                            .set_flex_grow(1.0)
                                            .set_flex_shrink(1.0)
                                            .set_flex_basis(Length::Number(0.0))
                                            .set_min_height(Length::Number(0.0));
                                        let _: &mut PaintStyle = cb_node
                                            .get_mut_style()
                                            .get_mut_paint()
                                            .set_radius(CornerRadius::all(0.0));
                                        tree.mark_dirty(code_block, DIRTY_LAYOUT | DIRTY_PAINT);
                                    }
                                    if !is_mobile {
                                        animate_tab_content_enter(tree, code_block, reduced_stage);
                                    }
                                },
                                (),
                            );
                            out_nodes.push(code_block);
                            out_nodes
                        }
                        CodeStageMode::Diff => {
                            let st_prev_btn: AgentClientState = st_stage.clone();
                            let preview_btn: NodeId = view! {
                                EuvButton {
                                    label: t(stage_loc, I18N_KEY_EXPLORER_CODE).to_string()
                                    tokens: live_tok
                                    outline()
                                    small()
                                    on_click: move |_: &Event| {
                                        let _: bool = st_prev_btn
                                            .get_code_stage_mode()
                                            .set_if_changed(CodeStageMode::Preview);
                                    }
                                }
                            };
                            let st_close_diff: AgentClientState = st_stage.clone();
                            let diff_close_btn: NodeId = mount_icon_action_btn(
                                AppIconGlyph::Close,
                                t(stage_loc, I18N_KEY_EXPLORER_CLOSE),
                                SHELL_ICON_BTN_SIZE_PX,
                                live_tok,
                                move |_: &Event| {
                                    st_close_diff.close_overlay(OverlayLayer::CodeViewer);
                                },
                            );
                            let diff_hdr_style: Style = style! {
                                Width::Size(Length::Percent(100.0))
                                Height::Size(Length::Number(if is_mobile { EXP_CODE_HDR_MOBILE_H } else { EXP_CODE_HDR_DESKTOP_H }))
                                Flex::Direction(FlexDirection::Row)
                                Flex::AlignItems(AlignItems::Center)
                                Flex::JustifyContent(JustifyContent::SpaceBetween)
                                Space::Gap(Length::Number(SPACE_SM))
                                Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                                Paint::Background(lp.get_card())
                                Flex::Shrink(FlexFactor::None)
                            };
                            let diff_hdr: NodeId = view! {
                                row {
                                    style: diff_hdr_style
                                    { preview_btn }
                                    { diff_close_btn }
                                }
                            };
                            let diff_div: NodeId = view! {
                                EuvDivider {
                                    tokens: live_tok
                                }
                            };
                            let Some(diff) = diff_sig.get() else {
                                let empty: NodeId = view! {
                                    EuvEmpty {
                                        title: t(stage_loc, I18N_KEY_EXPLORER_DIFF_EMPTY_TITLE).to_string()
                                        description: t(stage_loc, I18N_KEY_EXPLORER_DIFF_EMPTY_DESC).to_string()
                                        tokens: live_tok
                                    }
                                };
                                return vec![diff_hdr, diff_div, empty];
                            };
                            let diff_item_style: Style = style! {
                                Width::Size(Length::Percent(100.0))
                                Height::Min(Length::Number(0.0))
                                Flex::Grow(FlexFactor::One)
                                Flex::Shrink(FlexFactor::One)
                            };
                            let viewer: NodeId = view! {
                                EuvDiffViewer {
                                    old_text: diff.get_old_text().clone()
                                    new_text: diff.get_new_text().clone()
                                    tokens: live_tok
                                    old_title: format!(
                                        "{} ({})",
                                        t(stage_loc, I18N_KEY_COMMON_BEFORE),
                                        diff.get_rel_path()
                                    )
                                    new_title: format!(
                                        "{} ({})",
                                        t(stage_loc, I18N_KEY_COMMON_AFTER),
                                        diff.get_rel_path()
                                    )
                                    mode: DiffViewMode::Unified
                                    fill_height: true
                                    style: diff_item_style
                                }
                            };
                            vec![diff_hdr, diff_div, viewer]
                        }
                    }
                };
                view! {
                    column {
                        style: body_host_style
                        bind_children: build_stage_body
                    }
                }
            })
            .fallback(
                move |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                    let fb_tok: ThemeTokens = UiThemeState::live_tokens_untracked(init_tok);
                    let fb_pal: ThemePalette = fb_tok.get_palette();
                    let fb_loc: AppLocale = st_fallback.active_locale_untracked();
                    let fb_nodes: Vec<NodeId> = mount_code_viewer_empty_nodes(
                        &st_fallback,
                        fb_tok,
                        is_mobile,
                        t(fb_loc, I18N_KEY_EXPLORER_PREVIEW_ERROR_BOUNDARY_TITLE),
                        t(fb_loc, I18N_KEY_EXPLORER_PREVIEW_ERROR_BOUNDARY_DESC),
                    );
                    let fb_wrap_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Column)
                        Paint::Background(fb_pal.get_background())
                        Layout::Overflow(Overflow::Hidden)
                    };
                    view! {
                        column {
                            style: fb_wrap_style
                            for fb_node in fb_nodes {
                                { fb_node }
                            }
                        }
                    }
                },
            );
    let _: &mut EuvErrorBoundary = boundary.set_style(Some(eb_style));
    let body_host: NodeId = boundary.mount();
    let surface_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: surface_style
            { body_host }
        }
    }
}

/// Mounts the Mobile-only direct full-screen Code Viewer overlay with internal safe-area and keyboard clearance plus smooth vertical sheet transitions (Desktop/Tablet dock `mount_code_editor_surface` directly beside Chat).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Mobile direct full-screen code viewer portal handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_code_viewer_modal(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        CodeViewerModal {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the mobile full-screen code viewer overlay backing [`CodeViewerModal`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted mobile code viewer portal handle.
#[must_use]
pub(crate) fn render_code_viewer_modal(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let open: Signal<bool> = state.get_code_modal_open();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_bottom: f32 = effective_bottom_clearance(
        init_safe,
        kb_vis_sig.get_untracked(),
        kb_h_sig.get_untracked(),
    );
    let init_surface_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0),
        init_safe.get_right().max(0.0),
        init_bottom,
        init_safe.get_left().max(0.0),
    );
    let surface: NodeId = view! {
        CodeEditorSurface {
            state: state.clone()
            tokens: init_tok
            is_mobile: true
        }
    };
    let portal_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL + 10))
        Layout::Display(Display::None)
    };
    let page_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(init_surface_pad)
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let modal_loc: AppLocale = state.active_locale_untracked();
    let mut page_node: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: page_node
                style: page_style
                role: A11yRole::Dialog
                a11y_label: t(modal_loc, I18N_KEY_EXPLORER_A11Y_CODE_MODAL).to_string()
                { surface }
            }
        }
    };
    attach_overlay_escape_handlers(&mut ctx, &[surface], state, OverlayLayer::CodeViewer);
    let prev_code_open: Cell<bool> = Cell::new(false);
    let prev_code_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let (modal_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, EXP_CODE_MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_code_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let bg: Color = live_tok.get_palette().get_background();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    for target_id in [backdrop, page_node].into_iter() {
                        if let Some(node) = tree.get_node_mut(target_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(bg));
                            tree.mark_dirty(target_id, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(OverlayLayer::CodeViewer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_z_index(next_z);
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let bottom: f32 = effective_bottom_clearance(safe, kb_vis_sig.get(), kb_h_sig.get());
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0),
                safe.get_right().max(0.0),
                bottom,
                safe.get_left().max(0.0),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(page_node) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(page_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_mob: bool = AgentClientState::classify_viewport(vp_sig.get().get_width())
                == WorkspaceViewportMode::Mobile;
            let is_open: bool = is_mob && st_vis.is_layer_visible(OverlayLayer::CodeViewer);
            let stack_non_empty: bool = !st_vis.get_overlay_stack().get().is_empty();
            let was_open: bool = prev_code_open.replace(is_open);
            let reduced: bool = is_app_reduced_motion(&st_vis);
            if !is_open && stack_non_empty {
                handle_open.with_write(
                    |tree: &mut SceneTree| {
                        animate_fullscreen_sheet_exit(tree, backdrop, page_node, true);
                    },
                    (),
                );
                return;
            }
            if is_open == was_open {
                return;
            }
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if is_open {
                        animate_fullscreen_sheet_enter(tree, backdrop, page_node, reduced);
                    } else {
                        animate_fullscreen_sheet_exit(tree, backdrop, page_node, reduced);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[backdrop, page_node]);
            tree.attach_scope(backdrop, modal_scope);
        },
        (),
    );
    backdrop
}

/// Mounts the canonical right-anchored Files Explorer slide-over drawer for Mobile and Tablet viewports containing the compiled-in vector directory tree with internal safe-area padding, smooth directional slide animation, and swipe-right dismissal (zero drawer close buttons).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted canonical right slide-over drawer portal handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_mobile_files_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        MobileFilesDrawer {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the right-anchored Mobile/Tablet Files Explorer slide-over drawer backing [`MobileFilesDrawer`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted canonical right slide-over drawer portal handle.
#[must_use]
pub(crate) fn render_mobile_files_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let tree_body: NodeId = view! {
        CodeTreePane {
            state: state.clone()
            tokens: init_tok
        }
    };
    let loc: AppLocale = state.active_locale_untracked();
    mount_responsive_files_drawer(
        state,
        OverlayLayer::MobileFilesDrawer,
        (
            t(loc, I18N_KEY_SHELL_DRAWER_FILES),
            t(loc, I18N_KEY_EXPLORER_A11Y_MOBILE_FILES),
            EXP_MOBILE_FILES_OVERLAY_NAME,
        ),
        tree_body,
        init_tok,
    )
}
