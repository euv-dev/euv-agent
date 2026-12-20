use super::*;

/// Construction helpers for [`CommandPalettePlugin`].
impl CommandPalettePlugin {
    /// Creates the optional `builtin.command_palette` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CommandPalettePlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_COMMAND_PALETTE.to_string(),
            PALETTE_NAME.to_string(),
            PALETTE_DESC.to_string(),
            PluginCategory::Workspace,
            PALETTE_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::OverlayModal,
            PluginCapability::HeaderWidget,
            PluginCapability::SlashCommands,
        ];
        let views: Vec<PluginViewSpec> = vec![
            make_slot_view(
                VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL,
                PALETTE_MODAL_TITLE,
                PALETTE_ICON,
                PluginSlotKind::OverlayModal,
                30,
            ),
            make_slot_view(
                VIEW_ID_BUILTIN_COMMAND_PALETTE_HEADER,
                PALETTE_HEADER_TITLE,
                PALETTE_ICON,
                PluginSlotKind::HeaderWidget,
                40,
            ),
        ];
        let commands: Vec<PluginSlashCommandSpec> = vec![make_slash_command(
            CMD_PALETTE,
            CMD_PALETTE_USAGE,
            CMD_PALETTE_DESC,
            &[],
        )];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }

    /// Matches a natural-language or bilingual CJK/English query against `(id, label, keywords)` candidates using [`PaletteSparseMatcher`].
    ///
    /// # Arguments
    ///
    /// - `&str` - User natural-language command palette query.
    /// - `&[(&str, &str, &str)]` - Candidate `(id, label, keywords)` tuples.
    /// - `usize` - Maximum number of top-ranked hits to return.
    ///
    /// # Returns
    ///
    /// - `Vec<SparseSearchHit>` - Ranked candidate hits ordered by sparse overlap relevance.
    #[must_use]
    pub fn match_natural_language_command(
        query: &str,
        candidates: &[(&str, &str, &str)],
        top_k: usize,
    ) -> Vec<SparseSearchHit> {
        if query.trim().is_empty() || candidates.is_empty() || top_k == 0 {
            return Vec::new();
        }
        let mut matcher: PaletteSparseMatcher = PaletteSparseMatcher::new();
        for &(id, label, keywords) in candidates.iter() {
            matcher.register(id, label, keywords);
        }
        matcher.match_query(query, top_k)
    }
}

/// [`AgentPlugin`] implementation for [`CommandPalettePlugin`].
impl AgentPlugin for CommandPalettePlugin {
    /// Returns the immutable manifest for `builtin.command_palette`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles `/palette` to focus the unified `Cmd+K` fuzzy command palette modal.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured command result when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        if trigger != CMD_PALETTE {
            return None;
        }
        let query: &str = request.get_args().trim();
        let summary: String = if query.is_empty() {
            PALETTE_DEFAULT_HINT.to_string()
        } else {
            format!("Opened Command Palette filtered by `{query}`.")
        };
        let res: PluginCommandResult = make_callout_result(
            true,
            summary.clone(),
            CALLOUT_PALETTE_TITLE,
            summary,
            DynamicTone::Primary,
            Some(VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL),
        );
        if query.is_empty() {
            Some(res)
        } else {
            Some(with_plugin_i18n(
                res,
                I18N_PLUGIN_REPLY_PALETTE_OPENED,
                &[(I18N_ARG_TEXT, query)],
            ))
        }
    }
}
