use super::*;

/// Resolves compact top-aligned page padding, card padding, and spacing gap from [`UiDensity`].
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
        UiDensity::Compact => (10.0, 10.0, 8.0),
        UiDensity::Comfortable => (12.0, 12.0, 10.0),
        UiDensity::Spacious => (16.0, 14.0, 12.0),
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
        CornerRadiusPreset::Balanced => geo.get_radius_md(),
        CornerRadiusPreset::Rounded => 12.0,
    }
}

/// Maps a persisted TTS playback rate to its nearest segmented preset index (`0..=3`).
///
/// # Arguments
///
/// - `f32` - Configured playback rate multiplier.
///
/// # Returns
///
/// - `usize` - Closest preset index into [`PUI_VOICE_RATE_VALUES`].
#[must_use]
fn voice_rate_to_index(rate: f32) -> usize {
    let mut best_idx: usize = 1;
    let mut best_diff: f32 = f32::MAX;
    for (idx, val) in PUI_VOICE_RATE_VALUES.iter().enumerate() {
        let diff: f32 = (rate - *val).abs();
        if diff < best_diff {
            best_diff = diff;
            best_idx = idx;
        }
    }
    best_idx
}

/// Maps a persisted STT language string to its segmented preset index (`0..=2`).
///
/// # Arguments
///
/// - `&str` - Persisted language tag (`zh-CN`, `en-US`, or `auto`).
///
/// # Returns
///
/// - `usize` - Matching index into [`PUI_VOICE_LANG_OPTIONS`].
#[must_use]
fn voice_lang_to_index(lang: &str) -> usize {
    let trimmed: &str = lang.trim();
    if trimmed.eq_ignore_ascii_case(PUI_VOICE_LANG_OPTIONS[1]) {
        1
    } else if trimmed.eq_ignore_ascii_case(PUI_VOICE_LANG_OPTIONS[2]) {
        2
    } else {
        0
    }
}

/// Mounts a compact `FitContent` metadata chip used on model cards and external dynamic plugin views.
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
                style: txt_style
                { label }
            }
        }
    }
}

/// Mounts a compact pill boolean toggle button for Voice Studio options with bit-exact hover invariance.
///
/// # Arguments
///
/// - `&str` - Human-readable toggle option label.
/// - `bool` - Current enabled state.
/// - `AppLocale` - Active UI locale.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler toggling the option.
///
/// # Returns
///
/// - `NodeId` - Mounted compact pill toggle handle.
#[must_use]
fn mount_voice_bool_toggle<F>(
    label: &str,
    is_on: bool,
    locale: AppLocale,
    tokens: ThemeTokens,
    on_toggle: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let dot_bg: Color = if is_on {
        pal.get_primary()
    } else {
        pal.get_switch_track_off()
    };
    let state_word: &str = if is_on {
        t(locale, I18N_KEY_PALETTE_PILL_PLUGIN_ON)
    } else {
        t(locale, I18N_KEY_PALETTE_PILL_PLUGIN_OFF)
    };
    let idle_bg: Color = if is_on {
        pal.get_muted()
    } else {
        COLOR_TRANSPARENT
    };
    let dot_style: Style = style! {
        Width::Size(Length::Number(8.0))
        Height::Size(Length::Number(8.0))
        Paint::Background(dot_bg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::PointerEvents(PointerEvents::None)
        Flex::Shrink(FlexFactor::None)
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_foreground())
        Interact::PointerEvents(PointerEvents::None)
    };
    let state_style: Style = style! {
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
        Interact::PointerEvents(PointerEvents::None)
    };
    let pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(geo.get_control_sm()))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(0.0, 10.0, 0.0, 8.0))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_colors: SurfaceColors =
        pal.interaction_colors(InteractionRole::SecondarySurface, false, true, false);
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_colors.get_bg())
        Paint::Border(Border::new(geo.get_border_width(), hover_colors.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let label_owned: String = label.to_string();
    let a11y_text: String = format!("{label} ({state_word})");
    let btn: NodeId = view! {
        row {
            style: pill_style
            role: A11yRole::Switch
            a11y_label: a11y_text
            on_click: on_toggle
            view {
                style: dot_style
            }
            text {
                style: lbl_style
                { label_owned }
            }
            text {
                style: state_style
                { state_word }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    btn
}

/// Mounts the shared live `DynamicUiBlock` output host for a plugin view with a quiet 1-line empty hint.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `String` - Owning plugin identifier key into `plugin_view_outputs`.
/// - `Vec<DynamicUiBlock>` - Fallback declarative blocks declared by the view manifest.
/// - `&'static str` - Concise single-line empty guidance hint when no blocks are present.
/// - `f32` - Vertical gap between emitted blocks in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive live output container handle.
#[must_use]
fn mount_plugin_output_stream(
    state: &AgentClientState,
    plugin_id: String,
    default_blocks: Vec<DynamicUiBlock>,
    empty_hint: &'static str,
    gap_px: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let outputs_sig: Signal<BTreeMap<String, Vec<DynamicUiBlock>>> =
        state.get_plugin_view_outputs();
    let st_blocks: AgentClientState = state.clone();
    let build_live_blocks = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_pal: ThemePalette = cur_tok.get_palette();
        let map: BTreeMap<String, Vec<DynamicUiBlock>> = outputs_sig.get();
        let active_blocks: Vec<DynamicUiBlock> = map
            .get(&plugin_id)
            .cloned()
            .filter(|list: &Vec<DynamicUiBlock>| !list.is_empty())
            .unwrap_or_else(|| default_blocks.clone());
        if active_blocks.is_empty() {
            let hint_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Color(cur_pal.get_muted_foreground())
                Space::Padding(Edges::new(SPACE_XS, 0.0, SPACE_XS, 0.0))
            };
            let hint_node: NodeId = view! {
                text {
                    style: hint_style
                    { empty_hint }
                }
            };
            return vec![hint_node];
        }
        active_blocks
            .iter()
            .map(|blk: &DynamicUiBlock| {
                view! {
                    DynamicUiBlockView {
                        block: blk.clone()
                        state: st_blocks.clone()
                        tokens: cur_tok
                    }
                }
            })
            .collect()
    };
    let blocks_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(gap_px))
    };
    view! {
        column {
            style: blocks_col_style
            bind_children: build_live_blocks
        }
    }
}

/// Wraps `children` inside a top-aligned, safe-area-aware vertical `scroll` stage obeying `UserPreferences` lane width and density.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Vec<NodeId>` - Ordered top-to-bottom child nodes inside the centered reading lane.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable plugin page root handle.
#[must_use]
fn mount_minimal_plugin_scroll_stage(
    state: &AgentClientState,
    children: Vec<NodeId>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let init_prefs: UserPreferences = prefs_sig.get_untracked();
    let (page_pad, _, gap_px): (f32, f32, f32) =
        resolve_pui_density_metrics(init_prefs.get_density());
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pad: Edges = Edges::new(
        page_pad,
        page_pad + init_safe.get_right().max(0.0),
        page_pad + init_safe.get_bottom().max(0.0),
        page_pad + init_safe.get_left().max(0.0),
    );
    let lane_max_w: Length = match init_prefs.get_reading_lane_width().max_width_px() {
        Some(px) => Length::Number(px.max(PUI_MAX_WIDTH_DEFAULT_PX)),
        None => Length::Percent(100.0),
    };
    let content_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(lane_max_w)
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(gap_px))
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
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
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
                }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for child in children.into_iter() {
                tree.append_child(content_col, child);
            }
        },
        (),
    );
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
                Some(px) => Length::Number(px.max(PUI_MAX_WIDTH_DEFAULT_PX)),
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

/// Mounts an isolated live progress badge subscribing solely to `dl_prog_sig` so parent Voice Studio catalog cards and `Download`/`Use` buttons retain 100% stable `NodeId`s across download progress ticks.
///
/// # Arguments
///
/// - `Signal<String>` - Reactive live download percentage or stage text signal.
/// - `AppLocale` - Active UI locale.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted compact progress badge slot handle.
#[must_use]
fn mount_live_download_progress_badge(
    dl_prog_sig: Signal<String>,
    locale: AppLocale,
    tokens: ThemeTokens,
) -> NodeId {
    let build_badge = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let prog: String = dl_prog_sig.get();
        let badge_txt: String = if prog.trim().is_empty() {
            t(locale, I18N_KEY_COMMON_DOWNLOADING).to_string()
        } else {
            prog
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: badge_txt
                tone: EuvTone::Warning
                tokens: cur_tok
            }
        };
        vec![badge]
    };
    let slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        row {
            style: slot_style
            bind_children: build_badge
        }
    }
}

/// Mounts one minimalist catalog card for a built-in, downloadable local neural, or cloud voice model.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Catalog model descriptor to display.
/// - `(bool, bool, bool)` - Tuple `(is_active, is_installed, is_downloading)` describing the model card status.
/// - `Signal<String>` - Live progress text signal for isolated badge updates.
/// - `f32` - Card corner radius in logical pixels.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted voice model card handle.
#[must_use]
fn mount_voice_model_card(
    spec: &BuiltInVoiceModelSpec,
    (is_active, is_installed, is_downloading): (bool, bool, bool),
    dl_prog_sig: Signal<String>,
    card_radius: f32,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_loc: AppLocale = state.active_locale_untracked();
    let langs_label: String = spec.get_languages().join(" · ");
    let size_label: String = I18nLabels::voice_model_size_chip(card_loc, spec.get_size_label());
    let model_name: String = I18nLabels::voice_model_name(card_loc, spec);
    let model_desc: String = I18nLabels::voice_model_desc(card_loc, spec);
    let lang_chip: NodeId = mount_pui_chip(langs_label, tokens);
    let size_chip: NodeId = mount_pui_chip(size_label, tokens);
    let mut right_nodes: Vec<NodeId> = Vec::new();
    let needs_download: bool = !spec.get_download_url().is_empty();
    if needs_download {
        if is_downloading {
            let dl_badge: NodeId =
                mount_live_download_progress_badge(dl_prog_sig, card_loc, tokens);
            right_nodes.push(dl_badge);
        } else if is_installed {
            let inst_badge: NodeId = view! {
                EuvBadge {
                    label: t(card_loc, I18N_KEY_VOICE_RUNTIME_READY).to_string()
                    tone: EuvTone::Success
                    tokens: tokens
                }
            };
            right_nodes.push(inst_badge);
        } else {
            let dl_id: String = spec.get_id().clone();
            let st_dl: AgentClientState = state.clone();
            let on_dl = move |_: &Event| {
                st_dl.download_voice_model_async(&dl_id);
            };
            let dl_btn: NodeId = view! {
                EuvButton {
                    label: t(card_loc, I18N_KEY_COMMON_DOWNLOAD).to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_dl
                }
            };
            right_nodes.push(dl_btn);
        }
    }
    if is_active {
        let active_badge: NodeId = view! {
            EuvBadge {
                label: t(card_loc, I18N_KEY_VOICE_BADGE_ACTIVE).to_string()
                tone: EuvTone::Primary
                tokens: tokens
            }
        };
        right_nodes.push(active_badge);
    } else {
        let pick_id: String = spec.get_id().clone();
        let kind: VoiceModelKind = spec.get_kind();
        let st_use: AgentClientState = state.clone();
        let on_use = move |_: &Event| match kind {
            VoiceModelKind::Tts => st_use.select_tts_model(&pick_id),
            VoiceModelKind::Stt => st_use.select_stt_model(&pick_id),
        };
        let use_btn: NodeId = view! {
            EuvButton {
                label: t(card_loc, I18N_KEY_VOICE_BTN_USE).to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_use
            }
        };
        right_nodes.push(use_btn);
    }
    let right_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let right_row: NodeId = view! {
        row {
            style: right_style
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for node in right_nodes.into_iter() {
                tree.append_child(right_row, node);
            }
        },
        (),
    );
    let name_style: Style = style! {
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let desc_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let left_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(120.0))
        Width::Min(Length::Number(0.0))
    };
    let top_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let card_border: Border = if is_active {
        Border::new(geo.get_border_width(), pal.get_primary())
    } else {
        Border::new(geo.get_border_width(), pal.get_border())
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(10.0, SPACE_MD, 10.0, SPACE_MD))
        Paint::Background(pal.get_card())
        Paint::Border(card_border)
        Paint::Radius(Length::Number(card_radius))
    };
    view! {
        column {
            style: card_style
            row {
                style: top_row_style
                row {
                    style: left_style
                    text {
                        style: name_style
                        { model_name }
                    }
                    { lang_chip }
                    { size_chip }
                }
                { right_row }
            }
            text {
                style: desc_style
                { model_desc }
            }
        }
    }
}

/// Mounts the minimalist Linear-grade Voice Studio view (`view.voice`) with 1-line live controls, compact TTS/STT test bars, and grouped built-in model catalog cards.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted minimalist Voice Studio view handle.
#[must_use]
fn mount_minimal_voice_view(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (_, card_pad, _): (f32, f32, f32) = resolve_pui_density_metrics(init_prefs.get_density());
    let card_radius: f32 = resolve_pui_card_radius(geo, init_prefs.get_corner_radius());
    let cfg_sig: Signal<VoiceConfig> = state.get_voice_config();
    let status_sig: Signal<VoiceEngineStatus> = state.get_voice_status();
    let speaking_sig: Signal<bool> = state.get_voice_is_speaking();
    let recording_sig: Signal<bool> = state.get_voice_is_recording();
    let busy_sig: Signal<bool> = state.get_voice_busy();
    let dl_id_sig: Signal<Option<String>> = state.get_voice_downloading_model_id();
    let dl_prog_sig: Signal<String> = state.get_voice_download_progress();
    let notice_sig: Signal<String> = state.get_voice_studio_notice();
    let voice_notice_sig: Signal<String> = state.get_voice_notice();
    let voice_notice_err_sig: Signal<bool> = state.get_voice_notice_is_error();
    let studio_notice_severity: Signal<Option<(String, bool)>> = Signal::new(None);
    let voice_loc: AppLocale = state.active_locale_untracked();
    let init_cfg: VoiceConfig = cfg_sig.get_untracked();
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let st_hdr: AgentClientState = state.clone();
    let build_header_actions = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let btn_h: f32 = cur_tok.get_geometry().get_control_sm();
        let is_rec: bool = recording_sig.get();
        let is_spk: bool = speaking_sig.get();
        let is_busy: bool = busy_sig.get();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(4);
        let st_mic: AgentClientState = st_hdr.clone();
        let on_mic = move |_: &Event| {
            st_mic.toggle_voice_recording();
        };
        let mic_btn: NodeId = if is_rec {
            view! {
                EuvButton {
                    label: t(voice_loc, I18N_KEY_VOICE_BTN_STOP_MIC).to_string()
                    tokens: cur_tok
                    destructive()
                    small()
                    on_click: on_mic
                }
            }
        } else if is_busy {
            view! {
                EuvButton {
                    label: t(voice_loc, I18N_KEY_CHAT_STREAMING_WORKING).to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    disabled: true
                    on_click: on_mic
                }
            }
        } else {
            view! {
                EuvButton {
                    label: t(voice_loc, I18N_KEY_VOICE_BTN_RECORD_MIC).to_string()
                    tokens: cur_tok
                    small()
                    on_click: on_mic
                }
            }
        };
        nodes.push(mic_btn);
        let st_call: AgentClientState = st_hdr.clone();
        let on_call = move |_: &Event| {
            st_call.start_voice_call();
        };
        let call_btn: NodeId = view! {
            EuvButton {
                label: t(voice_loc, I18N_KEY_VOICE_BTN_CALL).to_string()
                tokens: cur_tok
                outline()
                small()
                on_click: on_call
            }
        };
        nodes.push(call_btn);
        if is_spk {
            let st_stop: AgentClientState = st_hdr.clone();
            let on_stop = move |_: &Event| {
                st_stop.stop_voice_speaking();
            };
            let stop_btn: NodeId = view! {
                EuvButton {
                    label: t(voice_loc, I18N_KEY_COMPOSER_STOP_SPEAKING).to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    on_click: on_stop
                }
            };
            nodes.push(stop_btn);
        }
        let st_ref: AgentClientState = st_hdr.clone();
        let on_ref = move |_: &Event| {
            st_ref.refresh_voice_status();
        };
        let ref_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Refresh,
            t(voice_loc, I18N_KEY_VOICE_A11Y_REFRESH),
            btn_h,
            cur_tok,
            on_ref,
        );
        nodes.push(ref_btn);
        nodes
    };
    let hdr_actions_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let header_row: NodeId = view! {
        row {
            style: hdr_row_style
            text {
                style: title_style
                { t(voice_loc, I18N_KEY_VOICE_STUDIO_TITLE) }
            }
            row {
                style: hdr_actions_style
                bind_children: build_header_actions
            }
        }
    };
    let speak_sig: Signal<String> = Signal::new(String::new());
    let stt_path_sig: Signal<String> = Signal::new(String::new());
    let rate_idx: Signal<usize> = Signal::new(voice_rate_to_index(init_cfg.get_tts_rate()));
    let lang_idx: Signal<usize> = Signal::new(voice_lang_to_index(init_cfg.get_stt_language()));
    let st_speak: AgentClientState = state.clone();
    let on_speak = move |_: &Event| {
        let text: String = speak_sig.get_untracked();
        let trimmed: &str = text.trim();
        if !trimmed.is_empty() {
            st_speak.speak_text_now(trimmed);
        } else if let Some(latest) = st_speak.latest_speakable_assistant_text() {
            st_speak.speak_text_now(&latest);
        } else {
            st_speak.speak_text_now(t(
                st_speak.active_locale_untracked(),
                I18N_KEY_VOICE_DEFAULT_TEST_TEXT,
            ));
        }
    };
    let speak_btn: NodeId = view! {
        EuvButton {
            label: t(voice_loc, I18N_KEY_VOICE_BTN_SPEAK).to_string()
            tokens: live_tok
            small()
            on_click: on_speak
        }
    };
    let speak_bar: NodeId = view! {
        EuvInput {
            value: speak_sig
            placeholder: t(voice_loc, I18N_KEY_VOICE_TTS_PLACEHOLDER).to_string()
            trailing: speak_btn
            tokens: live_tok
        }
    };
    let rate_seg: NodeId = view! {
        EuvSegmented {
            options: PUI_VOICE_RATE_OPTIONS
            .iter()
            .map(|s: &&str| (*s).to_string())
            .collect()
            selected: rate_idx
            tokens: live_tok
        }
    };
    let st_auto_spk: AgentClientState = state.clone();
    let build_auto_speak_slot = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
        let is_on: bool = cfg_sig.get().get_auto_speak_replies();
        let st_t: AgentClientState = st_auto_spk.clone();
        let on_t = move |_: &Event| {
            let mut next: VoiceConfig = st_t.get_voice_config().get_untracked();
            let _: &mut VoiceConfig = next.set_auto_speak_replies(!is_on);
            st_t.update_voice_config(next);
        };
        vec![mount_voice_bool_toggle(
            t(voice_loc, I18N_KEY_VOICE_OPT_AUTO_SPEAK_REPLIES),
            is_on,
            voice_loc,
            cur_tok,
            on_t,
        )]
    };
    let st_stt: AgentClientState = state.clone();
    let on_transcribe = move |_: &Event| {
        let path_val: String = stt_path_sig.get_untracked();
        if !path_val.trim().is_empty() {
            st_stt.transcribe_voice_file_async(path_val.trim());
        } else {
            let hint_msg: String = t(
                st_stt.active_locale_untracked(),
                I18N_KEY_VOICE_STT_EMPTY_HINT,
            )
            .to_string();
            let _: bool = studio_notice_severity.set(Some((hint_msg.clone(), false)));
            let _: bool = st_stt.get_voice_studio_notice().set(hint_msg);
        }
    };
    let transcribe_btn: NodeId = view! {
        EuvButton {
            label: t(voice_loc, I18N_KEY_VOICE_BTN_TRANSCRIBE).to_string()
            tokens: live_tok
            secondary()
            small()
            on_click: on_transcribe
        }
    };
    let stt_bar: NodeId = view! {
        EuvInput {
            value: stt_path_sig
            placeholder: t(voice_loc, I18N_KEY_VOICE_STT_PLACEHOLDER).to_string()
            trailing: transcribe_btn
            tokens: live_tok
        }
    };
    let lang_seg: NodeId = view! {
        EuvSegmented {
            options: PUI_VOICE_LANG_OPTIONS
            .iter()
            .map(|s: &&str| (*s).to_string())
            .collect()
            selected: lang_idx
            tokens: live_tok
        }
    };
    let st_auto_sub: AgentClientState = state.clone();
    let build_auto_submit_slot = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
        let is_on: bool = cfg_sig.get().get_auto_submit_dictation();
        let st_t: AgentClientState = st_auto_sub.clone();
        let on_t = move |_: &Event| {
            let mut next: VoiceConfig = st_t.get_voice_config().get_untracked();
            let _: &mut VoiceConfig = next.set_auto_submit_dictation(!is_on);
            st_t.update_voice_config(next);
        };
        vec![mount_voice_bool_toggle(
            t(voice_loc, I18N_KEY_VOICE_OPT_AUTO_SUBMIT_DICTATION),
            is_on,
            voice_loc,
            cur_tok,
            on_t,
        )]
    };
    let rate_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(180.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let lang_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(160.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let opt_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let opts_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let mid_div: NodeId = view! {
        EuvDivider {
            tokens: live_tok
        }
    };
    let test_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
    };
    let test_card: NodeId = view! {
        column {
            style: test_card_style
            { speak_bar }
            row {
                style: opts_row_style
                column {
                    style: rate_wrap_style
                    { rate_seg }
                }
                row {
                    style: opt_slot_style
                    bind_children: build_auto_speak_slot
                }
            }
            { mid_div }
            { stt_bar }
            row {
                style: opts_row_style
                column {
                    style: lang_wrap_style
                    { lang_seg }
                }
                row {
                    style: opt_slot_style
                    bind_children: build_auto_submit_slot
                }
            }
        }
    };
    let build_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let studio_msg: String = notice_sig.get();
        let runtime_msg: String = voice_notice_sig.get();
        let runtime_err_flag: bool = voice_notice_err_sig.get();
        let studio_trim: &str = studio_msg.trim();
        let runtime_trim: &str = runtime_msg.trim();
        let studio_is_err: bool = studio_notice_severity
            .get()
            .and_then(|(saved, flag): (String, bool)| (saved == studio_trim).then_some(flag))
            .unwrap_or_else(|| {
                !runtime_trim.is_empty() && studio_trim == runtime_trim && runtime_err_flag
            });
        let runtime_is_err: bool = !runtime_trim.is_empty() && runtime_err_flag;
        let (msg, is_err): (String, bool) = if studio_trim.is_empty() && runtime_trim.is_empty() {
            return Vec::new();
        } else if studio_trim.is_empty() {
            (runtime_trim.to_string(), runtime_is_err)
        } else if runtime_trim.is_empty() || studio_trim == runtime_trim {
            (studio_trim.to_string(), studio_is_err)
        } else {
            (
                format!("{studio_trim} · {runtime_trim}"),
                studio_is_err || runtime_is_err,
            )
        };
        let tone: EuvTone = if is_err {
            EuvTone::Destructive
        } else {
            EuvTone::Primary
        };
        let alert: NodeId = view! {
            EuvAlert {
                title: t(voice_loc, I18N_KEY_NAV_VOICE).to_string()
                description: msg
                tone: tone
                tokens: cur_tok
            }
        };
        let on_dismiss = move |_: &Event| {
            let _: bool = studio_notice_severity.set(None);
            let _: bool = notice_sig.set(String::new());
            let _: bool = voice_notice_err_sig.set_if_changed(false);
            let _: bool = voice_notice_sig.set(String::new());
        };
        let dismiss_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Close,
            t(voice_loc, I18N_KEY_VOICE_A11Y_DISMISS),
            cur_tok.get_geometry().get_control_sm(),
            cur_tok,
            on_dismiss,
        );
        let alert_wrap_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
        };
        let notice_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let row_node: NodeId = view! {
            row {
                style: notice_row_style
                column {
                    style: alert_wrap_style
                    { alert }
                }
                { dismiss_btn }
            }
        };
        vec![row_node]
    };
    let notice_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let notice_host: NodeId = view! {
        column {
            style: notice_host_style
            bind_children: build_notice
        }
    };
    let st_catalog: AgentClientState = state.clone();
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let build_catalog = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let prefs: UserPreferences = prefs_sig.get();
        let rad: f32 = resolve_pui_card_radius(cg, prefs.get_corner_radius());
        let cfg: VoiceConfig = cfg_sig.get();
        let status: VoiceEngineStatus = status_sig.get();
        let active_dl_id: Option<String> = dl_id_sig.get();
        let installed: &[String] = status.get_installed_model_ids();
        let runners: &[String] = status.get_available_os_voices();
        let has_tts_runner: bool = runners.iter().any(|r: &String| {
            r.as_str() == PUI_VOICE_RUNNER_SHERPA_TTS
                || r.as_str() == PUI_VOICE_RUNNER_PIPER
                || r.as_str() == PUI_VOICE_RUNNER_KOKORO
        });
        let all_models: Vec<BuiltInVoiceModelSpec> = VoiceEngineHandle::builtin_model_catalog();
        let sec_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(cp.get_muted_foreground())
            Space::Padding(Edges::new(4.0, 0.0, 0.0, 0.0))
        };
        let rt_label_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(cp.get_foreground())
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(120.0))
            Width::Min(Length::Number(120.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let rt_card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(8.0, SPACE_MD, 8.0, SPACE_MD))
            Paint::Background(cp.get_card())
            Paint::Border(Border::new(cg.get_border_width(), cp.get_border()))
            Paint::Radius(Length::Number(rad))
        };
        let cat_loc: AppLocale = st_catalog.active_locale_untracked();
        let rt_right: NodeId = if active_dl_id.as_deref() == Some(VOICE_RUNTIME_DOWNLOAD_KEY) {
            mount_live_download_progress_badge(dl_prog_sig, cat_loc, cur_tok)
        } else if has_tts_runner {
            view! {
                EuvBadge {
                    label: t(cat_loc, I18N_KEY_VOICE_RUNTIME_READY_LABEL).to_string()
                    tone: EuvTone::Success
                    tokens: cur_tok
                }
            }
        } else {
            let st_rt: AgentClientState = st_catalog.clone();
            let on_install_rt = move |_: &Event| {
                st_rt.install_voice_runtime_async();
            };
            let rt_right_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Width::Max(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                row {
                    style: rt_right_row_style
                    EuvBadge {
                        label: t(cat_loc, I18N_KEY_VOICE_RUNTIME_MISSING_LABEL).to_string()
                        tone: EuvTone::Neutral
                        tokens: cur_tok
                    }
                    EuvButton {
                        label: t(cat_loc, I18N_KEY_VOICE_BTN_INSTALL_RUNTIME).to_string()
                        tokens: cur_tok
                        outline()
                        small()
                        on_click: on_install_rt
                    }
                }
            }
        };
        let rt_card: NodeId = view! {
            row {
                style: rt_card_style
                text {
                    style: rt_label_style
                    { t(cat_loc, I18N_KEY_VOICE_RUNTIME_TITLE) }
                }
                { rt_right }
            }
        };
        let mut nodes: Vec<NodeId> = Vec::with_capacity(all_models.len() + 3);
        nodes.push(rt_card);
        nodes.push(view! {
            text {
                style: sec_style
                { t(cat_loc, I18N_KEY_VOICE_SEC_TTS) }
            }
        });
        for spec in all_models
            .iter()
            .filter(|m: &&BuiltInVoiceModelSpec| m.get_kind() == VoiceModelKind::Tts)
        {
            let is_active: bool = spec.get_id().as_str() == cfg.get_active_tts_model_id().as_str();
            let is_inst: bool = installed.iter().any(|id: &String| id == spec.get_id());
            let is_dl: bool = active_dl_id.as_deref() == Some(spec.get_id().as_str());
            nodes.push(mount_voice_model_card(
                spec,
                (is_active, is_inst, is_dl),
                dl_prog_sig,
                rad,
                &st_catalog,
                cur_tok,
            ));
        }
        nodes.push(view! {
            text {
                style: sec_style
                { t(cat_loc, I18N_KEY_VOICE_SEC_STT) }
            }
        });
        for spec in all_models
            .iter()
            .filter(|m: &&BuiltInVoiceModelSpec| m.get_kind() == VoiceModelKind::Stt)
        {
            let is_active: bool = spec.get_id().as_str() == cfg.get_active_stt_model_id().as_str();
            let is_inst: bool = installed.iter().any(|id: &String| id == spec.get_id());
            let is_dl: bool = active_dl_id.as_deref() == Some(spec.get_id().as_str());
            nodes.push(mount_voice_model_card(
                spec,
                (is_active, is_inst, is_dl),
                dl_prog_sig,
                rad,
                &st_catalog,
                cur_tok,
            ));
        }
        nodes
    };
    let catalog_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let catalog_host: NodeId = view! {
        column {
            style: catalog_col_style
            bind_children: build_catalog
        }
    };
    let voice_cfg_open: Signal<bool> = state.get_plugin_voice_cfg_open();
    let voice_cfg_body: NodeId = mount_voice_config_plugin_section(state, live_tok);
    let voice_cfg_collapse: NodeId = view! {
        EuvCollapsible {
            open: voice_cfg_open
            title: t(voice_loc, I18N_KEY_SETTINGS_TAB_VOICE).to_string()
            content: voice_cfg_body
            tokens: live_tok
        }
    };
    let root: NodeId = mount_minimal_plugin_scroll_stage(
        state,
        vec![
            header_row,
            test_card,
            notice_host,
            catalog_host,
            voice_cfg_collapse,
        ],
        live_tok,
    );
    let st_sync: AgentClientState = state.clone();
    let (voice_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let cur_cfg: VoiceConfig = cfg_sig.get();
            let _: bool = rate_idx.set_if_changed(voice_rate_to_index(cur_cfg.get_tts_rate()));
            let _: bool = lang_idx.set_if_changed(voice_lang_to_index(cur_cfg.get_stt_language()));
        });
        let st_rate: AgentClientState = st_sync.clone();
        let _: Effect = Effect::new(move || {
            let idx: usize = rate_idx.get();
            let target_rate: f32 = PUI_VOICE_RATE_VALUES
                .get(idx)
                .copied()
                .unwrap_or(VOICE_TTS_RATE_DEFAULT);
            let mut cur: VoiceConfig = st_rate.get_voice_config().get_untracked();
            if (cur.get_tts_rate() - target_rate).abs() > 0.01 {
                let _: &mut VoiceConfig = cur.set_tts_rate(target_rate);
                st_rate.update_voice_config(cur);
            }
        });
        Effect::new(move || {
            let idx: usize = lang_idx.get();
            let target_lang: &str = PUI_VOICE_LANG_OPTIONS
                .get(idx)
                .copied()
                .unwrap_or(VOICE_DEFAULT_STT_LANGUAGE);
            let mut cur: VoiceConfig = st_sync.get_voice_config().get_untracked();
            if cur.get_stt_language().as_str() != target_lang {
                let _: &mut VoiceConfig = cur.set_stt_language(target_lang.to_string());
                st_sync.update_voice_config(cur);
            }
        })
    });
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, voice_scope);
        },
        (),
    );
    root
}

/// Mounts the minimalist Linear/Raycast-style DeepSearch view (`view.deepsearch`) with a 1-line title, single search bar, conditional example chips, and direct evidence stream.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `String` - Owning plugin identifier (`builtin.deepsearch`).
/// - `Vec<DynamicUiBlock>` - Optional fallback blocks.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted minimalist DeepSearch view handle.
#[must_use]
fn mount_minimal_deepsearch_view(
    state: &AgentClientState,
    plugin_id: String,
    default_blocks: Vec<DynamicUiBlock>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (_, _, gap_px): (f32, f32, f32) = resolve_pui_density_metrics(init_prefs.get_density());
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let ds_loc: AppLocale = state.active_locale_untracked();
    let header_row: NodeId = view! {
        text {
            style: title_style
            { t(ds_loc, I18N_KEY_WORKBENCH_DEEPSEARCH_TITLE) }
        }
    };
    let query_sig: Signal<String> = Signal::new(String::new());
    let st_run: AgentClientState = state.clone();
    let on_run = move |_: &Event| {
        let raw: String = query_sig.get_untracked();
        let trimmed: &str = raw.trim();
        let target: &str = if trimmed.is_empty() {
            PUI_DS_SAMPLE_1
        } else {
            trimmed
        };
        let cmd: String = format!("{PUI_CMD_DEEPSEARCH_PREFIX}{target}");
        let _: bool = st_run.dispatch_plugin_command_in_workbench(&cmd);
    };
    let search_btn: NodeId = view! {
        EuvButton {
            label: t(ds_loc, I18N_KEY_WORKBENCH_DEEPSEARCH_RUN).to_string()
            tokens: live_tok
            small()
            on_click: on_run
        }
    };
    let search_bar: NodeId = view! {
        EuvInput {
            value: query_sig
            placeholder: t(ds_loc, I18N_KEY_WORKBENCH_DEEPSEARCH_PLACEHOLDER).to_string()
            trailing: search_btn
            tokens: live_tok
        }
    };
    let outputs_sig: Signal<BTreeMap<String, Vec<DynamicUiBlock>>> =
        state.get_plugin_view_outputs();
    let pid_for_chips: String = plugin_id.clone();
    let st_chips: AgentClientState = state.clone();
    let build_example_chips = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let has_output: bool = outputs_sig
            .get()
            .get(&pid_for_chips)
            .is_some_and(|list: &Vec<DynamicUiBlock>| !list.is_empty());
        if has_output {
            return Vec::new();
        }
        let mut chip_nodes: Vec<NodeId> = Vec::new();
        let sample_terms: [&str; 3] = [PUI_DS_SAMPLE_1, PUI_DS_SAMPLE_2, PUI_DS_SAMPLE_3];
        for term in sample_terms.into_iter() {
            let st_pick: AgentClientState = st_chips.clone();
            let q_target: Signal<String> = query_sig;
            let on_pick = move |_: &Event| {
                let _: bool = q_target.set_if_changed(term.to_string());
                let cmd: String = format!("{PUI_CMD_DEEPSEARCH_PREFIX}{term}");
                let _: bool = st_pick.dispatch_plugin_command_in_workbench(&cmd);
            };
            let chip_btn: NodeId = view! {
                EuvButton {
                    label: term.to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    on_click: on_pick
                }
            };
            chip_nodes.push(chip_btn);
        }
        let quick_row: NodeId = view! {
            EuvActionRow {
                ..chip_nodes
            }
        };
        vec![quick_row]
    };
    let chips_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let chips_host: NodeId = view! {
        column {
            style: chips_host_style
            bind_children: build_example_chips
        }
    };
    let output_stream: NodeId = mount_plugin_output_stream(
        state,
        plugin_id,
        default_blocks,
        t(ds_loc, I18N_KEY_WORKBENCH_DEEPSEARCH_EMPTY_HINT),
        gap_px,
        live_tok,
    );
    mount_minimal_plugin_scroll_stage(
        state,
        vec![header_row, search_bar, chips_host, output_stream],
        live_tok,
    )
}

/// Mounts the minimalist Linear/Raycast-style Long-Term Memory view (`view.memory`) with a 1-line header, inline Save bar, compact Filter bar, and direct memory stream.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `String` - Owning plugin identifier (`builtin.memory`).
/// - `Vec<DynamicUiBlock>` - Optional fallback blocks.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted minimalist Memory view handle.
#[must_use]
fn mount_minimal_memory_view(
    state: &AgentClientState,
    plugin_id: String,
    default_blocks: Vec<DynamicUiBlock>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (_, _, gap_px): (f32, f32, f32) = resolve_pui_density_metrics(init_prefs.get_density());
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let mem_loc: AppLocale = state.active_locale_untracked();
    let st_ref: AgentClientState = state.clone();
    let on_refresh = move |_: &Event| {
        let _: bool = st_ref.dispatch_plugin_command_in_workbench(PUI_CMD_MEMORY_LIST);
    };
    let refresh_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_A11Y_REFRESH),
        geo.get_control_sm(),
        live_tok,
        on_refresh,
    );
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let header_row: NodeId = view! {
        row {
            style: hdr_row_style
            text {
                style: title_style
                { t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_TITLE) }
            }
            { refresh_btn }
        }
    };
    let fact_sig: Signal<String> = Signal::new(String::new());
    let recall_sig: Signal<String> = Signal::new(String::new());
    let forget_sig: Signal<String> = Signal::new(String::new());
    let st_rem: AgentClientState = state.clone();
    let on_remember = move |_: &Event| {
        let text: String = fact_sig.get_untracked();
        let trimmed: &str = text.trim();
        if trimmed.is_empty() {
            return;
        }
        let cmd: String = format!("{PUI_CMD_REMEMBER_PREFIX}{trimmed}");
        let _: bool = st_rem.dispatch_plugin_command_in_workbench(&cmd);
        let _: bool = fact_sig.set_if_changed(String::new());
    };
    let save_btn: NodeId = view! {
        EuvButton {
            label: t(mem_loc, I18N_KEY_MODELS_SAVE).to_string()
            tokens: live_tok
            small()
            on_click: on_remember
        }
    };
    let add_bar: NodeId = view! {
        EuvInput {
            value: fact_sig
            placeholder: t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_ADD_PLACEHOLDER).to_string()
            trailing: save_btn
            tokens: live_tok
        }
    };
    let st_rec: AgentClientState = state.clone();
    let on_recall = move |_: &Event| {
        let query: String = recall_sig.get_untracked();
        let trimmed: &str = query.trim();
        let cmd: String = if trimmed.is_empty() {
            PUI_CMD_MEMORY_LIST.to_string()
        } else {
            format!("{PUI_CMD_RECALL_PREFIX}{trimmed}")
        };
        let _: bool = st_rec.dispatch_plugin_command_in_workbench(&cmd);
    };
    let filter_btn: NodeId = view! {
        EuvButton {
            label: t(mem_loc, I18N_KEY_COMMON_FILTER).to_string()
            tokens: live_tok
            secondary()
            small()
            on_click: on_recall
        }
    };
    let filter_bar: NodeId = view! {
        EuvInput {
            value: recall_sig
            placeholder: t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_RECALL_PLACEHOLDER).to_string()
            trailing: filter_btn
            tokens: live_tok
        }
    };
    let st_fgt: AgentClientState = state.clone();
    let on_forget = move |_: &Event| {
        let raw_id: String = forget_sig.get_untracked();
        let trimmed: &str = raw_id.trim();
        if trimmed.is_empty() {
            return;
        }
        let cmd: String = format!("{PUI_CMD_FORGET_PREFIX}{trimmed}");
        let _: bool = st_fgt.dispatch_plugin_command_in_workbench(&cmd);
        let _: bool = forget_sig.set_if_changed(String::new());
    };
    let forget_btn: NodeId = view! {
        EuvButton {
            label: t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_FORGET).to_string()
            tokens: live_tok
            destructive()
            small()
            on_click: on_forget
        }
    };
    let forget_bar: NodeId = view! {
        EuvInput {
            value: forget_sig
            placeholder: t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_FORGET_PLACEHOLDER).to_string()
            trailing: forget_btn
            tokens: live_tok
        }
    };
    let output_stream: NodeId = mount_plugin_output_stream(
        state,
        plugin_id,
        default_blocks,
        t(mem_loc, I18N_KEY_WORKBENCH_MEMORY_EMPTY_HINT),
        gap_px,
        live_tok,
    );
    mount_minimal_plugin_scroll_stage(
        state,
        vec![header_row, add_bar, filter_bar, forget_bar, output_stream],
        live_tok,
    )
}

/// Mounts the minimalist Linear/Raycast-style Replay and Evals view (`view.replay`) with a 1-line header, collapsible `+ Record` eval drawer, and direct timeline output.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `String` - Owning plugin identifier (`builtin.replay`).
/// - `Vec<DynamicUiBlock>` - Optional fallback blocks.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted minimalist Replay and Evals view handle.
#[must_use]
fn mount_minimal_replay_view(
    state: &AgentClientState,
    plugin_id: String,
    default_blocks: Vec<DynamicUiBlock>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (_, card_pad, gap_px): (f32, f32, f32) =
        resolve_pui_density_metrics(init_prefs.get_density());
    let card_radius: f32 = resolve_pui_card_radius(geo, init_prefs.get_corner_radius());
    let record_open: Signal<bool> = state.get_plugin_record_open();
    let suite_sig: Signal<String> = Signal::new(String::new());
    let score_sig: Signal<String> = Signal::new(PUI_RPL_DEFAULT_SCORE.to_string());
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let rpl_loc: AppLocale = state.active_locale_untracked();
    let st_replay: AgentClientState = state.clone();
    let on_replay = move |_: &Event| {
        let _: bool = st_replay.dispatch_plugin_command_in_workbench(PUI_CMD_REPLAY_SHOW);
    };
    let refresh_btn: NodeId = view! {
        EuvButton {
            label: t(rpl_loc, I18N_KEY_SKILLS_BTN_REFRESH).to_string()
            tokens: live_tok
            small()
            on_click: on_replay
        }
    };
    let st_evals: AgentClientState = state.clone();
    let on_evals = move |_: &Event| {
        let _: bool = st_evals.dispatch_plugin_command_in_workbench(PUI_CMD_EVALS_SHOW);
    };
    let evals_btn: NodeId = view! {
        EuvButton {
            label: t(rpl_loc, I18N_KEY_WORKBENCH_REPLAY_EVALS).to_string()
            tokens: live_tok
            outline()
            small()
            on_click: on_evals
        }
    };
    let build_record_toggle = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let is_open: bool = record_open.get();
        let on_toggle = move |_: &Event| {
            let _: bool = record_open.set_if_changed(!is_open);
        };
        let lbl: &str = if is_open {
            t(rpl_loc, I18N_KEY_EXPLORER_CLOSE)
        } else {
            t(rpl_loc, I18N_KEY_WORKBENCH_REPLAY_BTN_RECORD)
        };
        let btn: NodeId = view! {
            EuvButton {
                label: lbl.to_string()
                tokens: cur_tok
                outline()
                small()
                on_click: on_toggle
            }
        };
        vec![btn]
    };
    let toggle_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let actions_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let header_row: NodeId = view! {
        row {
            style: hdr_row_style
            text {
                style: title_style
                { t(rpl_loc, I18N_KEY_WORKBENCH_REPLAY_TITLE) }
            }
            row {
                style: actions_style
                { refresh_btn }
                { evals_btn }
                row {
                    style: toggle_slot_style
                    bind_children: build_record_toggle
                }
            }
        }
    };
    let st_rec: AgentClientState = state.clone();
    let build_record_drawer = move || -> Vec<NodeId> {
        if !record_open.get() {
            return Vec::new();
        }
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let suite_input: NodeId = view! {
            EuvInput {
                value: suite_sig
                placeholder: t(rpl_loc, I18N_KEY_WORKBENCH_REPLAY_SUITE_PLACEHOLDER).to_string()
                tokens: cur_tok
            }
        };
        let st_save: AgentClientState = st_rec.clone();
        let on_save = move |_: &Event| {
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
            let _: bool = st_save.dispatch_plugin_command_in_workbench(&cmd);
            let _: bool = suite_sig.set_if_changed(String::new());
            let _: bool = record_open.set_if_changed(false);
        };
        let save_btn: NodeId = view! {
            EuvButton {
                label: t(rpl_loc, I18N_KEY_MODELS_SAVE).to_string()
                tokens: cur_tok
                small()
                on_click: on_save
            }
        };
        let score_input: NodeId = view! {
            EuvInput {
                value: score_sig
                placeholder: t(rpl_loc, I18N_KEY_WORKBENCH_REPLAY_SCORE_PLACEHOLDER).to_string()
                trailing: save_btn
                tokens: cur_tok
            }
        };
        let suite_wrap_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(180.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
        };
        let score_wrap_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(170.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
        };
        let drawer_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(card_pad))
            Paint::Background(cp.get_card())
            Paint::Border(Border::new(cg.get_border_width(), cp.get_border()))
            Paint::Radius(Length::Number(card_radius))
        };
        let drawer: NodeId = view! {
            row {
                style: drawer_style
                column {
                    style: suite_wrap_style
                    { suite_input }
                }
                column {
                    style: score_wrap_style
                    { score_input }
                }
            }
        };
        vec![drawer]
    };
    let drawer_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let drawer_host: NodeId = view! {
        column {
            style: drawer_host_style
            bind_children: build_record_drawer
        }
    };
    let output_stream: NodeId = mount_plugin_output_stream(
        state,
        plugin_id,
        default_blocks,
        t(rpl_loc, I18N_KEY_WORKBENCH_REPLAY_EMPTY_HINT),
        gap_px,
        live_tok,
    );
    mount_minimal_plugin_scroll_stage(
        state,
        vec![header_row, drawer_host, output_stream],
        live_tok,
    )
}

/// Mounts the universal view for dynamically imported external plugins preserving origin/reload actions, quick slash commands, and live GPU `DynamicUiBlock` output.
///
/// # Arguments
///
/// - `&PluginStatusSnapshot` - Snapshot for the imported plugin.
/// - `&PluginViewSpec` - Contributed sidebar view descriptor.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted external dynamic plugin view handle.
#[must_use]
fn mount_external_dynamic_plugin_view(
    snap: &PluginStatusSnapshot,
    view_spec: &PluginViewSpec,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (_, card_pad, gap_px): (f32, f32, f32) =
        resolve_pui_density_metrics(init_prefs.get_density());
    let card_radius: f32 = resolve_pui_card_radius(geo, init_prefs.get_corner_radius());
    let view_loc: AppLocale = state.active_locale_untracked();
    let manifest: &PluginManifest = snap.get_manifest();
    let plugin_id: String = manifest.get_id().clone();
    let heading: String = if view_spec.get_title().trim().is_empty() {
        t(view_loc, I18N_KEY_WORKBENCH_FALLBACK_TITLE).to_string()
    } else {
        localized_plugin_view_title(view_loc, view_spec.get_id(), view_spec.get_title())
    };
    let badge_label: &str = if manifest.is_external() {
        t(view_loc, I18N_KEY_PLUGINS_BADGE_IMPORTED)
    } else {
        t(view_loc, I18N_KEY_PLUGINS_ORIGIN_BUILTIN)
    };
    let badge_tone: EuvTone = if manifest.is_external() {
        EuvTone::Primary
    } else {
        EuvTone::Neutral
    };
    let origin_badge: NodeId = view! {
        EuvBadge {
            label: badge_label.to_string()
            tone: badge_tone
            tokens: live_tok
        }
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let header_right_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let mut header_right_children: Vec<NodeId> = vec![
        mount_pui_chip(format!("v{}", manifest.get_version()), live_tok),
        origin_badge,
    ];
    if snap.get_can_reload() {
        let st_reload: AgentClientState = state.clone();
        let reload_pid: String = plugin_id.clone();
        let on_reload = move |_: &Event| {
            let _: Result<PluginManifest, PluginActionError> = st_reload.reload_plugin(&reload_pid);
        };
        let reload_btn: NodeId = view! {
            EuvButton {
                label: t(view_loc, I18N_KEY_PLUGINS_BTN_RELOAD).to_string()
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
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for child in header_right_children.into_iter() {
                tree.append_child(header_right, child);
            }
        },
        (),
    );
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let header_row: NodeId = view! {
        row {
            style: header_row_style
            text {
                style: title_style
                { heading }
            }
            { header_right }
        }
    };
    let desc_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(pal.get_muted_foreground())
    };
    let cmd_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
    };
    let cmd_card: NodeId = if manifest.get_commands().is_empty() {
        view! {
            column {
                style: cmd_card_style
                text {
                    style: desc_style
                    { localized_plugin_desc(view_loc, &plugin_id, manifest.get_description().as_str()) }
                }
            }
        }
    } else {
        let mut cmd_nodes: Vec<NodeId> = Vec::new();
        for (idx, cmd_spec) in manifest.get_commands().iter().enumerate() {
            let trigger_str: String = cmd_spec.get_trigger().clone();
            let label_str: String = cmd_spec.get_trigger().clone();
            let st_cmd: AgentClientState = state.clone();
            let on_run_cmd = move |_: &Event| {
                let _: bool = st_cmd.dispatch_plugin_command_in_workbench(&trigger_str);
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
            cmd_nodes.push(btn);
        }
        let cmd_bar: NodeId = view! {
            EuvActionRow {
                ..cmd_nodes
            }
        };
        view! {
            column {
                style: cmd_card_style
                text {
                    style: desc_style
                    { localized_plugin_desc(view_loc, &plugin_id, manifest.get_description().as_str()) }
                }
                { cmd_bar }
            }
        }
    };
    let output_stream: NodeId = mount_plugin_output_stream(
        state,
        plugin_id,
        view_spec.get_default_blocks().clone(),
        t(view_loc, I18N_KEY_WORKBENCH_EMPTY_HINT),
        gap_px,
        live_tok,
    );
    mount_minimal_plugin_scroll_stage(state, vec![header_row, cmd_card, output_stream], live_tok)
}

/// Mounts the active center stage view identified by `view_id`, routing compiled views and external dynamic plugin views lazily.
///
/// # Arguments
///
/// - `&str` - Active canonical plugin view identifier (e.g. `"core.chat"`, `"core.plugins"`, `"view.memory"`, `"view.voice"`, or dynamic view ID).
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when mounted inside a compact mobile viewport.
/// - `f32` - Current logical viewport height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` view node handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_plugin_view(
    view_id: &str,
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    vp_height: f32,
) -> NodeId {
    view! {
        PluginView {
            view_id: view_id
            state: state.clone()
            tokens: tokens
            is_compact: is_compact
            vp_height: vp_height
        }
    }
}

/// Renders the active center plugin view backing [`PluginView`].
///
/// # Arguments
///
/// - `&str` - Target plugin view identifier.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when mounted inside a compact mobile viewport.
/// - `f32` - Current logical viewport height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` view node handle.
#[must_use]
pub(crate) fn render_plugin_view(
    view_id: &str,
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    vp_height: f32,
) -> NodeId {
    match view_id {
        VIEW_ID_CORE_CHAT => view! {
            ChatPanel {
                state: state.clone()
                tokens: tokens
                is_compact: is_compact
                vp_height: vp_height
            }
        },
        VIEW_ID_BUILTIN_SCHEDULES => view! {
            SchedulesPanel {
                state: state.clone()
                tokens: tokens
            }
        },
        VIEW_ID_BUILTIN_SKILLS => view! {
            ProgressivePanel {
                state: state.clone()
                tokens: tokens
            }
        },
        VIEW_ID_BUILTIN_TERMINAL => view! {
            TerminalPanel {
                state: state.clone()
                tokens: tokens
            }
        },
        VIEW_ID_BUILTIN_SWARM => view! {
            SwarmPanel {
                state: state.clone()
                tokens: tokens
            }
        },
        VIEW_ID_CORE_PLUGINS => view! {
            PluginsPanel {
                state: state.clone()
                tokens: tokens
            }
        },
        VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS => mount_peer_sync_plugin_view(state, tokens),
        VIEW_ID_VOICE => {
            let state_owned: AgentClientState = state.clone();
            let host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Height::Min(Length::Number(0.0))
            };
            let content_fn = move || -> NodeId { mount_minimal_voice_view(&state_owned, tokens) };
            let mut boundary: EuvErrorBoundary =
                EuvErrorBoundary::new(EB_NAME_VOICE_STUDIO.to_string(), tokens).content(content_fn);
            let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
            boundary.mount()
        }
        VIEW_ID_ANALYTICS => {
            state.refresh_analytics_snapshot();
            let gran_sig: Signal<AnalyticsGranularity> = state.get_analytics_granularity();
            let filter_sig: Signal<Option<String>> = state.get_analytics_model_filter();
            let st_watch: AgentClientState = state.clone();
            let st_sel: AgentClientState = state.clone();
            let st_ref: AgentClientState = state.clone();
            let st_fs: AgentClientState = state.clone();
            let dashboard: NodeId = view! {
                AnalyticsDashboardView {
                    snapshot_sig: state.get_analytics_snapshot()
                    gran_sig: gran_sig
                    model_filter_sig: filter_sig
                    available_models_sig: state.get_analytics_available_models()
                    on_select_thread: move |tid: &str| {
                        st_sel.select_thread(tid);
                        st_sel.select_plugin_view(VIEW_ID_CORE_CHAT);
                    }
                    on_refresh: move || {
                        st_ref.refresh_analytics_snapshot();
                    }
                    on_open_fullscreen: move |kind: AnalyticsFullscreenChartKind| {
                        st_fs.open_chart_fullscreen(kind);
                    }
                    tokens: tokens
                }
            };
            let ctx: Context = Context::current();
            let threads_ana_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
            let streaming_ana_sig: Signal<bool> = state.get_composer_streaming();
            let runs_ana_sig: Signal<BTreeMap<String, ThreadSidebarRuntime>> =
                state.get_thread_run_states();
            let locale_ana_sig: Signal<AppLocale> = state.get_active_locale();
            let active_vid_ana_sig: Signal<String> = state.get_active_plugin_view_id();
            let is_analytics_visible: Memo<bool> = Memo::new(move || {
                active_vid_ana_sig.with_ref(|vid: &String| vid.as_str() == VIEW_ID_ANALYTICS)
            });
            let (ana_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                watch!(move || {
                    if !is_analytics_visible.get() {
                        return;
                    }
                    let _: AnalyticsGranularity = gran_sig.get();
                    let _: Option<String> = filter_sig.get();
                    threads_ana_sig.track();
                    streaming_ana_sig.track();
                    runs_ana_sig.track();
                    locale_ana_sig.track();
                    st_watch.refresh_analytics_snapshot();
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(dashboard, ana_scope);
                },
                (),
            );
            dashboard
        }
        _ => view! {
            DynamicPluginView {
                state: state.clone()
                view_id: view_id
                tokens: tokens
            }
        },
    }
}

/// Mounts a top-aligned, clutter-free native GPU plugin view via declarative [`DynamicPluginView`].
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_dynamic_plugin_view(
    state: &AgentClientState,
    view_id: &str,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        DynamicPluginView {
            state: state.clone()
            view_id: view_id
            tokens: tokens
        }
    }
}

/// Renders a top-aligned, clutter-free native GPU plugin view backing [`DynamicPluginView`].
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
pub(crate) fn render_dynamic_plugin_view(
    state: &AgentClientState,
    view_id: &str,
    tokens: ThemeTokens,
) -> NodeId {
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let loc_sig: Signal<AppLocale> = state.get_active_locale();
    let st_dyn: AgentClientState = state.clone();
    let target_vid: String = view_id.to_string();
    let build_dyn_view = move || -> Vec<NodeId> {
        let _: AppLocale = loc_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let matched: Option<(PluginStatusSnapshot, PluginViewSpec)> =
            snaps.into_iter().find_map(|snap: PluginStatusSnapshot| {
                let found_view: Option<PluginViewSpec> = snap
                    .get_manifest()
                    .get_views()
                    .iter()
                    .find(|v: &&PluginViewSpec| v.get_id().as_str() == target_vid.as_str())
                    .cloned();
                found_view.map(|view_spec: PluginViewSpec| (snap, view_spec))
            });
        let Some((snap, view_spec)) = matched else {
            return vec![view! {
                ChatPanel {
                    state: st_dyn.clone()
                    tokens: live_tok
                    is_compact: false
                    vp_height: PUI_FALLBACK_VP_HEIGHT_PX
                }
            }];
        };
        let plugin_id: String = snap.get_manifest().get_id().clone();
        let default_blocks: Vec<DynamicUiBlock> = view_spec.get_default_blocks().clone();
        let child: NodeId = match target_vid.as_str() {
            VIEW_ID_DEEPSEARCH => {
                mount_minimal_deepsearch_view(&st_dyn, plugin_id, default_blocks, live_tok)
            }
            VIEW_ID_COMPUTER_USE => {
                mount_minimal_computer_use_view(&st_dyn, plugin_id, default_blocks, live_tok)
            }
            VIEW_ID_MEMORY => {
                mount_minimal_memory_view(&st_dyn, plugin_id, default_blocks, live_tok)
            }
            VIEW_ID_REPLAY => {
                mount_minimal_replay_view(&st_dyn, plugin_id, default_blocks, live_tok)
            }
            _ => mount_external_dynamic_plugin_view(&snap, &view_spec, &st_dyn, live_tok),
        };
        vec![child]
    };
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: host_style
            bind_children: build_dyn_view
        }
    }
}

/// Normalizes raw Computer Use workbench input into a canonical `/computer ...` slash command.
///
/// # Arguments
///
/// - `&str` - Raw input field contents entered by the user.
///
/// # Returns
///
/// - `String` - Canonical slash command ready for plugin dispatch.
#[must_use]
pub(crate) fn normalize_computer_use_command(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        PUI_CMD_COMPUTER_APPS.to_string()
    } else if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("{PUI_CMD_COMPUTER_PREFIX}{trimmed}")
    }
}

/// Renders the minimalist OS Accessibility Computer Use workbench view (`view.computer_use`).
///
/// # Arguments
///
/// - `&AgentClientState` - Global client state.
/// - `String` - Owning plugin identifier (`builtin.computer_use`).
/// - `Vec<DynamicUiBlock>` - Optional fallback blocks.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Computer Use workbench view handle.
#[must_use]
fn mount_minimal_computer_use_view(
    state: &AgentClientState,
    plugin_id: String,
    default_blocks: Vec<DynamicUiBlock>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let init_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let (_, _, gap_px): (f32, f32, f32) = resolve_pui_density_metrics(init_prefs.get_density());
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let backend_badge: NodeId = view! {
        EuvBadge {
            label: ComputerUsePlugin::backend_label().to_string()
            tokens: live_tok
        }
    };
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let cu_loc: AppLocale = state.active_locale_untracked();
    let header_row: NodeId = view! {
        row {
            style: header_row_style
            text {
                style: title_style
                { t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_TITLE) }
            }
            { backend_badge }
        }
    };
    let cmd_sig: Signal<String> = Signal::new(String::new());
    let st_run: AgentClientState = state.clone();
    let on_run = move |_: &Event| {
        let cmd: String = normalize_computer_use_command(cmd_sig.get_untracked().as_str());
        let _: bool = st_run.dispatch_plugin_command_in_workbench(&cmd);
    };
    let inspect_btn: NodeId = view! {
        EuvButton {
            label: t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_INSPECT).to_string()
            tokens: live_tok
            small()
            on_click: on_run
        }
    };
    let cmd_input: NodeId = view! {
        EuvInput {
            value: cmd_sig
            placeholder: t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_PLACEHOLDER).to_string()
            trailing: inspect_btn
            tokens: live_tok
        }
    };
    let st_apps: AgentClientState = state.clone();
    let on_list_apps = move |_: &Event| {
        let _: bool = st_apps.dispatch_plugin_command_in_workbench(PUI_CMD_COMPUTER_APPS);
    };
    let apps_btn: NodeId = view! {
        EuvButton {
            label: t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_LIST_APPS).to_string()
            tokens: live_tok
            secondary()
            small()
            on_click: on_list_apps
        }
    };
    let st_tree: AgentClientState = state.clone();
    let on_fg_tree = move |_: &Event| {
        let _: bool = st_tree.dispatch_plugin_command_in_workbench(PUI_CMD_COMPUTER_TREE);
    };
    let tree_btn: NodeId = view! {
        EuvButton {
            label: t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_FOREGROUND).to_string()
            tokens: live_tok
            outline()
            small()
            on_click: on_fg_tree
        }
    };
    let quick_actions: NodeId = if Context::current().get_platform() == PlatformKind::MacOs {
        let st_perm: AgentClientState = state.clone();
        let perm_btn: NodeId = view! {
            EuvButton {
                label: t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_A11Y_SETTINGS).to_string()
                tokens: live_tok
                outline()
                small()
                on_click: move |_: &Event| {
                    let status: ComputerUsePermissionStatus =
                    ComputerUsePlugin::request_permissions();
                    let url: &str = ComputerUsePlugin::recommended_settings_url(status);
                    let _: Result<(), String> = st_perm.open_external_url(url);
                }
            }
        };
        view! {
            EuvActionRow {
                { apps_btn }
                { tree_btn }
                { perm_btn }
            }
        }
    } else {
        view! {
            EuvActionRow {
                { apps_btn }
                { tree_btn }
            }
        }
    };
    let output_stream: NodeId = mount_plugin_output_stream(
        state,
        plugin_id,
        default_blocks,
        t(cu_loc, I18N_KEY_WORKBENCH_COMPUTER_USE_EMPTY_HINT),
        gap_px,
        live_tok,
    );
    let body_children: Vec<NodeId> = vec![header_row, cmd_input, quick_actions, output_stream];
    mount_minimal_plugin_scroll_stage(state, body_children, live_tok)
}

/// Maps a [`FaultOrigin`] variant to its concise human-readable diagnostic badge label.
///
/// # Arguments
///
/// - `FaultOrigin` - Intercepted fault origin phase.
///
/// # Returns
///
/// - `&'static str` - Human-readable badge label for the fault phase.
#[must_use]
fn error_boundary_fault_origin_label(origin: FaultOrigin) -> &'static str {
    match origin {
        FaultOrigin::ComponentMount => EB_FALLBACK_ORIGIN_MOUNT,
        FaultOrigin::ReactiveEffect => EB_FALLBACK_ORIGIN_EFFECT,
        FaultOrigin::UserCallback => EB_FALLBACK_ORIGIN_EVENT,
        FaultOrigin::RenderHook => EB_FALLBACK_ORIGIN_PAINT,
        FaultOrigin::DispatcherTask => EB_FALLBACK_ORIGIN_DISPATCHER,
        FaultOrigin::AssetLoader => EB_FALLBACK_ORIGIN_ASSET,
    }
}

/// Computes the top clearance in logical pixels for a faulted Chat `PluginView` error-boundary fallback so it renders cleanly below the floating workspace header.
///
/// # Arguments
///
/// - `Size` - Active logical viewport dimensions.
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host platform.
/// - `PlatformKind` - Active host platform kind.
///
/// # Returns
///
/// - `f32` - Top padding in logical pixels clearing the floating workspace header.
#[must_use]
pub(crate) fn compute_chat_error_boundary_top_clearance(
    vp: Size,
    safe: SafeAreaInsets,
    platform: PlatformKind,
) -> f32 {
    let vp_mode: WorkspaceViewportMode = AgentClientState::classify_viewport(vp.get_width());
    let (hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(vp, safe, vp_mode, false, platform);
    let min_hdr: f32 = safe.get_top().max(0.0) + EB_FALLBACK_CHAT_HEADER_MIN_TOP_CLEARANCE_PX;
    hdr_h.max(min_hdr) + SPACE_MD
}

/// Computes the top clearance in logical pixels for the outer `workspace_boundary` fallback so it never clips behind macOS window traffic lights or hardware top safe-area cutouts.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host platform.
///
/// # Returns
///
/// - `f32` - Top padding in logical pixels clearing traffic lights and top safe areas.
#[must_use]
pub(crate) fn compute_workspace_error_boundary_top_clearance(safe: SafeAreaInsets) -> f32 {
    safe.get_top()
        .max(0.0)
        .max(EB_FALLBACK_WORKSPACE_MIN_TOP_CLEARANCE_PX)
        + SPACE_MD
}

/// Mounts a scrollable, top-chrome-cleared WCAG error-boundary fallback card preserving Retry/Reset controls and collapsible diagnostics without clipping under headers or window controls.
///
/// # Arguments
///
/// - `&FaultRecord` - Latest intercepted fault record.
/// - `ErrorBoundaryTelemetry` - Cumulative boundary fault and recovery telemetry.
/// - `ErrorBoundaryRetryHandle` - Handle enabling retry or circuit-breaker reset.
/// - `ThemeTokens` - Base design tokens resolved against the active live theme.
/// - `f32` - Top clearance padding in logical pixels above the alert card.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable fallback container node handle.
#[must_use]
pub(crate) fn mount_safe_error_boundary_fallback(
    record: &FaultRecord,
    telemetry: ErrorBoundaryTelemetry,
    retry: ErrorBoundaryRetryHandle,
    base_tokens: ThemeTokens,
    top_clearance: f32,
) -> NodeId {
    let live_tokens: ThemeTokens = UiThemeState::live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live_tokens.get_palette();
    let geometry: ThemeGeometry = live_tokens.get_geometry();
    let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
    let muted_surf: SurfaceColors = palette.surface(SurfaceRole::Muted);
    let is_tripped: bool = retry.is_tripped();
    let accent_color: Color = if is_tripped {
        palette.get_destructive()
    } else {
        palette.get_warning()
    };
    let origin_text: &'static str = error_boundary_fault_origin_label(record.get_origin());
    let i18n_err: UiI18nStrings = UiI18nStrings::current();
    let title_text: String = if is_tripped {
        EB_FALLBACK_TITLE_TRIPPED.to_string()
    } else {
        i18n_err.get_error_title().to_string()
    };
    let subtitle_text: &'static str = if is_tripped {
        EB_FALLBACK_SUBTITLE_TRIPPED
    } else {
        EB_FALLBACK_SUBTITLE_ISOLATED
    };
    let action_label: String = if is_tripped {
        i18n_err.get_error_reset().to_string()
    } else {
        i18n_err.get_error_retry().to_string()
    };
    let a11y_label: String = format!(
        "{EB_FALLBACK_A11Y_PREFIX}{} ({origin_text})",
        record.get_scope()
    );
    let details_open: Signal<bool> = Signal::new(false);
    let safe_bottom: f32 = Context::current()
        .get_safe_area()
        .get_untracked()
        .get_bottom()
        .max(0.0);
    let wrapper_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
        Space::Padding(Edges::new(top_clearance.max(SPACE_MD), SPACE_MD, SPACE_MD + safe_bottom, SPACE_MD))
        Paint::Background(palette.get_background())
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Flex::Shrink(FlexFactor::None)
        Paint::Background(card_surf.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), accent_color.multiply_alpha(0.55)))
        Paint::Radius(Length::Number(geometry.get_radius_lg()))
        Layout::Overflow(Overflow::Hidden)
    };
    let accent_bar_style: Style = style! {
        Width::Size(Length::Number(EB_FALLBACK_ACCENT_BAR_W_PX))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(accent_color)
    };
    let body_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(SPACE_SM))
        Width::Min(Length::Number(0.0))
    };
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(15.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(card_surf.get_fg())
        Text::Overflow(TextOverflow::Wrap)
    };
    let subtitle_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Color(palette.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let msg_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(SPACE_SM))
        Paint::Background(muted_surf.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
    };
    let msg_text_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(card_surf.get_fg())
        Text::Overflow(TextOverflow::Wrap)
    };
    let details_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let actions_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let badge_tone: EuvTone = if is_tripped {
        EuvTone::Destructive
    } else {
        EuvTone::Warning
    };
    let origin_badge: NodeId =
        EuvBadge::new(origin_text.to_string(), badge_tone, live_tokens).mount();
    let scope_badge: NodeId = EuvBadge::new(
        format!("{} #{}", record.get_scope(), record.get_sequence()),
        EuvTone::Neutral,
        live_tokens,
    )
    .mount();
    let retry_for_btn: ErrorBoundaryRetryHandle = retry;
    let on_action_click = move |_: &Event| {
        if is_tripped {
            let _: bool = retry_for_btn.reset_all();
        } else {
            let _: bool = retry_for_btn.retry();
        }
    };
    let action_variant: EuvButtonVariant = if is_tripped {
        EuvButtonVariant::Destructive
    } else {
        EuvButtonVariant::Primary
    };
    let retry_btn: NodeId = EuvButton::new(action_label, live_tokens)
        .variant(action_variant)
        .size(EuvButtonSize::Small)
        .on_click(on_action_click)
        .mount();
    let on_toggle_details = move |_: &Event| {
        let next_open: bool = !details_open.get_untracked();
        let _: bool = details_open.set(next_open);
    };
    let details_btn_host: NodeId = view! {
        row {}
    };
    let mut ctx: Context = Context::current();
    ctx.bind_children(details_btn_host, move || -> Vec<NodeId> {
        let label: &'static str = if details_open.get() {
            EB_FALLBACK_DETAILS_HIDE
        } else {
            EB_FALLBACK_DETAILS_SHOW
        };
        let toggle_btn: NodeId = EuvButton::new(label.to_string(), live_tokens)
            .variant(EuvButtonVariant::Outline)
            .size(EuvButtonSize::Small)
            .on_click(on_toggle_details)
            .mount();
        vec![toggle_btn]
    });
    let details_summary: String = format!(
        "scope={} · phase={} · seq=#{} · faults={} (consecutive={}) · recoveries={} · ts={}ms",
        record.get_scope(),
        origin_text,
        record.get_sequence(),
        telemetry.get_total_faults(),
        telemetry.get_consecutive_faults(),
        telemetry.get_recoveries(),
        record.get_timestamp_ms(),
    );
    let details_host: NodeId = view! {
        column {
            style: details_host_style
        }
    };
    let details_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(SPACE_SM))
        Paint::Background(muted_surf.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
    };
    let details_text_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    ctx.bind_children(details_host, move || -> Vec<NodeId> {
        if !details_open.get() {
            return Vec::new();
        }
        let line: String = details_summary.clone();
        let panel: NodeId = view! {
            column {
                style: details_box_style
                text {
                    style: details_text_style
                    { line }
                }
            }
        };
        vec![panel]
    });
    let error_msg: String = record.get_message().clone();
    view! {
        column {
            style: wrapper_style
            row {
                style: card_style
                role: A11yRole::Alert
                a11y_label: a11y_label
                a11y_live_region: A11yLiveRegion::Assertive
                column {
                    style: accent_bar_style
                    a11y_hidden: true
                }
                column {
                    style: body_style
                    row {
                        style: header_row_style
                        { origin_badge }
                        { scope_badge }
                    }
                    text {
                        style: title_style
                        { title_text }
                    }
                    text {
                        style: subtitle_style
                        { subtitle_text }
                    }
                    column {
                        style: msg_box_style
                        text {
                            style: msg_text_style
                            { error_msg }
                        }
                    }
                    { details_host }
                    row {
                        style: actions_row_style
                        { retry_btn }
                        { details_btn_host }
                    }
                }
            }
        }
    }
}
