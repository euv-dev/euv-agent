use super::*;

/// Resolves vertical page padding, card padding, and spacing gap from [`UiDensity`].
///
/// # Arguments
///
/// - `UiDensity` - Active visual spacing density preference.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Tuple of `(page_pad_px, card_pad_px, gap_px)`.
#[must_use]
fn resolve_pui_density_metrics(density: UiDensity) -> (f32, f32, f32) {
    match density {
        UiDensity::Compact => (12.0, 10.0, 8.0),
        UiDensity::Comfortable => (16.0, 14.0, 12.0),
        UiDensity::Spacious => (22.0, 18.0, 16.0),
    }
}

/// Resolves surface corner radius from `geo` and [`CornerRadiusPreset`].
///
/// # Arguments
///
/// - `ThemeGeometry` - Active theme geometry metrics.
/// - `CornerRadiusPreset` - User-selected corner roundness preset.
///
/// # Returns
///
/// - `f32` - Effective card corner radius in logical pixels.
#[must_use]
fn resolve_pui_card_radius(geo: ThemeGeometry, preset: CornerRadiusPreset) -> f32 {
    match preset {
        CornerRadiusPreset::Sharp => 4.0,
        CornerRadiusPreset::Balanced => geo.get_radius_lg(),
        CornerRadiusPreset::Rounded => 14.0,
    }
}

/// Mounts a compact `FitContent` metadata chip inside dynamic plugin headers and workbenches.
///
/// # Arguments
///
/// - `String` - Chip display text.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted chip handle.
#[must_use]
fn mount_pui_chip(label: String, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let txt_style: Style = style! {
        FontSize(11.0)
        FontWeight::Medium
        TextColor(pal.get_muted_foreground())
    };
    let chip_style: Style = style! {
        Width(Length::FitContent)
        FlexDirection::Row
        AlignItems::Center
        Padding(Edges::new(2.0, 8.0, 2.0, 8.0))
        Background(pal.get_muted())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_sm())
        FlexShrink(0.0)
    };
    view! {
        row {
            style: chip_style
            text {
                style: txt_style
                { label }
            }
        }
    }
}

/// Mounts a 40px rounded vector icon tile with live 34-theme color remapping.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector glyph drawn inside the tile.
/// - `f32` - Outer corner radius in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted header icon tile handle.
#[must_use]
fn mount_pui_header_icon(glyph: AppIconGlyph, radius_px: f32, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let base_fg: Color = pal.get_primary();
    let tile_style: Style = style! {
        Width(Length::Px(PUI_HEADER_ICON_PX))
        Height(Length::Px(PUI_HEADER_ICON_PX))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Background(pal.get_muted())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(concentric_radius(radius_px, 2.0))
        FlexShrink(0.0)
    };
    let canvas_style: Style = style! {
        Width(Length::Px(20.0))
        Height(Length::Px(20.0))
        PointerEvents::None
    };
    let paint_glyph = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(base_fg, tokens, live_tok);
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    view! {
        row {
            style: tile_style
            canvas {
                style: canvas_style
                painter: paint_glyph
            }
        }
    }
}

/// Mounts the specialized Long-Term Memory interactive workbench (`view.memory`) with inline Remember, Recall, and Refresh controls.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `f32` - Card padding in logical pixels.
/// - `f32` - Card corner radius in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Long-Term Memory workbench card handle.
#[must_use]
fn mount_memory_workbench_card(
    state: &AgentClientState,
    card_pad: f32,
    card_radius: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let fact_sig: Signal<String> = Signal::new(String::new());
    let recall_sig: Signal<String> = Signal::new(String::new());
    let fact_input: NodeId = view! {
        EuvInput {
            value: fact_sig
            placeholder: PUI_MEM_ADD_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let st_rem: AgentClientState = state.clone();
    let on_remember = move |_: &UiEvent| {
        let text: String = fact_sig.get_untracked();
        let trimmed: &str = text.trim();
        if trimmed.is_empty() {
            return;
        }
        let cmd: String = format!("{PUI_CMD_REMEMBER_PREFIX}{trimmed}");
        let _: bool = st_rem.dispatch_plugin_command(&cmd);
        let _: bool = fact_sig.set_if_changed(String::new());
    };
    let rem_btn: NodeId = view! {
        EuvButton {
            label: PUI_MEM_BTN_REMEMBER.to_string()
            tokens: tokens
            small()
            on_click: on_remember
        }
    };
    let recall_input: NodeId = view! {
        EuvInput {
            value: recall_sig
            placeholder: PUI_MEM_RECALL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let st_rec: AgentClientState = state.clone();
    let on_recall = move |_: &UiEvent| {
        let query: String = recall_sig.get_untracked();
        let trimmed: &str = query.trim();
        let cmd: String = if trimmed.is_empty() {
            PUI_CMD_MEMORY_LIST.to_string()
        } else {
            format!("{PUI_CMD_RECALL_PREFIX}{trimmed}")
        };
        let _: bool = st_rec.dispatch_plugin_command(&cmd);
    };
    let rec_btn: NodeId = view! {
        EuvButton {
            label: PUI_MEM_BTN_RECALL.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_recall
        }
    };
    let st_ref: AgentClientState = state.clone();
    let on_refresh = move |_: &UiEvent| {
        let _: bool = st_ref.dispatch_plugin_command(PUI_CMD_MEMORY_LIST);
    };
    let ref_btn: NodeId = view! {
        EuvButton {
            label: PUI_MEM_BTN_REFRESH.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_refresh
        }
    };
    let input_wrap_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(200.0))
        FlexDirection::Column
    };
    let row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let add_row: NodeId = view! {
        row {
            style: row_style
            column {
                style: input_wrap_style
                { fact_input }
            }
            { rem_btn }
        }
    };
    let add_field: NodeId = view! {
        EuvField {
            label: PUI_MEM_ADD_LABEL.to_string()
            error: String::new()
            control: add_row
            tokens: tokens
        }
    };
    let recall_row: NodeId = view! {
        row {
            style: row_style
            column {
                style: input_wrap_style
                { recall_input }
            }
            { rec_btn }
            { ref_btn }
        }
    };
    let recall_field: NodeId = view! {
        EuvField {
            label: PUI_MEM_RECALL_LABEL.to_string()
            error: String::new()
            control: recall_row
            tokens: tokens
        }
    };
    let heading_style: Style = style! {
        FontSize(geo.get_font_heading())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(card_radius)
        geo.get_shadow_xs()
    };
    view! {
        column {
            style: card_style
            text {
                style: heading_style
                { PUI_MEM_WORKBENCH_TITLE }
            }
            { add_field }
            { recall_field }
        }
    }
}

/// Mounts the specialized Multi-Source DeepSearch interactive workbench (`view.deepsearch`) with query input and 1-click workspace sample chips.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `f32` - Card padding in logical pixels.
/// - `f32` - Card corner radius in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted DeepSearch workbench card handle.
#[must_use]
fn mount_deepsearch_workbench_card(
    state: &AgentClientState,
    card_pad: f32,
    card_radius: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let query_sig: Signal<String> = Signal::new(String::new());
    let query_input: NodeId = view! {
        EuvInput {
            value: query_sig
            placeholder: PUI_DS_QUERY_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let st_run: AgentClientState = state.clone();
    let on_run = move |_: &UiEvent| {
        let raw: String = query_sig.get_untracked();
        let trimmed: &str = raw.trim();
        let target: &str = if trimmed.is_empty() {
            PUI_DS_SAMPLE_1
        } else {
            trimmed
        };
        let cmd: String = format!("{PUI_CMD_DEEPSEARCH_PREFIX}{target}");
        let _: bool = st_run.dispatch_plugin_command(&cmd);
    };
    let run_btn: NodeId = view! {
        EuvButton {
            label: PUI_DS_BTN_RUN.to_string()
            tokens: tokens
            small()
            on_click: on_run
        }
    };
    let mut quick_row: EuvActionRow = EuvActionRow::new();
    let sample_terms: [&str; 3] = [PUI_DS_SAMPLE_1, PUI_DS_SAMPLE_2, PUI_DS_SAMPLE_3];
    for term in sample_terms.into_iter() {
        let st_pick: AgentClientState = state.clone();
        let q_target: Signal<String> = query_sig;
        let on_pick = move |_: &UiEvent| {
            let _: bool = q_target.set_if_changed(term.to_string());
            let cmd: String = format!("{PUI_CMD_DEEPSEARCH_PREFIX}{term}");
            let _: bool = st_pick.dispatch_plugin_command(&cmd);
        };
        let chip_btn: NodeId = view! {
            EuvButton {
                label: term.to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_pick
            }
        };
        quick_row = quick_row.child(chip_btn);
    }
    let quick_actions: NodeId = quick_row.mount();
    let input_wrap_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(200.0))
        FlexDirection::Column
    };
    let search_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let heading_style: Style = style! {
        FontSize(geo.get_font_heading())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let quick_lbl_style: Style = style! {
        FontSize(11.0)
        FontWeight::SemiBold
        TextColor(pal.get_muted_foreground())
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(card_radius)
        geo.get_shadow_xs()
    };
    view! {
        column {
            style: card_style
            text {
                style: heading_style
                { PUI_DS_WORKBENCH_TITLE }
            }
            row {
                style: search_row_style
                column {
                    style: input_wrap_style
                    { query_input }
                }
                { run_btn }
            }
            text {
                style: quick_lbl_style
                { PUI_DS_QUICK_LABEL }
            }
            { quick_actions }
        }
    }
}

/// Mounts the specialized Execution Ledger and Agent Evals interactive workbench (`view.replay`).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `f32` - Card padding in logical pixels.
/// - `f32` - Card corner radius in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Replay and Evals workbench card handle.
#[must_use]
fn mount_replay_workbench_card(
    state: &AgentClientState,
    card_pad: f32,
    card_radius: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let st_replay: AgentClientState = state.clone();
    let on_replay = move |_: &UiEvent| {
        let _: bool = st_replay.dispatch_plugin_command(PUI_CMD_REPLAY_SHOW);
    };
    let replay_btn: NodeId = view! {
        EuvButton {
            label: PUI_RPL_BTN_REFRESH.to_string()
            tokens: tokens
            small()
            on_click: on_replay
        }
    };
    let st_evals: AgentClientState = state.clone();
    let on_evals = move |_: &UiEvent| {
        let _: bool = st_evals.dispatch_plugin_command(PUI_CMD_EVALS_SHOW);
    };
    let evals_btn: NodeId = view! {
        EuvButton {
            label: PUI_RPL_BTN_EVALS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_evals
        }
    };
    let top_actions: NodeId = EuvActionRow::new()
        .child(replay_btn)
        .child(evals_btn)
        .mount();
    let suite_sig: Signal<String> = Signal::new(String::new());
    let score_sig: Signal<String> = Signal::new(PUI_RPL_DEFAULT_SCORE.to_string());
    let suite_input: NodeId = view! {
        EuvInput {
            value: suite_sig
            placeholder: PUI_RPL_SUITE_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let score_input: NodeId = view! {
        EuvInput {
            value: score_sig
            placeholder: PUI_RPL_SCORE_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let st_rec: AgentClientState = state.clone();
    let on_record = move |_: &UiEvent| {
        let suite: String = suite_sig.get_untracked();
        let trimmed_suite: &str = suite.trim();
        if trimmed_suite.is_empty() {
            return;
        }
        let raw_score: String = score_sig.get_untracked();
        let clean_score: &str = if raw_score.trim().is_empty() {
            PUI_RPL_DEFAULT_SCORE
        } else {
            raw_score.trim()
        };
        let cmd: String = format!("{PUI_CMD_EVALS_ADD_PREFIX}{trimmed_suite} {clean_score}");
        let _: bool = st_rec.dispatch_plugin_command(&cmd);
        let _: bool = suite_sig.set_if_changed(String::new());
    };
    let record_btn: NodeId = view! {
        EuvButton {
            label: PUI_RPL_BTN_RECORD.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_record
        }
    };
    let suite_wrap_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(180.0))
        FlexDirection::Column
    };
    let score_wrap_style: Style = style! {
        Width(Length::Px(110.0))
        FlexShrink(0.0)
        FlexDirection::Column
    };
    let rec_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let rec_row: NodeId = view! {
        row {
            style: rec_row_style
            column {
                style: suite_wrap_style
                { suite_input }
            }
            column {
                style: score_wrap_style
                { score_input }
            }
            { record_btn }
        }
    };
    let rec_field: NodeId = view! {
        EuvField {
            label: PUI_RPL_RECORD_LABEL.to_string()
            error: String::new()
            control: rec_row
            tokens: tokens
        }
    };
    let heading_style: Style = style! {
        FontSize(geo.get_font_heading())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(card_radius)
        geo.get_shadow_xs()
    };
    view! {
        column {
            style: card_style
            text {
                style: heading_style
                { PUI_RPL_WORKBENCH_TITLE }
            }
            { top_actions }
            { divider }
            { rec_field }
        }
    }
}

/// Mounts the universal command trigger and metadata card for dynamically imported external plugin views.
///
/// # Arguments
///
/// - `&PluginManifest` - Manifest describing the external plugin's commands, tools, and metadata.
/// - `&AgentClientState` - Shared reactive client state.
/// - `f32` - Card padding in logical pixels.
/// - `f32` - Card corner radius in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted external plugin commands card handle.
#[must_use]
fn mount_generic_plugin_commands_card(
    manifest: &PluginManifest,
    state: &AgentClientState,
    card_pad: f32,
    card_radius: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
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
                    tokens: tokens
                    small()
                    on_click: on_run_cmd
                }
            }
        } else {
            view! {
                EuvButton {
                    label: label_str
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_run_cmd
                }
            }
        };
        cmd_row = cmd_row.child(btn);
    }
    let cmd_bar: NodeId = cmd_row.mount();
    let mut meta_chips: Vec<NodeId> = vec![
        mount_pui_chip(format!("ID: {}", manifest.get_id()), tokens),
        mount_pui_chip(format!("Author: {}", manifest.get_author()), tokens),
        mount_pui_chip(
            format!("Commands: {}", manifest.get_commands().len()),
            tokens,
        ),
        mount_pui_chip(format!("Tools: {}", manifest.get_tools().len()), tokens),
    ];
    if !manifest.get_skill_packs().is_empty() {
        meta_chips.push(mount_pui_chip(
            format!("Skills: {}", manifest.get_skill_packs().len()),
            tokens,
        ));
    }
    let chips_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        Gap(6.0)
    };
    let chips_row: NodeId = view! {
        row {
            style: chips_style
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for chip in meta_chips.into_iter() {
                tree.append_child(chips_row, chip);
            }
        },
        (),
    );
    let heading_style: Style = style! {
        FontSize(geo.get_font_heading())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(card_radius)
        geo.get_shadow_xs()
    };
    view! {
        column {
            style: card_style
            text {
                style: heading_style
                { PUI_SEC_COMMANDS }
            }
            { chips_row }
            { cmd_bar }
        }
    }
}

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

/// Mounts a first-class native GPU plugin view for rich first-party plugins (`view.memory`, `view.deepsearch`, `view.replay`) and dynamically imported external plugins.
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
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (page_pad, card_pad, gap_px): (f32, f32, f32) =
        resolve_pui_density_metrics(init_prefs.get_density());
    let card_radius: f32 = resolve_pui_card_radius(geo, init_prefs.get_corner_radius());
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
        return mount_chat_panel(state, live_tok, false, PUI_FALLBACK_VP_HEIGHT_PX);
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
    let icon_key: &str = if view_spec.get_icon().trim().is_empty() {
        manifest.get_icon()
    } else {
        view_spec.get_icon()
    };
    let header_icon: NodeId =
        mount_pui_header_icon(app_icon_glyph_for_key(icon_key), card_radius, live_tok);
    let title_style: Style = style! {
        FontSize(geo.get_font_title() * init_prefs.get_font_scale().factor())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let sub_style: Style = style! {
        FontSize((geo.get_font_body() - 1.5).max(11.0))
        TextColor(pal.get_muted_foreground())
    };
    let header_left_text_style: Style = style! {
        FlexDirection::Column
        Gap(2.0)
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let header_left_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_SM)
        FlexGrow(1.0)
        FlexShrink(1.0)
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
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let header_row: NodeId = view! {
        row {
            style: header_row_style
            row {
                style: header_left_style
                { header_icon }
                column {
                    style: header_left_text_style
                    text {
                        style: title_style
                        { heading }
                    }
                    text {
                        style: sub_style
                        { subtitle_text }
                    }
                }
            }
            { header_right }
        }
    };
    let workbench_card: NodeId = match view_id {
        VIEW_ID_MEMORY => mount_memory_workbench_card(state, card_pad, card_radius, live_tok),
        VIEW_ID_DEEPSEARCH => {
            mount_deepsearch_workbench_card(state, card_pad, card_radius, live_tok)
        }
        VIEW_ID_REPLAY => mount_replay_workbench_card(state, card_pad, card_radius, live_tok),
        _ => mount_generic_plugin_commands_card(manifest, state, card_pad, card_radius, live_tok),
    };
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
        let map: BTreeMap<String, Vec<DynamicUiBlock>> = outputs_sig.get();
        let active_blocks: Vec<DynamicUiBlock> = map
            .get(&pid_key)
            .cloned()
            .filter(|list: &Vec<DynamicUiBlock>| !list.is_empty())
            .unwrap_or_else(|| default_blocks.clone());
        if active_blocks.is_empty() {
            let empty_node: NodeId = view! {
                EuvEmpty {
                    title: PUI_EMPTY_TITLE.to_string()
                    description: PUI_EMPTY_HINT.to_string()
                    tokens: cur_tok
                }
            };
            return vec![empty_node];
        }
        active_blocks
            .iter()
            .map(|blk: &DynamicUiBlock| mount_dynamic_ui_block(blk, &st_blocks, cur_tok))
            .collect()
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_content_pad: Edges = Edges::new(
        page_pad,
        page_pad + init_safe.get_right().max(0.0),
        page_pad + init_safe.get_bottom().max(0.0),
        page_pad + init_safe.get_left().max(0.0),
    );
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let blocks_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(gap_px)
    };
    let lane_max_w: Length = match init_prefs.get_reading_lane_width().max_width_px() {
        Some(px) => Length::Px(px.max(PUI_MAX_WIDTH_DEFAULT_PX)),
        None => Length::Percent(100.0),
    };
    let content_col_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(lane_max_w)
        AlignSelf::Center
        FlexDirection::Column
        Gap(gap_px)
        Padding(init_content_pad)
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
    let mut content_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            style: outer_style
            scroll {
                style: scroll_style
                column {
                    node_ref: content_col
                    style: content_col_style
                    { header_row }
                    { divider }
                    { workbench_card }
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
    };
    let handle_layout: SceneHandle = ctx.get_scene().clone();
    let (layout_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let prefs: UserPreferences = prefs_sig.get();
            let (next_page_pad, _, next_gap): (f32, f32, f32) =
                resolve_pui_density_metrics(prefs.get_density());
            let next_pad: Edges = Edges::new(
                next_page_pad,
                next_page_pad + safe.get_right().max(0.0),
                next_page_pad + safe.get_bottom().max(0.0),
                next_page_pad + safe.get_left().max(0.0),
            );
            let next_max_w: Length = match prefs.get_reading_lane_width().max_width_px() {
                Some(px) => Length::Px(px.max(PUI_MAX_WIDTH_DEFAULT_PX)),
                None => Length::Percent(100.0),
            };
            handle_layout.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(content_col) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_padding(next_pad);
                        let _: &mut LayoutStyle = layout.set_row_gap(next_gap);
                        let _: &mut LayoutStyle = layout.set_column_gap(next_gap);
                        let _: &mut LayoutStyle = layout.set_max_width(next_max_w);
                        tree.mark_dirty(content_col, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, layout_scope);
        },
        (),
    );
    root
}
