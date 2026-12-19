use super::*;

#[test]
fn normalize_skill_url_handles_raw_github_blob_tree_and_repo_urls() {
    let raw: NormalizedSkillUrl =
        normalize_skill_url("https://example.com/catalog/rust-audit/SKILL.md").unwrap();
    assert_eq!(
        raw.get_candidate_urls(),
        &vec!["https://example.com/catalog/rust-audit/SKILL.md".to_string()]
    );
    assert_eq!(raw.get_inferred_skill_name(), "rust-audit");
    assert!(!raw.get_is_github_repo_root());
    let blob: NormalizedSkillUrl = normalize_skill_url(
        "https://github.com/eastspire/agent-skills/blob/main/skills/euv-ui/SKILL.md",
    )
    .unwrap();
    assert_eq!(
        blob.get_candidate_urls(),
        &vec![
            "https://raw.githubusercontent.com/eastspire/agent-skills/main/skills/euv-ui/SKILL.md"
                .to_string()
        ]
    );
    assert_eq!(blob.get_inferred_skill_name(), "euv-ui");
    let tree: NormalizedSkillUrl = normalize_skill_url(
        "https://github.com/eastspire/agent-skills/tree/dev/skills/code-review/",
    )
    .unwrap();
    assert_eq!(
        tree.get_candidate_urls(),
        &vec![
            "https://raw.githubusercontent.com/eastspire/agent-skills/dev/skills/code-review/SKILL.md"
                .to_string()
        ]
    );
    assert_eq!(tree.get_inferred_skill_name(), "code-review");
    let repo: NormalizedSkillUrl =
        normalize_skill_url("https://github.com/eastspire/my-awesome-skill.git").unwrap();
    assert!(repo.get_is_github_repo_root());
    assert_eq!(repo.get_inferred_skill_name(), "my-awesome-skill");
    assert_eq!(
        repo.get_candidate_urls(),
        &vec![
            "https://raw.githubusercontent.com/eastspire/my-awesome-skill/main/SKILL.md"
                .to_string(),
            "https://raw.githubusercontent.com/eastspire/my-awesome-skill/master/SKILL.md"
                .to_string(),
        ]
    );
    assert!(normalize_skill_url("").is_err());
    assert!(normalize_skill_url("file:///etc/passwd").is_err());
    assert!(normalize_skill_url("https://example.com/has space/SKILL.md").is_err());
}

#[test]
fn validate_fetched_skill_markdown_rejects_html_and_empty_bodies() {
    assert!(validate_fetched_skill_markdown("").is_err());
    assert!(validate_fetched_skill_markdown("   \n\t  ").is_err());
    assert!(
        validate_fetched_skill_markdown("<!DOCTYPE html><html><body>404</body></html>").is_err()
    );
    assert!(
        validate_fetched_skill_markdown("<html><head><title>Login</title></head></html>").is_err()
    );
    assert!(validate_fetched_skill_markdown("404: Not Found").is_err());
    let valid: String = validate_fetched_skill_markdown(
        "---\r\nname: rust-check\r\ndescription: Checks code\r\n---\r\n# Rust Check\r\nRun tests.",
    )
    .unwrap();
    assert!(!valid.contains('\r'));
    assert!(valid.contains("name: rust-check"));
}

#[test]
fn rewrite_skill_frontmatter_name_updates_or_prepends_cleanly() {
    let with_fm: &str = "---\nname: rust-audit\ndescription: Rust checks\nglobs:\n  - \"**/*.rs\"\n---\n# Rust Audit\nBody.\n";
    let renamed: String = rewrite_skill_frontmatter_name(with_fm, "rust-audit-2", "Fallback");
    let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(&renamed);
    assert_eq!(parsed.get_name(), "rust-audit-2");
    assert_eq!(parsed.get_description(), "Rust checks");
    assert_eq!(parsed.get_globs(), &vec!["**/*.rs".to_string()]);
    assert!(parsed.get_body().contains("# Rust Audit"));
    let without_fm: &str = "# Plain Skill\nAlways verify outputs.\n";
    let prepended: String =
        rewrite_skill_frontmatter_name(without_fm, "plain-skill", "Plain Skill");
    let parsed_plain: ParsedFrontmatter = ParsedFrontmatter::parse(&prepended);
    assert_eq!(parsed_plain.get_name(), "plain-skill");
    assert_eq!(parsed_plain.get_description(), "Plain Skill");
    assert!(parsed_plain.get_body().contains("Always verify outputs."));
}

#[test]
fn dot_agents_store_handles_conflicts_keep_overwrite_autorename_and_delete_guard() {
    let ws: PathBuf = make_temp_dir("skills-ws");
    let home: PathBuf = make_temp_dir("skills-home");
    let reg_path: PathBuf = home.join(".euv-agent/skill_sources.json");
    let store: DotAgentsSkillStore =
        DotAgentsSkillStore::new(ws.clone(), Some(home.clone()), reg_path.clone());
    let local_dir: PathBuf = ws.join(".agents/skills/deploy-check");
    fs::create_dir_all(&local_dir).unwrap();
    fs::write(
        local_dir.join("SKILL.md"),
        "---\nname: deploy-check\ndescription: Local handcrafted deploy checklist\n---\n# Local V1\n",
    )
    .unwrap();
    let initial_list: Vec<ManagedSkillItem> = store.list_skills();
    assert_eq!(initial_list.len(), 1);
    assert_eq!(initial_list[0].get_name(), "deploy-check");
    assert!(!initial_list[0].is_url_managed());
    assert!(!initial_list[0].get_has_duplicate_across_scopes());
    let incoming_v2: &str = "---\nname: deploy-check\ndescription: Remote deploy checklist V2\n---\n# Remote V2\nVerify release.\n";
    let outcome: SkillFetchOutcome = store
        .install_fetched_markdown(
            "https://example.com/deploy-check/SKILL.md",
            "deploy-check",
            incoming_v2,
            SkillInstallScope::WorkspaceDotAgents,
            None,
        )
        .unwrap();
    assert!(outcome.is_conflict());
    let conflict: SkillNameConflict = outcome.conflict_ref().unwrap().clone();
    assert_eq!(conflict.get_skill_name(), "deploy-check");
    assert_eq!(conflict.get_suggested_rename(), "deploy-check-2");
    assert_eq!(
        conflict.get_existing_description(),
        "Local handcrafted deploy checklist"
    );
    assert_eq!(
        conflict.get_incoming_description(),
        "Remote deploy checklist V2"
    );
    let existing_still_intact: String = fs::read_to_string(local_dir.join("SKILL.md")).unwrap();
    assert!(existing_still_intact.contains("# Local V1"));
    let kept: Option<ManagedSkillItem> = store
        .resolve_conflict(&conflict, SkillCollisionResolution::KeepExisting)
        .unwrap();
    assert!(kept.is_none());
    let after_keep: String = fs::read_to_string(local_dir.join("SKILL.md")).unwrap();
    assert!(after_keep.contains("# Local V1"));
    let renamed_item: ManagedSkillItem = store
        .resolve_conflict(&conflict, SkillCollisionResolution::AutoRename)
        .unwrap()
        .unwrap();
    assert_eq!(renamed_item.get_name(), "deploy-check-2");
    assert!(renamed_item.is_url_managed());
    let renamed_md: String =
        fs::read_to_string(ws.join(".agents/skills/deploy-check-2/SKILL.md")).unwrap();
    assert_eq!(
        ParsedFrontmatter::parse(&renamed_md).get_name(),
        "deploy-check-2"
    );
    let renamed_third: ManagedSkillItem = store
        .resolve_conflict(&conflict, SkillCollisionResolution::AutoRename)
        .unwrap()
        .unwrap();
    assert_eq!(renamed_third.get_name(), "deploy-check-3");
    let overwritten: ManagedSkillItem = store
        .resolve_conflict(&conflict, SkillCollisionResolution::OverwriteIncoming)
        .unwrap()
        .unwrap();
    assert_eq!(overwritten.get_name(), "deploy-check");
    assert_eq!(
        overwritten.try_get_source_url(),
        Some("https://example.com/deploy-check/SKILL.md")
    );
    let after_overwrite: String = fs::read_to_string(local_dir.join("SKILL.md")).unwrap();
    assert!(after_overwrite.contains("# Remote V2"));
    assert!(!ws.join(".agents/skills/.skill-sources.json").exists());
    assert!(reg_path.is_file());
    assert!(
        store
            .delete_skill("../escape", SkillInstallScope::WorkspaceDotAgents)
            .is_err()
    );
    assert!(
        store
            .delete_skill("a/b", SkillInstallScope::WorkspaceDotAgents)
            .is_err()
    );
    assert!(
        store
            .delete_skill(".hidden", SkillInstallScope::WorkspaceDotAgents)
            .is_err()
    );
    store
        .delete_skill("deploy-check-3", SkillInstallScope::WorkspaceDotAgents)
        .unwrap();
    assert!(!ws.join(".agents/skills/deploy-check-3").exists());
    assert!(
        store
            .load_registry()
            .find_record("deploy-check-3", SkillInstallScope::WorkspaceDotAgents)
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn cross_scope_duplicate_detection_and_resolution_work_cleanly() {
    let ws: PathBuf = make_temp_dir("skills-dup-ws");
    let home: PathBuf = make_temp_dir("skills-dup-home");
    let reg_path: PathBuf = home.join(".euv-agent/skill_sources.json");
    let store: DotAgentsSkillStore =
        DotAgentsSkillStore::new(ws.clone(), Some(home.clone()), reg_path);
    let ws_skill: PathBuf = ws.join(".agents/skills/shared-skill");
    let global_skill: PathBuf = home.join(".agents/skills/shared-skill");
    fs::create_dir_all(&ws_skill).unwrap();
    fs::create_dir_all(global_skill.join("references")).unwrap();
    fs::write(
        ws_skill.join("SKILL.md"),
        "---\nname: shared-skill\ndescription: Workspace copy\n---\n# Workspace Copy\n",
    )
    .unwrap();
    fs::write(
        global_skill.join("SKILL.md"),
        "---\nname: shared-skill\ndescription: Global copy\n---\n# Global Copy\n",
    )
    .unwrap();
    fs::write(global_skill.join("references/guide.md"), "# Guide\n").unwrap();
    let list_before: Vec<ManagedSkillItem> = store.list_skills();
    assert_eq!(list_before.len(), 2);
    assert!(
        list_before
            .iter()
            .all(|item: &ManagedSkillItem| item.get_has_duplicate_across_scopes())
    );
    store
        .resolve_cross_scope_duplicate("shared-skill", SkillInstallScope::WorkspaceDotAgents, true)
        .unwrap();
    assert!(ws.join(".agents/skills/shared-skill/SKILL.md").is_file());
    assert!(!home.join(".agents/skills/shared-skill").exists());
    assert!(
        home.join(".agents/skills/shared-skill-2/SKILL.md")
            .is_file()
    );
    assert!(
        home.join(".agents/skills/shared-skill-2/references/guide.md")
            .is_file()
    );
    let renamed_raw: String =
        fs::read_to_string(home.join(".agents/skills/shared-skill-2/SKILL.md")).unwrap();
    assert_eq!(
        ParsedFrontmatter::parse(&renamed_raw).get_name(),
        "shared-skill-2"
    );
    let list_after_rename: Vec<ManagedSkillItem> = store.list_skills();
    assert_eq!(list_after_rename.len(), 2);
    assert!(
        list_after_rename
            .iter()
            .all(|item: &ManagedSkillItem| !item.get_has_duplicate_across_scopes())
    );
    let ws_dup2: PathBuf = ws.join(".agents/skills/alpha");
    let global_dup2: PathBuf = home.join(".agents/skills/alpha");
    fs::create_dir_all(&ws_dup2).unwrap();
    fs::create_dir_all(&global_dup2).unwrap();
    fs::write(
        ws_dup2.join("SKILL.md"),
        "---\nname: alpha\ndescription: WS\n---\n# WS\n",
    )
    .unwrap();
    fs::write(
        global_dup2.join("SKILL.md"),
        "---\nname: alpha\ndescription: GL\n---\n# GL\n",
    )
    .unwrap();
    store
        .resolve_cross_scope_duplicate("alpha", SkillInstallScope::GlobalDotAgents, false)
        .unwrap();
    assert!(!ws_dup2.exists());
    assert!(global_dup2.join("SKILL.md").is_file());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn http_fetch_follows_redirects_and_refetch_overwrites_renamed_skill() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let payload_state: Arc<RwLock<String>> = Arc::new(RwLock::new(
        "---\nname: live-skill\ndescription: Live V1\n---\n# Live V1\nInitial rules.\n".to_string(),
    ));
    let server_payload: Arc<RwLock<String>> = Arc::clone(&payload_state);
    let server_handle: JoinHandle<()> = spawn(move || {
        for _ in 0..8 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut req_buf: [u8; 2048] = [0u8; 2048];
            let read_n: usize = stream.read(&mut req_buf).unwrap_or(0);
            let req_text: String = String::from_utf8_lossy(&req_buf[..read_n]).to_string();
            let first_line: &str = req_text.lines().next().unwrap_or("");
            if first_line.contains("/redirect") {
                let resp: &str = "HTTP/1.1 302 Found\r\nLocation: /skills/live-skill/SKILL.md\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            } else {
                let body: String = server_payload.blocking_read().clone();
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/markdown; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            }
        }
    });
    let ws: PathBuf = make_temp_dir("skills-http-ws");
    let home: PathBuf = make_temp_dir("skills-http-home");
    let reg_path: PathBuf = home.join(".euv-agent/skill_sources.json");
    let store: DotAgentsSkillStore =
        DotAgentsSkillStore::new(ws.clone(), Some(home.clone()), reg_path);
    let redirect_url: String = format!("http://{addr}/redirect");
    let first: SkillFetchOutcome = store
        .fetch_from_url(&redirect_url, SkillInstallScope::WorkspaceDotAgents, None)
        .unwrap();
    let installed: &ManagedSkillItem = first.managed_item().unwrap();
    assert_eq!(installed.get_name(), "live-skill");
    assert_eq!(installed.get_description(), "Live V1");
    let second_renamed: SkillFetchOutcome = store
        .fetch_from_url(
            &redirect_url,
            SkillInstallScope::WorkspaceDotAgents,
            Some(SkillCollisionResolution::AutoRename),
        )
        .unwrap();
    assert_eq!(
        second_renamed.managed_item().unwrap().get_name(),
        "live-skill-2"
    );
    {
        let mut guard: RwLockWriteGuard<'_, String> = payload_state.blocking_write();
        *guard = "---\nname: live-skill\ndescription: Live V2\n---\n# Live V2\nUpdated rules.\n"
            .to_string();
    }
    let refreshed: ManagedSkillItem = store
        .refetch_and_overwrite("live-skill", SkillInstallScope::WorkspaceDotAgents)
        .unwrap();
    assert_eq!(refreshed.get_description(), "Live V2");
    let disk_after: String =
        fs::read_to_string(ws.join(".agents/skills/live-skill/SKILL.md")).unwrap();
    assert!(disk_after.contains("# Live V2"));
    let refreshed_renamed: ManagedSkillItem = store
        .refetch_and_overwrite("live-skill-2", SkillInstallScope::WorkspaceDotAgents)
        .unwrap();
    assert_eq!(refreshed_renamed.get_name(), "live-skill-2");
    assert_eq!(refreshed_renamed.get_description(), "Live V2");
    let renamed_disk_after: String =
        fs::read_to_string(ws.join(".agents/skills/live-skill-2/SKILL.md")).unwrap();
    assert_eq!(
        ParsedFrontmatter::parse(&renamed_disk_after).get_name(),
        "live-skill-2"
    );
    assert!(renamed_disk_after.contains("# Live V2"));
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn same_workspace_and_home_has_no_false_duplicate_and_never_deletes_skill() {
    let shared_root: PathBuf = make_temp_dir("skills-same-root");
    let reg_path: PathBuf = shared_root.join(".euv-agent/skill_sources.json");
    let store: DotAgentsSkillStore =
        DotAgentsSkillStore::new(shared_root.clone(), Some(shared_root.clone()), reg_path);
    assert!(store.scopes_share_physical_root());
    let skill_dir: PathBuf = shared_root.join(".agents/skills/solo-skill");
    let skill_md: PathBuf = skill_dir.join("SKILL.md");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        &skill_md,
        "---\nname: solo-skill\ndescription: Single physical skill\n---\n# Solo Skill\nKeep intact.\n",
    )
    .unwrap();
    let listed: Vec<ManagedSkillItem> = store.list_skills();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].get_name(), "solo-skill");
    assert!(!listed[0].get_has_duplicate_across_scopes());
    store
        .resolve_cross_scope_duplicate("solo-skill", SkillInstallScope::WorkspaceDotAgents, false)
        .unwrap();
    assert!(skill_md.is_file());
    assert!(
        fs::read_to_string(&skill_md)
            .unwrap()
            .contains("Keep intact.")
    );
    store
        .resolve_cross_scope_duplicate("solo-skill", SkillInstallScope::GlobalDotAgents, false)
        .unwrap();
    assert!(skill_md.is_file());
    assert!(
        fs::read_to_string(&skill_md)
            .unwrap()
            .contains("Keep intact.")
    );
    store
        .resolve_cross_scope_duplicate("solo-skill", SkillInstallScope::WorkspaceDotAgents, true)
        .unwrap();
    assert!(skill_md.is_file());
    let installed: SkillFetchOutcome = store
        .install_fetched_markdown(
            "https://example.com/solo-second/SKILL.md",
            "solo-second",
            "---\nname: solo-second\ndescription: Installed on shared root\n---\n# Second\n",
            SkillInstallScope::WorkspaceDotAgents,
            None,
        )
        .unwrap();
    let installed_item: &ManagedSkillItem = installed.managed_item().unwrap();
    assert!(!installed_item.get_has_duplicate_across_scopes());
    let listed_after: Vec<ManagedSkillItem> = store.list_skills();
    assert_eq!(listed_after.len(), 2);
    assert!(
        listed_after
            .iter()
            .all(|item: &ManagedSkillItem| !item.get_has_duplicate_across_scopes())
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&shared_root);
}

#[test]
fn resolve_cross_scope_duplicate_guards_missing_keep_and_distinct_scopes() {
    let ws: PathBuf = make_temp_dir("skills-missing-keep-ws");
    let home: PathBuf = make_temp_dir("skills-missing-keep-home");
    let reg_path: PathBuf = home.join(".euv-agent/skill_sources.json");
    let store: DotAgentsSkillStore =
        DotAgentsSkillStore::new(ws.clone(), Some(home.clone()), reg_path);
    let only_ws_dir: PathBuf = ws.join(".agents/skills/only-ws");
    fs::create_dir_all(&only_ws_dir).unwrap();
    fs::write(
        only_ws_dir.join("SKILL.md"),
        "---\nname: only-ws\ndescription: Workspace only\n---\n# Only WS\n",
    )
    .unwrap();
    let err_missing_gl: String = store
        .resolve_cross_scope_duplicate("only-ws", SkillInstallScope::GlobalDotAgents, false)
        .unwrap_err();
    assert_eq!(err_missing_gl, ERR_SKILL_KEEP_COPY_MISSING);
    assert!(only_ws_dir.join("SKILL.md").is_file());
    let only_gl_dir: PathBuf = home.join(".agents/skills/only-gl");
    fs::create_dir_all(&only_gl_dir).unwrap();
    fs::write(
        only_gl_dir.join("SKILL.md"),
        "---\nname: only-gl\ndescription: Global only\n---\n# Only GL\n",
    )
    .unwrap();
    let err_missing_ws: String = store
        .resolve_cross_scope_duplicate("only-gl", SkillInstallScope::WorkspaceDotAgents, false)
        .unwrap_err();
    assert_eq!(err_missing_ws, ERR_SKILL_KEEP_COPY_MISSING);
    assert!(only_gl_dir.join("SKILL.md").is_file());
    let keep_ws_ws: PathBuf = ws.join(".agents/skills/keep-ws-skill");
    let keep_ws_gl: PathBuf = home.join(".agents/skills/keep-ws-skill");
    fs::create_dir_all(&keep_ws_ws).unwrap();
    fs::create_dir_all(&keep_ws_gl).unwrap();
    fs::write(
        keep_ws_ws.join("SKILL.md"),
        "---\nname: keep-ws-skill\ndescription: WS copy\n---\n# WS Body\n",
    )
    .unwrap();
    fs::write(
        keep_ws_gl.join("SKILL.md"),
        "---\nname: keep-ws-skill\ndescription: GL copy\n---\n# GL Body\n",
    )
    .unwrap();
    store
        .resolve_cross_scope_duplicate(
            "keep-ws-skill",
            SkillInstallScope::WorkspaceDotAgents,
            false,
        )
        .unwrap();
    assert!(keep_ws_ws.join("SKILL.md").is_file());
    assert!(
        fs::read_to_string(keep_ws_ws.join("SKILL.md"))
            .unwrap()
            .contains("# WS Body")
    );
    assert!(!keep_ws_gl.exists());
    let keep_gl_ws: PathBuf = ws.join(".agents/skills/keep-gl-skill");
    let keep_gl_gl: PathBuf = home.join(".agents/skills/keep-gl-skill");
    fs::create_dir_all(&keep_gl_ws).unwrap();
    fs::create_dir_all(&keep_gl_gl).unwrap();
    fs::write(
        keep_gl_ws.join("SKILL.md"),
        "---\nname: keep-gl-skill\ndescription: WS copy\n---\n# WS Body\n",
    )
    .unwrap();
    fs::write(
        keep_gl_gl.join("SKILL.md"),
        "---\nname: keep-gl-skill\ndescription: GL copy\n---\n# GL Body\n",
    )
    .unwrap();
    store
        .resolve_cross_scope_duplicate("keep-gl-skill", SkillInstallScope::GlobalDotAgents, false)
        .unwrap();
    assert!(!keep_gl_ws.exists());
    assert!(keep_gl_gl.join("SKILL.md").is_file());
    assert!(
        fs::read_to_string(keep_gl_gl.join("SKILL.md"))
            .unwrap()
            .contains("# GL Body")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(unix)]
#[test]
fn symlinked_scope_and_skill_dirs_do_not_flag_false_duplicate_or_destroy_real_target() {
    let ws_root_link: PathBuf = make_temp_dir("skills-symlink-root-ws");
    let home_root_real: PathBuf = make_temp_dir("skills-symlink-root-home");
    let real_gl_skills: PathBuf = home_root_real.join(".agents/skills");
    let real_skill_dir: PathBuf = real_gl_skills.join("linked-root-skill");
    fs::create_dir_all(&real_skill_dir).unwrap();
    fs::write(
        real_skill_dir.join("SKILL.md"),
        "---\nname: linked-root-skill\ndescription: Shared via symlinked root\n---\n# Shared Root\n",
    )
    .unwrap();
    fs::create_dir_all(ws_root_link.join(".agents")).unwrap();
    symlink(&real_gl_skills, ws_root_link.join(".agents/skills")).unwrap();
    let root_store: DotAgentsSkillStore = DotAgentsSkillStore::new(
        ws_root_link.clone(),
        Some(home_root_real.clone()),
        home_root_real.join(".euv-agent/skill_sources.json"),
    );
    assert!(root_store.scopes_share_physical_root());
    let root_items: Vec<ManagedSkillItem> = root_store.list_skills();
    assert_eq!(root_items.len(), 1);
    assert!(!root_items[0].get_has_duplicate_across_scopes());
    root_store
        .resolve_cross_scope_duplicate(
            "linked-root-skill",
            SkillInstallScope::WorkspaceDotAgents,
            false,
        )
        .unwrap();
    assert!(real_skill_dir.join("SKILL.md").is_file());
    root_store
        .resolve_cross_scope_duplicate(
            "linked-root-skill",
            SkillInstallScope::GlobalDotAgents,
            false,
        )
        .unwrap();
    assert!(real_skill_dir.join("SKILL.md").is_file());
    let ws_distinct: PathBuf = make_temp_dir("skills-symlink-entry-ws");
    let home_distinct: PathBuf = make_temp_dir("skills-symlink-entry-home");
    let gl_target_dir: PathBuf = home_distinct.join(".agents/skills/aliased-skill");
    fs::create_dir_all(&gl_target_dir).unwrap();
    fs::write(
        gl_target_dir.join("SKILL.md"),
        "---\nname: aliased-skill\ndescription: Real global target\n---\n# Real Target\n",
    )
    .unwrap();
    let ws_skills_dir: PathBuf = ws_distinct.join(".agents/skills");
    fs::create_dir_all(&ws_skills_dir).unwrap();
    let ws_alias_link: PathBuf = ws_skills_dir.join("aliased-skill");
    symlink(&gl_target_dir, &ws_alias_link).unwrap();
    let entry_store: DotAgentsSkillStore = DotAgentsSkillStore::new(
        ws_distinct.clone(),
        Some(home_distinct.clone()),
        home_distinct.join(".euv-agent/skill_sources.json"),
    );
    assert!(!entry_store.scopes_share_physical_root());
    let entry_items: Vec<ManagedSkillItem> = entry_store.list_skills();
    assert_eq!(entry_items.len(), 1);
    assert!(!entry_items[0].get_has_duplicate_across_scopes());
    entry_store
        .resolve_cross_scope_duplicate(
            "aliased-skill",
            SkillInstallScope::WorkspaceDotAgents,
            false,
        )
        .unwrap();
    assert!(gl_target_dir.join("SKILL.md").is_file());
    assert!(ws_alias_link.exists());
    entry_store
        .resolve_cross_scope_duplicate("aliased-skill", SkillInstallScope::GlobalDotAgents, false)
        .unwrap();
    assert!(!ws_alias_link.exists());
    assert!(gl_target_dir.join("SKILL.md").is_file());
    let ws_del_link: PathBuf = ws_skills_dir.join("aliased-delete");
    symlink(&gl_target_dir, &ws_del_link).unwrap();
    entry_store
        .delete_skill("aliased-delete", SkillInstallScope::WorkspaceDotAgents)
        .unwrap();
    assert!(!ws_del_link.exists());
    assert!(gl_target_dir.join("SKILL.md").is_file());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_root_link);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home_root_real);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_distinct);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home_distinct);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn shallow_git_skill_fetch_rejects_invalid_dangerous_and_failed_loopback_urls() {
    let invalid_urls: [&str; 4] = ["", "   ", "ftp://example.com/repo", "--upload-pack=id"];
    for raw in invalid_urls {
        let plan: NormalizedSkillUrl =
            NormalizedSkillUrl::new(raw.to_string(), Vec::new(), "r".to_string(), true);
        assert!(fetch_skill_markdown_from_normalized(&plan).is_err());
    }
    let blocked_plan: NormalizedSkillUrl = NormalizedSkillUrl::new(
        "https://example.com/rm -rf /".to_string(),
        Vec::new(),
        "r".to_string(),
        true,
    );
    assert!(fetch_skill_markdown_from_normalized(&blocked_plan).is_err());
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_srv: Arc<AtomicBool> = Arc::clone(&stop);
    let handle: JoinHandle<()> = spawn(move || {
        while let Ok((mut stream, _)) = listener.accept() {
            if stop_srv.load(Ordering::Acquire) {
                break;
            }
            let _: Result<(), io::Error> =
                stream.set_read_timeout(Some(Duration::from_millis(500)));
            let mut buf: [u8; 512] = [0_u8; 512];
            let _: Result<usize, io::Error> = stream.read(&mut buf);
            let resp: &[u8] =
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _: Result<(), io::Error> = stream.write_all(resp);
        }
    });
    let loopback_plan: NormalizedSkillUrl = NormalizedSkillUrl::new(
        format!("http://{addr}/repo.git"),
        Vec::new(),
        "r".to_string(),
        true,
    );
    assert!(fetch_skill_markdown_from_normalized(&loopback_plan).is_err());
    stop.store(true, Ordering::Release);
    let _: Result<TcpStream, io::Error> = TcpStream::connect(addr);
    let _: bool = handle.join().is_ok();
}

#[test]
fn query_routed_skill_catalog_boosts_relevant_skills_within_token_budget() {
    let usage_empty: SkillUsageStore = SkillUsageStore::default();
    assert!(
        DotAgentsSkillStore::format_query_routed_skill_catalog(
            &[],
            &usage_empty,
            1_700_000_000,
            16_000,
            Some("kubernetes"),
        )
        .is_empty()
    );
    let mut always_on: SkillMetadata = SkillMetadata::new(
        "core-rules".to_string(),
        "core-rules".to_string(),
        "Global coding conventions for workspace".to_string(),
        AgentRuleVendor::Codex,
        RuleScope::WorkspaceRoot,
        "/ws/AGENTS.md".to_string(),
    );
    let _: &mut SkillMetadata = always_on.set_activation(RuleActivationKind::AlwaysOn);
    let heavy_unrelated: SkillMetadata = SkillMetadata::new(
        "aaa-finance".to_string(),
        "aaa-finance".to_string(),
        "Quarterly ledger accounting reconciliation invoice payroll tax reporting audit workflow details"
            .to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "/ws/.agents/skills/aaa-finance/SKILL.md".to_string(),
    );
    let k8s_skill: SkillMetadata = SkillMetadata::new(
        "zzz-k8s".to_string(),
        "zzz-k8s".to_string(),
        "Kubernetes helm chart cluster rollout pod readiness verification".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "/ws/.agents/skills/zzz-k8s/SKILL.md".to_string(),
    );
    let cjk_skill: SkillMetadata = SkillMetadata::new(
        "zzz-db-zh".to_string(),
        "zzz-db-zh".to_string(),
        "数据库性能调优慢查询索引分析与连接池排障手册".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "/ws/.agents/skills/zzz-db-zh/SKILL.md".to_string(),
    );
    let discovered: Vec<SkillMetadata> = vec![heavy_unrelated, k8s_skill, cjk_skill, always_on];
    let mut usage: SkillUsageStore = SkillUsageStore::default();
    usage.record_use("aaa-finance", 1_700_000_000);
    usage.record_use("aaa-finance", 1_700_000_001);
    let baseline: Vec<String> = DotAgentsSkillStore::format_budgeted_skill_catalog(
        &discovered,
        &usage,
        1_700_000_010,
        4_000,
    );
    let routed_none: Vec<String> = DotAgentsSkillStore::format_query_routed_skill_catalog(
        &discovered,
        &usage,
        1_700_000_010,
        4_000,
        None,
    );
    let routed_blank: Vec<String> = DotAgentsSkillStore::format_query_routed_skill_catalog(
        &discovered,
        &usage,
        1_700_000_010,
        4_000,
        Some("   "),
    );
    assert_eq!(routed_none, baseline);
    assert_eq!(routed_blank, baseline);
    let routed_en: Vec<String> = DotAgentsSkillStore::format_query_routed_skill_catalog(
        &discovered,
        &usage,
        1_700_000_010,
        5_000,
        Some("kubernetes helm rollout"),
    );
    assert_eq!(routed_en.len(), discovered.len());
    assert!(routed_en[0].contains("core-rules"));
    assert!(routed_en[1].contains("zzz-k8s"));
    assert!(routed_en[1].contains("Kubernetes helm chart"));
    assert!(
        routed_en
            .iter()
            .any(|line: &String| line.contains("aaa-finance"))
    );
    let routed_cjk: Vec<String> = DotAgentsSkillStore::format_query_routed_skill_catalog(
        &discovered,
        &usage,
        1_700_000_010,
        5_000,
        Some("数据库性能调优索引分析"),
    );
    assert_eq!(routed_cjk.len(), discovered.len());
    assert!(routed_cjk[0].contains("core-rules"));
    assert!(routed_cjk[1].contains("zzz-db-zh"));
    assert!(routed_cjk[1].contains("数据库性能调优"));
}
