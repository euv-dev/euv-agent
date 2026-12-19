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
