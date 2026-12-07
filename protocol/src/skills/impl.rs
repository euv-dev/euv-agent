use super::*;

/// Behavioral helpers for [`SkillInstallScope`].
impl SkillInstallScope {
    /// Returns the canonical snake-case wire identifier for this installation scope.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"global_dot_agents"` or `"workspace_dot_agents"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GlobalDotAgents => SKILL_SCOPE_KEY_GLOBAL,
            Self::WorkspaceDotAgents => SKILL_SCOPE_KEY_WORKSPACE,
        }
    }

    /// Returns the concise human-readable scope badge label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"Global"` or `"Workspace"`.
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::GlobalDotAgents => SKILL_SCOPE_LABEL_GLOBAL,
            Self::WorkspaceDotAgents => SKILL_SCOPE_LABEL_WORKSPACE,
        }
    }

    /// Returns the human-readable `.agents` directory path hint for UI selectors.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"~/.agents/skills"` or `".agents/skills"`.
    #[must_use]
    pub fn dir_hint(self) -> &'static str {
        match self {
            Self::GlobalDotAgents => SKILL_SCOPE_DIR_HINT_GLOBAL,
            Self::WorkspaceDotAgents => SKILL_SCOPE_DIR_HINT_WORKSPACE,
        }
    }

    /// Returns the opposite `.agents` installation scope.
    ///
    /// # Returns
    ///
    /// - `Self` - `WorkspaceDotAgents` for `GlobalDotAgents` and vice versa.
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::GlobalDotAgents => Self::WorkspaceDotAgents,
            Self::WorkspaceDotAgents => Self::GlobalDotAgents,
        }
    }

    /// Maps a segmented toggle index (`0 = Workspace`, `1 = Global`) into a [`SkillInstallScope`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based UI toggle index.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `.agents` installation scope.
    #[must_use]
    pub fn from_index(idx: usize) -> Self {
        if idx == 1 {
            Self::GlobalDotAgents
        } else {
            Self::WorkspaceDotAgents
        }
    }

    /// Converts this scope to its zero-based UI toggle index (`0 = Workspace`, `1 = Global`).
    ///
    /// # Returns
    ///
    /// - `usize` - Zero-based toggle index.
    #[must_use]
    pub fn to_index(self) -> usize {
        match self {
            Self::WorkspaceDotAgents => 0,
            Self::GlobalDotAgents => 1,
        }
    }
}

/// Behavioral helpers for [`SkillCollisionResolution`].
impl SkillCollisionResolution {
    /// Returns the canonical snake-case wire identifier for this resolution strategy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"keep_existing"`, `"overwrite_incoming"`, or `"auto_rename"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::KeepExisting => SKILL_RESOLUTION_KEY_KEEP,
            Self::OverwriteIncoming => SKILL_RESOLUTION_KEY_OVERWRITE,
            Self::AutoRename => SKILL_RESOLUTION_KEY_RENAME,
        }
    }

    /// Returns the concise human-readable action label for UI buttons.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"Keep Existing"`, `"Overwrite"`, or `"Auto-Rename"`.
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::KeepExisting => SKILL_RESOLUTION_LABEL_KEEP,
            Self::OverwriteIncoming => SKILL_RESOLUTION_LABEL_OVERWRITE,
            Self::AutoRename => SKILL_RESOLUTION_LABEL_RENAME,
        }
    }
}

/// Default construction for [`SkillSourceRegistry`].
impl Default for SkillSourceRegistry {
    /// Creates an empty URL skill source registry tagged with [`SKILL_SOURCE_REGISTRY_SCHEMA_VERSION`].
    ///
    /// # Returns
    ///
    /// - `Self` - Empty versioned source registry.
    fn default() -> Self {
        Self::new(SKILL_SOURCE_REGISTRY_SCHEMA_VERSION, Vec::new())
    }
}

/// Inherent operations for [`SkillSourceRegistry`].
impl SkillSourceRegistry {
    /// Finds a recorded URL provenance entry matching `(skill_name, scope)` case-insensitively.
    ///
    /// # Arguments
    ///
    /// - `&str` - Installed skill directory name.
    /// - `SkillInstallScope` - Owning `.agents` scope.
    ///
    /// # Returns
    ///
    /// - `Option<&SkillSourceRecord>` - Matching source record if managed via URL.
    #[must_use]
    pub fn find_record(
        &self,
        skill_name: &str,
        scope: SkillInstallScope,
    ) -> Option<&SkillSourceRecord> {
        self.get_records().iter().find(|rec: &&SkillSourceRecord| {
            rec.get_scope() == scope && rec.get_skill_name().eq_ignore_ascii_case(skill_name)
        })
    }

    /// Inserts or replaces a URL source record keyed by `(skill_name, scope)` and keeps records deterministically sorted.
    ///
    /// # Arguments
    ///
    /// - `SkillSourceRecord` - Source provenance record to store.
    pub fn upsert_record(&mut self, record: SkillSourceRecord) {
        let target_name: String = record.get_skill_name().clone();
        let target_scope: SkillInstallScope = record.get_scope();
        let list: &mut Vec<SkillSourceRecord> = self.get_mut_records();
        if let Some(existing) = list.iter_mut().find(|rec: &&mut SkillSourceRecord| {
            rec.get_scope() == target_scope
                && rec.get_skill_name().eq_ignore_ascii_case(&target_name)
        }) {
            *existing = record;
        } else {
            list.push(record);
        }
        list.sort_by(|a: &SkillSourceRecord, b: &SkillSourceRecord| {
            a.get_scope().cmp(&b.get_scope()).then_with(|| {
                a.get_skill_name()
                    .to_ascii_lowercase()
                    .cmp(&b.get_skill_name().to_ascii_lowercase())
            })
        });
    }

    /// Removes any URL source record matching `(skill_name, scope)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Installed skill directory name.
    /// - `SkillInstallScope` - Owning `.agents` scope.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one record was removed.
    pub fn remove_record(&mut self, skill_name: &str, scope: SkillInstallScope) -> bool {
        let list: &mut Vec<SkillSourceRecord> = self.get_mut_records();
        let before: usize = list.len();
        list.retain(|rec: &SkillSourceRecord| {
            !(rec.get_scope() == scope && rec.get_skill_name().eq_ignore_ascii_case(skill_name))
        });
        list.len() != before
    }
}

/// Inherent helpers for [`ManagedSkillItem`].
impl ManagedSkillItem {
    /// Returns the optional remote source URL without panicking on local skills.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Remote source URL when this skill is URL-managed, otherwise `None`.
    #[must_use]
    pub fn try_get_source_url(&self) -> Option<&str> {
        let Self { source_url, .. } = self;
        source_url.as_deref()
    }

    /// Returns the optional last-fetched timestamp without panicking on local skills.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Fetch timestamp when recorded, otherwise `None`.
    #[must_use]
    pub fn try_get_fetched_at(&self) -> Option<&str> {
        let Self { fetched_at, .. } = self;
        fetched_at.as_deref()
    }

    /// Returns `true` when this `.agents` skill has a recorded remote `source_url`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for URL-managed skills, `false` for purely local skills.
    #[must_use]
    pub fn is_url_managed(&self) -> bool {
        self.try_get_source_url()
            .is_some_and(|url: &str| !url.trim().is_empty())
    }

    /// Returns the concise source badge label (`"URL"` or `"Local"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"URL"` when backed by a configured remote URL, otherwise `"Local"`.
    #[must_use]
    pub fn source_badge_label(&self) -> &'static str {
        if self.is_url_managed() {
            SKILL_SOURCE_LABEL_URL
        } else {
            SKILL_SOURCE_LABEL_LOCAL
        }
    }

    /// Returns the concise scope badge label (`"Global"` or `"Workspace"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Human-readable scope badge label.
    #[must_use]
    pub fn scope_badge_label(&self) -> &'static str {
        self.get_scope().display_label()
    }
}

/// Inherent helpers for [`SkillNameConflict`].
impl SkillNameConflict {
    /// Returns the optional previously recorded remote URL of the existing skill without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Saved remote URL for the existing skill, or `None` when local.
    #[must_use]
    pub fn try_get_existing_source_url(&self) -> Option<&str> {
        let Self {
            existing_source_url,
            ..
        } = self;
        existing_source_url.as_deref()
    }

    /// Returns the concise source badge label describing the existing skill (`"URL"` or `"Local"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"URL"` if the existing skill has a saved source URL, else `"Local"`.
    #[must_use]
    pub fn existing_source_label(&self) -> &'static str {
        if self
            .try_get_existing_source_url()
            .is_some_and(|url: &str| !url.trim().is_empty())
        {
            SKILL_SOURCE_LABEL_URL
        } else {
            SKILL_SOURCE_LABEL_LOCAL
        }
    }
}

/// Inherent helpers for [`SkillFetchOutcome`].
impl SkillFetchOutcome {
    /// Returns `true` when this outcome represents an unresolved [`SkillNameConflict`].
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `SkillFetchOutcome::Conflict`.
    #[must_use]
    pub fn is_conflict(&self) -> bool {
        matches!(self, Self::Conflict(_))
    }

    /// Returns a reference to the resulting [`ManagedSkillItem`] for installed or overwritten outcomes.
    ///
    /// # Returns
    ///
    /// - `Option<&ManagedSkillItem>` - Installed/overwritten skill descriptor, or `None` on conflict.
    #[must_use]
    pub fn managed_item(&self) -> Option<&ManagedSkillItem> {
        match self {
            Self::Installed(item) | Self::Overwritten(item) => Some(item),
            Self::Conflict(_) => None,
        }
    }

    /// Returns a reference to the [`SkillNameConflict`] when a collision occurred.
    ///
    /// # Returns
    ///
    /// - `Option<&SkillNameConflict>` - Conflict details, or `None` when installed/overwritten.
    #[must_use]
    pub fn conflict_ref(&self) -> Option<&SkillNameConflict> {
        match self {
            Self::Conflict(conflict) => Some(conflict),
            Self::Installed(_) | Self::Overwritten(_) => None,
        }
    }
}
