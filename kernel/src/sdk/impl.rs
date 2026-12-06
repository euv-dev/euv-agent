use super::*;

/// Default fallback executor implementation for [`NoopExternalToolExecutor`].
impl ExternalToolExecutor for NoopExternalToolExecutor {
    /// Executes pure [`DynamicToolTransport::StaticTemplate`] payloads and rejects native bridges cleanly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning plugin identifier.
    /// - `&str` - Invoked tool name.
    /// - `&DynamicToolTransport` - Transport specification.
    /// - `&str` - Serialized JSON arguments string.
    /// - `&Path` - Active workspace root path.
    /// - `PermissionMode` - Active permission mode.
    ///
    /// # Returns
    ///
    /// - `Result<PluginToolCallResult, PluginActionError>` - Rendered static response or typed transport error.
    fn execute_transport(
        &self,
        plugin_id: &str,
        tool_name: &str,
        transport: &DynamicToolTransport,
        args_json: &str,
        workspace_root: &Path,
        permission_mode: PermissionMode,
    ) -> Result<PluginToolCallResult, PluginActionError> {
        let _: (&str, PermissionMode) = (tool_name, permission_mode);
        match transport {
            DynamicToolTransport::StaticTemplate {
                response_template,
                blocks,
            } => {
                let ws_text: String = workspace_root.to_string_lossy().to_string();
                let ws_name: String = workspace_root
                    .file_name()
                    .map(|name: &OsStr| name.to_string_lossy().to_string())
                    .filter(|s: &String| !s.is_empty())
                    .unwrap_or_else(|| DEFAULT_WORKSPACE_NAME.to_string());
                let vars: [(&str, &str); 5] = [
                    (VAR_ARGS_JSON, args_json),
                    (VAR_ARGS, args_json),
                    (VAR_WORKSPACE, ws_text.as_str()),
                    (VAR_WORKSPACE_NAME, ws_name.as_str()),
                    (VAR_PLUGIN_ID, plugin_id),
                ];
                let rendered: String = render_template_vars(response_template, &vars);
                let rendered_blocks: Vec<DynamicUiBlock> = blocks
                    .iter()
                    .map(|blk: &DynamicUiBlock| render_block_template_vars(blk, &vars))
                    .collect();
                let mut result: PluginToolCallResult = PluginToolCallResult::new(true, rendered);
                let _: &mut PluginToolCallResult = result.set_blocks(rendered_blocks);
                Ok(result)
            }
            DynamicToolTransport::Cli { .. } => {
                if cfg!(target_arch = "wasm32") {
                    Err(PluginActionError::UnsupportedOnWasm {
                        feature: FEATURE_NAME_CLI_BRIDGE.to_string(),
                    })
                } else {
                    Err(PluginActionError::ExecutionFailed {
                        detail: ERR_NO_EXECUTOR_CONFIGURED.to_string(),
                    })
                }
            }
            DynamicToolTransport::Http { .. } => {
                if cfg!(target_arch = "wasm32") {
                    Err(PluginActionError::UnsupportedOnWasm {
                        feature: FEATURE_NAME_HTTP_BRIDGE.to_string(),
                    })
                } else {
                    Err(PluginActionError::ExecutionFailed {
                        detail: ERR_NO_EXECUTOR_CONFIGURED.to_string(),
                    })
                }
            }
            DynamicToolTransport::McpBridge { .. } => {
                if cfg!(target_arch = "wasm32") {
                    Err(PluginActionError::UnsupportedOnWasm {
                        feature: FEATURE_NAME_MCP_BRIDGE.to_string(),
                    })
                } else {
                    Err(PluginActionError::ExecutionFailed {
                        detail: ERR_NO_EXECUTOR_CONFIGURED.to_string(),
                    })
                }
            }
        }
    }
}

/// Host helper methods for [`PluginHostContext`].
impl PluginHostContext {
    /// Creates an initialized [`PluginHostContext`] with explicit workspace root, permission mode, and tool executor.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Active workspace root path.
    /// - `PermissionMode` - Initial execution permission posture.
    /// - `SharedToolExecutor` - Platform external tool executor implementation.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized plugin host context.
    #[must_use]
    pub fn create(
        workspace_root: PathBuf,
        permission_mode: PermissionMode,
        tool_executor: SharedToolExecutor,
    ) -> Self {
        Self {
            workspace_root,
            active_file: None,
            permission_mode,
            event_bus: PluginEventBus::create(),
            kv_store: BTreeMap::new(),
            emitted_blocks: Vec::new(),
            log_lines: Vec::new(),
            tool_executor,
        }
    }

    /// Returns the short folder name of the active workspace root.
    ///
    /// # Returns
    ///
    /// - `String` - Workspace basename or [`DEFAULT_WORKSPACE_NAME`].
    #[must_use]
    pub fn workspace_name(&self) -> String {
        self.get_workspace_root()
            .file_name()
            .map(|name: &OsStr| name.to_string_lossy().to_string())
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_WORKSPACE_NAME.to_string())
    }

    /// Returns the optional currently previewed workspace-relative file path.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active relative file path slice if set.
    #[must_use]
    pub fn active_file_ref(&self) -> Option<&str> {
        let Self { active_file, .. } = self;
        active_file.as_deref()
    }

    /// Publishes an event onto the host [`PluginEventBus`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Originating plugin identifier.
    /// - `PluginEventKind` - Event classification.
    /// - `String` - Concise event summary.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic assigned event sequence number.
    pub fn publish_event(
        &mut self,
        plugin_id: &str,
        kind: PluginEventKind,
        summary: String,
    ) -> u64 {
        self.get_mut_event_bus().publish(plugin_id, kind, summary)
    }

    /// Appends a diagnostic log entry tagged with `plugin_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Originating plugin identifier.
    /// - `String` - Diagnostic log message.
    pub fn push_log(&mut self, plugin_id: &str, message: String) {
        self.get_mut_log_lines()
            .push((plugin_id.to_string(), message));
    }

    /// Queues an out-of-band [`DynamicUiBlock`] for consumption by the host shell.
    ///
    /// # Arguments
    ///
    /// - `DynamicUiBlock` - Declarative native UI block to emit.
    pub fn emit_block(&mut self, block: DynamicUiBlock) {
        self.get_mut_emitted_blocks().push(block);
    }

    /// Drains and returns all queued dynamic UI blocks emitted since the previous drain.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - Drained dynamic UI blocks.
    pub fn drain_emitted_blocks(&mut self) -> Vec<DynamicUiBlock> {
        let blocks: &mut Vec<DynamicUiBlock> = self.get_mut_emitted_blocks();
        std::mem::take(blocks)
    }

    /// Drains and returns all queued `(plugin_id, message)` log entries.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, String)>` - Drained plugin diagnostic logs.
    pub fn drain_logs(&mut self) -> Vec<(String, String)> {
        let logs: &mut Vec<(String, String)> = self.get_mut_log_lines();
        std::mem::take(logs)
    }

    /// Reads a key from `plugin_id`'s isolated key-value scratchpad.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning plugin identifier.
    /// - `&str` - Lookup key.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Stored value slice when present.
    #[must_use]
    pub fn kv_get(&self, plugin_id: &str, key: &str) -> Option<&str> {
        self.get_kv_store()
            .get(plugin_id)
            .and_then(|bucket: &BTreeMap<String, String>| bucket.get(key))
            .map(|val: &String| val.as_str())
    }

    /// Writes a key-value pair into `plugin_id`'s isolated scratchpad.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning plugin identifier.
    /// - `String` - Key string.
    /// - `String` - Value string.
    pub fn kv_set(&mut self, plugin_id: &str, key: String, value: String) {
        let bucket: &mut BTreeMap<String, String> = self
            .get_mut_kv_store()
            .entry(plugin_id.to_string())
            .or_default();
        let _: Option<String> = bucket.insert(key, value);
    }

    /// Removes all scratchpad entries belonging to `plugin_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target plugin identifier.
    pub fn kv_clear_plugin(&mut self, plugin_id: &str) {
        let _: Option<BTreeMap<String, String>> = self.get_mut_kv_store().remove(plugin_id);
    }

    /// Delegates external dynamic tool execution to the configured [`ExternalToolExecutor`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning plugin identifier.
    /// - `&str` - Invoked tool name.
    /// - `&DynamicToolTransport` - Transport specification.
    /// - `&str` - Serialized JSON arguments string.
    ///
    /// # Returns
    ///
    /// - `Result<PluginToolCallResult, PluginActionError>` - Tool output or platform error.
    pub fn execute_external_transport(
        &self,
        plugin_id: &str,
        tool_name: &str,
        transport: &DynamicToolTransport,
        args_json: &str,
    ) -> Result<PluginToolCallResult, PluginActionError> {
        self.get_tool_executor().execute_transport(
            plugin_id,
            tool_name,
            transport,
            args_json,
            self.get_workspace_root(),
            self.get_permission_mode(),
        )
    }
}
