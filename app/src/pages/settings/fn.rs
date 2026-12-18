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
    let no_shrink_style: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
            a11y_label: SET_WS_SWITCH_A11Y.to_string()
            { path_host }
            { switch_btn }
        }
    };
    let loc: AppLocale = state.active_locale_untracked();
    let no_shrink_style: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
        Width::Min(Length::Number(104.0))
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
    let label_str: String = settings_scheme_label(scheme).to_string();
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
    let no_shrink_style: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
            SET_MODE_SYSTEM_A11Y,
            cur_pref == ThemeModePreference::System,
            cur_tok,
            on_sys,
        );
        let on_light = move |_: &Event| {
            let _: bool = mode_pref_sig.set_if_changed(ThemeModePreference::Light);
        };
        let light_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Sun,
            SET_MODE_LIGHT_A11Y,
            cur_pref == ThemeModePreference::Light,
            cur_tok,
            on_light,
        );
        let on_dark = move |_: &Event| {
            let _: bool = mode_pref_sig.set_if_changed(ThemeModePreference::Dark);
        };
        let dark_btn: NodeId = mount_settings_icon_toggle_btn(
            AppIconGlyph::Moon,
            SET_MODE_DARK_A11Y,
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
    let no_shrink_style: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
        SET_BTN_RESET_DEFAULTS,
        SET_ICON_BTN_PX,
        tokens,
        on_reset,
    );
    let reset_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
    let mode_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
        }
    }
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
            placeholder: SET_NEW_SESSION_WS_PLACEHOLDER.to_string()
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
            placeholder: SET_NEW_SESSION_MODEL_PLACEHOLDER.to_string()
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
                SET_PERM_OPT_ASK.to_string(),
                SET_PERM_OPT_PLAN.to_string(),
                SET_PERM_OPT_YOLO.to_string(),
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
    let no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SETTINGS_SEC_NEW_SESSION).to_string()
            subtitle: t(loc, I18N_KEY_SETTINGS_NEW_SESSION_SUB)
            tokens: tokens
            style: no_shrink
            { ws_field }
            { model_field }
            { perm_field }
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
    let output_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
/// - `[Signal<String>; 4]` - `[compact_threshold_draft, compact_keep_draft, compact_keep_ratio_draft, max_subagents_draft]` numeric input signals.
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
        compact_keep_draft,
        compact_keep_ratio_draft,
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
        let label: String = t(loc, I18N_KEY_SETTINGS_COMPACT_SUMMARY)
            .replace("{pct}", &pct.to_string())
            .replace("{thresh}", &thresh.to_string())
            .replace("{window}", &win_str);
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
    let keep_field: NodeId = mount_numeric_setting_field(
        t(loc, I18N_KEY_SETTINGS_FIELD_KEEP_TURNS),
        compact_keep_draft,
        SET_FIELD_COMPACT_KEEP_PLACEHOLDER,
        tokens,
    );
    let keep_ratio_field: NodeId = mount_numeric_setting_field(
        t(loc, I18N_KEY_SETTINGS_FIELD_KEEP_RATIO),
        compact_keep_ratio_draft,
        SET_FIELD_COMPACT_KEEP_RATIO_PLACEHOLDER,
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
        Width::Min(Length::Number(SET_AGENT_NUM_FIELD_MIN_PX))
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
                { keep_field }
            }
            column {
                style: num_cell_style
                { keep_ratio_field }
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
        SET_BTN_COMPACT_NOW,
        SET_ICON_BTN_PX,
        tokens,
        on_compact_now,
    );
    let compact_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let compact_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_COMPACT).to_string()
            trailing_actions: vec![compact_now_btn]
            tokens: tokens
            style: compact_no_shrink
            { ctx_status_host }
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
            placeholder: SET_FIELD_PERSONA_PLACEHOLDER.to_string()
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
            (
                t(loc, I18N_KEY_SETTINGS_PERSONA_ACTIVE_CHARS)
                    .replace("{count}", &trimmed_len.to_string()),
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
        SET_BTN_CLEAR_PERSONA,
        SET_ICON_BTN_PX,
        tokens,
        on_clear,
    );
    let persona_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let persona_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_SET_SEC_PERSONA).to_string()
            trailing_actions: vec![clear_btn]
            tokens: tokens
            style: persona_no_shrink
            { status_host }
            { persona_field }
        }
    };
    let roles_section: NodeId = mount_subagent_roles_section(state, tokens);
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
        }
    }
}

/// Mounts the Sub-Agent Role Profiles configuration section inside Settings -> Agent & Safety, enabling creation, editing, toggling, and deletion of multi-role identities callable as sub-agents.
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
    let profiles_sig: Signal<SubAgentConfigStore> =
        Signal::new(state.subagent_scheduler().config_store_snapshot());
    let role_name: Signal<String> = Signal::new(String::new());
    let role_identity: Signal<String> = Signal::new(String::new());
    let role_model: Signal<String> = Signal::new(String::new());
    let role_prompt: Signal<String> = Signal::new(String::new());
    let role_readonly: Signal<bool> = Signal::new(false);
    let mount_tpl: &dyn Fn(&'static str, &'static str) -> NodeId =
        &|label: &'static str, kind: &'static str| -> NodeId {
            let st_tpl: AgentClientState = state.clone();
            let on_tpl = move |_: &Event| {
                let tpl: SubAgentProfile = SwarmSession::starter_subagent_template(kind);
                let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
                next.upsert_profile(tpl.clone());
                let clean: SubAgentConfigStore = next.sanitized();
                st_tpl.subagent_scheduler().define_dynamic_profile(tpl);
                st_tpl.save_subagent_config_store(clean.clone());
                let _: bool = profiles_sig.set(clean);
            };
            view! {
                EuvButton {
                    label: label.to_string()
                    tokens: tokens
                    outline()
                    small()
                    fill(true)
                    on_click: on_tpl
                }
            }
        };
    let tpl_grid: NodeId = view! {
        EuvResponsiveGrid {
            tokens: tokens
            cols_compact: 2
            cols_medium: 4
            cols_expanded: 4
            gap: SPACE_XS
            children: vec![
                mount_tpl(SWARM_BTN_TPL_RESEARCHER, SUBAGENT_TEMPLATE_RESEARCHER),
                mount_tpl(SWARM_BTN_TPL_CODER, SUBAGENT_TEMPLATE_CODER),
                mount_tpl(SWARM_BTN_TPL_REVIEWER, SUBAGENT_TEMPLATE_REVIEWER),
                mount_tpl(SWARM_BTN_TPL_VERIFIER, SUBAGENT_TEMPLATE_VERIFIER),
            ]
        }
    };
    let st_list: AgentClientState = state.clone();
    let build_role_cards = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let lg: ThemeGeometry = cur_tok.get_geometry();
        let cur_loc: AppLocale = st_list.active_locale_untracked();
        let store: SubAgentConfigStore = profiles_sig.get();
        if store.get_profiles().is_empty() {
            let empty_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            return vec![view! {
                text {
                    style: empty_style
                    { t(cur_loc, I18N_KEY_SETTINGS_ROLES_EMPTY) }
                }
            }];
        }
        let mut cards: Vec<NodeId> = Vec::with_capacity(store.get_profiles().len());
        for prof in store.get_profiles().iter() {
            let name_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
            };
            let desc_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let role_badge: NodeId = view! {
                EuvBadge {
                    label: prof.get_role().clone()
                    tone: EuvTone::Primary
                    tokens: cur_tok
                }
            };
            let enabled_badge: NodeId = view! {
                EuvBadge {
                    label: if prof.get_enabled() {
                        SET_ROLE_BADGE_ON.to_string()
                    } else {
                        SET_ROLE_BADGE_OFF.to_string()
                    }
                    tone: if prof.get_enabled() {
                        EuvTone::Success
                    } else {
                        EuvTone::Neutral
                    }
                    tokens: cur_tok
                }
            };
            let prof_edit: SubAgentProfile = prof.clone();
            let on_edit = move |_: &Event| {
                let _: bool = role_name.set(prof_edit.get_name().clone());
                let _: bool = role_identity.set(prof_edit.get_role().clone());
                let _: bool = role_model.set(prof_edit.get_model_profile_id().clone());
                let _: bool = role_prompt.set(prof_edit.get_system_prompt().clone());
                let _: bool = role_readonly.set(prof_edit.get_read_only());
            };
            let edit_btn: NodeId = view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_SETTINGS_ROLES_EDIT).to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    fill(true)
                    on_click: on_edit
                }
            };
            let tog_name: String = prof.get_name().clone();
            let st_tog: AgentClientState = st_list.clone();
            let on_toggle = move |_: &Event| {
                let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
                if let Some(target) = next
                    .get_mut_profiles()
                    .iter_mut()
                    .find(|p: &&mut SubAgentProfile| p.get_name().as_str() == tog_name.as_str())
                {
                    let flipped: bool = !target.get_enabled();
                    let _: &mut SubAgentProfile = target.set_enabled(flipped);
                }
                let clean: SubAgentConfigStore = next.sanitized();
                st_tog.save_subagent_config_store(clean.clone());
                let _: bool = profiles_sig.set(clean);
            };
            let toggle_btn: NodeId = view! {
                EuvButton {
                    label: if prof.get_enabled() {
                        SET_ROLE_BADGE_OFF.to_string()
                    } else {
                        SET_ROLE_BADGE_ON.to_string()
                    }
                    tokens: cur_tok
                    outline()
                    small()
                    fill(true)
                    on_click: on_toggle
                }
            };
            let del_name: String = prof.get_name().clone();
            let st_del: AgentClientState = st_list.clone();
            let on_del = move |_: &Event| {
                let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
                let _: bool = next.remove_profile(&del_name);
                let _: bool = st_del.subagent_scheduler().remove_profile(&del_name);
                let clean: SubAgentConfigStore = next.sanitized();
                st_del.save_subagent_config_store(clean.clone());
                let _: bool = profiles_sig.set(clean);
            };
            let del_btn: NodeId = view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_SETTINGS_ROLES_DELETE).to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    fill(true)
                    on_click: on_del
                }
            };
            let head_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let act_cell_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
            };
            let act_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(lp.get_background())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(lg.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let model_caption: &str = if prof.get_model_profile_id().is_empty() {
                SWARM_LABEL_INHERIT_MODEL
            } else {
                prof.get_model_profile_id().as_str()
            };
            let meta_line: String = if prof.get_system_prompt().is_empty() {
                model_caption.to_string()
            } else {
                format!("{model_caption} · {}", prof.get_system_prompt())
            };
            let card: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: head_style
                        text {
                            style: name_style
                            { format!("@{}", prof.get_name()) }
                        }
                        { role_badge }
                        { enabled_badge }
                    }
                    text {
                        style: desc_style
                        { meta_line }
                    }
                    row {
                        style: act_row_style
                        column {
                            style: act_cell_style
                            { edit_btn }
                        }
                        column {
                            style: act_cell_style
                            { toggle_btn }
                        }
                        column {
                            style: act_cell_style
                            { del_btn }
                        }
                    }
                }
            };
            cards.push(card);
        }
        cards
    };
    let list_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let list_host: NodeId = view! {
        column {
            style: list_style
            bind_children: build_role_cards
        }
    };
    let name_in: NodeId = view! {
        EuvInput {
            value: role_name
            placeholder: SWARM_PLACEHOLDER_PROF_NAME.to_string()
            tokens: tokens
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_ROLES_NAME).to_string()
            error: String::new()
            control: name_in
            tokens: tokens
        }
    };
    let id_in: NodeId = view! {
        EuvInput {
            value: role_identity
            placeholder: SWARM_PLACEHOLDER_PROF_ROLE.to_string()
            tokens: tokens
        }
    };
    let id_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_ROLES_IDENTITY).to_string()
            error: String::new()
            control: id_in
            tokens: tokens
        }
    };
    let model_in: NodeId = view! {
        EuvInput {
            value: role_model
            placeholder: SWARM_PLACEHOLDER_PROF_MODEL.to_string()
            tokens: tokens
        }
    };
    let model_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_ROLES_MODEL).to_string()
            error: String::new()
            control: model_in
            tokens: tokens
        }
    };
    let st_save_role: AgentClientState = state.clone();
    let on_save_role = move |_: &Event| {
        let raw_name: String = role_name.get_untracked();
        if raw_name.trim().is_empty() {
            return;
        }
        let raw_id: String = role_identity.get_untracked();
        let identity: String = if raw_id.trim().is_empty() {
            raw_name.trim().to_string()
        } else {
            raw_id.trim().to_string()
        };
        let prompt_txt: String = role_prompt.get_untracked();
        let mut prof: SubAgentProfile = SubAgentProfile::new(
            raw_name.clone(),
            raw_name,
            identity,
            SwarmWorkspaceMode::Inherit,
            role_readonly.get_untracked(),
        );
        let _: &mut SubAgentProfile = prof
            .set_description(prompt_txt.clone())
            .set_model_profile_id(role_model.get_untracked().trim().to_string())
            .set_system_prompt(prompt_txt)
            .set_enabled(true)
            .set_can_delegate(true);
        let clean_prof: SubAgentProfile = prof.sanitized();
        let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
        next.upsert_profile(clean_prof.clone());
        let clean_store: SubAgentConfigStore = next.sanitized();
        st_save_role
            .subagent_scheduler()
            .define_dynamic_profile(clean_prof);
        st_save_role.save_subagent_config_store(clean_store.clone());
        let _: bool = profiles_sig.set(clean_store);
        let _: bool = role_name.set_if_changed(String::new());
        let _: bool = role_identity.set_if_changed(String::new());
        let _: bool = role_model.set_if_changed(String::new());
        let _: bool = role_prompt.set_if_changed(String::new());
        let _: bool = role_readonly.set_if_changed(false);
    };
    let save_role_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let save_role_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_SETTINGS_ROLES_SAVE).to_string()
            tokens: tokens
            small()
            style: save_role_btn_style
            on_click: on_save_role
        }
    };
    let prompt_in: NodeId = view! {
        EuvInput {
            value: role_prompt
            placeholder: SWARM_PLACEHOLDER_PROF_PROMPT.to_string()
            tokens: tokens
            trailing: save_role_btn
        }
    };
    let prompt_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_SETTINGS_ROLES_PROMPT).to_string()
            error: String::new()
            control: prompt_in
            tokens: tokens
        }
    };
    let ro_row: NodeId = mount_setting_switch_row(
        t(loc, I18N_KEY_SETTINGS_ROLES_READONLY),
        role_readonly,
        false,
        tokens,
    );
    let no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        EuvSection {
            title: t(loc, I18N_KEY_SETTINGS_SEC_ROLES).to_string()
            subtitle: t(loc, I18N_KEY_SETTINGS_ROLES_SUB)
            tokens: tokens
            style: no_shrink
            { tpl_grid }
            { list_host }
            { name_field }
            { id_field }
            { model_field }
            { ro_row }
            { prompt_field }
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
    let st_copy: AgentClientState = state.clone();
    let on_copy = move |_: &Event| {
        let current_path: String = path_sig.get_untracked();
        let _: bool = Context::current().copy_to_clipboard(current_path.as_str());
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
    let st_card: AgentClientState = state.clone();
    let build_card = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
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
            && (cfg!(target_os = "android")
                || st_card.active_device_platform() == DevicePlatform::Android);
        if show_grant {
            let st_grant: AgentClientState = st_card.clone();
            let on_grant = move |_: &Event| {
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
fn mount_a2a_pill_btn<F>(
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
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) = match tone {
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
    };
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
                match tone {
                    EuvTone::Primary => {
                        let bg: Color = lp.get_primary();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_primary_foreground(), bg);
                        let hov: Color =
                            ThemeTokens::blend_over(lp.get_background().with_alpha(32), bg);
                        (bg, hov, text_col, bg)
                    }
                    EuvTone::Destructive => {
                        let bg: Color = lp.get_destructive();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_destructive_foreground(), bg);
                        let hov: Color =
                            ThemeTokens::blend_over(lp.get_background().with_alpha(32), bg);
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
            Text::Size(Length::Number(12.0))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
            Flex::Grow(FlexFactor::One)
            Width::Min(Length::Number(0.0))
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
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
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
    let start_a2a_btn: NodeId = mount_a2a_pill_btn(
        SET_A2A_BTN_START.to_string(),
        SET_A2A_BTN_START.to_string(),
        EuvTone::Primary,
        SET_A2A_FORM_BTN_H,
        tokens,
        on_start_a2a,
    );
    let st_stop_a2a: AgentClientState = state.clone();
    let on_stop_a2a = move |_: &Event| {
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
    let discover_btn: NodeId = mount_a2a_pill_btn(
        SET_A2A_BTN_DISCOVER.to_string(),
        SET_A2A_BTN_DISCOVER.to_string(),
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
                SET_A2A_BTN_TEST.to_string(),
                format!("Test A2A peer {peer_name}"),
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
                SET_A2A_BTN_SEND.to_string(),
                format!("Send A2A task to {peer_name}"),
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
                SET_A2A_BTN_REMOVE.to_string(),
                format!("Remove A2A peer {peer_name}"),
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
    let a2a_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        EuvSection {
            title: SET_SEC_A2A_TITLE.to_string()
            tokens: tokens
            style: a2a_no_shrink
            { status_row }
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
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) = match tone {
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
    };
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
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::None)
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
                match tone {
                    EuvTone::Primary => {
                        let bg: Color = lp.get_primary();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_primary_foreground(), bg);
                        let hov: Color =
                            ThemeTokens::blend_over(lp.get_background().with_alpha(32), bg);
                        (bg, hov, text_col, bg)
                    }
                    EuvTone::Destructive => {
                        let bg: Color = lp.get_destructive();
                        let text_col: Color =
                            lp.readable_foreground_with(lp.get_destructive_foreground(), bg);
                        let hov: Color =
                            ThemeTokens::blend_over(lp.get_background().with_alpha(32), bg);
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
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let running: bool = qr_matrix_hdr_sig.get().is_some();
        if running {
            let st_stop: AgentClientState = st_hdr_action.clone();
            let stop_btn: NodeId = mount_pair_fit_pill_btn(
                SET_QR_BTN_STOP.to_string(),
                SET_QR_BTN_STOP.to_string(),
                EuvTone::Neutral,
                live_tok,
                move |_: &Event| {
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
    let qr_locale_sig: Signal<AppLocale> = state.get_active_locale();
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
                    label: SET_QR_STATUS_STOPPED.to_string()
                    tone: EuvTone::Neutral
                    tokens: live_tok
                }
            };
            let hint_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let idle_col: NodeId = view! {
                column {
                    style: idle_row_style
                    { mode_wrap }
                    { badge }
                    text {
                        style: hint_style
                        { SET_QR_IDLE_HINT }
                    }
                }
            };
            return vec![idle_col];
        }
        let dev_name: String = QrCodeMatrix::detect_local_device_name();
        let ws_name: String = st_qr_body.workspace_folder_name();
        let dev_meta: String = format!("{dev_name} · {ws_name}");
        let url_caption: String = if is_lan_mode && !host_url.trim().is_empty() {
            host_url
        } else {
            active_uri.chars().take(72).collect()
        };
        let hint_text: &str = if active_mode == QR_GEN_MODE_CONTROL {
            SET_QR_LIVE_HINT
        } else if is_lan_mode {
            t(loc, I18N_KEY_QR_HINT_CONFIG_LAN)
        } else if active_matrix_opt.is_some() {
            t(loc, I18N_KEY_QR_HINT_CONFIG_INLINE)
        } else {
            t(loc, I18N_KEY_QR_HINT_CONFIG_TOO_LARGE)
        };
        let badge_label: String = if active_mode == QR_GEN_MODE_CONTROL {
            SET_QR_STATUS_LIVE.to_string()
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
        let url_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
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
        let content_row: NodeId = if let Some(matrix) = active_matrix_opt {
            let canvas_style: Style = style! {
                Width::Size(Length::Number(SET_QR_CANVAS_PX))
                Height::Size(Length::Number(SET_QR_CANVAS_PX))
                Flex::Shrink(FlexFactor::None)
            };
            let paint_qr = move |bounds: Rect, dl: &mut DisplayList| {
                draw_qr_matrix_canvas(&matrix, bounds, dl);
            };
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
                    a11y_label: SET_QR_CANVAS_A11Y.to_string()
                    canvas {
                        style: canvas_style
                        painter: paint_qr
                    }
                }
            };
            view! {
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
                            { url_caption }
                        }
                        text {
                            style: hint_style
                            { hint_text }
                        }
                        { copy_btn }
                    }
                }
            }
        } else {
            view! {
                column {
                    style: info_col_style
                    { live_badge }
                    text {
                        style: dev_style
                        { dev_meta }
                    }
                    text {
                        style: hint_style
                        { hint_text }
                    }
                    { copy_btn }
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
    let qr_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        EuvSection {
            title: SET_SEC_QR_HOST_TITLE.to_string()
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
            a11y_label: SET_PAIR_URI_A11Y.to_string()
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
        if pcs.is_empty() {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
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
            let new_chat_btn: NodeId = mount_a2a_pill_btn(
                SET_PAIR_BTN_NEW_CHAT.to_string(),
                format!("{SET_PAIR_BTN_NEW_CHAT} {pc_name}"),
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
            let rm_btn: NodeId = mount_a2a_pill_btn(
                SET_PAIR_BTN_REMOVE.to_string(),
                format!("{SET_PAIR_BTN_REMOVE} {pc_name}"),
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
    let pair_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        EuvSection {
            title: SET_SEC_PAIR_PC_TITLE.to_string()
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
///
/// # Returns
///
/// - `&'static str` - Concise engine guidance text.
#[must_use]
fn settings_voice_engine_hint(idx: usize) -> &'static str {
    match idx {
        1 => SET_VOICE_HINT_API,
        2 => SET_VOICE_HINT_LOCAL,
        _ => SET_VOICE_HINT_NATIVE,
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

/// Returns `true` when `notice` contains a diagnostic voice error marker.
///
/// # Arguments
///
/// - `&str` - Status or error notice text from voice signals.
///
/// # Returns
///
/// - `bool` - `true` when the alert should render in destructive tone.
#[must_use]
fn is_settings_voice_error(notice: &str) -> bool {
    let lower: String = notice.to_ascii_lowercase();
    lower.contains(SET_VOICE_ERR_FAILED)
        || lower.contains(SET_VOICE_ERR_ERROR)
        || lower.contains(SET_VOICE_ERR_DENIED)
        || lower.contains(SET_VOICE_ERR_UNAVAILABLE)
        || lower.contains(SET_VOICE_ERR_MISSING)
        || lower.contains(SET_VOICE_ERR_UNSUPPORTED)
        || lower.contains(SET_VOICE_ERR_INVALID)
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
    let speaking_sig: Signal<bool> = state.get_voice_is_speaking();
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
    let test_text_sig: Signal<String> = Signal::new(String::new());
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
        let hint_text: &'static str = settings_voice_engine_hint(engine_idx.get());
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
    let eng_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
            placeholder: SET_VOICE_PLACEHOLDER_BASE_URL.to_string()
            tokens: tokens
        }
    };
    let base_url_field: NodeId = view! {
        EuvField {
            label: SET_VOICE_FIELD_BASE_URL.to_string()
            error: String::new()
            control: base_url_input
            tokens: tokens
        }
    };
    let api_key_input: NodeId = view! {
        EuvInput {
            value: api_key_draft
            placeholder: SET_VOICE_PLACEHOLDER_API_KEY.to_string()
            password: true
            tokens: tokens
        }
    };
    let api_key_field: NodeId = view! {
        EuvField {
            label: SET_VOICE_FIELD_API_KEY.to_string()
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
            { SET_VOICE_API_INHERIT_HINT }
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
            label: SET_VOICE_FIELD_TTS_MODEL.to_string()
            error: String::new()
            control: tts_model_input
            tokens: tokens
        }
    };
    let voice_name_input: NodeId = view! {
        EuvInput {
            value: voice_name_draft
            placeholder: SET_VOICE_PLACEHOLDER_VOICE_NAME.to_string()
            tokens: tokens
        }
    };
    let voice_name_field: NodeId = view! {
        EuvField {
            label: SET_VOICE_FIELD_VOICE_NAME.to_string()
            error: String::new()
            control: voice_name_input
            tokens: tokens
        }
    };
    let pair_cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(SET_PAIR_FIELD_MIN_PX))
        Width::Min(Length::Number(SET_PAIR_FIELD_MIN_PX))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let pair_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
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
        let _: bool = voice_notice_sig.set(SET_VOICE_API_SAVED_OK.to_string());
        let _: bool = studio_notice_sig.set(SET_VOICE_API_SAVED_OK.to_string());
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
    let api_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let api_section: NodeId = view! {
        EuvSection {
            title: t(v_loc, I18N_KEY_SETTINGS_VOICE_SEC_API).to_string()
            trailing_actions: vec![save_api_btn]
            tokens: tokens
            style: api_no_shrink
            { base_url_field }
            { api_key_field }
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
    let playback_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let playback_section: NodeId = view! {
        EuvSection {
            title: t(v_loc, I18N_KEY_SETTINGS_VOICE_SEC_PLAYBACK).to_string()
            tokens: tokens
            style: playback_no_shrink
            { rate_field }
            { auto_read_row }
            { stt_lang_field }
        }
    };
    let st_test_actions: AgentClientState = state.clone();
    let build_test_actions = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let is_spk: bool = speaking_sig.get();
        let st_spk: AgentClientState = st_test_actions.clone();
        let on_speak = move |_: &Event| {
            apply_voice_api_drafts(
                &st_spk,
                base_url_draft,
                api_key_draft,
                tts_model_draft,
                voice_name_draft,
            );
            let draft: String = test_text_sig.get_untracked();
            let trimmed: &str = draft.trim();
            if trimmed.is_empty() {
                st_spk.speak_text_now(SET_VOICE_TEST_SAMPLE);
            } else {
                st_spk.speak_text_now(trimmed);
            }
        };
        let speak_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let speak_btn: NodeId = view! {
            EuvButton {
                label: SET_VOICE_BTN_TEST_SPEAK.to_string()
                tokens: cur_tok
                small()
                style: speak_btn_style
                on_click: on_speak
            }
        };
        let st_stop: AgentClientState = st_test_actions.clone();
        let on_stop = move |_: &Event| {
            st_stop.stop_speaking();
        };
        let stop_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let stop_btn: NodeId = if is_spk {
            view! {
                EuvButton {
                    label: SET_VOICE_BTN_STOP_SPEAK.to_string()
                    tokens: cur_tok
                    destructive()
                    small()
                    style: stop_btn_style
                    on_click: on_stop
                }
            }
        } else {
            view! {
                EuvButton {
                    label: SET_VOICE_BTN_STOP_SPEAK.to_string()
                    tokens: cur_tok
                    ghost()
                    small()
                    style: stop_btn_style
                    on_click: on_stop
                }
            }
        };
        vec![speak_btn, stop_btn]
    };
    let test_actions_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let test_actions_host: NodeId = view! {
        row {
            style: test_actions_style
            bind_children: build_test_actions
        }
    };
    let build_voice_status = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let v_msg: String = voice_notice_sig.get();
        let s_msg: String = studio_notice_sig.get();
        let v_trim: &str = v_msg.trim();
        let s_trim: &str = s_msg.trim();
        if v_trim.is_empty() && s_trim.is_empty() {
            return Vec::new();
        }
        let use_voice: bool = !v_trim.is_empty()
            && (s_trim.is_empty()
                || v_trim == s_trim
                || (is_settings_voice_error(v_trim) && !is_settings_voice_error(s_trim)));
        let combined: String = if use_voice {
            v_trim.to_string()
        } else {
            s_trim.to_string()
        };
        let tone: EuvTone = if is_settings_voice_error(&combined) {
            EuvTone::Destructive
        } else {
            EuvTone::Primary
        };
        vec![view! {
            EuvAlert {
                title: SET_VOICE_STATUS_TITLE.to_string()
                description: combined
                tone: tone
                tokens: cur_tok
            }
        }]
    };
    let status_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let voice_status_host: NodeId = view! {
        column {
            style: status_host_style
            bind_children: build_voice_status
        }
    };
    let test_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let test_inline_row: NodeId = view! {
        EuvInput {
            value: test_text_sig
            placeholder: SET_VOICE_TEST_PLACEHOLDER.to_string()
            tokens: tokens
            trailing: test_actions_host
        }
    };
    let test_section: NodeId = view! {
        EuvSection {
            title: SET_SEC_VOICE_TEST_TITLE.to_string()
            tokens: tokens
            style: test_no_shrink
            { test_inline_row }
            { voice_status_host }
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
            { test_section }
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
    let pair_cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(SET_PAIR_FIELD_MIN_PX))
        Width::Min(Length::Number(SET_PAIR_FIELD_MIN_PX))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let pair_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let mcp_refresh_sig: Signal<u64> = Signal::new(0);
    let st_mcp: AgentClientState = state.clone();
    let build_mcp_list = move || -> Vec<NodeId> {
        let _tick: u64 = mcp_refresh_sig.get();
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
                    { SET_MCP_EMPTY }
                }
            }];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(servers.len());
        let total: usize = servers.len();
        for (idx, srv) in servers.into_iter().enumerate() {
            let badge: NodeId = view! {
                EuvBadge {
                    label: if srv.get_enabled() {
                        SET_MCP_BADGE_ENABLED.to_string()
                    } else {
                        SET_MCP_BADGE_DISABLED.to_string()
                    }
                    tone: if srv.get_enabled() {
                        EuvTone::Success
                    } else {
                        EuvTone::Neutral
                    }
                    tokens: cur_tok
                }
            };
            let desc: String = format!(
                "{} · {} ({} tools)",
                srv.get_transport(),
                srv.get_endpoint(),
                srv.get_exposed_tools().len()
            );
            let no_shrink: Style = style! {
                Flex::Shrink(FlexFactor::None)
            };
            nodes.push(view! {
                EuvSettingRow {
                    title: srv.get_name().clone()
                    description: desc
                    control: badge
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
        let next_tick: u64 = mcp_refresh_sig.get_untracked().wrapping_add(1);
        let _: bool = mcp_refresh_sig.set(next_tick);
    };
    let imp_mcp_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let imp_mcp_btn: NodeId = view! {
        EuvButton {
            label: SET_MCP_BTN_IMPORT.to_string()
            tokens: tokens
            outline()
            small()
            style: imp_mcp_btn_style
            on_click: on_import_mcp
        }
    };
    let mcp_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let mcp_section: NodeId = view! {
        EuvSection {
            title: SET_MCP_SUBTITLE.to_string()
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
            title: SET_SEC_MCP_A2A_TITLE.to_string()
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
            label: SET_BTN_START_HOST.to_string()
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
        SET_BTN_STOP_HOST,
        SET_ICON_BTN_PX,
        tokens,
        on_stop_host,
    );
    let host_url_sig: Signal<String> = state.get_host_bridge_url();
    let build_host_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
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
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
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
    let host_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let host_section: NodeId = view! {
        EuvSection {
            title: SET_SEC_HOST_TITLE.to_string()
            trailing_actions: vec![start_btn, stop_btn]
            tokens: tokens
            style: host_no_shrink
            { host_badge_host }
            { host_fields_row }
        }
    };
    let st_connect: AgentClientState = state.clone();
    let on_connect = move |_: &Event| {
        let ep: String = st_connect.get_peer_endpoint_input().get_untracked();
        let tok: String = st_connect.get_peer_token_input().get_untracked();
        if let Err(err_msg) = st_connect.connect_remote_peer(&ep, &tok) {
            st_connect.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
        }
    };
    let connect_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let connect_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_CONNECT.to_string()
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
            label: SET_FIELD_ENDPOINT_LABEL.to_string()
            error: String::new()
            control: endpoint_control_row
            tokens: tokens
        }
    };
    let st_sync: AgentClientState = state.clone();
    let on_sync = move |_: &Event| {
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
    let on_disconnect = move |_: &Event| {
        st_disc.disconnect_remote_peer();
    };
    let disc_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        SET_BTN_DISCONNECT,
        SET_ICON_BTN_PX,
        tokens,
        on_disconnect,
    );
    let remote_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let ext_loc: AppLocale = state.active_locale_untracked();
    let remote_section: NodeId = view! {
        EuvSection {
            title: t(ext_loc, I18N_KEY_PAIR_SEC_REMOTE).to_string()
            trailing_actions: vec![sync_btn, disc_btn]
            tokens: tokens
            style: remote_no_shrink
            { endpoint_field }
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
    let transfer_json_sig: Signal<String> = Signal::new(String::new());
    let transfer_notice_sig: Signal<String> = Signal::new(String::new());
    let transfer_area_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(112.0))
    };
    let transfer_area: NodeId = view! {
        EuvTextarea {
            value: transfer_json_sig
            placeholder: SET_STORAGE_TRANSFER_PLACEHOLDER.to_string()
            tokens: tokens
            style: transfer_area_style
        }
    };
    let transfer_field: NodeId = view! {
        EuvField {
            label: SET_STORAGE_TRANSFER_LABEL.to_string()
            error: String::new()
            control: transfer_area
            tokens: tokens
        }
    };
    let st_export: AgentClientState = state.clone();
    let on_export_json = move |_: &Event| {
        let env: FullConfigTransferEnvelope = st_export.export_full_config_transfer_envelope();
        match to_string_pretty(&env) {
            Ok(json_text) => {
                let _: bool = Context::current().copy_to_clipboard(json_text.as_str());
                let _: bool = transfer_json_sig.set(json_text);
                let _: bool = transfer_notice_sig.set(SET_STORAGE_EXPORT_OK.to_string());
            }
            Err(err) => {
                let _: bool = transfer_notice_sig.set(format!("Export failed: {err}"));
            }
        }
    };
    let st_import: AgentClientState = state.clone();
    let on_import_json = move |_: &Event| {
        let raw: String = transfer_json_sig.get_untracked();
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            let _: bool = transfer_notice_sig.set(SET_STORAGE_IMPORT_EMPTY.to_string());
            return;
        }
        match from_str::<FullConfigTransferEnvelope>(trimmed) {
            Ok(env) => match st_import.apply_full_config_overwrite(env) {
                Ok(()) => {
                    let _: bool = transfer_notice_sig.set(SET_STORAGE_IMPORT_OK.to_string());
                }
                Err(err) => {
                    let _: bool = transfer_notice_sig.set(format!("Import failed: {err}"));
                }
            },
            Err(err) => {
                let _: bool = transfer_notice_sig.set(format!("Invalid JSON bundle: {err}"));
            }
        }
    };
    let export_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_EXPORT).to_string()
            tokens: tokens
            outline()
            small()
            fill(true)
            on_click: on_export_json
        }
    };
    let import_btn: NodeId = view! {
        EuvButton {
            label: t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT).to_string()
            tokens: tokens
            small()
            fill(true)
            on_click: on_import_json
        }
    };
    let xfer_cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let xfer_actions_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let xfer_actions: NodeId = view! {
        row {
            style: xfer_actions_style
            column {
                style: xfer_cell_style
                { export_btn }
            }
            column {
                style: xfer_cell_style
                { import_btn }
            }
        }
    };
    let build_xfer_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let msg: String = transfer_notice_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let tone: EuvTone = if is_settings_voice_error(&msg) {
            EuvTone::Destructive
        } else {
            EuvTone::Success
        };
        vec![view! {
            EuvAlert {
                title: SET_SEC_STORAGE_SYNC_TITLE.to_string()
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
    let storage_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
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
            { xfer_actions }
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
    let col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: col_style
            { mcp_a2a_collapse }
            { pairing_collapse }
            { storage_collapse }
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
                role: A11yRole::Button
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
    let tab_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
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
    let active_tab: Signal<usize> = Signal::new(0);
    let mode_pref_sig: Signal<ThemeModePreference> = Signal::new(init_pref);
    let output_level_idx: Signal<usize> = Signal::new(init_prefs.get_output_level().to_index());
    let persona_draft: Signal<String> = Signal::new(init_prefs.get_custom_system_persona().clone());
    let auto_compact_checked: Signal<bool> = Signal::new(init_prefs.get_auto_compact_enabled());
    let compact_threshold_draft: Signal<String> =
        Signal::new(init_prefs.get_auto_compact_threshold_pct().to_string());
    let compact_keep_draft: Signal<String> =
        Signal::new(init_prefs.get_auto_compact_keep_recent_turns().to_string());
    let compact_keep_ratio_draft: Signal<String> =
        Signal::new(init_prefs.get_auto_compact_keep_ratio_pct().to_string());
    let max_subagents_draft: Signal<String> =
        Signal::new(init_prefs.get_max_subagents().to_string());
    let last_synced_th: Rc<Cell<u8>> =
        Rc::new(Cell::new(init_prefs.get_auto_compact_threshold_pct()));
    let last_synced_kp: Rc<Cell<usize>> =
        Rc::new(Cell::new(init_prefs.get_auto_compact_keep_recent_turns()));
    let last_synced_kr: Rc<Cell<u8>> =
        Rc::new(Cell::new(init_prefs.get_auto_compact_keep_ratio_pct()));
    let last_synced_sub: Rc<Cell<usize>> = Rc::new(Cell::new(init_prefs.get_max_subagents()));
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let theme_pref_sig: Signal<ThemeModePreference> = state.get_theme().get_mode_preference();
    let sys_dark_sig: Signal<bool> = Context::current().get_system_prefers_dark();
    let vp_size_sig: Signal<Size> = Context::current().get_viewport_size();
    let vp_sig: Signal<WorkspaceViewportMode> = Signal::new(AgentClientState::classify_viewport(
        vp_size_sig.get_untracked().get_width(),
    ));
    let st_dark: AgentClientState = state.clone();
    let st_output_level: AgentClientState = state.clone();
    let st_persona: AgentClientState = state.clone();
    let st_compact_en: AgentClientState = state.clone();
    let st_compact_th: AgentClientState = state.clone();
    let st_compact_kp: AgentClientState = state.clone();
    let st_compact_kr: AgentClientState = state.clone();
    let st_max_sub: AgentClientState = state.clone();
    let sync_th_read: Rc<Cell<u8>> = Rc::clone(&last_synced_th);
    let sync_kp_read: Rc<Cell<usize>> = Rc::clone(&last_synced_kp);
    let sync_kr_read: Rc<Cell<u8>> = Rc::clone(&last_synced_kr);
    let sync_sub_read: Rc<Cell<usize>> = Rc::clone(&last_synced_sub);
    let sync_th_write: Rc<Cell<u8>> = Rc::clone(&last_synced_th);
    let sync_kp_write: Rc<Cell<usize>> = Rc::clone(&last_synced_kp);
    let sync_kr_write: Rc<Cell<u8>> = Rc::clone(&last_synced_kr);
    let sync_sub_write: Rc<Cell<usize>> = Rc::clone(&last_synced_sub);
    let (settings_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next_vp: WorkspaceViewportMode =
                AgentClientState::classify_viewport(vp_size_sig.get().get_width());
            let _: bool = vp_sig.set_if_changed(next_vp);
        });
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
            let next_kp: usize = prefs.get_auto_compact_keep_recent_turns();
            if sync_kp_read.replace(next_kp) != next_kp {
                let cur_kp: String = compact_keep_draft.get_untracked();
                if cur_kp.trim().parse::<usize>().ok() != Some(next_kp) {
                    let _: bool = compact_keep_draft.set_if_changed(next_kp.to_string());
                }
            }
            let next_kr: u8 = prefs.get_auto_compact_keep_ratio_pct();
            if sync_kr_read.replace(next_kr) != next_kr {
                let cur_kr: String = compact_keep_ratio_draft.get_untracked();
                if cur_kr.trim().parse::<u8>().ok() != Some(next_kr) {
                    let _: bool = compact_keep_ratio_draft.set_if_changed(next_kr.to_string());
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
            let raw: String = compact_keep_draft.get();
            let Ok(parsed) = raw.trim().parse::<usize>() else {
                return;
            };
            if !(MIN_AUTO_COMPACT_KEEP_RECENT_TURNS..=MAX_AUTO_COMPACT_KEEP_RECENT_TURNS)
                .contains(&parsed)
            {
                return;
            }
            let mut next: UserPreferences = st_compact_kp.get_user_preferences().get_untracked();
            if next.get_auto_compact_keep_recent_turns() != parsed {
                sync_kp_write.set(parsed);
                let _: &mut UserPreferences = next.set_auto_compact_keep_recent_turns(parsed);
                st_compact_kp.update_preferences(next);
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
        Effect::new(move || {
            let raw: String = max_subagents_draft.get();
            let Ok(parsed) = raw.trim().parse::<usize>() else {
                return;
            };
            if !(MIN_MAX_SUBAGENTS..=MAX_MAX_SUBAGENTS).contains(&parsed) {
                return;
            }
            let mut next: UserPreferences = st_max_sub.get_user_preferences().get_untracked();
            if next.get_max_subagents() != parsed {
                sync_sub_write.set(parsed);
                let _: &mut UserPreferences = next.set_max_subagents(parsed);
                st_max_sub.update_preferences(next);
            }
        })
    });
    let st_layout: AgentClientState = state.clone();
    let build_responsive_layout = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_vp: WorkspaceViewportMode = vp_sig.get();
        let is_desktop: bool = cur_vp == WorkspaceViewportMode::Desktop;
        let is_compact: bool = cur_vp == WorkspaceViewportMode::Mobile;
        let st_tabs: AgentClientState = st_layout.clone();
        let prev_tab: Cell<usize> = Cell::new(active_tab.get_untracked());
        let build_tab_body = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let tab: usize = active_tab.get();
            let switched: bool = prev_tab.replace(tab) != tab;
            let content: NodeId = match tab {
                1 => mount_models_modal_body(&st_tabs, live_tok),
                2 => mount_agent_safety_tab(
                    &st_tabs,
                    live_tok,
                    persona_draft,
                    auto_compact_checked,
                    [
                        compact_threshold_draft,
                        compact_keep_draft,
                        compact_keep_ratio_draft,
                        max_subagents_draft,
                    ],
                ),
                _ => mount_general_tab(&st_tabs, live_tok, mode_pref_sig, output_level_idx),
            };
            if switched {
                let reduced_tab: bool = st_tabs.get_reduced_motion().get_untracked();
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        animate_tab_content_enter(tree, content, reduced_tab);
                    },
                    (),
                );
            }
            vec![content]
        };
        let nav_loc_sig: Signal<AppLocale> = st_layout.get_active_locale();
        let build_category_nav = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let cur_loc: AppLocale = nav_loc_sig.get();
            let current_idx: usize = active_tab.get();
            let categories: [(&'static str, &'static str); 3] = [
                (t(cur_loc, I18N_KEY_SETTINGS_TAB_GENERAL), SET_TAB_GENERAL),
                (t(cur_loc, I18N_KEY_SETTINGS_TAB_MODELS), SET_TAB_MODELS),
                (t(cur_loc, I18N_KEY_SETTINGS_TAB_AGENT), SET_TAB_AGENT),
            ];
            let mut btns: Vec<NodeId> = Vec::with_capacity(categories.len());
            for (idx, (lbl, a11y_lbl)) in categories.iter().enumerate() {
                let on_pick = move |_: &Event| {
                    let _: bool = active_tab.set_if_changed(idx);
                };
                btns.push(mount_settings_category_btn(
                    lbl,
                    a11y_lbl,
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
                Space::Padding(Edges::all(SPACE_XS))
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
                Space::Padding(Edges::new(0.0, 2.0, SPACE_SM, 0.0))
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
            return vec![view! {
                row {
                    style: split_row_style
                    scroll {
                        style: rail_scroll_style
                        bind_children: build_category_nav
                    }
                    scroll {
                        style: right_scroll_style
                        bind_children: build_tab_body
                    }
                }
            }];
        }
        let mobile_tab_bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(SET_NAV_PILL_MOBILE_H_PX + 2.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(4.0))
            Layout::Overflow(Overflow::Hidden)
            Flex::Shrink(FlexFactor::None)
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
        let mobile_content_scroll_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::new(0.0, 0.0, SPACE_SM, 0.0))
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
        vec![view! {
            column {
                style: mobile_col_style
                column {
                    style: tab_header_col_style
                    row {
                        style: mobile_tab_bar_style
                        role: A11yRole::TabList
                        a11y_label: SET_TAB_BAR_A11Y.to_string()
                        bind_children: build_category_nav
                    }
                    view {
                        style: tab_divider_style
                    }
                }
                scroll {
                    style: mobile_content_scroll_style
                    bind_children: build_tab_body
                }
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
