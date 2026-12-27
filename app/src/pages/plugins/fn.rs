use super::*;

/// Resolves page padding, card padding, and spacing gap from the active [`UiDensity`] preference.
///
/// # Arguments
///
/// - `UiDensity` - User-selected spacing density preset.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Tuple of `(page_pad_px, card_pad_px, gap_px)`.
#[must_use]
fn resolve_plugin_density_metrics(density: UiDensity) -> (f32, f32, f32) {
    match density {
        UiDensity::Compact => (12.0, 10.0, 8.0),
        UiDensity::Comfortable => (16.0, 14.0, 12.0),
        UiDensity::Spacious => (22.0, 18.0, 16.0),
    }
}

/// Resolves card corner radius from `geo` and the active [`CornerRadiusPreset`].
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
fn resolve_plugin_card_radius(geo: ThemeGeometry, preset: CornerRadiusPreset) -> f32 {
    match preset {
        CornerRadiusPreset::Sharp => 4.0,
        CornerRadiusPreset::Balanced => geo.get_radius_lg(),
        CornerRadiusPreset::Rounded => 14.0,
    }
}

/// Returns `true` when `snap` matches the active filter tab (`0=All`, `1=Core`, `2=Optional`, `3=Imported`) and search query.
///
/// # Arguments
///
/// - `&PluginStatusSnapshot` - Registered plugin snapshot to test.
/// - `usize` - Active filter tab index.
/// - `&str` - Trimmed lowercase search query string.
/// - `AppLocale` - Active UI locale for bilingual localized category matching.
///
/// # Returns
///
/// - `bool` - `true` when the plugin should be displayed.
#[must_use]
fn matches_plugin_filters(
    snap: &PluginStatusSnapshot,
    tab_idx: usize,
    query_lower: &str,
    locale: AppLocale,
) -> bool {
    let manifest: &PluginManifest = snap.get_manifest();
    let tab_ok: bool = match tab_idx {
        1 => snap.get_locked(),
        2 => !snap.get_locked() && !manifest.is_external(),
        3 => manifest.is_external(),
        _ => true,
    };
    if !tab_ok {
        return false;
    }
    if query_lower.is_empty() {
        return true;
    }
    let cat_lower: String =
        localized_plugin_category(AppLocale::En, manifest.get_category()).to_ascii_lowercase();
    let cat_loc_lower: String =
        localized_plugin_category(locale, manifest.get_category()).to_lowercase();
    let name_loc_lower: String =
        localized_plugin_name(locale, manifest.get_id(), manifest.get_name()).to_lowercase();
    let desc_loc_lower: String =
        localized_plugin_desc(locale, manifest.get_id(), manifest.get_description()).to_lowercase();
    if manifest
        .get_name()
        .to_ascii_lowercase()
        .contains(query_lower)
        || name_loc_lower.contains(query_lower)
        || manifest.get_id().to_ascii_lowercase().contains(query_lower)
        || manifest
            .get_description()
            .to_ascii_lowercase()
            .contains(query_lower)
        || desc_loc_lower.contains(query_lower)
        || cat_lower.contains(query_lower)
        || cat_loc_lower.contains(query_lower)
    {
        return true;
    }
    let cmd_hit: bool = manifest
        .get_commands()
        .iter()
        .any(|c: &PluginSlashCommandSpec| {
            c.get_trigger().to_ascii_lowercase().contains(query_lower)
                || c.get_description()
                    .to_ascii_lowercase()
                    .contains(query_lower)
        });
    if cmd_hit {
        return true;
    }
    manifest.get_tools().iter().any(|t: &PluginToolSpec| {
        t.get_name().to_ascii_lowercase().contains(query_lower)
            || t.get_description()
                .to_ascii_lowercase()
                .contains(query_lower)
    })
}

/// Mounts a crisp theme-aware rounded icon tile containing `glyph` with live color remapping.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon glyph to draw.
/// - `f32` - Tile square edge size in logical pixels.
/// - `f32` - Tile corner radius in logical pixels.
/// - `bool` - When `true`, renders with brand primary foreground emphasis.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted icon tile handle.
#[must_use]
fn mount_plugin_icon_tile(
    glyph: AppIconGlyph,
    size_px: f32,
    radius_px: f32,
    is_accent: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let base_fg: Color = if is_accent {
        pal.get_primary()
    } else {
        pal.get_foreground()
    };
    let icon_side: f32 = (size_px * 0.5).clamp(14.0, 22.0);
    let tile_style: Style = style! {
        Width::Size(Length::Number(size_px))
        Height::Size(Length::Number(size_px))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(radius_px))
        Flex::Shrink(FlexFactor::None)
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(icon_side))
        Height::Size(Length::Number(icon_side))
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fg: Color = UiThemeState::remap_color(base_fg, tokens, live_tok);
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    view! {
        row {
            style: tile_style
            canvas {
                style: icon_style
                painter: paint_icon
            }
        }
    }
}

/// Mounts a permanently locked-ON non-interactive control and `Core · Required` badge for mandatory core plugins.
///
/// # Arguments
///
/// - `&str` - Human-readable plugin name for accessibility labels.
/// - `AppLocale` - Active UI locale.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted locked core status cluster handle.
#[must_use]
fn mount_locked_core_toggle(plugin_name: &str, locale: AppLocale, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let badge_fg: Color = pal.get_primary();
    let lock_icon_style: Style = style! {
        Width::Size(Length::Number(11.0))
        Height::Size(Length::Number(11.0))
        Interact::PointerEvents(PointerEvents::None)
        Flex::Shrink(FlexFactor::None)
    };
    let paint_badge_lock = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fg: Color = UiThemeState::remap_color(badge_fg, tokens, live_tok);
        draw_app_icon_glyph(AppIconGlyph::Lock, bounds, dl, fg);
    };
    let badge_text_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_primary())
        Flex::Shrink(FlexFactor::None)
    };
    let badge_pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(24.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, 8.0, 0.0, 7.0))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::NotAllowed)
        Flex::Shrink(FlexFactor::None)
    };
    let a11y_text: String = t_replace(
        locale,
        I18N_KEY_PLUGINS_A11Y_LOCKED_CORE,
        &[(I18N_PH_NAME, plugin_name)],
    );
    view! {
        row {
            style: badge_pill_style
            role: A11yRole::Switch
            a11y_label: a11y_text
            a11y_checked: Some(true)
            a11y_disabled: true
            canvas {
                style: lock_icon_style
                painter: paint_badge_lock
            }
            text {
                style: badge_text_style
                { t(locale, I18N_KEY_PLUGINS_ORIGIN_CORE) }
            }
        }
    }
}

/// Mounts an interactive live toggle switch for optional and imported plugins.
///
/// # Arguments
///
/// - `String` - Plugin identifier toggled on click.
/// - `&str` - Plugin display name used for accessibility labeling.
/// - `bool` - Current runtime enabled state.
/// - `Signal<Option<(String, bool)>>` - Shared structured notice severity signal recording error state.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive switch cluster handle.
#[must_use]
fn mount_optional_toggle_switch(
    plugin_id: String,
    plugin_name: &str,
    is_enabled: bool,
    notice_severity_sig: Signal<Option<(String, bool)>>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let track_bg: Color = if is_enabled {
        pal.get_primary()
    } else {
        pal.get_switch_track_off()
    };
    let thumb_bg: Color = if is_enabled {
        pal.readable_foreground_with(pal.get_primary_foreground(), track_bg)
    } else {
        pal.get_switch_thumb()
    };
    let align_thumb: JustifyContent = if is_enabled {
        JustifyContent::End
    } else {
        JustifyContent::Start
    };
    let toggle_loc: AppLocale = state.active_locale_untracked();
    let action_word: &str = if is_enabled {
        t(toggle_loc, I18N_KEY_PLUGINS_BTN_DISABLE)
    } else {
        t(toggle_loc, I18N_KEY_PLUGINS_BTN_ENABLE)
    };
    let thumb_style: Style = style! {
        Width::Size(Length::Number(PLG_SWITCH_THUMB_PX))
        Height::Size(Length::Number(PLG_SWITCH_THUMB_PX))
        Paint::Background(thumb_bg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::PointerEvents(PointerEvents::None)
    };
    let track_style: Style = style! {
        Width::Size(Length::Number(PLG_SWITCH_WIDTH_PX))
        Height::Size(Length::Number(PLG_SWITCH_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(align_thumb)
        Space::Padding(Edges::all(3.0))
        Paint::Background(track_bg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(track_bg)
        Paint::Border(Border::new(geo.get_border_width(), pal.get_primary()))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    let st_toggle: AgentClientState = state.clone();
    let target_next: bool = !is_enabled;
    let on_click = move |_: &Event| {
        let res: Result<(), PluginActionError> = st_toggle.toggle_plugin(&plugin_id, target_next);
        let latest: String = st_toggle.get_plugin_status_notice().get_untracked();
        let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
    };
    let a11y_label: String = format!("{action_word} {plugin_name}");
    let btn: NodeId = view! {
        row {
            style: track_style
            role: A11yRole::Switch
            a11y_label: a11y_label
            a11y_checked: Some(is_enabled)
            on_click: on_click
            row {
                style: thumb_style
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
        },
        (),
    );
    btn
}

/// Mounts a compact `FitContent` contribution metadata chip for plugin cards.
///
/// # Arguments
///
/// - `String` - Chip label text (e.g. `"Commands: 3"`).
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted contribution chip handle.
#[must_use]
fn mount_contribution_chip(label: String, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let text_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_muted_foreground())
    };
    let chip_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(Edges::new(2.0, 8.0, 2.0, 8.0))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        row {
            style: chip_style
            text {
                style: text_style
                { label }
            }
        }
    }
}

/// Mounts the 4-card live KPI summary strip summarizing core, optional, imported, and active plugin capabilities.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&[PluginStatusSnapshot]` - Current plugin registry snapshots.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvStatGrid` handle.
#[must_use]
fn mount_plugin_kpi_strip(
    state: &AgentClientState,
    snapshots: &[PluginStatusSnapshot],
    tokens: ThemeTokens,
) -> NodeId {
    let mut core_count: usize = 0;
    let mut optional_total: usize = 0;
    let mut optional_active: usize = 0;
    let mut imported_count: usize = 0;
    let mut active_cmds: usize = 0;
    let mut active_tools: usize = 0;
    for snap in snapshots.iter() {
        let m: &PluginManifest = snap.get_manifest();
        if snap.get_locked() {
            core_count += 1;
        } else if m.is_external() {
            imported_count += 1;
        } else {
            optional_total += 1;
            if snap.get_enabled() {
                optional_active += 1;
            }
        }
        if snap.get_enabled() {
            active_cmds += m.get_commands().len();
            active_tools += m.get_tools().len();
        }
    }
    let loc: AppLocale = state.active_locale_untracked();
    let core_card: NodeId = view! {
        EuvStatCard {
            label: t(loc, I18N_KEY_PLUGINS_TAB_CORE).to_string()
            value: core_count.to_string()
            caption: t(loc, I18N_KEY_PLUGINS_BADGE_CORE).to_string()
            tokens: tokens
        }
    };
    let opt_card: NodeId = view! {
        EuvStatCard {
            label: t(loc, I18N_KEY_PLUGINS_TAB_OPTIONAL).to_string()
            value: format!("{optional_active} / {optional_total}")
            caption: t(loc, I18N_KEY_PLUGINS_KPI_ACTIVE_CAP).to_string()
            tokens: tokens
        }
    };
    let imp_card: NodeId = view! {
        EuvStatCard {
            label: t(loc, I18N_KEY_PLUGINS_KPI_IMPORTED).to_string()
            value: imported_count.to_string()
            caption: t(loc, I18N_KEY_PLUGINS_KPI_IMPORTED_CAP).to_string()
            tokens: tokens
        }
    };
    let cap_card: NodeId = view! {
        EuvStatCard {
            label: t(loc, I18N_KEY_PLUGINS_KPI_SURFACE).to_string()
            value: format!("{active_cmds} / {active_tools}")
            caption: t(loc, I18N_KEY_PLUGINS_KPI_SURFACE_CAP).to_string()
            tokens: tokens
        }
    };
    view! {
        EuvStatGrid {
            { core_card }
            { opt_card }
            { imp_card }
            { cap_card }
        }
    }
}

/// Mounts the Dynamic Plugin Import Studio card supporting 1-click sample templates, local folder import, and raw `plugin.json` manifest import.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<Option<(String, bool)>>` - Shared structured notice severity signal recording error state.
/// - `f32` - Card padding in logical pixels.
/// - `f32` - Card corner radius in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Dynamic Plugin Import Studio card handle.
#[must_use]
fn mount_dynamic_import_studio(
    state: &AgentClientState,
    notice_severity_sig: Signal<Option<(String, bool)>>,
    card_pad: f32,
    card_radius: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let studio_loc: AppLocale = state.active_locale_untracked();
    let equal_sample_btn_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(132.0))
        Width::Min(Length::Number(0.0))
    };
    let st_cmd: AgentClientState = state.clone();
    let on_sample_cmd = move |_: &Event| {
        let res: Result<DynamicImportOutcome, PluginActionError> =
            st_cmd.import_sample_plugin(SamplePluginKind::Command, true);
        let latest: String = st_cmd.get_plugin_status_notice().get_untracked();
        let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
    };
    let sample_cmd_btn: NodeId = view! {
        EuvButton {
            label: t(studio_loc, I18N_KEY_PLUGINS_BTN_SAMPLE_CMD).to_string()
            tokens: tokens
            small()
            style: equal_sample_btn_style
            on_click: on_sample_cmd
        }
    };
    let st_cli: AgentClientState = state.clone();
    let on_sample_cli = move |_: &Event| {
        let res: Result<DynamicImportOutcome, PluginActionError> =
            st_cli.import_sample_plugin(SamplePluginKind::CliTool, true);
        let latest: String = st_cli.get_plugin_status_notice().get_untracked();
        let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
    };
    let sample_cli_btn: NodeId = view! {
        EuvButton {
            label: t(studio_loc, I18N_KEY_PLUGINS_BTN_SAMPLE_CLI).to_string()
            tokens: tokens
            outline()
            small()
            style: equal_sample_btn_style
            on_click: on_sample_cli
        }
    };
    let st_skill: AgentClientState = state.clone();
    let on_sample_skill = move |_: &Event| {
        let res: Result<DynamicImportOutcome, PluginActionError> =
            st_skill.import_sample_plugin(SamplePluginKind::SkillPack, true);
        let latest: String = st_skill.get_plugin_status_notice().get_untracked();
        let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
    };
    let sample_skill_btn: NodeId = view! {
        EuvButton {
            label: t(studio_loc, I18N_KEY_PLUGINS_BTN_SAMPLE_SKILL).to_string()
            tokens: tokens
            outline()
            small()
            style: equal_sample_btn_style
            on_click: on_sample_skill
        }
    };
    let samples_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let samples_row: NodeId = view! {
        row {
            style: samples_row_style
            { sample_cmd_btn }
            { sample_cli_btn }
            { sample_skill_btn }
        }
    };
    let st_dir: AgentClientState = state.clone();
    let on_import_dir = move |_: &Event| {
        let raw_path: String = st_dir.get_plugin_import_path_input().get_untracked();
        let trimmed: &str = raw_path.trim();
        if trimmed.is_empty() {
            let err_msg: String = t(studio_loc, I18N_KEY_PLUGINS_ERR_EMPTY_PATH).to_string();
            let _: bool = notice_severity_sig.set(Some((err_msg.clone(), true)));
            let _: bool = st_dir.get_plugin_status_notice().set(err_msg);
            return;
        }
        let res: Result<DynamicImportOutcome, PluginActionError> =
            st_dir.import_plugin_from_directory(Path::new(trimmed));
        let latest: String = st_dir.get_plugin_status_notice().get_untracked();
        let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
    };
    let import_dir_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let import_dir_btn: NodeId = view! {
        EuvButton {
            label: t(studio_loc, I18N_KEY_PLUGINS_BTN_IMPORT_FOLDER).to_string()
            tokens: tokens
            ghost()
            small()
            style: import_dir_btn_style
            on_click: on_import_dir
        }
    };
    let path_control_row: NodeId = view! {
        EuvInput {
            value: state.get_plugin_import_path_input()
            placeholder: t(studio_loc, I18N_KEY_PLUGINS_FIELD_PATH_PLACEHOLDER).to_string()
            tokens: tokens
            trailing: import_dir_btn
        }
    };
    let path_field: NodeId = view! {
        EuvField {
            label: t(studio_loc, I18N_KEY_PLUGINS_FIELD_PATH_LABEL).to_string()
            error: String::new()
            control: path_control_row
            tokens: tokens
        }
    };
    let json_area_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(PLG_TEXTAREA_HEIGHT_PX))
    };
    let st_json: AgentClientState = state.clone();
    let on_import_json = move |_: &Event| {
        let raw_json: String = st_json.get_plugin_import_json_input().get_untracked();
        if raw_json.trim().is_empty() {
            let err_msg: String = t(studio_loc, I18N_KEY_PLUGINS_ERR_EMPTY_JSON).to_string();
            let _: bool = notice_severity_sig.set(Some((err_msg.clone(), true)));
            let _: bool = st_json.get_plugin_status_notice().set(err_msg);
            return;
        }
        let res: Result<DynamicImportOutcome, PluginActionError> =
            st_json.import_plugin_from_json(&raw_json, true);
        let latest: String = st_json.get_plugin_status_notice().get_untracked();
        let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
    };
    let import_json_btn: NodeId = view! {
        EuvButton {
            label: t(studio_loc, I18N_KEY_PLUGINS_BTN_IMPORT_JSON).to_string()
            tokens: tokens
            small()
            on_click: on_import_json
        }
    };
    let json_sig_clear: Signal<String> = state.get_plugin_import_json_input();
    let notice_sig_clear: Signal<String> = state.get_plugin_status_notice();
    let on_clear_json = move |_: &Event| {
        let _: bool = json_sig_clear.set_if_changed(String::new());
        let _: bool = notice_severity_sig.set_if_changed(None);
        let _: bool = notice_sig_clear.set_if_changed(String::new());
    };
    let clear_json_btn: NodeId = view! {
        EuvButton {
            label: t(studio_loc, I18N_KEY_PLUGINS_BTN_CLEAR).to_string()
            tokens: tokens
            ghost()
            small()
            on_click: on_clear_json
        }
    };
    let json_input: NodeId = view! {
        EuvTextarea {
            value: state.get_plugin_import_json_input()
            placeholder: t(studio_loc, I18N_KEY_PLUGINS_FIELD_JSON_PLACEHOLDER).to_string()
            tokens: tokens
            style: json_area_style
            trailing_actions: vec![clear_json_btn, import_json_btn]
        }
    };
    let json_lbl_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let json_block_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
    };
    let json_lbl_text: &str = t(studio_loc, I18N_KEY_PLUGINS_FIELD_JSON_LABEL);
    let json_block: NodeId = view! {
        column {
            style: json_block_style
            text {
                style: json_lbl_style
                { json_lbl_text }
            }
            { json_input }
        }
    };
    let notice_sig: Signal<String> = state.get_plugin_status_notice();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let build_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let msg: String = notice_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let tone: EuvTone = notice_severity_sig
            .get()
            .and_then(|(saved, is_err): (String, bool)| {
                if saved == msg {
                    Some(if is_err {
                        EuvTone::Destructive
                    } else {
                        EuvTone::Success
                    })
                } else {
                    None
                }
            })
            .unwrap_or(EuvTone::Primary);
        let loc: AppLocale = locale_sig.get();
        let alert: NodeId = view! {
            EuvAlert {
                title: t(loc, I18N_KEY_PLUGINS_STUDIO).to_string()
                description: msg
                tone: tone
                tokens: cur_tok
            }
        };
        vec![alert]
    };
    let notice_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let studio_title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let studio_sub_style: Style = style! {
        Text::Size(Length::Number((geo.get_font_body() - 2.0).max(11.0)))
        Text::Color(pal.get_muted_foreground())
    };
    let samples_lbl_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
    };
    let icon_tile: NodeId = mount_plugin_icon_tile(
        AppIconGlyph::Sparkles,
        PLG_ICON_TILE_PX,
        ThemeTokens::concentric_radius(card_radius, 4.0),
        true,
        tokens,
    );
    let studio_hdr_text_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let studio_hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let samples_well_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(ThemeTokens::concentric_radius(card_radius, 4.0)))
    };
    let studio_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
    };
    let divider: NodeId = view! {
        EuvDivider {
            tokens: tokens
        }
    };
    view! {
        column {
            style: studio_card_style
            row {
                style: studio_hdr_style
                { icon_tile }
                column {
                    style: studio_hdr_text_style
                    text {
                        style: studio_title_style
                        { t(studio_loc, I18N_KEY_PLUGINS_STUDIO) }
                    }
                    text {
                        style: studio_sub_style
                        { t(studio_loc, I18N_KEY_PLUGINS_STUDIO_SUB) }
                    }
                }
            }
            column {
                style: samples_well_style
                text {
                    style: samples_lbl_style
                    { t(studio_loc, I18N_KEY_PLUGINS_STUDIO_SAMPLES) }
                }
                { samples_row }
            }
            { divider }
            { path_field }
            { json_block }
            column {
                style: notice_host_style
                bind_children: build_notice
            }
        }
    }
}

/// Mounts a single high-craft plugin card displaying identity, lock/toggle control, contribution chips, and lifecycle actions.
///
/// # Arguments
///
/// - `&PluginStatusSnapshot` - Snapshot for the plugin to render.
/// - `Signal<Option<(String, bool)>>` - Shared structured notice severity signal recording error state.
/// - `f32` - Card padding in logical pixels.
/// - `f32` - Card corner radius in logical pixels.
/// - `f32` - Typography scale factor from user preferences.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted plugin card handle.
#[must_use]
fn mount_plugin_card(
    snap: &PluginStatusSnapshot,
    notice_severity_sig: Signal<Option<(String, bool)>>,
    card_pad: f32,
    card_radius: f32,
    font_scale: f32,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let manifest: &PluginManifest = snap.get_manifest();
    let pid: String = manifest.get_id().clone();
    let is_locked: bool = snap.get_locked();
    let is_enabled: bool = snap.get_enabled();
    let glyph: AppIconGlyph = app_icon_glyph_for_key(manifest.get_icon());
    let icon_tile: NodeId = mount_plugin_icon_tile(
        glyph,
        PLG_ICON_TILE_PX,
        ThemeTokens::concentric_radius(card_radius, 4.0),
        is_locked || manifest.is_external(),
        tokens,
    );
    let title_size: f32 = (geo.get_font_body() * font_scale).clamp(12.5, 17.0);
    let desc_size: f32 = ((geo.get_font_body() - 1.5).max(11.0) * font_scale).clamp(11.0, 15.0);
    let title_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(title_size))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let loc: AppLocale = state.active_locale_untracked();
    let localized_name: String = localized_plugin_name(loc, &pid, manifest.get_name());
    let localized_desc: String = localized_plugin_desc(loc, &pid, manifest.get_description());
    let origin_label: &str = if is_locked {
        t(loc, I18N_KEY_PLUGINS_ORIGIN_CORE)
    } else if manifest.is_external() {
        t(loc, I18N_KEY_PLUGINS_BADGE_IMPORTED)
    } else {
        t(loc, I18N_KEY_PLUGINS_ORIGIN_BUILTIN)
    };
    let control_node: NodeId = if is_locked {
        mount_locked_core_toggle(&localized_name, loc, tokens)
    } else {
        mount_optional_toggle_switch(
            pid.clone(),
            &localized_name,
            is_enabled,
            notice_severity_sig,
            state,
            tokens,
        )
    };
    let meta_sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let id_author_line: String = format!(
        "v{} · {} · {}",
        manifest.get_version(),
        localized_plugin_category(loc, manifest.get_category()),
        origin_label
    );
    let title_col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let left_cluster_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
    };
    let control_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let top_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let desc_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(desc_size))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let mut chip_nodes: Vec<NodeId> = Vec::new();
    let view_cnt: usize = manifest.get_views().len();
    if view_cnt > 0 {
        let view_cnt_str: String = view_cnt.to_string();
        chip_nodes.push(mount_contribution_chip(
            t_replace(
                loc,
                I18N_KEY_PLUGINS_CHIP_VIEWS,
                &[(I18N_PH_COUNT, view_cnt_str.as_str())],
            ),
            tokens,
        ));
    }
    let cmd_cnt: usize = manifest.get_commands().len();
    if cmd_cnt > 0 {
        let cmd_cnt_str: String = cmd_cnt.to_string();
        chip_nodes.push(mount_contribution_chip(
            t_replace(
                loc,
                I18N_KEY_PLUGINS_CHIP_COMMANDS,
                &[(I18N_PH_COUNT, cmd_cnt_str.as_str())],
            ),
            tokens,
        ));
    }
    let tool_cnt: usize = manifest.get_tools().len();
    if tool_cnt > 0 {
        let tool_cnt_str: String = tool_cnt.to_string();
        chip_nodes.push(mount_contribution_chip(
            t_replace(
                loc,
                I18N_KEY_PLUGINS_CHIP_TOOLS,
                &[(I18N_PH_COUNT, tool_cnt_str.as_str())],
            ),
            tokens,
        ));
    }
    let skill_cnt: usize = manifest.get_skill_packs().len();
    if skill_cnt > 0 {
        let skill_cnt_str: String = skill_cnt.to_string();
        chip_nodes.push(mount_contribution_chip(
            t_replace(
                loc,
                I18N_KEY_PLUGINS_CHIP_SKILLS,
                &[(I18N_PH_COUNT, skill_cnt_str.as_str())],
            ),
            tokens,
        ));
    }
    if manifest.theme_pack_ref().is_some() {
        chip_nodes.push(mount_contribution_chip(
            t(loc, I18N_KEY_PLUGINS_CHIP_THEME_PACK).to_string(),
            tokens,
        ));
    }
    for cmd_spec in manifest.get_commands().iter().take(3) {
        chip_nodes.push(mount_contribution_chip(
            cmd_spec.get_trigger().clone(),
            tokens,
        ));
    }
    let chips_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
    };
    let chips_row: NodeId = view! {
        row {
            style: chips_row_style
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for chip in chip_nodes.into_iter() {
                tree.append_child(chips_row, chip);
            }
        },
        (),
    );
    let card_btn_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
    };
    let mut action_btns: Vec<NodeId> = Vec::new();
    let first_nav_view: Option<String> = manifest
        .get_views()
        .iter()
        .find(|v: &&PluginViewSpec| {
            let vid: &str = v.get_id().as_str();
            let launchable: bool =
                v.get_show_in_sidebar() || v.get_slot() == PluginSlotKind::CenterView;
            launchable && vid != VIEW_ID_CORE_PLUGINS && vid != VIEW_ID_CORE_CHAT
        })
        .map(|v: &PluginViewSpec| v.get_id().clone());
    let mut pin_row_opt: Option<NodeId> = None;
    if is_enabled && let Some(target_view_id) = first_nav_view {
        let pin_view_id: String = target_view_id.clone();
        let pin_checked: Signal<bool> =
            Signal::new(state.is_plugin_pinned_in_sidebar(&pin_view_id));
        let pin_switch: NodeId = view! {
            EuvSwitch {
                checked: pin_checked
                label: String::new()
                tokens: tokens
            }
        };
        let st_pin: AgentClientState = state.clone();
        let pin_vid_eff: String = pin_view_id.clone();
        let (pin_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let want_pin: bool = pin_checked.get();
                if st_pin.is_plugin_pinned_in_sidebar(&pin_vid_eff) != want_pin {
                    st_pin.set_plugin_pinned_in_sidebar(&pin_vid_eff, want_pin);
                }
            })
        });
        let pin_lbl_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(pal.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let pin_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let pin_a11y: String = format!(
            "{} — {}",
            t(loc, I18N_KEY_PLUGINS_PIN_SIDEBAR_A11Y),
            localized_name
        );
        let pin_switch_slot_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
        };
        let pin_row_node: NodeId = view! {
            row {
                style: pin_row_style
                role: A11yRole::Group
                a11y_label: pin_a11y
                text {
                    style: pin_lbl_style
                    { t(loc, I18N_KEY_PLUGINS_PIN_SIDEBAR) }
                }
                row {
                    style: pin_switch_slot_style
                    { pin_switch }
                }
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(pin_row_node, pin_scope);
            },
            (),
        );
        pin_row_opt = Some(pin_row_node);
        let st_open: AgentClientState = state.clone();
        let on_open = move |_: &Event| {
            st_open.select_plugin_view(&target_view_id);
        };
        let open_btn: NodeId = view! {
            EuvButton {
                label: t(loc, I18N_KEY_PLUGINS_BTN_OPEN).to_string()
                tokens: tokens
                outline()
                small()
                style: card_btn_style
                on_click: on_open
            }
        };
        action_btns.push(open_btn);
    }
    if snap.get_can_reload() {
        let st_rel: AgentClientState = state.clone();
        let rel_pid: String = pid.clone();
        let on_rel = move |_: &Event| {
            let res: Result<PluginManifest, PluginActionError> = st_rel.reload_plugin(&rel_pid);
            let latest: String = st_rel.get_plugin_status_notice().get_untracked();
            let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
        };
        let rel_btn: NodeId = view! {
            EuvButton {
                label: t(loc, I18N_KEY_PLUGINS_BTN_RELOAD).to_string()
                tokens: tokens
                outline()
                small()
                style: card_btn_style
                on_click: on_rel
            }
        };
        action_btns.push(rel_btn);
    }
    if snap.get_can_uninstall() {
        let st_rm: AgentClientState = state.clone();
        let rm_pid: String = pid;
        let on_rm = move |_: &Event| {
            let res: Result<(), PluginActionError> = st_rm.uninstall_plugin(&rm_pid);
            let latest: String = st_rm.get_plugin_status_notice().get_untracked();
            let _: bool = notice_severity_sig.set(Some((latest, res.is_err())));
        };
        let rm_btn: NodeId = view! {
            EuvButton {
                label: t(loc, I18N_KEY_PLUGINS_BTN_REMOVE).to_string()
                tokens: tokens
                outline()
                small()
                style: card_btn_style
                on_click: on_rm
            }
        };
        action_btns.push(rm_btn);
    }
    let card_opacity: f32 = if !is_enabled && !is_locked { 0.80 } else { 1.0 };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
        Paint::Opacity(Opacity::Number(card_opacity))
    };
    let card: NodeId = view! {
        column {
            style: card_style
            row {
                style: top_row_style
                row {
                    style: left_cluster_style
                    { icon_tile }
                    column {
                        style: title_col_style
                        text {
                            style: title_style
                            { localized_name.clone() }
                        }
                        text {
                            style: meta_sub_style
                            { id_author_line }
                        }
                    }
                }
                row {
                    style: control_slot_style
                    { control_node }
                }
            }
            text {
                style: desc_style
                { localized_desc }
            }
            { chips_row }
        }
    };
    if let Some(pin_row_node) = pin_row_opt {
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(card, pin_row_node);
            },
            (),
        );
    }
    if !action_btns.is_empty() {
        let footer_div: NodeId = view! {
            EuvDivider {
                tokens: tokens
            }
        };
        let actions_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let actions_row: NodeId = view! {
            row {
                style: actions_row_style
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for btn in action_btns.into_iter() {
                    tree.append_child(actions_row, btn);
                }
                tree.append_child(card, footer_div);
                tree.append_child(card, actions_row);
            },
            (),
        );
    }
    if let Some(err_text) = snap.last_error_ref() {
        let err_alert: NodeId = view! {
            EuvAlert {
                title: localized_name
                description: err_text.to_string()
                tone: EuvTone::Destructive
                tokens: tokens
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(card, err_alert);
            },
            (),
        );
    }
    card
}

/// Mounts the flagship Plugins Center and Dynamic Import Studio view displaying KPI metrics, live filter/search, locked mandatory core plugins, optional toggles, and 1-click hot dynamic import.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Plugins Manager panel handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_plugins_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        PluginsPanel {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the plugins center management panel backing [`PluginsPanel`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active theme tokens snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
#[must_use]
pub(crate) fn render_plugins_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (init_page_pad, init_card_pad, init_gap): (f32, f32, f32) =
        resolve_plugin_density_metrics(init_prefs.get_density());
    let init_card_radius: f32 = resolve_plugin_card_radius(geo, init_prefs.get_corner_radius());
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_title()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let sub_style: Style = style! {
        Text::Size(Length::Number((geo.get_font_body() - 1.5).max(11.0)))
        Text::Color(pal.get_muted_foreground())
    };
    let st_refresh: AgentClientState = state.clone();
    let on_refresh = move |_: &Event| {
        st_refresh.refresh_plugin_snapshots();
    };
    let refresh_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let plg_loc: AppLocale = state.active_locale_untracked();
    let refresh_btn: NodeId = view! {
        EuvButton {
            label: t(plg_loc, I18N_KEY_PLUGINS_BTN_REFRESH).to_string()
            tokens: live_tok
            outline()
            small()
            style: refresh_btn_style
            on_click: on_refresh
        }
    };
    let page_icon: NodeId = mount_plugin_icon_tile(
        AppIconGlyph::Plugins,
        40.0,
        ThemeTokens::concentric_radius(init_card_radius, 2.0),
        true,
        live_tok,
    );
    let hdr_left_text_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let hdr_left_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let plg_title: &str = t(plg_loc, I18N_KEY_PLUGINS_TITLE);
    let plg_sub: &str = t(plg_loc, I18N_KEY_PLUGINS_SUBTITLE);
    let header_row: NodeId = view! {
        row {
            style: hdr_row_style
            row {
                style: hdr_left_style
                { page_icon }
                column {
                    style: hdr_left_text_style
                    text {
                        style: title_style
                        { plg_title }
                    }
                    text {
                        style: sub_style
                        { plg_sub }
                    }
                }
            }
            { refresh_btn }
        }
    };
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_kpi: AgentClientState = state.clone();
    let build_kpi = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let list: Vec<PluginStatusSnapshot> = snaps_sig.get();
        vec![mount_plugin_kpi_strip(&st_kpi, &list, cur_tok)]
    };
    let kpi_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let notice_severity_sig: Signal<Option<(String, bool)>> = Signal::new(None);
    let import_studio: NodeId = mount_dynamic_import_studio(
        state,
        notice_severity_sig,
        init_card_pad,
        init_card_radius,
        live_tok,
    );
    let filter_tabs: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(plg_loc, I18N_KEY_PLUGINS_TAB_ALL).to_string(),
                t(plg_loc, I18N_KEY_PLUGINS_TAB_CORE).to_string(),
                t(plg_loc, I18N_KEY_PLUGINS_TAB_OPTIONAL).to_string(),
                t(plg_loc, I18N_KEY_PLUGINS_TAB_IMPORTED).to_string(),
            ]
            selected: state.get_plugin_filter_tab()
            tokens: live_tok
        }
    };
    let search_icon_fg: Color = pal.get_muted_foreground();
    let search_icon_style: Style = style! {
        Width::Size(Length::Number(PLG_SEARCH_ICON_PX))
        Height::Size(Length::Number(PLG_SEARCH_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_search = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(live_tok);
        let fg: Color = UiThemeState::remap_color(search_icon_fg, live_tok, cur_tok);
        draw_app_icon_glyph(AppIconGlyph::Search, bounds, dl, fg);
    };
    let search_icon: NodeId = view! {
        canvas {
            style: search_icon_style
            painter: paint_search
        }
    };
    let search_input: NodeId = view! {
        EuvInput {
            value: state.get_plugin_search_query()
            placeholder: t(plg_loc, I18N_KEY_PLUGINS_SEARCH).to_string()
            leading: search_icon
            tokens: live_tok
        }
    };
    let tabs_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let search_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let toolbar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let filter_toolbar: NodeId = view! {
        column {
            style: toolbar_style
            column {
                style: tabs_wrap_style
                { filter_tabs }
            }
            column {
                style: search_wrap_style
                { search_input }
            }
        }
    };
    let filter_tab_sig: Signal<usize> = state.get_plugin_filter_tab();
    let search_sig: Signal<String> = state.get_plugin_search_query();
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let loc_cards_sig: Signal<AppLocale> = state.get_active_locale();
    let st_cards: AgentClientState = state.clone();
    let build_cards = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_geo: ThemeGeometry = cur_tok.get_geometry();
        let prefs: UserPreferences = prefs_sig.get();
        let (_, card_pad, _): (f32, f32, f32) = resolve_plugin_density_metrics(prefs.get_density());
        let card_radius: f32 = resolve_plugin_card_radius(cur_geo, prefs.get_corner_radius());
        let font_scale: f32 = 1.0;
        let tab_idx: usize = filter_tab_sig.get();
        let query_lower: String = search_sig.get().trim().to_lowercase();
        let filter_loc: AppLocale = loc_cards_sig.get();
        let list: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(list.len());
        for snap in list.iter() {
            if !matches_plugin_filters(snap, tab_idx, &query_lower, filter_loc) {
                continue;
            }
            nodes.push(mount_plugin_card(
                snap,
                notice_severity_sig,
                card_pad,
                card_radius,
                font_scale,
                &st_cards,
                cur_tok,
            ));
        }
        if nodes.is_empty() {
            let empty_node: NodeId = view! {
                EuvEmpty {
                    title: t(filter_loc, I18N_KEY_PLUGINS_EMPTY_TITLE).to_string()
                    description: t(filter_loc, I18N_KEY_PLUGINS_EMPTY_DESC).to_string()
                    tokens: cur_tok
                }
            };
            return vec![empty_node];
        }
        nodes
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_inner_pad: Edges = Edges::new(
        init_page_pad,
        init_page_pad + init_safe.get_right().max(0.0),
        init_page_pad + init_safe.get_bottom().max(0.0),
        init_page_pad + init_safe.get_left().max(0.0),
    );
    let list_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(init_gap))
        Flex::Shrink(FlexFactor::None)
    };
    let lane_max_w: Length = match init_prefs.get_reading_lane_width().max_width_px() {
        Some(px) => Length::Number(px.max(PLG_MAX_WIDTH_DEFAULT_PX)),
        None => Length::Percent(100.0),
    };
    let inner_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(lane_max_w)
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(init_gap))
        Space::Padding(init_inner_pad)
        Flex::Shrink(FlexFactor::None)
    };
    let divider: NodeId = view! {
        EuvDivider {
            tokens: live_tok
        }
    };
    let scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
    };
    let outer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let mut inner_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            style: outer_style
            scroll {
                style: scroll_style
                column {
                    node_ref: inner_col
                    style: inner_col_style
                    { header_row }
                    { divider }
                    column {
                        style: kpi_host_style
                        bind_children: build_kpi
                    }
                    { import_studio }
                    { filter_toolbar }
                    column {
                        style: list_col_style
                        bind_children: build_cards
                    }
                }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_layout: SceneHandle = ctx.get_scene().clone();
    let (layout_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let prefs: UserPreferences = prefs_sig.get();
            let (page_pad, _, next_gap): (f32, f32, f32) =
                resolve_plugin_density_metrics(prefs.get_density());
            let next_pad: Edges = Edges::new(
                page_pad,
                page_pad + safe.get_right().max(0.0),
                page_pad + safe.get_bottom().max(0.0),
                page_pad + safe.get_left().max(0.0),
            );
            let next_max_w: Length = match prefs.get_reading_lane_width().max_width_px() {
                Some(px) => Length::Number(px.max(PLG_MAX_WIDTH_DEFAULT_PX)),
                None => Length::Percent(100.0),
            };
            handle_layout.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(inner_col) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_padding(next_pad);
                        let _: &mut LayoutStyle = layout.set_row_gap(next_gap);
                        let _: &mut LayoutStyle = layout.set_column_gap(next_gap);
                        let _: &mut LayoutStyle = layout.set_max_width(next_max_w);
                        tree.mark_dirty(inner_col, DIRTY_LAYOUT | DIRTY_PAINT);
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
