use super::*;

#[test]
fn workspace_tree_preview_atomic_edit_diff_and_traversal_guard() {
    let root: PathBuf = make_temp_dir("workspace");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/main.rs"),
        "fn main() {\n    println!(\"hi\");\n}\n",
    )
    .unwrap();
    let tree: FileTreeNode = list_directory_tree(&root, "", 4).unwrap();
    assert!(tree.get_is_dir());
    assert_eq!(tree.get_children().len(), 1);
    assert_eq!(tree.get_children()[0].get_name(), "src");
    let preview: FilePreviewPayload = read_workspace_file(&root, "src/main.rs", 0).unwrap();
    assert_eq!(preview.get_language(), "rust");
    assert_eq!(preview.get_line_count(), 3);
    assert!(!preview.get_truncated());
    assert!(resolve_workspace_path(&root, "../outside.txt").is_err());
    let (written, diff): (usize, FileDiffPayload) = write_workspace_file_atomic(
        &root,
        "src/main.rs",
        "fn main() {\n    println!(\"updated\");\n}\n",
    )
    .unwrap();
    assert!(written > 0);
    assert_eq!(diff.get_added_lines(), 1);
    assert_eq!(diff.get_removed_lines(), 1);
    let hits: Vec<String> = WorkspaceTools::search_text(&root, "updated", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].contains("src/main.rs:2:"));
    fs::create_dir_all(root.join("target/debug")).unwrap();
    fs::write(root.join("target/debug/junk.bin"), "ignored").unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let tree_with_ignored: FileTreeNode = list_directory_tree(&root, "", 4).unwrap();
    assert!(
        !tree_with_ignored
            .get_children()
            .iter()
            .any(|n: &FileTreeNode| n.get_name() == ".git")
    );
    let target_dir: &FileTreeNode = tree_with_ignored
        .get_children()
        .iter()
        .find(|n: &&FileTreeNode| n.get_name() == "target")
        .expect("collapsed target dir must appear");
    assert!(target_dir.get_is_dir());
    assert!(target_dir.get_children().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn workspace_rejects_nul_bytes_symlink_escapes_and_hardlinks() {
    let base: PathBuf = make_temp_dir("ws-sec");
    let root: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "topsecret-needle").unwrap();
    fs::write(root.join("safe.txt"), "ok-needle").unwrap();
    assert!(resolve_workspace_path(&root, "bad\0name.txt").is_err());
    assert!(write_workspace_file_atomic(&root, "bad\0name.txt", "x").is_err());
    #[cfg(unix)]
    {
        symlink(&outside, root.join("escape_dir")).unwrap();
        symlink(outside.join("dangling.txt"), root.join("dangling_link")).unwrap();
        symlink(outside.join("secret.txt"), root.join("secret_link.txt")).unwrap();
        assert!(resolve_workspace_path(&root, "escape_dir/new.txt").is_err());
        assert!(resolve_workspace_path(&root, "escape_dir/a/b/new.txt").is_err());
        assert!(write_workspace_file_atomic(&root, "escape_dir/new.txt", "pwn").is_err());
        assert!(write_workspace_file_atomic(&root, "dangling_link", "pwn").is_err());
        assert!(!outside.join("new.txt").exists());
        assert!(!outside.join("dangling.txt").exists());
        let tree: FileTreeNode = list_directory_tree(&root, "", 4).unwrap();
        assert!(
            !tree
                .get_children()
                .iter()
                .any(|n: &FileTreeNode| n.get_name() == "escape_dir"
                    || n.get_name() == "secret_link.txt")
        );
        let hits: Vec<String> = search_workspace_text(&root, "topsecret-needle", 20).unwrap();
        assert!(hits.is_empty());
        let hard_target: PathBuf = outside.join("hard_victim.txt");
        fs::write(&hard_target, "orig").unwrap();
        let hard_alias: PathBuf = root.join("hard_alias.txt");
        fs::hard_link(&hard_target, &hard_alias).unwrap();
        assert!(write_workspace_file_atomic(&root, "hard_alias.txt", "overwrite").is_err());
        assert_eq!(fs::read_to_string(&hard_target).unwrap(), "orig");
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn workspace_read_file_detects_control_byte_and_invalid_utf8_binary_blobs_but_keeps_cjk_text() {
    let root: PathBuf = make_temp_dir("ws-binary-guard");
    let ctrl_blob: Vec<u8> = [
        0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0E, 0x0F, 0x10, 0x1F, 0x7F, b'A',
    ]
    .repeat(8);
    fs::write(root.join("ctrl.bin"), &ctrl_blob).unwrap();
    let ctrl_preview: FilePreviewPayload = read_workspace_file(&root, "ctrl.bin", 0).unwrap();
    assert_eq!(ctrl_preview.get_language(), LANG_TEXT);
    assert!(ctrl_preview.get_content().contains("[Binary file"));
    assert!(is_likely_binary_bytes(&ctrl_blob, false));

    let bad_utf8_blob: Vec<u8> = [0xFFu8, 0xFE, 0x80, 0x91, 0xC0, 0xC1, 0xF5, b'x'].repeat(12);
    fs::write(root.join("raw.dat"), &bad_utf8_blob).unwrap();
    let bad_preview: FilePreviewPayload = read_workspace_file(&root, "raw.dat", 0).unwrap();
    assert_eq!(bad_preview.get_language(), LANG_TEXT);
    assert!(bad_preview.get_content().contains("[Binary file"));
    assert!(is_likely_binary_bytes(&bad_utf8_blob, false));

    let cjk_text: String = "你好世界\tRust 代码预览\n第二行 🚀\n\x1b[32mOK\x1b[0m\n".repeat(4);
    fs::write(root.join("notes.md"), &cjk_text).unwrap();
    let text_preview: FilePreviewPayload = read_workspace_file(&root, "notes.md", 0).unwrap();
    assert_eq!(text_preview.get_language(), LANG_MARKDOWN);
    assert!(text_preview.get_content().contains("你好世界"));
    assert!(!text_preview.get_content().contains("[Binary file"));

    let trunc_preview: FilePreviewPayload = read_workspace_file(&root, "notes.md", 10).unwrap();
    assert!(trunc_preview.get_truncated());
    assert!(!trunc_preview.get_content().contains("[Binary file"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn workspace_scoped_search_respects_path_glob_case_files_only_context_ignores_and_binary_skip() {
    let root: PathBuf = make_temp_dir("ws-scoped-search");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::create_dir_all(root.join("Library/Caches")).unwrap();
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::create_dir_all(root.join("build")).unwrap();
    fs::write(
        root.join("src/alpha.rs"),
        "fn before() {}\nfn NeedleToken() {}\nfn after() {}\n",
    )
    .unwrap();
    fs::write(
        root.join("src/beta.ts"),
        "export const x = 'needletoken';\n",
    )
    .unwrap();
    fs::write(root.join("docs/guide.md"), "NeedleToken in docs\n").unwrap();
    fs::write(
        root.join("Library/Caches/noise.txt"),
        "NeedleToken in Library\n",
    )
    .unwrap();
    fs::write(root.join(".cargo/config.toml"), "NeedleToken in cargo\n").unwrap();
    fs::write(root.join("build/out.txt"), "NeedleToken in build\n").unwrap();
    fs::write(root.join("src/icon.png"), b"\x89PNG\r\nNeedleToken\n").unwrap();
    let scoped_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "NeedleToken".to_string(),
        rel_path: Some("src".to_string()),
        glob: None,
        case_sensitive: false,
        files_only: false,
        context_lines: 0,
        max_hits: 40,
    };
    let scoped_out: WorkspaceSearchOutcome =
        WorkspaceTools::search_text_scoped(&root, &scoped_opts).unwrap();
    assert_eq!(scoped_out.get_scope_path(), "src");
    assert_eq!(scoped_out.get_matches().len(), 2);
    assert!(
        scoped_out
            .get_matches()
            .iter()
            .all(|line: &String| line.starts_with("src/") && !line.contains("icon.png"))
    );
    let glob_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "NeedleToken".to_string(),
        rel_path: None,
        glob: Some("*.rs".to_string()),
        case_sensitive: true,
        files_only: false,
        context_lines: 1,
        max_hits: 40,
    };
    let glob_out: WorkspaceSearchOutcome =
        WorkspaceTools::search_text_scoped(&root, &glob_opts).unwrap();
    assert_eq!(glob_out.get_matches().len(), 1);
    assert!(glob_out.get_matches()[0].contains("src/alpha.rs-1- fn before() {}"));
    assert!(glob_out.get_matches()[0].contains("src/alpha.rs:2: fn NeedleToken() {}"));
    assert!(glob_out.get_matches()[0].contains("src/alpha.rs-3- fn after() {}"));
    let files_only_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "needletoken".to_string(),
        rel_path: None,
        glob: None,
        case_sensitive: false,
        files_only: true,
        context_lines: 0,
        max_hits: 40,
    };
    let files_out: WorkspaceSearchOutcome =
        WorkspaceTools::search_text_scoped(&root, &files_only_opts).unwrap();
    assert_eq!(
        files_out.get_matches(),
        &vec![
            "docs/guide.md".to_string(),
            "src/alpha.rs".to_string(),
            "src/beta.ts".to_string(),
        ]
    );
    let cap_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "needletoken".to_string(),
        rel_path: None,
        glob: None,
        case_sensitive: false,
        files_only: false,
        context_lines: 0,
        max_hits: 1,
    };
    let cap_out: WorkspaceSearchOutcome =
        WorkspaceTools::search_text_scoped(&root, &cap_opts).unwrap();
    assert_eq!(cap_out.get_matches().len(), 1);
    assert!(cap_out.get_truncated());
    let escape_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "NeedleToken".to_string(),
        rel_path: Some("../outside".to_string()),
        glob: None,
        case_sensitive: false,
        files_only: false,
        context_lines: 0,
        max_hits: 10,
    };
    assert!(WorkspaceTools::search_text_scoped(&root, &escape_opts).is_err());
    let empty_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "   ".to_string(),
        rel_path: None,
        glob: None,
        case_sensitive: false,
        files_only: false,
        context_lines: 0,
        max_hits: 10,
    };
    assert!(WorkspaceTools::search_text_scoped(&root, &empty_opts).is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn workspace_stat_and_outline_extract_metadata_and_symbols() {
    let root: PathBuf = make_temp_dir("ws-stat-outline");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub const ANSWER: usize = 42;\npub struct Engine {}\npub enum Mode { Fast }\npub trait Runner {}\nimpl Engine {\n    pub fn start(&self) {}\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("src/app.py"),
        "class Worker:\n    def run(self):\n        pass\n",
    )
    .unwrap();
    fs::write(root.join("README.md"), "# Title\n\n## Architecture\n").unwrap();
    let file_stat: WorkspaceFileStat = WorkspaceTools::stat_path(&root, "src/lib.rs").unwrap();
    assert!(file_stat.get_exists());
    assert!(file_stat.get_is_file());
    assert!(!file_stat.get_is_dir());
    assert!(!file_stat.get_is_binary());
    assert_eq!(file_stat.get_language(), LANG_RUST);
    assert_eq!(file_stat.get_line_count(), 7);
    assert!(file_stat.get_byte_len() > 0);
    let dir_stat: WorkspaceFileStat = WorkspaceTools::stat_path(&root, "src").unwrap();
    assert!(dir_stat.get_exists());
    assert!(dir_stat.get_is_dir());
    assert!(!dir_stat.get_is_file());
    let missing_stat: WorkspaceFileStat = WorkspaceTools::stat_path(&root, "missing.rs").unwrap();
    assert!(!missing_stat.get_exists());
    assert!(WorkspaceTools::stat_path(&root, "../escape").is_err());
    let rs_outline: Vec<WorkspaceOutlineEntry> =
        WorkspaceTools::outline_file(&root, "src/lib.rs", 50).unwrap();
    assert_eq!(rs_outline.len(), 6);
    assert_eq!(rs_outline[0].get_kind(), "const");
    assert_eq!(rs_outline[0].get_name(), "ANSWER");
    assert_eq!(rs_outline[1].get_kind(), "struct");
    assert_eq!(rs_outline[1].get_name(), "Engine");
    assert_eq!(rs_outline[5].get_kind(), "fn");
    assert_eq!(rs_outline[5].get_name(), "start");
    let py_outline: Vec<WorkspaceOutlineEntry> =
        WorkspaceTools::outline_file(&root, "src/app.py", 50).unwrap();
    assert_eq!(py_outline.len(), 2);
    assert_eq!(py_outline[0].get_name(), "Worker");
    assert_eq!(py_outline[1].get_name(), "run");
    let md_outline: Vec<WorkspaceOutlineEntry> =
        WorkspaceTools::outline_file(&root, "README.md", 50).unwrap();
    assert_eq!(md_outline.len(), 2);
    assert_eq!(md_outline[0].get_name(), "Title");
    assert_eq!(md_outline[1].get_name(), "Architecture");
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"demo\"\n\n[dependencies]\n",
    )
    .unwrap();
    let toml_outline: Vec<WorkspaceOutlineEntry> =
        WorkspaceTools::outline_file(&root, "Cargo.toml", 0).unwrap();
    assert_eq!(toml_outline.len(), 2);
    assert_eq!(toml_outline[0].get_kind(), "section");
    assert_eq!(toml_outline[0].get_name(), "package");
    let capped_outline: Vec<WorkspaceOutlineEntry> =
        WorkspaceTools::outline_file(&root, "src/lib.rs", 1).unwrap();
    assert_eq!(capped_outline.len(), 1);
    fs::write(root.join("raw.blob"), [0x00u8, 0x01, 0x02, 0x03].repeat(32)).unwrap();
    let bin_stat: WorkspaceFileStat = WorkspaceTools::stat_path(&root, "raw.blob").unwrap();
    assert!(bin_stat.get_is_binary());
    assert!(is_workspace_root_broad_home(Path::new("/")));
    let single_file_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "Engine".to_string(),
        rel_path: Some("src/lib.rs".to_string()),
        glob: Some("src/**/*.rs".to_string()),
        case_sensitive: true,
        files_only: false,
        context_lines: 0,
        max_hits: 0,
    };
    let single_out: WorkspaceSearchOutcome =
        WorkspaceTools::search_text_scoped(&root, &single_file_opts).unwrap();
    assert_eq!(single_out.get_scope_path(), "src/lib.rs");
    assert_eq!(single_out.get_matches().len(), 2);
    let missing_scope_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "Engine".to_string(),
        rel_path: Some("does_not_exist".to_string()),
        glob: None,
        case_sensitive: false,
        files_only: false,
        context_lines: 0,
        max_hits: 10,
    };
    assert!(WorkspaceTools::search_text_scoped(&root, &missing_scope_opts).is_err());
    let files_cap_opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
        query: "a".to_string(),
        rel_path: None,
        glob: None,
        case_sensitive: false,
        files_only: true,
        context_lines: 0,
        max_hits: 1,
    };
    let files_cap_out: WorkspaceSearchOutcome =
        WorkspaceTools::search_text_scoped(&root, &files_cap_opts).unwrap();
    assert_eq!(files_cap_out.get_matches().len(), 1);
    assert!(files_cap_out.get_truncated());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
