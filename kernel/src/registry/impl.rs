use super::*;

/// Safe optional field accessors for [`RegisteredPluginSlot`].
impl RegisteredPluginSlot {
    /// Returns the optional most recent plugin error caption.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional error caption slice.
    #[must_use]
    pub(crate) fn last_error_ref(&self) -> Option<&str> {
        let Self { last_error, .. } = self;
        last_error.as_deref()
    }

    /// Returns the optional raw `plugin.json` manifest string.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional raw JSON slice.
    #[must_use]
    pub(crate) fn raw_manifest_json_ref(&self) -> Option<&str> {
        let Self {
            raw_manifest_json, ..
        } = self;
        raw_manifest_json.as_deref()
    }
}

/// Core microkernel orchestration, O(1) dispatch, lock enforcement, and dynamic plugin lifecycle for [`PluginRegistry`].
impl PluginRegistry {
    /// Creates an empty [`PluginRegistry`] bound to explicit workspace, persistence paths, and external tool executor.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Active workspace root path.
    /// - `PermissionMode` - Initial execution permission posture.
    /// - `PathBuf` - Persistent `plugins.json` file path.
    /// - `PathBuf` - Managed directory housing external dynamic plugin folders.
    /// - `SharedToolExecutor` - External CLI/HTTP/MCP tool transport executor.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized microkernel plugin registry.
    #[must_use]
    pub fn create(
        workspace_root: PathBuf,
        permission_mode: PermissionMode,
        config_path: PathBuf,
        plugins_dir: PathBuf,
        tool_executor: SharedToolExecutor,
    ) -> Self {
        Self {
            slots: Vec::new(),
            id_index: HashMap::new(),
            command_index: HashMap::new(),
            all_command_index: HashMap::new(),
            tool_index: HashMap::new(),
            view_index: HashMap::new(),
            tick_slots: Vec::new(),
            hook_slots: Vec::new(),
            revision: 1,
            config_path,
            plugins_dir,
            host: PluginHostContext::create(workspace_root, permission_mode, tool_executor),
        }
    }

    /// Rebuilds all O(1) dispatch indices and compact active tick/hook slot lists from `slots`.
    fn rebuild_indices(&mut self) {
        let Self {
            slots,
            id_index,
            command_index,
            all_command_index,
            tool_index,
            view_index,
            tick_slots,
            hook_slots,
            revision,
            ..
        } = self;
        id_index.clear();
        command_index.clear();
        all_command_index.clear();
        tool_index.clear();
        view_index.clear();
        tick_slots.clear();
        hook_slots.clear();
        for (idx, slot) in slots.iter().enumerate() {
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            let _: Option<usize> = id_index.insert(manifest.get_id().clone(), idx);
            let is_enabled: bool = slot.get_enabled();
            for cmd in manifest.get_commands().iter() {
                let primary: String = PluginManifest::normalize_slash_trigger(cmd.get_trigger());
                if !primary.is_empty() {
                    let _: Option<usize> = all_command_index.insert(primary.clone(), idx);
                    if is_enabled {
                        let _: Option<usize> = command_index.insert(primary, idx);
                    }
                }
                for alias in cmd.get_aliases().iter() {
                    let norm_alias: String = PluginManifest::normalize_slash_trigger(alias);
                    if !norm_alias.is_empty() {
                        let _: Option<usize> = all_command_index.insert(norm_alias.clone(), idx);
                        if is_enabled {
                            let _: Option<usize> = command_index.insert(norm_alias, idx);
                        }
                    }
                }
            }
            if !is_enabled {
                continue;
            }
            for tool in manifest.get_tools().iter() {
                let _: Option<usize> = tool_index.insert(tool.get_name().clone(), idx);
            }
            for view in manifest.get_views().iter() {
                let _: Option<usize> = view_index.insert(view.get_id().clone(), idx);
            }
            if manifest.has_capability(PluginCapability::BackgroundTick) {
                tick_slots.push(idx);
            }
            if manifest.has_capability(PluginCapability::LifecycleHooks) {
                hook_slots.push(idx);
            }
        }
        *revision = revision.saturating_add(1);
    }

    /// Verifies that `manifest` does not claim any slash command trigger owned by a mandatory locked core plugin.
    ///
    /// # Arguments
    ///
    /// - `&PluginManifest` - Candidate manifest being registered or imported.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` when clean or [`PluginActionError::ReservedTriggerConflict`].
    fn check_reserved_core_triggers(
        &self,
        manifest: &PluginManifest,
    ) -> Result<(), PluginActionError> {
        if manifest.is_required() {
            return Ok(());
        }
        for cmd in manifest.get_commands().iter() {
            let primary: String = PluginManifest::normalize_slash_trigger(cmd.get_trigger());
            if let Some(&owner_idx) = self.get_all_command_index().get(&primary)
                && let Some(owner_slot) = self.get_slots().get(owner_idx)
            {
                let owner_manifest: &PluginManifest = owner_slot.get_plugin().manifest();
                if owner_manifest.is_required() && owner_manifest.get_id() != manifest.get_id() {
                    return Err(PluginActionError::ReservedTriggerConflict {
                        trigger: primary,
                        owner_id: owner_manifest.get_id().clone(),
                    });
                }
            }
            for alias in cmd.get_aliases().iter() {
                let norm_alias: String = PluginManifest::normalize_slash_trigger(alias);
                if let Some(&owner_idx) = self.get_all_command_index().get(&norm_alias)
                    && let Some(owner_slot) = self.get_slots().get(owner_idx)
                {
                    let owner_manifest: &PluginManifest = owner_slot.get_plugin().manifest();
                    if owner_manifest.is_required() && owner_manifest.get_id() != manifest.get_id()
                    {
                        return Err(PluginActionError::ReservedTriggerConflict {
                            trigger: norm_alias,
                            owner_id: owner_manifest.get_id().clone(),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Registers a first-party or external plugin into the registry and updates O(1) lookup tables.
    ///
    /// # Arguments
    ///
    /// - `BoxedAgentPlugin` - Concrete boxed plugin instance.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on success or validation/conflict error.
    pub fn register_plugin(&mut self, plugin: BoxedAgentPlugin) -> Result<(), PluginActionError> {
        self.register_plugin_internal(plugin, None)
    }

    /// Registers a plugin with optional raw JSON manifest retention for external persistence.
    ///
    /// # Arguments
    ///
    /// - `BoxedAgentPlugin` - Concrete boxed plugin instance.
    /// - `Option<String>` - Optional raw `plugin.json` text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on success or validation/conflict error.
    fn register_plugin_internal(
        &mut self,
        mut plugin: BoxedAgentPlugin,
        raw_manifest_json: Option<String>,
    ) -> Result<(), PluginActionError> {
        let manifest: PluginManifest = plugin.manifest().clone();
        PluginManifest::validate(&manifest)?;
        let plugin_id: String = manifest.get_id().clone();
        if self.get_id_index().contains_key(&plugin_id) {
            return Err(PluginActionError::DuplicateId { plugin_id });
        }
        self.check_reserved_core_triggers(&manifest)?;
        let initial_enabled: bool = manifest.is_required() || manifest.get_default_enabled();
        {
            let host: &mut PluginHostContext = self.get_mut_host();
            plugin.on_register(host)?;
            if initial_enabled {
                plugin.on_enable(host)?;
            }
            let _: u64 = host.publish_event(
                &plugin_id,
                PluginEventKind::PluginRegistered,
                format!("Registered plugin '{plugin_id}'"),
            );
        }
        let slot: RegisteredPluginSlot = RegisteredPluginSlot {
            plugin,
            enabled: initial_enabled,
            last_error: None,
            raw_manifest_json,
        };
        self.get_mut_slots().push(slot);
        self.rebuild_indices();
        Ok(())
    }

    /// Enables a registered plugin in O(1) and persists the updated registry configuration.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target plugin identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` when enabled or [`PluginActionError::NotFound`].
    pub fn enable_plugin(&mut self, plugin_id: &str) -> Result<(), PluginActionError> {
        let Some(&idx) = self.get_id_index().get(plugin_id) else {
            return Err(PluginActionError::NotFound {
                plugin_id: plugin_id.to_string(),
            });
        };
        if self
            .get_slots()
            .get(idx)
            .is_some_and(|slot: &RegisteredPluginSlot| slot.get_enabled())
        {
            return Ok(());
        }
        let Self { slots, host, .. } = self;
        if let Some(slot) = slots.get_mut(idx) {
            slot.get_mut_plugin().on_enable(host)?;
            let _: &mut RegisteredPluginSlot = slot.set_enabled(true);
            let _: &mut RegisteredPluginSlot = slot.set_last_error(None);
            let _: u64 = host.publish_event(
                plugin_id,
                PluginEventKind::PluginEnabled,
                format!("Enabled plugin '{plugin_id}'"),
            );
        }
        self.rebuild_indices();
        let _: Result<(), PluginActionError> = self.persist_config();
        Ok(())
    }

    /// Disables an optional plugin in O(1); strictly rejects mandatory locked core plugins with [`PluginActionError::CorePluginLocked`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Target plugin identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` when disabled, [`PluginActionError::CorePluginLocked`], or [`PluginActionError::NotFound`].
    pub fn disable_plugin(&mut self, plugin_id: &str) -> Result<(), PluginActionError> {
        let Some(&idx) = self.get_id_index().get(plugin_id) else {
            return Err(PluginActionError::NotFound {
                plugin_id: plugin_id.to_string(),
            });
        };
        let is_locked: bool = self
            .get_slots()
            .get(idx)
            .is_some_and(|slot: &RegisteredPluginSlot| slot.get_plugin().manifest().is_required());
        if is_locked {
            return Err(PluginActionError::CorePluginLocked {
                plugin_id: plugin_id.to_string(),
            });
        }
        if self
            .get_slots()
            .get(idx)
            .is_some_and(|slot: &RegisteredPluginSlot| !slot.get_enabled())
        {
            return Ok(());
        }
        let Self { slots, host, .. } = self;
        if let Some(slot) = slots.get_mut(idx) {
            slot.get_mut_plugin().on_disable(host)?;
            let _: &mut RegisteredPluginSlot = slot.set_enabled(false);
            let _: u64 = host.publish_event(
                plugin_id,
                PluginEventKind::PluginDisabled,
                format!("Disabled plugin '{plugin_id}'"),
            );
        }
        self.rebuild_indices();
        let _: Result<(), PluginActionError> = self.persist_config();
        Ok(())
    }

    /// Sets the enabled state of `plugin_id`, enforcing the mandatory core plugin lock guard.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target plugin identifier.
    /// - `bool` - Desired enabled state.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` or typed lock/not-found error.
    pub fn set_plugin_enabled(
        &mut self,
        plugin_id: &str,
        enabled: bool,
    ) -> Result<(), PluginActionError> {
        if enabled {
            self.enable_plugin(plugin_id)
        } else {
            self.disable_plugin(plugin_id)
        }
    }

    /// Hot-imports an external dynamic plugin directly from raw `plugin.json` text (works on Native and WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `plugin.json` manifest string.
    /// - `bool` - When `true` on native platforms, writes `<plugins_dir>/<id>/plugin.json` for reloadable persistence.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome summary or validation/conflict error.
    pub fn import_from_json(
        &mut self,
        raw_json: &str,
        persist_to_dir: bool,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let preview: PluginManifest = parse_external_manifest_json(raw_json, None, None)?;
        let plugin_id: String = preview.get_id().clone();
        self.check_reserved_core_triggers(&preview)?;
        let (source_dir, manifest_path): (Option<PathBuf>, Option<PathBuf>) =
            self.maybe_persist_managed_manifest(&plugin_id, raw_json, persist_to_dir)?;
        let loaded: ExternalDynamicPlugin = load_external_plugin_from_json(
            raw_json,
            source_dir.as_deref(),
            manifest_path.as_deref(),
        )?;
        self.install_or_replace_external(loaded)
    }

    /// Writes `raw_json` into the managed plugins directory when `persist_to_dir` is `true` on native targets.
    ///
    /// # Arguments
    ///
    /// - `&str` - Validated plugin identifier.
    /// - `&str` - Raw `plugin.json` manifest text.
    /// - `bool` - Whether to materialize a managed `plugin.json` file on disk.
    ///
    /// # Returns
    ///
    /// - `Result<(Option<PathBuf>, Option<PathBuf>), PluginActionError>` - Managed `(source_dir, manifest_path)` pair.
    #[cfg(not(target_arch = "wasm32"))]
    fn maybe_persist_managed_manifest(
        &self,
        plugin_id: &str,
        raw_json: &str,
        persist_to_dir: bool,
    ) -> Result<(Option<PathBuf>, Option<PathBuf>), PluginActionError> {
        if !persist_to_dir {
            return Ok((None, None));
        }
        let (dir_p, file_p): (PathBuf, PathBuf) =
            write_managed_manifest_file(self.get_plugins_dir(), plugin_id, raw_json)?;
        Ok((Some(dir_p), Some(file_p)))
    }

    /// Returns `(None, None)` on WebAssembly where local managed manifest files are not used.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored plugin identifier.
    /// - `&str` - Ignored raw manifest text.
    /// - `bool` - Ignored persistence flag.
    ///
    /// # Returns
    ///
    /// - `Result<(Option<PathBuf>, Option<PathBuf>), PluginActionError>` - Always `Ok((None, None))`.
    #[cfg(target_arch = "wasm32")]
    fn maybe_persist_managed_manifest(
        &self,
        plugin_id: &str,
        raw_json: &str,
        persist_to_dir: bool,
    ) -> Result<(Option<PathBuf>, Option<PathBuf>), PluginActionError> {
        let _: (&str, &str, bool) = (plugin_id, raw_json, persist_to_dir);
        Ok((None, None))
    }

    /// Hot-imports an external dynamic plugin from a local directory containing `plugin.json` (or a direct `plugin.json` file).
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local directory path or direct `plugin.json` file path.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome or I/O / validation error.
    pub fn import_from_directory(
        &mut self,
        path: &Path,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let loaded: ExternalDynamicPlugin = load_external_plugin_from_dir(path)?;
        self.check_reserved_core_triggers(loaded.get_manifest())?;
        self.install_or_replace_external(loaded)
    }

    /// Generates and hot-imports one of the 1-click sample plugins (`Command`, `CliTool`, or `SkillPack`).
    ///
    /// # Arguments
    ///
    /// - `SamplePluginKind` - Sample plugin archetype to generate and import.
    /// - `bool` - When `true` on native platforms, writes the sample into `~/.euv-agent/plugins/<id>/plugin.json`.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome summary or error.
    pub fn import_sample_plugin(
        &mut self,
        kind: SamplePluginKind,
        persist_to_dir: bool,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let raw_json: String = generate_sample_plugin_manifest(kind);
        self.import_from_json(&raw_json, persist_to_dir)
    }

    /// Installs a validated [`ExternalDynamicPlugin`], cleanly replacing an existing external plugin with the same ID.
    ///
    /// # Arguments
    ///
    /// - `ExternalDynamicPlugin` - Validated external dynamic plugin instance.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome or conflict error if ID belongs to a core/built-in plugin.
    fn install_or_replace_external(
        &mut self,
        loaded: ExternalDynamicPlugin,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let manifest: PluginManifest = loaded.get_manifest().clone();
        let plugin_id: String = manifest.get_id().clone();
        let raw_json: String = loaded.get_raw_manifest_json().clone();
        if let Some(&existing_idx) = self.get_id_index().get(&plugin_id) {
            let existing_is_external: bool =
                self.get_slots()
                    .get(existing_idx)
                    .is_some_and(|slot: &RegisteredPluginSlot| {
                        slot.get_plugin().manifest().is_external()
                    });
            if !existing_is_external {
                return Err(PluginActionError::DuplicateId { plugin_id });
            }
            let Self { slots, host, .. } = self;
            if let Some(slot) = slots.get_mut(existing_idx) {
                if slot.get_enabled() {
                    let _: Result<(), PluginActionError> = slot.get_mut_plugin().on_disable(host);
                }
                let _: Result<(), PluginActionError> = slot.get_mut_plugin().on_unload(host);
                let mut boxed: BoxedAgentPlugin = Box::new(loaded);
                boxed.on_register(host)?;
                boxed.on_enable(host)?;
                let _: &mut RegisteredPluginSlot = slot
                    .set_plugin(boxed)
                    .set_enabled(true)
                    .set_last_error(None)
                    .set_raw_manifest_json(Some(raw_json));
                let _: u64 = host.publish_event(
                    &plugin_id,
                    PluginEventKind::PluginReloaded,
                    format!("Replaced external plugin '{plugin_id}'"),
                );
            }
            self.rebuild_indices();
            let _: Result<(), PluginActionError> = self.persist_config();
            return Ok(DynamicImportOutcome::new(manifest, true));
        }
        self.register_plugin_internal(Box::new(loaded), Some(raw_json))?;
        let _: u64 = self.get_mut_host().publish_event(
            &plugin_id,
            PluginEventKind::PluginImported,
            format!("Imported external plugin '{plugin_id}'"),
        );
        let _: Result<(), PluginActionError> = self.persist_config();
        Ok(DynamicImportOutcome::new(manifest, false))
    }

    /// Hot-reloads an external dynamic plugin from its `plugin.json` file (or inline JSON), preserving its working state on error.
    ///
    /// # Arguments
    ///
    /// - `&str` - External dynamic plugin identifier to reload.
    ///
    /// # Returns
    ///
    /// - `Result<PluginManifest, PluginActionError>` - Freshly reloaded manifest or error.
    pub fn reload_plugin(&mut self, plugin_id: &str) -> Result<PluginManifest, PluginActionError> {
        let Some(&idx) = self.get_id_index().get(plugin_id) else {
            return Err(PluginActionError::NotFound {
                plugin_id: plugin_id.to_string(),
            });
        };
        let (is_external, manifest_path, inline_json, was_enabled): (
            bool,
            String,
            Option<String>,
            bool,
        ) = match self.get_slots().get(idx) {
            Some(slot) => {
                let m: &PluginManifest = slot.get_plugin().manifest();
                let mp: String = m
                    .entrypoint_ref()
                    .map(|ep: &PluginDynamicEntrypoint| ep.get_manifest_path().clone())
                    .unwrap_or_default();
                (
                    m.is_external(),
                    mp,
                    slot.raw_manifest_json_ref().map(str::to_string),
                    slot.get_enabled(),
                )
            }
            None => {
                return Err(PluginActionError::NotFound {
                    plugin_id: plugin_id.to_string(),
                });
            }
        };
        if !is_external {
            return Err(PluginActionError::InvalidManifest {
                reason: ERR_PLUGIN_NOT_RELOADABLE.to_string(),
            });
        }
        let reloaded_res: Result<ExternalDynamicPlugin, PluginActionError> =
            if !manifest_path.trim().is_empty() {
                load_external_plugin_from_dir(Path::new(&manifest_path))
            } else if let Some(raw_text) = inline_json.as_deref() {
                load_external_plugin_from_json(raw_text, None, None)
            } else {
                Err(PluginActionError::InvalidManifest {
                    reason: ERR_PLUGIN_NO_RELOAD_SOURCE.to_string(),
                })
            };
        let reloaded: ExternalDynamicPlugin = match reloaded_res {
            Ok(p) => p,
            Err(err) => {
                if let Some(slot) = self.get_mut_slots().get_mut(idx) {
                    let _: &mut RegisteredPluginSlot = slot.set_last_error(Some(err.summary()));
                }
                return Err(err);
            }
        };
        if let Err(err) = self.check_reserved_core_triggers(reloaded.get_manifest()) {
            if let Some(slot) = self.get_mut_slots().get_mut(idx) {
                let _: &mut RegisteredPluginSlot = slot.set_last_error(Some(err.summary()));
            }
            return Err(err);
        }
        let next_manifest: PluginManifest = reloaded.get_manifest().clone();
        let next_raw: String = reloaded.get_raw_manifest_json().clone();
        let Self { slots, host, .. } = self;
        if let Some(slot) = slots.get_mut(idx) {
            if was_enabled {
                let _: Result<(), PluginActionError> = slot.get_mut_plugin().on_disable(host);
            }
            let _: Result<(), PluginActionError> = slot.get_mut_plugin().on_unload(host);
            let mut boxed: BoxedAgentPlugin = Box::new(reloaded);
            boxed.on_register(host)?;
            if was_enabled {
                boxed.on_enable(host)?;
            }
            let _: &mut RegisteredPluginSlot = slot
                .set_plugin(boxed)
                .set_enabled(was_enabled)
                .set_last_error(None)
                .set_raw_manifest_json(Some(next_raw));
            let _: u64 = host.publish_event(
                plugin_id,
                PluginEventKind::PluginReloaded,
                format!("Reloaded external plugin '{plugin_id}'"),
            );
        }
        self.rebuild_indices();
        let _: Result<(), PluginActionError> = self.persist_config();
        Ok(next_manifest)
    }

    /// Uninstalls an external dynamic plugin; strictly forbids uninstalling mandatory core or first-party built-in plugins.
    ///
    /// # Arguments
    ///
    /// - `&str` - External dynamic plugin identifier to remove.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on removal or lock/builtin/not-found error.
    pub fn uninstall_plugin(&mut self, plugin_id: &str) -> Result<(), PluginActionError> {
        let Some(&idx) = self.get_id_index().get(plugin_id) else {
            return Err(PluginActionError::NotFound {
                plugin_id: plugin_id.to_string(),
            });
        };
        let (is_locked, is_external, source_dir): (bool, bool, String) =
            match self.get_slots().get(idx) {
                Some(slot) => {
                    let m: &PluginManifest = slot.get_plugin().manifest();
                    let src: String = m
                        .entrypoint_ref()
                        .map(|ep: &PluginDynamicEntrypoint| ep.get_source_dir().clone())
                        .unwrap_or_default();
                    (m.is_required(), m.is_external(), src)
                }
                None => {
                    return Err(PluginActionError::NotFound {
                        plugin_id: plugin_id.to_string(),
                    });
                }
            };
        if is_locked {
            return Err(PluginActionError::CorePluginLocked {
                plugin_id: plugin_id.to_string(),
            });
        }
        if !is_external {
            return Err(PluginActionError::CannotUninstallBuiltin {
                plugin_id: plugin_id.to_string(),
            });
        }
        let Self {
            slots,
            host,
            plugins_dir,
            ..
        } = self;
        let mut removed: RegisteredPluginSlot = slots.remove(idx);
        if removed.get_enabled() {
            let _: Result<(), PluginActionError> = removed.get_mut_plugin().on_disable(host);
        }
        let _: Result<(), PluginActionError> = removed.get_mut_plugin().on_unload(host);
        host.kv_clear_plugin(plugin_id);
        let _: u64 = host.publish_event(
            plugin_id,
            PluginEventKind::PluginUninstalled,
            format!("Uninstalled external plugin '{plugin_id}'"),
        );
        cleanup_managed_plugin_dir(plugins_dir, plugin_id, &source_dir);
        self.rebuild_indices();
        let _: Result<(), PluginActionError> = self.persist_config();
        Ok(())
    }

    /// Exports the current enablement overrides and imported external plugins into a persistable [`PluginRegistryConfig`].
    ///
    /// # Returns
    ///
    /// - `PluginRegistryConfig` - Serializable registry configuration snapshot.
    #[must_use]
    pub fn export_config(&self) -> PluginRegistryConfig {
        let mut overrides: BTreeMap<String, bool> = BTreeMap::new();
        let mut imported: Vec<ImportedPluginRecord> = Vec::new();
        for slot in self.get_slots().iter() {
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            if !manifest.is_required() {
                let _: Option<bool> =
                    overrides.insert(manifest.get_id().clone(), slot.get_enabled());
            }
            if manifest.is_external() {
                let (manifest_path, source_dir): (String, String) = match manifest.entrypoint_ref()
                {
                    Some(ep) => (ep.get_manifest_path().clone(), ep.get_source_dir().clone()),
                    None => (String::new(), String::new()),
                };
                let mut rec: ImportedPluginRecord = ImportedPluginRecord::new(
                    manifest.get_id().clone(),
                    manifest_path,
                    source_dir,
                    RUNTIME_IMPORT_STAMP.to_string(),
                );
                let _: &mut ImportedPluginRecord =
                    rec.set_inline_manifest_json(slot.raw_manifest_json_ref().map(str::to_string));
                imported.push(rec);
            }
        }
        let mut cfg: PluginRegistryConfig = PluginRegistryConfig::default();
        let _: &mut PluginRegistryConfig = cfg
            .set_enabled_overrides(overrides)
            .set_imported_plugins(imported);
        cfg
    }

    /// Persists the current registry configuration atomically to `config_path`.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on durable save or [`PluginActionError::IoFailure`].
    pub fn persist_config(&self) -> Result<(), PluginActionError> {
        let cfg: PluginRegistryConfig = self.export_config();
        save_plugin_registry_config(self.get_config_path(), &cfg)
    }

    /// Reconciles a persisted [`PluginRegistryConfig`] onto this registry, re-importing external plugins and forcibly keeping every mandatory core plugin enabled.
    ///
    /// # Arguments
    ///
    /// - `&PluginRegistryConfig` - Loaded plugin registry configuration.
    pub fn apply_persisted_config(&mut self, config: &PluginRegistryConfig) {
        for rec in config.get_imported_plugins().iter() {
            let loaded: Result<ExternalDynamicPlugin, PluginActionError> =
                if !rec.get_manifest_path().trim().is_empty() {
                    let disk_res: Result<ExternalDynamicPlugin, PluginActionError> =
                        load_external_plugin_from_dir(Path::new(rec.get_manifest_path()));
                    match disk_res {
                        Ok(plugin) => Ok(plugin),
                        Err(disk_err) => match rec.inline_manifest_json_ref() {
                            Some(raw_text) => load_external_plugin_from_json(raw_text, None, None),
                            None => Err(disk_err),
                        },
                    }
                } else if let Some(raw_text) = rec.inline_manifest_json_ref() {
                    load_external_plugin_from_json(raw_text, None, None)
                } else {
                    continue;
                };
            match loaded {
                Ok(ext_plugin) => {
                    let raw: String = ext_plugin.get_raw_manifest_json().clone();
                    if let Err(err) = self.register_plugin_internal(Box::new(ext_plugin), Some(raw))
                    {
                        self.get_mut_host().push_log(rec.get_id(), err.summary());
                    }
                }
                Err(err) => {
                    self.get_mut_host().push_log(rec.get_id(), err.summary());
                }
            }
        }
        for (plugin_id, &desired_enabled) in config.get_enabled_overrides().iter() {
            let Some(&idx) = self.get_id_index().get(plugin_id) else {
                continue;
            };
            let is_locked: bool =
                self.get_slots()
                    .get(idx)
                    .is_some_and(|slot: &RegisteredPluginSlot| {
                        slot.get_plugin().manifest().is_required()
                    });
            if is_locked && !desired_enabled {
                self.get_mut_host().push_log(
                    plugin_id,
                    format!("{LOG_MSG_REFUSED_TAMPERED_CORE}: {plugin_id}"),
                );
                continue;
            }
            let current: bool = self
                .get_slots()
                .get(idx)
                .is_some_and(|slot: &RegisteredPluginSlot| slot.get_enabled());
            if current == desired_enabled {
                continue;
            }
            let Self { slots, host, .. } = self;
            if let Some(slot) = slots.get_mut(idx) {
                let res: Result<(), PluginActionError> = if desired_enabled {
                    slot.get_mut_plugin().on_enable(host)
                } else {
                    slot.get_mut_plugin().on_disable(host)
                };
                if res.is_ok() {
                    let _: &mut RegisteredPluginSlot = slot.set_enabled(desired_enabled);
                }
            }
        }
        for slot in self.get_mut_slots().iter_mut() {
            if slot.get_plugin().manifest().is_required() && !slot.get_enabled() {
                let _: &mut RegisteredPluginSlot = slot.set_enabled(true);
            }
        }
        self.rebuild_indices();
    }

    /// Loads `config_path` from disk and reconciles it onto this registry.
    pub fn load_and_apply_persisted_config(&mut self) {
        let cfg: PluginRegistryConfig = load_plugin_registry_config(self.get_config_path());
        self.apply_persisted_config(&cfg);
    }

    /// Returns `true` when `plugin_id` is registered and currently enabled (O(1)).
    ///
    /// # Arguments
    ///
    /// - `&str` - Plugin identifier to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if registered and enabled.
    #[must_use]
    pub fn is_enabled(&self, plugin_id: &str) -> bool {
        self.get_id_index()
            .get(plugin_id)
            .and_then(|&idx: &usize| self.get_slots().get(idx))
            .is_some_and(|slot: &RegisteredPluginSlot| slot.get_enabled())
    }

    /// Returns `true` when `plugin_id` is a mandatory locked core plugin (O(1)).
    ///
    /// # Arguments
    ///
    /// - `&str` - Plugin identifier to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if registered and mandatory locked.
    #[must_use]
    pub fn is_locked(&self, plugin_id: &str) -> bool {
        self.get_id_index()
            .get(plugin_id)
            .and_then(|&idx: &usize| self.get_slots().get(idx))
            .is_some_and(|slot: &RegisteredPluginSlot| slot.get_plugin().manifest().is_required())
    }

    /// Returns a UI-ready [`PluginStatusSnapshot`] for `plugin_id` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&str` - Plugin identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `Option<PluginStatusSnapshot>` - Status snapshot if registered.
    #[must_use]
    pub fn snapshot(&self, plugin_id: &str) -> Option<PluginStatusSnapshot> {
        let &idx: &usize = self.get_id_index().get(plugin_id)?;
        let slot: &RegisteredPluginSlot = self.get_slots().get(idx)?;
        Some(Self::build_snapshot(slot))
    }

    /// Returns ordered UI-ready [`PluginStatusSnapshot`] entries for every registered plugin.
    ///
    /// # Returns
    ///
    /// - `Vec<PluginStatusSnapshot>` - All registered plugin status snapshots.
    #[must_use]
    pub fn snapshots(&self) -> Vec<PluginStatusSnapshot> {
        self.get_slots().iter().map(Self::build_snapshot).collect()
    }

    /// Builds a [`PluginStatusSnapshot`] from a single [`RegisteredPluginSlot`].
    ///
    /// # Arguments
    ///
    /// - `&RegisteredPluginSlot` - Source registry slot.
    ///
    /// # Returns
    ///
    /// - `PluginStatusSnapshot` - Constructed status snapshot.
    #[must_use]
    fn build_snapshot(slot: &RegisteredPluginSlot) -> PluginStatusSnapshot {
        let manifest: PluginManifest = slot.get_plugin().manifest().clone();
        let locked: bool = manifest.is_required();
        let can_uninstall: bool = manifest.is_external() && !locked;
        let can_reload: bool = manifest.is_external()
            && (manifest
                .entrypoint_ref()
                .is_some_and(|ep: &PluginDynamicEntrypoint| ep.get_hot_reloadable())
                || slot.raw_manifest_json_ref().is_some());
        let mut snap: PluginStatusSnapshot = PluginStatusSnapshot::new(
            manifest,
            slot.get_enabled(),
            locked,
            can_uninstall,
            can_reload,
        );
        let _: &mut PluginStatusSnapshot =
            snap.set_last_error(slot.last_error_ref().map(str::to_string));
        snap
    }

    /// Returns all sidebar-visible views contributed by currently enabled plugins, sorted by `(order, view.id)`.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PluginViewSpec)>` - Ordered `(plugin_id, view_spec)` entries.
    #[must_use]
    pub fn enabled_sidebar_views(&self) -> Vec<(String, PluginViewSpec)> {
        let mut out: Vec<(String, PluginViewSpec)> = Vec::new();
        for slot in self.get_slots().iter() {
            if !slot.get_enabled() {
                continue;
            }
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            for view in manifest.get_views().iter() {
                if view.get_show_in_sidebar() {
                    out.push((manifest.get_id().clone(), view.clone()));
                }
            }
        }
        out.sort_by(
            |a: &(String, PluginViewSpec), b: &(String, PluginViewSpec)| {
                a.1.get_order()
                    .cmp(&b.1.get_order())
                    .then_with(|| a.1.get_id().cmp(b.1.get_id()))
            },
        );
        out
    }

    /// Returns all views contributed by currently enabled plugins targeting `target_slot`, sorted by `(order, view.id)`.
    ///
    /// # Arguments
    ///
    /// - `PluginSlotKind` - Target microkernel UI slot kind.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PluginViewSpec)>` - Ordered `(plugin_id, view_spec)` entries for `target_slot`.
    #[must_use]
    pub fn enabled_views_for_slot(
        &self,
        target_slot: PluginSlotKind,
    ) -> Vec<(String, PluginViewSpec)> {
        let mut out: Vec<(String, PluginViewSpec)> = Vec::new();
        for slot in self.get_slots().iter() {
            if !slot.get_enabled() {
                continue;
            }
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            for view in manifest.get_views().iter() {
                if view.get_slot() == target_slot {
                    out.push((manifest.get_id().clone(), view.clone()));
                }
            }
        }
        out.sort_by(
            |a: &(String, PluginViewSpec), b: &(String, PluginViewSpec)| {
                a.1.get_order()
                    .cmp(&b.1.get_order())
                    .then_with(|| a.1.get_id().cmp(b.1.get_id()))
            },
        );
        out
    }

    /// Resolves an enabled view specification by `view_id` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&str` - View identifier to look up.
    ///
    /// # Returns
    ///
    /// - `Option<(String, PluginViewSpec)>` - Owning `(plugin_id, view_spec)` when enabled.
    #[must_use]
    pub fn find_enabled_view(&self, view_id: &str) -> Option<(String, PluginViewSpec)> {
        let &idx: &usize = self.get_view_index().get(view_id)?;
        let slot: &RegisteredPluginSlot = self.get_slots().get(idx)?;
        let manifest: &PluginManifest = slot.get_plugin().manifest();
        let spec: &PluginViewSpec = manifest
            .get_views()
            .iter()
            .find(|v: &&PluginViewSpec| v.get_id() == view_id)?;
        Some((manifest.get_id().clone(), spec.clone()))
    }

    /// Collects all slash command specifications from currently enabled plugins.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PluginSlashCommandSpec)>` - Enabled `(plugin_id, command_spec)` pairs.
    #[must_use]
    pub fn active_commands(&self) -> Vec<(String, PluginSlashCommandSpec)> {
        let mut out: Vec<(String, PluginSlashCommandSpec)> = Vec::new();
        for slot in self.get_slots().iter() {
            if !slot.get_enabled() {
                continue;
            }
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            for cmd in manifest.get_commands().iter() {
                out.push((manifest.get_id().clone(), cmd.clone()));
            }
        }
        out
    }

    /// Collects all LLM-callable tool specifications exclusively from currently enabled plugins.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PluginToolSpec)>` - Active `(plugin_id, tool_spec)` pairs.
    #[must_use]
    pub fn active_tools(&self) -> Vec<(String, PluginToolSpec)> {
        let mut out: Vec<(String, PluginToolSpec)> = Vec::new();
        for slot in self.get_slots().iter() {
            if !slot.get_enabled() {
                continue;
            }
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            for tool in manifest.get_tools().iter() {
                out.push((manifest.get_id().clone(), tool.clone()));
            }
        }
        out
    }

    /// Collects all theme packs contributed by currently enabled plugins.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PluginThemePack)>` - Active `(plugin_id, theme_pack)` pairs.
    #[must_use]
    pub fn active_theme_packs(&self) -> Vec<(String, PluginThemePack)> {
        let mut out: Vec<(String, PluginThemePack)> = Vec::new();
        for slot in self.get_slots().iter() {
            if !slot.get_enabled() {
                continue;
            }
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            if let Some(pack) = manifest.theme_pack_ref() {
                out.push((manifest.get_id().clone(), pack.clone()));
            }
        }
        out
    }

    /// Collects all progressive skill pack descriptors contributed by currently enabled plugins.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PluginSkillPackSpec)>` - Active `(plugin_id, skill_pack)` pairs.
    #[must_use]
    pub fn active_skill_packs(&self) -> Vec<(String, PluginSkillPackSpec)> {
        let mut out: Vec<(String, PluginSkillPackSpec)> = Vec::new();
        for slot in self.get_slots().iter() {
            if !slot.get_enabled() {
                continue;
            }
            let manifest: &PluginManifest = slot.get_plugin().manifest();
            for pack in manifest.get_skill_packs().iter() {
                out.push((manifest.get_id().clone(), pack.clone()));
            }
        }
        out
    }

    /// Resolves `trigger` in O(1), distinguishing enabled plugins, disabled optional plugins, and unknown triggers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw or normalized slash command trigger.
    ///
    /// # Returns
    ///
    /// - `CommandLookupOutcome` - O(1) resolution outcome.
    #[must_use]
    pub fn lookup_command(&self, trigger: &str) -> CommandLookupOutcome {
        let norm: String = PluginManifest::normalize_slash_trigger(trigger);
        if norm.is_empty() {
            return CommandLookupOutcome::NotFound;
        }
        if let Some(&idx) = self.get_command_index().get(&norm)
            && let Some(slot) = self.get_slots().get(idx)
        {
            return CommandLookupOutcome::Enabled {
                plugin_id: slot.get_plugin().manifest().get_id().clone(),
            };
        }
        if let Some(&idx) = self.get_all_command_index().get(&norm)
            && let Some(slot) = self.get_slots().get(idx)
        {
            let m: &PluginManifest = slot.get_plugin().manifest();
            return CommandLookupOutcome::Disabled {
                plugin_id: m.get_id().clone(),
                plugin_name: m.get_name().clone(),
            };
        }
        CommandLookupOutcome::NotFound
    }

    /// Dispatches a slash command in O(1) to its owning enabled plugin after evaluating `PreCommandDispatch` hooks.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Command execution result when handled by an enabled plugin.
    pub fn dispatch_command(
        &mut self,
        request: &PluginCommandRequest,
    ) -> Option<PluginCommandResult> {
        let norm: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let &idx: &usize = self.get_command_index().get(&norm)?;
        let pre_event: PluginHookEvent = PluginHookEvent::new(
            PluginHookKind::PreCommandDispatch,
            norm,
            request.get_raw_input().clone(),
        );
        if let PluginHookDecision::Deny { reason } = self.run_hooks(&pre_event) {
            return Some(PluginCommandResult::new(false, reason));
        }
        let Self { slots, host, .. } = self;
        let slot: &mut RegisteredPluginSlot = slots.get_mut(idx)?;
        match catch_unwind(AssertUnwindSafe(|| {
            slot.get_mut_plugin().handle_command(request, host)
        })) {
            Ok(res) => res,
            Err(_) => {
                let err_msg: String = format!(
                    "plugin `{}` panicked while handling command `{}`",
                    slot.get_plugin().manifest().get_id(),
                    request.get_trigger()
                );
                let _: &mut RegisteredPluginSlot = slot.set_last_error(Some(err_msg.clone()));
                Some(PluginCommandResult::new(false, err_msg))
            }
        }
    }

    /// Dispatches an LLM tool call in O(1) to its owning enabled plugin with `PreToolUse` and `PostToolUse` hook evaluation.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Tool execution output when handled by an enabled plugin.
    pub fn dispatch_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
    ) -> Option<PluginToolCallResult> {
        let &idx: &usize = self.get_tool_index().get(request.get_tool_name())?;
        let pre_event: PluginHookEvent = PluginHookEvent::new(
            PluginHookKind::PreToolUse,
            request.get_tool_name().clone(),
            request.get_arguments_json().clone(),
        );
        if let PluginHookDecision::Deny { reason } = self.run_hooks(&pre_event) {
            return Some(PluginToolCallResult::new(false, reason));
        }
        let result: Option<PluginToolCallResult> = {
            let Self { slots, host, .. } = self;
            let slot: &mut RegisteredPluginSlot = slots.get_mut(idx)?;
            match catch_unwind(AssertUnwindSafe(|| {
                slot.get_mut_plugin().handle_tool_call(request, host)
            })) {
                Ok(res) => res,
                Err(_) => {
                    let err_msg: String = format!(
                        "plugin `{}` panicked while executing tool `{}`",
                        slot.get_plugin().manifest().get_id(),
                        request.get_tool_name()
                    );
                    let _: &mut RegisteredPluginSlot = slot.set_last_error(Some(err_msg.clone()));
                    Some(PluginToolCallResult::new(false, err_msg))
                }
            }
        };
        if let Some(ref outcome) = result {
            let post_event: PluginHookEvent = PluginHookEvent::new(
                PluginHookKind::PostToolUse,
                request.get_tool_name().clone(),
                outcome.get_output().clone(),
            );
            let _: PluginHookDecision = self.run_hooks(&post_event);
        }
        result
    }

    /// Runs `PreToolUse` hooks under the registry lock and, when `request` targets an external transport plugin (`McpBridge`, `Http`, `Cli`, or `StaticTemplate`), extracts a lock-free [`PreparedExternalToolCall`] so network or subprocess I/O can execute concurrently across worker threads without holding the registry mutex.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable plugin registry.
    /// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
    ///
    /// # Returns
    ///
    /// - `Result<Option<PreparedExternalToolCall>, PluginToolCallResult>` - `Ok(Some(prepared))` for lock-free parallel execution, `Ok(None)` for fast in-memory native plugins, or `Err(denied)` when a `PreToolUse` hook rejected the call.
    pub fn prepare_parallel_external_tool(
        &mut self,
        request: &PluginToolCallRequest,
    ) -> Result<Option<PreparedExternalToolCall>, PluginToolCallResult> {
        let Some(&idx) = self.get_tool_index().get(request.get_tool_name()) else {
            return Ok(None);
        };
        let pre_event: PluginHookEvent = PluginHookEvent::new(
            PluginHookKind::PreToolUse,
            request.get_tool_name().clone(),
            request.get_arguments_json().clone(),
        );
        if let PluginHookDecision::Deny { reason } = self.run_hooks(&pre_event) {
            return Err(PluginToolCallResult::new(false, reason));
        }
        let Self { slots, host, .. } = self;
        let Some(slot) = slots.get(idx) else {
            return Ok(None);
        };
        let manifest: &PluginManifest = slot.get_plugin().manifest();
        let Some(spec) = manifest
            .get_tools()
            .iter()
            .find(|item: &&PluginToolSpec| item.get_name() == request.get_tool_name())
        else {
            return Ok(None);
        };
        let Some(transport) = spec.transport_ref() else {
            return Ok(None);
        };
        Ok(Some(PreparedExternalToolCall::new(
            manifest.get_id().clone(),
            spec.get_name().clone(),
            transport.clone(),
            Arc::clone(&host.tool_executor),
            host.workspace_root.clone(),
            host.permission_mode,
        )))
    }

    /// Runs `PreToolUse` hooks for a built-in plugin tool that can execute outside the registry lock (such as OS Accessibility IPC), returning the active [`PermissionMode`] when permitted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable plugin registry.
    /// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
    /// - `&str` - Expected owning plugin identifier (for example `"builtin.computer_use"`).
    ///
    /// # Returns
    ///
    /// - `Result<Option<PermissionMode>, PluginToolCallResult>` - `Ok(Some(mode))` when matched and allowed, `Ok(None)` when disabled/unregistered, or `Err(denied)` when a `PreToolUse` hook blocked execution.
    pub fn prepare_lock_free_plugin_tool(
        &mut self,
        request: &PluginToolCallRequest,
        plugin_id: &str,
    ) -> Result<Option<PermissionMode>, PluginToolCallResult> {
        let Some(&idx) = self.get_tool_index().get(request.get_tool_name()) else {
            return Ok(None);
        };
        let owned_by_plugin: bool =
            self.get_slots()
                .get(idx)
                .is_some_and(|slot: &RegisteredPluginSlot| {
                    slot.get_plugin().manifest().get_id() == plugin_id
                });
        if !owned_by_plugin {
            return Ok(None);
        }
        let pre_event: PluginHookEvent = PluginHookEvent::new(
            PluginHookKind::PreToolUse,
            request.get_tool_name().clone(),
            request.get_arguments_json().clone(),
        );
        if let PluginHookDecision::Deny { reason } = self.run_hooks(&pre_event) {
            return Err(PluginToolCallResult::new(false, reason));
        }
        let Self { host, .. } = self;
        Ok(Some(host.permission_mode))
    }

    /// Completes post-execution auditing (`ToolExecuted` event + `PostToolUse` hooks) after a lock-free [`PreparedExternalToolCall`] finishes on a worker thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable plugin registry.
    /// - `&str` - Owning plugin identifier.
    /// - `&PluginToolCallRequest` - Original tool request.
    /// - `&PluginToolCallResult` - Completed tool execution result.
    pub fn finish_parallel_external_tool(
        &mut self,
        plugin_id: &str,
        request: &PluginToolCallRequest,
        result: &PluginToolCallResult,
    ) {
        let post_event: PluginHookEvent = PluginHookEvent::new(
            PluginHookKind::PostToolUse,
            request.get_tool_name().clone(),
            result.get_output().clone(),
        );
        {
            let Self { host, .. } = self;
            let _: u64 = host.publish_event(
                plugin_id,
                PluginEventKind::ToolExecuted,
                format!("Executed tool {}", request.get_tool_name()),
            );
        }
        let _: PluginHookDecision = self.run_hooks(&post_event);
    }
}

/// Lock-free execution helper on [`PreparedExternalToolCall`].
impl PreparedExternalToolCall {
    /// Executes the prepared external transport (`McpBridge`, `Http`, `Cli`, or `StaticTemplate`) completely outside any [`PluginRegistry`] mutex.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Prepared external tool snapshot.
    /// - `&str` - Serialized JSON arguments payload.
    ///
    /// # Returns
    ///
    /// - `PluginToolCallResult` - Structured execution result.
    #[must_use]
    pub fn execute(&self, args_json: &str) -> PluginToolCallResult {
        let Self {
            plugin_id,
            tool_name,
            transport,
            tool_executor,
            workspace_root,
            permission_mode,
        } = self;
        match tool_executor.execute_transport(
            plugin_id,
            tool_name,
            transport,
            args_json,
            workspace_root,
            *permission_mode,
        ) {
            Ok(res) => res,
            Err(err) => PluginToolCallResult::new(false, err.summary()),
        }
    }
}

impl PluginRegistry {
    /// Evaluates synchronous lifecycle hooks across ONLY currently enabled hook-capable plugins.
    ///
    /// # Arguments
    ///
    /// - `&PluginHookEvent` - Lifecycle hook payload.
    ///
    /// # Returns
    ///
    /// - `PluginHookDecision` - First denial decision, or last annotation, or [`PluginHookDecision::Allow`].
    pub fn run_hooks(&mut self, event: &PluginHookEvent) -> PluginHookDecision {
        let Self {
            slots,
            hook_slots,
            host,
            ..
        } = self;
        let mut final_decision: PluginHookDecision = PluginHookDecision::Allow;
        for &idx in hook_slots.iter() {
            if let Some(slot) = slots.get_mut(idx) {
                let decision: PluginHookDecision = match catch_unwind(AssertUnwindSafe(|| {
                    slot.get_mut_plugin().on_hook(event, host)
                })) {
                    Ok(dec) => dec,
                    Err(_) => {
                        let err_msg: String = format!(
                            "plugin `{}` panicked in hook `{:?}`",
                            slot.get_plugin().manifest().get_id(),
                            event.get_kind()
                        );
                        let _: &mut RegisteredPluginSlot = slot.set_last_error(Some(err_msg));
                        PluginHookDecision::Allow
                    }
                };
                match decision {
                    PluginHookDecision::Deny { .. } => return decision,
                    PluginHookDecision::Annotate { .. } => {
                        final_decision = decision;
                    }
                    PluginHookDecision::Allow => {}
                }
            }
        }
        final_decision
    }

    /// Polls ONLY enabled plugins declaring [`PluginCapability::BackgroundTick`], returning `true` if any plugin updated state.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one ticking plugin reported [`PluginTickOutcome::Updated`].
    pub fn poll_background_ticks(&mut self, now_ms: u64) -> bool {
        let Self {
            slots,
            tick_slots,
            host,
            ..
        } = self;
        let mut any_updated: bool = false;
        for &idx in tick_slots.iter() {
            if let Some(slot) = slots.get_mut(idx) {
                match catch_unwind(AssertUnwindSafe(|| {
                    slot.get_mut_plugin().background_tick(now_ms, host)
                })) {
                    Ok(PluginTickOutcome::Updated) => {
                        any_updated = true;
                    }
                    Ok(PluginTickOutcome::Idle) => {}
                    Err(_) => {
                        let err_msg: String = format!(
                            "plugin `{}` panicked in background_tick",
                            slot.get_plugin().manifest().get_id()
                        );
                        let _: &mut RegisteredPluginSlot = slot.set_last_error(Some(err_msg));
                    }
                }
            }
        }
        any_updated
    }

    /// Computes the minimum millisecond delay until any enabled background-tick plugin needs to wake up, or `None` for zero-wakeup idle sleep.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Shortest wakeup delay in milliseconds or `None` when completely idle.
    #[must_use]
    pub fn next_tick_delay_ms(&self, now_ms: u64) -> Option<u64> {
        let mut min_delay: Option<u64> = None;
        for &idx in self.get_tick_slots().iter() {
            if let Some(slot) = self.get_slots().get(idx)
                && let Some(delay) = slot.get_plugin().next_tick_delay_ms(now_ms)
            {
                min_delay = Some(match min_delay {
                    Some(cur) => cur.min(delay),
                    None => delay,
                });
            }
        }
        min_delay
    }
}

/// Static associated API wrappers on `PluginRegistry`.
impl PluginRegistry {
    /// Loads persisted plugin enablement and imported plugin records from `config_path`, returning defaults when absent.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to the `plugins.json` configuration file.
    ///
    /// # Returns
    ///
    /// - `PluginRegistryConfig` - Loaded plugin configuration or clean default.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn load_config(config_path: &Path) -> PluginRegistryConfig {
        load_plugin_registry_config(config_path)
    }

    /// Returns default in-memory plugin configuration on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored path parameter on `wasm32`.
    ///
    /// # Returns
    ///
    /// - `PluginRegistryConfig` - Clean default plugin configuration.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn load_config(config_path: &Path) -> PluginRegistryConfig {
        load_plugin_registry_config(config_path)
    }
}
