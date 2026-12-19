use super::*;

/// Inherent lifecycle operations for [`DotAgentsSkillStore`].
impl DotAgentsSkillStore {
    /// Creates a store rooted at `workspace_root` using the active platform user home and `~/.euv-agent/skill_sources.json`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Store bound to default workspace, user home, and `~/.euv-agent/skill_sources.json`.
    #[must_use]
    pub fn for_workspace(workspace_root: &Path) -> Self {
        Self::new(
            workspace_root.to_path_buf(),
            default_skill_user_home(),
            default_skill_sources_path(),
        )
    }

    /// Returns the optional user home directory without panicking when unavailable.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Configured user home directory, or `None` when unset.
    #[must_use]
    pub fn try_get_user_home(&self) -> Option<&Path> {
        let Self { user_home, .. } = self;
        user_home.as_deref()
    }

    /// Resolves the `.agents/skills` root directory for `scope`.
    ///
    /// # Arguments
    ///
    /// - `SkillInstallScope` - Target `.agents` installation scope.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Absolute path to `<workspace>/.agents/skills` or `~/.agents/skills`.
    pub fn scope_skills_dir(&self, scope: SkillInstallScope) -> Result<PathBuf, String> {
        match scope {
            SkillInstallScope::WorkspaceDotAgents => {
                Ok(self.get_workspace_root().join(DOT_AGENTS_SKILLS_REL_DIR))
            }
            SkillInstallScope::GlobalDotAgents => {
                let Some(home_dir) = self.try_get_user_home() else {
                    return Err(ERR_SKILL_HOME_UNAVAILABLE.to_string());
                };
                Ok(home_dir.join(DOT_AGENTS_SKILLS_REL_DIR))
            }
        }
    }

    /// Loads the persisted [`SkillSourceRegistry`] from `sources_registry_path`.
    ///
    /// # Returns
    ///
    /// - `SkillSourceRegistry` - Loaded URL provenance registry or empty default registry.
    #[must_use]
    pub fn load_registry(&self) -> SkillSourceRegistry {
        load_skill_source_registry(self.get_sources_registry_path())
    }

    /// Atomically saves `registry` to `sources_registry_path`.
    ///
    /// # Arguments
    ///
    /// - `&SkillSourceRegistry` - Registry payload to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable atomic commit or filesystem error.
    pub fn save_registry(&self, registry: &SkillSourceRegistry) -> Result<(), String> {
        save_skill_source_registry(self.get_sources_registry_path(), registry)
    }

    /// Returns `true` when workspace `.agents/skills/` and global `~/.agents/skills/` resolve to the same physical directory.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both scopes alias the identical canonical directory.
    #[must_use]
    pub fn scopes_share_physical_root(&self) -> bool {
        let Ok(ws_dir) = self.scope_skills_dir(SkillInstallScope::WorkspaceDotAgents) else {
            return false;
        };
        let Ok(gl_dir) = self.scope_skills_dir(SkillInstallScope::GlobalDotAgents) else {
            return false;
        };
        paths_resolve_to_same_target(&ws_dir, &gl_dir)
    }

    /// Lists all unified local and URL-managed skills across workspace `.agents/skills/` and `~/.agents/skills/`, flagging cross-scope duplicate names.
    ///
    /// # Returns
    ///
    /// - `Vec<ManagedSkillItem>` - Deterministically sorted managed skill items across both `.agents` scopes.
    #[must_use]
    pub fn list_skills(&self) -> Vec<ManagedSkillItem> {
        let registry: SkillSourceRegistry = self.load_registry();
        let ws_root_dir: Option<PathBuf> = self
            .scope_skills_dir(SkillInstallScope::WorkspaceDotAgents)
            .ok();
        let gl_root_dir: Option<PathBuf> = self
            .scope_skills_dir(SkillInstallScope::GlobalDotAgents)
            .ok();
        let scopes_share_root: bool = match (ws_root_dir.as_deref(), gl_root_dir.as_deref()) {
            (Some(ws_dir), Some(gl_dir)) => paths_resolve_to_same_target(ws_dir, gl_dir),
            _ => false,
        };
        let scan_plan: Vec<(SkillInstallScope, PathBuf)> = if scopes_share_root {
            match gl_root_dir {
                Some(gl_dir) => vec![(SkillInstallScope::GlobalDotAgents, gl_dir)],
                None => Vec::new(),
            }
        } else {
            let mut plan: Vec<(SkillInstallScope, PathBuf)> = Vec::new();
            if let Some(ws_dir) = ws_root_dir {
                plan.push((SkillInstallScope::WorkspaceDotAgents, ws_dir));
            }
            if let Some(gl_dir) = gl_root_dir {
                plan.push((SkillInstallScope::GlobalDotAgents, gl_dir));
            }
            plan
        };
        let mut seen_canon_skill_dirs: HashSet<PathBuf> = HashSet::new();
        let mut items: Vec<ManagedSkillItem> = Vec::new();
        for (scope, root_dir) in scan_plan.into_iter() {
            let scanned: Vec<ManagedSkillItem> =
                scan_dot_agents_scope_dir(&root_dir, scope, &registry);
            for mut item in scanned.into_iter() {
                if scopes_share_root
                    && item.try_get_source_url().is_none()
                    && let Some(alt_rec) = registry.find_record(item.get_name(), scope.opposite())
                {
                    let _: &mut ManagedSkillItem = item
                        .set_source_url(Some(alt_rec.get_source_url().clone()))
                        .set_fetched_at(Some(alt_rec.get_fetched_at().clone()));
                }
                let canon_dir: PathBuf = canonical_or_lexical_path(Path::new(item.get_dir_path()));
                if seen_canon_skill_dirs.insert(canon_dir) {
                    items.push(item);
                }
            }
        }
        let mut name_scopes: HashMap<String, HashSet<SkillInstallScope>> = HashMap::new();
        for item in items.iter() {
            let lower: String = item.get_name().to_ascii_lowercase();
            let _: bool = name_scopes
                .entry(lower)
                .or_default()
                .insert(item.get_scope());
        }
        for item in items.iter_mut() {
            let lower: String = item.get_name().to_ascii_lowercase();
            let is_dup: bool = name_scopes
                .get(&lower)
                .is_some_and(|scopes: &HashSet<SkillInstallScope>| scopes.len() > 1);
            let _: &mut ManagedSkillItem = item.set_has_duplicate_across_scopes(is_dup);
        }
        items.sort_by(|a: &ManagedSkillItem, b: &ManagedSkillItem| {
            a.get_name()
                .to_ascii_lowercase()
                .cmp(&b.get_name().to_ascii_lowercase())
                .then_with(|| a.get_scope().cmp(&b.get_scope()))
        });
        items
    }

    /// Fetches a remote skill URL and installs, overwrites, auto-renames, or reports a [`SkillNameConflict`] without clobbering existing files.
    ///
    /// # Arguments
    ///
    /// - `&str` - Configured remote skill URL (raw `SKILL.md`, GitHub `blob/`, GitHub `tree/`, or GitHub repo).
    /// - `SkillInstallScope` - Target `.agents/skills/` scope.
    /// - `Option<SkillCollisionResolution>` - Optional upfront collision policy (`None` returns `Conflict` on collision).
    ///
    /// # Returns
    ///
    /// - `Result<SkillFetchOutcome, String>` - Installed/overwritten skill or actionable name conflict.
    pub fn fetch_from_url(
        &self,
        url: &str,
        scope: SkillInstallScope,
        resolution: Option<SkillCollisionResolution>,
    ) -> Result<SkillFetchOutcome, String> {
        let normalized: NormalizedSkillUrl = normalize_skill_url(url)?;
        let raw_markdown: String = fetch_skill_markdown_from_normalized(&normalized)?;
        self.install_fetched_markdown(
            normalized.get_original_url(),
            normalized.get_inferred_skill_name(),
            &raw_markdown,
            scope,
            resolution,
        )
    }

    /// Installs already-fetched Markdown content into `scope`, performing strict `.agents` normalization and collision handling without additional network calls.
    ///
    /// # Arguments
    ///
    /// - `&str` - Configured remote source URL to record.
    /// - `&str` - Fallback skill slug inferred from the URL.
    /// - `&str` - Validated raw Markdown payload.
    /// - `SkillInstallScope` - Target `.agents` installation scope.
    /// - `Option<SkillCollisionResolution>` - Optional upfront collision resolution policy.
    ///
    /// # Returns
    ///
    /// - `Result<SkillFetchOutcome, String>` - Installed, overwritten, or conflict outcome.
    pub fn install_fetched_markdown(
        &self,
        source_url: &str,
        fallback_name: &str,
        raw_markdown: &str,
        scope: SkillInstallScope,
        resolution: Option<SkillCollisionResolution>,
    ) -> Result<SkillFetchOutcome, String> {
        let clean_md: String = validate_fetched_skill_markdown(raw_markdown)?;
        let scope_dir: PathBuf = self.scope_skills_dir(scope)?;
        let (skill_name, incoming_desc, _preview): (String, String, String) =
            extract_skill_metadata_from_markdown(&clean_md, fallback_name);
        let existing_md: PathBuf = scope_dir.join(&skill_name).join(SKILL_ENTRY_FILE_NAME);
        if existing_md.is_file() {
            let conflict: SkillNameConflict =
                self.build_name_conflict(&skill_name, scope, source_url, &clean_md)?;
            let Some(policy) = resolution else {
                return Ok(SkillFetchOutcome::Conflict(conflict));
            };
            return match policy {
                SkillCollisionResolution::KeepExisting => {
                    let existing_item: ManagedSkillItem =
                        self.read_single_managed_item(&skill_name, scope)?;
                    Ok(SkillFetchOutcome::Installed(existing_item))
                }
                SkillCollisionResolution::OverwriteIncoming => {
                    let updated: ManagedSkillItem = self
                        .resolve_conflict(&conflict, SkillCollisionResolution::OverwriteIncoming)?
                        .ok_or_else(|| ERR_SKILL_NOT_FOUND.to_string())?;
                    Ok(SkillFetchOutcome::Overwritten(updated))
                }
                SkillCollisionResolution::AutoRename => {
                    let renamed: ManagedSkillItem = self
                        .resolve_conflict(&conflict, SkillCollisionResolution::AutoRename)?
                        .ok_or_else(|| ERR_SKILL_NOT_FOUND.to_string())?;
                    Ok(SkillFetchOutcome::Installed(renamed))
                }
            };
        }
        let formatted_md: String =
            rewrite_skill_frontmatter_name(&clean_md, &skill_name, &incoming_desc);
        let record: SkillSourceRecord = SkillSourceRecord::new(
            skill_name.clone(),
            source_url.trim().to_string(),
            scope,
            current_skill_timestamp(),
            skill_name,
            false,
        );
        let item: ManagedSkillItem = self.write_skill_and_record(record, &formatted_md)?;
        Ok(SkillFetchOutcome::Installed(item))
    }

    /// Applies a user's [`SkillCollisionResolution`] decision to an existing [`SkillNameConflict`] immediately without re-fetching over the network.
    ///
    /// # Arguments
    ///
    /// - `&SkillNameConflict` - Previously detected collision payload holding `incoming_raw_markdown`.
    /// - `SkillCollisionResolution` - User's chosen resolution strategy.
    ///
    /// # Returns
    ///
    /// - `Result<Option<ManagedSkillItem>, String>` - `Ok(None)` when `KeepExisting` preserves the existing file, or `Ok(Some(item))` for overwrite/auto-rename.
    pub fn resolve_conflict(
        &self,
        conflict: &SkillNameConflict,
        resolution: SkillCollisionResolution,
    ) -> Result<Option<ManagedSkillItem>, String> {
        let base_name: String = sanitize_skill_name(conflict.get_skill_name())?;
        let scope: SkillInstallScope = conflict.get_scope();
        match resolution {
            SkillCollisionResolution::KeepExisting => Ok(None),
            SkillCollisionResolution::OverwriteIncoming => {
                let clean_md: String =
                    validate_fetched_skill_markdown(conflict.get_incoming_raw_markdown())?;
                let formatted: String = rewrite_skill_frontmatter_name(
                    &clean_md,
                    &base_name,
                    conflict.get_incoming_description(),
                );
                let record: SkillSourceRecord = SkillSourceRecord::new(
                    base_name.clone(),
                    conflict.get_incoming_source_url().trim().to_string(),
                    scope,
                    current_skill_timestamp(),
                    base_name,
                    false,
                );
                let item: ManagedSkillItem = self.write_skill_and_record(record, &formatted)?;
                Ok(Some(item))
            }
            SkillCollisionResolution::AutoRename => {
                let scope_dir: PathBuf = self.scope_skills_dir(scope)?;
                let target_name: String = next_unique_skill_name(&scope_dir, &base_name)?;
                let clean_md: String =
                    validate_fetched_skill_markdown(conflict.get_incoming_raw_markdown())?;
                let formatted: String = rewrite_skill_frontmatter_name(
                    &clean_md,
                    &target_name,
                    conflict.get_incoming_description(),
                );
                let record: SkillSourceRecord = SkillSourceRecord::new(
                    target_name,
                    conflict.get_incoming_source_url().trim().to_string(),
                    scope,
                    current_skill_timestamp(),
                    base_name,
                    false,
                );
                let item: ManagedSkillItem = self.write_skill_and_record(record, &formatted)?;
                Ok(Some(item))
            }
        }
    }

    /// Re-fetches a URL-managed skill from its saved `source_url` and atomically overwrites its local `.agents/skills/<name>/SKILL.md`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Installed `.agents` skill name.
    /// - `SkillInstallScope` - Scope owning the installed skill.
    ///
    /// # Returns
    ///
    /// - `Result<ManagedSkillItem, String>` - Refreshed managed skill descriptor on success.
    pub fn refetch_and_overwrite(
        &self,
        skill_name: &str,
        scope: SkillInstallScope,
    ) -> Result<ManagedSkillItem, String> {
        let clean_name: &str = validate_existing_skill_name(skill_name)?;
        let registry: SkillSourceRegistry = self.load_registry();
        let record_opt: Option<SkillSourceRecord> = registry
            .find_record(clean_name, scope)
            .cloned()
            .or_else(|| {
                if self.scopes_share_physical_root() {
                    registry.find_record(clean_name, scope.opposite()).cloned()
                } else {
                    None
                }
            });
        let Some(record) = record_opt else {
            return Err(ERR_SKILL_NO_SOURCE_URL.to_string());
        };
        let normalized: NormalizedSkillUrl = normalize_skill_url(record.get_source_url())?;
        let raw_markdown: String = fetch_skill_markdown_from_normalized(&normalized)?;
        let clean_md: String = validate_fetched_skill_markdown(&raw_markdown)?;
        let (_, incoming_desc, _): (String, String, String) =
            extract_skill_metadata_from_markdown(&clean_md, clean_name);
        let formatted: String =
            rewrite_skill_frontmatter_name(&clean_md, clean_name, &incoming_desc);
        let original: String = if record.get_original_name().trim().is_empty() {
            clean_name.to_string()
        } else {
            record.get_original_name().clone()
        };
        let next_record: SkillSourceRecord = SkillSourceRecord::new(
            clean_name.to_string(),
            record.get_source_url().trim().to_string(),
            scope,
            current_skill_timestamp(),
            original,
            record.get_auto_sync(),
        );
        self.write_skill_and_record(next_record, &formatted)
    }

    /// Safely deletes `.agents/skills/<skill_name>` in `scope` with strict path-traversal guards and removes its URL metadata record.
    ///
    /// # Arguments
    ///
    /// - `&str` - Installed skill directory name to remove.
    /// - `SkillInstallScope` - Owning `.agents` scope.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on removal or safety/filesystem error.
    pub fn delete_skill(&self, skill_name: &str, scope: SkillInstallScope) -> Result<(), String> {
        let clean_name: &str = validate_existing_skill_name(skill_name)?;
        let scope_dir: PathBuf = self.scope_skills_dir(scope)?;
        let target_dir: PathBuf = scope_dir.join(clean_name);
        if target_dir.parent() != Some(scope_dir.as_path()) {
            return Err(ERR_SKILL_INVALID_NAME.to_string());
        }
        let target_is_symlink: bool = is_symlink_path(&target_dir);
        if !target_is_symlink && !target_dir.is_dir() {
            return Err(ERR_SKILL_NOT_FOUND.to_string());
        }
        if target_is_symlink {
            remove_symlink_only(&target_dir)?;
        } else {
            fs::remove_dir_all(&target_dir).map_err(|err: io::Error| {
                format!("delete managed skill directory failed: {err}")
            })?;
        }
        let mut registry: SkillSourceRegistry = self.load_registry();
        let mut changed: bool = registry.remove_record(clean_name, scope);
        if self.scopes_share_physical_root() && registry.remove_record(clean_name, scope.opposite())
        {
            changed = true;
        }
        if changed {
            self.save_registry(&registry)?;
        }
        Ok(())
    }

    /// Resolves a duplicate skill name present in both workspace `.agents/skills/` and global `~/.agents/skills/`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Duplicated skill name present across scopes.
    /// - `SkillInstallScope` - Scope whose copy keeps the original skill name.
    /// - `bool` - When `true`, renames the opposite scope's copy to a unique `<name>-2` slug instead of deleting it.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` once the cross-scope collision is eliminated.
    pub fn resolve_cross_scope_duplicate(
        &self,
        skill_name: &str,
        keep_scope: SkillInstallScope,
        auto_rename_other: bool,
    ) -> Result<(), String> {
        let clean_name: &str = validate_existing_skill_name(skill_name)?;
        let other_scope: SkillInstallScope = keep_scope.opposite();
        let keep_dir: PathBuf = self.scope_skills_dir(keep_scope)?;
        let other_dir: PathBuf = self.scope_skills_dir(other_scope)?;
        let keep_skill_dir: PathBuf = keep_dir.join(clean_name);
        let keep_skill_md: PathBuf = keep_skill_dir.join(SKILL_ENTRY_FILE_NAME);
        if !keep_skill_md.is_file() {
            return Err(ERR_SKILL_KEEP_COPY_MISSING.to_string());
        }
        if paths_resolve_to_same_target(&keep_dir, &other_dir) {
            return Ok(());
        }
        let other_skill_dir: PathBuf = other_dir.join(clean_name);
        let other_skill_md: PathBuf = other_skill_dir.join(SKILL_ENTRY_FILE_NAME);
        if !other_skill_md.is_file() {
            return Err(ERR_SKILL_NOT_FOUND.to_string());
        }
        if paths_resolve_to_same_target(&keep_skill_dir, &other_skill_dir) {
            if !auto_rename_other
                && is_symlink_path(&other_skill_dir)
                && !same_lexical_path(&keep_skill_dir, &other_skill_dir)
            {
                remove_symlink_only(&other_skill_dir)?;
                let mut registry: SkillSourceRegistry = self.load_registry();
                if registry.remove_record(clean_name, other_scope) {
                    self.save_registry(&registry)?;
                }
            }
            return Ok(());
        }
        if !auto_rename_other {
            return self.delete_skill(clean_name, other_scope);
        }
        let renamed: String = next_unique_skill_name_across(&[&keep_dir, &other_dir], clean_name)?;
        let dest_skill_dir: PathBuf = other_dir.join(&renamed);
        let raw_other: String = fs::read_to_string(&other_skill_md)
            .map_err(|err: io::Error| format!("read duplicate skill failed: {err}"))?;
        let (_, desc, _): (String, String, String) =
            extract_skill_metadata_from_markdown(&raw_other, &renamed);
        let rewritten: String = rewrite_skill_frontmatter_name(&raw_other, &renamed, &desc);
        fs::rename(&other_skill_dir, &dest_skill_dir)
            .map_err(|err: io::Error| format!("rename duplicate skill dir failed: {err}"))?;
        let dest_md: PathBuf = dest_skill_dir.join(SKILL_ENTRY_FILE_NAME);
        atomic_write_text_file(&dest_md, &rewritten)?;
        let mut registry: SkillSourceRegistry = self.load_registry();
        if let Some(existing_rec) = registry.find_record(clean_name, other_scope).cloned() {
            let _: bool = registry.remove_record(clean_name, other_scope);
            let updated_rec: SkillSourceRecord = SkillSourceRecord::new(
                renamed,
                existing_rec.get_source_url().clone(),
                other_scope,
                existing_rec.get_fetched_at().clone(),
                existing_rec.get_original_name().clone(),
                existing_rec.get_auto_sync(),
            );
            registry.upsert_record(updated_rec);
            self.save_registry(&registry)?;
        }
        Ok(())
    }

    /// Constructs a [`SkillNameConflict`] describing both the existing on-disk skill and incoming remote payload.
    ///
    /// # Arguments
    ///
    /// - `&str` - Colliding canonical skill name.
    /// - `SkillInstallScope` - Scope where the collision occurred.
    /// - `&str` - Incoming remote source URL.
    /// - `&str` - Full incoming raw Markdown payload.
    ///
    /// # Returns
    ///
    /// - `Result<SkillNameConflict, String>` - Complete conflict record ready for UI rendering and zero-refetch resolution.
    fn build_name_conflict(
        &self,
        skill_name: &str,
        scope: SkillInstallScope,
        incoming_url: &str,
        incoming_raw_md: &str,
    ) -> Result<SkillNameConflict, String> {
        let scope_dir: PathBuf = self.scope_skills_dir(scope)?;
        let existing_md: PathBuf = scope_dir.join(skill_name).join(SKILL_ENTRY_FILE_NAME);
        let existing_raw: String = fs::read_to_string(&existing_md).unwrap_or_default();
        let (_, existing_desc, _): (String, String, String) =
            extract_skill_metadata_from_markdown(&existing_raw, skill_name);
        let (_, incoming_desc, incoming_preview): (String, String, String) =
            extract_skill_metadata_from_markdown(incoming_raw_md, skill_name);
        let registry: SkillSourceRegistry = self.load_registry();
        let existing_url: Option<String> = registry
            .find_record(skill_name, scope)
            .map(|rec: &SkillSourceRecord| rec.get_source_url().clone());
        let suggested: String = next_unique_skill_name(&scope_dir, skill_name)?;
        let mut conflict: SkillNameConflict = SkillNameConflict::new(
            skill_name.to_string(),
            scope,
            existing_md.to_string_lossy().to_string(),
            existing_desc,
            incoming_url.to_string(),
            suggested,
            incoming_raw_md.to_string(),
        );
        let _: &mut SkillNameConflict = conflict
            .set_existing_source_url(existing_url)
            .set_incoming_description(incoming_desc)
            .set_incoming_content_preview(incoming_preview);
        Ok(conflict)
    }

    /// Atomically writes `<scope>/<skill_name>/SKILL.md` and updates `skill_sources.json` provenance metadata.
    ///
    /// # Arguments
    ///
    /// - `SkillSourceRecord` - Provenance record identifying the skill name, scope, and source URL.
    /// - `&str` - Final normalized Markdown payload to write.
    ///
    /// # Returns
    ///
    /// - `Result<ManagedSkillItem, String>` - Updated managed skill item reflecting on-disk state.
    fn write_skill_and_record(
        &self,
        record: SkillSourceRecord,
        markdown_content: &str,
    ) -> Result<ManagedSkillItem, String> {
        let skill_name: String = record.get_skill_name().clone();
        let scope: SkillInstallScope = record.get_scope();
        let clean_name: &str = validate_existing_skill_name(&skill_name)?;
        let scope_dir: PathBuf = self.scope_skills_dir(scope)?;
        let skill_dir: PathBuf = scope_dir.join(clean_name);
        if skill_dir.parent() != Some(scope_dir.as_path()) {
            return Err(ERR_SKILL_INVALID_NAME.to_string());
        }
        fs::create_dir_all(&skill_dir)
            .map_err(|err: io::Error| format!("create .agents skill directory failed: {err}"))?;
        let skill_md_path: PathBuf = skill_dir.join(SKILL_ENTRY_FILE_NAME);
        atomic_write_text_file(&skill_md_path, markdown_content)?;
        let mut registry: SkillSourceRegistry = self.load_registry();
        registry.upsert_record(record);
        self.save_registry(&registry)?;
        self.read_single_managed_item(clean_name, scope)
    }

    /// Reads one installed `.agents/skills/<skill_name>/SKILL.md` entry and attaches registry metadata and cross-scope duplicate status.
    ///
    /// # Arguments
    ///
    /// - `&str` - Installed skill directory name.
    /// - `SkillInstallScope` - Owning `.agents` scope.
    ///
    /// # Returns
    ///
    /// - `Result<ManagedSkillItem, String>` - Freshly hydrated managed skill descriptor.
    fn read_single_managed_item(
        &self,
        skill_name: &str,
        scope: SkillInstallScope,
    ) -> Result<ManagedSkillItem, String> {
        let scope_dir: PathBuf = self.scope_skills_dir(scope)?;
        let skill_dir: PathBuf = scope_dir.join(skill_name);
        let skill_md: PathBuf = skill_dir.join(SKILL_ENTRY_FILE_NAME);
        if !skill_md.is_file() {
            return Err(ERR_SKILL_NOT_FOUND.to_string());
        }
        let raw: String = fs::read_to_string(&skill_md)
            .map_err(|err: io::Error| format!("read managed skill failed: {err}"))?;
        let (_, desc, _): (String, String, String) =
            extract_skill_metadata_from_markdown(&raw, skill_name);
        let registry: SkillSourceRegistry = self.load_registry();
        let source_rec: Option<&SkillSourceRecord> = registry.find_record(skill_name, scope);
        let source_url: Option<String> =
            source_rec.map(|rec: &SkillSourceRecord| rec.get_source_url().clone());
        let fetched_at: Option<String> =
            source_rec.map(|rec: &SkillSourceRecord| rec.get_fetched_at().clone());
        let has_dup: bool = if self.scopes_share_physical_root() {
            false
        } else {
            self.scope_skills_dir(scope.opposite())
                .ok()
                .is_some_and(|other_root: PathBuf| {
                    let other_dir: PathBuf = other_root.join(skill_name);
                    let other_md: PathBuf = other_dir.join(SKILL_ENTRY_FILE_NAME);
                    other_md.is_file() && !paths_resolve_to_same_target(&skill_dir, &other_dir)
                })
        };
        let mut item: ManagedSkillItem = ManagedSkillItem::new(
            skill_name.to_string(),
            desc,
            scope,
            skill_dir.to_string_lossy().to_string(),
            skill_md.to_string_lossy().to_string(),
        );
        let _: &mut ManagedSkillItem = item
            .set_source_url(source_url)
            .set_fetched_at(fetched_at)
            .set_has_duplicate_across_scopes(has_dup);
        Ok(item)
    }
}

/// Static associated API wrappers on `DotAgentsSkillStore`.
impl DotAgentsSkillStore {
    /// Resolves the active user home directory on native platforms for `~/.agents/skills/` and `~/.euv-agent/`.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Resolved home directory path, or `None` when unavailable.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn default_user_home() -> Option<PathBuf> {
        default_skill_user_home()
    }

    /// Returns `None` for the user home directory on WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Always `None` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn default_user_home() -> Option<PathBuf> {
        default_skill_user_home()
    }

    /// Resolves a cross-scope duplicate skill existing in both `<workspace>/.agents/skills/` and `~/.agents/skills/`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Active workspace root directory.
    /// - `&str` - Duplicated skill name.
    /// - `SkillInstallScope` - Scope whose copy keeps the original skill name.
    /// - `bool` - When `true`, auto-renames the opposite scope's copy to `<name>-2`; when `false`, deletes the opposite scope's copy.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` once the cross-scope duplicate is resolved.
    pub fn resolve_cross_scope_duplicate_in_workspace(
        workspace_root: &Path,
        skill_name: &str,
        keep_scope: SkillInstallScope,
        auto_rename_other: bool,
    ) -> Result<(), String> {
        resolve_cross_scope_duplicate(workspace_root, skill_name, keep_scope, auto_rename_other)
    }

    /// Returns the default persistent JSON path (`~/.euv-agent/skill-usage.json`) for 30-day half-life skill usage tracking.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Resolved local skill usage JSON path.
    #[must_use]
    pub fn default_usage_path() -> PathBuf {
        default_skill_usage_path()
    }

    /// Loads a [`SkillUsageStore`] from `path`, returning an empty store when absent or unreadable.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Source `skill-usage.json` path.
    ///
    /// # Returns
    ///
    /// - `SkillUsageStore` - Loaded usage store.
    #[must_use]
    pub fn load_usage_store(path: &Path) -> SkillUsageStore {
        load_skill_usage_store(path)
    }

    /// Atomically persists `store` to `path`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `skill-usage.json` path.
    /// - `&SkillUsageStore` - Usage store payload.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or error diagnostic.
    pub fn save_usage_store(path: &Path, store: &SkillUsageStore) -> Result<(), String> {
        save_skill_usage_store(path, store)
    }

    /// Records a single load of `skill_id` at `now_epoch_secs` and persists `skill-usage.json`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `skill-usage.json` path.
    /// - `&str` - Loaded external skill identifier.
    /// - `u64` - Unix UTC timestamp in seconds.
    ///
    /// # Returns
    ///
    /// - `Result<SkillUsageStore, String>` - Updated usage store or error.
    pub fn record_usage_at(
        path: &Path,
        skill_id: &str,
        now_epoch_secs: u64,
    ) -> Result<SkillUsageStore, String> {
        record_skill_usage_at(path, skill_id, now_epoch_secs)
    }

    /// Truncates `raw` to at most `max_chars` Unicode scalar values on a valid UTF-8 boundary.
    ///
    /// # Arguments
    ///
    /// - `&str` - Input UTF-8 string.
    /// - `usize` - Maximum character count.
    ///
    /// # Returns
    ///
    /// - `String` - Safe UTF-8 prefix.
    #[must_use]
    pub fn truncate_utf8_chars(raw: &str, max_chars: usize) -> String {
        truncate_utf8_chars(raw, max_chars)
    }

    /// Computes the Tier 0 skill catalog token budget `min(2% * context_window_tokens, 5_000)`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Effective model context window size in tokens.
    ///
    /// # Returns
    ///
    /// - `usize` - Allocated token budget.
    #[must_use]
    pub fn skill_catalog_token_budget(context_window_tokens: u64) -> usize {
        skill_catalog_token_budget(context_window_tokens)
    }

    /// Formats ranked, budgeted Tier 0 skill catalog bullet lines preserving overflow entries as name+ID lines.
    ///
    /// # Arguments
    ///
    /// - `&[SkillMetadata]` - Discovered external Tier 0 skill descriptors.
    /// - `&SkillUsageStore` - 30-day half-life usage scores and pinned identifiers.
    /// - `u64` - Reference Unix UTC timestamp in seconds.
    /// - `u64` - Effective model context window size in tokens.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Formatted bullet lines.
    #[must_use]
    pub fn format_budgeted_skill_catalog(
        discovered: &[SkillMetadata],
        usage: &SkillUsageStore,
        now_epoch_secs: u64,
        context_window_tokens: u64,
    ) -> Vec<String> {
        format_budgeted_skill_catalog(discovered, usage, now_epoch_secs, context_window_tokens)
    }

    /// Formats ranked, budgeted Tier 0 skill catalog bullet lines with optional query-aware sparse boosting via [`SparseIndexRouter`].
    ///
    /// # Arguments
    ///
    /// - `&[SkillMetadata]` - Discovered external Tier 0 skill descriptors.
    /// - `&SkillUsageStore` - 30-day half-life usage scores and pinned identifiers.
    /// - `u64` - Reference Unix UTC timestamp in seconds.
    /// - `u64` - Effective model context window size in tokens.
    /// - `Option<&str>` - Optional user query or task cue used to prioritize relevant skill descriptions within budget.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Formatted bullet lines preserving overflow entries as name+ID lines.
    #[must_use]
    pub fn format_query_routed_skill_catalog(
        discovered: &[SkillMetadata],
        usage: &SkillUsageStore,
        now_epoch_secs: u64,
        context_window_tokens: u64,
        query_hint: Option<&str>,
    ) -> Vec<String> {
        format_query_routed_skill_catalog(
            discovered,
            usage,
            now_epoch_secs,
            context_window_tokens,
            query_hint,
        )
    }
}
