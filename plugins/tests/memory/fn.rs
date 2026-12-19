use super::*;

static MEMORY_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn make_memory_tmp_dir(tag: &str) -> PathBuf {
    let seq: u64 = MEMORY_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("euv-memory-{tag}-{}-{seq}", process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn create_memory_host(root: &Path) -> PluginHostContext {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    PluginHostContext::create(root.to_path_buf(), PermissionMode::default(), exec)
}

fn blocked_memory_path(root: &Path) -> PathBuf {
    let blocker: PathBuf = root.join("blocked");
    fs::write(&blocker, "not a directory").unwrap();
    blocker.join(MEMORY_STORE_FILE_NAME)
}

fn dispatch_memory_command(
    plugin: &mut MemoryPlugin,
    host: &mut PluginHostContext,
    trigger: &str,
    args: &str,
) -> PluginCommandResult {
    let raw: String = if args.is_empty() {
        trigger.to_string()
    } else {
        format!("{trigger} {args}")
    };
    let request: PluginCommandRequest =
        PluginCommandRequest::new(trigger.to_string(), args.to_string(), raw);
    plugin.handle_command(&request, host).unwrap()
}

fn dispatch_memory_tool(
    plugin: &mut MemoryPlugin,
    host: &mut PluginHostContext,
    tool_name: &str,
    arguments_json: &str,
) -> PluginToolCallResult {
    let request: PluginToolCallRequest =
        PluginToolCallRequest::new(tool_name.to_string(), arguments_json.to_string());
    plugin.handle_tool_call(&request, host).unwrap()
}

fn remember_fixture(plugin: &mut MemoryPlugin) -> MemoryEntry {
    plugin
        .remember_entry(CATEGORY_FACT.to_string(), "durable memory".to_string())
        .unwrap()
}

#[test]
fn memory_remember_command_reports_persistence_failure_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("remember-command");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(blocked_memory_path(&root));
    let result: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_REMEMBER, "fact: durable");
    assert!(!result.get_ok());
    assert!(result.get_markdown().contains("Plugin storage error"));
    assert!(plugin.get_store().get_entries().is_empty());
    assert_eq!(plugin.get_store().get_next_seq(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_recall_command_reports_persistence_failure_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("recall-command");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let entry: MemoryEntry = remember_fixture(&mut plugin);
    let _: &mut MemoryPlugin = plugin.set_storage_path(blocked_memory_path(&root));
    let result: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_RECALL, "durable");
    assert!(!result.get_ok());
    assert!(result.get_markdown().contains("Plugin storage error"));
    assert_eq!(plugin.get_store().get_entries()[0].get_recall_count(), 0);
    assert_eq!(plugin.get_store().get_entries()[0].get_id(), entry.get_id());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_forget_command_reports_persistence_failure_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("forget-command");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let entry: MemoryEntry = remember_fixture(&mut plugin);
    let _: &mut MemoryPlugin = plugin.set_storage_path(blocked_memory_path(&root));
    let result: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_FORGET, entry.get_id());
    assert!(!result.get_ok());
    assert!(result.get_markdown().contains("Plugin storage error"));
    assert_eq!(plugin.get_store().get_entries().len(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_remember_tool_reports_persistence_failure_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("remember-tool");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(blocked_memory_path(&root));
    let result: PluginToolCallResult = dispatch_memory_tool(
        &mut plugin,
        &mut host,
        TOOL_MEMORY_REMEMBER,
        r#"{"content":"durable","category":"fact"}"#,
    );
    assert!(!result.get_ok());
    assert!(result.get_output().contains("Plugin storage error"));
    assert!(plugin.get_store().get_entries().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_recall_tool_reports_persistence_failure_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("recall-tool");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let _: MemoryEntry = remember_fixture(&mut plugin);
    let _: &mut MemoryPlugin = plugin.set_storage_path(blocked_memory_path(&root));
    let result: PluginToolCallResult = dispatch_memory_tool(
        &mut plugin,
        &mut host,
        TOOL_MEMORY_RECALL,
        r#"{"query":"durable"}"#,
    );
    assert!(!result.get_ok());
    assert!(result.get_output().contains("Plugin storage error"));
    assert_eq!(plugin.get_store().get_entries()[0].get_recall_count(), 0);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_forget_tool_reports_persistence_failure_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("forget-tool");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let entry: MemoryEntry = remember_fixture(&mut plugin);
    let _: &mut MemoryPlugin = plugin.set_storage_path(blocked_memory_path(&root));
    let result: PluginToolCallResult = dispatch_memory_tool(
        &mut plugin,
        &mut host,
        TOOL_MEMORY_FORGET,
        &format!(r#"{{"id":"{}"}}"#, entry.get_id()),
    );
    assert!(!result.get_ok());
    assert!(result.get_output().contains("Plugin storage error"));
    assert_eq!(plugin.get_store().get_entries().len(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_recall_tool_requires_query_argument() {
    let root: PathBuf = make_memory_tmp_dir("recall-missing-query");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let result: PluginToolCallResult =
        dispatch_memory_tool(&mut plugin, &mut host, TOOL_MEMORY_RECALL, "{}");
    assert!(!result.get_ok());
    assert!(result.get_output().contains("Missing `query` argument."));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_public_mutation_apis_return_persistence_errors_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("public-errors");
    let storage_path: PathBuf = blocked_memory_path(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    let remember_error: PluginActionError = plugin
        .remember_entry(CATEGORY_FACT.to_string(), "durable".to_string())
        .unwrap_err();
    assert!(
        matches!(remember_error, PluginActionError::IoFailure { detail } if !detail.is_empty())
    );
    assert!(plugin.get_store().get_entries().is_empty());
    assert_eq!(plugin.get_store().get_next_seq(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_public_recall_and_forget_return_persistence_errors_without_mutating_store() {
    let root: PathBuf = make_memory_tmp_dir("public-recall-forget-errors");
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let entry: MemoryEntry = remember_fixture(&mut plugin);
    let _: &mut MemoryPlugin = plugin.set_storage_path(blocked_memory_path(&root));
    let recall_error: PluginActionError = plugin.recall_entries("durable").unwrap_err();
    assert!(matches!(recall_error, PluginActionError::IoFailure { detail } if !detail.is_empty()));
    assert_eq!(plugin.get_store().get_entries()[0].get_recall_count(), 0);
    let forget_error: PluginActionError = plugin.forget_entry(entry.get_id()).unwrap_err();
    assert!(matches!(forget_error, PluginActionError::IoFailure { detail } if !detail.is_empty()));
    assert_eq!(plugin.get_store().get_entries().len(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_public_mutation_apis_return_success_and_persist_changes() {
    let root: PathBuf = make_memory_tmp_dir("public-success");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let entry: MemoryEntry = plugin
        .remember_entry(CATEGORY_FACT.to_string(), "durable memory".to_string())
        .unwrap();
    assert_eq!(entry.get_id(), "mem-1");
    let matches: Vec<(u32, MemoryEntry)> = plugin.recall_entries("durable").unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].1.get_recall_count(), 1);
    let reloaded: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    assert_eq!(reloaded.get_store().get_entries()[0].get_recall_count(), 1);
    let missing: usize = plugin.forget_entry("mem-404").unwrap();
    assert_eq!(missing, 0);
    assert_eq!(plugin.get_store().get_entries().len(), 1);
    let removed: usize = plugin.forget_entry(entry.get_id()).unwrap();
    assert_eq!(removed, 1);
    let reloaded_after_forget: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    assert!(reloaded_after_forget.get_store().get_entries().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_remember_tool_persists_entry_and_emits_blocks() {
    let root: PathBuf = make_memory_tmp_dir("remember-tool-success");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let result: PluginToolCallResult = dispatch_memory_tool(
        &mut plugin,
        &mut host,
        TOOL_MEMORY_REMEMBER,
        r#"{"content":"durable","category":"fact"}"#,
    );
    assert!(result.get_ok());
    assert!(result.get_output().contains("durable"));
    assert!(!result.get_blocks().is_empty());
    let reloaded: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    assert_eq!(reloaded.get_store().get_entries().len(), 1);
    assert_eq!(
        reloaded.get_store().get_entries()[0].get_content(),
        "durable"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_empty_store_and_empty_command_arguments_are_handled() {
    let root: PathBuf = make_memory_tmp_dir("empty-commands");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let memory: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, "/memory", "");
    assert!(memory.get_ok());
    assert!(memory.get_markdown().contains("No memories persisted yet"));
    let recall: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_RECALL, "");
    assert!(recall.get_ok());
    assert!(
        recall
            .get_markdown()
            .contains("No persisted memories matched")
    );
    let remember: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_REMEMBER, "   ");
    assert!(!remember.get_ok());
    let empty_category: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_REMEMBER, "fact:");
    assert!(!empty_category.get_ok());
    let forget: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_FORGET, "");
    assert!(!forget.get_ok());
    assert!(plugin.get_store().get_entries().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_empty_recall_query_returns_all_entries_and_persists_recall_counts() {
    let root: PathBuf = make_memory_tmp_dir("empty-recall");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let _: MemoryEntry = remember_fixture(&mut plugin);
    let _: MemoryEntry = plugin
        .remember_entry(CATEGORY_PREFERENCE.to_string(), "second memory".to_string())
        .unwrap();
    let result: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_RECALL, "   ");
    assert!(result.get_ok());
    assert!(
        result
            .get_markdown()
            .contains("Recalled 2 memory entry(ies)")
    );
    assert_eq!(plugin.get_store().get_entries()[0].get_recall_count(), 1);
    assert_eq!(plugin.get_store().get_entries()[1].get_recall_count(), 1);
    let reloaded: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    assert_eq!(reloaded.get_store().get_entries()[0].get_recall_count(), 1);
    assert_eq!(reloaded.get_store().get_entries()[1].get_recall_count(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_forget_missing_entry_returns_not_found_without_persistence() {
    let root: PathBuf = make_memory_tmp_dir("not-found");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(blocked_memory_path(&root));
    let command: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_FORGET, "mem-404");
    assert!(!command.get_ok());
    assert!(command.get_markdown().contains("was not found"));
    let tool: PluginToolCallResult = dispatch_memory_tool(
        &mut plugin,
        &mut host,
        TOOL_MEMORY_FORGET,
        r#"{"id":"mem-404"}"#,
    );
    assert!(!tool.get_ok());
    assert!(tool.get_output().contains("Removed 0 memory entry(ies)"));
    let removed: usize = plugin.forget_entry("mem-404").unwrap();
    assert_eq!(removed, 0);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_forget_all_clears_entries_and_persists_empty_store() {
    let root: PathBuf = make_memory_tmp_dir("forget-all");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let _: MemoryEntry = remember_fixture(&mut plugin);
    let _: MemoryEntry = plugin
        .remember_entry(CATEGORY_PREFERENCE.to_string(), "second memory".to_string())
        .unwrap();
    let result: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_FORGET, " ALL ");
    assert!(result.get_ok());
    assert!(result.get_markdown().contains("Forgot 2 memory entry(ies)"));
    assert!(plugin.get_store().get_entries().is_empty());
    let reloaded: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    assert!(reloaded.get_store().get_entries().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_missing_tool_arguments_are_rejected() {
    let root: PathBuf = make_memory_tmp_dir("missing-tool-args");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let remember: PluginToolCallResult =
        dispatch_memory_tool(&mut plugin, &mut host, TOOL_MEMORY_REMEMBER, "{}");
    assert!(!remember.get_ok());
    assert!(
        remember
            .get_output()
            .contains("Missing `content` argument.")
    );
    let recall: PluginToolCallResult =
        dispatch_memory_tool(&mut plugin, &mut host, TOOL_MEMORY_RECALL, "not-json");
    assert!(!recall.get_ok());
    assert!(recall.get_output().contains("Missing `query` argument."));
    let forget: PluginToolCallResult =
        dispatch_memory_tool(&mut plugin, &mut host, TOOL_MEMORY_FORGET, "{}");
    assert!(!forget.get_ok());
    assert!(forget.get_output().contains("Missing `id` argument."));
    assert!(plugin.get_store().get_entries().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_unknown_command_and_tool_are_not_handled() {
    let root: PathBuf = make_memory_tmp_dir("unknown");
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin =
        MemoryPlugin::with_storage_path(root.join(MEMORY_STORE_FILE_NAME));
    let command: PluginCommandRequest = PluginCommandRequest::new(
        "/unknown".to_string(),
        String::new(),
        "/unknown".to_string(),
    );
    let command_result: Option<PluginCommandResult> = plugin.handle_command(&command, &mut host);
    assert!(command_result.is_none());
    let tool: PluginToolCallRequest =
        PluginToolCallRequest::new("unknown_memory_tool".to_string(), "{}".to_string());
    let tool_result: Option<PluginToolCallResult> = plugin.handle_tool_call(&tool, &mut host);
    assert!(tool_result.is_none());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_remember_surfaces_create_write_and_rename_failures() {
    let root: PathBuf = make_memory_tmp_dir("save-branches");
    let create_failure: PathBuf = blocked_memory_path(&root);
    let rename_failure: PathBuf = root.join("rename.json");
    fs::create_dir(&rename_failure).unwrap();
    for storage_path in [create_failure, rename_failure] {
        let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
        let error: PluginActionError = plugin
            .remember_entry(CATEGORY_FACT.to_string(), "durable".to_string())
            .unwrap_err();
        assert!(matches!(error, PluginActionError::IoFailure { detail } if !detail.is_empty()));
        assert!(plugin.get_store().get_entries().is_empty());
        assert_eq!(plugin.get_store().get_next_seq(), 1);
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_no_match_recall_and_forget_do_not_require_persistence() {
    let root: PathBuf = make_memory_tmp_dir("no-save");
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(blocked_memory_path(&root));
    let matches: Vec<(u32, MemoryEntry)> = plugin.recall_entries("missing").unwrap();
    assert!(matches.is_empty());
    let removed: usize = plugin.forget_entry("mem-404").unwrap();
    assert_eq!(removed, 0);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_engram_cjk_and_english_recall_with_grounded_citations() {
    let root: PathBuf = make_memory_tmp_dir("engram-cjk-grounded");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    let zh_entry: MemoryEntry = plugin
        .remember_entry(
            CATEGORY_PREFERENCE.to_string(),
            "用户偏好使用深色主题并开启本地语音识别功能".to_string(),
        )
        .unwrap();
    let fact_entry: MemoryEntry = plugin
        .remember_entry(CATEGORY_FACT.to_string(), "rust_edition: 2024".to_string())
        .unwrap();
    let _: MemoryEntry = plugin
        .remember_entry(
            CATEGORY_PLAYBOOK.to_string(),
            "Run cargo clippy and wasm32 check before publishing".to_string(),
        )
        .unwrap();
    let zh_matches: Vec<(u32, MemoryEntry)> = plugin.recall_entries("深色主题 本地语音").unwrap();
    assert!(!zh_matches.is_empty());
    assert_eq!(zh_matches[0].1.get_id(), zh_entry.get_id());
    let id_matches: Vec<(u32, MemoryEntry)> = plugin.recall_entries(fact_entry.get_id()).unwrap();
    assert!(!id_matches.is_empty());
    assert_eq!(id_matches[0].1.get_id(), fact_entry.get_id());
    let grounded: GroundedPreCheckResult = plugin.ask_grounded("rust_edition is ?");
    assert_eq!(grounded.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(grounded.get_answer(), "2024");
    assert!(!grounded.get_citations().is_empty());
    let cmd_res: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, CMD_RECALL, "rust_edition is ?");
    assert!(cmd_res.get_ok());
    let has_grounded_callout: bool = cmd_res.get_blocks().iter().any(|block: &DynamicUiBlock| {
        matches!(
            block,
            DynamicUiBlock::Callout { title, description, .. }
                if title == CALLOUT_MEMORY_GROUNDED_TITLE && description.contains("2024")
        )
    });
    assert!(has_grounded_callout);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_engram_conflict_warning_and_sleep_consolidation() {
    let root: PathBuf = make_memory_tmp_dir("engram-conflict-sleep");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let mut host: PluginHostContext = create_memory_host(&root);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path);
    let first: PluginCommandResult = dispatch_memory_command(
        &mut plugin,
        &mut host,
        CMD_REMEMBER,
        "fact: rust_edition: 2024",
    );
    assert!(first.get_ok());
    assert!(plugin.last_conflict_note().is_none());
    assert_eq!(first.get_blocks().len(), 2);
    let second: PluginCommandResult = dispatch_memory_command(
        &mut plugin,
        &mut host,
        CMD_REMEMBER,
        "fact: rust_edition = 2021",
    );
    assert!(second.get_ok());
    assert!(plugin.last_conflict_note().is_some());
    let has_conflict_callout: bool = second.get_blocks().iter().any(|block: &DynamicUiBlock| {
        matches!(
            block,
            DynamicUiBlock::Callout { title, tone, .. }
                if title == CALLOUT_MEMORY_CONFLICT_TITLE && *tone == DynamicTone::Warning
        )
    });
    assert!(has_conflict_callout);
    let sleep_cmd: PluginCommandResult =
        dispatch_memory_command(&mut plugin, &mut host, "/memory", "sleep");
    assert!(sleep_cmd.get_ok());
    assert!(sleep_cmd.get_markdown().contains("Consolidated"));
    assert_eq!(sleep_cmd.get_blocks().len(), 3);
    let consolidated_again: usize = plugin.consolidate_memories();
    assert_eq!(consolidated_again, 0);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn memory_engram_sidecar_persistence_fallback_and_rollback_preservation() {
    let root: PathBuf = make_memory_tmp_dir("engram-sidecar");
    let storage_path: PathBuf = root.join(MEMORY_STORE_FILE_NAME);
    let sidecar_path: PathBuf = storage_path.with_extension(MEMORY_ENGRAM_EXTENSION);
    let mut plugin: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let entry: MemoryEntry = plugin
        .remember_entry(
            CATEGORY_FACT.to_string(),
            "workspace_tool: cargo".to_string(),
        )
        .unwrap();
    assert!(sidecar_path.is_file());
    let sidecar_bytes: Vec<u8> = fs::read(&sidecar_path).unwrap();
    assert!(!sidecar_bytes.is_empty());
    let hydrated: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let hydrated_verdict: GroundedPreCheckResult = hydrated.ask_grounded("workspace_tool is ?");
    assert_eq!(
        hydrated_verdict.get_verdict(),
        GroundedVerdictKind::Grounded
    );
    assert_eq!(hydrated_verdict.get_answer(), "cargo");
    fs::write(&sidecar_path, b"corrupt-engram-sidecar").unwrap();
    let rebuilt: MemoryPlugin = MemoryPlugin::with_storage_path(storage_path.clone());
    let rebuilt_verdict: GroundedPreCheckResult = rebuilt.ask_grounded("workspace_tool is ?");
    assert_eq!(rebuilt_verdict.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(rebuilt_verdict.get_answer(), "cargo");
    let _: &mut MemoryPlugin = plugin.set_storage_path(blocked_memory_path(&root));
    let failed: PluginActionError = plugin
        .remember_entry(
            CATEGORY_FACT.to_string(),
            "workspace_tool: bazel".to_string(),
        )
        .unwrap_err();
    assert!(matches!(failed, PluginActionError::IoFailure { .. }));
    assert!(plugin.last_conflict_note().is_none());
    let unchanged_verdict: GroundedPreCheckResult = plugin.ask_grounded("workspace_tool is ?");
    assert_eq!(
        unchanged_verdict.get_verdict(),
        GroundedVerdictKind::Grounded
    );
    assert_eq!(unchanged_verdict.get_answer(), "cargo");
    let _: &mut MemoryPlugin = plugin.set_storage_path(storage_path);
    let removed: usize = plugin.forget_entry(entry.get_id()).unwrap();
    assert_eq!(removed, 1);
    assert!(!sidecar_path.exists());
    let post_forget: GroundedPreCheckResult = plugin.ask_grounded("workspace_tool is ?");
    assert_eq!(post_forget.get_verdict(), GroundedVerdictKind::Unknown);
    fs::remove_dir_all(&root).unwrap();
}
