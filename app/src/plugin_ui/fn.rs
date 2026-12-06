use super::*;

/// Mounts the active center stage view identified by `view_id`, routing compiled views and external dynamic plugin views lazily.
///
/// # Arguments
///
/// - `&str` - Active canonical plugin view identifier (e.g. `"core.chat"`, `"core.plugins"`, `"view.memory"`, or dynamic view ID).
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when mounted inside a compact mobile viewport.
/// - `f32` - Current logical viewport height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` view node handle.
#[must_use]
pub fn mount_plugin_view(
    view_id: &str,
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    vp_height: f32,
) -> NodeId {
    match view_id {
        VIEW_ID_CORE_CHAT => mount_chat_panel(state, tokens, is_compact, vp_height),
        VIEW_ID_BUILTIN_SCHEDULES => mount_schedules_panel(state, tokens),
        VIEW_ID_BUILTIN_SKILLS => mount_progressive_panel(state, tokens),
        VIEW_ID_BUILTIN_TERMINAL => mount_terminal_panel(state, tokens),
        VIEW_ID_BUILTIN_SWARM => mount_swarm_panel(state, tokens),
        VIEW_ID_CORE_PLUGINS => mount_plugins_panel(state, tokens),
        _ => mount_dynamic_plugin_view(state, view_id, tokens),
    }
}

/// Mounts a universal native GPU plugin view for rich first-party plugins (`view.memory`, `view.deepsearch`, `view.replay`) and dynamically imported external plugins.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&str` - Target plugin view identifier.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable dynamic plugin view handle.
#[must_use]
pub fn mount_dynamic_plugin_view(
    state: &AgentClientState,
    view_id: &str,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let snaps: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
    let matched: Option<(PluginStatusSnapshot, PluginViewSpec)> =
        snaps.into_iter().find_map(|snap: PluginStatusSnapshot| {
            let found_view: Option<PluginViewSpec> = snap
                .get_manifest()
                .get_views()
                .iter()
                .find(|v: &&PluginViewSpec| v.get_id().as_str() == view_id)
                .cloned();
            found_view.map(|view_spec: PluginViewSpec| (snap, view_spec))
        });
    let Some((snap, view_spec)) = matched else {
        return mount_chat_panel(state, live_tok, false, 720.0);
    };
    let manifest: &PluginManifest = snap.get_manifest();
    let plugin_id: String = manifest.get_id().clone();
    let heading: String = if view_spec.get_title().trim().is_empty() {
        PUI_FALLBACK_TITLE.to_string()
    } else {
        view_spec.get_title().clone()
    };
    let subtitle_text: String = format!(
        "{} · v{} · {}",
        manifest.get_name(),
        manifest.get_version(),
        manifest.get_description()
    );
    let badge_label: String = if manifest.is_external() {
        PUI_BADGE_IMPORTED.to_string()
    } else {
        PUI_BADGE_BUILTIN.to_string()
    };
    let badge_tone: EuvTone = if manifest.is_external() {
        EuvTone::Primary
    } else {
        EuvTone::Neutral
    };
    let origin_badge: NodeId = view! {
        EuvBadge {
            label: badge_label
            tone: badge_tone
            tokens: live_tok
        }
    };
    let title_style: Style = style! {
        FontSize(geo.get_font_title())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let sub_style: Style = style! {
        FontSize((geo.get_font_body() - 2.0).max(11.0))
        TextColor(pal.get_muted_foreground())
    };
    let header_left_style: Style = style! {
        FlexDirection::Column
        Gap(2.0)
        FlexGrow(1.0)
        MinWidth(Length::Px(0.0))
    };
    let header_right_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let mut header_right_children: Vec<NodeId> = vec![origin_badge];
    if snap.get_can_reload() {
        let st_reload: AgentClientState = state.clone();
        let reload_pid: String = plugin_id.clone();
        let on_reload = move |_: &UiEvent| {
            let _: Result<PluginManifest, PluginActionError> = st_reload.reload_plugin(&reload_pid);
        };
        let reload_btn: NodeId = view! {
            EuvButton {
                label: PUI_BTN_RELOAD.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_reload
            }
        };
        header_right_children.push(reload_btn);
    }
    let header_right: NodeId = view! {
        row {
            style: header_right_style
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for child in header_right_children.into_iter() {
                tree.append_child(header_right, child);
            }
        },
        (),
    );
    let header_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let header_row: NodeId = view! {
        row {
            style: header_row_style
            column {
                style: header_left_style
                text {
                    style: title_style
                    { heading }
                }
                text {
                    style: sub_style
                    { subtitle_text }
                }
            }
            { header_right }
        }
    };
    let mut cmd_row: EuvActionRow = EuvActionRow::new();
    for (idx, cmd_spec) in manifest.get_commands().iter().enumerate() {
        let trigger_str: String = cmd_spec.get_trigger().clone();
        let label_str: String = cmd_spec.get_trigger().clone();
        let st_cmd: AgentClientState = state.clone();
        let on_run_cmd = move |_: &UiEvent| {
            let _: bool = st_cmd.dispatch_plugin_command(&trigger_str);
        };
        let btn: NodeId = if idx == 0 {
            view! {
                EuvButton {
                    label: label_str
                    tokens: live_tok
                    small()
                    on_click: on_run_cmd
                }
            }
        } else {
            view! {
                EuvButton {
                    label: label_str
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_run_cmd
                }
            }
        };
        cmd_row = cmd_row.child(btn);
    }
    let cmd_bar: NodeId = cmd_row.mount();
    let sec_lbl_style: Style = style! {
        FontSize((geo.get_font_body() - 2.0).max(11.0))
        FontWeight::SemiBold
        TextColor(pal.get_muted_foreground())
    };
    let outputs_sig: Signal<BTreeMap<String, Vec<DynamicUiBlock>>> =
        state.get_plugin_view_outputs();
    let default_blocks: Vec<DynamicUiBlock> = view_spec.get_default_blocks().clone();
    let st_blocks: AgentClientState = state.clone();
    let pid_key: String = plugin_id;
    let build_live_blocks = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let cur_pal: ThemePalette = cur_tok.get_palette();
        let cur_geo: ThemeGeometry = cur_tok.get_geometry();
        let map: BTreeMap<String, Vec<DynamicUiBlock>> = outputs_sig.get();
        let active_blocks: Vec<DynamicUiBlock> = map
            .get(&pid_key)
            .cloned()
            .filter(|list: &Vec<DynamicUiBlock>| !list.is_empty())
            .unwrap_or_else(|| default_blocks.clone());
        if active_blocks.is_empty() {
            let hint_style: Style = style! {
                FontSize((cur_geo.get_font_body() - 2.0).max(11.0))
                TextColor(cur_pal.get_muted_foreground())
                Padding(Edges::all(SPACE_MD))
            };
            let empty_node: NodeId = view! {
                text {
                    style: hint_style
                    { PUI_EMPTY_HINT }
                }
            };
            return vec![empty_node];
        }
        active_blocks
            .iter()
            .map(|blk: &DynamicUiBlock| mount_dynamic_ui_block(blk, &st_blocks, cur_tok))
            .collect()
    };
    let blocks_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let content_col_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(960.0))
        FlexDirection::Column
        Gap(SPACE_MD)
        Padding(Edges::all(SPACE_MD))
    };
    let divider: NodeId = EuvDivider::horizontal(live_tok).mount();
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        Overflow::Scroll
    };
    let outer_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Background(pal.get_background())
    };
    view! {
        column {
            style: outer_style
            scroll {
                style: scroll_style
                column {
                    style: content_col_style
                    { header_row }
                    { divider }
                    text {
                        style: sec_lbl_style
                        { PUI_SEC_COMMANDS }
                    }
                    { cmd_bar }
                    text {
                        style: sec_lbl_style
                        { PUI_SEC_OUTPUTS }
                    }
                    column {
                        style: blocks_col_style
                        bind_children: build_live_blocks
                    }
                }
            }
        }
    }
}
