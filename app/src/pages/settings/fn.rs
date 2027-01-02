use super::*;

/// Returns the human-friendly display name for a [`DesignScheme`] swatch card.
///
/// # Arguments
///
/// - `DesignScheme` - `euv-ui` design scheme variant.
/// - `AppLocale` - Active UI locale for translatable scheme names.
///
/// # Returns
///
/// - `&'static str` - Polished human-readable scheme name.
pub(crate) fn settings_scheme_label(scheme: DesignScheme, loc: AppLocale) -> &'static str {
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
        DesignScheme::Monochrome => t(loc, I18N_KEY_COMMON_MONOCHROME),
        DesignScheme::Notion => SET_SCHEME_NOTION,
        DesignScheme::Park => SET_SCHEME_PARK,
        DesignScheme::Radix => SET_SCHEME_RADIX,
        DesignScheme::Stripe => SET_SCHEME_STRIPE,
        DesignScheme::Supabase => SET_SCHEME_SUPABASE,
        DesignScheme::Custom(_) => SET_SCHEME_CUSTOM,
    }
}

/// Resolves `(idle_bg, hover_bg, fg, border_col)` for a settings action pill from `pal` and `tone`.
///
/// # Arguments
///
/// - `ThemePalette` - Resolved live theme color palette.
/// - `EuvTone` - Semantic or custom visual tone.
///
/// # Returns
///
/// - `(Color, Color, Color, Color)` - Tuple of `(idle_bg, hover_bg, fg, border_col)`.
#[must_use]
pub(crate) fn settings_tone_pill_colors(
    pal: ThemePalette,
    tone: EuvTone,
) -> (Color, Color, Color, Color) {
    match tone {
        EuvTone::Primary => {
            let bg: Color = pal.get_primary();
            let text_col: Color = pal.readable_foreground_with(pal.get_primary_foreground(), bg);
            let hov: Color = ThemeTokens::blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Destructive => {
            let bg: Color = pal.get_destructive();
            let text_col: Color =
                pal.readable_foreground_with(pal.get_destructive_foreground(), bg);
            let hov: Color = ThemeTokens::blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Neutral | EuvTone::Success | EuvTone::Warning => (
            pal.get_muted(),
            pal.get_accent(),
            pal.get_foreground(),
            pal.get_border(),
        ),
        EuvTone::Custom(colors) => {
            let bg: Color = colors.get_bg();
            let text_col: Color = pal.readable_foreground_with(colors.get_fg(), bg);
            let hov: Color = ThemeTokens::blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, colors.get_border())
        }
    }
}

/// Mounts a compact labeled numeric `EuvInput` field inside Settings -> Agent & Safety.
///
/// # Arguments
///
/// - `&str` - Visible field label and accessibility name.
/// - `Signal<String>` - Controlled draft text signal.
/// - `&str` - Numeric range placeholder text.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvField` wrapping a responsive `EuvInput`.
fn mount_numeric_setting_field(
    label: &str,
    value: Signal<String>,
    placeholder: &str,
    tokens: ThemeTokens,
) -> NodeId {
    let input_node: NodeId = view! {
        EuvInput {
            value: value
            placeholder: placeholder.to_string()
            tokens: tokens
        }
    };
    view! {
        EuvField {
            label: label.to_string()
            error: String::new()
            control: input_node
            tokens: tokens
        }
    }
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
    let no_shrink_style: Style = settings_no_shrink_style();
    view! {
        EuvSettingRow {
            title: label.to_string()
            control: switch_node
            divider: divider
            tokens: tokens
            style: no_shrink_style
        }
    }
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
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let active_ws: String = ws_path_sig.get();
        let folder_name: String = Path::new(&active_ws)
            .file_name()
            .and_then(|s: &OsStr| s.to_str())
            .filter(|s: &&str| !s.is_empty())
            .map(|s: &str| s.to_string())
            .unwrap_or_else(|| active_ws.clone());
        let title_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let path_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Color(lp.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(2.0))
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
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let path_host: NodeId = view! {
        column {
            style: path_host_style
            bind_children: build_ws_path
        }
    };
    let st_switch: AgentClientState = state.clone();
    let on_switch = move |_: &Event| {
        st_switch.pick_workspace_directory_native();
    };
    let switch_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let loc: AppLocale = state.active_locale_untracked();
    let switch_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_EXPLORER_SWITCH).to_string()
            tokens: tokens
            small()
            style: switch_btn_style
            on_click: on_switch
        }
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let ws_row: NodeId = view! {
        row {
            style: row_style
            a11y_label: t(loc, I18N_KEY_EXPLORER_A11Y_SWITCH_WS).to_string()
            { path_host }
            { switch_btn }
        }
    };
    let no_shrink_style: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_WORKSPACE).to_string()
            tokens: tokens
            style: no_shrink_style
            { ws_row }
        }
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
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(112.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(7.0, 9.0, 7.0, 9.0))
        Paint::Background(card_bg)
        Paint::Border(Border::new(card_border.get_width(), card_border.get_color()))
        Paint::Radius(Length::Number(card_radius))
        Interact::Cursor(CursorIcon::Pointer)
    };
    let swatch_well_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(3.0))
        Space::Padding(Edges::new(4.0, 5.0, 4.0, 5.0))
        Paint::Background(preview_pal.get_background())
        Paint::Border(Border::new(1.0, preview_pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let dot_primary_style: Style = style! {
        Width::Size(Length::Number(8.0))
        Height::Size(Length::Number(8.0))
        Paint::Radius(Length::Number(4.0))
        Paint::Background(preview_pal.get_primary())
        Flex::Shrink(FlexFactor::None)
    };
    let dot_fg_style: Style = style! {
        Width::Size(Length::Number(8.0))
        Height::Size(Length::Number(8.0))
        Paint::Radius(Length::Number(4.0))
        Paint::Background(preview_pal.get_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let dot_accent_style: Style = style! {
        Width::Size(Length::Number(8.0))
        Height::Size(Length::Number(8.0))
        Paint::Radius(Length::Number(4.0))
        Paint::Background(preview_pal.get_accent())
        Paint::Border(Border::new(1.0, preview_pal.get_border()))
        Flex::Shrink(FlexFactor::None)
    };
    let label_weight: FontWeight = if is_active {
        FontWeight::SemiBold
    } else {
        FontWeight::Medium
    };
    let label_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(label_weight)
        Text::Color(pal.get_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let left_group_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let active_dot_color: Color = if is_active {
        pal.get_primary()
    } else {
        COLOR_TRANSPARENT
    };
    let active_dot_style: Style = style! {
        Width::Size(Length::Number(7.0))
        Height::Size(Length::Number(7.0))
        Paint::Radius(Length::Number(3.5))
        Paint::Background(active_dot_color)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let loc: AppLocale = state.active_locale_untracked();
    let label_str: String = settings_scheme_label(scheme, loc).to_string();
    let a11y_str: String = label_str.clone();
    let st_pick: AgentClientState = state.clone();
    let on_pick = move |_: &Event| {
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
        Paint::Background(pal.get_accent())
        Paint::Border(Border::new(card_border.get_width(), card_border.get_color()))
        Paint::Radius(Length::Number(card_radius))
    }
    .get_paint();
    let ctx: Context = Context::current();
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
    F: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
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
        Width::Size(Length::Number(SET_ICON_BTN_PX))
        Height::Size(Length::Number(SET_ICON_BTN_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let icon_style: Style = style! {
        Width::Size(Length::Number(icon_side))
        Height::Size(Length::Number(icon_side))
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_glyph = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(init_tok).get_palette();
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
    let ctx: Context = Context::current();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (toggle_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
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
                Paint::Background(lp.get_accent())
                Paint::Border(Border::new(lg.get_border_width(), next_border))
                Paint::Radius(Length::Number(lg.get_radius_md()))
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
            UiThemeState::mark_owned(tree, &[btn]);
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
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let lg: ThemeGeometry = cur_tok.get_geometry();
        let pill_radius: f32 = lg.get_radius_md();
        let border_w: f32 = lg.get_border_width();
        let active_prefix: &str = t(active_loc, I18N_KEY_LOCALE_ACTIVE_PREFIX);
        let active_native: &str = locale_native_label(active_loc);
        let status_text: String = format!("{active_prefix} {active_native}");
        let status_style: Style = style! {
            Text::Size(Length::Number(11.5))
            Text::Color(lp.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
        };
        let status_node: NodeId = view! {
            text {
                style: status_style
                { status_text }
            }
        };
        let mut pills: Vec<NodeId> = Vec::with_capacity(AppLocale::all_picker().len());
        let ctx_p: Context = Context::current();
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
                Width::Size(Length::FitContent)
                Height::Size(Length::Number(SET_LOCALE_PILL_H_PX))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Space::Padding(Edges::new(0.0, SET_LOCALE_PILL_PAD_X_PX, 0.0, SET_LOCALE_PILL_PAD_X_PX))
                Paint::Background(pill_bg)
                Paint::Border(Border::new(border_w, pill_border_col))
                Paint::Radius(Length::Number(pill_radius))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let lbl_style: Style = style! {
                Text::Size(Length::Number(SET_LOCALE_PILL_FONT_PX))
                Text::Weight(FontWeight::Medium)
                Text::Color(pill_fg)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let st_click: AgentClientState = st_lang.clone();
            let on_pick = move |_: &Event| {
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
                Paint::Background(hover_bg)
                Paint::Border(Border::new(border_w, pill_border_col))
                Paint::Radius(Length::Number(pill_radius))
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
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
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
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let lang_body: NodeId = view! {
        column {
            style: lang_col_style
            bind_children: build_lang_body
        }
    };
    let no_shrink_style: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(init_loc, I18N_KEY_LOCALE_SECTION_TITLE).to_string()
            tokens: tokens
            style: no_shrink_style
            { lang_body }
        }
    }
}

/// Mounts the General Settings category (`Language`, `Theme` with compact 17-scheme palette picker, `Output Verbosity`, and `Workspace`).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<ThemeModePreference>` - Reactive System/Light/Dark preference signal.
/// - `Signal<usize>` - Reactive Output Display Level segmented index signal.
///
/// # Returns
///
/// - `NodeId` - Mounted General settings category content column handle.
fn mount_general_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    mode_pref_sig: Signal<ThemeModePreference>,
    output_level_idx: Signal<usize>,
) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let language_section: NodeId = mount_language_section(state, tokens);
    let build_mode_icons = move || -> Vec<NodeId> {
        let cur_pref: ThemeModePreference = mode_pref_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let on_sys = move |_: &Event| {
            let _: bool = mode_pref_sig.set_if_changed(ThemeModePreference::System);
        };
        let sys_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Cpu,
            t(loc, I18N_KEY_SETTINGS_A11Y_MODE_SYSTEM),
            cur_pref == ThemeModePreference::System,
            cur_tok,
            on_sys,
        );
        let on_light = move |_: &Event| {
            let _: bool = mode_pref_sig.set_if_changed(ThemeModePreference::Light);
        };
        let light_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Sun,
            t(loc, I18N_KEY_SETTINGS_A11Y_MODE_LIGHT),
            cur_pref == ThemeModePreference::Light,
            cur_tok,
            on_light,
        );
        let on_dark = move |_: &Event| {
            let _: bool = mode_pref_sig.set_if_changed(ThemeModePreference::Dark);
        };
        let dark_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Moon,
            t(loc, I18N_KEY_SETTINGS_A11Y_MODE_DARK),
            cur_pref == ThemeModePreference::Dark,
            cur_tok,
            on_dark,
        );
        vec![sys_btn, light_btn, dark_btn]
    };
    let mode_icons_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let mode_icons_host: NodeId = view! {
        row {
            style: mode_icons_style
            bind_children: build_mode_icons
        }
    };
    let no_shrink_style: Style = settings_no_shrink_style();
    let dark_row: NodeId = view! {
        EuvSettingRow {
            title: t(loc, I18N_KEY_SET_ROW_DARK).to_string()
            control: mode_icons_host
            tokens: tokens
            style: no_shrink_style
        }
    };
    let st_reset: AgentClientState = state.clone();
    let on_reset = move |_: &Event| {
        st_reset.reset_preferences();
    };
    let reset_icon_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        t(loc, I18N_KEY_SET_BTN_RESET),
        SET_ICON_BTN_PX,
        tokens,
        on_reset,
    );
    let reset_no_shrink: Style = settings_no_shrink_style();
    let reset_row: NodeId = view! {
        EuvSettingRow {
            title: t(loc, I18N_KEY_SET_BTN_RESET).to_string()
            control: reset_icon_btn
            divider: false
            tokens: tokens
            style: reset_no_shrink
        }
    };
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let st_grid: AgentClientState = state.clone();
    let build_swatch_grid = move || -> Vec<NodeId> {
        let cur_mode: ThemeMode = mode_sig.get();
        let active_scheme: DesignScheme = scheme_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let mut cards: Vec<NodeId> = Vec::with_capacity(17);
        for scheme in DesignScheme::all().into_iter() {
            let is_active: bool = scheme == active_scheme;
            cards.push(mount_scheme_swatch_card(
                scheme, cur_mode, is_active, cur_tok, &st_grid,
            ));
        }
        let grid_node: NodeId = view! {
            EuvResponsiveGrid {
                tokens: cur_tok
                cols_compact: 2
                cols_medium: 3
                cols_expanded: 4
                gap: SPACE_XS
                children: cards
            }
        };
        vec![grid_node]
    };
    let grid_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let swatch_grid: NodeId = view! {
        column {
            style: grid_style
            bind_children: build_swatch_grid
        }
    };
    let schemes_open: Signal<bool> = Signal::new(false);
    let schemes_collapse: NodeId = view! {
        EuvCollapsible {
            open: schemes_open
            title: t(loc, I18N_KEY_SETTINGS_SEC_SCHEMES_COLLAPSE).to_string()
            content: swatch_grid
            tokens: tokens
        }
    };
    let mode_no_shrink: Style = settings_no_shrink_style();
    let mode_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_THEME).to_string()
            tokens: tokens
            style: mode_no_shrink
            { dark_row }
            { schemes_collapse }
            { reset_row }
        }
    };
    let output_level_section: NodeId = mount_output_level_section(state, tokens, output_level_idx);
    let workspace_section: NodeId = mount_workspace_switcher_section(state, tokens);
    let new_session_section: NodeId = mount_new_session_defaults_section(state, tokens);
    let updates_section: NodeId = mount_app_updates_section(state, tokens);
    let col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: col_style
            { language_section }
            { mode_section }
            { output_level_section }
            { workspace_section }
            { new_session_section }
            { updates_section }
        }
    }
}

/// Builds the reactive status detail, progress bar, and state-labeled action buttons for the Settings App Updates section.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active resolved design tokens.
/// - `&ReleaseUpdateSnapshot` - Current immutable updater snapshot.
/// - `AppLocale` - Active resolved UI locale.
///
/// # Returns
///
/// - `NodeId` - Mounted column node containing metadata, badges, progress, and actions.
fn build_settings_update_body(
    state: &AgentClientState,
    tokens: ThemeTokens,
    snap: &ReleaseUpdateSnapshot,
    loc: AppLocale,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let full_app_active: bool = state.is_guest_hot_swap_active();
    let can_rollback: bool = state.can_rollback_app_wasm();
    let effective_raw: String = state.effective_app_version();
    let effective_clean: &str = effective_raw.trim().trim_start_matches('v');
    let effective_label: String = if full_app_active {
        format!("v{effective_clean} (WASM)")
    } else if effective_clean.is_empty() {
        format!("v{}", snap.get_current_version().trim_start_matches('v'))
    } else {
        format!("v{effective_clean}")
    };
    let target_label: String = ReleaseTarget::current().label();
    let latest_label: String = if snap.get_latest_version().is_empty() {
        t(loc, I18N_KEY_SETTINGS_UPD_NOT_CHECKED).to_string()
    } else {
        format!("v{}", snap.get_latest_version().trim_start_matches('v'))
    };
    let wasm_label: String = if full_app_active {
        format!("v{effective_clean}")
    } else if snap.get_wasm_version() == 0 {
        t(loc, I18N_KEY_SETTINGS_UPD_BUILTIN).to_string()
    } else {
        format!(
            "v{}",
            I18nLabels::format_packed_version_code(snap.get_wasm_version())
        )
    };
    let meta_desc: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new(
                t(loc, I18N_KEY_SETTINGS_UPDATE_EFFECTIVE_VERSION).to_string(),
                effective_label,
            ),
            EuvDescriptionItem::new(
                t(loc, I18N_KEY_SETTINGS_UPD_TARGET).to_string(),
                target_label,
            ),
            EuvDescriptionItem::new(
                t(loc, I18N_KEY_SETTINGS_UPD_LATEST).to_string(),
                latest_label,
            ),
            EuvDescriptionItem::new(t(loc, I18N_KEY_SETTINGS_UPD_WASM).to_string(), wasm_label),
        ],
        tokens,
    )
    .columns(2)
    .bordered(true)
    .mount();
    let phase: ReleaseUpdatePhase = snap.get_phase();
    let mut status_nodes: Vec<NodeId> = Vec::new();
    let localized_summary: String = if !snap.get_error().trim().is_empty() {
        I18nLabels::localize_updater_error(loc, snap.get_error().trim())
    } else {
        I18nLabels::localize_updater_detail(loc, snap)
    };
    let show_sha256_ok: bool = snap.get_sha256_verified()
        && snap.get_error().trim().is_empty()
        && matches!(
            phase,
            ReleaseUpdatePhase::ReadyToInstall
                | ReleaseUpdatePhase::Installing
                | ReleaseUpdatePhase::AppliedWasm
        );
    let summary_text: String = if show_sha256_ok {
        let verified_lbl: &str = t(loc, I18N_KEY_SETTINGS_UPD_SHA256_OK);
        if localized_summary.is_empty() {
            verified_lbl.to_string()
        } else if localized_summary.contains(verified_lbl) {
            localized_summary
        } else {
            format!("{localized_summary} · {verified_lbl}")
        }
    } else {
        localized_summary
    };
    let summary_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Color(if phase == ReleaseUpdatePhase::Failed {
            pal.readable_foreground_with(pal.get_destructive(), pal.get_card())
            } else {
                pal.readable_foreground_with(pal.get_muted_foreground(), pal.get_card())
        })
        Text::Overflow(TextOverflow::Wrap)
    };
    if !summary_text.is_empty() {
        status_nodes.push(view! {
            text {
                style: summary_style
                { summary_text }
            }
        });
    }
    let mut progress_nodes: Vec<NodeId> = Vec::new();
    if matches!(
        phase,
        ReleaseUpdatePhase::Downloading | ReleaseUpdatePhase::Verifying
    ) {
        let prog_bar: NodeId = view! {
            EuvProgress {
                value: snap.progress_fraction()
                tokens: tokens
            }
        };
        let prog_caption: String = if phase == ReleaseUpdatePhase::Verifying {
            let note: &str = t(loc, I18N_KEY_SETTINGS_UPD_NOTIFY_NOTE);
            if snap.get_total_bytes() > 0 {
                format!(
                    "{} · {} / {} (100%) · {note}",
                    snap.get_asset_name(),
                    ReleaseInfo::format_bytes(snap.get_total_bytes()),
                    ReleaseInfo::format_bytes(snap.get_total_bytes()),
                )
            } else if snap.get_downloaded_bytes() > 0 {
                format!(
                    "{} · {} · {note}",
                    snap.get_asset_name(),
                    ReleaseInfo::format_bytes(snap.get_downloaded_bytes()),
                )
            } else {
                note.to_string()
            }
        } else if snap.get_total_bytes() > 0 {
            format!(
                "{} · {} / {} ({}%)",
                snap.get_asset_name(),
                ReleaseInfo::format_bytes(snap.get_downloaded_bytes()),
                ReleaseInfo::format_bytes(snap.get_total_bytes()),
                snap.progress_percent().unwrap_or(0),
            )
        } else {
            format!(
                "{} · {}",
                snap.get_asset_name(),
                ReleaseInfo::format_bytes(snap.get_downloaded_bytes()),
            )
        };
        let caption_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(pal.get_muted_foreground())
        };
        progress_nodes.push(prog_bar);
        progress_nodes.push(view! {
            text {
                style: caption_style
                { prog_caption }
            }
        });
    }
    let mut action_buttons: Vec<NodeId> = Vec::new();
    let install_ready: bool = matches!(
        phase,
        ReleaseUpdatePhase::ReadyToInstall | ReleaseUpdatePhase::Installing
    ) && !snap.get_local_path().is_empty();
    if !snap.is_busy() {
        let st_check: AgentClientState = state.clone();
        let on_check = move |_: &Event| {
            st_check.start_release_update_check();
        };
        let check_label: &str = if phase == ReleaseUpdatePhase::Failed && snap.release().is_none() {
            t(loc, I18N_KEY_SETTINGS_UPD_BTN_RETRY)
        } else if phase == ReleaseUpdatePhase::UpToDate {
            t(loc, I18N_KEY_SETTINGS_UPD_PHASE_UP_TO_DATE)
        } else {
            t(loc, I18N_KEY_SETTINGS_UPD_BTN_CHECK)
        };
        let check_btn: NodeId = if install_ready {
            view! {
                EuvButton {
                    label: check_label.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_check
                }
            }
        } else {
            view! {
                EuvButton {
                    label: check_label.to_string()
                    tokens: tokens
                    small()
                    on_click: on_check
                }
            }
        };
        action_buttons.push(check_btn);
        let can_download_update: bool = snap.has_update()
            && !matches!(
                phase,
                ReleaseUpdatePhase::Idle | ReleaseUpdatePhase::UpToDate
            );
        if can_download_update
            && phase != ReleaseUpdatePhase::AppliedWasm
            && snap.get_selection().wasm().is_some()
        {
            let st_wasm: AgentClientState = state.clone();
            let on_wasm = move |_: &Event| {
                st_wasm.start_release_download(ReleaseUpdateKind::WasmDynamic);
            };
            action_buttons.push(view! {
                EuvButton {
                    label: t(loc, I18N_KEY_SETTINGS_UPD_BTN_WASM).to_string()
                    tokens: tokens
                    secondary()
                    small()
                    on_click: on_wasm
                }
            });
        }
        if can_download_update
            && !install_ready
            && let Some(inst) = snap.get_selection().installer()
        {
            let st_inst: AgentClientState = state.clone();
            let on_inst = move |_: &Event| {
                st_inst.start_release_download(ReleaseUpdateKind::Installer);
            };
            let inst_label: String = format!(
                "{} ({})",
                t(loc, I18N_KEY_SETTINGS_UPD_BTN_INSTALLER),
                inst.get_name()
            );
            action_buttons.push(view! {
                EuvButton {
                    label: inst_label
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_inst
                }
            });
        }
    } else {
        let busy_label: String = match phase {
            ReleaseUpdatePhase::Checking => {
                format!("{}…", t(loc, I18N_KEY_SETTINGS_UPD_PHASE_CHECKING))
            }
            ReleaseUpdatePhase::Verifying => {
                format!("{}…", t(loc, I18N_KEY_SETTINGS_UPD_PHASE_VERIFYING))
            }
            ReleaseUpdatePhase::Downloading => {
                let base: &str = t(loc, I18N_KEY_SETTINGS_UPD_PHASE_DOWNLOADING);
                if let Some(pct) = snap.progress_percent() {
                    format!("{base} {pct}%")
                } else {
                    format!("{base}…")
                }
            }
            _ => t(loc, I18N_KEY_SETTINGS_UPD_PHASE_CHECKING).to_string(),
        };
        action_buttons.push(view! {
            EuvButton {
                label: busy_label
                tokens: tokens
                secondary()
                small()
                disabled: true
            }
        });
        let st_cancel: AgentClientState = state.clone();
        let on_cancel = move |_: &Event| {
            st_cancel.cancel_release_download();
        };
        action_buttons.push(view! {
            EuvButton {
                label: t(loc, I18N_KEY_SETTINGS_UPD_BTN_CANCEL).to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_cancel
            }
        });
    }
    if install_ready {
        let st_run: AgentClientState = state.clone();
        let on_run = move |_: &Event| {
            st_run.install_ready_release();
        };
        action_buttons.push(view! {
            EuvButton {
                label: t(loc, I18N_KEY_SETTINGS_UPD_BTN_INSTALL_NOW).to_string()
                tokens: tokens
                small()
                on_click: on_run
            }
        });
    }
    if can_rollback {
        let st_rollback: AgentClientState = state.clone();
        let on_rollback = move |_: &Event| {
            st_rollback.rollback_release_app_wasm();
        };
        action_buttons.push(view! {
            EuvButton {
                label: t(loc, I18N_KEY_SETTINGS_UPDATE_ROLLBACK_WASM).to_string()
                tokens: tokens
                secondary()
                small()
                on_click: on_rollback
            }
        });
    }
    if snap.get_wasm_version() > 0 || full_app_active {
        let st_restore: AgentClientState = state.clone();
        let on_restore = move |_: &Event| {
            st_restore.restore_release_app_wasm();
        };
        action_buttons.push(view! {
            EuvButton {
                label: t(loc, I18N_KEY_SETTINGS_UPDATE_RESTORE_BUILTIN).to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_restore
            }
        });
    }
    if let Some(rel) = snap.release()
        && !rel.get_html_url().is_empty()
    {
        let rel_url: String = rel.get_html_url().clone();
        let on_rel = move |_: &Event| {
            let _: bool = SystemCapabilities::open_external_url(&rel_url);
        };
        action_buttons.push(view! {
            EuvButton {
                label: t(loc, I18N_KEY_SETTINGS_UPD_BTN_OPEN_RELEASE).to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_rel
            }
        });
    }
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let status_row_nodes: Vec<NodeId> = if status_nodes.is_empty() {
        Vec::new()
    } else {
        let status_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(SPACE_XS))
        };
        vec![view! {
            row {
                style: status_row_style
                ..status_nodes
            }
        }]
    };
    let mut actions_row: EuvActionRow = EuvActionRow::new();
    let _: &mut EuvActionRow = actions_row.set_children(action_buttons);
    let actions_node: NodeId = actions_row.mount();
    let mut detail_nodes: Vec<NodeId> = status_row_nodes;
    detail_nodes.extend(progress_nodes);
    let version_history: Vec<GuestVersionHistoryEntry> = state.app_wasm_version_history();
    if !version_history.is_empty() {
        let geo: ThemeGeometry = tokens.get_geometry();
        let hist_box_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::all(SPACE_SM))
            Paint::Background(pal.get_muted())
            Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geo.get_radius_md()))
        };
        let hist_title_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pal.readable_foreground_with(pal.get_foreground(), pal.get_muted()))
        };
        let hist_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let hist_meta_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(pal.readable_foreground_with(pal.get_muted_foreground(), pal.get_muted()))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let mut hist_rows: Vec<NodeId> = Vec::with_capacity(version_history.len().min(6));
        for entry in version_history.into_iter().take(6) {
            let ver_clean: &str = entry.get_version().trim().trim_start_matches('v');
            let sha_full: String = entry.get_sha256().clone();
            let sha_short: &str = sha_full.get(..sha_full.len().min(10)).unwrap_or("");
            let src_tag: &str = entry.get_source().trim();
            let meta_label: String = if src_tag.is_empty() {
                format!("v{ver_clean} · {sha_short}")
            } else {
                format!("v{ver_clean} ({src_tag}) · {sha_short}")
            };
            let trailing_node: NodeId = if entry.get_active() {
                view! {
                    EuvBadge {
                        label: t(loc, I18N_KEY_SETTINGS_UPD_BADGE_ACTIVE).to_string()
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                }
            } else {
                let st_sw: AgentClientState = state.clone();
                let sha_click: String = sha_full;
                view! {
                    EuvButton {
                        label: t(loc, I18N_KEY_SETTINGS_UPD_BTN_SWITCH).to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: move |_: &Event| {
                            let _: Result<(), String> = st_sw.switch_release_wasm_version(&sha_click);
                        }
                    }
                }
            };
            hist_rows.push(view! {
                row {
                    style: hist_row_style
                    text {
                        style: hist_meta_style
                        { meta_label }
                    }
                    { trailing_node }
                }
            });
        }
        detail_nodes.push(view! {
            column {
                style: hist_box_style
                text {
                    style: hist_title_style
                    { t(loc, I18N_KEY_SETTINGS_UPD_VERSION_HISTORY) }
                }
                ..hist_rows
            }
        });
    }
    let quarantined_hashes: Vec<String> = state.quarantined_app_wasm_sha256s();
    if !quarantined_hashes.is_empty() {
        let geo: ThemeGeometry = tokens.get_geometry();
        let q_bg: Color =
            ThemeTokens::blend_over(pal.get_destructive().with_alpha(18), pal.get_card());
        let q_fg: Color = pal.readable_foreground_with(pal.get_destructive(), q_bg);
        let q_box_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(4.0))
            Space::Padding(Edges::all(SPACE_SM))
            Paint::Background(q_bg)
            Paint::Border(Border::new(geo.get_border_width(), pal.get_destructive().with_alpha(110)))
            Paint::Radius(Length::Number(geo.get_radius_md()))
        };
        let q_title_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(q_fg)
        };
        let q_list_text: String = quarantined_hashes
            .iter()
            .take(6)
            .map(|sha: &String| sha.get(..sha.len().min(12)).unwrap_or(sha.as_str()))
            .collect::<Vec<&str>>()
            .join(", ");
        let q_hash_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(q_fg)
            Text::Overflow(TextOverflow::Wrap)
        };
        detail_nodes.push(view! {
            column {
                style: q_box_style
                text {
                    style: q_title_style
                    { t(loc, I18N_KEY_SETTINGS_UPD_QUARANTINED_TITLE) }
                }
                text {
                    style: q_hash_style
                    { q_list_text }
                }
            }
        });
    }
    view! {
        column {
            style: body_style
            { meta_desc }
            ..detail_nodes
            { actions_node }
        }
    }
}

/// Mounts the Settings App Updates section wired to `ReleaseUpdateController` and `RELEASE_HOT_UPDATE_SLOT`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvSection` handle for checking and applying release updates.
#[must_use]
fn mount_app_updates_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let mut ctx: Context = Context::current();
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let update_host: NodeId = ctx.view(host_style);
    let snap_sig: Signal<ReleaseUpdateSnapshot> = state.get_release_update_snapshot();
    let hot_status_sig: Signal<String> = state.get_hot_update_status();
    let loc_sig: Signal<AppLocale> = state.get_active_locale();
    let st_bind: AgentClientState = state.clone();
    ctx.bind_children(update_host, move || {
        let snap: ReleaseUpdateSnapshot = snap_sig.get();
        let _hot_status: String = hot_status_sig.get();
        let cur_loc: AppLocale = loc_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        vec![build_settings_update_body(
            &st_bind, live_tok, &snap, cur_loc,
        )]
    });
    let slot_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_SM))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    };
    let slot_text_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Color(pal.readable_foreground_with(pal.get_muted_foreground(), pal.get_muted()))
        Text::Overflow(TextOverflow::Wrap)
    };
    let no_shrink: Style = settings_no_shrink_style();
    let hot_update_row: NodeId = mount_hot_update_endpoint_section(state, tokens);
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SETTINGS_SEC_UPDATES).to_string()
            subtitle: t(loc, I18N_KEY_SETTINGS_UPDATES_SUB)
            tokens: tokens
            style: no_shrink
            { update_host }
            { hot_update_row }
            slot {
                id: RELEASE_HOT_UPDATE_SLOT
                row {
                    style: slot_box_style
                    text {
                        style: slot_text_style
                        { t(loc, I18N_KEY_SETTINGS_UPD_SLOT_FALLBACK) }
                    }
                }
            }
        }
    }
}

/// Mounts the compact CLI Hot-Update Server endpoint configuration row inside Settings -> General -> Updates.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted CLI hot-update endpoint configuration block.
#[must_use]
fn mount_hot_update_endpoint_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let url_sig: Signal<String> = state.get_hot_update_url_input();
    let status_sig: Signal<String> = state.get_hot_update_status();
    let url_input: NodeId = view! {
        EuvInput {
            value: url_sig
            placeholder: SET_HOT_UPDATE_URL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let url_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_HOT_UPDATE_URL_LABEL).to_string()
            error: String::new()
            control: url_input
            tokens: tokens
        }
    };
    let st_conn: AgentClientState = state.clone();
    let on_connect = move |_: &Event| {
        let raw_url: String = st_conn.get_hot_update_url_input().get_untracked();
        let prefs: UserPreferences = st_conn.get_user_preferences().get_untracked();
        st_conn.configure_hot_update_endpoint(
            &raw_url,
            prefs.get_hot_update_project(),
            prefs.get_hot_update_channel(),
        );
    };
    let st_disc: AgentClientState = state.clone();
    let on_disconnect = move |_: &Event| {
        let prefs: UserPreferences = st_disc.get_user_preferences().get_untracked();
        st_disc.configure_hot_update_endpoint(
            "",
            prefs.get_hot_update_project(),
            prefs.get_hot_update_channel(),
        );
    };
    let connect_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_PAIR_BTN_CONNECT).to_string()
            tokens: tokens
            small()
            on_click: on_connect
        }
    };
    let disconnect_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_PAIR_BTN_DISCONNECT).to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_disconnect
        }
    };
    let st_badge_loc: AgentClientState = state.clone();
    let build_hot_status = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_loc: AppLocale = st_badge_loc.active_locale_untracked();
        let status_text: String = status_sig.get();
        let display_label: String =
            if status_text.trim().is_empty() || status_text == HOT_UPDATE_STATUS_IDLE {
                t(cur_loc, I18N_KEY_STATUS_DISCONNECTED).to_string()
            } else {
                status_text.clone()
            };
        let tone: EuvTone = if status_text.starts_with(HOT_UPDATE_STATUS_CONNECTED_PREFIX)
            || status_text.starts_with(HOT_UPDATE_STATUS_APPLIED_PREFIX)
        {
            EuvTone::Success
        } else if status_text.starts_with(HOT_UPDATE_STATUS_ERROR_PREFIX) {
            EuvTone::Destructive
        } else if status_text.starts_with(HOT_UPDATE_STATUS_DISCONNECTED_PREFIX)
            || status_text == HOT_UPDATE_STATUS_DISCONNECTED
        {
            EuvTone::Warning
        } else {
            EuvTone::Neutral
        };
        vec![view! {
            EuvBadge {
                label: display_label
                tone: tone
                tokens: cur_tok
            }
        }]
    };
    let badge_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let badge_host: NodeId = view! {
        row {
            style: badge_host_style
            bind_children: build_hot_status
        }
    };
    let controls_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: wrap_style
            { url_field }
            row {
                style: controls_row_style
                { connect_btn }
                { disconnect_btn }
                { badge_host }
            }
        }
    }
}

/// Returns the shared non-shrinking flex style reused across vertically stacked Settings sections and rows.
///
/// # Returns
///
/// - `Style` - Style setting `Flex::Shrink(FlexFactor::None)`.
#[must_use]
fn settings_no_shrink_style() -> Style {
    style! {
        Flex::Shrink(FlexFactor::None)
    }
}

/// Returns a responsive wrapping 2-column `(row_style, cell_style)` pair whose cells stack on narrow viewports below `min_px`.
///
/// # Arguments
///
/// - `f32` - Minimum logical cell width in pixels before wrapping to a single column.
///
/// # Returns
///
/// - `(Style, Style)` - Outer flex-wrap row style and inner responsive column cell style.
#[must_use]
fn settings_pair_row_styles(min_px: f32) -> (Style, Style) {
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(min_px))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    (row_style, cell_style)
}

/// Mounts the Tier-2 New-Session Defaults section configuring workspace, permission mode, and model defaults applied to newly created conversations without mutating existing sessions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted New-Session Defaults section handle.
#[must_use]
fn mount_new_session_defaults_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let init_defs: NewSessionDefaults = state
        .get_user_preferences()
        .get_untracked()
        .get_new_session_defaults()
        .clone();
    let ws_draft: Signal<String> = Signal::new(init_defs.get_default_workspace_path().clone());
    let model_draft: Signal<String> = Signal::new(init_defs.get_default_model_profile_id().clone());
    let init_perm_idx: usize = match init_defs.get_default_permission_mode() {
        PermissionMode::PlanReadOnly => 1,
        PermissionMode::Yolo => 2,
        _ => 0,
    };
    let perm_idx: Signal<usize> = Signal::new(init_perm_idx);
    let st_save: AgentClientState = state.clone();
    let on_save = move |_: &Event| {
        let mut prefs: UserPreferences = st_save.get_user_preferences().get_untracked();
        let mut defs: NewSessionDefaults = prefs.get_new_session_defaults().clone();
        let chosen_perm: PermissionMode = match perm_idx.get_untracked() {
            1 => PermissionMode::PlanReadOnly,
            2 => PermissionMode::Yolo,
            _ => PermissionMode::AskAlways,
        };
        let _: &mut NewSessionDefaults = defs
            .set_default_workspace_path(ws_draft.get_untracked().trim().to_string())
            .set_default_model_profile_id(model_draft.get_untracked().trim().to_string())
            .set_default_permission_mode(chosen_perm);
        let _: &mut UserPreferences = prefs.set_new_session_defaults(defs);
        st_save.update_preferences(prefs);
    };
    let save_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let save_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_SAVE).to_string()
            tokens: tokens
            small()
            style: save_btn_style
            on_click: on_save
        }
    };
    let ws_input: NodeId = view! {
        EuvInput {
            value: ws_draft
            placeholder: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_WS_PLACEHOLDER).to_string()
            tokens: tokens
            trailing: save_btn
        }
    };
    let ws_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_WS).to_string()
            error: String::new()
            control: ws_input
            tokens: tokens
        }
    };
    let model_input: NodeId = view! {
        EuvInput {
            value: model_draft
            placeholder: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_MODEL_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let model_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_MODEL).to_string()
            error: String::new()
            control: model_input
            tokens: tokens
        }
    };
    let perm_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(loc, I18N_KEY_APPROVAL_ASK).to_string(),
                t(loc, I18N_KEY_PERM_OPT_PLAN).to_string(),
                t(loc, I18N_KEY_APPROVAL_YOLO).to_string(),
            ]
            selected: perm_idx
            tokens: tokens
        }
    };
    let perm_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_PERM).to_string()
            error: String::new()
            control: perm_seg
            tokens: tokens
        }
    };
    let (defaults_row_style, defaults_cell_style): (Style, Style) =
        settings_pair_row_styles(SET_PAIR_WIDE_FIELD_MIN_PX);
    let model_perm_row: NodeId = view! {
        row {
            style: defaults_row_style
            column {
                style: defaults_cell_style
                { model_field }
            }
            column {
                style: defaults_cell_style
                { perm_field }
            }
        }
    };
    let no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SETTINGS_SEC_NEW_SESSION).to_string()
            subtitle: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_SUB)
            tokens: tokens
            style: no_shrink
            { ws_field }
            { model_perm_row }
        }
    }
}

/// Mounts the Output Display Level selector and complete 3-tier explanation card highlighting the active Chat verbosity level.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<usize>` - Bound segmented index signal (`0=AiOnly`, `1=ToolCalls`, `2=FullProcess`).
///
/// # Returns
///
/// - `NodeId` - Mounted Output Display Level section handle.
#[must_use]
fn mount_output_level_section(
    state: &AgentClientState,
    tokens: ThemeTokens,
    output_level_idx: Signal<usize>,
) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let seg_node: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(loc, I18N_KEY_SET_OUTPUT_AI_ONLY).to_string(),
                t(loc, I18N_KEY_SET_OUTPUT_TOOL_CALLS).to_string(),
                t(loc, I18N_KEY_SET_OUTPUT_FULL_PROCESS).to_string(),
            ]
            selected: output_level_idx
            tokens: tokens
        }
    };
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let build_level_guide = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let cur_loc: AppLocale = locale_sig.get();
        let active_idx: usize = output_level_idx.get();
        let levels: [(usize, &str, &str); 3] = [
            (
                0,
                t(cur_loc, I18N_KEY_SET_OUTPUT_AI_ONLY),
                t(cur_loc, I18N_KEY_SET_OUTPUT_AI_ONLY_DESC),
            ),
            (
                1,
                t(cur_loc, I18N_KEY_SET_OUTPUT_TOOL_CALLS),
                t(cur_loc, I18N_KEY_SET_OUTPUT_TOOL_CALLS_DESC),
            ),
            (
                2,
                t(cur_loc, I18N_KEY_SET_OUTPUT_FULL_PROCESS),
                t(cur_loc, I18N_KEY_SET_OUTPUT_FULL_PROCESS_DESC),
            ),
        ];
        let mut cards: Vec<NodeId> = Vec::with_capacity(3);
        for (idx, title_str, desc_str) in levels.into_iter() {
            let is_active: bool = idx == active_idx;
            let row_bg: Color = if is_active {
                lp.get_accent()
            } else {
                lp.get_background()
            };
            let row_border: Color = if is_active {
                lp.get_primary()
            } else {
                lp.get_border()
            };
            let title_col: Color = if is_active {
                lp.get_primary()
            } else {
                lp.get_foreground()
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(3.0))
                Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
                Paint::Background(row_bg)
                Paint::Border(Border::new(lg.get_border_width(), row_border))
                Paint::Radius(Length::Number(lg.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let title_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(title_col)
                Interact::PointerEvents(PointerEvents::None)
            };
            let desc_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(lp.get_muted_foreground())
                Text::LineHeight(LineHeight::Number(1.4))
                Interact::PointerEvents(PointerEvents::None)
            };
            let title_owned: String = title_str.to_string();
            let desc_owned: String = desc_str.to_string();
            let on_select = move |_: &Event| {
                let _: bool = output_level_idx.set_if_changed(idx);
            };
            let item: NodeId = view! {
                column {
                    style: card_style
                    role: A11yRole::Button
                    a11y_label: title_owned.clone()
                    on_click: on_select
                    text {
                        style: title_style
                        { title_owned }
                    }
                    text {
                        style: desc_style
                        { desc_owned }
                    }
                }
            };
            cards.push(item);
        }
        cards
    };
    let guide_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let guide_host: NodeId = view! {
        column {
            style: guide_host_style
            bind_children: build_level_guide
        }
    };
    let output_no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_OUTPUT_LEVEL).to_string()
            tokens: tokens
            style: output_no_shrink
            { seg_node }
            { guide_host }
        }
    }
}

/// Mounts the Agent & Safety category (`Persona`, `Context Compaction`, and `Sub-Agent Concurrency`).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<String>` - Reactive persona editor text signal.
/// - `Signal<bool>` - Reactive auto-compact enabled switch signal.
/// - `[Signal<String>; 4]` - `[compact_threshold_draft, compact_keep_ratio_draft, max_tool_calls_draft, max_subagents_draft]` numeric input signals.
///
/// # Returns
///
/// - `NodeId` - Mounted Agent & Safety category content column handle.
fn mount_agent_safety_tab(
    state: &AgentClientState,
    tokens: ThemeTokens,
    persona_draft: Signal<String>,
    auto_compact_checked: Signal<bool>,
    numeric_drafts: [Signal<String>; 4],
) -> NodeId {
    let [
        compact_threshold_draft,
        compact_keep_ratio_draft,
        max_tool_calls_draft,
        max_subagents_draft,
    ]: [Signal<String>; 4] = numeric_drafts;
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let msgs_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let tele_sig: Signal<String> = state.get_composer_telemetry();
    let model_store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let loc: AppLocale = state.active_locale_untracked();
    let st_ctx_badge: AgentClientState = state.clone();
    let build_ctx_status = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let prefs: UserPreferences = prefs_sig.get();
        let _msg_len: usize = msgs_sig.with_ref(|items: &Vec<ChatMessageData>| items.len());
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
        let pct_str: String = pct.to_string();
        let thresh_str: String = thresh.to_string();
        let label: String = t_replace(
            loc,
            I18N_KEY_SETTINGS_COMPACT_SUMMARY,
            &[
                (I18N_PH_PCT, pct_str.as_str()),
                (I18N_PH_THRESH, thresh_str.as_str()),
                (I18N_PH_WINDOW, win_str.as_str()),
            ],
        );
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
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let ctx_status_host: NodeId = view! {
        row {
            style: ctx_status_row_style
            bind_children: build_ctx_status
        }
    };
    let auto_compact_row: NodeId = mount_setting_switch_row(
        t(loc, I18N_KEY_SETTINGS_ROW_AUTO_COMPACT_LABEL),
        auto_compact_checked,
        false,
        tokens,
    );
    let thresh_field: NodeId = mount_numeric_setting_field(
        t(loc, I18N_KEY_SETTINGS_FIELD_THRESHOLD),
        compact_threshold_draft,
        SET_FIELD_COMPACT_THRESHOLD_PLACEHOLDER,
        tokens,
    );
    let keep_ratio_field: NodeId = mount_numeric_setting_field(
        t(loc, I18N_KEY_SETTINGS_FIELD_KEEP_RATIO),
        compact_keep_ratio_draft,
        SET_FIELD_COMPACT_KEEP_RATIO_PLACEHOLDER,
        tokens,
    );
    let max_tools_field: NodeId = mount_numeric_setting_field(
        t(loc, I18N_KEY_SETTINGS_FIELD_MAX_TOOL_CALLS),
        max_tool_calls_draft,
        SET_FIELD_MAX_TOOL_CALLS_PLACEHOLDER,
        tokens,
    );
    let subagents_field: NodeId = mount_numeric_setting_field(
        t(loc, I18N_KEY_SETTINGS_FIELD_MAX_SUBAGENTS),
        max_subagents_draft,
        SET_FIELD_MAX_SUBAGENTS_PLACEHOLDER,
        tokens,
    );
    let num_cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(SET_AGENT_NUM_FIELD_MIN_PX))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let num_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let numeric_tuning_row: NodeId = view! {
        row {
            style: num_row_style
            column {
                style: num_cell_style
                { thresh_field }
            }
            column {
                style: num_cell_style
                { keep_ratio_field }
            }
            column {
                style: num_cell_style
                { max_tools_field }
            }
            column {
                style: num_cell_style
                { subagents_field }
            }
        }
    };
    let st_compact_now: AgentClientState = state.clone();
    let on_compact_now = move |_: &Event| {
        let _: bool = st_compact_now.compact_active_conversation(SET_COMPACT_TRIGGER_MANUAL);
    };
    let compact_now_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Replay,
        t(loc, I18N_KEY_SETTINGS_BTN_COMPACT_NOW),
        SET_ICON_BTN_PX,
        tokens,
        on_compact_now,
    );
    let compact_no_shrink: Style = settings_no_shrink_style();
    let compact_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_COMPACT).to_string()
            trailing_actions: vec![ctx_status_host, compact_now_btn]
            tokens: tokens
            style: compact_no_shrink
            { auto_compact_row }
            { numeric_tuning_row }
        }
    };
    let area_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(148.0))
    };
    let persona_area: NodeId = view! {
        EuvTextarea {
            value: persona_draft
            placeholder: t(loc, I18N_KEY_SETTINGS_FIELD_PERSONA_PLACEHOLDER).to_string()
            tokens: tokens
            style: area_style
        }
    };
    let persona_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_FIELD_PERSONA).to_string()
            error: String::new()
            control: persona_area
            tokens: tokens
        }
    };
    let build_status = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let text: String = persona_draft.get();
        let trimmed_len: usize = text.trim().len();
        let (label, tone): (String, EuvTone) = if trimmed_len == 0 {
            (
                t(loc, I18N_KEY_SETTINGS_PERSONA_BADGE_ZERO).to_string(),
                EuvTone::Success,
            )
        } else {
            let count_str: String = trimmed_len.to_string();
            (
                t_replace(
                    loc,
                    I18N_KEY_SETTINGS_PERSONA_ACTIVE_CHARS,
                    &[(I18N_PH_COUNT, count_str.as_str())],
                ),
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
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let status_host: NodeId = view! {
        row {
            style: status_row_style
            bind_children: build_status
        }
    };
    let st_clear: AgentClientState = state.clone();
    let on_clear = move |_: &Event| {
        let _: bool = persona_draft.set_if_changed(String::new());
        let mut next: UserPreferences = st_clear.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = next.set_custom_system_persona(String::new());
        st_clear.update_preferences(next);
    };
    let clear_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Trash,
        t(loc, I18N_KEY_SETTINGS_BTN_CLEAR_PERSONA),
        SET_ICON_BTN_PX,
        tokens,
        on_clear,
    );
    let persona_no_shrink: Style = settings_no_shrink_style();
    let persona_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_PERSONA).to_string()
            trailing_actions: vec![status_host, clear_btn]
            tokens: tokens
            style: persona_no_shrink
            { persona_field }
        }
    };
    let roles_section: NodeId = mount_subagent_roles_section(state, tokens);
    let sandbox_section: NodeId = mount_sandbox_workspace_section(state, tokens);
    let col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: col_style
            { persona_section }
            { compact_section }
            { roles_section }
            { sandbox_section }
        }
    }
}

/// Maps a [`SandboxMode`] variant to its localized `sandbox.mode_*` i18n key.
///
/// # Arguments
///
/// - `SandboxMode` - Sandbox confinement mode.
///
/// # Returns
///
/// - `&'static str` - Localization key from `app/src/i18n/const.rs`.
#[must_use]
fn sandbox_mode_i18n_key(mode: SandboxMode) -> &'static str {
    match mode {
        SandboxMode::ReadOnly => I18N_KEY_SANDBOX_MODE_READ_ONLY,
        SandboxMode::WorkspaceWrite => I18N_KEY_SANDBOX_MODE_WORKSPACE_WRITE,
        SandboxMode::Restricted => I18N_KEY_SANDBOX_MODE_RESTRICTED,
        SandboxMode::FullAccess => I18N_KEY_SANDBOX_MODE_FULL_ACCESS,
        SandboxMode::Disabled => I18N_KEY_SANDBOX_MODE_DISABLED,
    }
}

/// Maps a [`SandboxIsolationLevel`] variant to its localized `sandbox.isolation_*` i18n key.
///
/// # Arguments
///
/// - `SandboxIsolationLevel` - Honest host isolation boundary reported by the active backend.
///
/// # Returns
///
/// - `&'static str` - Localization key from `app/src/i18n/const.rs`.
#[must_use]
fn sandbox_isolation_i18n_key(level: SandboxIsolationLevel) -> &'static str {
    match level {
        SandboxIsolationLevel::OsKernelContainer => I18N_KEY_SANDBOX_ISOLATION_OS_CONTAINER,
        SandboxIsolationLevel::OsProfile => I18N_KEY_SANDBOX_ISOLATION_OS_PROFILE,
        SandboxIsolationLevel::ProcessRlimit => I18N_KEY_SANDBOX_ISOLATION_RLIMIT,
        SandboxIsolationLevel::PolicyOnly => I18N_KEY_SANDBOX_ISOLATION_POLICY_ONLY,
        SandboxIsolationLevel::None => I18N_KEY_SANDBOX_ISOLATION_NONE,
    }
}

/// Returns the 0-based selector pill index matching `policy` (`0=DenyAll`, `1=LoopbackOnly`, `2=AllowHosts`, `3=AllowAll`).
///
/// # Arguments
///
/// - `&SandboxNetworkPolicy` - Active outbound network egress policy.
///
/// # Returns
///
/// - `usize` - Selector pill index in `0..=3`.
#[must_use]
fn sandbox_network_mode_index(policy: &SandboxNetworkPolicy) -> usize {
    match policy {
        SandboxNetworkPolicy::DenyAll => 0,
        SandboxNetworkPolicy::LoopbackOnly => 1,
        SandboxNetworkPolicy::AllowHosts(_) => 2,
        SandboxNetworkPolicy::AllowAll => 3,
    }
}

/// Formats the host list of [`SandboxNetworkPolicy::AllowHosts`] as a comma-separated draft string.
///
/// # Arguments
///
/// - `&SandboxNetworkPolicy` - Active outbound network egress policy.
///
/// # Returns
///
/// - `String` - Comma-separated hosts or an empty string for other variants.
#[must_use]
fn sandbox_network_hosts_text(policy: &SandboxNetworkPolicy) -> String {
    match policy {
        SandboxNetworkPolicy::AllowHosts(hosts) => hosts.join(", "),
        _ => String::new(),
    }
}

/// Mounts one editable sandbox path list consisting of a labeled [`EuvInput`] with an inline trailing `Add` button and a reactive list of removable rows.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale for labels, placeholders, and accessibility strings.
/// - `(&'static str, &'static str, Option<&'static str>)` - Tuple of `(label_key, placeholder_key, optional_empty_key)`.
/// - `(Signal<String>, Signal<u64>, Signal<String>)` - Tuple of `(draft_input, sandbox_revision, shared_error_notice)`.
/// - `ThemeTokens` - Active design tokens.
/// - `(FA, FR, FG)` - Callbacks for `(add_entry, remove_entry, read_entries)`.
///
/// # Returns
///
/// - `NodeId` - Mounted vertical container handle holding the input field and reactive path rows.
#[must_use]
fn mount_sandbox_path_list_group<FA, FR, FG>(
    loc: AppLocale,
    keys: (&'static str, &'static str, Option<&'static str>),
    signals: (Signal<String>, Signal<u64>, Signal<String>),
    tokens: ThemeTokens,
    ops: (FA, FR, FG),
) -> NodeId
where
    FA: Fn(&str) -> Result<String, String> + 'static,
    FR: Fn(&str) -> bool + 'static,
    FG: Fn() -> Vec<String> + 'static,
{
    let (label_key, placeholder_key, empty_key): (
        &'static str,
        &'static str,
        Option<&'static str>,
    ) = keys;
    let (draft, rev_sig, error_sig): (Signal<String>, Signal<u64>, Signal<String>) = signals;
    let (add_fn, remove_fn, read_fn): (FA, FR, FG) = ops;
    let field_lbl: &str = t(loc, label_key);
    let placeholder_lbl: &str = t(loc, placeholder_key);
    let add_lbl: &str = t(loc, I18N_KEY_SANDBOX_BTN_ADD);
    let remove_lbl: &str = t(loc, I18N_KEY_SANDBOX_BTN_REMOVE);
    let add_rc: Rc<FA> = Rc::new(add_fn);
    let remove_rc: Rc<FR> = Rc::new(remove_fn);
    let read_rc: Rc<FG> = Rc::new(read_fn);
    let on_add = move |_: &Event| {
        let raw: String = draft.get_untracked();
        match add_rc(&raw) {
            Ok(_) => {
                let _: bool = draft.set_if_changed(String::new());
                let _: bool = error_sig.set_if_changed(String::new());
            }
            Err(err_msg) => {
                let display_err: String = if err_msg == ERR_WORKSPACE_OUTSIDE_ALLOWED_ROOTS {
                    t_replace(
                        loc,
                        I18N_KEY_SANDBOX_ERR_WORKSPACE_OUTSIDE_ROOTS,
                        &[(I18N_PH_PATH, raw.trim())],
                    )
                } else {
                    err_msg
                };
                let _: bool = error_sig.set_if_changed(display_err);
            }
        }
    };
    let add_btn: NodeId = mount_pair_fit_pill_btn_with_border(
        add_lbl.to_string(),
        format!("{add_lbl}: {field_lbl}"),
        EuvTone::Primary,
        tokens,
        false,
        on_add,
    );
    let input_node: NodeId = view! {
        EuvInput {
            value: draft
            placeholder: placeholder_lbl.to_string()
            tokens: tokens
            trailing: add_btn
        }
    };
    let field_node: NodeId = view! {
        EuvField {
            label: field_lbl.to_string()
            error: String::new()
            control: input_node
            tokens: tokens
        }
    };
    let build_list = move || -> Vec<NodeId> {
        let _: u64 = rev_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = cur_tok.get_palette();
        let geo: ThemeGeometry = cur_tok.get_geometry();
        let items: Vec<String> = read_rc();
        if items.is_empty() {
            let Some(ek) = empty_key else {
                return Vec::new();
            };
            let empty_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.0))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(pal.get_muted_foreground())
            };
            return vec![view! {
                text {
                    style: empty_style
                    { t(loc, ek) }
                }
            }];
        }
        let row_bg: Color = pal.get_secondary();
        let row_fg: Color = pal.readable_foreground_with(pal.get_foreground(), row_bg);
        let border_col: Color = pal.get_border();
        let border_w: f32 = geo.get_border_width();
        let radius_sm: f32 = geo.get_radius_sm();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(items.len());
        for item in items {
            let item_rm: String = item.clone();
            let rm_handler: Rc<FR> = Rc::clone(&remove_rc);
            let rm_a11y: String = format!("{remove_lbl}: {item}");
            let rm_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Close,
                &rm_a11y,
                SET_ICON_BTN_PX,
                cur_tok,
                move |_: &Event| {
                    let _: bool = rm_handler(&item_rm);
                    let _: bool = error_sig.set_if_changed(String::new());
                },
            );
            let item_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(SPACE_XS, SPACE_XS, SPACE_XS, SPACE_SM))
                Paint::Background(row_bg)
                Paint::Border(Border::new(border_w, border_col))
                Paint::Radius(Length::Number(radius_sm))
                Flex::Shrink(FlexFactor::None)
            };
            let item_txt_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Size(Length::Number(12.0))
                Text::Overflow(TextOverflow::Ellipsis)
                Text::Color(row_fg)
            };
            nodes.push(view! {
                row {
                    style: item_row_style
                    text {
                        style: item_txt_style
                        { item }
                    }
                    { rm_btn }
                }
            });
        }
        nodes
    };
    let list_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let list_host: NodeId = view! {
        column {
            style: list_col_style
            bind_children: build_list
        }
    };
    let group_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: group_style
            { field_node }
            { list_host }
        }
    }
}

/// Mounts the localized inner [`EuvSection`] for Sandbox & Workspace controls while preserving caller-owned reactive draft signals across locale and theme changes.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `AppLocale` - Active UI locale snapshot.
/// - `ThemeTokens` - Active design tokens.
/// - `[Signal<String>; 6]` - Draft signals `[roots, read_only, read_write, denied, allow_hosts, error_notice]`.
/// - `Signal<Option<SandboxMode>>` - Pending unconfirmed `FullAccess` or `Disabled` mode selection.
/// - `(Signal<bool>, Signal<bool>)` - Tuple of `(allow_hosts_input_open, require_os_isolation_checked)`.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvSection` handle.
#[must_use]
fn mount_sandbox_workspace_body(
    state: &AgentClientState,
    loc: AppLocale,
    tokens: ThemeTokens,
    drafts: [Signal<String>; 6],
    pending_confirm: Signal<Option<SandboxMode>>,
    flags: (Signal<bool>, Signal<bool>),
) -> NodeId {
    let [
        roots_draft,
        ro_draft,
        rw_draft,
        denied_draft,
        hosts_draft,
        error_sig,
    ]: [Signal<String>; 6] = drafts;
    let (allow_hosts_open, require_os_checked): (Signal<bool>, Signal<bool>) = flags;
    let rev_sig: Signal<u64> = state.get_sandbox_revision();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let heading_fg: Color = init_tok.get_palette().readable_foreground_with(
        init_tok.get_palette().get_foreground(),
        init_tok.get_palette().get_card(),
    );
    let heading_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Overflow(TextOverflow::Wrap)
        Text::Color(heading_fg)
    };
    let st_badge: AgentClientState = state.clone();
    let build_backend_badge = move || -> Vec<NodeId> {
        let _: u64 = rev_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let snap: SandboxStatusSnapshot = st_badge.sandbox_status_snapshot(0);
        let caps: &SandboxCapabilities = snap.get_capabilities();
        let iso: SandboxIsolationLevel = caps.get_isolation_level();
        let backend_str: &str = caps.get_backend().as_str();
        let iso_str: &str = t(loc, sandbox_isolation_i18n_key(iso));
        let cur_mode: SandboxMode = snap.get_policy().get_mode();
        let tone: EuvTone = if matches!(cur_mode, SandboxMode::FullAccess | SandboxMode::Disabled) {
            EuvTone::Destructive
        } else if iso.is_os_enforced() {
            EuvTone::Success
        } else {
            EuvTone::Warning
        };
        let label: String = format!("{backend_str} · {iso_str}");
        vec![view! {
            EuvBadge {
                label: label
                tone: tone
                tokens: cur_tok
            }
        }]
    };
    let badge_host_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::One)
    };
    let backend_badge_host: NodeId = view! {
        row {
            style: badge_host_style
            a11y_label: t(loc, I18N_KEY_SANDBOX_BACKEND_LABEL).to_string()
            bind_children: build_backend_badge
        }
    };
    let mode_group_lbl: &str = t(loc, I18N_KEY_SANDBOX_MODE_LABEL);
    let apply_lbl: &str = t(loc, I18N_KEY_SETTINGS_BTN_APPLY);
    let cancel_lbl: &str = t(loc, I18N_KEY_SETTINGS_UPD_BTN_CANCEL);
    let st_mode: AgentClientState = state.clone();
    let build_mode_panel = move || -> Vec<NodeId> {
        let _: u64 = rev_sig.get();
        let pending: Option<SandboxMode> = pending_confirm.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_mode: SandboxMode = st_mode.sandbox_engine().policy().get_mode();
        let all_modes: [SandboxMode; 5] = [
            SandboxMode::ReadOnly,
            SandboxMode::WorkspaceWrite,
            SandboxMode::Restricted,
            SandboxMode::FullAccess,
            SandboxMode::Disabled,
        ];
        let mut pills: Vec<NodeId> = Vec::with_capacity(all_modes.len());
        for mode in all_modes {
            let is_active: bool = cur_mode == mode;
            let is_pending: bool = pending == Some(mode);
            let is_risky: bool = matches!(mode, SandboxMode::FullAccess | SandboxMode::Disabled);
            let tone: EuvTone = if is_active || is_pending {
                if is_risky {
                    EuvTone::Destructive
                } else {
                    EuvTone::Primary
                }
            } else {
                EuvTone::Neutral
            };
            let mode_lbl: &str = t(loc, sandbox_mode_i18n_key(mode));
            let a11y: String = format!("{mode_group_lbl}: {mode_lbl}");
            let st_pick: AgentClientState = st_mode.clone();
            pills.push(mount_pair_fit_pill_btn(
                mode_lbl.to_string(),
                a11y,
                tone,
                cur_tok,
                move |_: &Event| {
                    let live_mode: SandboxMode = st_pick.sandbox_engine().policy().get_mode();
                    if is_risky && live_mode != mode {
                        let _: bool = pending_confirm.set_if_changed(Some(mode));
                        let _: bool = error_sig.set_if_changed(String::new());
                        return;
                    }
                    let _: bool = pending_confirm.set_if_changed(None);
                    if live_mode == mode {
                        return;
                    }
                    match st_pick.set_sandbox_mode(mode, false) {
                        Ok(()) => {
                            let _: bool = error_sig.set_if_changed(String::new());
                        }
                        Err(err_msg) => {
                            let _: bool = error_sig.set_if_changed(err_msg);
                        }
                    }
                },
            ));
        }
        let pills_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let mut pills_row_ref: NodeId = NodeId::default();
        let pills_row: NodeId = view! {
            row {
                node_ref: pills_row_ref
                style: pills_wrap_style
            }
        };
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_children(pills_row_ref, &pills);
            },
            (),
        );
        let mut out: Vec<NodeId> = vec![pills_row];
        if let Some(target_mode) = pending {
            let pal: ThemePalette = cur_tok.get_palette();
            let geo: ThemeGeometry = cur_tok.get_geometry();
            let box_bg: Color = pal.get_muted();
            let box_fg: Color = pal.readable_foreground_with(pal.get_foreground(), box_bg);
            let target_lbl: &str = t(loc, sandbox_mode_i18n_key(target_mode));
            let confirm_lbl: String = format!("{apply_lbl}: {target_lbl}");
            let st_confirm: AgentClientState = st_mode.clone();
            let confirm_btn: NodeId = mount_pair_fit_pill_btn(
                confirm_lbl.clone(),
                confirm_lbl,
                EuvTone::Destructive,
                cur_tok,
                move |_: &Event| {
                    let _: bool = pending_confirm.set_if_changed(None);
                    match st_confirm.set_sandbox_mode(target_mode, true) {
                        Ok(()) => {
                            let _: bool = error_sig.set_if_changed(String::new());
                        }
                        Err(err_msg) => {
                            let _: bool = error_sig.set_if_changed(err_msg);
                        }
                    }
                },
            );
            let cancel_btn: NodeId = mount_pair_fit_pill_btn(
                cancel_lbl.to_string(),
                cancel_lbl.to_string(),
                EuvTone::Neutral,
                cur_tok,
                move |_: &Event| {
                    let _: bool = pending_confirm.set_if_changed(None);
                },
            );
            let hint_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.0))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(box_fg)
            };
            let btn_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let box_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(box_bg)
                Paint::Border(Border::new(geo.get_border_width(), pal.get_destructive()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            out.push(view! {
                column {
                    style: box_style
                    text {
                        style: hint_style
                        { t(loc, I18N_KEY_SANDBOX_CONFIRM_REQUIRED_HINT) }
                    }
                    row {
                        style: btn_row_style
                        { confirm_btn }
                        { cancel_btn }
                    }
                }
            });
        }
        out
    };
    let group_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let mode_group: NodeId = view! {
        column {
            style: group_col_style
            text {
                style: heading_style
                { mode_group_lbl }
            }
            column {
                style: group_col_style
                bind_children: build_mode_panel
            }
        }
    };
    let st_r_add: AgentClientState = state.clone();
    let st_r_rm: AgentClientState = state.clone();
    let st_r_get: AgentClientState = state.clone();
    let roots_group: NodeId = mount_sandbox_path_list_group(
        loc,
        (
            I18N_KEY_SANDBOX_ALLOWED_ROOTS_LABEL,
            I18N_KEY_SANDBOX_ALLOWED_ROOTS_PLACEHOLDER,
            Some(I18N_KEY_SANDBOX_ALLOWED_ROOTS_EMPTY),
        ),
        (roots_draft, rev_sig, error_sig),
        tokens,
        (
            move |p: &str| st_r_add.add_allowed_workspace_root(p),
            move |p: &str| st_r_rm.remove_allowed_workspace_root(p),
            move || {
                st_r_get
                    .get_user_preferences()
                    .get_untracked()
                    .get_allowed_workspace_roots()
                    .clone()
            },
        ),
    );
    let st_ro_add: AgentClientState = state.clone();
    let st_ro_rm: AgentClientState = state.clone();
    let st_ro_get: AgentClientState = state.clone();
    let ro_group: NodeId = mount_sandbox_path_list_group(
        loc,
        (
            I18N_KEY_SANDBOX_EXTRA_RO_LABEL,
            I18N_KEY_SANDBOX_EXTRA_RO_PLACEHOLDER,
            Some(I18N_KEY_SANDBOX_EXTRA_RO_EMPTY),
        ),
        (ro_draft, rev_sig, error_sig),
        tokens,
        (
            move |p: &str| st_ro_add.add_sandbox_read_path(p),
            move |p: &str| st_ro_rm.remove_sandbox_read_path(p),
            move || {
                st_ro_get
                    .get_user_preferences()
                    .get_untracked()
                    .get_sandbox_allowed_read_paths()
                    .clone()
            },
        ),
    );
    let st_rw_add: AgentClientState = state.clone();
    let st_rw_rm: AgentClientState = state.clone();
    let st_rw_get: AgentClientState = state.clone();
    let rw_group: NodeId = mount_sandbox_path_list_group(
        loc,
        (
            I18N_KEY_SANDBOX_EXTRA_RW_LABEL,
            I18N_KEY_SANDBOX_EXTRA_RW_PLACEHOLDER,
            Some(I18N_KEY_SANDBOX_EXTRA_RW_EMPTY),
        ),
        (rw_draft, rev_sig, error_sig),
        tokens,
        (
            move |p: &str| st_rw_add.add_sandbox_write_path(p),
            move |p: &str| st_rw_rm.remove_sandbox_write_path(p),
            move || {
                st_rw_get
                    .get_user_preferences()
                    .get_untracked()
                    .get_sandbox_allowed_write_paths()
                    .clone()
            },
        ),
    );
    let st_dn_add: AgentClientState = state.clone();
    let st_dn_rm: AgentClientState = state.clone();
    let st_dn_get: AgentClientState = state.clone();
    let denied_group: NodeId = mount_sandbox_path_list_group(
        loc,
        (
            I18N_KEY_SANDBOX_DENIED_PATHS_LABEL,
            I18N_KEY_SANDBOX_DENIED_PATHS_PLACEHOLDER,
            None,
        ),
        (denied_draft, rev_sig, error_sig),
        tokens,
        (
            move |p: &str| st_dn_add.add_sandbox_denied_path(p),
            move |p: &str| st_dn_rm.remove_sandbox_denied_path(p),
            move || {
                st_dn_get
                    .get_user_preferences()
                    .get_untracked()
                    .get_sandbox_denied_paths()
                    .clone()
            },
        ),
    );
    let net_group_lbl: &str = t(loc, I18N_KEY_SANDBOX_NET_LABEL);
    let st_net: AgentClientState = state.clone();
    let build_net_pills = move || -> Vec<NodeId> {
        let _: u64 = rev_sig.get();
        let hosts_open: bool = allow_hosts_open.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_pol: SandboxPolicy = st_net.sandbox_engine().policy();
        let selected_idx: usize = if hosts_open {
            2
        } else {
            sandbox_network_mode_index(cur_pol.get_network())
        };
        let net_keys: [&'static str; 4] = [
            I18N_KEY_SANDBOX_NET_DISABLED,
            I18N_KEY_SANDBOX_NET_LOOPBACK_ONLY,
            I18N_KEY_SANDBOX_NET_ALLOW_HOSTS,
            I18N_KEY_SANDBOX_NET_ENABLED,
        ];
        let mut pills: Vec<NodeId> = Vec::with_capacity(net_keys.len());
        for (idx, key) in net_keys.into_iter().enumerate() {
            let opt_lbl: &str = t(loc, key);
            let tone: EuvTone = if idx == selected_idx {
                EuvTone::Primary
            } else {
                EuvTone::Neutral
            };
            let st_pick: AgentClientState = st_net.clone();
            pills.push(mount_pair_fit_pill_btn(
                opt_lbl.to_string(),
                format!("{net_group_lbl}: {opt_lbl}"),
                tone,
                cur_tok,
                move |_: &Event| match idx {
                    0 => {
                        let _: bool = allow_hosts_open.set_if_changed(false);
                        st_pick.set_sandbox_network_policy(SandboxNetworkPolicy::DenyAll);
                    }
                    1 => {
                        let _: bool = allow_hosts_open.set_if_changed(false);
                        st_pick.set_sandbox_network_policy(SandboxNetworkPolicy::LoopbackOnly);
                    }
                    2 => {
                        if hosts_draft.get_untracked().trim().is_empty() {
                            let pol_now: SandboxPolicy = st_pick.sandbox_engine().policy();
                            let existing: String =
                                sandbox_network_hosts_text(pol_now.get_network());
                            if !existing.is_empty() {
                                let _: bool = hosts_draft.set_if_changed(existing);
                            }
                        }
                        let _: bool = allow_hosts_open.set_if_changed(true);
                    }
                    _ => {
                        let _: bool = allow_hosts_open.set_if_changed(false);
                        st_pick.set_sandbox_network_policy(SandboxNetworkPolicy::AllowAll);
                    }
                },
            ));
        }
        pills
    };
    let net_pills_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let hosts_wrap_style = move || -> Style {
        let show: bool = allow_hosts_open.get();
        style! {
            Layout::Display(if show { Display::Flex } else { Display::None })
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
        }
    };
    let st_hosts: AgentClientState = state.clone();
    let build_hosts_input = move || -> Vec<NodeId> {
        if !allow_hosts_open.get() {
            return Vec::new();
        }
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let st_apply: AgentClientState = st_hosts.clone();
        let apply_btn: NodeId = mount_pair_fit_pill_btn_with_border(
            apply_lbl.to_string(),
            format!("{apply_lbl}: {net_group_lbl}"),
            EuvTone::Primary,
            cur_tok,
            false,
            move |_: &Event| {
                let raw_hosts: String = hosts_draft.get_untracked();
                let encoded: String = format!("{SB_NET_PREFIX_ALLOW_HOSTS}{raw_hosts}");
                let next_net: SandboxNetworkPolicy = parse_sandbox_network_preference(&encoded);
                st_apply.set_sandbox_network_policy(next_net);
            },
        );
        vec![view! {
            EuvInput {
                value: hosts_draft
                placeholder: t(loc, I18N_KEY_SANDBOX_NET_HOSTS_PLACEHOLDER).to_string()
                tokens: cur_tok
                trailing: apply_btn
            }
        }]
    };
    let net_group: NodeId = view! {
        column {
            style: group_col_style
            text {
                style: heading_style
                { net_group_lbl }
            }
            row {
                style: net_pills_style
                bind_children: build_net_pills
            }
            column {
                bind_style: hosts_wrap_style
                bind_children: build_hosts_input
            }
        }
    };
    let sec_lbl: &str = t(loc, I18N_KEY_SANDBOX_SEC_TITLE);
    let req_lbl: &str = t(loc, I18N_KEY_SANDBOX_REQUIRE_OS_LABEL);
    let switch_node: NodeId = view! {
        EuvSwitch {
            checked: require_os_checked
            label: String::new()
            tokens: tokens
        }
    };
    let switch_wrap_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let switch_wrap: NodeId = view! {
        row {
            style: switch_wrap_style
            a11y_label: format!("{req_lbl}: {sec_lbl}")
            { switch_node }
        }
    };
    let req_no_shrink: Style = settings_no_shrink_style();
    let require_os_row: NodeId = view! {
        EuvSettingRow {
            title: req_lbl.to_string()
            description: t(loc, I18N_KEY_SANDBOX_REQUIRE_OS_DESC).to_string()
            control: switch_wrap
            divider: false
            tokens: tokens
            style: req_no_shrink
        }
    };
    let err_wrap_style = move || -> Style {
        let show: bool = error_sig.with_ref(|s: &String| !s.trim().is_empty());
        style! {
            Layout::Display(if show { Display::Flex } else { Display::None })
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
        }
    };
    let build_error = move || -> Vec<NodeId> {
        let msg: String = error_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let alert_no_shrink: Style = settings_no_shrink_style();
        vec![view! {
            EuvAlert {
                title: sec_lbl.to_string()
                description: msg
                tone: EuvTone::Destructive
                tokens: cur_tok
                style: alert_no_shrink
            }
        }]
    };
    let error_host: NodeId = view! {
        column {
            bind_style: err_wrap_style
            bind_children: build_error
        }
    };
    let audit_title_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Overflow(TextOverflow::Wrap)
        Text::Color(heading_fg)
    };
    let clear_lbl: &str = t(loc, I18N_KEY_SANDBOX_AUDIT_CLEAR);
    let st_clr_audit: AgentClientState = state.clone();
    let clear_audit_btn: NodeId = mount_pair_fit_pill_btn(
        clear_lbl.to_string(),
        clear_lbl.to_string(),
        EuvTone::Neutral,
        tokens,
        move |_: &Event| {
            st_clr_audit.clear_sandbox_audit();
        },
    );
    let audit_hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let modal_open_sig: Signal<bool> = state.get_settings_modal_open();
    let st_audit: AgentClientState = state.clone();
    let build_audit = move || -> Vec<NodeId> {
        let _: u64 = rev_sig.get();
        let _: bool = modal_open_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = cur_tok.get_palette();
        let geo: ThemeGeometry = cur_tok.get_geometry();
        let entries: Vec<SandboxAuditEntry> = st_audit.sandbox_blocked_audit(SB_AUDIT_LIMIT);
        if entries.is_empty() {
            let empty_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.0))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(pal.get_muted_foreground())
            };
            return vec![view! {
                text {
                    style: empty_style
                    { t(loc, I18N_KEY_SANDBOX_AUDIT_EMPTY) }
                }
            }];
        }
        let row_bg: Color = pal.get_secondary();
        let row_fg: Color = pal.readable_foreground_with(pal.get_foreground(), row_bg);
        let border_col: Color = pal.get_border();
        let border_w: f32 = geo.get_border_width();
        let radius_sm: f32 = geo.get_radius_sm();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(entries.len());
        for entry in entries.into_iter().rev() {
            let summary: String = format!(
                "{} · {} · {}",
                entry.get_action(),
                entry.get_rule(),
                entry.get_target()
            );
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
                Paint::Background(row_bg)
                Paint::Border(Border::new(border_w, border_col))
                Paint::Radius(Length::Number(radius_sm))
                Flex::Shrink(FlexFactor::None)
            };
            let txt_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(11.5))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(row_fg)
            };
            nodes.push(view! {
                row {
                    style: row_style
                    text {
                        style: txt_style
                        { summary }
                    }
                }
            });
        }
        nodes
    };
    let audit_group: NodeId = view! {
        column {
            style: group_col_style
            row {
                style: audit_hdr_style
                text {
                    style: audit_title_style
                    { t(loc, I18N_KEY_SANDBOX_AUDIT_TITLE) }
                }
                { clear_audit_btn }
            }
            column {
                style: group_col_style
                bind_children: build_audit
            }
        }
    };
    let sec_no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: sec_lbl.to_string()
            subtitle: t(loc, I18N_KEY_SANDBOX_SEC_SUBTITLE).to_string()
            trailing_actions: vec![backend_badge_host]
            tokens: tokens
            style: sec_no_shrink
            { mode_group }
            { roots_group }
            { ro_group }
            { rw_group }
            { denied_group }
            { net_group }
            { require_os_row }
            { error_host }
            { audit_group }
        }
    }
}

/// Mounts the Sandbox & Workspace security policy section inside the Agent & Safety settings tab, reactively subscribed to `sandbox_revision` and `active_locale`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted outer reactive host handle with attached effect scope.
#[must_use]
fn mount_sandbox_workspace_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_pol: SandboxPolicy = state.sandbox_engine().policy();
    let drafts: [Signal<String>; 6] = [
        Signal::new(String::new()),
        Signal::new(String::new()),
        Signal::new(String::new()),
        Signal::new(String::new()),
        Signal::new(sandbox_network_hosts_text(init_pol.get_network())),
        Signal::new(String::new()),
    ];
    let pending_confirm: Signal<Option<SandboxMode>> = Signal::new(None);
    let lifted_sandbox_confirm: Signal<Option<String>> = state.get_sandbox_pending_confirm();
    let allow_hosts_open: Signal<bool> = Signal::new(matches!(
        init_pol.get_network(),
        SandboxNetworkPolicy::AllowHosts(_)
    ));
    let require_os_checked: Signal<bool> = Signal::new(init_pol.get_require_os_isolation());
    let rev_sig: Signal<u64> = state.get_sandbox_revision();
    let loc_sig: Signal<AppLocale> = state.get_active_locale();
    let st_sync: AgentClientState = state.clone();
    let st_write: AgentClientState = state.clone();
    let (sb_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let _: u64 = rev_sig.get();
            let actual: bool = st_sync.sandbox_engine().policy().get_require_os_isolation();
            let _: bool = require_os_checked.set_if_changed(actual);
        });
        let _: Effect = Effect::new(move || {
            let pending_opt: Option<SandboxMode> = pending_confirm.get();
            let next_lifted: Option<String> =
                pending_opt.map(|mode: SandboxMode| format!("{mode:?}"));
            let _: bool = lifted_sandbox_confirm.set_if_changed(next_lifted);
        });
        let _: Effect = Effect::new(move || {
            if lifted_sandbox_confirm.get().is_none() && pending_confirm.get_untracked().is_some() {
                let _: bool = pending_confirm.set_if_changed(None);
            }
        });
        Effect::new(move || {
            let want: bool = require_os_checked.get();
            let current: bool = st_write
                .sandbox_engine()
                .policy()
                .get_require_os_isolation();
            if current != want {
                st_write.set_sandbox_require_os_isolation(want);
            }
        })
    });
    let st_body: AgentClientState = state.clone();
    let build_section = move || -> Vec<NodeId> {
        let cur_loc: AppLocale = loc_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        vec![mount_sandbox_workspace_body(
            &st_body,
            cur_loc,
            live_tok,
            drafts,
            pending_confirm,
            (allow_hosts_open, require_os_checked),
        )]
    };
    let outer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let outer_host: NodeId = view! {
        column {
            style: outer_style
            bind_children: build_section
        }
    };
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(outer_host, sb_scope);
        },
        (),
    );
    outer_host
}

/// Returns the concise display label and next cycle target for a [`SubAgentExecutionRegime`].
///
/// # Arguments
///
/// - `SubAgentExecutionRegime` - Current execution regime.
/// - `AppLocale` - Active UI locale for translatable regime labels.
///
/// # Returns
///
/// - `(&'static str, SubAgentExecutionRegime)` - Label text and next regime on click.
#[must_use]
fn subagent_regime_spec(
    regime: SubAgentExecutionRegime,
    loc: AppLocale,
) -> (&'static str, SubAgentExecutionRegime) {
    match regime {
        SubAgentExecutionRegime::Auto => {
            (t(loc, I18N_KEY_COMMON_AUTO), SubAgentExecutionRegime::Solo)
        }
        SubAgentExecutionRegime::Solo => (
            t(loc, I18N_KEY_COMMON_SOLO),
            SubAgentExecutionRegime::Delegated,
        ),
        SubAgentExecutionRegime::Delegated => (
            t(loc, I18N_KEY_COMMON_DELEGATED),
            SubAgentExecutionRegime::Auto,
        ),
    }
}

/// Resolves a readable display label for a configured pairing model profile identifier.
///
/// # Arguments
///
/// - `&ModelConfigStore` - Active model profile store.
/// - `&str` - Configured profile identifier (`""` means inherit active model).
/// - `AppLocale` - Active UI locale for the fallback label.
///
/// # Returns
///
/// - `String` - Profile display label or localized active-model fallback.
#[must_use]
fn subagent_pairing_profile_label(
    models: &ModelConfigStore,
    profile_id: &str,
    loc: AppLocale,
) -> String {
    let trimmed: &str = profile_id.trim();
    if !trimmed.is_empty()
        && let Some(prof) = models
            .get_profiles()
            .iter()
            .find(|p: &&ModelProviderProfile| p.get_id().as_str() == trimmed)
    {
        return prof.get_model_id().clone();
    }
    models.active_profile().map_or_else(
        || t(loc, I18N_KEY_SETTINGS_PAIRING_UNSET).to_string(),
        |p: &ModelProviderProfile| p.get_model_id().clone(),
    )
}

/// Builds the reactive 90/10 Coordinator/Worker pairing body inside Settings -> Roles.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<SubAgentConfigStore>` - Reactive sub-agent configuration store signal.
/// - `&SubAgentConfigStore` - Current sub-agent store snapshot.
/// - `&ModelConfigStore` - Current model store snapshot.
/// - `ThemeTokens` - Active resolved design tokens.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `NodeId` - Mounted column containing pairing descriptions, inversion warning, and preset actions.
fn build_subagent_pairing_body(
    state: &AgentClientState,
    profiles_sig: Signal<SubAgentConfigStore>,
    store: &SubAgentConfigStore,
    models: &ModelConfigStore,
    tokens: ThemeTokens,
    loc: AppLocale,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let coord_label: String =
        subagent_pairing_profile_label(models, store.get_coordinator_model_profile_id(), loc);
    let worker_label: String =
        subagent_pairing_profile_label(models, store.get_default_worker_model_profile_id(), loc);
    let (regime_label, next_regime): (&'static str, SubAgentExecutionRegime) =
        subagent_regime_spec(store.get_execution_regime(), loc);
    let desc_node: NodeId = EuvDescriptions::new(
        vec![
            EuvDescriptionItem::new(
                t(loc, I18N_KEY_SETTINGS_PAIRING_COORD).to_string(),
                coord_label,
            ),
            EuvDescriptionItem::new(
                t(loc, I18N_KEY_SETTINGS_PAIRING_WORKER).to_string(),
                worker_label,
            ),
        ],
        tokens,
    )
    .columns(2)
    .bordered(true)
    .mount();
    let mut status_nodes: Vec<NodeId> = vec![
        EuvBadge::new(
            format!(
                "{}: {regime_label}",
                t(loc, I18N_KEY_SETTINGS_PAIRING_REGIME)
            ),
            EuvTone::Primary,
            tokens,
        )
        .mount(),
    ];
    if let Some(check) = state.evaluate_subagent_model_pairing()
        && check.get_inverted()
    {
        status_nodes.push(
            EuvBadge::new(
                t(loc, I18N_KEY_SETTINGS_PAIRING_INVERTED).to_string(),
                EuvTone::Warning,
                tokens,
            )
            .mount(),
        );
        let warn_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Color(pal.readable_foreground_with(pal.get_muted_foreground(), pal.get_card()))
            Text::Overflow(TextOverflow::Wrap)
        };
        let warn_text: String = check.get_warning().clone();
        status_nodes.push(view! {
            text {
                style: warn_style
                { warn_text }
            }
        });
    }
    let st_apply: AgentClientState = state.clone();
    let on_apply = move |_: &Event| {
        let _: SubAgentModelPairingPreset = st_apply.apply_recommended_subagent_pairing_preset();
        let _: bool = profiles_sig.set(st_apply.subagent_config_store_snapshot());
    };
    let st_regime: AgentClientState = state.clone();
    let cur_coord: String = store.get_coordinator_model_profile_id().clone();
    let cur_worker: String = store.get_default_worker_model_profile_id().clone();
    let on_regime = move |_: &Event| {
        st_regime.set_subagent_model_pairing(&cur_coord, &cur_worker, next_regime);
        let _: bool = profiles_sig.set(st_regime.subagent_config_store_snapshot());
    };
    let apply_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_SETTINGS_PAIRING_APPLY).to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_apply
        }
    };
    let regime_btn: NodeId = view! {
        EuvButton {
            label: regime_label.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_regime
        }
    };
    let hdr_actions_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let pairing_hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
    };
    let title_text: String = t(loc, I18N_KEY_SETTINGS_PAIRING_TITLE).to_string();
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_SM))
        Space::Gap(Length::Number(SPACE_SM))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_XS))
    };
    view! {
        column {
            style: card_style
            row {
                style: pairing_hdr_style
                text {
                    style: title_style
                    { title_text }
                }
                row {
                    style: hdr_actions_style
                    { apply_btn }
                    { regime_btn }
                }
            }
            { desc_node }
            row {
                style: row_style
                ..status_nodes
            }
        }
    }
}

/// Mounts the reactive 90/10 model pairing card for Settings -> Roles.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<SubAgentConfigStore>` - Reactive sub-agent configuration store signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive container node.
#[must_use]
fn mount_subagent_pairing_card(
    state: &AgentClientState,
    profiles_sig: Signal<SubAgentConfigStore>,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Margin(Edges::new(0.0, 0.0, SPACE_SM, 0.0))
    };
    let host: NodeId = ctx.view(host_style);
    let models_sig: Signal<ModelConfigStore> = state.get_model_store();
    let loc_sig: Signal<AppLocale> = state.get_active_locale();
    let st_bind: AgentClientState = state.clone();
    ctx.bind_children(host, move || {
        let store: SubAgentConfigStore = profiles_sig.get();
        let models: ModelConfigStore = models_sig.get();
        let cur_loc: AppLocale = loc_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        vec![build_subagent_pairing_body(
            &st_bind,
            profiles_sig,
            &store,
            &models,
            live_tok,
            cur_loc,
        )]
    });
    host
}

/// Mounts the Sub-Agent Roles section inside Settings.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Sub-Agent Roles section handle.
#[must_use]
fn mount_subagent_roles_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let scheduler: AsyncSubAgentScheduler = state.subagent_scheduler();
    let profiles_sig: Signal<SubAgentConfigStore> = Signal::new(scheduler.config_store_snapshot());
    let tasks_sig: Signal<Vec<AsyncSubAgentTaskRecord>> = Signal::new(scheduler.list_tasks());
    let notice_sig: Signal<String> = Signal::new(String::new());
    let pairing_card: NodeId = mount_subagent_pairing_card(state, profiles_sig, tokens);
    let profiles_body: NodeId = mount_profiles_tab(
        state,
        profiles_sig,
        scheduler,
        tasks_sig,
        notice_sig,
        tokens,
    );
    let no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SETTINGS_SEC_ROLES).to_string()
            subtitle: t(loc, I18N_KEY_SETTINGS_ROLES_SUB)
            tokens: tokens
            style: no_shrink
            { pairing_card }
            { profiles_body }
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
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let badge_node: NodeId = view! {
        EuvBadge {
            label: badge_text.to_string()
            tone: badge_tone
            tokens: tokens
        }
    };
    let loc: AppLocale = state.active_locale_untracked();
    let st_copy: AgentClientState = state.clone();
    let on_copy = move |_: &Event| {
        let current_path: String = path_sig.get_untracked();
        let _: bool = Context::current().copy_to_clipboard(current_path.as_str());
        st_copy.push_log(
            LogLevel::Info,
            SET_LOG_SRC_SETTINGS,
            t(loc, I18N_KEY_SETTINGS_LOG_PATH_COPIED).to_string(),
        );
    };
    let copy_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Files,
        t(loc, I18N_KEY_SETTINGS_BTN_COPY_PATH),
        SET_ICON_BTN_PX,
        tokens,
        on_copy,
    );
    let build_path_text = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_pal: ThemePalette = live_tok.get_palette();
        let current_path: String = path_sig.get();
        let path_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::Color(live_pal.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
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
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
    };
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let path_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::all(SPACE_SM))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::None)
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
    let loc: AppLocale = state.active_locale_untracked();
    let st_card: AgentClientState = state.clone();
    let build_card = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live_tok.get_palette();
        let geo: ThemeGeometry = live_tok.get_geometry();
        let active_dir: String = home_sig.get();
        let survives: bool = survives_sig.get();
        let note_text: String = note_sig.get();
        let badge_label: &str = if survives {
            t(loc, I18N_KEY_SETTINGS_BADGE_SURVIVES)
        } else {
            t(loc, I18N_KEY_SETTINGS_BADGE_SANDBOX)
        };
        let badge_tone: EuvTone = if survives {
            EuvTone::Success
        } else {
            EuvTone::Warning
        };
        let label_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pal.get_foreground())
            Flex::Shrink(FlexFactor::None)
        };
        let path_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::Color(pal.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let note_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(pal.get_muted_foreground())
            Text::LineHeight(LineHeight::Number(1.4))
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
        let on_copy = move |_: &Event| {
            let _: bool = Context::current().copy_to_clipboard(copy_path.as_str());
            st_copy.push_log(
                LogLevel::Info,
                SET_LOG_SRC_SETTINGS,
                t(loc, I18N_KEY_SETTINGS_LOG_PATH_COPIED).to_string(),
            );
        };
        let copy_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Files,
            t(loc, I18N_KEY_SETTINGS_BTN_COPY_PATH),
            SET_ICON_BTN_PX,
            live_tok,
            on_copy,
        );
        let head_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let path_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::all(SPACE_SM))
            Paint::Background(pal.get_muted())
            Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geo.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let mut action_nodes: Vec<NodeId> = Vec::new();
        let show_grant: bool = !survives
            && (Context::current().get_platform() == PlatformKind::Android
                || st_card.active_device_platform() == DevicePlatform::Android);
        if show_grant {
            let st_grant: AgentClientState = st_card.clone();
            let on_grant = move |_: &Event| {
                st_grant.request_persistent_storage_access_native();
            };
            let grant_btn: NodeId = mount_a2a_pill_btn(
                t(loc, I18N_KEY_SETTINGS_BTN_GRANT_STORAGE).to_string(),
                t(loc, I18N_KEY_SETTINGS_A11Y_GRANT_STORAGE).to_string(),
                EuvTone::Primary,
                SET_A2A_FORM_BTN_H,
                live_tok,
                on_grant,
            );
            let grant_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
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
                        { t(loc, I18N_KEY_SETTINGS_ROW_PERSISTENT_HOME) }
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
            Context::current().get_scene().with_write(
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
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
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
pub(crate) fn mount_a2a_pill_btn<F>(
    label: String,
    a11y_label: String,
    tone: EuvTone,
    height_px: f32,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) =
        settings_tone_pill_colors(pal, tone);
    let lbl_style: Style = style! {
        Text::Size(Length::Number(SET_A2A_PILL_FONT_PX))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Number(height_px))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, SET_A2A_PILL_PAD_X_PX, 0.0, SET_A2A_PILL_PAD_X_PX))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(geo.get_radius_md()))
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
    let ctx: Context = Context::current();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (pill_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (next_idle, next_hov, next_fg, next_border): (Color, Color, Color, Color) =
                settings_tone_pill_colors(lp, tone);
            let next_hover: PaintStyle = style! {
                Paint::Background(next_hov)
                Paint::Border(Border::new(lg.get_border_width(), next_border))
                Paint::Radius(Length::Number(lg.get_radius_md()))
            }
            .get_paint();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle))
                            .set_border(Border::new(lg.get_border_width(), next_border))
                            .set_radius(CornerRadius::all(lg.get_radius_md()));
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
            UiThemeState::mark_owned(tree, &[btn, lbl_node]);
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
    let loc: AppLocale = state.active_locale_untracked();
    let srv_running_sig: Signal<bool> = state.get_a2a_server_running();
    let srv_url_sig: Signal<String> = state.get_a2a_server_url();
    let build_a2a_status = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let running: bool = srv_running_sig.get();
        let url_text: String = srv_url_sig.get();
        let tone: EuvTone = if running {
            EuvTone::Success
        } else {
            EuvTone::Neutral
        };
        let badge_lbl: String = if running {
            t(loc, I18N_KEY_SIDEBAR_STATUS_RUNNING).to_string()
        } else {
            t(loc, I18N_KEY_COMMON_STOPPED).to_string()
        };
        let display_url: String = if url_text == STATUS_BRIDGE_STOPPED {
            t(loc, I18N_KEY_COMMON_STOPPED).to_string()
        } else {
            url_text
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: badge_lbl
                tone: tone
                tokens: live_tok
            }
        };
        let url_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
            Width::Size(Length::FitContent)
            Width::Max(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let url_node: NodeId = view! {
            text {
                style: url_style
                { display_url }
            }
        };
        vec![badge, url_node]
    };
    let status_row_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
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
            label: t(loc, I18N_KEY_SETTINGS_A2A_BIND_LABEL).to_string()
            error: String::new()
            control: a2a_bind_input
            tokens: tokens
        }
    };
    let a2a_token_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_token_input()
            placeholder: t(loc, I18N_KEY_SETTINGS_A2A_TOKEN_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let a2a_token_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_A2A_TOKEN_LABEL).to_string()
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
    let on_start_a2a = move |_: &Event| {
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
    let start_a2a_lbl: String = t(loc, I18N_KEY_SETTINGS_A2A_BTN_START).to_string();
    let start_a2a_btn: NodeId = mount_a2a_pill_btn(
        start_a2a_lbl.clone(),
        start_a2a_lbl,
        EuvTone::Primary,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_start_a2a,
    );
    let st_stop_a2a: AgentClientState = state.clone();
    let on_stop_a2a = move |_: &Event| {
        st_stop_a2a.stop_local_a2a_server();
        let stopped_msg: String = t(
            st_stop_a2a.active_locale_untracked(),
            I18N_KEY_SETTINGS_MSG_A2A_SERVER_STOPPED,
        )
        .to_string();
        let _: bool = st_stop_a2a
            .get_a2a_status_notice()
            .set_if_changed(stopped_msg);
    };
    let stop_a2a_lbl: String = t(loc, I18N_KEY_SETTINGS_A2A_BTN_STOP).to_string();
    let stop_a2a_btn: NodeId = mount_a2a_pill_btn(
        stop_a2a_lbl.clone(),
        stop_a2a_lbl,
        EuvTone::Neutral,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_stop_a2a,
    );
    let equal_actions_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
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
            label: t(loc, I18N_KEY_SETTINGS_A2A_PEER_NAME_LABEL).to_string()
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
            label: t(loc, I18N_KEY_SETTINGS_A2A_PEER_URL_LABEL).to_string()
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
            placeholder: t(loc, I18N_KEY_SETTINGS_A2A_TOKEN_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let peer_tok_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_A2A_PEER_TOKEN_LABEL).to_string()
            error: String::new()
            control: peer_tok_input
            tokens: tokens
        }
    };
    let msg_input: NodeId = view! {
        EuvInput {
            value: state.get_a2a_send_msg_input()
            placeholder: t(loc, I18N_KEY_SETTINGS_A2A_MSG_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let msg_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_A2A_MSG_LABEL).to_string()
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
    let on_discover = move |_: &Event| {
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
    let discover_lbl: String = t(loc, I18N_KEY_PAIR_BTN_DISCOVER).to_string();
    let discover_btn: NodeId = mount_a2a_pill_btn(
        discover_lbl.clone(),
        discover_lbl,
        EuvTone::Primary,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_discover,
    );
    let st_add_peer: AgentClientState = state.clone();
    let on_add_peer = move |_: &Event| {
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
    let add_peer_lbl: String = t(loc, I18N_KEY_PAIR_BTN_ADD_PEER).to_string();
    let add_peer_btn: NodeId = mount_a2a_pill_btn(
        add_peer_lbl.clone(),
        add_peer_lbl,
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
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let text_val: String = notice_sig.get();
        if text_val.trim().is_empty() {
            return Vec::new();
        }
        let notice_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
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
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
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
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let geo: ThemeGeometry = live_tok.get_geometry();
        let peers: Vec<A2aPeerProfile> = peers_sig.get();
        if peers.is_empty() {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { t(loc, I18N_KEY_SETTINGS_A2A_EMPTY_PEERS) }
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
                Some(c) => {
                    let skills_count: String = c.get_skills().len().to_string();
                    t_replace(
                        loc,
                        I18N_KEY_SETTINGS_A2A_SKILLS_META,
                        &[
                            (I18N_PH_VERSION, c.get_version().as_str()),
                            (I18N_PH_COUNT, skills_count.as_str()),
                        ],
                    )
                }
                None => t(loc, I18N_KEY_COMMON_STOPPED).to_string(),
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(lp.get_card())
                Paint::Border(Border::new(geo.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let hdr_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let name_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let url_style: Style = style! {
                Text::Size(Length::Number(11.5))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
                Text::SelectMode(TextSelectMode::SelectAndCopy)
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
            let on_test = move |_: &Event| {
                let tok_opt: Option<String> = if test_tok.trim().is_empty() {
                    None
                } else {
                    Some(test_tok.clone())
                };
                st_test.discover_a2a_peer_async(&test_url, tok_opt, Some(test_name.clone()));
            };
            let test_btn: NodeId = mount_a2a_pill_btn(
                t(loc, I18N_KEY_COMMON_TEST).to_string(),
                t_replace(
                    loc,
                    I18N_KEY_SETTINGS_A2A_A11Y_TEST,
                    &[(I18N_PH_NAME, peer_name.as_str())],
                ),
                EuvTone::Neutral,
                SET_ICON_BTN_PX,
                live_tok,
                on_test,
            );
            let st_send: AgentClientState = st_cards.clone();
            let send_id: String = peer_id.clone();
            let on_send = move |_: &Event| {
                let draft: String = st_send.get_a2a_send_msg_input().get_untracked();
                st_send.send_a2a_task_async(&send_id, &draft);
            };
            let send_btn: NodeId = mount_a2a_pill_btn(
                t(loc, I18N_KEY_CHAT_BTN_SEND).to_string(),
                t_replace(
                    loc,
                    I18N_KEY_SETTINGS_A2A_A11Y_SEND,
                    &[(I18N_PH_NAME, peer_name.as_str())],
                ),
                EuvTone::Primary,
                SET_ICON_BTN_PX,
                live_tok,
                on_send,
            );
            let st_rm: AgentClientState = st_cards.clone();
            let rm_id: String = peer_id;
            let on_remove = move |_: &Event| {
                let _: bool = st_rm.remove_a2a_peer(&rm_id);
            };
            let rm_btn: NodeId = mount_a2a_pill_btn(
                t(loc, I18N_KEY_PLUGINS_BTN_REMOVE).to_string(),
                t_replace(
                    loc,
                    I18N_KEY_SETTINGS_A2A_A11Y_REMOVE,
                    &[(I18N_PH_NAME, peer_name.as_str())],
                ),
                EuvTone::Destructive,
                SET_ICON_BTN_PX,
                live_tok,
                on_remove,
            );
            let card_actions_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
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
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let peers_list_host: NodeId = view! {
        column {
            style: peers_list_style
            bind_children: build_peer_cards
        }
    };
    let a2a_no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_PAIR_SEC_A2A).to_string()
            trailing_actions: vec![status_row]
            tokens: tokens
            style: a2a_no_shrink
            { srv_fields_row }
            { srv_actions_row }
            { peer_fields_row }
            { peer_extra_row }
            { peer_actions_row }
            { notice_host }
            { peers_list_host }
        }
    }
}

/// Paints an ISO/IEC 18004 QR code matrix into `dl` inside `bounds` with a crisp white quiet zone and dark modules for 100% camera scan reliability in both Light and Dark themes.
///
/// # Arguments
///
/// - `&QrCodeMatrix` - Encoded QR code module matrix.
/// - `Rect` - Target logical bounding rectangle (`180x180`).
/// - `&mut DisplayList` - Destination vector display list.
pub(crate) fn draw_qr_matrix_canvas(matrix: &QrCodeMatrix, bounds: Rect, dl: &mut DisplayList) {
    if bounds.get_width() < 4.0 || bounds.get_height() < 4.0 {
        return;
    }
    dl.push(DrawCommand::PushClip(bounds));
    dl.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: SET_QR_QUIET_BG,
        radius: CornerRadius::all(0.0),
        border: Border::default(),
    });
    let n: usize = matrix.size();
    if n == 0 {
        dl.push(DrawCommand::PopClip);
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
    dl.push(DrawCommand::PopClip);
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
    F: Fn(&Event) + 'static,
{
    mount_pair_fit_pill_btn_with_border(label, a11y_label, tone, tokens, true, on_click)
}

/// Mounts a fit-content pill button with optional outer border width (omitted inside bordered `EuvInput` trailing slots to avoid flush-inset border crowding).
///
/// # Arguments
///
/// - `String` - Visible button label.
/// - `String` - Accessible button label.
/// - `EuvTone` - Visual fill/foreground tone.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether to paint the theme border width (`false` keeps `0.0px` border across idle, hover, and live theme switches).
/// - `F` - Click event handler.
///
/// # Returns
///
/// - `NodeId` - Mounted fit-content pill button handle.
#[must_use]
pub(crate) fn mount_pair_fit_pill_btn_with_border<F>(
    label: String,
    a11y_label: String,
    tone: EuvTone,
    tokens: ThemeTokens,
    show_border: bool,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let border_w: f32 = if show_border {
        geo.get_border_width()
    } else {
        0.0
    };
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) =
        settings_tone_pill_colors(pal, tone);
    let lbl_style: Style = style! {
        Text::Size(Length::Number(SET_A2A_PILL_FONT_PX))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(SET_ICON_BTN_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, SET_PAIR_PILL_PAD_X_PX, 0.0, SET_PAIR_PILL_PAD_X_PX))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(border_w, border_col))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(border_w, border_col))
        Paint::Radius(Length::Number(geo.get_radius_md()))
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
    let ctx: Context = Context::current();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (pill_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (next_idle, next_hov, next_fg, next_border): (Color, Color, Color, Color) =
                settings_tone_pill_colors(lp, tone);
            let next_border_w: f32 = if show_border {
                lg.get_border_width()
            } else {
                0.0
            };
            let next_hover: PaintStyle = style! {
                Paint::Background(next_hov)
                Paint::Border(Border::new(next_border_w, next_border))
                Paint::Radius(Length::Number(lg.get_radius_md()))
            }
            .get_paint();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle))
                            .set_border(Border::new(next_border_w, next_border))
                            .set_radius(CornerRadius::all(lg.get_radius_md()));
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
            UiThemeState::mark_owned(tree, &[btn, lbl_node]);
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
    let qr_loc: AppLocale = state.active_locale_untracked();
    let qr_locale_sig: Signal<AppLocale> = state.get_active_locale();
    let qr_matrix_hdr_sig: Signal<Option<QrCodeMatrix>> = state.get_local_pair_qr_matrix();
    let st_hdr_action: AgentClientState = state.clone();
    let build_hdr_action = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let hdr_loc: AppLocale = qr_locale_sig.get();
        let running: bool = qr_matrix_hdr_sig.get().is_some();
        if running {
            let st_stop: AgentClientState = st_hdr_action.clone();
            let stop_lbl: String = t(hdr_loc, I18N_KEY_CHAT_BTN_STOP).to_string();
            let stop_btn: NodeId = mount_pair_fit_pill_btn(
                stop_lbl.clone(),
                stop_lbl,
                EuvTone::Neutral,
                live_tok,
                move |_: &Event| {
                    st_stop.stop_local_pc_bridge();
                },
            );
            vec![stop_btn]
        } else {
            let st_start: AgentClientState = st_hdr_action.clone();
            let start_lbl: String = t(hdr_loc, I18N_KEY_PAIR_BTN_START_BRIDGE).to_string();
            let start_btn: NodeId = mount_pair_fit_pill_btn(
                start_lbl.clone(),
                start_lbl,
                EuvTone::Primary,
                live_tok,
                move |_: &Event| {
                    if let Err(err_msg) = st_start.start_local_pc_bridge_with_qr() {
                        st_start.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
                    }
                },
            );
            vec![start_btn]
        }
    };
    let hdr_action_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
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
    let qr_mode_sig: Signal<usize> = state.get_qr_generator_mode();
    let st_qr_body: AgentClientState = state.clone();
    let build_qr_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let loc: AppLocale = qr_locale_sig.get();
        let active_mode: usize = qr_mode_sig.get();
        let _matrix_opt: Option<QrCodeMatrix> = qr_matrix_sig.get();
        let _qr_uri: String = qr_uri_sig.get();
        let host_url: String = host_url_sig.get();
        let mode_options: Vec<String> = vec![
            t(loc, I18N_KEY_QR_MODE_CONTROL).to_string(),
            t(loc, I18N_KEY_QR_MODE_CONFIG_SYNC).to_string(),
        ];
        let mode_seg: NodeId = view! {
            EuvSegmented {
                options: mode_options
                selected: qr_mode_sig
                tokens: live_tok
            }
        };
        let mode_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
        };
        let mode_wrap: NodeId = view! {
            column {
                style: mode_wrap_style
                { mode_seg }
            }
        };
        let resolved_res: Result<(String, Option<QrCodeMatrix>, bool), String> =
            st_qr_body.build_active_qr_payload_uri();
        let (active_uri, active_matrix_opt, is_lan_mode): (String, Option<QrCodeMatrix>, bool) =
            resolved_res.unwrap_or_default();
        if active_mode == QR_GEN_MODE_CONTROL && active_matrix_opt.is_none() {
            let idle_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: t(loc, I18N_KEY_PAIR_STATUS_STOPPED).to_string()
                    tone: EuvTone::Neutral
                    tokens: live_tok
                }
            };
            let hint_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let idle_hdr_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_SM))
                Flex::Shrink(FlexFactor::None)
            };
            let mode_cell_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(SET_PAIR_WIDE_FIELD_MIN_PX))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
            };
            let idle_col: NodeId = view! {
                column {
                    style: idle_row_style
                    row {
                        style: idle_hdr_style
                        column {
                            style: mode_cell_style
                            { mode_wrap }
                        }
                        { badge }
                    }
                    text {
                        style: hint_style
                        { t(loc, I18N_KEY_PAIR_QR_IDLE_HINT) }
                    }
                }
            };
            return vec![idle_col];
        }
        let dev_name: String = QrCodeMatrix::detect_local_device_name();
        let ws_name: String = st_qr_body.workspace_display_name(loc);
        let dev_meta: String = format!("{dev_name} · {ws_name}");
        let url_caption: String = if is_lan_mode && !host_url.trim().is_empty() {
            host_url
        } else {
            active_uri.chars().take(72).collect()
        };
        let hint_text: &str = if active_mode == QR_GEN_MODE_CONTROL {
            t(loc, I18N_KEY_PAIR_QR_LIVE_HINT)
        } else if is_lan_mode {
            t(loc, I18N_KEY_QR_HINT_CONFIG_LAN)
        } else if active_matrix_opt.is_some() {
            t(loc, I18N_KEY_QR_HINT_CONFIG_INLINE)
        } else {
            t(loc, I18N_KEY_QR_HINT_CONFIG_TOO_LARGE)
        };
        let badge_label: String = if active_mode == QR_GEN_MODE_CONTROL {
            t(loc, I18N_KEY_PAIR_STATUS_LIVE).to_string()
        } else {
            t(loc, I18N_KEY_QR_MODE_CONFIG_SYNC).to_string()
        };
        let live_badge: NodeId = view! {
            EuvBadge {
                label: badge_label
                tone: if active_mode == QR_GEN_MODE_CONTROL {
                    EuvTone::Success
                } else {
                    EuvTone::Primary
                }
                tokens: live_tok
            }
        };
        let dev_style: Style = style! {
            Text::Size(Length::Number(13.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
            Text::Overflow(TextOverflow::Wrap)
        };
        let url_flex_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(SET_PAIR_FIELD_MIN_PX))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
        };
        let hint_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
        };
        let uri_to_copy: String = active_uri;
        let st_copy: AgentClientState = st_qr_body.clone();
        let copy_lbl: String = t(loc, I18N_KEY_QR_BTN_COPY_URI).to_string();
        let copy_btn: NodeId = mount_pair_fit_pill_btn(
            copy_lbl.clone(),
            copy_lbl,
            EuvTone::Neutral,
            live_tok,
            move |_: &Event| {
                let _: bool = Context::current().copy_to_clipboard(uri_to_copy.as_str());
                let copied_msg: String = t(loc, I18N_KEY_SETTINGS_LOG_QR_COPIED).to_string();
                let _: bool = st_copy
                    .get_status_banner()
                    .set_if_changed(copied_msg.clone());
                st_copy.push_log(LogLevel::Info, SET_LOG_SRC_SETTINGS, copied_msg);
            },
        );
        let info_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(SET_QR_INFO_MIN_W_PX))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let layout_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_MD))
            Flex::Shrink(FlexFactor::None)
        };
        let meta_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let meta_lead_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let content_row: NodeId = if let Some(matrix) = active_matrix_opt {
            let vp_qr_sig: Signal<Size> = Context::current().get_viewport_size();
            let init_vp_w: f32 = vp_qr_sig.get_untracked().get_width();
            let qr_canvas_px: f32 = if init_vp_w > 0.0 {
                SET_QR_CANVAS_PX.min((init_vp_w - 136.0).max(160.0))
            } else {
                SET_QR_CANVAS_PX
            };
            let canvas_style: Style = style! {
                Width::Size(Length::Number(qr_canvas_px))
                Height::Size(Length::Number(qr_canvas_px))
                Flex::Shrink(FlexFactor::None)
            };
            let paint_qr = move |bounds: Rect, dl: &mut DisplayList| {
                draw_qr_matrix_canvas(&matrix, bounds, dl);
            };
            let qr_canvas_node: NodeId = view! {
                canvas {
                    style: canvas_style
                    painter: paint_qr
                }
            };
            let last_qr_px: Cell<i32> = Cell::new(qr_canvas_px.round() as i32);
            let ctx_qr: Context = Context::current();
            let scene_qr: SceneHandle = ctx_qr.get_scene().clone();
            let (qr_resize_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let w: f32 = vp_qr_sig.get().get_width();
                    let next_px: f32 = if w > 0.0 {
                        SET_QR_CANVAS_PX.min((w - 136.0).max(160.0))
                    } else {
                        SET_QR_CANVAS_PX
                    };
                    let next_rounded: i32 = next_px.round() as i32;
                    if last_qr_px.replace(next_rounded) == next_rounded {
                        return;
                    }
                    scene_qr.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(qr_canvas_node) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_width(Length::Number(next_px))
                                    .set_height(Length::Number(next_px));
                                tree.mark_dirty(qr_canvas_node, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
            ctx_qr.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(qr_canvas_node, qr_resize_scope);
                },
                (),
            );
            let qr_frame_style: Style = style! {
                Width::Size(Length::FitContent)
                Width::Max(Length::Percent(100.0))
                Height::Size(Length::FitContent)
                Space::Padding(Edges::all(SET_QR_FRAME_PAD_PX))
                Paint::Background(SET_QR_QUIET_BG)
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(lg.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Flex::Shrink(FlexFactor::One)
            };
            let qr_box: NodeId = view! {
                column {
                    style: qr_frame_style
                    role: A11yRole::Image
                    a11y_label: t(loc, I18N_KEY_SETTINGS_A11Y_QR_CANVAS).to_string()
                    { qr_canvas_node }
                }
            };
            view! {
                row {
                    style: layout_row_style
                    { qr_box }
                    column {
                        style: info_col_style
                        row {
                            style: meta_row_style
                            row {
                                style: meta_lead_style
                                text {
                                    style: dev_style
                                    { dev_meta }
                                }
                                { live_badge }
                            }
                        }
                        row {
                            style: meta_row_style
                            text {
                                style: url_flex_style
                                { url_caption }
                            }
                            { copy_btn }
                        }
                        text {
                            style: hint_style
                            { hint_text }
                        }
                    }
                }
            }
        } else {
            let solo_info_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Flex::Shrink(FlexFactor::None)
                Space::Gap(Length::Number(SPACE_XS))
            };
            view! {
                column {
                    style: solo_info_style
                    row {
                        style: meta_row_style
                        row {
                            style: meta_lead_style
                            text {
                                style: dev_style
                                { dev_meta }
                            }
                            { live_badge }
                        }
                        { copy_btn }
                    }
                    text {
                        style: hint_style
                        { hint_text }
                    }
                }
            }
        };
        let outer_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let outer_col: NodeId = view! {
            column {
                style: outer_style
                { mode_wrap }
                { content_row }
            }
        };
        vec![outer_col]
    };
    let qr_body_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let qr_body_host: NodeId = view! {
        column {
            style: qr_body_host_style
            bind_children: build_qr_body
        }
    };
    let qr_no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(qr_loc, I18N_KEY_PAIR_QR_HOST).to_string()
            trailing_actions: vec![hdr_action_slot]
            tokens: tokens
            style: qr_no_shrink
            { qr_body_host }
        }
    }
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
    let loc: AppLocale = state.active_locale_untracked();
    let uri_draft: Signal<String> = Signal::new(String::new());
    let st_pair: AgentClientState = state.clone();
    let on_pair = move |_: &Event| {
        let raw: String = uri_draft.get_untracked();
        if raw.trim().is_empty() {
            return;
        }
        let _: Result<QrScanDispatchOutcome, String> = st_pair.handle_scanned_qr_payload(&raw);
        let _: bool = uri_draft.set(String::new());
    };
    let pair_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let pair_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_QR_BTN_APPLY).to_string()
            tokens: tokens
            small()
            style: pair_btn_style
            on_click: on_pair
        }
    };
    let st_scan: AgentClientState = state.clone();
    let on_scan_qr = move |_: &Event| {
        st_scan.scan_qr_to_pair_pc();
    };
    let scan_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let scan_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_QR_BTN_SCAN).to_string()
            tokens: tokens
            secondary()
            small()
            style: scan_btn_style
            on_click: on_scan_qr
        }
    };
    let uri_input: NodeId = view! {
        EuvInput {
            value: uri_draft
            placeholder: t(loc, I18N_KEY_QR_SCAN_PLACEHOLDER).to_string()
            tokens: tokens
            trailing_actions(vec![pair_btn, scan_btn])
        }
    };
    let input_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let input_row: NodeId = view! {
        column {
            style: input_row_style
            role: A11yRole::Group
            a11y_label: t(loc, I18N_KEY_SETTINGS_A11Y_PAIR_URI).to_string()
            { uri_input }
        }
    };
    let paired_pcs_sig: Signal<Vec<PairedPcProfile>> = state.get_paired_pcs();
    let st_cards: AgentClientState = state.clone();
    let build_paired_pc_cards = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let pcs: Vec<PairedPcProfile> = paired_pcs_sig.get();
        let health_snap: BTreeMap<String, bool> = st_cards.get_remote_peer_health().get();
        if pcs.is_empty() {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { t(loc, I18N_KEY_PAIR_EMPTY_PCS) }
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
            let is_online: bool = health_snap
                .get(pc_id.as_str())
                .copied()
                .unwrap_or_else(|| pc.get_online());
            let dot_col: Color = if is_online {
                lp.get_success()
            } else {
                lp.get_muted_foreground()
            };
            let dot_style: Style = style! {
                Width::Size(Length::Number(SET_PAIR_DOT_PX))
                Height::Size(Length::Number(SET_PAIR_DOT_PX))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(dot_col)
                Flex::Shrink(FlexFactor::None)
            };
            let name_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let ws_style: Style = style! {
                Text::Size(Length::Number(11.5))
                Text::Color(lp.get_muted_foreground())
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let url_style: Style = style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(11.0))
                Text::Color(lp.get_muted_foreground())
                Width::Size(Length::Percent(100.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let header_left_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
            };
            let st_chat: AgentClientState = st_cards.clone();
            let chat_pc_id: String = pc_id.clone();
            let chat_pc_name: String = pc_name.clone();
            let new_chat_lbl: &str = t(loc, I18N_KEY_SHELL_BTN_NEW_CHAT);
            let new_chat_btn: NodeId = mount_a2a_pill_btn(
                new_chat_lbl.to_string(),
                format!("{new_chat_lbl} {pc_name}"),
                EuvTone::Primary,
                SET_ICON_BTN_PX,
                live_tok,
                move |_: &Event| {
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
            let rm_lbl: &str = t(loc, I18N_KEY_PLUGINS_BTN_REMOVE);
            let rm_btn: NodeId = mount_a2a_pill_btn(
                rm_lbl.to_string(),
                format!("{rm_lbl} {pc_name}"),
                EuvTone::Destructive,
                SET_ICON_BTN_PX,
                live_tok,
                move |_: &Event| {
                    st_rm.remove_paired_pc(&rm_pc_id);
                },
            );
            let card_actions_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let top_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(lp.get_card())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(lg.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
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
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let pcs_list_host: NodeId = view! {
        column {
            style: pcs_list_style
            bind_children: build_paired_pc_cards
        }
    };
    let pair_no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_PAIR_PC_TITLE).to_string()
            tokens: tokens
            style: pair_no_shrink
            { input_row }
            { pcs_list_host }
        }
    }
}

/// Maps a configured TTS model identifier to its 3-option Settings engine index (`0=Native`, `1=OpenAI API`, `2=Local ONNX`).
///
/// # Arguments
///
/// - `&str` - Active TTS model identifier from `VoiceConfig`.
///
/// # Returns
///
/// - `usize` - Matching segmented engine selector index.
#[must_use]
fn settings_voice_engine_to_index(model_id: &str) -> usize {
    let trimmed: &str = model_id.trim();
    if trimmed.is_empty()
        || trimmed == VOICE_MODEL_ID_SYSTEM_NATIVE
        || trimmed == VOICE_MODEL_ID_OS_TTS_ZH
        || trimmed == VOICE_MODEL_ID_OS_TTS_EN
    {
        return 0;
    }
    if trimmed == VOICE_MODEL_ID_API_TTS {
        return 1;
    }
    2
}

/// Returns the descriptive guidance caption for the selected TTS engine index (`0..=2`).
///
/// # Arguments
///
/// - `usize` - Selected TTS engine segmented index.
/// - `AppLocale` - Active UI locale for the guidance caption.
///
/// # Returns
///
/// - `&'static str` - Concise engine guidance text.
#[must_use]
fn settings_voice_engine_hint(idx: usize, loc: AppLocale) -> &'static str {
    match idx {
        1 => t(loc, I18N_KEY_SETTINGS_VOICE_HINT_API),
        2 => t(loc, I18N_KEY_SETTINGS_VOICE_HINT_LOCAL),
        _ => t(loc, I18N_KEY_SETTINGS_VOICE_HINT_NATIVE),
    }
}

/// Finds the closest preset speech rate index (`0..=3`) for `rate`.
///
/// # Arguments
///
/// - `f32` - Speech playback rate multiplier.
///
/// # Returns
///
/// - `usize` - Index into [`SET_VOICE_RATE_VALUES`].
#[must_use]
fn settings_voice_rate_to_index(rate: f32) -> usize {
    let mut best_idx: usize = 1;
    let mut best_diff: f32 = f32::MAX;
    for (idx, preset) in SET_VOICE_RATE_VALUES.iter().enumerate() {
        let diff: f32 = (rate - *preset).abs();
        if diff < best_diff {
            best_diff = diff;
            best_idx = idx;
        }
    }
    best_idx
}

/// Maps an STT language tag (`zh-CN`, `en-US`, `auto`) to its preset segmented index (`0..=2`).
///
/// # Arguments
///
/// - `&str` - Configured STT BCP-47 language tag.
///
/// # Returns
///
/// - `usize` - Matching segmented index into [`SET_VOICE_LANG_OPTIONS`].
#[must_use]
fn settings_voice_lang_to_index(lang: &str) -> usize {
    for (idx, preset) in SET_VOICE_LANG_OPTIONS.iter().enumerate() {
        if lang.eq_ignore_ascii_case(preset) {
            return idx;
        }
    }
    0
}

/// Persists modified Voice API text drafts (`api_base_url`, `api_key`, `api_tts_model`, `tts_voice_name`) on explicit Save or Test Speak without per-keystroke redaction feedback loops.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<String>` - Draft API base URL signal.
/// - `Signal<String>` - Draft API key signal.
/// - `Signal<String>` - Draft remote TTS model identifier signal.
/// - `Signal<String>` - Draft preferred TTS voice name signal.
fn apply_voice_api_drafts(
    state: &AgentClientState,
    base_url_draft: Signal<String>,
    api_key_draft: Signal<String>,
    tts_model_draft: Signal<String>,
    voice_name_draft: Signal<String>,
) {
    let cur: VoiceConfig = state.get_voice_config().get_untracked();
    let next_url: String = base_url_draft.get_untracked();
    if cur.get_api_base_url().as_str() != next_url.trim() {
        state.set_voice_api_base_url(&next_url);
    }
    let next_key: String = api_key_draft.get_untracked();
    if cur.get_api_key().as_str() != next_key.trim() {
        state.set_voice_api_key(&next_key);
    }
    let next_model: String = tts_model_draft.get_untracked();
    if cur.get_api_tts_model().as_str() != next_model.trim() {
        state.set_voice_api_tts_model(&next_model);
    }
    let next_voice: String = voice_name_draft.get_untracked();
    if cur.get_tts_voice_name().as_str() != next_voice.trim() {
        state.set_voice_tts_voice_name(&next_voice);
    }
}

/// Mounts the Voice & Audio configuration section inside the locked built-in Voice Studio plugin view.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Voice & Audio configuration column handle.
#[must_use]
pub(crate) fn mount_voice_config_plugin_section(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    mount_voice_audio_tab(state, tokens)
}

/// Mounts the unified Voice & Audio settings category with TTS engine selector, OpenAI-compatible speech API inputs, playback/STT controls, and live Test Speak / Stop diagnostics.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Voice & Audio settings category content column handle.
#[must_use]
fn mount_voice_audio_tab(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let cfg_sig: Signal<VoiceConfig> = state.get_voice_config();
    let voice_notice_sig: Signal<String> = state.get_voice_notice();
    let studio_notice_sig: Signal<String> = state.get_voice_studio_notice();
    let init_cfg: VoiceConfig = cfg_sig.get_untracked();
    let init_eng_idx: usize = settings_voice_engine_to_index(init_cfg.get_active_tts_model_id());
    let init_rate_idx: usize = settings_voice_rate_to_index(init_cfg.get_tts_rate());
    let init_lang_idx: usize = settings_voice_lang_to_index(init_cfg.get_stt_language());
    let engine_idx: Signal<usize> = Signal::new(init_eng_idx);
    let base_url_draft: Signal<String> = Signal::new(init_cfg.get_api_base_url().clone());
    let api_key_draft: Signal<String> = Signal::new(init_cfg.get_api_key().clone());
    let tts_model_draft: Signal<String> = Signal::new(init_cfg.get_api_tts_model().clone());
    let voice_name_draft: Signal<String> = Signal::new(init_cfg.get_tts_voice_name().clone());
    let rate_idx: Signal<usize> = Signal::new(init_rate_idx);
    let auto_read_checked: Signal<bool> = Signal::new(init_cfg.get_auto_speak_replies());
    let stt_lang_idx: Signal<usize> = Signal::new(init_lang_idx);
    let prev_eng_idx: Rc<Cell<usize>> = Rc::new(Cell::new(init_eng_idx));
    let prev_rate_idx: Rc<Cell<usize>> = Rc::new(Cell::new(init_rate_idx));
    let prev_lang_idx: Rc<Cell<usize>> = Rc::new(Cell::new(init_lang_idx));
    let prev_eng_sync: Rc<Cell<usize>> = Rc::clone(&prev_eng_idx);
    let prev_rate_sync: Rc<Cell<usize>> = Rc::clone(&prev_rate_idx);
    let prev_lang_sync: Rc<Cell<usize>> = Rc::clone(&prev_lang_idx);
    let st_eng: AgentClientState = state.clone();
    let st_rate: AgentClientState = state.clone();
    let st_auto: AgentClientState = state.clone();
    let st_lang: AgentClientState = state.clone();
    let (voice_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let cur: VoiceConfig = cfg_sig.get();
            let next_eng: usize = settings_voice_engine_to_index(cur.get_active_tts_model_id());
            prev_eng_sync.set(next_eng);
            let _: bool = engine_idx.set_if_changed(next_eng);
            let next_rate: usize = settings_voice_rate_to_index(cur.get_tts_rate());
            prev_rate_sync.set(next_rate);
            let _: bool = rate_idx.set_if_changed(next_rate);
            let _: bool = auto_read_checked.set_if_changed(cur.get_auto_speak_replies());
            let next_lang: usize = settings_voice_lang_to_index(cur.get_stt_language());
            prev_lang_sync.set(next_lang);
            let _: bool = stt_lang_idx.set_if_changed(next_lang);
        });
        let _: Effect = Effect::new(move || {
            let next_idx: usize = engine_idx.get();
            if prev_eng_idx.replace(next_idx) == next_idx {
                return;
            }
            let cur_id: String = st_eng
                .get_voice_config()
                .get_untracked()
                .get_active_tts_model_id()
                .clone();
            let target_id: &str = match next_idx {
                1 => VOICE_MODEL_ID_API_TTS,
                2 => {
                    if settings_voice_engine_to_index(&cur_id) == 2 {
                        return;
                    }
                    VOICE_MODEL_ID_BREEZE2_TW
                }
                _ => VOICE_MODEL_ID_SYSTEM_NATIVE,
            };
            if cur_id.as_str() != target_id {
                st_eng.select_tts_model(target_id);
            }
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = rate_idx.get().min(SET_VOICE_RATE_VALUES.len() - 1);
            if prev_rate_idx.replace(idx) == idx {
                return;
            }
            let target_rate: f32 = SET_VOICE_RATE_VALUES[idx];
            let cur_rate: f32 = st_rate.get_voice_config().get_untracked().get_tts_rate();
            if (cur_rate - target_rate).abs() > 0.01 {
                st_rate.set_voice_tts_rate(target_rate);
            }
        });
        let _: Effect = Effect::new(move || {
            let want_auto: bool = auto_read_checked.get();
            let cur_auto: bool = st_auto
                .get_voice_config()
                .get_untracked()
                .get_auto_speak_replies();
            if cur_auto != want_auto {
                st_auto.set_voice_auto_speak_replies(want_auto);
            }
        });
        Effect::new(move || {
            let idx: usize = stt_lang_idx.get().min(SET_VOICE_LANG_OPTIONS.len() - 1);
            if prev_lang_idx.replace(idx) == idx {
                return;
            }
            let target_lang: &str = SET_VOICE_LANG_OPTIONS[idx];
            let cur_lang: String = st_lang
                .get_voice_config()
                .get_untracked()
                .get_stt_language()
                .clone();
            if cur_lang.as_str() != target_lang {
                st_lang.set_voice_stt_language(target_lang);
            }
        })
    });
    let v_loc: AppLocale = state.active_locale_untracked();
    let engine_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(v_loc, I18N_KEY_SETTINGS_VOICE_ENG_NATIVE).to_string(),
                t(v_loc, I18N_KEY_SETTINGS_VOICE_ENG_API).to_string(),
                t(v_loc, I18N_KEY_SETTINGS_VOICE_ENG_LOCAL).to_string(),
            ]
            selected: engine_idx
            tokens: tokens
        }
    };
    let build_engine_hint = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let hint_text: &'static str = settings_voice_engine_hint(engine_idx.get(), v_loc);
        let hint_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
        };
        vec![view! {
            text {
                style: hint_style
                { hint_text }
            }
        }]
    };
    let hint_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let engine_hint_host: NodeId = view! {
        column {
            style: hint_host_style
            bind_children: build_engine_hint
        }
    };
    let eng_no_shrink: Style = settings_no_shrink_style();
    let engine_section: NodeId = view! {
        EuvSection {
            title: t(v_loc, I18N_KEY_SETTINGS_VOICE_SEC_ENGINE).to_string()
            tokens: tokens
            style: eng_no_shrink
            { engine_seg }
            { engine_hint_host }
        }
    };
    let base_url_input: NodeId = view! {
        EuvInput {
            value: base_url_draft
            placeholder: t(v_loc, I18N_KEY_SETTINGS_VOICE_INHERIT_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let base_url_field: NodeId = view! {
        EuvField {
            label: t(v_loc, I18N_KEY_SETTINGS_VOICE_FIELD_BASE_URL).to_string()
            error: String::new()
            control: base_url_input
            tokens: tokens
        }
    };
    let api_key_input: NodeId = view! {
        EuvInput {
            value: api_key_draft
            placeholder: t(v_loc, I18N_KEY_SETTINGS_VOICE_INHERIT_PLACEHOLDER).to_string()
            password: true
            tokens: tokens
        }
    };
    let api_key_field: NodeId = view! {
        EuvField {
            label: t(v_loc, I18N_KEY_MODELS_FIELD_KEY).to_string()
            error: String::new()
            control: api_key_input
            tokens: tokens
        }
    };
    let inherit_hint_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(tokens.get_palette().get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let inherit_hint: NodeId = view! {
        text {
            style: inherit_hint_style
            { t(v_loc, I18N_KEY_SETTINGS_VOICE_API_INHERIT_HINT) }
        }
    };
    let tts_model_input: NodeId = view! {
        EuvInput {
            value: tts_model_draft
            placeholder: SET_VOICE_PLACEHOLDER_TTS_MODEL.to_string()
            tokens: tokens
        }
    };
    let tts_model_field: NodeId = view! {
        EuvField {
            label: t(v_loc, I18N_KEY_SETTINGS_VOICE_FIELD_TTS_MODEL).to_string()
            error: String::new()
            control: tts_model_input
            tokens: tokens
        }
    };
    let voice_name_placeholder: &str = if v_loc == AppLocale::En {
        SET_VOICE_PLACEHOLDER_VOICE_NAME
    } else {
        t(v_loc, I18N_KEY_SETTINGS_PLACEHOLDER_VOICE_NAME)
    };
    let voice_name_input: NodeId = view! {
        EuvInput {
            value: voice_name_draft
            placeholder: voice_name_placeholder.to_string()
            tokens: tokens
        }
    };
    let voice_name_field: NodeId = view! {
        EuvField {
            label: t(v_loc, I18N_KEY_SETTINGS_VOICE_FIELD_VOICE_NAME).to_string()
            error: String::new()
            control: voice_name_input
            tokens: tokens
        }
    };
    let (pair_row_style, pair_cell_style): (Style, Style) =
        settings_pair_row_styles(SET_PAIR_FIELD_MIN_PX);
    let (_, wide_pair_cell_style): (Style, Style) =
        settings_pair_row_styles(SET_PAIR_WIDE_FIELD_MIN_PX);
    let api_creds_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: wide_pair_cell_style
                { base_url_field }
            }
            column {
                style: wide_pair_cell_style
                { api_key_field }
            }
        }
    };
    let model_voice_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { tts_model_field }
            }
            column {
                style: pair_cell_style
                { voice_name_field }
            }
        }
    };
    let st_save_api: AgentClientState = state.clone();
    let on_save_api = move |_: &Event| {
        apply_voice_api_drafts(
            &st_save_api,
            base_url_draft,
            api_key_draft,
            tts_model_draft,
            voice_name_draft,
        );
        let persisted: VoiceConfig = st_save_api.get_voice_config().get_untracked();
        let _: bool = base_url_draft.set_if_changed(persisted.get_api_base_url().clone());
        let _: bool = api_key_draft.set_if_changed(persisted.get_api_key().clone());
        let _: bool = tts_model_draft.set_if_changed(persisted.get_api_tts_model().clone());
        let _: bool = voice_name_draft.set_if_changed(persisted.get_tts_voice_name().clone());
        let saved_msg: String = t(v_loc, I18N_KEY_SETTINGS_MSG_VOICE_API_SAVED).to_string();
        let _: bool = voice_notice_sig.set(saved_msg.clone());
        let _: bool = studio_notice_sig.set(saved_msg);
    };
    let save_api_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let save_api_btn: NodeId = view! {
        EuvButton {
            label: t(v_loc, I18N_KEY_SETTINGS_VOICE_BTN_SAVE_API).to_string()
            tokens: tokens
            small()
            style: save_api_btn_style
            on_click: on_save_api
        }
    };
    let api_no_shrink: Style = settings_no_shrink_style();
    let api_section: NodeId = view! {
        EuvSection {
            title: t(v_loc, I18N_KEY_SETTINGS_VOICE_SEC_API).to_string()
            trailing_actions: vec![save_api_btn]
            tokens: tokens
            style: api_no_shrink
            { api_creds_row }
            { inherit_hint }
            { model_voice_row }
        }
    };
    let rate_field: NodeId = mount_segmented_field(
        t(v_loc, I18N_KEY_SETTINGS_VOICE_FIELD_RATE),
        &SET_VOICE_RATE_OPTIONS,
        rate_idx,
        tokens,
    );
    let auto_read_row: NodeId = mount_setting_switch_row(
        t(v_loc, I18N_KEY_SETTINGS_VOICE_ROW_AUTO_READ),
        auto_read_checked,
        false,
        tokens,
    );
    let stt_lang_field: NodeId = mount_segmented_field(
        t(v_loc, I18N_KEY_SETTINGS_VOICE_FIELD_STT_LANG),
        &SET_VOICE_LANG_OPTIONS,
        stt_lang_idx,
        tokens,
    );
    let rate_lang_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: wide_pair_cell_style
                { rate_field }
            }
            column {
                style: wide_pair_cell_style
                { stt_lang_field }
            }
        }
    };
    let playback_no_shrink: Style = settings_no_shrink_style();
    let playback_section: NodeId = view! {
        EuvSection {
            title: t(v_loc, I18N_KEY_SETTINGS_VOICE_SEC_PLAYBACK).to_string()
            tokens: tokens
            style: playback_no_shrink
            { rate_lang_row }
            { auto_read_row }
        }
    };
    let col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let col_node: NodeId = view! {
        column {
            style: col_style
            { engine_section }
            { api_section }
            { playback_section }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(col_node, voice_scope);
        },
        (),
    );
    col_node
}

/// Mounts the full-page Peer Interop, MCP/A2A, QR Pairing, and Storage Sync studio inside the locked built-in Peer Bridge plugin view.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable Peer & Sync plugin view handle.
#[must_use]
pub(crate) fn mount_peer_sync_plugin_view(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let body_content: NodeId = mount_extensions_sync_tab(state, live_tok);
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_title()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let sub_style: Style = style! {
        Text::Size(Length::Number((geo.get_font_body() - 1.5).max(11.0)))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Flex::Shrink(FlexFactor::None)
    };
    let divider: NodeId = view! {
        EuvDivider {
            tokens: live_tok
        }
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pad: Edges = Edges::new(
        SPACE_MD,
        SPACE_MD + init_safe.get_right().max(0.0),
        SPACE_MD + init_safe.get_bottom().max(0.0),
        SPACE_MD + init_safe.get_left().max(0.0),
    );
    let inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(880.0))
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_MD))
        Space::Padding(init_pad)
        Flex::Shrink(FlexFactor::None)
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
    let loc: AppLocale = state.active_locale_untracked();
    let mut inner_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            style: outer_style
            scroll {
                style: scroll_style
                column {
                    node_ref: inner_col
                    style: inner_style
                    column {
                        style: hdr_col_style
                        text {
                            style: title_style
                            { t(loc, I18N_KEY_SETTINGS_TAB_EXTENSIONS) }
                        }
                        text {
                            style: sub_style
                            { t(loc, I18N_KEY_SETTINGS_SEC_STORAGE_SUB) }
                        }
                    }
                    { divider }
                    { body_content }
                }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                SPACE_MD,
                SPACE_MD + safe.get_right().max(0.0),
                SPACE_MD + safe.get_bottom().max(0.0),
                SPACE_MD + safe.get_left().max(0.0),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(inner_col) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(inner_col, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, safe_scope);
        },
        (),
    );
    root
}

/// Mounts the Peer Interop, MCP/A2A, QR Pairing, and Storage Sync sections without conflicting plugin switches.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Peer & Sync content column handle.
fn mount_extensions_sync_tab(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let ext_loc: AppLocale = state.active_locale_untracked();
    let (pair_row_style, pair_cell_style): (Style, Style) =
        settings_pair_row_styles(SET_PAIR_FIELD_MIN_PX);
    let mcp_refresh_sig: Signal<u64> = Signal::new(0);
    let mcp_prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let mcp_cfg_sig: Signal<Vec<McpServerSpec>> = state.get_configured_mcp_servers();
    let mcp_tools_sig: Signal<BTreeMap<String, Vec<String>>> = state.get_mcp_discovered_tools();
    let mcp_errs_sig: Signal<BTreeMap<String, String>> = state.get_mcp_probe_errors();
    let mcp_snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_mcp: AgentClientState = state.clone();
    let build_mcp_list = move || -> Vec<NodeId> {
        let _tick: u64 = mcp_refresh_sig.get();
        let _prog_len: usize =
            mcp_prog_sig.with_ref(|p: &ProgressiveContextState| p.get_mcp_servers().len());
        let _cfg_len: usize = mcp_cfg_sig.with_ref(Vec::len);
        let _tools_len: usize = mcp_tools_sig.with_ref(BTreeMap::len);
        let _snaps_len: usize = mcp_snaps_sig.with_ref(Vec::len);
        let probe_errs: BTreeMap<String, String> = mcp_errs_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let servers: Vec<LoadedMcpSummary> = st_mcp.loaded_mcp_summaries();
        if servers.is_empty() {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(cur_tok.get_palette().get_muted_foreground())
            };
            return vec![view! {
                text {
                    style: empty_style
                    { t(ext_loc, I18N_KEY_SETTINGS_MCP_EMPTY) }
                }
            }];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(servers.len());
        let total: usize = servers.len();
        for (idx, srv) in servers.into_iter().enumerate() {
            let srv_name: String = srv.get_name().clone();
            let is_enabled: bool = srv.get_enabled();
            let badge: NodeId = view! {
                EuvBadge {
                    label: if is_enabled {
                        t(ext_loc, I18N_KEY_COMMON_ENABLED).to_string()
                    } else {
                        t(ext_loc, I18N_KEY_SKILLS_BADGE_DISABLED).to_string()
                    }
                    tone: if is_enabled {
                        EuvTone::Success
                    } else {
                        EuvTone::Neutral
                    }
                    tokens: cur_tok
                }
            };
            let control_node: NodeId = if is_enabled {
                let st_probe: AgentClientState = st_mcp.clone();
                let probe_name: String = srv_name.clone();
                let probe_lbl: &str = t(ext_loc, I18N_KEY_COMMON_TEST);
                let probe_a11y: String = format!("{probe_lbl} {srv_name}");
                let probe_btn: NodeId = mount_icon_action_btn(
                    AppIconGlyph::Replay,
                    &probe_a11y,
                    SET_ICON_BTN_PX,
                    cur_tok,
                    move |_: &Event| {
                        st_probe.probe_mcp_server_by_name(&probe_name);
                    },
                );
                let ctrl_row_style: Style = style! {
                    Width::Size(Length::FitContent)
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Flex::Shrink(FlexFactor::None)
                };
                view! {
                    row {
                        style: ctrl_row_style
                        { badge }
                        { probe_btn }
                    }
                }
            } else {
                badge
            };
            let tool_count: String = srv.get_exposed_tools().len().to_string();
            let base_desc: String = t_replace(
                ext_loc,
                I18N_KEY_SETTINGS_MCP_ITEM_META,
                &[
                    (I18N_PH_TRANSPORT, srv.get_transport().as_str()),
                    (I18N_PH_SOURCE, srv.get_endpoint().as_str()),
                    (I18N_PH_COUNT, tool_count.as_str()),
                ],
            );
            let desc: String = match probe_errs.get(&srv_name) {
                Some(err_msg) if !err_msg.trim().is_empty() => format!("{base_desc} · {err_msg}"),
                _ => base_desc,
            };
            let no_shrink: Style = style! {
                Flex::Shrink(FlexFactor::None)
            };
            nodes.push(view! {
                EuvSettingRow {
                    title: srv_name
                    description: desc
                    control: control_node
                    divider: idx + 1 < total
                    tokens: cur_tok
                    style: no_shrink
                }
            });
        }
        nodes
    };
    let mcp_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let mcp_host: NodeId = view! {
        column {
            style: mcp_host_style
            bind_children: build_mcp_list
        }
    };
    let st_imp_mcp: AgentClientState = state.clone();
    let on_import_mcp = move |_: &Event| {
        st_imp_mcp.import_local_agent_configs();
        st_imp_mcp.rescan_progressive_rules();
        st_imp_mcp.probe_loaded_mcp_servers_async();
        let next_tick: u64 = mcp_refresh_sig.get_untracked().wrapping_add(1);
        let _: bool = mcp_refresh_sig.set(next_tick);
    };
    let imp_mcp_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let imp_mcp_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_SETTINGS_MCP_BTN_IMPORT).to_string()
            tokens: tokens
            outline()
            small()
            style: imp_mcp_btn_style
            on_click: on_import_mcp
        }
    };
    let mcp_no_shrink: Style = settings_no_shrink_style();
    let mcp_section: NodeId = view! {
        EuvSection {
            title: t(ext_loc, I18N_KEY_SETTINGS_MCP_SUBTITLE).to_string()
            trailing_actions: vec![imp_mcp_btn]
            tokens: tokens
            style: mcp_no_shrink
            { mcp_host }
        }
    };
    let a2a_section: NodeId =
        mount_a2a_protocol_section(state, tokens, pair_row_style, pair_cell_style);
    let mcp_a2a_body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let mcp_a2a_body: NodeId = view! {
        column {
            style: mcp_a2a_body_style
            { mcp_section }
            { a2a_section }
        }
    };
    let mcp_a2a_open: Signal<bool> = Signal::new(false);
    let mcp_a2a_collapse: NodeId = view! {
        EuvCollapsible {
            open: mcp_a2a_open
            title: t(ext_loc, I18N_KEY_SETTINGS_SEC_MCP_A2A_PEERS).to_string()
            content: mcp_a2a_body
            tokens: tokens
        }
    };
    let bind_input: NodeId = view! {
        EuvInput {
            value: state.get_host_bind_input()
            placeholder: SET_FIELD_BIND_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let bind_field: NodeId = view! {
        EuvField {
            label: t(ext_loc, I18N_KEY_PAIR_FIELD_BIND).to_string()
            error: String::new()
            control: bind_input
            tokens: tokens
        }
    };
    let token_input: NodeId = view! {
        EuvInput {
            value: state.get_peer_token_input()
            placeholder: t(ext_loc, I18N_KEY_SETTINGS_FIELD_TOKEN_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let token_field: NodeId = view! {
        EuvField {
            label: t(ext_loc, I18N_KEY_PAIR_FIELD_TOKEN).to_string()
            error: String::new()
            control: token_input
            tokens: tokens
        }
    };
    let st_start: AgentClientState = state.clone();
    let on_start_host = move |_: &Event| {
        let addr: String = st_start.get_host_bind_input().get_untracked();
        let tok: String = st_start.get_peer_token_input().get_untracked();
        if let Err(err_msg) = st_start.start_local_peer_host(&addr, tok) {
            st_start.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
        }
    };
    let start_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let start_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_PAIR_BTN_START).to_string()
            tokens: tokens
            small()
            style: start_btn_style
            on_click: on_start_host
        }
    };
    let st_stop: AgentClientState = state.clone();
    let on_stop_host = move |_: &Event| {
        st_stop.stop_local_peer_host();
    };
    let stop_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        t(ext_loc, I18N_KEY_PAIR_BTN_STOP),
        SET_ICON_BTN_PX,
        tokens,
        on_stop_host,
    );
    let host_url_sig: Signal<String> = state.get_host_bridge_url();
    let build_host_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let url_text: String = host_url_sig.get();
        let is_stopped: bool = url_text == STATUS_BRIDGE_STOPPED;
        let tone: EuvTone = if is_stopped {
            EuvTone::Neutral
        } else {
            EuvTone::Success
        };
        let badge_lbl: String = if is_stopped {
            t(ext_loc, I18N_KEY_COMMON_STOPPED).to_string()
        } else {
            url_text
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: badge_lbl
                tone: tone
                tokens: live_tok
            }
        };
        vec![badge]
    };
    let badge_row_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let host_badge_host: NodeId = view! {
        row {
            style: badge_row_style
            bind_children: build_host_badge
        }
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
    let host_btns_style: Style = style! {
        Width::Max(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::One)
    };
    let host_btns_row: NodeId = view! {
        row {
            style: host_btns_style
            { start_btn }
            { stop_btn }
        }
    };
    let host_no_shrink: Style = settings_no_shrink_style();
    let host_section: NodeId = view! {
        EuvSection {
            title: t(ext_loc, I18N_KEY_PAIR_SEC_HOST).to_string()
            trailing_actions: vec![host_badge_host, host_btns_row]
            tokens: tokens
            style: host_no_shrink
            { host_fields_row }
        }
    };
    let st_connect: AgentClientState = state.clone();
    let on_connect = move |_: &Event| {
        let ep: String = st_connect.get_peer_endpoint_input().get_untracked();
        let tok: String = st_connect.get_remote_peer_token_input().get_untracked();
        st_connect.connect_remote_peer_async(&ep, &tok, false);
    };
    let connect_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let connect_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_PAIR_BTN_CONNECT).to_string()
            tokens: tokens
            small()
            style: connect_btn_style
            on_click: on_connect
        }
    };
    let endpoint_control_row: NodeId = view! {
        EuvInput {
            value: state.get_peer_endpoint_input()
            placeholder: SET_FIELD_ENDPOINT_PLACEHOLDER.to_string()
            tokens: tokens
            trailing: connect_btn
        }
    };
    let endpoint_field: NodeId = view! {
        EuvField {
            label: t(ext_loc, I18N_KEY_PAIR_FIELD_URL).to_string()
            error: String::new()
            control: endpoint_control_row
            tokens: tokens
        }
    };
    let remote_token_input: NodeId = view! {
        EuvInput {
            value: state.get_remote_peer_token_input()
            placeholder: t(ext_loc, I18N_KEY_SETTINGS_FIELD_TOKEN_PLACEHOLDER).to_string()
            tokens: tokens
        }
    };
    let remote_token_field: NodeId = view! {
        EuvField {
            label: t(ext_loc, I18N_KEY_PAIR_FIELD_TOKEN).to_string()
            error: String::new()
            control: remote_token_input
            tokens: tokens
        }
    };
    let remote_conn_sig: Signal<PeerConnectionConfig> = state.get_peer_connection();
    let remote_connecting_sig: Signal<bool> = state.get_remote_peer_connecting();
    let remote_err_sig: Signal<String> = state.get_remote_peer_connect_error();
    let build_remote_status_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let conn: PeerConnectionConfig = remote_conn_sig.get();
        let connecting: bool = remote_connecting_sig.get();
        let err_msg: String = remote_err_sig.get();
        let (lbl, tone): (String, EuvTone) = if connecting {
            (PEER_STATUS_CONNECTING.to_string(), EuvTone::Primary)
        } else if conn.get_connected() {
            let target_lbl: String = conn
                .remote_device_ref()
                .map(|dev: &PeerDeviceInfo| dev.get_display_name().clone())
                .filter(|name: &String| !name.trim().is_empty())
                .unwrap_or_else(|| conn.get_endpoint_url().clone());
            (
                format!("{PEER_STATUS_CONNECTED_PREFIX}{target_lbl}"),
                EuvTone::Success,
            )
        } else if !err_msg.trim().is_empty() {
            (
                format!("{PEER_STATUS_ERROR_PREFIX}{err_msg}"),
                EuvTone::Destructive,
            )
        } else {
            (PEER_STATUS_DISCONNECTED.to_string(), EuvTone::Neutral)
        };
        vec![view! {
            EuvBadge {
                label: lbl
                tone: tone
                tokens: live_tok
            }
        }]
    };
    let remote_badge_host: NodeId = view! {
        row {
            style: badge_row_style
            bind_children: build_remote_status_badge
        }
    };
    let remote_fields_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { endpoint_field }
            }
            column {
                style: pair_cell_style
                { remote_token_field }
            }
        }
    };
    let st_sync: AgentClientState = state.clone();
    let on_sync = move |_: &Event| {
        let _: usize = st_sync.poll_remote_events();
    };
    let sync_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        t(ext_loc, I18N_KEY_PAIR_BTN_SYNC),
        SET_ICON_BTN_PX,
        tokens,
        on_sync,
    );
    let st_disc: AgentClientState = state.clone();
    let on_disconnect = move |_: &Event| {
        st_disc.disconnect_remote_peer();
    };
    let disc_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        t(ext_loc, I18N_KEY_PAIR_BTN_DISCONNECT),
        SET_ICON_BTN_PX,
        tokens,
        on_disconnect,
    );
    let remote_no_shrink: Style = settings_no_shrink_style();
    let remote_section: NodeId = view! {
        EuvSection {
            title: t(ext_loc, I18N_KEY_PAIR_SEC_REMOTE).to_string()
            trailing_actions: vec![remote_badge_host, sync_btn, disc_btn]
            tokens: tokens
            style: remote_no_shrink
            { remote_fields_row }
        }
    };
    let qr_host_section: NodeId = mount_host_pc_qr_section(state, tokens);
    let pair_pc_section: NodeId = mount_pair_with_pc_section(state, tokens);
    let pairing_body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let pairing_body: NodeId = view! {
        column {
            style: pairing_body_style
            { qr_host_section }
            { pair_pc_section }
            { host_section }
            { remote_section }
        }
    };
    let pairing_open: Signal<bool> = Signal::new(false);
    let pairing_collapse: NodeId = view! {
        EuvCollapsible {
            open: pairing_open
            title: t(ext_loc, I18N_KEY_SETTINGS_SEC_PAIRING).to_string()
            content: pairing_body
            tokens: tokens
        }
    };
    let persistent_card: NodeId = mount_persistent_storage_card(state, tokens);
    let cfg_path_row: NodeId = mount_storage_path_row(
        SET_ROW_CONFIG_PATH_LABEL,
        state.get_client_config_display_path(),
        t(ext_loc, I18N_KEY_COMMON_PORTABLE),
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
    let transfer_json_sig: Signal<String> = Signal::new(String::new());
    let transfer_notice_sig: Signal<(bool, String)> = Signal::new((false, String::new()));
    let transfer_area_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(112.0))
    };
    let st_export: AgentClientState = state.clone();
    let on_export_json = move |_: &Event| {
        let env: FullConfigTransferEnvelope = st_export.export_full_config_transfer_envelope();
        match to_string_pretty(&env) {
            Ok(json_text) => {
                let _: bool = Context::current().copy_to_clipboard(json_text.as_str());
                let _: bool = transfer_json_sig.set(json_text);
                let _: bool = transfer_notice_sig.set((
                    false,
                    t(ext_loc, I18N_KEY_SETTINGS_MSG_STORAGE_EXPORT_OK).to_string(),
                ));
            }
            Err(err) => {
                let err_text: String = err.to_string();
                let _: bool = transfer_notice_sig.set((
                    true,
                    t_replace(
                        ext_loc,
                        I18N_KEY_SETTINGS_ERR_EXPORT_FAILED,
                        &[(I18N_PH_ERR, err_text.as_str())],
                    ),
                ));
            }
        }
    };
    let st_import: AgentClientState = state.clone();
    let on_import_json = move |_: &Event| {
        let raw: String = transfer_json_sig.get_untracked();
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            let _: bool = transfer_notice_sig.set((
                true,
                t(ext_loc, I18N_KEY_SETTINGS_MSG_STORAGE_IMPORT_EMPTY).to_string(),
            ));
            return;
        }
        match from_str::<FullConfigTransferEnvelope>(trimmed) {
            Ok(env) => match st_import.apply_full_config_overwrite(env) {
                Ok(()) => {
                    let _: bool = transfer_notice_sig.set((
                        false,
                        t(ext_loc, I18N_KEY_SETTINGS_MSG_STORAGE_IMPORT_OK).to_string(),
                    ));
                }
                Err(err) => {
                    let _: bool = transfer_notice_sig.set((
                        true,
                        t_replace(
                            ext_loc,
                            I18N_KEY_SETTINGS_ERR_IMPORT_FAILED,
                            &[(I18N_PH_ERR, err.as_str())],
                        ),
                    ));
                }
            },
            Err(err) => {
                let err_text: String = err.to_string();
                let _: bool = transfer_notice_sig.set((
                    true,
                    t_replace(
                        ext_loc,
                        I18N_KEY_SETTINGS_ERR_INVALID_BUNDLE,
                        &[(I18N_PH_ERR, err_text.as_str())],
                    ),
                ));
            }
        }
    };
    let export_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_EXPORT).to_string()
            tokens: tokens
            ghost()
            small()
            on_click: on_export_json
        }
    };
    let import_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT).to_string()
            tokens: tokens
            small()
            on_click: on_import_json
        }
    };
    let transfer_area: NodeId = view! {
        EuvTextarea {
            value: transfer_json_sig
            placeholder: t(ext_loc, I18N_KEY_SETTINGS_STORAGE_TRANSFER_PLACEHOLDER).to_string()
            tokens: tokens
            style: transfer_area_style
            trailing_actions: vec![export_btn, import_btn]
        }
    };
    let transfer_field: NodeId = view! {
        EuvField {
            label: t(ext_loc, I18N_KEY_SETTINGS_STORAGE_TRANSFER_LABEL).to_string()
            error: String::new()
            control: transfer_area
            tokens: tokens
        }
    };
    let build_xfer_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (is_error, msg): (bool, String) = transfer_notice_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let tone: EuvTone = if is_error {
            EuvTone::Destructive
        } else {
            EuvTone::Success
        };
        vec![view! {
            EuvAlert {
                title: t(ext_loc, I18N_KEY_SETTINGS_SEC_STORAGE_TRANSFER).to_string()
                description: msg
                tone: tone
                tokens: cur_tok
            }
        }]
    };
    let xfer_notice_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let xfer_notice_host: NodeId = view! {
        column {
            style: xfer_notice_style
            bind_children: build_xfer_notice
        }
    };
    let storage_no_shrink: Style = settings_no_shrink_style();
    let storage_section: NodeId = view! {
        EuvSection {
            title: t(ext_loc, I18N_KEY_SET_SEC_STORAGE).to_string()
            subtitle: t(ext_loc, I18N_KEY_SETTINGS_SEC_STORAGE_SUB).to_string()
            tokens: tokens
            style: storage_no_shrink
            { persistent_card }
            { cfg_path_row }
            { sec_path_row }
            { transfer_field }
            { xfer_notice_host }
        }
    };
    let storage_open: Signal<bool> = Signal::new(false);
    let storage_collapse: NodeId = view! {
        EuvCollapsible {
            open: storage_open
            title: t(ext_loc, I18N_KEY_SETTINGS_SEC_STORAGE_SYNC).to_string()
            content: storage_section
            tokens: tokens
        }
    };
    let signal_section: NodeId = mount_distributed_signal_section(state, tokens);
    let col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: col_style
            { signal_section }
            { mcp_a2a_collapse }
            { pairing_collapse }
            { storage_collapse }
        }
    }
}

/// Computes deterministic `(x, y)` node center coordinates for the GPU-drawn distributed topology graph canvas.
///
/// # Arguments
///
/// - `&SignalTopologySnapshot` - Live distributed topology snapshot.
/// - `Rect` - Canvas drawing bounds in logical pixels.
///
/// # Returns
///
/// - `Vec<(String, Point)>` - Ordered `(node_id, center_point)` pairs matching `topology.get_nodes()`.
#[must_use]
fn compute_signal_topology_positions(
    topology: &SignalTopologySnapshot,
    bounds: Rect,
) -> Vec<(String, Point)> {
    let nodes: &[SignalNodeInfo] = topology.get_nodes();
    let count: usize = nodes.len();
    if count == 0 {
        return Vec::new();
    }
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let rx: f32 = (bounds.get_width() * 0.36).max(36.0);
    let ry: f32 = (bounds.get_height() * 0.34).max(32.0);
    let mut positions: Vec<(String, Point)> = Vec::with_capacity(count);
    if count == 1 {
        positions.push((nodes[0].get_node_id().clone(), Point::new(cx, cy)));
        return positions;
    }
    match topology.get_topology_mode() {
        SignalTopologyMode::Direct => {
            for (idx, node) in nodes.iter().enumerate() {
                let offset_x: f32 = if idx % 2 == 0 { -rx * 0.58 } else { rx * 0.58 };
                positions.push((node.get_node_id().clone(), Point::new(cx + offset_x, cy)));
            }
        }
        SignalTopologyMode::HubSpoke => {
            let hub_id: &str = topology.get_hub_node_id().as_str();
            let mut spoke_indices: Vec<usize> = Vec::with_capacity(count);
            for (idx, node) in nodes.iter().enumerate() {
                if node.get_node_id().as_str() == hub_id || node.get_role() == SignalNodeRole::Hub {
                    positions.push((node.get_node_id().clone(), Point::new(cx, cy)));
                } else {
                    spoke_indices.push(idx);
                }
            }
            let spoke_total: usize = spoke_indices.len().max(1);
            for (spoke_rank, node_idx) in spoke_indices.into_iter().enumerate() {
                let angle: f32 = -PI * 0.5 + TAU * (spoke_rank as f32) / (spoke_total as f32);
                let px: f32 = cx + rx * angle.cos();
                let py: f32 = cy + ry * angle.sin();
                positions.push((nodes[node_idx].get_node_id().clone(), Point::new(px, py)));
            }
        }
        SignalTopologyMode::Hybrid => {
            let mut hubs: Vec<usize> = Vec::new();
            let mut peers: Vec<usize> = Vec::new();
            for (idx, node) in nodes.iter().enumerate() {
                if node.get_role() == SignalNodeRole::Hub {
                    hubs.push(idx);
                } else {
                    peers.push(idx);
                }
            }
            let hub_total: usize = hubs.len().max(1);
            for (rank, node_idx) in hubs.into_iter().enumerate() {
                let angle: f32 = -PI * 0.5 + TAU * (rank as f32) / (hub_total as f32);
                let px: f32 = cx + rx * 0.38 * angle.cos();
                let py: f32 = cy + ry * 0.38 * angle.sin();
                positions.push((nodes[node_idx].get_node_id().clone(), Point::new(px, py)));
            }
            let peer_total: usize = peers.len().max(1);
            for (rank, node_idx) in peers.into_iter().enumerate() {
                let angle: f32 = -PI * 0.25 + TAU * (rank as f32) / (peer_total as f32);
                let px: f32 = cx + rx * 0.88 * angle.cos();
                let py: f32 = cy + ry * 0.88 * angle.sin();
                positions.push((nodes[node_idx].get_node_id().clone(), Point::new(px, py)));
            }
        }
        SignalTopologyMode::Mesh => {
            for (idx, node) in nodes.iter().enumerate() {
                let angle: f32 = -PI * 0.5 + TAU * (idx as f32) / (count as f32);
                let px: f32 = cx + rx * angle.cos();
                let py: f32 = cy + ry * angle.sin();
                positions.push((node.get_node_id().clone(), Point::new(px, py)));
            }
        }
    }
    positions
}

/// Looks up the precomputed canvas point for `id` in `coords`.
///
/// # Arguments
///
/// - `&[(String, Point)]` - Computed `(node_id, center_point)` topology coordinates.
/// - `&str` - Node identifier to locate.
///
/// # Returns
///
/// - `Option<Point>` - Matching node center point if present.
fn lookup_signal_topology_pos(coords: &[(String, Point)], id: &str) -> Option<Point> {
    coords
        .iter()
        .find(|(nid, _): &&(String, Point)| nid.as_str() == id)
        .map(|(_, pt): &(String, Point)| *pt)
}

/// Paints the live vector distributed multi-agent network topology graph onto a GPU `DisplayList`.
///
/// # Arguments
///
/// - `&SignalTopologySnapshot` - Live topology snapshot (`nodes`, `edges`, `topology_mode`).
/// - `&str` - Local device's own `node_id` highlighted with the theme primary ring.
/// - `ThemeTokens` - Live Light/Dark theme tokens.
/// - `Rect` - Logical canvas bounds.
/// - `&mut DisplayList` - Destination GPU vector display list.
fn draw_signal_topology_canvas(
    topology: &SignalTopologySnapshot,
    self_node_id: &str,
    tokens: ThemeTokens,
    bounds: Rect,
    dl: &mut DisplayList,
) {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    dl.push(DrawCommand::PushClip(bounds));
    dl.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: pal.get_muted(),
        radius: CornerRadius::all(geo.get_radius_md()),
        border: Border::new(geo.get_border_width(), pal.get_border()),
    });
    let coords: Vec<(String, Point)> = compute_signal_topology_positions(topology, bounds);
    for edge in topology.get_edges().iter() {
        let Some(from_pt) = lookup_signal_topology_pos(&coords, edge.get_from_node_id().as_str())
        else {
            continue;
        };
        let Some(to_pt) = lookup_signal_topology_pos(&coords, edge.get_to_node_id().as_str())
        else {
            continue;
        };
        let (edge_color, edge_width): (Color, f32) = match edge.get_transport() {
            SignalLinkTransport::DirectLan | SignalLinkTransport::WebRtc => {
                (SET_SIGNAL_COLOR_DIRECT_EDGE, 2.2)
            }
            SignalLinkTransport::SignalRelay => (pal.get_border(), 1.4),
        };
        dl.push(DrawCommand::Line {
            from: from_pt,
            to: to_pt,
            color: edge_color,
            width: edge_width,
        });
    }
    let mut role_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = role_style
        .set_font_size(10.5)
        .set_color(pal.get_foreground());
    let mut label_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = label_style
        .set_font_size(10.0)
        .set_color(pal.get_muted_foreground());
    let node_r: f32 = SET_SIGNAL_NODE_RADIUS_PX;
    for node in topology.get_nodes().iter() {
        let Some(center) = lookup_signal_topology_pos(&coords, node.get_node_id().as_str()) else {
            continue;
        };
        let is_self: bool = node.get_node_id().as_str() == self_node_id;
        let ring_color: Color = if is_self {
            pal.get_primary()
        } else if node.get_online() {
            SET_SIGNAL_COLOR_ONLINE
        } else {
            SET_SIGNAL_COLOR_OFFLINE
        };
        let node_rect: Rect = Rect::new(
            center.get_x() - node_r,
            center.get_y() - node_r,
            node_r * 2.0,
            node_r * 2.0,
        );
        dl.push(DrawCommand::FillRoundedRect {
            rect: node_rect,
            color: pal.get_card(),
            radius: CornerRadius::all(node_r),
            border: Border::new(if is_self { 2.4 } else { 1.6 }, ring_color),
        });
        let role_initial: &str = match node.get_role() {
            SignalNodeRole::Hub => "H",
            SignalNodeRole::Agent => "A",
            SignalNodeRole::Worker => "W",
            SignalNodeRole::Controller => "C",
            SignalNodeRole::Relay => "R",
        };
        dl.push(DrawCommand::TextRun {
            rect: Rect::new(center.get_x() - 4.0, center.get_y() - 6.5, 12.0, 14.0),
            text: role_initial.to_string(),
            style: role_style,
        });
        let status_dot_color: Color = if node.get_online() {
            SET_SIGNAL_COLOR_ONLINE
        } else {
            SET_SIGNAL_COLOR_OFFLINE
        };
        dl.push(DrawCommand::Circle {
            center: Point::new(
                center.get_x() + node_r * 0.72,
                center.get_y() - node_r * 0.72,
            ),
            radius: 3.6,
            color: status_dot_color,
        });
        let raw_name: &str = node.get_metadata().get_device_name().as_str();
        let caption: String = take_graphemes(raw_name, SET_SIGNAL_NODE_LABEL_MAX_CHARS).to_string();
        dl.push(DrawCommand::TextRun {
            rect: Rect::new(
                (center.get_x() - 42.0).max(bounds.get_x() + 4.0),
                center.get_y() + node_r + 3.0,
                84.0,
                14.0,
            ),
            text: caption,
            style: label_style,
        });
    }
    dl.push(DrawCommand::PopClip);
}

/// Mounts the Distributed Multi-Agent Signaling & Topology studio (`euv-signal/v2`, backed by `https://devhub.vip`).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvSection` for creating, joining, visualizing, and messaging distributed agent networks.
#[must_use]
fn mount_distributed_signal_section(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let loc_sig: Signal<AppLocale> = state.get_active_locale();
    let srv_sig: Signal<String> = state.get_signal_server_url_input();
    let net_name_sig: Signal<String> = state.get_signal_network_name_input();
    let mode_idx_sig: Signal<usize> = state.get_signal_mode_idx();
    let role_idx_sig: Signal<usize> = state.get_signal_role_idx();
    let join_code_sig: Signal<String> = state.get_signal_join_code_input();
    let relay_msg_sig: Signal<String> = state.get_signal_relay_input();
    let relay_target_sig: Signal<String> = state.get_signal_relay_target_input();
    let connected_sig: Signal<bool> = state.get_signal_connected();
    let topo_sig: Signal<Option<SignalTopologySnapshot>> = state.get_signal_topology();
    let notice_sig: Signal<String> = state.get_signal_status_notice();
    let active_code_sig: Signal<String> = state.get_signal_join_code();
    let qr_uri_sig: Signal<String> = state.get_signal_invite_qr_uri();
    let qr_mat_sig: Signal<Option<QrCodeMatrix>> = state.get_signal_invite_qr_matrix();
    let self_id_sig: Signal<String> = state.get_signal_self_node_id();
    let self_role_sig: Signal<SignalNodeRole> = state.get_signal_self_role();
    let saved_sig: Signal<Vec<SavedSignalNetworkProfile>> = state.get_signal_saved_networks();
    let relay_log_sig: Signal<Vec<SignalRelayLogEntry>> = state.get_signal_relay_log();
    let (pair_row_style, pair_cell_style): (Style, Style) =
        settings_pair_row_styles(SET_PAIR_FIELD_MIN_PX);
    let srv_input: NodeId = view! {
        EuvInput {
            value: srv_sig
            placeholder: SET_SIGNAL_SERVER_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let srv_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SIGNAL_FIELD_SERVER).to_string()
            error: String::new()
            control: srv_input
            tokens: tokens
        }
    };
    let name_input: NodeId = view! {
        EuvInput {
            value: net_name_sig
            placeholder: t(loc, I18N_KEY_SIGNAL_FIELD_NETWORK_NAME).to_string()
            tokens: tokens
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SIGNAL_FIELD_NETWORK_NAME).to_string()
            error: String::new()
            control: name_input
            tokens: tokens
        }
    };
    let mode_opts: Vec<String> = vec![
        t(loc, I18N_KEY_SIGNAL_MODE_DIRECT).to_string(),
        t(loc, I18N_KEY_SIGNAL_MODE_HUB_SPOKE).to_string(),
        t(loc, I18N_KEY_SIGNAL_MODE_MESH).to_string(),
        t(loc, I18N_KEY_SIGNAL_MODE_HYBRID).to_string(),
    ];
    let mode_seg: NodeId = view! {
        EuvSegmented {
            options: mode_opts
            selected: mode_idx_sig
            tokens: tokens
        }
    };
    let mode_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SIGNAL_FIELD_TOPOLOGY).to_string()
            error: String::new()
            control: mode_seg
            tokens: tokens
        }
    };
    let role_opts: Vec<String> = vec![
        t(loc, I18N_KEY_SIGNAL_ROLE_HUB).to_string(),
        t(loc, I18N_KEY_SIGNAL_ROLE_AGENT).to_string(),
        t(loc, I18N_KEY_SIGNAL_ROLE_WORKER).to_string(),
        t(loc, I18N_KEY_SIGNAL_ROLE_CONTROLLER).to_string(),
        t(loc, I18N_KEY_SIGNAL_ROLE_RELAY).to_string(),
    ];
    let role_seg: NodeId = view! {
        EuvSegmented {
            options: role_opts
            selected: role_idx_sig
            tokens: tokens
        }
    };
    let role_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SIGNAL_FIELD_ROLE).to_string()
            error: String::new()
            control: role_seg
            tokens: tokens
        }
    };
    let st_create: AgentClientState = state.clone();
    let on_create = move |_: &Event| {
        let name: String = st_create.get_signal_network_name_input().get_untracked();
        let mode: SignalTopologyMode =
            signal_topology_mode_from_index(st_create.get_signal_mode_idx().get_untracked());
        let role: SignalNodeRole =
            signal_node_role_from_index(st_create.get_signal_role_idx().get_untracked());
        if let Err(err) = st_create.create_signal_network(&name, mode, role, None) {
            let _: bool = st_create.get_signal_status_notice().set_if_changed(err);
        }
    };
    let create_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_SIGNAL_BTN_CREATE).to_string()
            tokens: tokens
            small()
            on_click: on_create
        }
    };
    let join_input: NodeId = view! {
        EuvInput {
            value: join_code_sig
            placeholder: SET_SIGNAL_JOIN_CODE_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let join_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SIGNAL_FIELD_JOIN_CODE).to_string()
            error: String::new()
            control: join_input
            tokens: tokens
        }
    };
    let st_join: AgentClientState = state.clone();
    let on_join = move |_: &Event| {
        let code: String = st_join.get_signal_join_code_input().get_untracked();
        let role: SignalNodeRole =
            signal_node_role_from_index(st_join.get_signal_role_idx().get_untracked());
        if let Err(err) = st_join.join_signal_network(&code, role) {
            let _: bool = st_join.get_signal_status_notice().set_if_changed(err);
        }
    };
    let join_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_SIGNAL_BTN_JOIN).to_string()
            tokens: tokens
            secondary()
            small()
            on_click: on_join
        }
    };
    let st_scan: AgentClientState = state.clone();
    let on_scan = move |_: &Event| {
        st_scan.scan_qr_to_pair_pc();
    };
    let scan_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_PAIR_BTN_SCAN_QR).to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_scan
        }
    };
    let action_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let st_live: AgentClientState = state.clone();
    let build_live_signal_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let cur_loc: AppLocale = loc_sig.get();
        let is_connected: bool = connected_sig.get();
        let topo_opt: Option<SignalTopologySnapshot> = topo_sig.get();
        let notice: String = notice_sig.get();
        let invite_code: String = active_code_sig.get();
        let invite_uri: String = qr_uri_sig.get();
        let qr_opt: Option<QrCodeMatrix> = qr_mat_sig.get();
        let self_node_id: String = self_id_sig.get();
        let self_role: SignalNodeRole = self_role_sig.get();
        let saved_list: Vec<SavedSignalNetworkProfile> = saved_sig.get();
        let relay_entries: Vec<SignalRelayLogEntry> = relay_log_sig.get();
        let mut items: Vec<NodeId> = Vec::new();
        let status_badge: NodeId = view! {
            EuvBadge {
                label: if is_connected {
                    t(cur_loc, I18N_KEY_SIGNAL_STATUS_CONNECTED).to_string()
                } else {
                    t(cur_loc, I18N_KEY_SIGNAL_STATUS_DISCONNECTED).to_string()
                }
                tone: if is_connected {
                    EuvTone::Success
                } else {
                    EuvTone::Neutral
                }
                tokens: live_tok
            }
        };
        let notice_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(lp.get_muted_foreground())
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Overflow(TextOverflow::Wrap)
        };
        let status_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        items.push(view! {
            row {
                style: status_row_style
                { status_badge }
                text {
                    style: notice_style
                    { notice }
                }
            }
        });
        if is_connected {
            let mut live_btns: Vec<NodeId> = Vec::new();
            let st_inv: AgentClientState = st_live.clone();
            live_btns.push(view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_SIGNAL_BTN_MINT_INVITE).to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: move |_: &Event| {
                        if let Err(err) = st_inv.create_signal_invite(SignalNodeRole::Agent) {
                            let _: bool = st_inv.get_signal_status_notice().set_if_changed(err);
                        }
                    }
                }
            });
            let st_ref: AgentClientState = st_live.clone();
            live_btns.push(view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_SIGNAL_BTN_REFRESH_TOPOLOGY).to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: move |_: &Event| {
                        let _: Result<(), String> = st_ref.query_signal_topology();
                    }
                }
            });
            if !invite_uri.is_empty() {
                let uri_copy: String = invite_uri.clone();
                live_btns.push(view! {
                    EuvButton {
                        label: t(cur_loc, I18N_KEY_PAIR_BTN_COPY_URI).to_string()
                        tokens: live_tok
                        outline()
                        small()
                        on_click: move |_: &Event| {
                            let _: bool = Context::current().copy_to_clipboard(uri_copy.as_str());
                        }
                    }
                });
            }
            let st_leave: AgentClientState = st_live.clone();
            live_btns.push(view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_SIGNAL_BTN_LEAVE).to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: move |_: &Event| {
                        st_leave.leave_signal_network();
                    }
                }
            });
            if self_role == SignalNodeRole::Hub {
                let st_close: AgentClientState = st_live.clone();
                live_btns.push(view! {
                    EuvButton {
                        label: t(cur_loc, I18N_KEY_SIGNAL_BTN_CLOSE_NETWORK).to_string()
                        tokens: live_tok
                        destructive()
                        small()
                        on_click: move |_: &Event| {
                            st_close.close_signal_network();
                        }
                    }
                });
            }
            let live_act_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            items.push(view! {
                row {
                    style: live_act_style
                    ..live_btns
                }
            });
            if let Some(matrix) = qr_opt {
                let qr_canvas_style: Style = style! {
                    Width::Size(Length::Number(SET_SIGNAL_QR_PX))
                    Height::Size(Length::Number(SET_SIGNAL_QR_PX))
                    Flex::Shrink(FlexFactor::None)
                };
                let paint_qr = move |bounds: Rect, dl: &mut DisplayList| {
                    draw_qr_matrix_canvas(&matrix, bounds, dl);
                };
                let qr_frame_style: Style = style! {
                    Width::Size(Length::FitContent)
                    Height::Size(Length::FitContent)
                    Space::Padding(Edges::all(SET_QR_FRAME_PAD_PX))
                    Paint::Background(SET_QR_QUIET_BG)
                    Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                    Paint::Radius(Length::Number(lg.get_radius_md()))
                    Flex::Shrink(FlexFactor::None)
                };
                let code_style: Style = style! {
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(18.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(lp.get_foreground())
                };
                let uri_style: Style = style! {
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(11.0))
                    Text::Color(lp.get_muted_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                };
                let qr_row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::Wrap(FlexWrap::Wrap)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_MD))
                    Flex::Shrink(FlexFactor::None)
                };
                let qr_meta_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Flex::Basis(Length::Number(SET_QR_INFO_MIN_W_PX))
                    Width::Min(Length::Number(0.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let uri_preview: String = invite_uri.chars().take(96).collect();
                items.push(view! {
                    row {
                        style: qr_row_style
                        column {
                            style: qr_frame_style
                            canvas {
                                style: qr_canvas_style
                                painter: paint_qr
                            }
                        }
                        column {
                            style: qr_meta_style
                            text {
                                style: code_style
                                { invite_code }
                            }
                            text {
                                style: uri_style
                                { uri_preview }
                            }
                        }
                    }
                });
            }
        }
        if let Some(topo) = topo_opt {
            let topo_hdr_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
            };
            items.push(view! {
                text {
                    style: topo_hdr_style
                    { t(cur_loc, I18N_KEY_SIGNAL_TOPOLOGY_TITLE) }
                }
            });
            let topo_draw: SignalTopologySnapshot = topo.clone();
            let self_draw: String = self_node_id.clone();
            let topo_canvas_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(SET_SIGNAL_TOPO_CANVAS_H_PX))
                Flex::Shrink(FlexFactor::None)
            };
            let paint_topo = move |bounds: Rect, dl: &mut DisplayList| {
                draw_signal_topology_canvas(&topo_draw, &self_draw, live_tok, bounds, dl);
            };
            items.push(view! {
                canvas {
                    style: topo_canvas_style
                    painter: paint_topo
                }
            });
            let members_hdr_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
            };
            items.push(view! {
                text {
                    style: members_hdr_style
                    { t(cur_loc, I18N_KEY_SIGNAL_MEMBERS_TITLE) }
                }
            });
            for node in topo.get_nodes().iter() {
                let nid: String = node.get_node_id().clone();
                let is_self_row: bool = nid.as_str() == self_node_id.as_str();
                let title_str: String = format!(
                    "{} ({})",
                    node.get_metadata().get_device_name(),
                    node.get_role().as_str()
                );
                let role_badge: NodeId = view! {
                    EuvBadge {
                        label: if node.get_online() {
                            t(cur_loc, I18N_KEY_SIGNAL_STATUS_CONNECTED).to_string()
                        } else {
                            t(cur_loc, I18N_KEY_SIGNAL_STATUS_DISCONNECTED).to_string()
                        }
                        tone: if node.get_online() {
                            EuvTone::Success
                        } else {
                            EuvTone::Neutral
                        }
                        tokens: live_tok
                    }
                };
                let mut row_ctrls: Vec<NodeId> = vec![role_badge];
                if self_role == SignalNodeRole::Hub && !is_self_row {
                    let st_kick: AgentClientState = st_live.clone();
                    let kick_id: String = nid.clone();
                    row_ctrls.push(view! {
                        EuvButton {
                            label: t(cur_loc, I18N_KEY_SIGNAL_BTN_KICK).to_string()
                            tokens: live_tok
                            outline()
                            small()
                            on_click: move |_: &Event| {
                                let _: Result<(), String> = st_kick.kick_signal_node(&kick_id);
                            }
                        }
                    });
                }
                let ctrl_row_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Flex::Shrink(FlexFactor::None)
                };
                let ctrl_node: NodeId = view! {
                    row {
                        style: ctrl_row_style
                        ..row_ctrls
                    }
                };
                let row_no_shrink: Style = settings_no_shrink_style();
                items.push(view! {
                    EuvSettingRow {
                        title: title_str
                        description: nid
                        control: ctrl_node
                        divider: true
                        tokens: live_tok
                        style: row_no_shrink
                    }
                });
            }
            let target_in: NodeId = view! {
                EuvInput {
                    value: relay_target_sig
                    placeholder: t(cur_loc, I18N_KEY_SIGNAL_FIELD_RELAY_TARGET).to_string()
                    tokens: live_tok
                }
            };
            let target_field: NodeId = view! {
                EuvField {
                    label: t(cur_loc, I18N_KEY_SIGNAL_FIELD_RELAY_TARGET).to_string()
                    error: String::new()
                    control: target_in
                    tokens: live_tok
                }
            };
            let msg_in: NodeId = view! {
                EuvInput {
                    value: relay_msg_sig
                    placeholder: t(cur_loc, I18N_KEY_SIGNAL_FIELD_RELAY_MSG).to_string()
                    tokens: live_tok
                }
            };
            let msg_field: NodeId = view! {
                EuvField {
                    label: t(cur_loc, I18N_KEY_SIGNAL_FIELD_RELAY_MSG).to_string()
                    error: String::new()
                    control: msg_in
                    tokens: live_tok
                }
            };
            let st_send: AgentClientState = st_live.clone();
            let send_btn: NodeId = view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_SIGNAL_BTN_SEND_RELAY).to_string()
                    tokens: live_tok
                    small()
                    on_click: move |_: &Event| {
                        let target_raw: String =
                        st_send.get_signal_relay_target_input().get_untracked();
                        let msg_raw: String = st_send.get_signal_relay_input().get_untracked();
                        let target_opt: Option<String> = if target_raw.trim().is_empty() {
                            None
                        } else {
                            Some(target_raw.trim().to_string())
                        };
                        let scope: SignalRouteScope = if target_opt.is_some() {
                            SignalRouteScope::Unicast
                        } else {
                            SignalRouteScope::Broadcast
                        };
                        match st_send.send_signal_relay(scope, target_opt, None, &msg_raw) {
                            Ok(()) => {
                                let _: bool = st_send
                                .get_signal_relay_input()
                                .set_if_changed(String::new());
                            }
                            Err(err) => {
                                let _: bool =
                                st_send.get_signal_status_notice().set_if_changed(err);
                            }
                        }
                    }
                }
            };
            items.push(target_field);
            items.push(msg_field);
            items.push(send_btn);
        } else {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            items.push(view! {
                text {
                    style: empty_style
                    { t(cur_loc, I18N_KEY_SIGNAL_TOPOLOGY_EMPTY) }
                }
            });
        }
        if !relay_entries.is_empty() {
            let log_hdr_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
            };
            items.push(view! {
                text {
                    style: log_hdr_style
                    { t(cur_loc, I18N_KEY_SIGNAL_RELAY_LOG_TITLE) }
                }
            });
            let skip_cnt: usize = relay_entries
                .len()
                .saturating_sub(SET_SIGNAL_RELAY_PREVIEW_LIMIT);
            for item in relay_entries.iter().skip(skip_cnt) {
                let row_style: Style = style! {
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(11.5))
                    Text::Color(lp.get_muted_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                };
                let line: String = format!("[{}] {}", item.get_from_node_id(), item.get_summary());
                items.push(view! {
                    text {
                        style: row_style
                        { line }
                    }
                });
            }
        }
        if !saved_list.is_empty() {
            let saved_hdr_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
            };
            items.push(view! {
                text {
                    style: saved_hdr_style
                    { t(cur_loc, I18N_KEY_SIGNAL_SAVED_TITLE) }
                }
            });
            for prof in saved_list.into_iter() {
                let net_id: String = prof.get_network_id().clone();
                let title_str: String = format!(
                    "{} ({})",
                    prof.get_network_name(),
                    prof.get_topology_mode().as_str()
                );
                let desc_str: String =
                    format!("{} · {}", prof.get_server_url(), prof.get_role().as_str());
                let st_reconn: AgentClientState = st_live.clone();
                let reconn_id: String = net_id.clone();
                let reconn_btn: NodeId = view! {
                    EuvButton {
                        label: t(cur_loc, I18N_KEY_SIGNAL_BTN_RECONNECT).to_string()
                        tokens: live_tok
                        outline()
                        small()
                        on_click: move |_: &Event| {
                            if let Err(err) = st_reconn.reconnect_saved_signal_network(&reconn_id) {
                                let _: bool =
                                st_reconn.get_signal_status_notice().set_if_changed(err);
                            }
                        }
                    }
                };
                let st_rm_sig: AgentClientState = st_live.clone();
                let rm_sig_id: String = net_id;
                let rm_sig_btn: NodeId = view! {
                    EuvButton {
                        label: t(cur_loc, I18N_KEY_PLUGINS_BTN_REMOVE).to_string()
                        tokens: live_tok
                        outline()
                        small()
                        on_click: move |_: &Event| {
                            let _: bool = st_rm_sig.remove_saved_signal_network(&rm_sig_id);
                        }
                    }
                };
                let saved_actions_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Flex::Shrink(FlexFactor::None)
                };
                let saved_actions_row: NodeId = view! {
                    row {
                        style: saved_actions_style
                        { reconn_btn }
                        { rm_sig_btn }
                    }
                };
                let row_no_shrink: Style = settings_no_shrink_style();
                items.push(view! {
                    EuvSettingRow {
                        title: title_str
                        description: desc_str
                        control: saved_actions_row
                        divider: true
                        tokens: live_tok
                        style: row_no_shrink
                    }
                });
            }
        }
        items
    };
    let live_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let live_host: NodeId = view! {
        column {
            style: live_host_style
            bind_children: build_live_signal_body
        }
    };
    let sec_no_shrink: Style = settings_no_shrink_style();
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SIGNAL_SEC_TITLE).to_string()
            subtitle: t(loc, I18N_KEY_SIGNAL_SEC_SUB)
            tokens: tokens
            style: sec_no_shrink
            row {
                style: pair_row_style
                column {
                    style: pair_cell_style
                    { srv_field }
                }
                column {
                    style: pair_cell_style
                    { name_field }
                }
            }
            { mode_field }
            { role_field }
            { join_field }
            row {
                style: action_row_style
                { create_btn }
                { join_btn }
                { scan_btn }
            }
            { live_host }
        }
    }
}

/// Mounts a single Settings category navigation item used in both the desktop left rail and the compact mobile pill bar.
///
/// # Arguments
///
/// - `&'static str` - Visible localized category title.
/// - `&'static str` - Canonical accessibility label.
/// - `bool` - `true` when this category is currently active.
/// - `bool` - `true` when rendered inside the vertical desktop left rail (`100%` width), `false` for horizontal mobile tabs.
/// - `bool` - `true` when compact mobile touch height should be applied.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click callback activating this category.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive category navigation button node handle.
#[must_use]
fn mount_settings_category_btn<F>(
    label: &'static str,
    a11y_label: &'static str,
    is_active: bool,
    is_rail: bool,
    is_compact: bool,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let surf: SurfaceColors =
        pal.interaction_colors(InteractionRole::NavItem, is_active, false, false);
    let hover_surf: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let height_px: f32 = if is_compact {
        SET_NAV_PILL_MOBILE_H_PX
    } else {
        SET_NAV_PILL_H_PX
    };
    let weight: FontWeight = if is_active {
        FontWeight::SemiBold
    } else {
        FontWeight::Medium
    };
    if is_rail {
        let bg_col: Color = if is_active {
            surf.get_bg()
        } else {
            COLOR_TRANSPARENT
        };
        let fg_col: Color = surf.get_fg();
        let border_col: Color = if is_active {
            pal.get_primary()
        } else {
            COLOR_TRANSPARENT
        };
        let border_w: f32 = if is_active {
            geo.get_border_width()
        } else {
            0.0
        };
        let lbl_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(weight)
            Text::Color(fg_col)
            Text::Overflow(TextOverflow::Ellipsis)
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
        };
        let btn_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(height_px))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Start)
            Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
            Paint::Background(bg_col)
            Paint::Border(Border::new(border_w, border_col))
            Paint::Radius(Length::Number(geo.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let hover_paint: PaintStyle = style! {
            Paint::Background(if is_active { bg_col } else { hover_surf.get_bg() })
            Paint::Border(Border::new(border_w, border_col))
            Paint::Radius(Length::Number(geo.get_radius_md()))
        }
        .get_paint();
        let node: NodeId = view! {
            row {
                style: btn_style
                role: A11yRole::Tab
                a11y_label: a11y_label.to_string()
                on_click: on_click
                text {
                    style: lbl_style
                    { label }
                }
            }
        };
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(node) {
                    let _: &mut SceneNode = n.set_hover_style(Some(hover_paint));
                    let _: &mut InteractionState = n.get_mut_interaction().set_focusable(true);
                }
            },
            (),
        );
        return node;
    }
    let fg_col: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_muted_foreground()
    };
    let indicator_col: Color = if is_active {
        pal.get_primary()
    } else {
        COLOR_TRANSPARENT
    };
    let lbl_style: Style = style! {
        Width::Max(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(weight)
        Text::Color(fg_col)
        Text::Overflow(TextOverflow::Ellipsis)
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let lbl_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 6.0, 0.0, 6.0))
        Flex::Grow(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let indicator_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(SET_TAB_INDICATOR_H_PX))
        Paint::Background(indicator_col)
        Paint::Radius(Length::Number(1.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let tab_min_w: f32 = if is_compact { 72.0 } else { 0.0 };
    let tab_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(tab_min_w))
        Height::Size(Length::Number(height_px))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Layout::Overflow(Overflow::Hidden)
        Paint::Background(COLOR_TRANSPARENT)
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_surf.get_bg())
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let tab_node: NodeId = view! {
        column {
            style: tab_style
            role: A11yRole::Tab
            a11y_label: a11y_label.to_string()
            on_click: on_click
            row {
                style: lbl_row_style
                text {
                    style: lbl_style
                    { label }
                }
            }
            view {
                style: indicator_style
            }
        }
    };
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(n) = tree.get_node_mut(tab_node) {
                let _: &mut SceneNode = n.set_hover_style(Some(hover_paint));
                let _: &mut InteractionState = n.get_mut_interaction().set_focusable(true);
            }
        },
        (),
    );
    tab_node
}

/// Mounts the unified 5-category Settings studio (`General`, `Models`, `Voice & Audio`, `Agent & Safety`, `Extensions & Sync`) backed by `ClientConfigBundle`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted tabbed settings studio body handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_settings_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        SettingsModalBody {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the settings and peer interop modal body backing [`SettingsModalBody`].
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
pub(crate) fn render_settings_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let init_pref: ThemeModePreference = state.get_theme().get_mode_preference().get_untracked();
    let active_tab: Signal<usize> = state.get_settings_active_tab();
    let mode_pref_sig: Signal<ThemeModePreference> = Signal::new(init_pref);
    let output_level_idx: Signal<usize> = Signal::new(init_prefs.get_output_level().to_index());
    let persona_draft: Signal<String> = Signal::new(init_prefs.get_custom_system_persona().clone());
    let auto_compact_checked: Signal<bool> = Signal::new(init_prefs.get_auto_compact_enabled());
    let compact_threshold_draft: Signal<String> =
        Signal::new(init_prefs.get_auto_compact_threshold_pct().to_string());
    let compact_keep_ratio_draft: Signal<String> =
        Signal::new(init_prefs.get_auto_compact_keep_ratio_pct().to_string());
    let max_tool_calls_draft: Signal<String> =
        Signal::new(init_prefs.get_max_tool_calls().to_string());
    let max_subagents_draft: Signal<String> =
        Signal::new(init_prefs.get_max_subagents().to_string());
    let last_synced_th: Rc<Cell<u8>> =
        Rc::new(Cell::new(init_prefs.get_auto_compact_threshold_pct()));
    let last_synced_kr: Rc<Cell<u8>> =
        Rc::new(Cell::new(init_prefs.get_auto_compact_keep_ratio_pct()));
    let last_synced_tc: Rc<Cell<usize>> = Rc::new(Cell::new(init_prefs.get_max_tool_calls()));
    let last_synced_sub: Rc<Cell<usize>> = Rc::new(Cell::new(init_prefs.get_max_subagents()));
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let theme_pref_sig: Signal<ThemeModePreference> = state.get_theme().get_mode_preference();
    let sys_dark_sig: Signal<bool> = Context::current().get_system_prefers_dark();
    let vp_size_sig: Signal<Size> = Context::current().get_viewport_size();
    let vp_mode_memo: Memo<WorkspaceViewportMode> =
        Memo::new(move || AgentClientState::classify_viewport(vp_size_sig.get().get_width()));
    let narrow_mobile_memo: Memo<bool> = Memo::new(move || {
        let w: f32 = vp_size_sig.get().get_width();
        AgentClientState::classify_viewport(w) == WorkspaceViewportMode::Mobile && w < 360.0
    });
    let st_dark: AgentClientState = state.clone();
    let st_output_level: AgentClientState = state.clone();
    let st_persona: AgentClientState = state.clone();
    let st_compact_en: AgentClientState = state.clone();
    let st_compact_th: AgentClientState = state.clone();
    let st_compact_kr: AgentClientState = state.clone();
    let st_max_tools: AgentClientState = state.clone();
    let st_max_sub: AgentClientState = state.clone();
    let sync_th_read: Rc<Cell<u8>> = Rc::clone(&last_synced_th);
    let sync_kr_read: Rc<Cell<u8>> = Rc::clone(&last_synced_kr);
    let sync_tc_read: Rc<Cell<usize>> = Rc::clone(&last_synced_tc);
    let sync_sub_read: Rc<Cell<usize>> = Rc::clone(&last_synced_sub);
    let sync_th_write: Rc<Cell<u8>> = Rc::clone(&last_synced_th);
    let sync_kr_write: Rc<Cell<u8>> = Rc::clone(&last_synced_kr);
    let sync_tc_write: Rc<Cell<usize>> = Rc::clone(&last_synced_tc);
    let sync_sub_write: Rc<Cell<usize>> = Rc::clone(&last_synced_sub);
    let (settings_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let prefs: UserPreferences = prefs_sig.get();
            let _: bool = output_level_idx.set_if_changed(prefs.get_output_level().to_index());
            let _: bool = persona_draft.set_if_changed(prefs.get_custom_system_persona().clone());
            let _: bool = auto_compact_checked.set_if_changed(prefs.get_auto_compact_enabled());
            let next_th: u8 = prefs.get_auto_compact_threshold_pct();
            if sync_th_read.replace(next_th) != next_th {
                let cur_th: String = compact_threshold_draft.get_untracked();
                if cur_th.trim().parse::<u8>().ok() != Some(next_th) {
                    let _: bool = compact_threshold_draft.set_if_changed(next_th.to_string());
                }
            }
            let next_kr: u8 = prefs.get_auto_compact_keep_ratio_pct();
            if sync_kr_read.replace(next_kr) != next_kr {
                let cur_kr: String = compact_keep_ratio_draft.get_untracked();
                if cur_kr.trim().parse::<u8>().ok() != Some(next_kr) {
                    let _: bool = compact_keep_ratio_draft.set_if_changed(next_kr.to_string());
                }
            }
            let next_tc: usize = prefs.get_max_tool_calls();
            if sync_tc_read.replace(next_tc) != next_tc {
                let cur_tc: String = max_tool_calls_draft.get_untracked();
                if cur_tc.trim().parse::<usize>().ok() != Some(next_tc) {
                    let _: bool = max_tool_calls_draft.set_if_changed(next_tc.to_string());
                }
            }
            let next_sub: usize = prefs.get_max_subagents();
            if sync_sub_read.replace(next_sub) != next_sub {
                let cur_sub: String = max_subagents_draft.get_untracked();
                if cur_sub.trim().parse::<usize>().ok() != Some(next_sub) {
                    let _: bool = max_subagents_draft.set_if_changed(next_sub.to_string());
                }
            }
        });
        let sync_pref_fx = move || {
            let cur_pref: ThemeModePreference = theme_pref_sig.get();
            let _: bool = mode_pref_sig.set_if_changed(cur_pref);
        };
        let _: Effect = Effect::new(sync_pref_fx);
        let apply_pref_fx = move || {
            let want_pref: ThemeModePreference = mode_pref_sig.get();
            let cur_pref: ThemeModePreference =
                st_dark.get_theme().get_mode_preference().get_untracked();
            if want_pref != cur_pref {
                st_dark.set_theme_mode_preference(want_pref, sys_dark_sig.get_untracked());
            }
        };
        let _: Effect = Effect::new(apply_pref_fx);
        let _: Effect = Effect::new(move || {
            let desired: ChatOutputLevel = ChatOutputLevel::from_index(output_level_idx.get());
            let mut next: UserPreferences = st_output_level.get_user_preferences().get_untracked();
            if next.get_output_level() != desired {
                let _: &mut UserPreferences = next.set_output_level(desired);
                st_output_level.update_preferences(next);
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
            let raw: String = compact_threshold_draft.get();
            let Ok(parsed) = raw.trim().parse::<u8>() else {
                return;
            };
            if !(MIN_AUTO_COMPACT_THRESHOLD_PCT..=MAX_AUTO_COMPACT_THRESHOLD_PCT).contains(&parsed)
            {
                return;
            }
            let mut next: UserPreferences = st_compact_th.get_user_preferences().get_untracked();
            if next.get_auto_compact_threshold_pct() != parsed {
                sync_th_write.set(parsed);
                let _: &mut UserPreferences = next.set_auto_compact_threshold_pct(parsed);
                st_compact_th.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let raw: String = compact_keep_ratio_draft.get();
            let Ok(parsed) = raw.trim().parse::<u8>() else {
                return;
            };
            if !(MIN_AUTO_COMPACT_KEEP_RATIO_PCT..=MAX_AUTO_COMPACT_KEEP_RATIO_PCT)
                .contains(&parsed)
            {
                return;
            }
            let mut next: UserPreferences = st_compact_kr.get_user_preferences().get_untracked();
            if next.get_auto_compact_keep_ratio_pct() != parsed {
                sync_kr_write.set(parsed);
                let _: &mut UserPreferences = next.set_auto_compact_keep_ratio_pct(parsed);
                st_compact_kr.update_preferences(next);
            }
        });
        let _: Effect = Effect::new(move || {
            let raw: String = max_tool_calls_draft.get();
            let Ok(parsed) = raw.trim().parse::<usize>() else {
                return;
            };
            if !(MIN_MAX_TOOL_CALLS..=MAX_MAX_TOOL_CALLS).contains(&parsed) {
                return;
            }
            let mut next: UserPreferences = st_max_tools.get_user_preferences().get_untracked();
            if next.get_max_tool_calls() != parsed {
                sync_tc_write.set(parsed);
                let _: &mut UserPreferences = next.set_max_tool_calls(parsed);
                st_max_tools.update_preferences(next);
            }
        });
        Effect::new(move || {
            let raw: String = max_subagents_draft.get();
            let Ok(parsed) = raw.trim().parse::<usize>() else {
                return;
            };
            if !(MIN_MAX_SUBAGENTS..=MAX_MAX_SUBAGENTS).contains(&parsed) {
                return;
            }
            let cur_sub: usize = st_max_sub
                .get_user_preferences()
                .get_untracked()
                .get_max_subagents();
            if cur_sub != parsed {
                sync_sub_write.set(parsed);
                st_max_sub.set_max_subagents(parsed);
            }
        })
    });
    let st_layout: AgentClientState = state.clone();
    let build_responsive_layout = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_vp: WorkspaceViewportMode = vp_mode_memo.get();
        let is_desktop: bool = cur_vp == WorkspaceViewportMode::Desktop;
        let is_narrow_mobile: bool = narrow_mobile_memo.get();
        let is_compact: bool = is_narrow_mobile;
        let st_tabs: AgentClientState = st_layout.clone();
        let mount_keep_alive_tab_host = move |scroll_style: Style| -> NodeId {
            let host_scroll: NodeId = view! {
                scroll {
                    style: scroll_style
                }
            };
            let tab_slots: Rc<RefCell<[Option<NodeId>; 3]>> =
                Rc::new(RefCell::new([None, None, None]));
            let prev_tab: Cell<Option<usize>> = Cell::new(None);
            let tab_loc_sig: Signal<AppLocale> = st_tabs.get_active_locale();
            let last_tab_loc: Cell<AppLocale> = Cell::new(tab_loc_sig.get_untracked());
            let ctx_tabs: Context = Context::current();
            let ctx_tabs_eff: Context = ctx_tabs.clone();
            let scene_tabs: SceneHandle = ctx_tabs.get_scene().clone();
            let st_eff: AgentClientState = st_tabs.clone();
            let (tab_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let tab: usize = active_tab.get().min(2);
                    let cur_loc: AppLocale = tab_loc_sig.get();
                    if last_tab_loc.replace(cur_loc) != cur_loc {
                        let stale_tabs: [Option<NodeId>; 3] = tab_slots
                            .try_borrow_mut()
                            .map(|mut arr: RefMut<'_, [Option<NodeId>; 3]>| {
                                let prev: [Option<NodeId>; 3] = *arr;
                                *arr = [None, None, None];
                                prev
                            })
                            .unwrap_or([None, None, None]);
                        for old_nid in stale_tabs.into_iter().flatten() {
                            scene_tabs.remove_and_dispose_child(host_scroll, old_nid);
                        }
                    }
                    let prev_opt: Option<usize> = prev_tab.replace(Some(tab));
                    let switched: bool = prev_opt.is_some_and(|p: usize| p != tab);
                    let existing_opt: Option<NodeId> = tab_slots
                        .try_borrow()
                        .ok()
                        .and_then(|arr: Ref<'_, [Option<NodeId>; 3]>| arr[tab])
                        .filter(|nid: &NodeId| {
                            scene_tabs
                                .with_read(|tree: &SceneTree| tree.get_node(*nid).is_some(), false)
                        });
                    let mut mounted_new: bool = false;
                    let target_wrapper: NodeId = if let Some(existing) = existing_opt {
                        existing
                    } else {
                        mounted_new = true;
                        let (child_scope, wrapper): (Scope, NodeId) =
                            ReactiveRuntime::untracked(|| {
                                Scope::run(|_: Scope| {
                                    Context::with(ctx_tabs_eff.clone(), || {
                                        let content: NodeId = match tab {
                                            1 => mount_models_modal_body(&st_eff, cur_tok),
                                            2 => mount_agent_safety_tab(
                                                &st_eff,
                                                cur_tok,
                                                persona_draft,
                                                auto_compact_checked,
                                                [
                                                    compact_threshold_draft,
                                                    compact_keep_ratio_draft,
                                                    max_tool_calls_draft,
                                                    max_subagents_draft,
                                                ],
                                            ),
                                            _ => mount_general_tab(
                                                &st_eff,
                                                cur_tok,
                                                mode_pref_sig,
                                                output_level_idx,
                                            ),
                                        };
                                        let wrap_style: Style = style! {
                                            Width::Size(Length::Percent(100.0))
                                            Flex::Direction(FlexDirection::Column)
                                            Flex::Shrink(FlexFactor::None)
                                        };
                                        view! {
                                            column {
                                                style: wrap_style
                                                { content }
                                            }
                                        }
                                    })
                                })
                            });
                        scene_tabs.with_write(
                            |tree: &mut SceneTree| {
                                tree.attach_scope(wrapper, child_scope);
                                tree.append_child(host_scroll, wrapper);
                                let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(host_scroll, dirty_sub | DIRTY_PAINT);
                            },
                            (),
                        );
                        if let Ok(mut arr) = tab_slots.try_borrow_mut() {
                            arr[tab] = Some(wrapper);
                        }
                        wrapper
                    };
                    let snapshot_slots: [Option<NodeId>; 3] = tab_slots
                        .try_borrow()
                        .map(|arr: Ref<'_, [Option<NodeId>; 3]>| *arr)
                        .unwrap_or([None, None, None]);
                    let play_anim: bool =
                        switched && st_eff.get_settings_modal_open().get_untracked();
                    let reduced_tab: bool = st_eff.get_reduced_motion().get_untracked();
                    scene_tabs.with_write(
                        |tree: &mut SceneTree| {
                            let mut disp_changed: bool = mounted_new;
                            for (idx, slot_opt) in snapshot_slots.iter().enumerate() {
                                if let Some(nid) = *slot_opt
                                    && let Some(node) = tree.get_node_mut(nid)
                                {
                                    let want: Display = if idx == tab {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    };
                                    if node.get_style().get_layout().get_display() != want {
                                        let _: &mut LayoutStyle =
                                            node.get_mut_style().get_mut_layout().set_display(want);
                                        let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                        tree.mark_dirty(nid, dirty_sub | DIRTY_PAINT);
                                        disp_changed = true;
                                    }
                                }
                            }
                            if disp_changed {
                                let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(host_scroll, dirty_sub | DIRTY_PAINT);
                            }
                            if play_anim {
                                animate_tab_content_enter(tree, target_wrapper, reduced_tab);
                            }
                        },
                        (),
                    );
                })
            });
            ctx_tabs.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(host_scroll, tab_scope);
                },
                (),
            );
            host_scroll
        };
        let nav_loc_sig: Signal<AppLocale> = st_layout.get_active_locale();
        let build_category_nav = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let cur_loc: AppLocale = nav_loc_sig.get();
            let current_idx: usize = active_tab.get();
            let categories: [&'static str; 3] = [
                t(cur_loc, I18N_KEY_SETTINGS_TAB_GENERAL),
                t(cur_loc, I18N_KEY_SETTINGS_TAB_MODELS),
                t(cur_loc, I18N_KEY_SETTINGS_TAB_AGENT),
            ];
            let mut btns: Vec<NodeId> = Vec::with_capacity(categories.len());
            for (idx, lbl) in categories.iter().copied().enumerate() {
                let on_pick = move |_: &Event| {
                    let _: bool = active_tab.set_if_changed(idx);
                };
                btns.push(mount_settings_category_btn(
                    lbl,
                    lbl,
                    current_idx == idx,
                    is_desktop,
                    is_compact,
                    live_tok,
                    on_pick,
                ));
            }
            btns
        };
        if is_desktop {
            let rail_scroll_style: Style = style! {
                Width::Size(Length::Number(SET_RAIL_WIDTH_PX))
                Height::Max(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(4.0))
                Space::Padding(Edges::new(
                    SPACE_XS,
                    DESKTOP_SCROLLBAR_GUTTER_PX,
                    SPACE_XS,
                    SPACE_XS,
                ))
                Paint::Background(cur_tok.get_palette().get_secondary())
                Paint::Border(Border::new(
                    cur_tok.get_geometry().get_border_width(),
                    cur_tok.get_palette().get_border(),
                ))
                Paint::Radius(Length::Number(cur_tok.get_geometry().get_radius_md()))
                Layout::Overflow(Overflow::Scroll)
                Interact::StopScroll(Toggle::On)
            };
            let right_scroll_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Width::Min(Length::Number(0.0))
                Height::Size(Length::Percent(100.0))
                Height::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Space::Padding(Edges::new(0.0, DESKTOP_SCROLLBAR_GUTTER_PX, SPACE_SM, 0.0))
                Layout::Overflow(Overflow::Scroll)
                Interact::StopScroll(Toggle::On)
            };
            let split_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Height::Min(Length::Number(0.0))
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(SPACE_MD))
                Layout::Overflow(Overflow::Hidden)
            };
            let desktop_content_scroll: NodeId = mount_keep_alive_tab_host(right_scroll_style);
            return vec![view! {
                row {
                    style: split_row_style
                    scroll {
                        style: rail_scroll_style
                        bind_children: build_category_nav
                    }
                    { desktop_content_scroll }
                }
            }];
        }
        let mobile_tab_bar_style: Style = if is_narrow_mobile {
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(SET_NAV_PILL_MOBILE_H_PX + 2.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(4.0))
                Layout::Overflow(Overflow::Scroll)
                Interact::StopScroll(Toggle::On)
                Flex::Shrink(FlexFactor::None)
            }
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(SET_NAV_PILL_MOBILE_H_PX + 2.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(4.0))
                Layout::Overflow(Overflow::Hidden)
                Flex::Shrink(FlexFactor::None)
            }
        };
        let tab_divider_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Paint::Background(cur_tok.get_palette().get_border())
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let tab_header_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
        };
        let mob_scroll_right_gutter: f32 = if st_layout.active_device_platform().is_mobile() {
            0.0
        } else {
            DESKTOP_SCROLLBAR_GUTTER_PX
        };
        let mobile_content_scroll_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::new(0.0, mob_scroll_right_gutter, SPACE_SM, 0.0))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopScroll(Toggle::On)
        };
        let mobile_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
        };
        let mobile_tab_loc: AppLocale = st_layout.active_locale_untracked();
        let tab_bar_node: NodeId = if is_narrow_mobile {
            view! {
                scroll {
                    style: mobile_tab_bar_style
                    role: A11yRole::TabList
                    a11y_label: t(mobile_tab_loc, I18N_KEY_SETTINGS_A11Y_TAB_BAR).to_string()
                    bind_children: build_category_nav
                }
            }
        } else {
            view! {
                row {
                    style: mobile_tab_bar_style
                    role: A11yRole::TabList
                    a11y_label: t(mobile_tab_loc, I18N_KEY_SETTINGS_A11Y_TAB_BAR).to_string()
                    bind_children: build_category_nav
                }
            }
        };
        let mobile_content_scroll: NodeId = mount_keep_alive_tab_host(mobile_content_scroll_style);
        vec![view! {
            column {
                style: mobile_col_style
                column {
                    style: tab_header_col_style
                    { tab_bar_node }
                    view {
                        style: tab_divider_style
                    }
                }
                { mobile_content_scroll }
            }
        }]
    };
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let body_node: NodeId = view! {
        column {
            style: body_style
            bind_children: build_responsive_layout
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(body_node, settings_scope);
        },
        (),
    );
    body_node
}
