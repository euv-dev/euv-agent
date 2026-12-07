use super::*;

/// Computes logical spacing tuples `(lane_pad, msg_gap, card_pad)` from [`UiDensity`] and viewport compactness.
///
/// # Arguments
///
/// - `UiDensity` - Active user density preference.
/// - `bool` - `true` on compact mobile viewports.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Logical `(lane_pad, msg_gap, card_pad)` pixel measurements.
fn chat_density_metrics(density: UiDensity, is_compact: bool) -> (f32, f32, f32) {
    match density {
        UiDensity::Compact => (if is_compact { 6.0 } else { 10.0 }, 6.0, 10.0),
        UiDensity::Comfortable => (if is_compact { SPACE_SM } else { SPACE_MD }, SPACE_SM, 14.0),
        UiDensity::Spacious => (if is_compact { SPACE_MD } else { 20.0 }, 14.0, 18.0),
    }
}

/// Resolves surface corner radius for welcome and quick-connect cards from [`CornerRadiusPreset`].
///
/// # Arguments
///
/// - `CornerRadiusPreset` - Active user corner radius preset.
/// - `ThemeGeometry` - Active theme geometry tokens.
///
/// # Returns
///
/// - `f32` - Resolved card corner radius in logical pixels.
fn chat_card_radius(preset: CornerRadiusPreset, geo: ThemeGeometry) -> f32 {
    match preset {
        CornerRadiusPreset::Sharp => 4.0,
        CornerRadiusPreset::Balanced => geo.get_radius_lg(),
        CornerRadiusPreset::Rounded => 14.0,
    }
}

/// Resolves the reading lane `MaxWidth` [`Length`] from [`ReadingLaneWidth`].
///
/// # Arguments
///
/// - `ReadingLaneWidth` - Active reading lane width preset.
///
/// # Returns
///
/// - `Length` - Target reading lane maximum width.
fn chat_reading_lane_max_width(width: ReadingLaneWidth) -> Length {
    match width.max_width_px() {
        Some(px) => Length::Px(px),
        None => Length::Percent(100.0),
    }
}

/// Filters the raw composer telemetry caption according to the user's [`TelemetryVisibility`] preferences.
///
/// # Arguments
///
/// - `&str` - Raw telemetry caption (`"{elapsed} · {tok} · ctx {pct}"`).
/// - `TelemetryVisibility` - Active telemetry visibility switches.
///
/// # Returns
///
/// - `String` - Filtered telemetry caption left of the Send button.
fn filter_composer_telemetry(raw: &str, tele: TelemetryVisibility) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let show_elapsed: bool = tele.get_show_elapsed_time();
    let show_comp: bool = tele.get_show_composer_telemetry();
    if show_elapsed && show_comp {
        return raw.to_string();
    }
    if !show_elapsed && !show_comp {
        return String::new();
    }
    let mut kept: Vec<&str> = Vec::new();
    for segment in raw.split(CHAT_TELE_SEP) {
        let trimmed: &str = segment.trim();
        let is_token_or_ctx: bool =
            trimmed.contains(CHAT_TELE_TOK_MARKER) || trimmed.starts_with(CHAT_TELE_CTX_MARKER);
        if is_token_or_ctx {
            if show_comp {
                kept.push(trimmed);
            }
        } else if show_elapsed {
            kept.push(trimmed);
        }
    }
    kept.join(CHAT_TELE_SEP)
}

/// Mounts one sleek interactive Starter Action Card inside the Editorial Welcome Stage.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector glyph painted inside the card icon tile.
/// - `&str` - Card headline text.
/// - `&str` - Concise card description text.
/// - `bool` - `true` on compact mobile viewports (stacks 1-column full width).
/// - `&UserPreferences` - Active deep customization preferences.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click handler closure executed when the starter card is clicked.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive starter card node handle.
fn mount_starter_action_card<F>(
    glyph: AppIconGlyph,
    title: &str,
    description: &str,
    is_compact: bool,
    prefs: &UserPreferences,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (_, _, card_pad): (f32, f32, f32) = chat_density_metrics(prefs.get_density(), is_compact);
    let card_radius: f32 = chat_card_radius(prefs.get_corner_radius(), geo);
    let scale: f32 = prefs.get_font_scale().factor();
    let card_border: Border = Border::new(geo.get_border_width(), pal.get_border());
    let basis_len: Length = if is_compact {
        Length::Percent(100.0)
    } else {
        Length::Px(260.0)
    };
    let min_w: Length = if is_compact {
        Length::Percent(100.0)
    } else {
        Length::Px(230.0)
    };
    let card_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        FlexBasis(basis_len)
        MinWidth(min_w)
        FlexDirection::Row
        AlignItems::Start
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(card_border.get_width(), card_border.get_color())
        Radius(card_radius)
        CursorIcon::Pointer
    };
    let icon_tile_style: Style = style! {
        Width(Length::Px(32.0))
        Height(Length::Px(32.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Background(pal.get_muted())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        FlexShrink(0.0)
        PointerEvents::None
    };
    let icon_base_fg: Color = pal.get_primary();
    let icon_style: Style = style! {
        Width(Length::Px(16.0))
        Height(Length::Px(16.0))
        PointerEvents::None
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(icon_base_fg, tokens, cur_tok);
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    let text_col_style: Style = style! {
        FlexDirection::Column
        Gap(2.0)
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let title_style: Style = style! {
        FontSize((13.5 * scale).max(12.0))
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let desc_style: Style = style! {
        FontSize((12.0 * scale).max(11.0))
        TextColor(pal.get_muted_foreground())
    };
    let title_str: String = title.to_string();
    let a11y_str: String = title_str.clone();
    let desc_str: String = description.to_string();
    let card_node: NodeId = view! {
        row {
            style: card_style
            role: A11yRole::Button
            a11y_label: a11y_str
            on_click: on_click
            row {
                style: icon_tile_style
                canvas {
                    style: icon_style
                    painter: paint_icon
                }
            }
            column {
                style: text_col_style
                text {
                    style: title_style
                    { title_str }
                }
                text {
                    style: desc_style
                    { desc_str }
                }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Background(pal.get_accent())
        Border::new(card_border.get_width(), card_border.get_color())
        Radius(card_radius)
    }
    .get_paint();
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(card_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    card_node
}

/// Mounts the inline Quick-Connect Model Card with 1-click provider preset pills when no custom model profile is active.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&UserPreferences` - Active customization preferences.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Quick-Connect Model Card node handle.
fn mount_quick_connect_card(
    state: &AgentClientState,
    prefs: &UserPreferences,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (_, _, card_pad): (f32, f32, f32) = chat_density_metrics(prefs.get_density(), is_compact);
    let card_radius: f32 = chat_card_radius(prefs.get_corner_radius(), geo);
    let scale: f32 = prefs.get_font_scale().factor();
    let all_presets: Vec<ProviderPresetSpec> = default_provider_presets();
    let wanted_presets: [(&str, &str); 6] = [
        (PRESET_ID_OPENAI, CHAT_PRESET_LBL_OPENAI),
        (PRESET_ID_CODEX, CHAT_PRESET_LBL_CODEX),
        (PRESET_ID_ANTHROPIC, CHAT_PRESET_LBL_ANTHROPIC),
        (PRESET_ID_GEMINI, CHAT_PRESET_LBL_GEMINI),
        (PRESET_ID_OPENROUTER, CHAT_PRESET_LBL_OPENROUTER),
        (PRESET_ID_OLLAMA, CHAT_PRESET_LBL_OLLAMA),
    ];
    let mut pill_row: EuvActionRow = EuvActionRow::new();
    for (preset_id, short_label) in wanted_presets.into_iter() {
        if let Some(found) = all_presets
            .iter()
            .find(|p: &&ProviderPresetSpec| p.get_id().as_str() == preset_id)
        {
            let preset_clone: ProviderPresetSpec = found.clone();
            let st_pick: AgentClientState = state.clone();
            let on_preset = move |_: &UiEvent| {
                st_pick.apply_provider_preset(&preset_clone);
                st_pick.push_overlay(OverlayLayer::ModelsModal);
            };
            let btn: NodeId = view! {
                EuvButton {
                    label: short_label.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_preset
                }
            };
            pill_row = pill_row.child(btn);
        }
    }
    let st_cfg: AgentClientState = state.clone();
    let on_cfg = move |_: &UiEvent| {
        st_cfg.push_overlay(OverlayLayer::ModelsModal);
    };
    let configure_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_CONFIGURE_MODEL.to_string()
            tokens: tokens
            small()
            on_click: on_cfg
        }
    };
    let presets_node: NodeId = pill_row.mount();
    let actions_node: NodeId = EuvActionRow::new().child(configure_btn).mount();
    let cpu_fg: Color = pal.get_primary();
    let cpu_icon_style: Style = style! {
        Width(Length::Px(16.0))
        Height(Length::Px(16.0))
        FlexShrink(0.0)
        PointerEvents::None
    };
    let paint_cpu = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(cpu_fg, tokens, cur_tok);
        draw_app_icon_glyph(AppIconGlyph::Cpu, bounds, dl, fg);
    };
    let title_style: Style = style! {
        FontSize((14.0 * scale).max(12.5))
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let sub_style: Style = style! {
        FontSize((12.0 * scale).max(11.0))
        TextColor(pal.get_muted_foreground())
    };
    let badge_node: NodeId = view! {
        EuvBadge {
            label: CHAT_QC_BADGE.to_string()
            tone: EuvTone::Primary
            tokens: tokens
        }
    };
    let hdr_left_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let hdr_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(640.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(card_radius)
    };
    view! {
        column {
            style: card_style
            row {
                style: hdr_row_style
                row {
                    style: hdr_left_style
                    canvas {
                        style: cpu_icon_style
                        painter: paint_cpu
                    }
                    text {
                        style: title_style
                        { CHAT_QC_TITLE }
                    }
                }
                { badge_node }
            }
            text {
                style: sub_style
                { CHAT_QC_SUB }
            }
            { presets_node }
            { actions_node }
        }
    }
}

/// Mounts the Editorial Welcome Stage displayed when the active thread has no messages yet.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&ModelConfigStore` - Snapshot of configured custom model profiles.
/// - `&[PluginStatusSnapshot]` - Current plugin enablement snapshots.
/// - `&UserPreferences` - Active customization preferences.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted editorial welcome container node handle.
fn mount_editorial_welcome_stage(
    state: &AgentClientState,
    store: &ModelConfigStore,
    snaps: &[PluginStatusSnapshot],
    prefs: &UserPreferences,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let scale: f32 = prefs.get_font_scale().factor();
    let card_radius: f32 = chat_card_radius(prefs.get_corner_radius(), geo);
    let enabled_count: usize = snaps
        .iter()
        .filter(|s: &&PluginStatusSnapshot| s.get_enabled())
        .count();
    let ws_name: String = state.workspace_folder_name();
    let hero_sub_text: String = format!(
        "Workspace: {ws_name} · {enabled_count} plugins active · 0 built-in prompts · Cmd+K"
    );
    let hero_fg: Color = pal.get_primary();
    let hero_icon_style: Style = style! {
        Width(Length::Px(20.0))
        Height(Length::Px(20.0))
        PointerEvents::None
    };
    let paint_hero = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(hero_fg, tokens, cur_tok);
        draw_app_icon_glyph(AppIconGlyph::Sparkles, bounds, dl, fg);
    };
    let hero_tile_style: Style = style! {
        Width(Length::Px(42.0))
        Height(Length::Px(42.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Background(pal.get_muted())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(card_radius)
        FlexShrink(0.0)
    };
    let headline_style: Style = style! {
        FontSize((21.0 * scale).max(18.0))
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let sub_style: Style = style! {
        FontSize((12.5 * scale).max(11.5))
        TextColor(pal.get_muted_foreground())
    };
    let hero_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let hero_node: NodeId = view! {
        column {
            style: hero_col_style
            row {
                style: hero_tile_style
                canvas {
                    style: hero_icon_style
                    painter: paint_hero
                }
            }
            text {
                style: headline_style
                { CHAT_WELCOME_HEADLINE }
            }
            text {
                style: sub_style
                { hero_sub_text }
            }
        }
    };
    let st_diff: AgentClientState = state.clone();
    let card_diff: NodeId = mount_starter_action_card(
        AppIconGlyph::Files,
        CHAT_STARTER_DIFF_TITLE,
        CHAT_STARTER_DIFF_DESC,
        is_compact,
        prefs,
        tokens,
        move |_: &UiEvent| {
            st_diff.submit_user_input(CHAT_CMD_DIFF);
        },
    );
    let st_search: AgentClientState = state.clone();
    let card_search: NodeId = mount_starter_action_card(
        AppIconGlyph::Search,
        CHAT_STARTER_SEARCH_TITLE,
        CHAT_STARTER_SEARCH_DESC,
        is_compact,
        prefs,
        tokens,
        move |_: &UiEvent| {
            if st_search.is_plugin_enabled(PLUGIN_ID_BUILTIN_DEEPSEARCH) {
                st_search.select_plugin_view(VIEW_ID_DEEPSEARCH);
            } else {
                st_search.submit_user_input(CHAT_CMD_DEEPSEARCH);
            }
        },
    );
    let st_mem: AgentClientState = state.clone();
    let card_memory: NodeId = mount_starter_action_card(
        AppIconGlyph::Memory,
        CHAT_STARTER_MEMORY_TITLE,
        CHAT_STARTER_MEMORY_DESC,
        is_compact,
        prefs,
        tokens,
        move |_: &UiEvent| {
            if st_mem.is_plugin_enabled(PLUGIN_ID_BUILTIN_MEMORY) {
                st_mem.select_plugin_view(VIEW_ID_MEMORY);
            } else {
                st_mem.submit_user_input(CHAT_CMD_MEMORY);
            }
        },
    );
    let st_plug: AgentClientState = state.clone();
    let card_plugins: NodeId = mount_starter_action_card(
        AppIconGlyph::Plugins,
        CHAT_STARTER_PLUGINS_TITLE,
        CHAT_STARTER_PLUGINS_DESC,
        is_compact,
        prefs,
        tokens,
        move |_: &UiEvent| {
            st_plug.select_plugin_view(VIEW_ID_CORE_PLUGINS);
        },
    );
    let cards_grid_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(640.0))
        FlexDirection::Row
        FlexWrap::Wrap
        Gap(SPACE_SM)
    };
    let starters_grid: NodeId = view! {
        row {
            style: cards_grid_style
            { card_diff }
            { card_search }
            { card_memory }
            { card_plugins }
        }
    };
    let wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Gap(SPACE_MD)
        Padding(Edges::new(SPACE_XS, SPACE_XS, SPACE_MD, SPACE_XS))
        FlexShrink(0.0)
    };
    let stage: NodeId = view! {
        column {
            style: wrap_style
            { hero_node }
        }
    };
    let quick_connect_opt: Option<NodeId> = if store.active_profile().is_none() {
        Some(mount_quick_connect_card(state, prefs, is_compact, tokens))
    } else {
        None
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(qc_node) = quick_connect_opt {
                tree.append_child(stage, qc_node);
            }
            tree.append_child(stage, starters_grid);
        },
        (),
    );
    stage
}

/// Mounts a compact theme-tokenized icon pill button for the chat voice control strip.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon glyph painted inside the pill.
/// - `&str` - Visible pill label text.
/// - `&str` - Accessibility button label.
/// - `bool` - `true` to emphasize active recording or playback state using primary tokens.
/// - `ThemeTokens` - Active design tokens.
/// - `ClickFn` - Click event callback.
///
/// # Returns
///
/// - `NodeId` - Mounted pill button node handle.
fn mount_voice_pill_button<ClickFn>(
    glyph: AppIconGlyph,
    label: &str,
    a11y_label: &str,
    is_active: bool,
    tokens: ThemeTokens,
    on_click_fn: ClickFn,
) -> NodeId
where
    ClickFn: Fn(&UiEvent) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let bg_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_card()
    };
    let fg_color: Color = if is_active {
        pal.get_primary_foreground()
    } else {
        pal.get_foreground()
    };
    let border_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_border()
    };
    let hover_bg: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_accent()
    };
    let icon_style: Style = style! {
        Width(Length::Px(13.0))
        Height(Length::Px(13.0))
        FlexShrink(0.0)
        PointerEvents::None
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(fg_color, tokens, cur_tok);
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    let lbl_style: Style = style! {
        FontSize(12.0)
        FontWeight::Medium
        TextColor(fg_color)
        FlexShrink(0.0)
    };
    let pill_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(28.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(6.0)
        Padding(Edges::new(0.0, 10.0, 0.0, 10.0))
        Background(bg_color)
        Border::new(geo.get_border_width(), border_color)
        Radius(RADIUS_PILL)
        FlexShrink(0.0)
        CursorIcon::Pointer
    };
    let label_owned: String = label.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let pill_node: NodeId = view! {
        row {
            style: pill_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click_fn
            canvas {
                style: icon_style
                painter: paint_icon
            }
            text {
                style: lbl_style
                { label_owned }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_color)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(pill_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    pill_node
}

/// Mounts the unified Center Chat stage with Editorial Welcome Stage, Quick-Connect Model Card, live `UserPreferences` lane/density/telemetry wiring, dynamic plugin `/` autocomplete, inline per-message `DynamicUiBlock`s, live SSE streaming Markdown, and wired message copy actions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact mobile screens.
/// - `f32` - Active viewport logical height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted chat stage column handle.
#[must_use]
pub fn mount_chat_panel(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    _vp_height: f32,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let init_prefs: UserPreferences = prefs_sig.get_untracked();
    let messages_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let msg_blocks_sig: Signal<BTreeMap<String, Vec<DynamicUiBlock>>> = state.get_message_blocks();
    let streaming_sig: Signal<bool> = state.get_composer_streaming();
    let stream_content_sig: Signal<String> = state.get_streaming_msg_content();
    let stream_author_sig: Signal<String> = state.get_streaming_msg_author();
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let raw_telemetry_sig: Signal<String> = state.get_composer_telemetry();
    let filtered_telemetry_sig: Signal<String> = Signal::new(filter_composer_telemetry(
        &raw_telemetry_sig.get_untracked(),
        init_prefs.get_telemetry(),
    ));
    let st_stream: AgentClientState = state.clone();
    let build_message_stream = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let messages: Vec<ChatMessageData> = messages_sig.get();
        let blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> = msg_blocks_sig.get();
        let prefs: UserPreferences = prefs_sig.get();
        if messages.is_empty() && !streaming_sig.get() {
            let store: ModelConfigStore = store_sig.get();
            let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
            return vec![mount_editorial_welcome_stage(
                &st_stream, &store, &snaps, &prefs, is_compact, live_tok,
            )];
        }
        let show_msg_tokens: bool = prefs.get_telemetry().get_show_message_tokens();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(messages.len() + blocks_map.len());
        for msg in messages.iter() {
            let content_sig: Signal<String> = Signal::new(msg.get_content().clone());
            let is_streaming_sig: Signal<bool> = Signal::new(msg.get_is_streaming());
            let usage_str: String = if show_msg_tokens {
                msg.get_token_usage().clone()
            } else {
                String::new()
            };
            let msg_item_style: Style = style! {
                FlexShrink(0.0)
            };
            let st_copy: AgentClientState = st_stream.clone();
            let st_regen: AgentClientState = st_stream.clone();
            let mut msg_widget: EuvChatMessage =
                EuvChatMessage::new(msg.get_role(), content_sig, is_streaming_sig, live_tok)
                    .message_id(msg.get_id().clone())
                    .author(msg.get_author().clone())
                    .timestamp(msg.get_timestamp().clone())
                    .attachments(msg.get_attachments().clone())
                    .tool_calls(msg.get_tool_calls().clone())
                    .token_usage(usage_str)
                    .style(msg_item_style)
                    .on_copy(move |raw: &str| {
                        let _: bool = current_context().copy_to_clipboard(raw);
                        st_copy.push_log(
                            LogLevel::Info,
                            CHAT_LOG_SRC_COPY,
                            CHAT_LOG_COPIED.to_string(),
                        );
                    })
                    .on_regenerate(move |mid: &str| {
                        let _: bool = st_regen.regenerate_message(mid);
                    });
            if !msg.get_citations().is_empty() {
                msg_widget = msg_widget.citations(Signal::new(msg.get_citations().clone()));
            }
            nodes.push(msg_widget.mount());
            if let Some(inline_blocks) = blocks_map.get(msg.get_id()) {
                for block in inline_blocks.iter() {
                    nodes.push(mount_dynamic_ui_block(block, &st_stream, live_tok));
                }
            }
        }
        nodes
    };
    let (init_lane_pad, init_msg_gap, _): (f32, f32, f32) =
        chat_density_metrics(init_prefs.get_density(), is_compact);
    let msg_list_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(init_msg_gap)
        FlexShrink(0.0)
    };
    let messages_host: NodeId = view! {
        column {
            style: msg_list_style
            bind_children: build_message_stream
        }
    };
    let st_live_copy: AgentClientState = state.clone();
    let build_streaming_slot = move || -> Vec<NodeId> {
        if !streaming_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let author: String = stream_author_sig.get_untracked();
        let st_copy: AgentClientState = st_live_copy.clone();
        let live_item_style: Style = style! {
            FlexShrink(0.0)
        };
        let live_msg: NodeId = EuvChatMessage::new(
            ChatRole::Assistant,
            stream_content_sig,
            streaming_sig,
            live_tok,
        )
        .message_id(CHAT_STREAMING_MSG_ID)
        .author(author)
        .timestamp(CHAT_STREAMING_TIMESTAMP)
        .style(live_item_style)
        .on_copy(move |raw: &str| {
            let _: bool = current_context().copy_to_clipboard(raw);
            st_copy.push_log(
                LogLevel::Info,
                CHAT_LOG_SRC_COPY,
                CHAT_LOG_COPIED.to_string(),
            );
        })
        .mount();
        vec![live_msg]
    };
    let streaming_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let streaming_host: NodeId = view! {
        column {
            style: streaming_host_style
            bind_children: build_streaming_slot
        }
    };
    let draft_sig: Signal<String> = state.get_composer_draft();
    let st_slash: AgentClientState = state.clone();
    let build_slash_suggestions = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let draft: String = draft_sig.get();
        let trimmed: &str = draft.trim_start();
        if !trimmed.starts_with('/') || trimmed.contains('\n') {
            return Vec::new();
        }
        let head_query: String = trimmed
            .split_whitespace()
            .next()
            .unwrap_or("/")
            .to_ascii_lowercase();
        let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut merged: Vec<(String, String, bool, String)> = Vec::new();
        for snap in snaps.iter() {
            if !snap.get_enabled() {
                continue;
            }
            let plugin_name: String = snap.get_manifest().get_name().clone();
            for cmd in snap.get_manifest().get_commands().iter() {
                let trig_low: String = cmd.get_trigger().to_ascii_lowercase();
                if !trig_low.starts_with(head_query.as_str()) || !seen.insert(trig_low) {
                    continue;
                }
                let desc_line: String = if cmd.get_usage().trim().is_empty() {
                    cmd.get_description().clone()
                } else {
                    format!("{} — {}", cmd.get_usage(), cmd.get_description())
                };
                let instant: bool = !cmd.get_usage().contains('<');
                merged.push((
                    cmd.get_trigger().clone(),
                    desc_line,
                    instant,
                    plugin_name.clone(),
                ));
            }
        }
        for (cmd, desc, instant_exec) in HERMES_SLASH_SUGGESTIONS.iter().copied() {
            let trig_low: String = cmd.to_ascii_lowercase();
            if !trig_low.starts_with(head_query.as_str()) || !seen.insert(trig_low) {
                continue;
            }
            merged.push((
                cmd.to_string(),
                desc.to_string(),
                instant_exec,
                CHAT_SLASH_SOURCE_CORE.to_string(),
            ));
        }
        merged.truncate(8);
        if merged.is_empty() {
            return Vec::new();
        }
        let mut items: Vec<NodeId> = Vec::with_capacity(merged.len());
        for (cmd, desc, instant_exec, source_name) in merged.into_iter() {
            let st_pick: AgentClientState = st_slash.clone();
            let draft_target: Signal<String> = draft_sig;
            let cmd_action: String = cmd.clone();
            let on_pick = move |_: &UiEvent| {
                if instant_exec {
                    let _: bool = draft_target.set(String::new());
                    st_pick.submit_user_input(&cmd_action);
                } else {
                    let _: bool = draft_target.set(format!("{cmd_action} "));
                }
            };
            let cmd_style: Style = style! {
                FontSize(12.0)
                FontWeight::SemiBold
                TextColor(lp.get_primary())
                FlexShrink(0.0)
            };
            let desc_style: Style = style! {
                FontSize(11.5)
                TextColor(lp.get_muted_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
            };
            let src_pill_style: Style = style! {
                Width(Length::FitContent)
                FontSize(10.5)
                FontWeight::Medium
                TextColor(lp.get_muted_foreground())
                Background(lp.get_muted())
                Radius(lg.get_radius_sm())
                Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                FlexShrink(0.0)
            };
            let item_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_SM)
                Padding(Edges::new(4.0, SPACE_SM, 4.0, SPACE_SM))
                Radius(lg.get_radius_sm())
                CursorIcon::Pointer
            };
            let row_node: NodeId = view! {
                row {
                    style: item_row_style
                    on_click: on_pick
                    text {
                        style: cmd_style
                        { cmd }
                    }
                    text {
                        style: desc_style
                        { desc }
                    }
                    text {
                        style: src_pill_style
                        { source_name }
                    }
                }
            };
            let hover_paint: PaintStyle = style! {
                Background(lp.get_accent())
                Radius(lg.get_radius_sm())
            }
            .get_paint();
            let row_ctx: Context = current_context();
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(row_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                    }
                },
                (),
            );
            items.push(row_node);
        }
        let tray_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(2.0)
            Padding(Edges::all(4.0))
            Background(lp.get_card())
            Border::new(lg.get_border_width(), lp.get_border())
            Radius(lg.get_radius_md())
            FlexShrink(0.0)
        };
        let tray: NodeId = view! {
            column {
                style: tray_style
            }
        };
        let ctx: Context = current_context();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for item in items {
                    tree.append_child(tray, item);
                }
            },
            (),
        );
        vec![tray]
    };
    let slash_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let slash_host: NodeId = view! {
        column {
            style: slash_host_style
            bind_children: build_slash_suggestions
        }
    };
    let voice_recording_sig: Signal<bool> = state.get_voice_is_recording();
    let voice_speaking_sig: Signal<bool> = state.get_voice_is_speaking();
    let voice_busy_sig: Signal<bool> = state.get_voice_busy();
    let voice_notice_sig: Signal<String> = state.get_voice_notice();
    let st_voice_strip: AgentClientState = state.clone();
    let build_voice_strip = move || -> Vec<NodeId> {
        let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let voice_enabled: bool = snaps.iter().any(|snap: &PluginStatusSnapshot| {
            snap.get_manifest().get_id() == PLUGIN_ID_BUILTIN_VOICE && snap.get_enabled()
        });
        if !voice_enabled {
            return Vec::new();
        }
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let is_recording: bool = voice_recording_sig.get();
        let is_busy: bool = voice_busy_sig.get();
        let is_speaking: bool = voice_speaking_sig.get();
        let notice: String = voice_notice_sig.get();
        let mic_label: &str = if is_recording {
            CHAT_VOICE_BTN_RECORDING
        } else if is_busy {
            CHAT_VOICE_BTN_TRANSCRIBING
        } else {
            CHAT_VOICE_BTN_DICTATE
        };
        let st_mic: AgentClientState = st_voice_strip.clone();
        let mic_pill: NodeId = mount_voice_pill_button(
            AppIconGlyph::Voice,
            mic_label,
            CHAT_VOICE_A11Y_MIC,
            is_recording,
            live_tok,
            move |_: &UiEvent| {
                st_mic.toggle_voice_recording();
            },
        );
        let speak_label: &str = if is_speaking {
            CHAT_VOICE_BTN_STOP_SPEAKING
        } else {
            CHAT_VOICE_BTN_SPEAK_LATEST
        };
        let st_speak: AgentClientState = st_voice_strip.clone();
        let speak_pill: NodeId = mount_voice_pill_button(
            AppIconGlyph::Volume,
            speak_label,
            CHAT_VOICE_A11Y_SPEAK,
            is_speaking,
            live_tok,
            move |_: &UiEvent| {
                if st_speak.get_voice_is_speaking().get_untracked() {
                    st_speak.stop_voice_speaking();
                } else {
                    st_speak.speak_latest_assistant_reply();
                }
            },
        );
        let has_notice: bool = !notice.trim().is_empty();
        let notice_style: Style = style! {
            FontSize(11.5)
            TextColor(lp.get_muted_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let strip_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            FlexWrap::Wrap
            Gap(SPACE_XS)
            FlexShrink(0.0)
        };
        let strip: NodeId = view! {
            row {
                style: strip_row_style
                role: A11yRole::Group
                a11y_label: CHAT_VOICE_A11Y_BAR.to_string()
                { mic_pill }
                { speak_pill }
                if has_notice {
                    text {
                        style: notice_style
                        { notice }
                    }
                }
            }
        };
        vec![strip]
    };
    let voice_initially_enabled: bool = state.is_plugin_enabled(PLUGIN_ID_BUILTIN_VOICE);
    let voice_host_style: Style = style! {
        Width(Length::Percent(100.0))
        if voice_initially_enabled { Display::Flex } else { Display::None }
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let mut voice_host_node: NodeId = NodeId::default();
    let voice_host: NodeId = view! {
        column {
            node_ref: voice_host_node
            style: voice_host_style
            bind_children: build_voice_strip
        }
    };
    let queued_prompts_sig: Signal<Vec<String>> = state.get_queued_user_prompts();
    let st_dispatch: AgentClientState = state.clone();
    let build_dispatch_strip = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let mode: SendDispatchMode = prefs_sig.get().get_send_dispatch_mode();
        let queued_len: usize = queued_prompts_sig.get().len();
        let is_interrupt: bool = mode == SendDispatchMode::Interrupt;
        let pill_label: &str = if is_interrupt {
            CHAT_DISPATCH_INTERRUPT_PILL
        } else {
            CHAT_DISPATCH_QUEUE_PILL
        };
        let pill_radius: f32 = lg.get_radius_sm();
        let pill_bg: Color = if is_interrupt {
            lp.get_warning().with_alpha(28)
        } else {
            lp.get_secondary()
        };
        let pill_border: Color = if is_interrupt {
            lp.get_warning().with_alpha(140)
        } else {
            lp.get_border()
        };
        let pill_fg: Color = if is_interrupt {
            lp.get_foreground()
        } else {
            lp.get_muted_foreground()
        };
        let mode_btn_style: Style = style! {
            Height(Length::Px(22.0))
            Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
            FlexDirection::Row
            AlignItems::Center
            Radius(pill_radius)
            Background(pill_bg)
            Border::new(lg.get_border_width(), pill_border)
            CursorIcon::Pointer
            FlexShrink(0.0)
        };
        let mode_hover_style: Style = style! {
            Radius(pill_radius)
            Background(lp.get_accent())
            Border::new(lg.get_border_width(), pill_border)
        };
        let mode_text_style: Style = style! {
            FontSize(11.0)
            FontWeight::Medium
            TextColor(pill_fg)
            PointerEvents::None
        };
        let st_toggle: AgentClientState = st_dispatch.clone();
        let mode_pill: NodeId = view! {
            row {
                style: mode_btn_style
                role: A11yRole::Button
                a11y_label: CHAT_DISPATCH_A11Y_TOGGLE.to_string()
                on_click: move |_: &UiEvent| {
                    let _: SendDispatchMode = st_toggle.toggle_send_dispatch_mode();
                }
                text {
                    style: mode_text_style
                    { pill_label }
                }
            }
        };
        let mode_hover_paint: PaintStyle = mode_hover_style.get_paint();
        let ctx_disp: Context = current_context();
        ctx_disp.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(mode_pill) {
                    let _: &mut SceneNode = node.set_hover_style(Some(mode_hover_paint));
                }
            },
            (),
        );
        let call_btn_style: Style = style! {
            Height(Length::Px(22.0))
            Padding(Edges::new(0.0, 8.0, 0.0, 7.0))
            FlexDirection::Row
            AlignItems::Center
            Gap(4.0)
            Radius(pill_radius)
            Background(lp.get_secondary())
            Border::new(lg.get_border_width(), lp.get_border())
            CursorIcon::Pointer
            FlexShrink(0.0)
        };
        let call_hover_style: Style = style! {
            Radius(pill_radius)
            Background(lp.get_accent())
            Border::new(lg.get_border_width(), lp.get_border())
        };
        let call_icon_style: Style = style! {
            Width(Length::Px(12.0))
            Height(Length::Px(12.0))
            PointerEvents::None
            FlexShrink(0.0)
        };
        let call_fg: Color = lp.get_foreground();
        let call_text_style: Style = style! {
            FontSize(11.0)
            FontWeight::Medium
            TextColor(call_fg)
            PointerEvents::None
        };
        let paint_phone = move |bounds: Rect, dl: &mut DisplayList| {
            let cur_tok: ThemeTokens = live_tokens_untracked(live_tok);
            let fg: Color = remap_theme_color(call_fg, live_tok, cur_tok);
            draw_exquisite_icon_by_key(ICON_KEY_PHONE, bounds, dl, fg);
        };
        let st_call: AgentClientState = st_dispatch.clone();
        let call_pill: NodeId = view! {
            row {
                style: call_btn_style
                role: A11yRole::Button
                a11y_label: CHAT_VOICE_CALL_A11Y_BTN.to_string()
                on_click: move |_: &UiEvent| {
                    st_call.start_voice_call();
                }
                canvas {
                    style: call_icon_style
                    painter: paint_phone
                }
                text {
                    style: call_text_style
                    { CHAT_VOICE_CALL_BTN_LABEL }
                }
            }
        };
        let call_hover_paint: PaintStyle = call_hover_style.get_paint();
        ctx_disp.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(call_pill) {
                    let _: &mut SceneNode = node.set_hover_style(Some(call_hover_paint));
                }
            },
            (),
        );
        let strip_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            FlexWrap::Wrap
            Gap(SPACE_XS)
            FlexShrink(0.0)
        };
        if queued_len == 0 {
            let strip: NodeId = view! {
                row {
                    style: strip_style
                    role: A11yRole::Group
                    a11y_label: CHAT_DISPATCH_A11Y_BAR.to_string()
                    { mode_pill }
                    { call_pill }
                }
            };
            return vec![strip];
        }
        let queue_btn_style: Style = style! {
            Height(Length::Px(22.0))
            Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
            FlexDirection::Row
            AlignItems::Center
            Radius(pill_radius)
            Background(lp.get_primary().with_alpha(24))
            Border::new(lg.get_border_width(), lp.get_primary().with_alpha(120))
            CursorIcon::Pointer
            FlexShrink(0.0)
        };
        let queue_hover_style: Style = style! {
            Radius(pill_radius)
            Background(lp.get_primary().with_alpha(44))
            Border::new(lg.get_border_width(), lp.get_primary())
        };
        let queue_text_style: Style = style! {
            FontSize(11.0)
            FontWeight::Medium
            TextColor(lp.get_primary())
            PointerEvents::None
        };
        let st_clear: AgentClientState = st_dispatch.clone();
        let queue_label: String = format!("Queued ({queued_len}) ×");
        let queue_pill: NodeId = view! {
            row {
                style: queue_btn_style
                role: A11yRole::Button
                a11y_label: CHAT_DISPATCH_A11Y_CLEAR_QUEUE.to_string()
                on_click: move |_: &UiEvent| {
                    st_clear.clear_queued_user_prompts();
                }
                text {
                    style: queue_text_style
                    { queue_label }
                }
            }
        };
        let queue_hover_paint: PaintStyle = queue_hover_style.get_paint();
        ctx_disp.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(queue_pill) {
                    let _: &mut SceneNode = node.set_hover_style(Some(queue_hover_paint));
                }
            },
            (),
        );
        let strip: NodeId = view! {
            row {
                style: strip_style
                role: A11yRole::Group
                a11y_label: CHAT_DISPATCH_A11Y_BAR.to_string()
                { mode_pill }
                { call_pill }
                { queue_pill }
            }
        };
        vec![strip]
    };
    let dispatch_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let dispatch_host: NodeId = view! {
        column {
            style: dispatch_host_style
            bind_children: build_dispatch_strip
        }
    };
    let st_composer: AgentClientState = state.clone();
    let build_composer_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let _store: ModelConfigStore = store_sig.get();
        let labels: Vec<String> = st_composer.composer_model_labels();
        let st_send: AgentClientState = st_composer.clone();
        let st_stop: AgentClientState = st_composer.clone();
        let composer: NodeId = EuvChatComposer::new(
            st_composer.get_composer_draft(),
            st_composer.get_composer_streaming(),
            live_tok,
        )
        .placeholder(CHAT_COMPOSER_PLACEHOLDER)
        .models(labels)
        .selected_model(st_composer.get_selected_model_idx())
        .status_text(filtered_telemetry_sig)
        .on_send(move |prompt: &str| {
            st_send.submit_user_input(prompt);
        })
        .on_stop(move || {
            st_stop.cancel_active_llm_turn();
        })
        .mount();
        vec![composer]
    };
    let composer_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let composer_host: NodeId = view! {
        column {
            style: composer_wrap_style
            bind_children: build_composer_slot
        }
    };
    let compute_dock_pad = move |safe: SafeAreaInsets, density: UiDensity| -> Edges {
        let (lane_pad, _, _): (f32, f32, f32) = chat_density_metrics(density, is_compact);
        let bottom_pad: f32 =
            safe.get_bottom().max(0.0) + if is_compact { SPACE_SM } else { SPACE_MD };
        Edges::new(
            SPACE_XS,
            lane_pad + safe.get_right().max(0.0),
            bottom_pad,
            lane_pad + safe.get_left().max(0.0),
        )
    };
    let dock_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(compute_dock_pad(init_safe, init_prefs.get_density()))
        FlexShrink(0.0)
    };
    let mut reading_lane_node: NodeId = NodeId::default();
    let mut stream_inner_node: NodeId = NodeId::default();
    let mut composer_dock: NodeId = NodeId::default();
    let mut stream_anchor: NodeId = NodeId::default();
    let anchor_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(1.0))
        FlexShrink(0.0)
    };
    let stream_inner_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(init_msg_gap)
        Padding(Edges::new(init_lane_pad, init_lane_pad, SPACE_SM, init_lane_pad))
        FlexShrink(0.0)
    };
    let stream_scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Scroll
    };
    let reading_lane_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(chat_reading_lane_max_width(init_prefs.get_reading_lane_width()))
        Height(Length::Percent(100.0))
        AlignSelf::Center
        FlexDirection::Column
        Overflow::Hidden
    };
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Background(pal.get_background())
    };
    let approval_dock: NodeId = mount_pending_approval_dock(state, tokens);
    let dyn_blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let root: NodeId = view! {
        column {
            style: panel_style
            column {
                node_ref: reading_lane_node
                style: reading_lane_style
                scroll {
                    style: stream_scroll_style
                    column {
                        node_ref: stream_inner_node
                        style: stream_inner_style
                        { messages_host }
                        { streaming_host }
                        column {
                            node_ref: stream_anchor
                            style: anchor_style
                        }
                    }
                }
                column {
                    node_ref: composer_dock
                    style: dock_style
                    { approval_dock }
                    { slash_host }
                    { voice_host }
                    { dispatch_host }
                    { composer_host }
                }
            }
        }
    };
    let ctx: Context = current_context();
    let handle_prefs: SceneHandle = ctx.get_scene().clone();
    let handle_scroll: SceneHandle = ctx.get_scene().clone();
    let handle_voice_vis: SceneHandle = ctx.get_scene().clone();
    let model_idx_sig: Signal<usize> = state.get_selected_model_idx();
    let st_model_watch: AgentClientState = state.clone();
    let (panel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
            let voice_on: bool = snaps.iter().any(|snap: &PluginStatusSnapshot| {
                snap.get_manifest().get_id() == PLUGIN_ID_BUILTIN_VOICE && snap.get_enabled()
            });
            handle_voice_vis.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(voice_host_node) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if voice_on {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(voice_host_node, dirty_layout_sub | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let prefs: UserPreferences = prefs_sig.get();
            let next_max_w: Length = chat_reading_lane_max_width(prefs.get_reading_lane_width());
            let (lane_pad, msg_gap, _): (f32, f32, f32) =
                chat_density_metrics(prefs.get_density(), is_compact);
            let next_dock_pad: Edges = compute_dock_pad(safe, prefs.get_density());
            let next_inner_pad: Edges = Edges::new(lane_pad, lane_pad, SPACE_SM, lane_pad);
            handle_prefs.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(reading_lane_node) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_max_width(next_max_w);
                        tree.mark_dirty(reading_lane_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(stream_inner_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_padding(next_inner_pad);
                        let _: &mut LayoutStyle = layout.set_row_gap(msg_gap);
                        tree.mark_dirty(stream_inner_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(messages_host) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_row_gap(msg_gap);
                        tree.mark_dirty(messages_host, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(composer_dock) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(next_dock_pad);
                        tree.mark_dirty(composer_dock, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let raw: String = raw_telemetry_sig.get();
            let tele: TelemetryVisibility = prefs_sig.get().get_telemetry();
            let next_caption: String = filter_composer_telemetry(&raw, tele);
            let _: bool = filtered_telemetry_sig.set_if_changed(next_caption);
        });
        let _: Effect = Effect::new(move || {
            let msg_count: usize = messages_sig.get().len();
            let block_msg_count: usize = msg_blocks_sig.get().len();
            let dyn_block_count: usize = dyn_blocks_sig.get().len();
            let is_streaming_now: bool = streaming_sig.get();
            let stream_len: usize = stream_content_sig.get().len();
            let has_content: bool = msg_count > 0
                || block_msg_count > 0
                || dyn_block_count > 0
                || is_streaming_now
                || stream_len > 0;
            if has_content {
                handle_scroll.with_write(
                    |tree: &mut SceneTree| {
                        tree.request_scroll_into_view(stream_anchor);
                    },
                    (),
                );
            }
        });
        Effect::new(move || {
            let idx: usize = model_idx_sig.get();
            let store: ModelConfigStore = st_model_watch.get_model_store().get_untracked();
            if let Some(chosen) = store.get_profiles().get(idx)
                && chosen.get_id().as_str() != store.get_active_profile_id().as_str()
            {
                let _: bool = st_model_watch.select_model_profile(chosen.get_id());
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, panel_scope);
        },
        (),
    );
    root
}
