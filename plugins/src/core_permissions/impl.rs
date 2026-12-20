use super::*;

/// Construction and parsing helpers for [`CorePermissionsPlugin`].
impl CorePermissionsPlugin {
    /// Creates the mandatory locked `core.permissions` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CorePermissionsPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_CORE_PERMISSIONS.to_string(),
            CORE_PERMISSIONS_NAME.to_string(),
            CORE_PERMISSIONS_DESC.to_string(),
            PluginCategory::Core,
            CORE_PERMISSIONS_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SlashCommands,
            PluginCapability::HeaderWidget,
            PluginCapability::LifecycleHooks,
        ];
        let views: Vec<PluginViewSpec> = vec![make_slot_view(
            VIEW_ID_CORE_PERMISSIONS_HEADER,
            CORE_PERMISSIONS_HEADER_TITLE,
            CORE_PERMISSIONS_ICON,
            PluginSlotKind::HeaderWidget,
            20,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_YOLO, CMD_YOLO_USAGE, CMD_YOLO_DESC, &[]),
            make_slash_command(CMD_MODE, CMD_MODE_USAGE, CMD_MODE_DESC, &[]),
            make_slash_command(CMD_PLAN, CMD_PLAN_USAGE, CMD_PLAN_DESC, &[]),
            make_slash_command(CMD_ASK, CMD_ASK_USAGE, CMD_ASK_DESC, &[]),
            make_slash_command(CMD_AUTO, CMD_AUTO_USAGE, CMD_AUTO_DESC, &[]),
            make_slash_command(
                CMD_PERMISSIONS,
                CMD_PERMISSIONS_USAGE,
                CMD_PERMISSIONS_DESC,
                &[],
            ),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }

    /// Parses a user-supplied mode keyword into a [`PermissionMode`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed mode argument string.
    ///
    /// # Returns
    ///
    /// - `Option<PermissionMode>` - Parsed mode when recognized.
    #[must_use]
    fn parse_mode_arg(raw: &str) -> Option<PermissionMode> {
        let lowered: String = raw.trim().to_ascii_lowercase();
        match lowered.as_str() {
            ARG_ASK | ARG_ASK_ALWAYS => Some(PermissionMode::AskAlways),
            ARG_PLAN | ARG_PLAN_READ_ONLY => Some(PermissionMode::PlanReadOnly),
            ARG_EDITS | ARG_ACCEPT_EDITS => Some(PermissionMode::AcceptEdits),
            ARG_AUTO | ARG_AUTO_SAFE => Some(PermissionMode::AutoSafe),
            ARG_YOLO => Some(PermissionMode::Yolo),
            _ => None,
        }
    }
}

/// [`AgentPlugin`] implementation for [`CorePermissionsPlugin`].
impl AgentPlugin for CorePermissionsPlugin {
    /// Returns the immutable manifest for `core.permissions`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles permission slash commands (`/yolo`, `/mode`, `/plan`, `/ask`, `/auto`, `/permissions`).
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context whose permission mode is updated.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured policy update result when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        let next_mode: Option<PermissionMode> = match trigger.as_str() {
            CMD_YOLO => {
                if host.get_permission_mode() == PermissionMode::Yolo {
                    Some(PermissionMode::AskAlways)
                } else {
                    Some(PermissionMode::Yolo)
                }
            }
            CMD_PLAN => Some(PermissionMode::PlanReadOnly),
            CMD_ASK => Some(PermissionMode::AskAlways),
            CMD_AUTO => Some(PermissionMode::AutoSafe),
            CMD_MODE => {
                if args.is_empty() {
                    Some(host.get_permission_mode())
                } else {
                    Self::parse_mode_arg(args)
                }
            }
            CMD_PERMISSIONS => Some(host.get_permission_mode()),
            _ => return None,
        };
        let Some(mode) = next_mode else {
            return Some(with_plugin_i18n(
                make_callout_result(
                    false,
                    format!("Unknown permission mode `{args}`."),
                    CALLOUT_PERMISSIONS_TITLE,
                    format!("Valid modes: {CMD_MODE_USAGE}"),
                    DynamicTone::Warning,
                    None,
                ),
                I18N_PLUGIN_REPLY_PERM_UNKNOWN,
                &[(I18N_ARG_MODE, args)],
            ));
        };
        let _: &mut PluginHostContext = host.set_permission_mode(mode);
        let label: &str = permission_mode_label(mode);
        let tone: DynamicTone = if mode == PermissionMode::Yolo {
            DynamicTone::Warning
        } else {
            DynamicTone::Success
        };
        Some(with_plugin_i18n(
            make_callout_result(
                true,
                format!("Permission mode active: `{label}`."),
                CALLOUT_PERMISSIONS_TITLE,
                format!("Active security posture: {label}"),
                tone,
                None,
            ),
            I18N_PLUGIN_REPLY_PERM_ACTIVE,
            &[(I18N_ARG_MODE, label)],
        ))
    }

    /// Enforces `PlanReadOnly` read-only protection and YOLO audit annotations on `PreToolUse` hooks.
    ///
    /// # Arguments
    ///
    /// - `&PluginHookEvent` - Lifecycle hook payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `PluginHookDecision` - Allow, Deny, or Annotate decision.
    fn on_hook(
        &mut self,
        event: &PluginHookEvent,
        host: &mut PluginHostContext,
    ) -> PluginHookDecision {
        if event.get_kind() != PluginHookKind::PreToolUse {
            return PluginHookDecision::Allow;
        }
        let mode: PermissionMode = host.get_permission_mode();
        if mode.is_yolo() {
            return PluginHookDecision::Annotate {
                note: ANNOTATE_YOLO_AUDIT.to_string(),
            };
        }
        let subject: &str = event.get_subject().as_str();
        if mode == PermissionMode::PlanReadOnly && MUTATING_TOOLS.contains(&subject) {
            return PluginHookDecision::Deny {
                reason: DENY_PLAN_MODE_REASON.to_string(),
            };
        }
        PluginHookDecision::Allow
    }
}
