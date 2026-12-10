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
    let write_failure: PathBuf = root.join("write.json");
    let write_tmp: PathBuf = PathBuf::from(format!("{}{TMP_FILE_SUFFIX}", write_failure.display()));
    fs::create_dir(write_tmp).unwrap();
    let rename_failure: PathBuf = root.join("rename.json");
    fs::create_dir(&rename_failure).unwrap();
    for storage_path in [create_failure, write_failure, rename_failure] {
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
