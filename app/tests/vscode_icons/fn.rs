use super::*;

fn count_opaque_alpha_pixels(icon: &VscodeRasterIcon) -> usize {
    icon.get_pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px: &&[u8; 4]| px[3] > 0)
        .count()
}

#[test]
fn embedded_vscode_icons_bundle_has_complete_1664_svgs_and_zero_missing_manifest_icons() {
    let isolated_root: PathBuf = make_app_temp_dir("vscode-icons-manifest-audit");
    let bundle: AgentEmbeddedVscodeIconsBundle =
        agent_decode_embedded_vscode_icons_bundle_into(&isolated_root)
            .expect("decode embedded vscode-icons bundle");
    assert_eq!(
        bundle.get_svg_by_name().len(),
        AGENT_VSCODE_ICONS_EXPECTED_SVG_COUNT
    );
    let parsed: Value =
        from_str(bundle.get_manifest_json()).expect("parse embedded vsicons-icon-theme.json");
    let icon_defs: &Map<String, Value> = parsed
        .get("iconDefinitions")
        .and_then(Value::as_object)
        .expect("manifest iconDefinitions object");
    assert!(icon_defs.len() >= 1500);
    let mut checked_refs: usize = 0;
    let mut missing_refs: Vec<String> = Vec::new();
    for (def_id, def_val) in icon_defs {
        let rel_path: &str = def_val
            .get("iconPath")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if rel_path.is_empty() {
            continue;
        }
        checked_refs += 1;
        let base_name: &str = Path::new(rel_path)
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("");
        match bundle.get_svg_by_name().get(base_name) {
            Some(bytes) => {
                let text: String = String::from_utf8_lossy(bytes).to_ascii_lowercase();
                assert!(!bytes.is_empty() && text.contains("<svg"));
            }
            None => {
                missing_refs.push(format!("{def_id} -> {rel_path}"));
            }
        }
    }
    assert!(checked_refs >= 1500);
    assert!(
        missing_refs.is_empty(),
        "Missing embedded icons: {missing_refs:?}"
    );
    for (svg_name, svg_bytes) in bundle.get_svg_by_name() {
        let lower: String = String::from_utf8_lossy(svg_bytes).to_ascii_lowercase();
        assert!(
            !svg_bytes.is_empty() && lower.contains("<svg"),
            "Invalid SVG entry: {svg_name}"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&isolated_root);
}

#[test]
fn embedded_vscode_icons_rasterize_common_and_specialized_folders_and_files_without_vscode_installed()
 {
    let fake_home: PathBuf = make_app_temp_dir("vscode-icons-no-host-vscode");
    let cache_root: PathBuf = fake_home.join("isolated-icon-cache");
    let bundle: AgentEmbeddedVscodeIconsBundle =
        agent_decode_embedded_vscode_icons_bundle_into(&cache_root)
            .expect("decode embedded bundle into isolated temp home");
    let theme: &VscodeIconTheme = bundle.get_theme().as_ref();
    let folders: [&str; 18] = [
        "src",
        "tests",
        "scripts",
        "docs",
        ".github",
        ".git",
        "assets",
        "android",
        "web",
        "dist",
        "config",
        "components",
        "pages",
        "plugins",
        "runtime",
        "protocol",
        "kernel",
        "app",
    ];
    let specialized_folders: [(&str, &str); 15] = [
        ("src", "folder_type_src"),
        ("tests", "folder_type_test"),
        ("scripts", "folder_type_script"),
        ("docs", "folder_type_docs"),
        (".github", "folder_type_github"),
        (".git", "folder_type_git"),
        ("assets", "folder_type_asset"),
        ("android", "folder_type_android"),
        ("web", "folder_type_www"),
        ("dist", "folder_type_dist"),
        ("config", "folder_type_config"),
        ("components", "folder_type_component"),
        ("pages", "folder_type_view"),
        ("plugins", "folder_type_plugin"),
        ("app", "folder_type_app"),
    ];
    for folder in folders {
        for expanded in [false, true] {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let svg_path: &PathBuf = theme
                    .resolve_folder_icon_path(folder, expanded, false, mode)
                    .expect("folder icon path");
                assert!(svg_path.starts_with(&cache_root));
                assert!(materialize_vscode_icon_from_bundle(&bundle, svg_path));
                assert!(svg_path.is_file());
                let raster: VscodeRasterIcon = VscodeIconTheme::rasterize_svg_icon(
                    svg_path,
                    VSCODE_EXPLORER_ICON_RASTER_PX,
                    false,
                )
                .expect("resvg rasterize folder svg");
                assert_eq!(raster.get_width(), VSCODE_EXPLORER_ICON_RASTER_PX);
                assert_eq!(raster.get_height(), VSCODE_EXPLORER_ICON_RASTER_PX);
                assert_eq!(
                    raster.get_pixels().len(),
                    (VSCODE_EXPLORER_ICON_RASTER_PX * VSCODE_EXPLORER_ICON_RASTER_PX * 4) as usize
                );
                assert!(count_opaque_alpha_pixels(&raster) > 20);
            }
        }
    }
    for (folder, expected_stem) in specialized_folders {
        let closed_name: &str = theme
            .resolve_folder_icon_path(folder, false, false, ThemeMode::Dark)
            .and_then(|p: &PathBuf| p.file_name())
            .and_then(OsStr::to_str)
            .expect("specialized folder closed basename");
        let open_name: &str = theme
            .resolve_folder_icon_path(folder, true, false, ThemeMode::Dark)
            .and_then(|p: &PathBuf| p.file_name())
            .and_then(OsStr::to_str)
            .expect("specialized folder open basename");
        assert!(
            closed_name.starts_with(expected_stem),
            "folder {folder} closed resolved to {closed_name}, expected prefix {expected_stem}"
        );
        assert!(
            open_name.starts_with(expected_stem) && open_name.contains("open"),
            "folder {folder} open resolved to {open_name}, expected prefix {expected_stem} + open"
        );
    }
    let files: [&str; 14] = [
        "Cargo.toml",
        "Cargo.lock",
        "main.rs",
        "README.md",
        "LICENSE",
        ".gitignore",
        "build-android-apk.py",
        "index.html",
        "package.json",
        "rust.yml",
        "app.tsx",
        "style.css",
        "Dockerfile",
        "logo.png",
    ];
    for file in files {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let svg_path: &PathBuf = theme
                .resolve_file_icon_path(file, mode)
                .expect("file icon path");
            assert!(svg_path.starts_with(&cache_root));
            let base: &str = svg_path
                .file_name()
                .and_then(OsStr::to_str)
                .expect("file icon basename");
            assert_ne!(
                base, "default_file.svg",
                "file {file} should resolve to a dedicated vscode-icons SVG, not default_file.svg"
            );
            assert!(materialize_vscode_icon_from_bundle(&bundle, svg_path));
            assert!(svg_path.is_file());
            let raster: VscodeRasterIcon = VscodeIconTheme::rasterize_svg_icon(
                svg_path,
                VSCODE_EXPLORER_ICON_RASTER_PX,
                false,
            )
            .expect("resvg rasterize file svg");
            assert_eq!(raster.get_width(), VSCODE_EXPLORER_ICON_RASTER_PX);
            assert_eq!(raster.get_height(), VSCODE_EXPLORER_ICON_RASTER_PX);
            assert!(count_opaque_alpha_pixels(&raster) > 20);
        }
    }
    let helper_file_raster: VscodeRasterIcon =
        agent_embedded_vscode_file_raster_icon("Cargo.toml", ThemeMode::Dark, false)
            .expect("helper rasterize Cargo.toml");
    assert!(count_opaque_alpha_pixels(&helper_file_raster) > 20);
    let helper_folder_raster: VscodeRasterIcon =
        agent_embedded_vscode_folder_raster_icon("src", true, false, ThemeMode::Light, false)
            .expect("helper rasterize src open folder");
    assert!(count_opaque_alpha_pixels(&helper_folder_raster) > 20);
    let _: Result<(), io::Error> = fs::remove_dir_all(&fake_home);
}

#[test]
fn round3_icon_materialization_cache_and_sidebar_meta_projection() {
    let fake_home: PathBuf = make_app_temp_dir("r3-icon-cache");
    let bundle: AgentEmbeddedVscodeIconsBundle =
        agent_decode_embedded_vscode_icons_bundle_into(&fake_home).expect("decode embedded bundle");
    let theme: Arc<VscodeIconTheme> = Arc::clone(bundle.get_theme());
    let svg_path: &PathBuf = theme
        .resolve_file_icon_path("Cargo.toml", ThemeMode::Dark)
        .expect("Cargo.toml icon path");
    assert!(materialize_vscode_icon_from_bundle(&bundle, svg_path));
    assert!(svg_path.is_file());
    assert!(materialize_vscode_icon_from_bundle(&bundle, svg_path));
    let pre_existing_path: PathBuf = fake_home.join("preexisting.svg");
    fs::write(&pre_existing_path, b"<svg/>").expect("write pre-existing svg");
    assert!(materialize_vscode_icon_from_bundle(
        &bundle,
        &pre_existing_path
    ));
    assert!(!materialize_vscode_icon_from_bundle(
        &bundle,
        &fake_home.join("nonexistent-icon.svg")
    ));
    let dir_collision: PathBuf = fake_home.join("file_type_rust.svg");
    fs::create_dir_all(&dir_collision).expect("create colliding dir");
    assert!(!materialize_vscode_icon_from_bundle(
        &bundle,
        &dir_collision
    ));
    let meta_a: ThreadSidebarRowMeta = ThreadSidebarRowMeta::new(
        "t1".to_string(),
        "Alpha".to_string(),
        "now".to_string(),
        3,
        ThreadRunStatus::Idle,
        12,
        ThreadExecutionTarget::Local,
    );
    let meta_b: ThreadSidebarRowMeta = ThreadSidebarRowMeta::new(
        "t1".to_string(),
        "Alpha".to_string(),
        "now".to_string(),
        3,
        ThreadRunStatus::Idle,
        12,
        ThreadExecutionTarget::Local,
    );
    let meta_c: ThreadSidebarRowMeta = ThreadSidebarRowMeta::new(
        "t1".to_string(),
        "Beta".to_string(),
        "now".to_string(),
        4,
        ThreadRunStatus::Running,
        15,
        ThreadExecutionTarget::Local,
    );
    assert_eq!(meta_a, meta_b);
    assert_ne!(meta_a, meta_c);
    let _: Result<(), io::Error> = fs::remove_dir_all(&fake_home);
}
