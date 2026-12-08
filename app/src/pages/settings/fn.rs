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

/// Finds the closest auto-compact threshold preset index (`0..=4`) for `pct`.
///
/// # Arguments
///
/// - `u8` - Configured auto-compact occupancy threshold percentage (`30..=95`).
///
/// # Returns
///
/// - `usize` - Closest index into [`SET_COMPACT_THRESHOLD_PRESETS`].
fn compact_threshold_to_index(pct: u8) -> usize {
    let mut best_idx: usize = 2;
    let mut best_dist: u8 = u8::MAX;
    for (idx, preset) in SET_COMPACT_THRESHOLD_PRESETS.iter().enumerate() {
        let dist: u8 = pct.abs_diff(*preset);
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx;
        }
    }
    best_idx
}

/// Finds the closest keep-recent-turns preset index (`0..=3`) for `turns`.
///
/// # Arguments
///
/// - `usize` - Configured number of recent turns retained verbatim.
///
/// # Returns
///
/// - `usize` - Closest index into [`SET_COMPACT_KEEP_PRESETS`].
fn compact_keep_to_index(turns: usize) -> usize {
    let mut best_idx: usize = 1;
    let mut best_dist: usize = usize::MAX;
    for (idx, preset) in SET_COMPACT_KEEP_PRESETS.iter().enumerate() {
        let dist: usize = turns.abs_diff(*preset);
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx;
        }
    }
    best_idx
}

/// Formats a token window capacity into a compact human-readable label (`128K`, `1.0M`).
///
/// # Arguments
///
/// - `u64` - Context window token count.
///
/// # Returns
///
/// - `String` - Formatted compact capacity string.
fn format_window_tokens(window_tokens: u64) -> String {
    if window_tokens >= 1_000_000 {
        let millions: f64 = (window_tokens as f64) / 1_000_000.0;
        format!("{millions:.1}M")
    } else if window_tokens >= 1_000 {
        let thousands: u64 = window_tokens / 1_000;
        format!("{thousands}K")
    } else {
        format!("{window_tokens}")
    }
}

/// Maps a [`PermissionMode`] to its 3-tier Approval Policy segmented index (`0 = Ask`, `1 = Auto`, `2 = YOLO`), returning `None` for orthogonal `PlanReadOnly`.
///
/// # Arguments
///
/// - `PermissionMode` - Active execution permission mode.
///
/// # Returns
///
/// - `Option<usize>` - Approval tier index, or `None` when read-only planning posture is active.
fn approval_tier_to_index(mode: PermissionMode) -> Option<usize> {
    match mode {
        PermissionMode::AskAlways => Some(0),
        PermissionMode::AutoSafe | PermissionMode::AcceptEdits => Some(1),
        PermissionMode::Yolo => Some(2),
        PermissionMode::PlanReadOnly => None,
    }
}

/// Maps a 3-tier Approval Policy segmented index (`0..=2`) back to [`PermissionMode`].
///
/// # Arguments
///
/// - `usize` - Segmented control index (`0 = Ask`, `1 = Auto`, `2 = YOLO`).
///
/// # Returns
///
/// - `PermissionMode` - Resolved approval policy mode.
fn index_to_approval_mode(idx: usize) -> PermissionMode {
    match idx {
        0 => PermissionMode::AskAlways,
        2 => PermissionMode::Yolo,
        _ => PermissionMode::AutoSafe,
    }
}

/// Resolves the concise guidance caption for the active approval tier or read-only Plan Mode posture.
///
/// # Arguments
///
/// - `usize` - Selected 3-tier approval index (`0..=2`).
/// - `bool` - `true` when orthogonal read-only Plan Mode is active.
///
/// # Returns
///
/// - `&'static str` - Human-readable guidance line.
fn approval_policy_hint(idx: usize, is_plan_mode: bool) -> &'static str {
    if is_plan_mode {
        return SET_APPROVAL_HINT_PLAN;
    }
    match idx {
        0 => SET_APPROVAL_HINT_ASK,
        2 => SET_APPROVAL_HINT_YOLO,
        _ => SET_APPROVAL_HINT_AUTO,
    }
}

/// Mounts a compact [`EuvSwitch`] paired with [`EuvSettingRow`] inside Settings tabs.
///
/// # Arguments
///
/// - `&str` - Setting row label text.
/// - `Signal<bool>` - Bound boolean switch signal.
/// - `bool` - Whether to display the bottom hairline divider.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted setting switch row handle.
#[must_use]
fn mount_setting_switch_row(
    label: &str,
    checked: Signal<bool>,
    divider: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let switch_node: NodeId = view! {
        EuvSwitch {
            checked: checked
            label: String::new()
            tokens: tokens
        }
    };
    EuvSettingRow::new(label.to_string(), switch_node, tokens)
        .divider(divider)
        .style(style! { FlexShrink(0.0) })
        .mount()
}

/// Mounts a labeled [`EuvSegmented`] selector wrapped in [`EuvField`].
///
/// # Arguments
///
/// - `&str` - Field heading label.
/// - `&[&str]` - Static option labels rendered in the segmented bar.
/// - `Signal<usize>` - Bound selected option index signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted segmented field handle.
#[must_use]
fn mount_segmented_field(
    label: &str,
    options: &[&str],
    selected: Signal<usize>,
    tokens: ThemeTokens,
) -> NodeId {
    let opts: Vec<String> = options.iter().map(|s: &&str| (*s).to_string()).collect();
    let seg_node: NodeId = view! {
        EuvSegmented {
            options: opts
            selected: selected
            tokens: tokens
        }
    };
    view! {
        EuvField {
            label: label.to_string()
            error: String::new()
            control: seg_node
            tokens: tokens
        }
    }
}

/// Mounts the direct native Workspace Directory switcher section showing the active path inline with a single `Switch` button launching the OS directory picker.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted workspace switcher section handle.
#[must_use]
fn mount_workspace_switcher_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let ws_path_sig: Signal<String> = state.get_workspace_path();
    let build_ws_path = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let active_ws: String = ws_path_sig.get();
        let folder_name: String = Path::new(&active_ws)
            .file_name()
            .and_then(|s: &OsStr| s.to_str())
            .filter(|s: &&str| !s.is_empty())
            .map(|s: &str| s.to_string())
            .unwrap_or_else(|| active_ws.clone());
        let title_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(12.5)
            FontWeight::SemiBold
            TextColor(lp.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
        };
        let path_style: Style = style! {
            Width(Length::Percent(100.0))
            FontFamily::Monospace
            FontSize(11.0)
            TextColor(lp.get_muted_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
        };
        let col_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FlexDirection::Column
            Gap(2.0)
        };
        let node: NodeId = view! {
            column {
                style: col_style
                text {
                    style: title_style
                    { folder_name }
                }
                text {
                    style: path_style
                    { active_ws }
                }
            }
        };
        vec![node]
    };
    let path_host_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
    };
    let path_host: NodeId = view! {
        column {
            style: path_host_style
            bind_children: build_ws_path
        }
    };
    let st_switch: AgentClientState = state.clone();
    let on_switch = move |_: &UiEvent| {
        st_switch.pick_workspace_directory_native();
    };
    let switch_btn_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(SET_ICON_BTN_PX))
        FlexShrink(0.0)
    };
    let switch_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_WS_SWITCH.to_string()
            tokens: tokens
            small()
            style: switch_btn_style
            on_click: on_switch
        }
    };
    let row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let ws_row: NodeId = view! {
        row {
            style: row_style
            a11y_label: SET_WS_SWITCH_A11Y.to_string()
            { path_host }
            { switch_btn }
        }
    };
    let loc: AppLocale = state.active_locale_untracked();
    EuvSection::new(t(loc, I18N_KEY_SET_SEC_WORKSPACE).to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(ws_row)
        .mount()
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
        FlexBasis(Length::Px(112.0))
        MinWidth(Length::Px(104.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::new(7.0, 9.0, 7.0, 9.0))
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

/// Mounts a compact square icon toggle button (used for Light/Dark `Sun`/`Moon` mode switching) with active accent border and hover-invariant foreground.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon to render.
/// - `&str` - Accessible button label.
/// - `bool` - Whether this option is currently active.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler.
///
/// # Returns
///
/// - `NodeId` - Mounted icon toggle button handle.
#[must_use]
fn mount_settings_icon_toggle_btn<F>(
    glyph: AppIconGlyph,
    a11y_label: &str,
    active: bool,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let idle_bg: Color = if active {
        pal.get_accent()
    } else {
        COLOR_TRANSPARENT
    };
    let hover_bg: Color = pal.get_accent();
    let border_col: Color = if active {
        pal.get_primary()
    } else {
        pal.get_border()
    };
    let icon_side: f32 = (SET_ICON_BTN_PX - 12.0).max(12.0);
    let btn_style: Style = style! {
        Width(Length::Px(SET_ICON_BTN_PX))
        Height(Length::Px(SET_ICON_BTN_PX))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Radius(geo.get_radius_md())
        Background(idle_bg)
        Border::new(geo.get_border_width(), border_col)
        CursorIcon::Pointer
        FlexShrink(0.0)
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(geo.get_radius_md())
    }
    .get_paint();
    let icon_style: Style = style! {
        Width(Length::Px(icon_side))
        Height(Length::Px(icon_side))
        PointerEvents::None
    };
    let paint_glyph = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
        let fg: Color = if active {
            lp.get_foreground()
        } else {
            lp.get_muted_foreground()
        };
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    let label_str: String = a11y_label.to_string();
    let mut icon_node: NodeId = NodeId::default();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: label_str
            on_click: on_click
            canvas {
                node_ref: icon_node
                style: icon_style
                painter: paint_glyph
            }
        }
    };
    let ctx: Context = current_context();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (toggle_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let next_idle: Color = if active {
                lp.get_accent()
            } else {
                COLOR_TRANSPARENT
            };
            let next_border: Color = if active {
                lp.get_primary()
            } else {
                lp.get_border()
            };
            let next_hover: PaintStyle = style! {
                Background(lp.get_accent())
                Border::new(lg.get_border_width(), next_border)
                Radius(lg.get_radius_md())
            }
            .get_paint();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        tree.mark_dirty(btn, DIRTY_PAINT);
                    }
                    tree.mark_dirty(icon_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
            mark_theme_owned(tree, &[btn]);
            tree.attach_scope(btn, toggle_scope);
        },
        (),
    );
    btn
}

/// Mounts the interactive Interface Language picker card (`System Default` plus all 11 supported languages in native script).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted language selection section handle.
#[must_use]
fn mount_language_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let init_loc: AppLocale = state.active_locale_untracked();
    let st_lang: AgentClientState = state.clone();
    let build_lang_body = move || -> Vec<NodeId> {
        let selected_pref: AppLocale = prefs_sig.get().get_ui_locale();
        let active_loc: AppLocale = locale_sig.get();
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let lg: ThemeGeometry = cur_tok.get_geometry();
        let pill_radius: f32 = lg.get_radius_sm();
        let border_w: f32 = lg.get_border_width();
        let active_prefix: &str = t(active_loc, I18N_KEY_LOCALE_ACTIVE_PREFIX);
        let active_native: &str = locale_native_label(active_loc);
        let status_text: String = format!("{active_prefix} {active_native}");
        let status_style: Style = style! {
            FontSize(11.5)
            TextColor(lp.get_muted_foreground())
            FlexShrink(0.0)
        };
        let status_node: NodeId = view! {
            text {
                style: status_style
                { status_text }
            }
        };
        let mut pills: Vec<NodeId> = Vec::with_capacity(AppLocale::all_picker().len());
        let ctx_p: Context = current_context();
        for option_ref in AppLocale::all_picker() {
            let option: AppLocale = *option_ref;
            let is_selected: bool = option == selected_pref;
            let label_text: String = locale_picker_option_label(option, active_loc);
            let pill_bg: Color = if is_selected {
                lp.get_primary()
            } else {
                lp.get_secondary()
            };
            let pill_fg: Color = if is_selected {
                lp.readable_foreground_with(lp.get_primary_foreground(), pill_bg)
            } else {
                lp.readable_foreground_with(lp.get_foreground(), pill_bg)
            };
            let pill_border_col: Color = if is_selected {
                lp.get_primary()
            } else {
                lp.get_border()
            };
            let hover_bg: Color = if is_selected {
                lp.get_primary()
            } else {
                lp.get_accent()
            };
            let pill_style: Style = style! {
                Width(Length::FitContent)
                Height(Length::Px(SET_LOCALE_PILL_H_PX))
                FlexDirection::Row
                AlignItems::Center
                JustifyContent::Center
                Padding(Edges::new(0.0, SET_LOCALE_PILL_PAD_X_PX, 0.0, SET_LOCALE_PILL_PAD_X_PX))
                Background(pill_bg)
                Border::new(border_w, pill_border_col)
                Radius(pill_radius)
                FlexShrink(0.0)
                CursorIcon::Pointer
            };
            let lbl_style: Style = style! {
                FontSize(SET_LOCALE_PILL_FONT_PX)
                FontWeight::Medium
                TextColor(pill_fg)
                FlexShrink(0.0)
                PointerEvents::None
            };
            let st_click: AgentClientState = st_lang.clone();
            let on_pick = move |_: &UiEvent| {
                st_click.set_ui_locale(option);
            };
            let a11y_lbl: String = label_text.clone();
            let pill_node: NodeId = view! {
                row {
                    style: pill_style
                    role: A11yRole::Button
                    a11y_label: a11y_lbl
                    on_click: on_pick
                    text {
                        style: lbl_style
                        { label_text }
                    }
                }
            };
            let hover_paint: PaintStyle = style! {
                Background(hover_bg)
                Border::new(border_w, pill_border_col)
                Radius(pill_radius)
            }
            .get_paint();
            ctx_p.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(pill_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                    }
                },
                (),
            );
            pills.push(pill_node);
        }
        let pills_wrap_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            Gap(SPACE_XS)
            FlexShrink(0.0)
        };
        let mut pills_row: NodeId = NodeId::default();
        let pills_host: NodeId = view! {
            row {
                node_ref: pills_row
                style: pills_wrap_style
            }
        };
        ctx_p.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_children(pills_row, &pills);
            },
            (),
        );
        vec![status_node, pills_host]
    };
    let lang_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let lang_body: NodeId = view! {
        column {
            style: lang_col_style
            bind_children: build_lang_body
        }
    };
    EuvSection::new(
        t(init_loc, I18N_KEY_LOCALE_SECTION_TITLE).to_string(),
        tokens,
    )
    .style(style! { FlexShrink(0.0) })
    .child(lang_body)
    .mount()
}

/// Mounts the Appearance customization tab with Interface Language selector, Light/Dark mode, 17-Scheme live preview grid, density, corner radius, and font scale controls.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `(Signal<bool>, Signal<bool>, Signal<bool>)` - Tuple of `(dark_checked, motion_checked, auto_hide_checked)` switches.
/// - `(Signal<usize>, Signal<usize>, Signal<usize>)` - Tuple of `(density_idx, radius_idx, font_idx)` selectors.
///
/// # Returns
///
/// - `NodeId` - Mounted Appearance tab content column handle.
fn mount_appearance_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    toggles: (Signal<bool>, Signal<bool>, Signal<bool>),
    controls: (Signal<usize>, Signal<usize>, Signal<usize>),
) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let language_section: NodeId = mount_language_section(state, tokens);
    let (dark_checked, motion_checked, auto_hide_checked): (
        Signal<bool>,
        Signal<bool>,
        Signal<bool>,
    ) = toggles;
    let (density_idx, radius_idx, font_idx): (Signal<usize>, Signal<usize>, Signal<usize>) =
        controls;
    let build_mode_icons = move || -> Vec<NodeId> {
        let is_dark: bool = dark_checked.get();
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
        let light_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Sun,
            SET_MODE_LIGHT_A11Y,
            !is_dark,
            cur_tok,
            move |_: &UiEvent| {
                let _: bool = dark_checked.set_if_changed(false);
            },
        );
        let dark_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Moon,
            SET_MODE_DARK_A11Y,
            is_dark,
            cur_tok,
            move |_: &UiEvent| {
                let _: bool = dark_checked.set_if_changed(true);
            },
        );
        vec![light_btn, dark_btn]
    };
    let mode_icons_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(6.0)
        FlexShrink(0.0)
    };
    let mode_icons_host: NodeId = view! {
        row {
            style: mode_icons_style
            bind_children: build_mode_icons
        }
    };
    let dark_row: NodeId = EuvSettingRow::new(
        t(loc, I18N_KEY_SET_ROW_DARK).to_string(),
        mode_icons_host,
        tokens,
    )
    .style(style! { FlexShrink(0.0) })
    .mount();
    let motion_row: NodeId = mount_setting_switch_row(
        t(loc, I18N_KEY_SET_ROW_MOTION),
        motion_checked,
        false,
        tokens,
    );
    let auto_hide_row: NodeId = mount_setting_switch_row(
        t(loc, I18N_KEY_SET_ROW_AUTO_HIDE_CHROME),
        auto_hide_checked,
        false,
        tokens,
    );
    let mode_section: NodeId = EuvSection::new(t(loc, I18N_KEY_SET_SEC_THEME).to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(dark_row)
        .child(motion_row)
        .child(auto_hide_row)
        .mount();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let st_grid: AgentClientState = state.clone();
    let build_swatch_grid = move || -> Vec<NodeId> {
        let cur_mode: ThemeMode = mode_sig.get();
        let active_scheme: DesignScheme = scheme_sig.get();
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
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
    let schemes_section: NodeId =
        EuvSection::new(t(loc, I18N_KEY_SET_SEC_SCHEMES).to_string(), tokens)
            .style(style! { FlexShrink(0.0) })
            .child(swatch_grid)
            .mount();
    let density_field: NodeId = mount_segmented_field(
        t(loc, I18N_KEY_SET_FIELD_DENSITY),
        &[
            t(loc, I18N_KEY_SET_OPT_COMPACT),
            t(loc, I18N_KEY_SET_OPT_COMFORTABLE),
            t(loc, I18N_KEY_SET_OPT_SPACIOUS),
        ],
        density_idx,
        tokens,
    );
    let radius_field: NodeId = mount_segmented_field(
        t(loc, I18N_KEY_SET_FIELD_RADIUS),
        &[
            t(loc, I18N_KEY_SET_OPT_SHARP),
            t(loc, I18N_KEY_SET_OPT_BALANCED),
            t(loc, I18N_KEY_SET_OPT_ROUNDED),
        ],
        radius_idx,
        tokens,
    );
    let font_field: NodeId = mount_segmented_field(
        t(loc, I18N_KEY_SET_FIELD_FONT),
        &[SET_OPT_FONT_90, SET_OPT_FONT_100, SET_OPT_FONT_110],
        font_idx,
        tokens,
    );
    let geometry_section: NodeId =
        EuvSection::new(t(loc, I18N_KEY_SET_SEC_GEOMETRY).to_string(), tokens)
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
            { language_section }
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
    let workspace_section: NodeId = mount_workspace_switcher_section(state, tokens);
    let lane_field: NodeId = mount_segmented_field(
        SET_FIELD_LANE_LABEL,
        &[
            SET_OPT_LANE_COMPACT,
            SET_OPT_LANE_STANDARD,
            SET_OPT_LANE_WIDE,
            SET_OPT_LANE_FULL,
        ],
        lane_idx,
        tokens,
    );
    let sidebar_field: NodeId = mount_segmented_field(
        SET_FIELD_SIDEBAR_LABEL,
        &[
            SET_OPT_SIDEBAR_220,
            SET_OPT_SIDEBAR_252,
            SET_OPT_SIDEBAR_292,
            SET_OPT_SIDEBAR_332,
        ],
        sidebar_idx,
        tokens,
    );
    let left_row: NodeId =
        mount_setting_switch_row(SET_ROW_LEFT_PANE_LABEL, left_open_checked, true, tokens);
    let right_row: NodeId =
        mount_setting_switch_row(SET_ROW_RIGHT_PANE_LABEL, right_open_checked, false, tokens);
    let layout_section: NodeId = EuvSection::new(SET_SEC_LAYOUT_TITLE.to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(lane_field)
        .child(sidebar_field)
        .child(left_row)
        .child(right_row)
        .mount();
    let elapsed_row: NodeId =
        mount_setting_switch_row(SET_ROW_TELE_ELAPSED_LABEL, tele_elapsed, true, tokens);
    let comp_row: NodeId =
        mount_setting_switch_row(SET_ROW_TELE_COMPOSER_LABEL, tele_composer, true, tokens);
    let msg_row: NodeId =
        mount_setting_switch_row(SET_ROW_TELE_MSG_LABEL, tele_msg_tokens, true, tokens);
    let skills_row: NodeId =
        mount_setting_switch_row(SET_ROW_TELE_SKILLS_LABEL, tele_skills_badge, true, tokens);
    let st_reset: AgentClientState = state.clone();
    let on_reset = move |_: &UiEvent| {
        st_reset.reset_preferences();
    };
    let reset_icon_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        SET_BTN_RESET_DEFAULTS,
        SET_ICON_BTN_PX,
        tokens,
        on_reset,
    );
    let reset_row: NodeId =
        EuvSettingRow::new(SET_ROW_RESET_LABEL.to_string(), reset_icon_btn, tokens)
            .divider(false)
            .style(style! { FlexShrink(0.0) })
            .mount();
    let tele_section: NodeId = EuvSection::new(SET_SEC_TELEMETRY_TITLE.to_string(), tokens)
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
            { workspace_section }
            { layout_section }
            { tele_section }
        }
    }
}

/// Mounts the Context & Persona tab combining Automatic Context Compression thresholds with the optional `custom_system_persona` editor (strictly empty by default).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<String>` - Reactive persona editor text signal.
/// - `Signal<bool>` - Reactive auto-compact enabled switch signal.
/// - `(Signal<usize>, Signal<usize>)` - `(compact_threshold_idx, compact_keep_idx)` preset selector signals.
///
/// # Returns
///
/// - `NodeId` - Mounted Context & Persona tab content column handle.
fn mount_persona_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    persona_draft: Signal<String>,
    auto_compact_checked: Signal<bool>,
    compact_presets: (Signal<usize>, Signal<usize>),
) -> NodeId {
    let (compact_threshold_idx, compact_keep_idx): (Signal<usize>, Signal<usize>) = compact_presets;
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let msgs_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let tele_sig: Signal<String> = state.get_composer_telemetry();
    let model_store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let st_ctx_badge: AgentClientState = state.clone();
    let build_ctx_status = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
        let prefs: UserPreferences = prefs_sig.get();
        let _msg_len: usize = msgs_sig.get().len();
        let _tele: String = tele_sig.get();
        let _store: ModelConfigStore = model_store_sig.get();
        let pct: u8 = st_ctx_badge.context_occupancy_pct();
        let thresh: u8 = prefs.get_auto_compact_threshold_pct();
        let win_str: String = format_window_tokens(st_ctx_badge.active_context_window_tokens());
        let tone: EuvTone = if pct >= thresh {
            EuvTone::Warning
        } else {
            EuvTone::Neutral
        };
        let label: String = format!("Context {pct}% · Threshold {thresh}% · Window {win_str}");
        let badge: NodeId = view! {
            EuvBadge {
                label: label
                tone: tone
                tokens: cur_tok
            }
        };
        vec![badge]
    };
    let ctx_status_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        FlexShrink(0.0)
    };
    let ctx_status_host: NodeId = view! {
        row {
            style: ctx_status_row_style
            bind_children: build_ctx_status
        }
    };
    let auto_compact_row: NodeId = mount_setting_switch_row(
        SET_ROW_AUTO_COMPACT_LABEL,
        auto_compact_checked,
        false,
        tokens,
    );
    let thresh_field: NodeId = mount_segmented_field(
        SET_FIELD_COMPACT_THRESHOLD_LABEL,
        &[
            SET_OPT_THRESHOLD_50,
            SET_OPT_THRESHOLD_65,
            SET_OPT_THRESHOLD_75,
            SET_OPT_THRESHOLD_85,
            SET_OPT_THRESHOLD_90,
        ],
        compact_threshold_idx,
        tokens,
    );
    let keep_field: NodeId = mount_segmented_field(
        SET_FIELD_COMPACT_KEEP_LABEL,
        &[
            SET_OPT_KEEP_4,
            SET_OPT_KEEP_8,
            SET_OPT_KEEP_12,
            SET_OPT_KEEP_20,
        ],
        compact_keep_idx,
        tokens,
    );
    let st_compact_now: AgentClientState = state.clone();
    let on_compact_now = move |_: &UiEvent| {
        let _: bool = st_compact_now.compact_active_conversation(SET_COMPACT_TRIGGER_MANUAL);
    };
    let compact_now_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Replay,
        SET_BTN_COMPACT_NOW,
        SET_ICON_BTN_PX,
        tokens,
        on_compact_now,
    );
    let compact_section: NodeId = EuvSection::new(SET_SEC_COMPACT_TITLE.to_string(), tokens)
        .trailing_action(compact_now_btn)
        .style(style! { FlexShrink(0.0) })
        .child(ctx_status_host)
        .child(auto_compact_row)
        .child(thresh_field)
        .child(keep_field)
        .mount();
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
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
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
    let st_clear: AgentClientState = state.clone();
    let on_clear = move |_: &UiEvent| {
        let _: bool = persona_draft.set_if_changed(String::new());
        let mut next: UserPreferences = st_clear.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = next.set_custom_system_persona(String::new());
        st_clear.update_preferences(next);
    };
    let clear_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Trash,
        SET_BTN_CLEAR_PERSONA,
        SET_ICON_BTN_PX,
        tokens,
        on_clear,
    );
    let persona_section: NodeId = EuvSection::new(SET_SEC_PERSONA_TITLE.to_string(), tokens)
        .trailing_action(clear_btn)
        .style(style! { FlexShrink(0.0) })
        .child(status_host)
        .child(persona_field)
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
            { compact_section }
            { persona_section }
        }
    }
}

/// Mounts a read-only storage path card row displaying the live reactive path, security badge, and copy action.
///
/// # Arguments
///
/// - `&str` - Human-readable storage item label.
/// - `Signal<String>` - Reactive filesystem path text signal.
/// - `&str` - Security posture badge text.
/// - `EuvTone` - Badge semantic tone.
/// - `&AgentClientState` - Shared client state for clipboard logging.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted storage path row handle.
fn mount_storage_path_row(
    label: &str,
    path_sig: Signal<String>,
    badge_text: &str,
    badge_tone: EuvTone,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let label_style: Style = style! {
        FontSize(12.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        FlexShrink(0.0)
    };
    let badge_node: NodeId = view! {
        EuvBadge {
            label: badge_text.to_string()
            tone: badge_tone
            tokens: tokens
        }
    };
    let st_copy: AgentClientState = state.clone();
    let on_copy = move |_: &UiEvent| {
        let current_path: String = path_sig.get_untracked();
        let _: bool = current_context().copy_to_clipboard(current_path.as_str());
        st_copy.push_log(
            LogLevel::Info,
            SET_LOG_SRC_SETTINGS,
            SET_LOG_PATH_COPIED.to_string(),
        );
    };
    let copy_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Files,
        SET_BTN_COPY_PATH,
        SET_ICON_BTN_PX,
        tokens,
        on_copy,
    );
    let build_path_text = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_pal: ThemePalette = live_tok.get_palette();
        let current_path: String = path_sig.get();
        let path_style: Style = style! {
            FontFamily::Monospace
            FontSize(11.5)
            TextColor(live_pal.get_muted_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
            TextSelectMode::SelectAndCopy
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let txt: NodeId = view! {
            text {
                style: path_style
                { current_path }
            }
        };
        vec![txt]
    };
    let path_host_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        Overflow::Hidden
    };
    let head_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
    };
    let path_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(Edges::all(SPACE_SM))
        Background(pal.get_muted())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        FlexShrink(0.0)
    };
    let label_owned: String = label.to_string();
    view! {
        column {
            style: card_style
            row {
                style: head_style
                text {
                    style: label_style
                    { label_owned }
                }
                { badge_node }
            }
            row {
                style: path_row_style
                row {
                    style: path_host_style
                    bind_children: build_path_text
                }
                { copy_btn }
            }
        }
    }
}

/// Mounts the reactive "Persistent Storage & Reinstall Survival" card displaying active data path, uninstall survival status, and one-tap Android storage access grant when sandboxed.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive persistent storage survival card handle.
fn mount_persistent_storage_card(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let home_sig: Signal<String> = state.get_persistent_home_path();
    let survives_sig: Signal<bool> = state.get_persistent_storage_survives_uninstall();
    let note_sig: Signal<String> = state.get_persistent_storage_status_note();
    let st_card: AgentClientState = state.clone();
    let build_card = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let pal: ThemePalette = live_tok.get_palette();
        let geo: ThemeGeometry = live_tok.get_geometry();
        let active_dir: String = home_sig.get();
        let survives: bool = survives_sig.get();
        let note_text: String = note_sig.get();
        let badge_label: &str = if survives {
            SET_BADGE_SURVIVES_UNINSTALL
        } else {
            SET_BADGE_APP_SANDBOX
        };
        let badge_tone: EuvTone = if survives {
            EuvTone::Success
        } else {
            EuvTone::Warning
        };
        let label_style: Style = style! {
            FontSize(12.5)
            FontWeight::SemiBold
            TextColor(pal.get_foreground())
            FlexShrink(0.0)
        };
        let path_style: Style = style! {
            FontFamily::Monospace
            FontSize(11.5)
            TextColor(pal.get_muted_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
            TextSelectMode::SelectAndCopy
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let note_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(11.5)
            TextColor(pal.get_muted_foreground())
            LineHeight(1.4)
        };
        let badge_node: NodeId = view! {
            EuvBadge {
                label: badge_label.to_string()
                tone: badge_tone
                tokens: live_tok
            }
        };
        let copy_path: String = active_dir.clone();
        let st_copy: AgentClientState = st_card.clone();
        let on_copy = move |_: &UiEvent| {
            let _: bool = current_context().copy_to_clipboard(copy_path.as_str());
            st_copy.push_log(
                LogLevel::Info,
                SET_LOG_SRC_SETTINGS,
                SET_LOG_PATH_COPIED.to_string(),
            );
        };
        let copy_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Files,
            SET_BTN_COPY_PATH,
            SET_ICON_BTN_PX,
            live_tok,
            on_copy,
        );
        let head_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(SPACE_XS)
        };
        let path_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(SPACE_SM)
        };
        let card_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(SPACE_XS)
            Padding(Edges::all(SPACE_SM))
            Background(pal.get_muted())
            Border::new(geo.get_border_width(), pal.get_border())
            Radius(geo.get_radius_md())
            FlexShrink(0.0)
        };
        let mut action_nodes: Vec<NodeId> = Vec::new();
        let show_grant: bool = !survives
            && (cfg!(target_os = "android")
                || st_card.active_device_platform() == DevicePlatform::Android);
        if show_grant {
            let st_grant: AgentClientState = st_card.clone();
            let on_grant = move |_: &UiEvent| {
                st_grant.request_persistent_storage_access_native();
            };
            let grant_btn: NodeId = mount_a2a_pill_btn(
                SET_BTN_GRANT_STORAGE.to_string(),
                SET_A11Y_GRANT_STORAGE.to_string(),
                EuvTone::Primary,
                SET_A2A_FORM_BTN_H,
                live_tok,
                on_grant,
            );
            let grant_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                FlexWrap::Wrap
                AlignItems::Center
                Gap(SPACE_XS)
            };
            action_nodes.push(view! {
                row {
                    style: grant_row_style
                    { grant_btn }
                }
            });
        }
        let card: NodeId = view! {
            column {
                style: card_style
                row {
                    style: head_style
                    text {
                        style: label_style
                        { SET_ROW_PERSISTENT_HOME_LABEL.to_string() }
                    }
                    { badge_node }
                }
                row {
                    style: path_row_style
                    text {
                        style: path_style
                        { active_dir }
                    }
                    { copy_btn }
                }
                text {
                    style: note_style
                    { note_text }
                }
            }
        };
        if !action_nodes.is_empty() {
            current_context().get_scene().with_write(
                |tree: &mut SceneTree| {
                    for btn_row in action_nodes.into_iter() {
                        tree.append_child(card, btn_row);
                    }
                },
                (),
            );
        }
        vec![card]
    };
    let host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    view! {
        column {
            style: host_style
            bind_children: build_card
        }
    }
}

/// Mounts a uniform `RADIUS_PILL` action button for A2A controls with identical idle/hover geometry, even flex-fill distribution, and live theme reactivity across all 34 themes.
///
/// # Arguments
///
/// - `String` - Button display label.
/// - `String` - Accessible button label.
/// - `EuvTone` - Semantic button tone (`Primary`, `Destructive`, or `Neutral`).
/// - `f32` - Button height in logical pixels (`32.0` for form bars, `28.0` for card action bars).
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click callback closure.
///
/// # Returns
///
/// - `NodeId` - Mounted pill button handle.
#[must_use]
fn mount_a2a_pill_btn<F>(
    label: String,
    a11y_label: String,
    tone: EuvTone,
    height_px: f32,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) = match tone {
        EuvTone::Primary => {
            let bg: Color = pal.get_primary();
            let text_col: Color = pal.readable_foreground_with(pal.get_primary_foreground(), bg);
            let hov: Color = blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Destructive => {
            let bg: Color = pal.get_destructive();
            let text_col: Color =
                pal.readable_foreground_with(pal.get_destructive_foreground(), bg);
            let hov: Color = blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Neutral | EuvTone::Success | EuvTone::Warning => (
            pal.get_muted(),
            pal.get_accent(),
            pal.get_foreground(),
            pal.get_border(),
        ),
    };
    let lbl_style: Style = style! {
        FontSize(SET_A2A_PILL_FONT_PX)
        FontWeight::Medium
        TextColor(fg)
        Overflow::Hidden
        TextOverflow::Ellipsis
        PointerEvents::None
    };
    let btn_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        FlexBasis(Length::Px(0.0))
        MinWidth(Length::Px(0.0))
        Height(Length::Px(height_px))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Padding(Edges::new(0.0, SET_A2A_PILL_PAD_X_PX, 0.0, SET_A2A_PILL_PAD_X_PX))
        Background(idle_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
        Overflow::Hidden
        CursorIcon::Pointer
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    let mut lbl_node: NodeId = NodeId::default();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_label
            on_click: on_click
            text {
                node_ref: lbl_node
                style: lbl_style
                { label }
            }
        }
    };
    let ctx: Context = current_context();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (pill_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (next_idle, next_hov, next_fg, next_border): (Color, Color, Color, Color) =
                match tone {
                    EuvTone::Primary => {
                        let bg: Color = lp.get_primary();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_primary_foreground(), bg);
                        let hov: Color = blend_over(lp.get_background().with_alpha(32), bg);
                        (bg, hov, text_col, bg)
                    }
                    EuvTone::Destructive => {
                        let bg: Color = lp.get_destructive();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_destructive_foreground(), bg);
                        let hov: Color = blend_over(lp.get_background().with_alpha(32), bg);
                        (bg, hov, text_col, bg)
                    }
                    EuvTone::Neutral | EuvTone::Success | EuvTone::Warning => (
                        lp.get_muted(),
                        lp.get_accent(),
                        lp.get_foreground(),
                        lp.get_border(),
                    ),
                };
            let next_hover: PaintStyle = style! {
                Background(next_hov)
                Border::new(lg.get_border_width(), next_border)
                Radius(RADIUS_PILL)
            }
            .get_paint();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        tree.mark_dirty(btn, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(lbl_node) {
                        let _: &mut TextStyle =
                            node.get_mut_style().get_mut_text().set_color(next_fg);
                        tree.mark_dirty(lbl_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
            mark_theme_owned(tree, &[btn, lbl_node]);
            tree.attach_scope(btn, pill_scope);
        },
        (),
    );
    btn
}

/// Mounts the responsive A2A Protocol (Agent2Agent) server and remote peer management section inside the Settings Peer tab.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Style` - Responsive paired-input row style (`FlexWrap::Wrap`).
/// - `Style` - Responsive paired-input cell style (`SET_PAIR_FIELD_MIN_PX`).
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvSection` containing local A2A server controls, remote peer discovery form, and live peer cards.
#[must_use]
fn mount_a2a_protocol_section(
    state: &AgentClientState,
    tokens: ThemeTokens,
    pair_row_style: Style,
    pair_cell_style: Style,
) -> NodeId {
    let srv_running_sig: Signal<bool> = state.get_a2a_server_running();
    let srv_url_sig: Signal<String> = state.get_a2a_server_url();
    let build_a2a_status = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let running: bool = srv_running_sig.get();
        let url_text: String = srv_url_sig.get();
        let tone: EuvTone = if running {
            EuvTone::Success
        } else {
            EuvTone::Neutral
        };
        let badge_lbl: String = if running {
            LABEL_A2A_RUNNING.to_string()
        } else {
            LABEL_A2A_STOPPED.to_string()
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: badge_lbl
                tone: tone
                tokens: live_tok
            }
        };
        let url_style: Style = style! {
            FontSize(12.0)
            TextColor(lp.get_muted_foreground())
            TextOverflow::Wrap
            FlexGrow(1.0)
            MinWidth(Length::Px(0.0))
        };
        let url_node: NodeId = view! {
            text {
                style: url_style
                { url_text }
            }
        };
        vec![badge, url_node]
    };
    let status_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let status_row: NodeId = view! {
        row {
            style: status_row_style
            bind_children: build_a2a_status
        }
    };
    let a2a_bind_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_bind_input()
            placeholder: SET_A2A_BIND_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let a2a_bind_field: NodeId = view! {
        EuvField {
            label: SET_A2A_BIND_LABEL.to_string()
            error: String::new()
            control: a2a_bind_input
            tokens: tokens
        }
    };
    let a2a_token_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_token_input()
            placeholder: SET_A2A_TOKEN_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let a2a_token_field: NodeId = view! {
        EuvField {
            label: SET_A2A_TOKEN_LABEL.to_string()
            error: String::new()
            control: a2a_token_input
            tokens: tokens
        }
    };
    let srv_fields_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { a2a_bind_field }
            }
            column {
                style: pair_cell_style
                { a2a_token_field }
            }
        }
    };
    let st_toggle: AgentClientState = state.clone();
    let on_start_a2a = move |_: &UiEvent| {
        let addr: String = st_toggle.get_a2a_bind_input().get_untracked();
        let tok: String = st_toggle.get_a2a_token_input().get_untracked();
        let tok_opt: Option<String> = if tok.trim().is_empty() {
            None
        } else {
            Some(tok)
        };
        if let Err(err_msg) = st_toggle.start_local_a2a_server(&addr, tok_opt) {
            let _: bool = st_toggle
                .get_a2a_status_notice()
                .set_if_changed(err_msg.clone());
            st_toggle.push_log(LogLevel::Error, LOG_SRC_A2A, err_msg);
        }
    };
    let start_a2a_btn: NodeId = mount_a2a_pill_btn(
        SET_A2A_BTN_START.to_string(),
        SET_A2A_BTN_START.to_string(),
        EuvTone::Primary,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_start_a2a,
    );
    let st_stop_a2a: AgentClientState = state.clone();
    let on_stop_a2a = move |_: &UiEvent| {
        st_stop_a2a.stop_local_a2a_server();
        let _: bool = st_stop_a2a
            .get_a2a_status_notice()
            .set_if_changed(MSG_A2A_SERVER_STOPPED.to_string());
    };
    let stop_a2a_btn: NodeId = mount_a2a_pill_btn(
        SET_A2A_BTN_STOP.to_string(),
        SET_A2A_BTN_STOP.to_string(),
        EuvTone::Neutral,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_stop_a2a,
    );
    let equal_actions_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let srv_actions_row: NodeId = view! {
        row {
            style: equal_actions_style
            { start_a2a_btn }
            { stop_a2a_btn }
        }
    };
    let peer_name_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_peer_name_input()
            placeholder: SET_A2A_PEER_NAME_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let peer_name_field: NodeId = view! {
        EuvField {
            label: SET_A2A_PEER_NAME_LABEL.to_string()
            error: String::new()
            control: peer_name_input
            tokens: tokens
        }
    };
    let peer_url_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_peer_url_input()
            placeholder: SET_A2A_PEER_URL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let peer_url_field: NodeId = view! {
        EuvField {
            label: SET_A2A_PEER_URL_LABEL.to_string()
            error: String::new()
            control: peer_url_input
            tokens: tokens
        }
    };
    let peer_fields_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { peer_name_field }
            }
            column {
                style: pair_cell_style
                { peer_url_field }
            }
        }
    };
    let peer_tok_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_peer_token_input()
            placeholder: SET_A2A_TOKEN_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let peer_tok_field: NodeId = view! {
        EuvField {
            label: SET_A2A_PEER_TOKEN_LABEL.to_string()
            error: String::new()
            control: peer_tok_input
            tokens: tokens
        }
    };
    let msg_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_send_msg_input()
            placeholder: SET_A2A_MSG_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let msg_field: NodeId = view! {
        EuvField {
            label: SET_A2A_MSG_LABEL.to_string()
            error: String::new()
            control: msg_input
            tokens: tokens
        }
    };
    let peer_extra_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { peer_tok_field }
            }
            column {
                style: pair_cell_style
                { msg_field }
            }
        }
    };
    let st_discover: AgentClientState = state.clone();
    let on_discover = move |_: &UiEvent| {
        let url: String = st_discover.get_a2a_peer_url_input().get_untracked();
        let name: String = st_discover.get_a2a_peer_name_input().get_untracked();
        let tok: String = st_discover.get_a2a_peer_token_input().get_untracked();
        let tok_opt: Option<String> = if tok.trim().is_empty() {
            None
        } else {
            Some(tok)
        };
        let save_opt: Option<String> = if name.trim().is_empty() {
            None
        } else {
            Some(name)
        };
        st_discover.discover_a2a_peer_async(&url, tok_opt, save_opt);
    };
    let discover_btn: NodeId = mount_a2a_pill_btn(
        SET_A2A_BTN_DISCOVER.to_string(),
        SET_A2A_BTN_DISCOVER.to_string(),
        EuvTone::Primary,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_discover,
    );
    let st_add_peer: AgentClientState = state.clone();
    let on_add_peer = move |_: &UiEvent| {
        let name: String = st_add_peer.get_a2a_peer_name_input().get_untracked();
        let url: String = st_add_peer.get_a2a_peer_url_input().get_untracked();
        let tok: String = st_add_peer.get_a2a_peer_token_input().get_untracked();
        match st_add_peer.add_or_update_a2a_peer(&name, &url, &tok) {
            Ok(saved) => {
                let _: bool = st_add_peer.get_a2a_peer_name_input().set(String::new());
                let _: bool = st_add_peer.get_a2a_peer_url_input().set(String::new());
                let tok_opt: Option<String> = if saved.get_bearer_token().trim().is_empty() {
                    None
                } else {
                    Some(saved.get_bearer_token().clone())
                };
                st_add_peer.discover_a2a_peer_async(
                    saved.get_url(),
                    tok_opt,
                    Some(saved.get_name().clone()),
                );
            }
            Err(err_msg) => {
                let _: bool = st_add_peer.get_a2a_status_notice().set_if_changed(err_msg);
            }
        }
    };
    let add_peer_btn: NodeId = mount_a2a_pill_btn(
        SET_A2A_BTN_ADD.to_string(),
        SET_A2A_BTN_ADD.to_string(),
        EuvTone::Neutral,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_add_peer,
    );
    let peer_actions_row: NodeId = view! {
        row {
            style: equal_actions_style
            { discover_btn }
            { add_peer_btn }
        }
    };
    let notice_sig: Signal<String> = state.get_a2a_status_notice();
    let build_notice = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let text_val: String = notice_sig.get();
        if text_val.trim().is_empty() {
            return Vec::new();
        }
        let notice_style: Style = style! {
            FontSize(12.0)
            TextColor(lp.get_muted_foreground())
            TextOverflow::Wrap
        };
        let node: NodeId = view! {
            text {
                style: notice_style
                { text_val }
            }
        };
        vec![node]
    };
    let notice_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let notice_host: NodeId = view! {
        column {
            style: notice_host_style
            bind_children: build_notice
        }
    };
    let peers_sig: Signal<Vec<A2aPeerProfile>> = state.get_a2a_peers();
    let st_cards: AgentClientState = state.clone();
    let build_peer_cards = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let geo: ThemeGeometry = live_tok.get_geometry();
        let peers: Vec<A2aPeerProfile> = peers_sig.get();
        if peers.is_empty() {
            let empty_style: Style = style! {
                FontSize(12.0)
                TextColor(lp.get_muted_foreground())
                TextOverflow::Wrap
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { SET_A2A_EMPTY_PEERS }
                }
            };
            return vec![empty_node];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(peers.len());
        for peer in peers.into_iter() {
            let peer_id: String = peer.get_id().clone();
            let peer_name: String = peer.get_name().clone();
            let peer_url: String = peer.get_url().clone();
            let peer_tok: String = peer.get_bearer_token().clone();
            let card_meta: String = match peer.try_get_card() {
                Some(c) => format!("v{} · {} skill(s)", c.get_version(), c.get_skills().len()),
                None => LABEL_A2A_STOPPED.to_string(),
            };
            let card_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::all(SPACE_SM))
                Background(lp.get_card())
                Border::new(geo.get_border_width(), lp.get_border())
                Radius(geo.get_radius_md())
                FlexShrink(0.0)
            };
            let hdr_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                FlexWrap::Wrap
                AlignItems::Center
                JustifyContent::SpaceBetween
                Gap(SPACE_XS)
            };
            let name_style: Style = style! {
                FontSize(13.0)
                FontWeight::SemiBold
                TextColor(lp.get_foreground())
                TextOverflow::Wrap
            };
            let url_style: Style = style! {
                FontSize(11.5)
                TextColor(lp.get_muted_foreground())
                TextOverflow::Wrap
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: card_meta
                    tone: if peer.try_get_card().is_some() { EuvTone::Success } else { EuvTone::Neutral }
                    tokens: live_tok
                }
            };
            let st_test: AgentClientState = st_cards.clone();
            let test_url: String = peer_url.clone();
            let test_name: String = peer_name.clone();
            let test_tok: String = peer_tok;
            let on_test = move |_: &UiEvent| {
                let tok_opt: Option<String> = if test_tok.trim().is_empty() {
                    None
                } else {
                    Some(test_tok.clone())
                };
                st_test.discover_a2a_peer_async(&test_url, tok_opt, Some(test_name.clone()));
            };
            let test_btn: NodeId = mount_a2a_pill_btn(
                SET_A2A_BTN_TEST.to_string(),
                format!("Test A2A peer {peer_name}"),
                EuvTone::Neutral,
                SET_ICON_BTN_PX,
                live_tok,
                on_test,
            );
            let st_send: AgentClientState = st_cards.clone();
            let send_id: String = peer_id.clone();
            let on_send = move |_: &UiEvent| {
                let draft: String = st_send.get_a2a_send_msg_input().get_untracked();
                st_send.send_a2a_task_async(&send_id, &draft);
            };
            let send_btn: NodeId = mount_a2a_pill_btn(
                SET_A2A_BTN_SEND.to_string(),
                format!("Send A2A task to {peer_name}"),
                EuvTone::Primary,
                SET_ICON_BTN_PX,
                live_tok,
                on_send,
            );
            let st_rm: AgentClientState = st_cards.clone();
            let rm_id: String = peer_id;
            let on_remove = move |_: &UiEvent| {
                let _: bool = st_rm.remove_a2a_peer(&rm_id);
            };
            let rm_btn: NodeId = mount_a2a_pill_btn(
                SET_A2A_BTN_REMOVE.to_string(),
                format!("Remove A2A peer {peer_name}"),
                EuvTone::Destructive,
                SET_ICON_BTN_PX,
                live_tok,
                on_remove,
            );
            let card_actions_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
            };
            let card_node: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: hdr_style
                        text {
                            style: name_style
                            { peer_name }
                        }
                        { badge }
                    }
                    text {
                        style: url_style
                        { peer_url }
                    }
                    row {
                        style: card_actions_style
                        { test_btn }
                        { send_btn }
                        { rm_btn }
                    }
                }
            };
            nodes.push(card_node);
        }
        nodes
    };
    let peers_list_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let peers_list_host: NodeId = view! {
        column {
            style: peers_list_style
            bind_children: build_peer_cards
        }
    };
    EuvSection::new(SET_SEC_A2A_TITLE.to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(status_row)
        .child(srv_fields_row)
        .child(srv_actions_row)
        .child(peer_fields_row)
        .child(peer_extra_row)
        .child(peer_actions_row)
        .child(notice_host)
        .child(peers_list_host)
        .mount()
}

/// Paints an ISO/IEC 18004 QR code matrix into `dl` inside `bounds` with a crisp white quiet zone and dark modules for 100% camera scan reliability in both Light and Dark themes.
///
/// # Arguments
///
/// - `&QrCodeMatrix` - Encoded QR code module matrix.
/// - `Rect` - Target logical bounding rectangle (`180x180`).
/// - `&mut DisplayList` - Destination vector display list.
fn draw_qr_matrix_canvas(matrix: &QrCodeMatrix, bounds: Rect, dl: &mut DisplayList) {
    dl.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: SET_QR_QUIET_BG,
        radius: CornerRadius::all(0.0),
        border: Border::default(),
    });
    let n: usize = matrix.size();
    if n == 0 {
        return;
    }
    let total_modules: f32 = (n + 2 * SET_QR_QUIET_MODULES) as f32;
    let side: f32 = bounds.get_width().min(bounds.get_height()).max(1.0);
    let cell: f32 = (side / total_modules).floor().max(1.0);
    let grid_px: f32 = cell * (n as f32);
    let ox: f32 = bounds.get_x() + ((bounds.get_width() - grid_px) * 0.5).floor();
    let oy: f32 = bounds.get_y() + ((bounds.get_height() - grid_px) * 0.5).floor();
    for row in 0..n {
        let mut col: usize = 0;
        while col < n {
            if !matrix.module(row, col) {
                col += 1;
                continue;
            }
            let run_start: usize = col;
            while col < n && matrix.module(row, col) {
                col += 1;
            }
            let run_w: f32 = ((col - run_start) as f32) * cell;
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    ox + (run_start as f32) * cell,
                    oy + (row as f32) * cell,
                    run_w,
                    cell,
                ),
                color: SET_QR_MODULE_DARK,
                radius: CornerRadius::all(0.0),
                border: Border::default(),
            });
        }
    }
}

/// Mounts a compact fit-content `RADIUS_PILL` action button (`28px` uniform height) with matching idle and hover corner radius and live reactivity across all 34 themes.
///
/// # Arguments
///
/// - `String` - Button display label.
/// - `String` - Accessible button label.
/// - `EuvTone` - Semantic button tone (`Primary`, `Destructive`, or `Neutral`).
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click callback closure.
///
/// # Returns
///
/// - `NodeId` - Mounted fit-content pill button handle.
#[must_use]
fn mount_pair_fit_pill_btn<F>(
    label: String,
    a11y_label: String,
    tone: EuvTone,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) = match tone {
        EuvTone::Primary => {
            let bg: Color = pal.get_primary();
            let text_col: Color = pal.readable_foreground_with(pal.get_primary_foreground(), bg);
            let hov: Color = blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Destructive => {
            let bg: Color = pal.get_destructive();
            let text_col: Color =
                pal.readable_foreground_with(pal.get_destructive_foreground(), bg);
            let hov: Color = blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Neutral | EuvTone::Success | EuvTone::Warning => (
            pal.get_muted(),
            pal.get_accent(),
            pal.get_foreground(),
            pal.get_border(),
        ),
    };
    let lbl_style: Style = style! {
        FontSize(SET_A2A_PILL_FONT_PX)
        FontWeight::Medium
        TextColor(fg)
        FlexShrink(0.0)
        PointerEvents::None
    };
    let btn_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(SET_ICON_BTN_PX))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Padding(Edges::new(0.0, SET_PAIR_PILL_PAD_X_PX, 0.0, SET_PAIR_PILL_PAD_X_PX))
        Background(idle_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
        FlexShrink(0.0)
        CursorIcon::Pointer
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    let mut lbl_node: NodeId = NodeId::default();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_label
            on_click: on_click
            text {
                node_ref: lbl_node
                style: lbl_style
                { label }
            }
        }
    };
    let ctx: Context = current_context();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (pill_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (next_idle, next_hov, next_fg, next_border): (Color, Color, Color, Color) =
                match tone {
                    EuvTone::Primary => {
                        let bg: Color = lp.get_primary();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_primary_foreground(), bg);
                        let hov: Color = blend_over(lp.get_background().with_alpha(32), bg);
                        (bg, hov, text_col, bg)
                    }
                    EuvTone::Destructive => {
                        let bg: Color = lp.get_destructive();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_destructive_foreground(), bg);
                        let hov: Color = blend_over(lp.get_background().with_alpha(32), bg);
                        (bg, hov, text_col, bg)
                    }
                    EuvTone::Neutral | EuvTone::Success | EuvTone::Warning => (
                        lp.get_muted(),
                        lp.get_accent(),
                        lp.get_foreground(),
                        lp.get_border(),
                    ),
                };
            let next_hover: PaintStyle = style! {
                Background(next_hov)
                Border::new(lg.get_border_width(), next_border)
                Radius(RADIUS_PILL)
            }
            .get_paint();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        tree.mark_dirty(btn, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(lbl_node) {
                        let _: &mut TextStyle =
                            node.get_mut_style().get_mut_text().set_color(next_fg);
                        tree.mark_dirty(lbl_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
            mark_theme_owned(tree, &[btn, lbl_node]);
            tree.attach_scope(btn, pill_scope);
        },
        (),
    );
    btn
}

/// Mounts the `Host This PC` QR Pairing Bridge section rendering a crisp GPU-drawn scannable `180x180` QR code, LAN endpoint URL, device name, and 1-click `Copy Pair URI` button.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvSection` for PC QR pairing hosting.
#[must_use]
fn mount_host_pc_qr_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let qr_matrix_hdr_sig: Signal<Option<QrCodeMatrix>> = state.get_local_pair_qr_matrix();
    let st_hdr_action: AgentClientState = state.clone();
    let build_hdr_action = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let running: bool = qr_matrix_hdr_sig.get().is_some();
        if running {
            let st_stop: AgentClientState = st_hdr_action.clone();
            let stop_btn: NodeId = mount_pair_fit_pill_btn(
                SET_QR_BTN_STOP.to_string(),
                SET_QR_BTN_STOP.to_string(),
                EuvTone::Neutral,
                live_tok,
                move |_: &UiEvent| {
                    st_stop.stop_local_pc_bridge();
                },
            );
            vec![stop_btn]
        } else {
            let st_start: AgentClientState = st_hdr_action.clone();
            let start_btn: NodeId = mount_pair_fit_pill_btn(
                SET_QR_BTN_START.to_string(),
                SET_QR_BTN_START.to_string(),
                EuvTone::Primary,
                live_tok,
                move |_: &UiEvent| {
                    if let Err(err_msg) = st_start.start_local_pc_bridge_with_qr() {
                        st_start.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
                    }
                },
            );
            vec![start_btn]
        }
    };
    let hdr_action_slot_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        FlexShrink(0.0)
    };
    let hdr_action_slot: NodeId = view! {
        row {
            style: hdr_action_slot_style
            bind_children: build_hdr_action
        }
    };
    let qr_matrix_sig: Signal<Option<QrCodeMatrix>> = state.get_local_pair_qr_matrix();
    let qr_uri_sig: Signal<String> = state.get_local_pair_qr_uri();
    let host_url_sig: Signal<String> = state.get_host_bridge_url();
    let st_qr_body: AgentClientState = state.clone();
    let build_qr_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let matrix_opt: Option<QrCodeMatrix> = qr_matrix_sig.get();
        let qr_uri: String = qr_uri_sig.get();
        let host_url: String = host_url_sig.get();
        let Some(matrix) = matrix_opt else {
            let idle_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                FlexShrink(0.0)
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: SET_QR_STATUS_STOPPED.to_string()
                    tone: EuvTone::Neutral
                    tokens: live_tok
                }
            };
            let hint_style: Style = style! {
                FontSize(12.0)
                TextColor(lp.get_muted_foreground())
                TextOverflow::Wrap
            };
            let idle_col: NodeId = view! {
                column {
                    style: idle_row_style
                    { badge }
                    text {
                        style: hint_style
                        { SET_QR_IDLE_HINT }
                    }
                }
            };
            return vec![idle_col];
        };
        let parsed_opt: Option<PeerPairingPayload> =
            PeerPairingPayload::from_pairing_uri(&qr_uri).ok();
        let dev_name: String = parsed_opt
            .as_ref()
            .map(|p: &PeerPairingPayload| p.get_device_name().clone())
            .filter(|s: &String| !s.trim().is_empty())
            .unwrap_or_else(detect_local_device_name);
        let lan_url: String = parsed_opt
            .as_ref()
            .map(|p: &PeerPairingPayload| p.get_endpoint_url().clone())
            .filter(|s: &String| !s.trim().is_empty())
            .unwrap_or(host_url);
        let ws_name: String = parsed_opt
            .as_ref()
            .map(|p: &PeerPairingPayload| p.get_workspace_name().clone())
            .filter(|s: &String| !s.trim().is_empty())
            .unwrap_or_else(|| st_qr_body.workspace_folder_name());
        let canvas_style: Style = style! {
            Width(Length::Px(SET_QR_CANVAS_PX))
            Height(Length::Px(SET_QR_CANVAS_PX))
            FlexShrink(0.0)
        };
        let paint_qr = move |bounds: Rect, dl: &mut DisplayList| {
            draw_qr_matrix_canvas(&matrix, bounds, dl);
        };
        let qr_frame_style: Style = style! {
            Width(Length::FitContent)
            Height(Length::FitContent)
            Padding(Edges::all(SET_QR_FRAME_PAD_PX))
            Background(SET_QR_QUIET_BG)
            Border::new(lg.get_border_width(), lp.get_border())
            Radius(lg.get_radius_md())
            FlexShrink(0.0)
        };
        let qr_box: NodeId = view! {
            column {
                style: qr_frame_style
                role: A11yRole::Image
                a11y_label: SET_QR_CANVAS_A11Y.to_string()
                canvas {
                    style: canvas_style
                    painter: paint_qr
                }
            }
        };
        let live_badge: NodeId = view! {
            EuvBadge {
                label: SET_QR_STATUS_LIVE.to_string()
                tone: EuvTone::Success
                tokens: live_tok
            }
        };
        let dev_style: Style = style! {
            FontSize(13.5)
            FontWeight::SemiBold
            TextColor(lp.get_foreground())
            TextOverflow::Wrap
        };
        let url_style: Style = style! {
            FontFamily::Monospace
            FontSize(11.5)
            TextColor(lp.get_muted_foreground())
            TextOverflow::Wrap
        };
        let hint_style: Style = style! {
            FontSize(12.0)
            TextColor(lp.get_muted_foreground())
            TextOverflow::Wrap
        };
        let dev_meta: String = format!("{dev_name} · {ws_name}");
        let uri_to_copy: String = qr_uri;
        let st_copy: AgentClientState = st_qr_body.clone();
        let copy_btn: NodeId = mount_pair_fit_pill_btn(
            SET_QR_BTN_COPY_URI.to_string(),
            SET_QR_BTN_COPY_URI.to_string(),
            EuvTone::Neutral,
            live_tok,
            move |_: &UiEvent| {
                let _: bool = current_context().copy_to_clipboard(uri_to_copy.as_str());
                let _: bool = st_copy
                    .get_status_banner()
                    .set_if_changed(SET_QR_LOG_URI_COPIED.to_string());
                st_copy.push_log(
                    LogLevel::Info,
                    SET_LOG_SRC_SETTINGS,
                    SET_QR_LOG_URI_COPIED.to_string(),
                );
            },
        );
        let info_col_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            FlexBasis(Length::Px(SET_QR_INFO_MIN_W_PX))
            MinWidth(Length::Px(0.0))
            FlexDirection::Column
            Gap(SPACE_XS)
        };
        let layout_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
            Gap(SPACE_MD)
            FlexShrink(0.0)
        };
        let content_row: NodeId = view! {
            row {
                style: layout_row_style
                { qr_box }
                column {
                    style: info_col_style
                    { live_badge }
                    text {
                        style: dev_style
                        { dev_meta }
                    }
                    text {
                        style: url_style
                        { lan_url }
                    }
                    text {
                        style: hint_style
                        { SET_QR_LIVE_HINT }
                    }
                    { copy_btn }
                }
            }
        };
        vec![content_row]
    };
    let qr_body_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let qr_body_host: NodeId = view! {
        column {
            style: qr_body_host_style
            bind_children: build_qr_body
        }
    };
    EuvSection::new(SET_SEC_QR_HOST_TITLE.to_string(), tokens)
        .trailing_action(hdr_action_slot)
        .style(style! { FlexShrink(0.0) })
        .child(qr_body_host)
        .mount()
}

/// Mounts the `Pair With a PC` section providing a single-row Pair URI input + `Pair` + `Scan QR` action bar and a reactive list of paired PCs with inline `28px` `New Chat` and `Remove` controls.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvSection` for mobile-to-PC pairing and paired PC management.
#[must_use]
fn mount_pair_with_pc_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let uri_draft: Signal<String> = Signal::new(String::new());
    let uri_input: NodeId = view! {
        EuvInput {
            value: uri_draft
            placeholder: SET_PAIR_URI_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let uri_wrap_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
    };
    let st_pair: AgentClientState = state.clone();
    let on_pair = move |_: &UiEvent| {
        let raw: String = uri_draft.get_untracked();
        if raw.trim().is_empty() {
            return;
        }
        st_pair.pair_pc_from_uri_async(&raw);
        let _: bool = uri_draft.set(String::new());
    };
    let pair_btn_style: Style = style! {
        Width(Length::FitContent)
        FlexShrink(0.0)
    };
    let pair_btn: NodeId = view! {
        EuvButton {
            label: SET_PAIR_BTN_PAIR.to_string()
            tokens: tokens
            style: pair_btn_style
            on_click: on_pair
        }
    };
    let st_scan: AgentClientState = state.clone();
    let on_scan_qr = move |_: &UiEvent| {
        st_scan.scan_qr_to_pair_pc();
    };
    let scan_btn_style: Style = style! {
        Width(Length::FitContent)
        FlexShrink(0.0)
    };
    let scan_btn: NodeId = view! {
        EuvButton {
            label: SET_PAIR_BTN_SCAN_QR.to_string()
            tokens: tokens
            outline()
            style: scan_btn_style
            on_click: on_scan_qr
        }
    };
    let input_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let input_row: NodeId = view! {
        row {
            style: input_row_style
            role: A11yRole::Group
            a11y_label: SET_PAIR_URI_A11Y.to_string()
            column {
                style: uri_wrap_style
                { uri_input }
            }
            { pair_btn }
            { scan_btn }
        }
    };
    let paired_pcs_sig: Signal<Vec<PairedPcProfile>> = state.get_paired_pcs();
    let st_cards: AgentClientState = state.clone();
    let build_paired_pc_cards = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let pcs: Vec<PairedPcProfile> = paired_pcs_sig.get();
        if pcs.is_empty() {
            let empty_style: Style = style! {
                FontSize(12.0)
                TextColor(lp.get_muted_foreground())
                TextOverflow::Wrap
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { SET_PAIR_EMPTY_PCS }
                }
            };
            return vec![empty_node];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(pcs.len());
        for pc in pcs.into_iter() {
            let pc_id: String = pc.get_id().clone();
            let pc_name: String = pc.get_name().clone();
            let ws_name: String = pc.get_workspace_name().clone();
            let endpoint_url: String = pc.get_endpoint_url().clone();
            let is_online: bool = pc.get_online();
            let dot_col: Color = if is_online {
                lp.get_success()
            } else {
                lp.get_muted_foreground()
            };
            let dot_style: Style = style! {
                Width(Length::Px(SET_PAIR_DOT_PX))
                Height(Length::Px(SET_PAIR_DOT_PX))
                Radius(RADIUS_PILL)
                Background(dot_col)
                FlexShrink(0.0)
            };
            let name_style: Style = style! {
                FontSize(13.0)
                FontWeight::SemiBold
                TextColor(lp.get_foreground())
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let ws_style: Style = style! {
                FontSize(11.5)
                TextColor(lp.get_muted_foreground())
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let url_style: Style = style! {
                FontFamily::Monospace
                FontSize(11.0)
                TextColor(lp.get_muted_foreground())
                Width(Length::Percent(100.0))
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let header_left_style: Style = style! {
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
            };
            let st_chat: AgentClientState = st_cards.clone();
            let chat_pc_id: String = pc_id.clone();
            let chat_pc_name: String = pc_name.clone();
            let new_chat_btn: NodeId = mount_pair_fit_pill_btn(
                SET_PAIR_BTN_NEW_CHAT.to_string(),
                format!("{SET_PAIR_BTN_NEW_CHAT} {pc_name}"),
                EuvTone::Primary,
                live_tok,
                move |_: &UiEvent| {
                    let _: String =
                        st_chat.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
                            pc_id: chat_pc_id.clone(),
                            pc_name: chat_pc_name.clone(),
                        });
                    st_chat.select_plugin_view(VIEW_ID_CORE_CHAT);
                    let _: bool = st_chat
                        .get_mobile_pane()
                        .set_if_changed(MobileWorkspacePane::Chat);
                    st_chat.close_overlay(OverlayLayer::SettingsModal);
                    st_chat.close_overlay(OverlayLayer::TabletHistoryDrawer);
                },
            );
            let st_rm: AgentClientState = st_cards.clone();
            let rm_pc_id: String = pc_id;
            let rm_btn: NodeId = mount_pair_fit_pill_btn(
                SET_PAIR_BTN_REMOVE.to_string(),
                format!("{SET_PAIR_BTN_REMOVE} {pc_name}"),
                EuvTone::Destructive,
                live_tok,
                move |_: &UiEvent| {
                    st_rm.remove_paired_pc(&rm_pc_id);
                },
            );
            let card_actions_style: Style = style! {
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
                FlexShrink(0.0)
            };
            let top_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                JustifyContent::SpaceBetween
                Gap(SPACE_XS)
            };
            let card_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::all(SPACE_SM))
                Background(lp.get_card())
                Border::new(lg.get_border_width(), lp.get_border())
                Radius(lg.get_radius_md())
                FlexShrink(0.0)
            };
            let title_text: String = pc_name;
            let card_node: NodeId = if ws_name.trim().is_empty() {
                view! {
                    column {
                        style: card_style
                        row {
                            style: top_row_style
                            row {
                                style: header_left_style
                                view {
                                    style: dot_style
                                }
                                text {
                                    style: name_style
                                    { title_text }
                                }
                            }
                        }
                        text {
                            style: url_style
                            { endpoint_url }
                        }
                        row {
                            style: card_actions_style
                            { new_chat_btn }
                            { rm_btn }
                        }
                    }
                }
            } else {
                view! {
                    column {
                        style: card_style
                        row {
                            style: top_row_style
                            row {
                                style: header_left_style
                                view {
                                    style: dot_style
                                }
                                text {
                                    style: name_style
                                    { title_text }
                                }
                            }
                            text {
                                style: ws_style
                                { ws_name }
                            }
                        }
                        text {
                            style: url_style
                            { endpoint_url }
                        }
                        row {
                            style: card_actions_style
                            { new_chat_btn }
                            { rm_btn }
                        }
                    }
                }
            };
            nodes.push(card_node);
        }
        nodes
    };
    let pcs_list_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let pcs_list_host: NodeId = view! {
        column {
            style: pcs_list_style
            bind_children: build_paired_pc_cards
        }
    };
    EuvSection::new(SET_SEC_PAIR_PC_TITLE.to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(input_row)
        .child(pcs_list_host)
        .mount()
}

/// Mounts the Peer Interop & Execution Safety tab with a 3-tier Approval Policy (`Ask` / `Auto` / `YOLO`), orthogonal read-only Plan Mode toggle, Local Host Bridge, Remote Peer Connection, and A2A Protocol controls.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<usize>` - Reactive 3-tier approval policy segmented index signal.
/// - `Signal<bool>` - Reactive orthogonal read-only Plan Mode switch signal.
///
/// # Returns
///
/// - `NodeId` - Mounted Peer Interop tab content column handle.
fn mount_peer_interop_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    approval_idx: Signal<usize>,
    plan_mode_checked: Signal<bool>,
) -> NodeId {
    let approval_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SET_OPT_APPROVAL_ASK.to_string(),
                SET_OPT_APPROVAL_AUTO.to_string(),
                SET_OPT_APPROVAL_YOLO.to_string(),
            ]
            selected: approval_idx
            tokens: tokens
        }
    };
    let build_policy_hint = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let tier: usize = approval_idx.get();
        let is_plan: bool = plan_mode_checked.get();
        let hint_text: &'static str = approval_policy_hint(tier, is_plan);
        let hint_style: Style = style! {
            FontSize(12.0)
            TextColor(lp.get_muted_foreground())
            TextOverflow::Wrap
        };
        let node: NodeId = view! {
            text {
                style: hint_style
                { hint_text }
            }
        };
        vec![node]
    };
    let policy_hint_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let policy_hint_host: NodeId = view! {
        column {
            style: policy_hint_host_style
            bind_children: build_policy_hint
        }
    };
    let perm_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_PERM_LABEL.to_string()
            error: String::new()
            control: approval_seg
            tokens: tokens
        }
    };
    let plan_switch: NodeId = view! {
        EuvSwitch {
            checked: plan_mode_checked
            label: String::new()
            tokens: tokens
        }
    };
    let plan_row: NodeId = EuvSettingRow::new(SET_ROW_PLAN_LABEL.to_string(), plan_switch, tokens)
        .divider(false)
        .style(style! { FlexShrink(0.0) })
        .mount();
    let perm_section: NodeId = EuvSection::new(SET_SEC_PERM_TITLE.to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(perm_field)
        .child(policy_hint_host)
        .child(plan_row)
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
    let start_btn_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(SET_ICON_BTN_PX))
        FlexShrink(0.0)
    };
    let start_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_START_HOST.to_string()
            tokens: tokens
            small()
            style: start_btn_style
            on_click: on_start_host
        }
    };
    let st_stop: AgentClientState = state.clone();
    let on_stop_host = move |_: &UiEvent| {
        st_stop.stop_local_peer_host();
    };
    let stop_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        SET_BTN_STOP_HOST,
        SET_ICON_BTN_PX,
        tokens,
        on_stop_host,
    );
    let host_url_sig: Signal<String> = state.get_host_bridge_url();
    let build_host_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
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
        FlexBasis(Length::Px(SET_PAIR_FIELD_MIN_PX))
        MinWidth(Length::Px(SET_PAIR_FIELD_MIN_PX))
        MaxWidth(Length::Percent(100.0))
        FlexDirection::Column
    };
    let pair_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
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
        .trailing_action(start_btn)
        .trailing_action(stop_btn)
        .style(style! { FlexShrink(0.0) })
        .child(host_badge_host)
        .child(host_fields_row)
        .mount();
    let endpoint_input: NodeId = view! {
        EuvInput {
            value: state.get_peer_endpoint_input()
            placeholder: SET_FIELD_ENDPOINT_PLACEHOLDER.to_string()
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
    let connect_btn_style: Style = style! {
        Width(Length::FitContent)
        FlexShrink(0.0)
    };
    let connect_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_CONNECT.to_string()
            tokens: tokens
            style: connect_btn_style
            on_click: on_connect
        }
    };
    let endpoint_input_wrap_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
    };
    let endpoint_action_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let endpoint_control_row: NodeId = view! {
        row {
            style: endpoint_action_row_style
            column {
                style: endpoint_input_wrap_style
                { endpoint_input }
            }
            { connect_btn }
        }
    };
    let endpoint_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_ENDPOINT_LABEL.to_string()
            error: String::new()
            control: endpoint_control_row
            tokens: tokens
        }
    };
    let st_sync: AgentClientState = state.clone();
    let on_sync = move |_: &UiEvent| {
        let _: usize = st_sync.poll_remote_events();
    };
    let sync_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        SET_BTN_SYNC,
        SET_ICON_BTN_PX,
        tokens,
        on_sync,
    );
    let st_disc: AgentClientState = state.clone();
    let on_disconnect = move |_: &UiEvent| {
        st_disc.disconnect_remote_peer();
    };
    let disc_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        SET_BTN_DISCONNECT,
        SET_ICON_BTN_PX,
        tokens,
        on_disconnect,
    );
    let remote_section: NodeId = EuvSection::new(SET_SEC_REMOTE_TITLE.to_string(), tokens)
        .trailing_action(sync_btn)
        .trailing_action(disc_btn)
        .style(style! { FlexShrink(0.0) })
        .child(endpoint_field)
        .mount();
    let persistent_card: NodeId = mount_persistent_storage_card(state, tokens);
    let cfg_path_row: NodeId = mount_storage_path_row(
        SET_ROW_CONFIG_PATH_LABEL,
        state.get_client_config_display_path(),
        SET_BADGE_CONFIG_REDACTED,
        EuvTone::Primary,
        state,
        tokens,
    );
    let sec_path_row: NodeId = mount_storage_path_row(
        SET_ROW_SECRETS_PATH_LABEL,
        state.get_secrets_vault_display_path(),
        SET_BADGE_SECRETS_VAULT,
        EuvTone::Success,
        state,
        tokens,
    );
    let storage_section: NodeId = EuvSection::new(SET_SEC_STORAGE_TITLE.to_string(), tokens)
        .subtitle(SET_SEC_STORAGE_SUB.to_string())
        .style(style! { FlexShrink(0.0) })
        .child(persistent_card)
        .child(cfg_path_row)
        .child(sec_path_row)
        .mount();
    let a2a_section: NodeId =
        mount_a2a_protocol_section(state, tokens, pair_row_style, pair_cell_style);
    let qr_host_section: NodeId = mount_host_pc_qr_section(state, tokens);
    let pair_pc_section: NodeId = mount_pair_with_pc_section(state, tokens);
    let col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        column {
            style: col_style
            { qr_host_section }
            { pair_pc_section }
            { perm_section }
            { a2a_section }
            { storage_section }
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
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let init_tele: TelemetryVisibility = init_prefs.get_telemetry();
    let init_mode: ThemeMode = state.get_theme().get_mode().get_untracked();
    let init_perm: PermissionMode = state.get_permission_policy().get_untracked().get_mode();
    let active_tab: Signal<usize> = Signal::new(0);
    let dark_checked: Signal<bool> = Signal::new(init_mode == ThemeMode::Dark);
    let motion_checked: Signal<bool> = Signal::new(init_prefs.get_reduced_motion());
    let auto_hide_checked: Signal<bool> = Signal::new(init_prefs.get_auto_hide_chrome_on_scroll());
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
    let auto_compact_checked: Signal<bool> = Signal::new(init_prefs.get_auto_compact_enabled());
    let init_thresh_idx: usize =
        compact_threshold_to_index(init_prefs.get_auto_compact_threshold_pct());
    let init_keep_idx: usize =
        compact_keep_to_index(init_prefs.get_auto_compact_keep_recent_turns());
    let compact_threshold_idx: Signal<usize> = Signal::new(init_thresh_idx);
    let compact_keep_idx: Signal<usize> = Signal::new(init_keep_idx);
    let prev_thresh_idx: Rc<Cell<usize>> = Rc::new(Cell::new(init_thresh_idx));
    let prev_keep_idx: Rc<Cell<usize>> = Rc::new(Cell::new(init_keep_idx));
    let prev_thresh_sync: Rc<Cell<usize>> = Rc::clone(&prev_thresh_idx);
    let prev_keep_sync: Rc<Cell<usize>> = Rc::clone(&prev_keep_idx);
    let init_approval_idx: usize = approval_tier_to_index(init_perm).unwrap_or(1);
    let approval_idx: Signal<usize> = Signal::new(init_approval_idx);
    let plan_mode_checked: Signal<bool> = Signal::new(init_perm == PermissionMode::PlanReadOnly);
    let prev_approval_idx: Rc<Cell<usize>> = Rc::new(Cell::new(init_approval_idx));
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let perm_policy_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let st_dark: AgentClientState = state.clone();
    let st_motion: AgentClientState = state.clone();
    let st_auto_hide: AgentClientState = state.clone();
    let st_density: AgentClientState = state.clone();
    let st_radius: AgentClientState = state.clone();
    let st_font: AgentClientState = state.clone();
    let st_lane: AgentClientState = state.clone();
    let st_sidebar: AgentClientState = state.clone();
    let st_panes: AgentClientState = state.clone();
    let st_tele: AgentClientState = state.clone();
    let st_persona: AgentClientState = state.clone();
    let st_compact_en: AgentClientState = state.clone();
    let st_compact_th: AgentClientState = state.clone();
    let st_compact_kp: AgentClientState = state.clone();
    let st_perm: AgentClientState = state.clone();
    let st_plan: AgentClientState = state.clone();
    let (settings_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let prefs: UserPreferences = prefs_sig.get();
            let tele: TelemetryVisibility = prefs.get_telemetry();
            let _: bool = motion_checked.set_if_changed(prefs.get_reduced_motion());
            let _: bool = auto_hide_checked.set_if_changed(prefs.get_auto_hide_chrome_on_scroll());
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
            let _: bool = auto_compact_checked.set_if_changed(prefs.get_auto_compact_enabled());
            let next_th: usize = compact_threshold_to_index(prefs.get_auto_compact_threshold_pct());
            prev_thresh_sync.set(next_th);
            let _: bool = compact_threshold_idx.set_if_changed(next_th);
            let next_kp: usize = compact_keep_to_index(prefs.get_auto_compact_keep_recent_turns());
            prev_keep_sync.set(next_kp);
            let _: bool = compact_keep_idx.set_if_changed(next_kp);
        });
        let _: Effect = Effect::new(move || {
            let is_dark: bool = theme_mode_sig.get() == ThemeMode::Dark;
            let _: bool = dark_checked.set_if_changed(is_dark);
        });
        let _: Effect = Effect::new(move || {
            let mode: PermissionMode = perm_policy_sig.get().get_mode();
            let is_plan: bool = mode == PermissionMode::PlanReadOnly;
            let _: bool = plan_mode_checked.set_if_changed(is_plan);
            if let Some(tier_idx) = approval_tier_to_index(mode) {
                let _: bool = approval_idx.set_if_changed(tier_idx);
            }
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
            let want_auto_hide: bool = auto_hide_checked.get();
            let mut next: UserPreferences = st_auto_hide.get_user_preferences().get_untracked();
            if next.get_auto_hide_chrome_on_scroll() != want_auto_hide {
                let _: &mut UserPreferences = next.set_auto_hide_chrome_on_scroll(want_auto_hide);
                st_auto_hide.update_preferences(next);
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
            let want_auto: bool = auto_compact_checked.get();
            let mut next: UserPreferences = st_compact_en.get_user_preferences().get_untracked();
            if next.get_auto_compact_enabled() != want_auto {
                let _: &mut UserPreferences = next.set_auto_compact_enabled(want_auto);
                st_compact_en.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = compact_threshold_idx
                .get()
                .min(SET_COMPACT_THRESHOLD_PRESETS.len() - 1);
            if prev_thresh_idx.replace(idx) == idx {
                return;
            }
            let desired_pct: u8 = SET_COMPACT_THRESHOLD_PRESETS[idx];
            let mut next: UserPreferences = st_compact_th.get_user_preferences().get_untracked();
            if next.get_auto_compact_threshold_pct() != desired_pct {
                let _: &mut UserPreferences = next.set_auto_compact_threshold_pct(desired_pct);
                st_compact_th.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = compact_keep_idx
                .get()
                .min(SET_COMPACT_KEEP_PRESETS.len() - 1);
            if prev_keep_idx.replace(idx) == idx {
                return;
            }
            let desired_keep: usize = SET_COMPACT_KEEP_PRESETS[idx];
            let mut next: UserPreferences = st_compact_kp.get_user_preferences().get_untracked();
            if next.get_auto_compact_keep_recent_turns() != desired_keep {
                let _: &mut UserPreferences = next.set_auto_compact_keep_recent_turns(desired_keep);
                st_compact_kp.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let next_idx: usize = approval_idx.get();
            if prev_approval_idx.replace(next_idx) == next_idx {
                return;
            }
            let desired_mode: PermissionMode = index_to_approval_mode(next_idx);
            let cur_mode: PermissionMode =
                st_perm.get_permission_policy().get_untracked().get_mode();
            if cur_mode != desired_mode {
                st_perm.set_permission_mode(desired_mode);
            }
        });
        Effect::new(move || {
            let want_plan: bool = plan_mode_checked.get();
            let cur_mode: PermissionMode =
                st_plan.get_permission_policy().get_untracked().get_mode();
            let is_plan_now: bool = cur_mode == PermissionMode::PlanReadOnly;
            if want_plan && !is_plan_now {
                st_plan.set_permission_mode(PermissionMode::PlanReadOnly);
            } else if !want_plan && is_plan_now {
                let restored: PermissionMode = index_to_approval_mode(approval_idx.get_untracked());
                st_plan.set_permission_mode(restored);
            }
        })
    });
    let loc: AppLocale = state.active_locale_untracked();
    let tab_bar: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(loc, I18N_KEY_SET_TAB_THEME).to_string(),
                t(loc, I18N_KEY_SET_TAB_LAYOUT).to_string(),
                t(loc, I18N_KEY_SET_TAB_CONTEXT).to_string(),
                t(loc, I18N_KEY_SET_TAB_PEER).to_string(),
            ]
            selected: active_tab
            tokens: tokens
        }
    };
    let st_tabs: AgentClientState = state.clone();
    let build_tab_body = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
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
            2 => mount_persona_tab(
                &st_tabs,
                cur_tok,
                persona_draft,
                auto_compact_checked,
                (compact_threshold_idx, compact_keep_idx),
            ),
            3 => mount_peer_interop_tab(&st_tabs, cur_tok, approval_idx, plan_mode_checked),
            _ => mount_appearance_tab(
                &st_tabs,
                cur_tok,
                (dark_checked, motion_checked, auto_hide_checked),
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
        Padding(Edges::new(0.0, 0.0, SPACE_SM, 0.0))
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
