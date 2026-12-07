use super::*;

/// Returns the human-friendly display name for a [`DesignScheme`] swatch card.
///
/// # Arguments
///
/// - `DesignScheme` - Built-in `euv-ui` design scheme variant.
///
/// # Returns
///
/// - `&'static str` - Polished human-readable scheme name.
fn settings_scheme_label(scheme: DesignScheme) -> &'static str {
    match scheme {
        DesignScheme::Shadcn => SET_SCHEME_SHADCN,
        DesignScheme::Cupertino => SET_SCHEME_CUPERTINO,
        DesignScheme::Material => SET_SCHEME_MATERIAL,
        DesignScheme::Fluent => SET_SCHEME_FLUENT,
        DesignScheme::AntDesign => SET_SCHEME_ANTDESIGN,
        DesignScheme::Bootstrap => SET_SCHEME_BOOTSTRAP,
        DesignScheme::DaisyUi => SET_SCHEME_DAISYUI,
        DesignScheme::Geist => SET_SCHEME_GEIST,
        DesignScheme::HeroUi => SET_SCHEME_HEROUI,
        DesignScheme::Linear => SET_SCHEME_LINEAR,
        DesignScheme::Mantine => SET_SCHEME_MANTINE,
        DesignScheme::Monochrome => SET_SCHEME_MONOCHROME,
        DesignScheme::Notion => SET_SCHEME_NOTION,
        DesignScheme::Park => SET_SCHEME_PARK,
        DesignScheme::Radix => SET_SCHEME_RADIX,
        DesignScheme::Stripe => SET_SCHEME_STRIPE,
        DesignScheme::Supabase => SET_SCHEME_SUPABASE,
    }
}

/// Maps a [`UiDensity`] preset to its segmented index (`0..=2`).
///
/// # Arguments
///
/// - `UiDensity` - Active density preset.
///
/// # Returns
///
/// - `usize` - Segmented control index.
fn density_to_index(density: UiDensity) -> usize {
    match density {
        UiDensity::Compact => 0,
        UiDensity::Comfortable => 1,
        UiDensity::Spacious => 2,
    }
}

/// Maps a segmented index (`0..=2`) back to [`UiDensity`].
///
/// # Arguments
///
/// - `usize` - Segmented control index.
///
/// # Returns
///
/// - `UiDensity` - Resolved density preset.
fn index_to_density(idx: usize) -> UiDensity {
    match idx {
        0 => UiDensity::Compact,
        2 => UiDensity::Spacious,
        _ => UiDensity::Comfortable,
    }
}

/// Maps a [`CornerRadiusPreset`] to its segmented index (`0..=2`).
///
/// # Arguments
///
/// - `CornerRadiusPreset` - Active corner radius preset.
///
/// # Returns
///
/// - `usize` - Segmented control index.
fn radius_to_index(preset: CornerRadiusPreset) -> usize {
    match preset {
        CornerRadiusPreset::Sharp => 0,
        CornerRadiusPreset::Balanced => 1,
        CornerRadiusPreset::Rounded => 2,
    }
}

/// Maps a segmented index (`0..=2`) back to [`CornerRadiusPreset`].
///
/// # Arguments
///
/// - `usize` - Segmented control index.
///
/// # Returns
///
/// - `CornerRadiusPreset` - Resolved corner radius preset.
fn index_to_radius(idx: usize) -> CornerRadiusPreset {
    match idx {
        0 => CornerRadiusPreset::Sharp,
        2 => CornerRadiusPreset::Rounded,
        _ => CornerRadiusPreset::Balanced,
    }
}

/// Maps a [`FontScalePreset`] to its segmented index (`0..=2`).
///
/// # Arguments
///
/// - `FontScalePreset` - Active font scale preset.
///
/// # Returns
///
/// - `usize` - Segmented control index.
fn font_scale_to_index(scale: FontScalePreset) -> usize {
    match scale {
        FontScalePreset::Scale90 => 0,
        FontScalePreset::Scale100 => 1,
        FontScalePreset::Scale110 => 2,
    }
}

/// Maps a segmented index (`0..=2`) back to [`FontScalePreset`].
///
/// # Arguments
///
/// - `usize` - Segmented control index.
///
/// # Returns
///
/// - `FontScalePreset` - Resolved font scale preset.
fn index_to_font_scale(idx: usize) -> FontScalePreset {
    match idx {
        0 => FontScalePreset::Scale90,
        2 => FontScalePreset::Scale110,
        _ => FontScalePreset::Scale100,
    }
}

/// Maps a [`ReadingLaneWidth`] to its segmented index (`0..=3`).
///
/// # Arguments
///
/// - `ReadingLaneWidth` - Active reading lane width preset.
///
/// # Returns
///
/// - `usize` - Segmented control index.
fn lane_width_to_index(width: ReadingLaneWidth) -> usize {
    match width {
        ReadingLaneWidth::Narrow => 0,
        ReadingLaneWidth::Standard => 1,
        ReadingLaneWidth::Wide => 2,
        ReadingLaneWidth::Full => 3,
    }
}

/// Maps a segmented index (`0..=3`) back to [`ReadingLaneWidth`].
///
/// # Arguments
///
/// - `usize` - Segmented control index.
///
/// # Returns
///
/// - `ReadingLaneWidth` - Resolved reading lane width preset.
fn index_to_lane_width(idx: usize) -> ReadingLaneWidth {
    match idx {
        0 => ReadingLaneWidth::Narrow,
        2 => ReadingLaneWidth::Wide,
        3 => ReadingLaneWidth::Full,
        _ => ReadingLaneWidth::Standard,
    }
}

/// Finds the closest sidebar width preset index (`0..=3`) for `width_px`.
///
/// # Arguments
///
/// - `f32` - Persisted desktop sidebar width in logical pixels.
///
/// # Returns
///
/// - `usize` - Index into [`SET_SIDEBAR_WIDTH_PRESETS`].
fn sidebar_width_to_index(width_px: f32) -> usize {
    let mut best_idx: usize = 1;
    let mut best_dist: f32 = f32::MAX;
    for (idx, preset_w) in SET_SIDEBAR_WIDTH_PRESETS.iter().enumerate() {
        let dist: f32 = (width_px - *preset_w).abs();
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx;
        }
    }
    best_idx
}

/// Maps a [`PermissionMode`] to its segmented index (`0..=4`).
///
/// # Arguments
///
/// - `PermissionMode` - Active execution permission mode.
///
/// # Returns
///
/// - `usize` - Segmented control index.
fn perm_mode_to_index(mode: PermissionMode) -> usize {
    match mode {
        PermissionMode::AskAlways => 0,
        PermissionMode::PlanReadOnly => 1,
        PermissionMode::AcceptEdits => 2,
        PermissionMode::AutoSafe => 3,
        PermissionMode::Yolo => 4,
    }
}

/// Maps a segmented index (`0..=4`) back to [`PermissionMode`].
///
/// # Arguments
///
/// - `usize` - Segmented control index.
///
/// # Returns
///
/// - `PermissionMode` - Resolved execution permission mode.
fn index_to_perm_mode(idx: usize) -> PermissionMode {
    match idx {
        1 => PermissionMode::PlanReadOnly,
        2 => PermissionMode::AcceptEdits,
        3 => PermissionMode::AutoSafe,
        4 => PermissionMode::Yolo,
        _ => PermissionMode::AskAlways,
    }
}

/// Mounts a single live preview swatch card for one of the 17 `euv-ui` design schemes.
///
/// # Arguments
///
/// - `DesignScheme` - Target design scheme rendered by this swatch card.
/// - `ThemeMode` - Active Light or Dark mode used to resolve live swatch preview tokens.
/// - `bool` - `true` when this scheme is currently selected.
/// - `ThemeTokens` - Active shell theme tokens.
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive swatch card node handle.
fn mount_scheme_swatch_card(
    scheme: DesignScheme,
    mode: ThemeMode,
    is_active: bool,
    tokens: ThemeTokens,
    state: &AgentClientState,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let preview_tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
    let preview_pal: ThemePalette = preview_tok.get_palette();
    let card_border: Border = if is_active {
        Border::new(2.0, pal.get_primary())
    } else {
        Border::new(geo.get_border_width(), pal.get_border())
    };
    let card_bg: Color = if is_active {
        pal.get_accent()
    } else {
        pal.get_card()
    };
    let card_radius: f32 = geo.get_radius_md();
    let card_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        FlexBasis(Length::Px(134.0))
        MinWidth(Length::Px(124.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
        Background(card_bg)
        Border::new(card_border.get_width(), card_border.get_color())
        Radius(card_radius)
        CursorIcon::Pointer
    };
    let swatch_well_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(3.0)
        Padding(Edges::new(4.0, 5.0, 4.0, 5.0))
        Background(preview_pal.get_background())
        Border::new(1.0, preview_pal.get_border())
        Radius(geo.get_radius_sm())
        FlexShrink(0.0)
        PointerEvents::None
    };
    let dot_primary_style: Style = style! {
        Width(Length::Px(8.0))
        Height(Length::Px(8.0))
        Radius(4.0)
        Background(preview_pal.get_primary())
        FlexShrink(0.0)
    };
    let dot_fg_style: Style = style! {
        Width(Length::Px(8.0))
        Height(Length::Px(8.0))
        Radius(4.0)
        Background(preview_pal.get_foreground())
        FlexShrink(0.0)
    };
    let dot_accent_style: Style = style! {
        Width(Length::Px(8.0))
        Height(Length::Px(8.0))
        Radius(4.0)
        Background(preview_pal.get_accent())
        Border::new(1.0, preview_pal.get_border())
        FlexShrink(0.0)
    };
    let label_weight: FontWeight = if is_active {
        FontWeight::SemiBold
    } else {
        FontWeight::Medium
    };
    let label_style: Style = style! {
        FontSize(12.0)
        label_weight
        TextColor(pal.get_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let left_group_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let active_dot_color: Color = if is_active {
        pal.get_primary()
    } else {
        COLOR_TRANSPARENT
    };
    let active_dot_style: Style = style! {
        Width(Length::Px(7.0))
        Height(Length::Px(7.0))
        Radius(3.5)
        Background(active_dot_color)
        FlexShrink(0.0)
        PointerEvents::None
    };
    let label_str: String = settings_scheme_label(scheme).to_string();
    let a11y_str: String = label_str.clone();
    let st_pick: AgentClientState = state.clone();
    let on_pick = move |_: &UiEvent| {
        st_pick.select_design_scheme(scheme);
    };
    let card_node: NodeId = view! {
        row {
            style: card_style
            role: A11yRole::Button
            a11y_label: a11y_str
            on_click: on_pick
            row {
                style: left_group_style
                row {
                    style: swatch_well_style
                    column { style: dot_primary_style }
                    column { style: dot_fg_style }
                    column { style: dot_accent_style }
                }
                text {
                    style: label_style
                    { label_str }
                }
            }
            column { style: active_dot_style }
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

/// Mounts the Appearance customization tab with Light/Dark mode, 17-Scheme live preview grid, density, corner radius, and font scale controls.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `(Signal<bool>, Signal<bool>)` - Tuple of `(dark_checked, motion_checked)` switches.
/// - `(Signal<usize>, Signal<usize>, Signal<usize>)` - Tuple of `(density_idx, radius_idx, font_idx)` selectors.
///
/// # Returns
///
/// - `NodeId` - Mounted Appearance tab content column handle.
fn mount_appearance_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    toggles: (Signal<bool>, Signal<bool>),
    controls: (Signal<usize>, Signal<usize>, Signal<usize>),
) -> NodeId {
    let (dark_checked, motion_checked): (Signal<bool>, Signal<bool>) = toggles;
    let (density_idx, radius_idx, font_idx): (Signal<usize>, Signal<usize>, Signal<usize>) =
        controls;
    let dark_switch: NodeId = view! {
        EuvSwitch {
            checked: dark_checked
            label: String::new()
            tokens: tokens
        }
    };
    let dark_row: NodeId = EuvSettingRow::new(SET_ROW_DARK_LABEL.to_string(), dark_switch, tokens)
        .description(SET_ROW_DARK_DESC)
        .style(style! { FlexShrink(0.0) })
        .mount();
    let motion_switch: NodeId = view! {
        EuvSwitch {
            checked: motion_checked
            label: String::new()
            tokens: tokens
        }
    };
    let motion_row: NodeId =
        EuvSettingRow::new(SET_ROW_MOTION_LABEL.to_string(), motion_switch, tokens)
            .description(SET_ROW_MOTION_DESC)
            .divider(false)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let mode_section: NodeId = EuvSection::new(SET_SEC_APPEARANCE_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_APPEARANCE_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(dark_row)
        .child(motion_row)
        .mount();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let st_grid: AgentClientState = state.clone();
    let build_swatch_grid = move || -> Vec<NodeId> {
        let cur_mode: ThemeMode = mode_sig.get();
        let active_scheme: DesignScheme = scheme_sig.get();
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let mut cards: Vec<NodeId> = Vec::with_capacity(17);
        for scheme in DesignScheme::all().into_iter() {
            let is_active: bool = scheme == active_scheme;
            cards.push(mount_scheme_swatch_card(
                scheme, cur_mode, is_active, cur_tok, &st_grid,
            ));
        }
        cards
    };
    let grid_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let swatch_grid: NodeId = view! {
        row {
            style: grid_style
            bind_children: build_swatch_grid
        }
    };
    let schemes_section: NodeId = EuvSection::new(SET_SEC_SCHEMES_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_SCHEMES_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(swatch_grid)
        .mount();
    let density_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_OPT_DENSITY_COMPACT.to_string(),
                SET_OPT_DENSITY_COMFORTABLE.to_string(),
                SET_OPT_DENSITY_SPACIOUS.to_string(),
            ]
            selected: density_idx
            tokens: tokens
        }
    };
    let density_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_DENSITY_LABEL.to_string()
            error: String::new()
            control: density_seg
            tokens: tokens
        }
    };
    let radius_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_OPT_RADIUS_SHARP.to_string(),
                SET_OPT_RADIUS_BALANCED.to_string(),
                SET_OPT_RADIUS_ROUNDED.to_string(),
            ]
            selected: radius_idx
            tokens: tokens
        }
    };
    let radius_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_RADIUS_LABEL.to_string()
            error: String::new()
            control: radius_seg
            tokens: tokens
        }
    };
    let font_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_OPT_FONT_90.to_string(),
                SET_OPT_FONT_100.to_string(),
                SET_OPT_FONT_110.to_string(),
            ]
            selected: font_idx
            tokens: tokens
        }
    };
    let font_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_FONT_LABEL.to_string()
            error: String::new()
            control: font_seg
            tokens: tokens
        }
    };
    let geometry_section: NodeId = EuvSection::new(SET_SEC_GEOMETRY_TITLE.to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(density_field)
        .child(radius_field)
        .child(font_field)
        .mount();
    let col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        column {
            style: col_style
            { mode_section }
            { schemes_section }
            { geometry_section }
        }
    }
}

/// Mounts the Layout & Telemetry customization tab with reading lane width, sidebar presets, startup panes, telemetry switches, and Reset Defaults.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `(Signal<usize>, Signal<usize>)` - Tuple of `(lane_idx, sidebar_idx)` selectors.
/// - `(Signal<bool>, Signal<bool>)` - Tuple of `(left_open_checked, right_open_checked)` switches.
/// - `(Signal<bool>, Signal<bool>, Signal<bool>, Signal<bool>)` - Tuple of `(tele_elapsed, tele_composer, tele_msg_tokens, tele_skills_badge)` switches.
///
/// # Returns
///
/// - `NodeId` - Mounted Layout tab content column handle.
fn mount_layout_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    dims: (Signal<usize>, Signal<usize>),
    panes: (Signal<bool>, Signal<bool>),
    telemetry: (Signal<bool>, Signal<bool>, Signal<bool>, Signal<bool>),
) -> NodeId {
    let (lane_idx, sidebar_idx): (Signal<usize>, Signal<usize>) = dims;
    let (left_open_checked, right_open_checked): (Signal<bool>, Signal<bool>) = panes;
    let (tele_elapsed, tele_composer, tele_msg_tokens, tele_skills_badge): (
        Signal<bool>,
        Signal<bool>,
        Signal<bool>,
        Signal<bool>,
    ) = telemetry;
    let lane_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_OPT_LANE_COMPACT.to_string(),
                SET_OPT_LANE_STANDARD.to_string(),
                SET_OPT_LANE_WIDE.to_string(),
                SET_OPT_LANE_FULL.to_string(),
            ]
            selected: lane_idx
            tokens: tokens
        }
    };
    let lane_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_LANE_LABEL.to_string()
            error: String::new()
            control: lane_seg
            tokens: tokens
        }
    };
    let sidebar_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_OPT_SIDEBAR_220.to_string(),
                SET_OPT_SIDEBAR_252.to_string(),
                SET_OPT_SIDEBAR_292.to_string(),
                SET_OPT_SIDEBAR_332.to_string(),
            ]
            selected: sidebar_idx
            tokens: tokens
        }
    };
    let sidebar_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_SIDEBAR_LABEL.to_string()
            error: String::new()
            control: sidebar_seg
            tokens: tokens
        }
    };
    let left_switch: NodeId = view! {
        EuvSwitch {
            checked: left_open_checked
            label: String::new()
            tokens: tokens
        }
    };
    let left_row: NodeId =
        EuvSettingRow::new(SET_ROW_LEFT_PANE_LABEL.to_string(), left_switch, tokens)
            .description(SET_ROW_LEFT_PANE_DESC)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let right_switch: NodeId = view! {
        EuvSwitch {
            checked: right_open_checked
            label: String::new()
            tokens: tokens
        }
    };
    let right_row: NodeId =
        EuvSettingRow::new(SET_ROW_RIGHT_PANE_LABEL.to_string(), right_switch, tokens)
            .description(SET_ROW_RIGHT_PANE_DESC)
            .divider(false)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let layout_section: NodeId = EuvSection::new(SET_SEC_LAYOUT_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_LAYOUT_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(lane_field)
        .child(sidebar_field)
        .child(left_row)
        .child(right_row)
        .mount();
    let elapsed_sw: NodeId = view! {
        EuvSwitch {
            checked: tele_elapsed
            label: String::new()
            tokens: tokens
        }
    };
    let elapsed_row: NodeId =
        EuvSettingRow::new(SET_ROW_TELE_ELAPSED_LABEL.to_string(), elapsed_sw, tokens)
            .description(SET_ROW_TELE_ELAPSED_DESC)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let comp_sw: NodeId = view! {
        EuvSwitch {
            checked: tele_composer
            label: String::new()
            tokens: tokens
        }
    };
    let comp_row: NodeId =
        EuvSettingRow::new(SET_ROW_TELE_COMPOSER_LABEL.to_string(), comp_sw, tokens)
            .description(SET_ROW_TELE_COMPOSER_DESC)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let msg_sw: NodeId = view! {
        EuvSwitch {
            checked: tele_msg_tokens
            label: String::new()
            tokens: tokens
        }
    };
    let msg_row: NodeId = EuvSettingRow::new(SET_ROW_TELE_MSG_LABEL.to_string(), msg_sw, tokens)
        .description(SET_ROW_TELE_MSG_DESC)
        .style(style! { FlexShrink(0.0) })
        .mount();
    let skills_sw: NodeId = view! {
        EuvSwitch {
            checked: tele_skills_badge
            label: String::new()
            tokens: tokens
        }
    };
    let skills_row: NodeId =
        EuvSettingRow::new(SET_ROW_TELE_SKILLS_LABEL.to_string(), skills_sw, tokens)
            .description(SET_ROW_TELE_SKILLS_DESC)
            .divider(false)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let st_reset: AgentClientState = state.clone();
    let on_reset = move |_: &UiEvent| {
        st_reset.reset_preferences();
    };
    let reset_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_RESET_DEFAULTS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_reset
        }
    };
    let reset_row: NodeId = EuvActionRow::new().child(reset_btn).mount();
    let tele_section: NodeId = EuvSection::new(SET_SEC_TELEMETRY_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_TELEMETRY_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(elapsed_row)
        .child(comp_row)
        .child(msg_row)
        .child(skills_row)
        .child(reset_row)
        .mount();
    let col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        column {
            style: col_style
            { layout_section }
            { tele_section }
        }
    }
}

/// Mounts the Persona customization tab for editing the optional `custom_system_persona` (strictly empty by default).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<String>` - Reactive persona editor text signal.
///
/// # Returns
///
/// - `NodeId` - Mounted Persona tab content column handle.
fn mount_persona_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    persona_draft: Signal<String>,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let area_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(148.0))
    };
    let persona_area: NodeId = EuvTextarea::new(
        persona_draft,
        SET_FIELD_PERSONA_PLACEHOLDER.to_string(),
        tokens,
    )
    .style(area_style)
    .mount();
    let persona_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_PERSONA_LABEL.to_string()
            error: String::new()
            control: persona_area
            tokens: tokens
        }
    };
    let build_status = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let text: String = persona_draft.get();
        let trimmed_len: usize = text.trim().len();
        let (label, tone): (String, EuvTone) = if trimmed_len == 0 {
            (SET_PERSONA_BADGE_ZERO.to_string(), EuvTone::Success)
        } else {
            (
                format!("{trimmed_len} chars · Custom persona active"),
                EuvTone::Primary,
            )
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: label
                tone: tone
                tokens: cur_tok
            }
        };
        vec![badge]
    };
    let status_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        FlexShrink(0.0)
    };
    let status_host: NodeId = view! {
        row {
            style: status_row_style
            bind_children: build_status
        }
    };
    let caption_style: Style = style! {
        FontSize(12.0)
        TextColor(pal.get_muted_foreground())
    };
    let guidance_node: NodeId = view! {
        text {
            style: caption_style
            { SET_PERSONA_GUIDANCE }
        }
    };
    let st_clear: AgentClientState = state.clone();
    let on_clear = move |_: &UiEvent| {
        let _: bool = persona_draft.set_if_changed(String::new());
        let mut next: UserPreferences = st_clear.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = next.set_custom_system_persona(String::new());
        st_clear.update_preferences(next);
    };
    let clear_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_CLEAR_PERSONA.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_clear
        }
    };
    let actions_row: NodeId = EuvActionRow::new().child(clear_btn).mount();
    let persona_section: NodeId = EuvSection::new(SET_SEC_PERSONA_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_PERSONA_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(status_host)
        .child(persona_field)
        .child(guidance_node)
        .child(actions_row)
        .mount();
    let col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        column {
            style: col_style
            { persona_section }
        }
    }
}

/// Mounts the Peer Interop & Permissions tab preserving Local Host Bridge, Remote Peer Connection, and 5-tier Permission/YOLO controls.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<usize>` - Reactive 5-tier permission mode segmented index signal.
/// - `Signal<bool>` - Reactive YOLO auto-approve bypass switch signal.
///
/// # Returns
///
/// - `NodeId` - Mounted Peer Interop tab content column handle.
fn mount_peer_interop_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    perm_idx: Signal<usize>,
    yolo_checked: Signal<bool>,
) -> NodeId {
    let perm_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                PERM_KEY_ASK.to_string(),
                PERM_KEY_PLAN.to_string(),
                PERM_KEY_ACCEPT_EDITS.to_string(),
                PERM_KEY_AUTO.to_string(),
                PERM_KEY_YOLO.to_string(),
            ]
            selected: perm_idx
            tokens: tokens
        }
    };
    let perm_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_PERM_LABEL.to_string()
            error: String::new()
            control: perm_seg
            tokens: tokens
        }
    };
    let yolo_switch: NodeId = view! {
        EuvSwitch {
            checked: yolo_checked
            label: String::new()
            tokens: tokens
        }
    };
    let yolo_row: NodeId = EuvSettingRow::new(SET_ROW_YOLO_LABEL.to_string(), yolo_switch, tokens)
        .description(SET_ROW_YOLO_DESC)
        .divider(false)
        .style(style! { FlexShrink(0.0) })
        .mount();
    let perm_section: NodeId = EuvSection::new(SET_SEC_PERM_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_PERM_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(perm_field)
        .child(yolo_row)
        .mount();
    let bind_input: NodeId = view! {
        EuvInput {
            value: state.get_host_bind_input()
            placeholder: SET_FIELD_BIND_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let bind_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_BIND_LABEL.to_string()
            error: String::new()
            control: bind_input
            tokens: tokens
        }
    };
    let token_input: NodeId = view! {
        EuvInput {
            value: state.get_peer_token_input()
            placeholder: SET_FIELD_TOKEN_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let token_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_TOKEN_LABEL.to_string()
            error: String::new()
            control: token_input
            tokens: tokens
        }
    };
    let st_start: AgentClientState = state.clone();
    let on_start_host = move |_: &UiEvent| {
        let addr: String = st_start.get_host_bind_input().get_untracked();
        let tok: String = st_start.get_peer_token_input().get_untracked();
        if let Err(err_msg) = st_start.start_local_peer_host(&addr, tok) {
            st_start.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
        }
    };
    let start_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_START_HOST.to_string()
            tokens: tokens
            small()
            on_click: on_start_host
        }
    };
    let st_stop: AgentClientState = state.clone();
    let on_stop_host = move |_: &UiEvent| {
        st_stop.stop_local_peer_host();
    };
    let stop_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_STOP_HOST.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_stop_host
        }
    };
    let host_actions: NodeId = EuvActionRow::new().child(start_btn).child(stop_btn).mount();
    let host_url_sig: Signal<String> = state.get_host_bridge_url();
    let build_host_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let url_text: String = host_url_sig.get();
        let tone: EuvTone = if url_text == STATUS_BRIDGE_STOPPED {
            EuvTone::Neutral
        } else {
            EuvTone::Success
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: url_text
                tone: tone
                tokens: live_tok
            }
        };
        vec![badge]
    };
    let badge_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        FlexShrink(0.0)
    };
    let host_badge_host: NodeId = view! {
        row {
            style: badge_row_style
            bind_children: build_host_badge
        }
    };
    let pair_cell_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
    };
    let pair_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Start
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let host_fields_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { bind_field }
            }
            column {
                style: pair_cell_style
                { token_field }
            }
        }
    };
    let host_section: NodeId = EuvSection::new(SET_SEC_HOST_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_HOST_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(host_badge_host)
        .child(host_fields_row)
        .child(host_actions)
        .mount();
    let endpoint_input: NodeId = view! {
        EuvInput {
            value: state.get_peer_endpoint_input()
            placeholder: SET_FIELD_ENDPOINT_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let endpoint_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_ENDPOINT_LABEL.to_string()
            error: String::new()
            control: endpoint_input
            tokens: tokens
        }
    };
    let st_connect: AgentClientState = state.clone();
    let on_connect = move |_: &UiEvent| {
        let ep: String = st_connect.get_peer_endpoint_input().get_untracked();
        let tok: String = st_connect.get_peer_token_input().get_untracked();
        if let Err(err_msg) = st_connect.connect_remote_peer(&ep, &tok) {
            st_connect.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
        }
    };
    let connect_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_CONNECT.to_string()
            tokens: tokens
            small()
            on_click: on_connect
        }
    };
    let st_sync: AgentClientState = state.clone();
    let on_sync = move |_: &UiEvent| {
        let _: usize = st_sync.poll_remote_events();
    };
    let sync_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_SYNC.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_sync
        }
    };
    let st_disc: AgentClientState = state.clone();
    let on_disconnect = move |_: &UiEvent| {
        st_disc.disconnect_remote_peer();
    };
    let disc_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_DISCONNECT.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_disconnect
        }
    };
    let remote_actions: NodeId = EuvActionRow::new()
        .child(connect_btn)
        .child(sync_btn)
        .child(disc_btn)
        .mount();
    let remote_section: NodeId = EuvSection::new(SET_SEC_REMOTE_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_REMOTE_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(endpoint_field)
        .child(remote_actions)
        .mount();
    let col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        column {
            style: col_style
            { perm_section }
            { host_section }
            { remote_section }
        }
    }
}

/// Mounts the Deep Customization Studio (`Appearance`, `Layout`, `Persona`, `Peer Interop`) backed by persisted `UserPreferences`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted tabbed settings studio body handle.
#[must_use]
pub fn mount_settings_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let init_tele: TelemetryVisibility = init_prefs.get_telemetry();
    let init_mode: ThemeMode = state.get_theme().get_mode().get_untracked();
    let init_perm: PermissionMode = state.get_permission_policy().get_untracked().get_mode();
    let active_tab: Signal<usize> = Signal::new(0);
    let dark_checked: Signal<bool> = Signal::new(init_mode == ThemeMode::Dark);
    let motion_checked: Signal<bool> = Signal::new(init_prefs.get_reduced_motion());
    let density_idx: Signal<usize> = Signal::new(density_to_index(init_prefs.get_density()));
    let radius_idx: Signal<usize> = Signal::new(radius_to_index(init_prefs.get_corner_radius()));
    let font_idx: Signal<usize> = Signal::new(font_scale_to_index(init_prefs.get_font_scale()));
    let lane_idx: Signal<usize> =
        Signal::new(lane_width_to_index(init_prefs.get_reading_lane_width()));
    let sidebar_idx: Signal<usize> =
        Signal::new(sidebar_width_to_index(init_prefs.get_sidebar_width_px()));
    let left_open_checked: Signal<bool> = Signal::new(init_prefs.get_default_left_pane_open());
    let right_open_checked: Signal<bool> = Signal::new(init_prefs.get_default_right_pane_open());
    let tele_elapsed: Signal<bool> = Signal::new(init_tele.get_show_elapsed_time());
    let tele_composer: Signal<bool> = Signal::new(init_tele.get_show_composer_telemetry());
    let tele_msg_tokens: Signal<bool> = Signal::new(init_tele.get_show_message_tokens());
    let tele_skills_badge: Signal<bool> = Signal::new(init_tele.get_show_active_skills_badge());
    let persona_draft: Signal<String> = Signal::new(init_prefs.get_custom_system_persona().clone());
    let perm_idx: Signal<usize> = Signal::new(perm_mode_to_index(init_perm));
    let yolo_checked: Signal<bool> = Signal::new(init_perm.is_yolo());
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let perm_policy_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let st_dark: AgentClientState = state.clone();
    let st_motion: AgentClientState = state.clone();
    let st_density: AgentClientState = state.clone();
    let st_radius: AgentClientState = state.clone();
    let st_font: AgentClientState = state.clone();
    let st_lane: AgentClientState = state.clone();
    let st_sidebar: AgentClientState = state.clone();
    let st_panes: AgentClientState = state.clone();
    let st_tele: AgentClientState = state.clone();
    let st_persona: AgentClientState = state.clone();
    let st_perm: AgentClientState = state.clone();
    let st_yolo: AgentClientState = state.clone();
    let (settings_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let prefs: UserPreferences = prefs_sig.get();
            let tele: TelemetryVisibility = prefs.get_telemetry();
            let _: bool = motion_checked.set_if_changed(prefs.get_reduced_motion());
            let _: bool = density_idx.set_if_changed(density_to_index(prefs.get_density()));
            let _: bool = radius_idx.set_if_changed(radius_to_index(prefs.get_corner_radius()));
            let _: bool = font_idx.set_if_changed(font_scale_to_index(prefs.get_font_scale()));
            let _: bool =
                lane_idx.set_if_changed(lane_width_to_index(prefs.get_reading_lane_width()));
            let _: bool =
                sidebar_idx.set_if_changed(sidebar_width_to_index(prefs.get_sidebar_width_px()));
            let _: bool = left_open_checked.set_if_changed(prefs.get_default_left_pane_open());
            let _: bool = right_open_checked.set_if_changed(prefs.get_default_right_pane_open());
            let _: bool = tele_elapsed.set_if_changed(tele.get_show_elapsed_time());
            let _: bool = tele_composer.set_if_changed(tele.get_show_composer_telemetry());
            let _: bool = tele_msg_tokens.set_if_changed(tele.get_show_message_tokens());
            let _: bool = tele_skills_badge.set_if_changed(tele.get_show_active_skills_badge());
            let _: bool = persona_draft.set_if_changed(prefs.get_custom_system_persona().clone());
        });
        let _: Effect = Effect::new(move || {
            let is_dark: bool = theme_mode_sig.get() == ThemeMode::Dark;
            let _: bool = dark_checked.set_if_changed(is_dark);
        });
        let _: Effect = Effect::new(move || {
            let mode: PermissionMode = perm_policy_sig.get().get_mode();
            let _: bool = perm_idx.set_if_changed(perm_mode_to_index(mode));
            let _: bool = yolo_checked.set_if_changed(mode.is_yolo());
        });
        let _: Effect = Effect::new(move || {
            let want_dark: bool = dark_checked.get();
            let is_dark_now: bool =
                st_dark.get_theme().get_mode().get_untracked() == ThemeMode::Dark;
            if want_dark != is_dark_now {
                st_dark.toggle_theme_mode();
            }
        });
        let _: Effect = Effect::new(move || {
            let want_motion: bool = motion_checked.get();
            let mut next: UserPreferences = st_motion.get_user_preferences().get_untracked();
            if next.get_reduced_motion() != want_motion {
                let _: &mut UserPreferences = next.set_reduced_motion(want_motion);
                st_motion.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired: UiDensity = index_to_density(density_idx.get());
            let mut next: UserPreferences = st_density.get_user_preferences().get_untracked();
            if next.get_density() != desired {
                let _: &mut UserPreferences = next.set_density(desired);
                st_density.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired: CornerRadiusPreset = index_to_radius(radius_idx.get());
            let mut next: UserPreferences = st_radius.get_user_preferences().get_untracked();
            if next.get_corner_radius() != desired {
                let _: &mut UserPreferences = next.set_corner_radius(desired);
                st_radius.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired: FontScalePreset = index_to_font_scale(font_idx.get());
            let mut next: UserPreferences = st_font.get_user_preferences().get_untracked();
            if next.get_font_scale() != desired {
                let _: &mut UserPreferences = next.set_font_scale(desired);
                st_font.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired: ReadingLaneWidth = index_to_lane_width(lane_idx.get());
            let mut next: UserPreferences = st_lane.get_user_preferences().get_untracked();
            if next.get_reading_lane_width() != desired {
                let _: &mut UserPreferences = next.set_reading_lane_width(desired);
                st_lane.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = sidebar_idx.get().min(SET_SIDEBAR_WIDTH_PRESETS.len() - 1);
            let desired_w: f32 = SET_SIDEBAR_WIDTH_PRESETS[idx];
            let mut next: UserPreferences = st_sidebar.get_user_preferences().get_untracked();
            if (next.get_sidebar_width_px() - desired_w).abs() > 0.5 {
                let _: &mut UserPreferences = next.set_sidebar_width_px(desired_w);
                st_sidebar.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let want_left: bool = left_open_checked.get();
            let want_right: bool = right_open_checked.get();
            let mut next: UserPreferences = st_panes.get_user_preferences().get_untracked();
            if next.get_default_left_pane_open() != want_left
                || next.get_default_right_pane_open() != want_right
            {
                let _: &mut UserPreferences = next.set_default_left_pane_open(want_left);
                let _: &mut UserPreferences = next.set_default_right_pane_open(want_right);
                st_panes.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired_tele: TelemetryVisibility = TelemetryVisibility::new(
                tele_composer.get(),
                tele_msg_tokens.get(),
                tele_elapsed.get(),
                tele_skills_badge.get(),
            );
            let mut next: UserPreferences = st_tele.get_user_preferences().get_untracked();
            if next.get_telemetry() != desired_tele {
                let _: &mut UserPreferences = next.set_telemetry(desired_tele);
                st_tele.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired_persona: String = persona_draft.get();
            let mut next: UserPreferences = st_persona.get_user_preferences().get_untracked();
            if next.get_custom_system_persona().as_str() != desired_persona.as_str() {
                let _: &mut UserPreferences = next.set_custom_system_persona(desired_persona);
                st_persona.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let desired_mode: PermissionMode = index_to_perm_mode(perm_idx.get());
            let cur_mode: PermissionMode =
                st_perm.get_permission_policy().get_untracked().get_mode();
            if cur_mode != desired_mode {
                st_perm.set_permission_mode(desired_mode);
            }
        });
        Effect::new(move || {
            let want_yolo: bool = yolo_checked.get();
            let is_yolo_now: bool = st_yolo
                .get_permission_policy()
                .get_untracked()
                .get_mode()
                .is_yolo();
            if want_yolo != is_yolo_now {
                st_yolo.toggle_yolo(Some(want_yolo));
            }
        })
    });
    let tab_bar: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_TAB_APPEARANCE.to_string(),
                SET_TAB_LAYOUT.to_string(),
                SET_TAB_PERSONA.to_string(),
                SET_TAB_PEER.to_string(),
            ]
            selected: active_tab
            tokens: tokens
        }
    };
    let st_tabs: AgentClientState = state.clone();
    let build_tab_body = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let tab: usize = active_tab.get();
        let content: NodeId = match tab {
            1 => mount_layout_tab(
                &st_tabs,
                cur_tok,
                (lane_idx, sidebar_idx),
                (left_open_checked, right_open_checked),
                (
                    tele_elapsed,
                    tele_composer,
                    tele_msg_tokens,
                    tele_skills_badge,
                ),
            ),
            2 => mount_persona_tab(&st_tabs, cur_tok, persona_draft),
            3 => mount_peer_interop_tab(&st_tabs, cur_tok, perm_idx, yolo_checked),
            _ => mount_appearance_tab(
                &st_tabs,
                cur_tok,
                (dark_checked, motion_checked),
                (density_idx, radius_idx, font_idx),
            ),
        };
        vec![content]
    };
    let tab_bar_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let tab_content_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let body_node: NodeId = view! {
        column {
            style: body_style
            column {
                style: tab_bar_wrap_style
                { tab_bar }
            }
            column {
                style: tab_content_style
                bind_children: build_tab_body
            }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(body_node, settings_scope);
        },
        (),
    );
    body_node
}

/// Alias mounting the Deep Customization Studio panel for inline or modal settings surfaces.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted tabbed settings studio handle.
#[must_use]
pub fn mount_settings_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    mount_settings_modal_body(state, tokens)
}
