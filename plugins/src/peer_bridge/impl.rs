use super::*;

/// Construction helpers for [`PeerBridgePlugin`].
impl PeerBridgePlugin {
    /// Creates the mandatory locked `builtin.peer_bridge` plugin instance (disconnected by default for zero idle wakeups).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`PeerBridgePlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_PEER_BRIDGE.to_string(),
            PEER_BRIDGE_NAME.to_string(),
            PEER_BRIDGE_DESC.to_string(),
            PluginCategory::Integration,
            PEER_BRIDGE_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SettingsSection,
            PluginCapability::SlashCommands,
            PluginCapability::BackgroundTick,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS,
            PEER_BRIDGE_SETTINGS_TITLE,
            PEER_BRIDGE_ICON,
            SIDEBAR_ORDER_PEER_BRIDGE,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_HOST, CMD_HOST_USAGE, CMD_HOST_DESC, &[]),
            make_slash_command(CMD_CONNECT, CMD_CONNECT_USAGE, CMD_CONNECT_DESC, &[]),
            make_slash_command(
                CMD_DISCONNECT,
                CMD_DISCONNECT_USAGE,
                CMD_DISCONNECT_DESC,
                &[],
            ),
            make_slash_command(CMD_PEERS, CMD_PEERS_USAGE, CMD_PEERS_DESC, &[]),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self {
            manifest,
            connected: false,
            endpoint: String::new(),
        }
    }
}

/// [`AgentPlugin`] implementation for [`PeerBridgePlugin`].
impl AgentPlugin for PeerBridgePlugin {
    /// Returns the immutable manifest for `builtin.peer_bridge`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Cleanly disconnects peer polling whenever `builtin.peer_bridge` is disabled.
    ///
    /// # Arguments
    ///
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - Always `Ok(())`.
    fn on_disable(&mut self, host: &mut PluginHostContext) -> Result<(), PluginActionError> {
        let _: &mut PluginHostContext = host;
        let _: &mut Self = self.set_connected(false).set_endpoint(String::new());
        Ok(())
    }

    /// Handles peer bridge slash commands (`/host`, `/connect`, `/disconnect`, `/peers`).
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
        let args: &str = request.get_args().trim();
        match trigger.as_str() {
            CMD_HOST => {
                let addr: &str = if args.is_empty() {
                    DEFAULT_HOST_ADDR
                } else {
                    args
                };
                let _: &mut Self = self.set_connected(true).set_endpoint(addr.to_string());
                Some(make_callout_result(
                    true,
                    format!("Peer bridge hosting on `{addr}`."),
                    CALLOUT_PEER_TITLE,
                    format!("Listener active on {addr}."),
                    DynamicTone::Success,
                    Some(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS),
                ))
            }
            CMD_CONNECT => {
                if args.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_CONNECT_USAGE}`"),
                            CALLOUT_PEER_TITLE,
                            format!("Missing peer address. Usage: {CMD_CONNECT_USAGE}"),
                            DynamicTone::Warning,
                            Some(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_CONNECT_USAGE)],
                    ));
                }
                let _: &mut Self = self.set_connected(true).set_endpoint(args.to_string());
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Connected peer bridge to `{args}`."),
                        CALLOUT_PEER_TITLE,
                        format!("Remote session active: {args}"),
                        DynamicTone::Success,
                        Some(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS),
                    ),
                    I18N_PLUGIN_REPLY_PEER_CONNECTED,
                    &[(I18N_ARG_TARGET, args)],
                ))
            }
            CMD_DISCONNECT => {
                let _: &mut Self = self.set_connected(false).set_endpoint(String::new());
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Peer bridge `{STATUS_DISCONNECTED}`."),
                        CALLOUT_PEER_TITLE,
                        format!("Peer session {STATUS_DISCONNECTED}. Background polling paused."),
                        DynamicTone::Neutral,
                        Some(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS),
                    ),
                    I18N_PLUGIN_REPLY_PEER_DISCONNECTED,
                    &[],
                ))
            }
            CMD_PEERS => {
                let status: &str = if self.get_connected() {
                    STATUS_CONNECTED
                } else {
                    STATUS_DISCONNECTED
                };
                let ep: &str = if self.get_endpoint().is_empty() {
                    VALUE_NONE
                } else {
                    self.get_endpoint().as_str()
                };
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Peer bridge status: `{status}` (`{ep}`)."),
                        CALLOUT_PEER_TITLE,
                        format!("Status: {status} · Endpoint: {ep}"),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS),
                    ),
                    I18N_PLUGIN_REPLY_PEER_STATUS,
                    &[(I18N_ARG_STATE, status), (I18N_ARG_TARGET, ep)],
                ))
            }
            _ => None,
        }
    }

    /// Returns the poll interval only while a peer session is connected, preserving zero idle wakeups otherwise.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Poll interval while connected or `None` when disconnected.
    fn next_tick_delay_ms(&self, now_ms: u64) -> Option<u64> {
        let _: u64 = now_ms;
        if self.get_connected() {
            Some(PEER_POLL_INTERVAL_MS)
        } else {
            None
        }
    }
}
