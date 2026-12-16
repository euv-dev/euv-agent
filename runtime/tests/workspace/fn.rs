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
