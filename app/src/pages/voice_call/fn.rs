use super::*;

/// Formats whole call elapsed seconds into zero-padded `MM:SS` text.
///
/// # Arguments
///
/// - `u64` - Elapsed call duration in whole seconds.
///
/// # Returns
///
/// - `String` - Formatted timer string (`"00:00"`).
#[must_use]
fn format_voice_call_elapsed(elapsed_secs: u64) -> String {
    let mins: u64 = elapsed_secs / 60;
    let secs: u64 = elapsed_secs % 60;
    format!("{mins:02}:{secs:02}")
}

/// Resolves the semantic orb base color for a [`VoiceCallState`] strictly from [`ThemePalette`].
///
/// # Arguments
///
/// - `VoiceCallState` - Current voice call lifecycle state.
/// - `ThemePalette` - Active theme palette.
///
/// # Returns
///
/// - `Color` - Theme-tokenized primary orb color.
#[must_use]
fn resolve_voice_call_orb_color(state: VoiceCallState, pal: ThemePalette) -> Color {
    match state {
        VoiceCallState::Listening | VoiceCallState::Speaking | VoiceCallState::Connecting => {
            pal.get_primary()
        }
        VoiceCallState::Transcribing | VoiceCallState::Thinking => pal.get_warning(),
        VoiceCallState::Error => pal.get_destructive(),
        VoiceCallState::Muted | VoiceCallState::Inactive => pal.get_muted_foreground(),
    }
}

/// Selects a calm, bounded single-stream borderless live caption from the active [`VoiceCallSnapshot`].
///
/// # Arguments
///
/// - `&VoiceCallSnapshot` - Current live voice call snapshot.
///
/// # Returns
///
/// - `(String, bool)` - Tuple of `(caption_text, is_muted_placeholder)`.
#[must_use]
fn resolve_live_voice_caption(snap: &VoiceCallSnapshot) -> (String, bool) {
    let call_state: VoiceCallState = snap.get_state();
    let raw_text: &str = if call_state == VoiceCallState::Muted {
        return (VCALL_MUTED_CAPTION.to_string(), true);
    } else if call_state == VoiceCallState::Speaking && !snap.get_ai_transcript().trim().is_empty()
    {
        snap.get_ai_transcript().trim()
    } else if call_state == VoiceCallState::Listening
        && !snap.get_interim_transcript().trim().is_empty()
    {
        snap.get_interim_transcript().trim()
    } else if !snap.get_ai_transcript().trim().is_empty() {
        snap.get_ai_transcript().trim()
    } else if !snap.get_user_transcript().trim().is_empty() {
        snap.get_user_transcript().trim()
    } else if !snap.get_status_hint().trim().is_empty() && !snap.get_models_ready() {
        snap.get_status_hint().trim()
    } else {
        return (VCALL_EMPTY_CAPTION.to_string(), true);
    };
    let char_count: usize = raw_text.chars().count();
    if char_count <= VCALL_CAPTION_MAX_CHARS {
        (raw_text.to_string(), false)
    } else {
        let skip: usize = char_count.saturating_sub(VCALL_CAPTION_MAX_CHARS);
        let tail: String = raw_text.chars().skip(skip).collect();
        (format!("…{}", tail.trim_start()), false)
    }
}

/// Paints the fluid full-screen GPU Voice Orb with proportionally bounded concentric halo rings, luminous core, and subtle radial energy shimmer.
///
/// # Arguments
///
/// - `VoiceCallState` - Active call state controlling orb color semantics.
/// - `f32` - Normalized scalar audio RMS energy (`0.0..=1.0`).
/// - `&[f32]` - Normalized audio spectrum levels (`0.0..=1.0`).
/// - `bool` - Whether reduced-motion mode is enabled.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `&mut DisplayList` - Target GPU display list.
/// - `ThemeTokens` - Base theme tokens remapped live on every paint.
fn draw_voice_call_orb(
    state: VoiceCallState,
    energy: f32,
    bars: &[f32],
    reduced_motion: bool,
    bounds: Rect,
    dl: &mut DisplayList,
    base_tok: ThemeTokens,
) {
    let live_tok: ThemeTokens = live_tokens_untracked(base_tok);
    let pal: ThemePalette = live_tok.get_palette();
    let orb_color: Color = resolve_voice_call_orb_color(state, pal);
    let avg_bar: f32 = if bars.is_empty() {
        0.0
    } else {
        bars.iter().copied().sum::<f32>() / (bars.len() as f32)
    };
    let eff_energy: f32 = if reduced_motion {
        0.16
    } else {
        energy.max(avg_bar).clamp(0.0, 1.0)
    };
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let max_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.5 - 4.0).max(24.0);
    let base_r: f32 = max_r * 0.44;
    let ring_outer_r: f32 = (base_r + max_r * (0.28 + eff_energy * 0.26)).min(max_r);
    let ring_mid_r: f32 = (base_r + max_r * (0.16 + eff_energy * 0.16)).min(ring_outer_r - 2.0);
    let ring_inner_r: f32 = (base_r + max_r * (0.07 + eff_energy * 0.08)).min(ring_mid_r - 2.0);
    let center: Point = Point::new(cx, cy);
    dl.push(DrawCommand::Circle {
        center,
        radius: ring_outer_r,
        color: orb_color.with_alpha(22),
    });
    dl.push(DrawCommand::Circle {
        center,
        radius: ring_mid_r,
        color: orb_color.with_alpha(44),
    });
    dl.push(DrawCommand::Circle {
        center,
        radius: ring_inner_r,
        color: orb_color.with_alpha(84),
    });
    dl.push(DrawCommand::Circle {
        center,
        radius: base_r,
        color: orb_color,
    });
    let core_glow: Color = blend_over(pal.get_card().with_alpha(96), orb_color);
    dl.push(DrawCommand::Circle {
        center: Point::new(cx - base_r * 0.18, cy - base_r * 0.18),
        radius: base_r * 0.44,
        color: core_glow.with_alpha(118),
    });
}

/// Mounts one tactile circular phone-call icon button (`56px` side control or `64px` red Hang Up) with identical `Radius(RADIUS_PILL)` across idle and hover states.
///
/// # Arguments
///
/// - `&'static str` - Vector icon lookup key painted centered inside the circular button.
/// - `&str` - Accessible screen-reader and automation label.
/// - `f32` - Circular button diameter in logical pixels.
/// - `f32` - Centered vector icon edge dimension in logical pixels.
/// - `(bool, bool)` - Tuple of `(destructive, active)` visual emphasis flags.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted circular phone-call icon button handle.
#[must_use]
fn mount_voice_call_circle_btn<F>(
    icon_key: &'static str,
    a11y_label: &str,
    diameter_px: f32,
    icon_px: f32,
    emphasis: (bool, bool),
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let (destructive, active): (bool, bool) = emphasis;
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (idle_bg, hover_bg, border_col): (Color, Color, Color) = if destructive {
        let bg: Color = pal.get_destructive();
        let hover: Color = blend_over(pal.get_foreground().with_alpha(26), bg);
        (bg, hover, bg)
    } else if active {
        let bg: Color = pal.get_primary();
        let hover: Color = blend_over(pal.get_foreground().with_alpha(24), bg);
        (bg, hover, bg)
    } else {
        let bg: Color = pal.get_card();
        let hover: Color = pal.get_muted();
        (bg, hover, pal.get_border())
    };
    let icon_style: Style = style! {
        Width(Length::Px(icon_px))
        Height(Length::Px(icon_px))
        FlexShrink(0.0)
        PointerEvents::None
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
        let mapped: Color = if destructive {
            lp.readable_foreground_with(lp.get_destructive_foreground(), lp.get_destructive())
        } else if active {
            lp.readable_foreground_with(lp.get_primary_foreground(), lp.get_primary())
        } else {
            lp.readable_foreground_with(lp.get_foreground(), lp.get_card())
        };
        draw_exquisite_icon_by_key(icon_key, bounds, dl, mapped);
    };
    let btn_style: Style = style! {
        Width(Length::Px(diameter_px))
        Height(Length::Px(diameter_px))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Background(idle_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
        CursorIcon::Pointer
        FlexShrink(0.0)
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    let a11y_owned: String = a11y_label.to_string();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click
            canvas {
                style: icon_style
                painter: paint_icon
            }
        }
    };
    let ctx: Context = current_context();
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

/// Mounts a quiet pill CTA button for downloading missing local voice models directly on the call screen.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click callback initiating background model download.
///
/// # Returns
///
/// - `NodeId` - Mounted quiet download pill button handle.
#[must_use]
fn mount_voice_call_download_pill<F>(tokens: ThemeTokens, on_click: F) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let bg: Color = pal.get_card();
    let hover_bg: Color = pal.get_muted();
    let border_col: Color = pal.get_border();
    let fg: Color = pal.readable_foreground_with(pal.get_primary(), bg);
    let lbl_style: Style = style! {
        FontSize(12.5)
        FontWeight::Medium
        TextColor(fg)
        PointerEvents::None
    };
    let pill_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(32.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Padding(Edges::symmetric(0.0, 14.0))
        Background(bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
        CursorIcon::Pointer
        FlexShrink(0.0)
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    let btn: NodeId = view! {
        row {
            style: pill_style
            role: A11yRole::Button
            a11y_label: VCALL_BTN_DOWNLOAD_MODELS.to_string()
            on_click: on_click
            text {
                style: lbl_style
                { VCALL_BTN_DOWNLOAD_MODELS }
            }
        }
    };
    let ctx: Context = current_context();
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

/// Mounts the radical minimalist full-screen edge-to-edge native phone Voice Call interface with 3 calm zones: centered caller header (`Euv Agent` + `State · MM:SS`), fluid GPU Voice Orb + borderless caption, and 3 circular phone controls (`Mute`, `Hang Up`, `Interrupt`/`Send`).
///
/// # Arguments
///
/// - `Signal<VoiceCallSnapshot>` - Reactive live voice call snapshot driving orb, timer, state, and caption.
/// - `(FM, FF, FI)` - Tuple of `(on_toggle_mute, on_flush_utterance, on_interrupt)` callbacks.
/// - `(FE, FD)` - Tuple of `(on_end_call, on_download_models)` callbacks.
/// - `(FMode, FB, FC)` - Reserved tuning callbacks kept for API stability (`Turbo` + `Auto Barge-In` stay active under the hood).
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether reduced-motion mode is enabled.
///
/// # Returns
///
/// - `NodeId` - Mounted full-screen Voice Call surface handle.
#[must_use]
pub fn mount_voice_call_overlay<FM, FF, FI, FE, FD, FMode, FB, FC>(
    snapshot_sig: Signal<VoiceCallSnapshot>,
    speech_actions: (FM, FF, FI),
    session_actions: (FE, FD),
    _tuning_actions: (FMode, FB, FC),
    tokens: ThemeTokens,
    reduced_motion: bool,
) -> NodeId
where
    FM: Fn(&UiEvent) + 'static,
    FF: Fn(&UiEvent) + 'static,
    FI: Fn(&UiEvent) + 'static,
    FE: Fn(&UiEvent) + 'static,
    FD: Fn(&UiEvent) + 'static,
    FMode: Fn(VoiceEndpointingMode) + 'static,
    FB: Fn(&UiEvent) + 'static,
    FC: Fn(&UiEvent) + 'static,
{
    let (on_mute_raw, on_flush_raw, on_interrupt_raw): (FM, FF, FI) = speech_actions;
    let (on_end_raw, on_download_raw): (FE, FD) = session_actions;
    let on_mute: Rc<FM> = Rc::new(on_mute_raw);
    let on_flush: Rc<FF> = Rc::new(on_flush_raw);
    let on_interrupt: Rc<FI> = Rc::new(on_interrupt_raw);
    let on_end: Rc<FE> = Rc::new(on_end_raw);
    let on_download: Rc<FD> = Rc::new(on_download_raw);
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pal: ThemePalette = init_tok.get_palette();
    let compute_pad = |safe: SafeAreaInsets| -> Edges {
        Edges::new(
            safe.get_top().max(0.0) + SPACE_LG,
            safe.get_right().max(0.0) + SPACE_LG,
            safe.get_bottom().max(0.0) + SPACE_LG,
            safe.get_left().max(0.0) + SPACE_LG,
        )
    };
    let build_call_zones = move || -> Vec<NodeId> {
        let snap: VoiceCallSnapshot = snapshot_sig.get();
        let vp: Size = vp_sig.get();
        let live_tok: ThemeTokens = use_live_tokens(init_tok);
        let pal: ThemePalette = live_tok.get_palette();
        let call_state: VoiceCallState = snap.get_state();
        let is_short_screen: bool = vp.get_height() <= VCALL_COMPACT_HEIGHT_BP_PX;
        let orb_edge: f32 = if is_short_screen {
            VCALL_ORB_STAGE_COMPACT_PX
        } else {
            VCALL_ORB_STAGE_PX
        };
        let timer_text: String = format_voice_call_elapsed(snap.get_elapsed_secs());
        let subtitle_text: String = format!("{} · {timer_text}", call_state.display_label());
        let title_style: Style = style! {
            FontSize(22.0)
            FontWeight::SemiBold
            TextColor(pal.get_foreground())
            TextAlign::Center
        };
        let sub_style: Style = style! {
            FontFamily::Monospace
            FontSize(13.0)
            FontWeight::Medium
            TextColor(pal.get_muted_foreground())
            TextAlign::Center
        };
        let top_zone_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            AlignItems::Center
            Gap(6.0)
            FlexShrink(0.0)
        };
        let top_zone: NodeId = view! {
            column {
                style: top_zone_style
                text {
                    style: title_style
                    { VCALL_TITLE }
                }
                text {
                    style: sub_style
                    { subtitle_text }
                }
            }
        };
        let energy: f32 = snap.get_energy_level();
        let bars_owned: Vec<f32> = snap.get_waveform_bars().clone();
        let orb_canvas_style: Style = style! {
            Width(Length::Px(orb_edge))
            Height(Length::Px(orb_edge))
            MaxWidth(Length::Percent(100.0))
            FlexShrink(0.0)
        };
        let paint_orb = move |bounds: Rect, dl: &mut DisplayList| {
            draw_voice_call_orb(
                call_state,
                energy,
                &bars_owned,
                reduced_motion,
                bounds,
                dl,
                live_tok,
            );
        };
        let (caption_text, is_placeholder): (String, bool) = resolve_live_voice_caption(&snap);
        let caption_color: Color = if is_placeholder {
            pal.get_muted_foreground()
        } else {
            pal.get_foreground()
        };
        let caption_style: Style = style! {
            Width(Length::Percent(100.0))
            MaxWidth(Length::Px(VCALL_CAPTION_MAX_WIDTH_PX))
            FontSize(14.5)
            LineHeight(1.45)
            TextColor(caption_color)
            TextAlign::Center
            TextOverflow::Wrap
        };
        let center_zone_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinHeight(Length::Px(0.0))
            FlexDirection::Column
            AlignItems::Center
            JustifyContent::Center
            Gap(SPACE_MD)
            Padding(Edges::symmetric(SPACE_SM, 0.0))
        };
        let download_opt: Option<NodeId> = if !snap.get_models_ready() {
            let cb_dl: Rc<FD> = Rc::clone(&on_download);
            Some(mount_voice_call_download_pill(
                live_tok,
                move |ev: &UiEvent| {
                    cb_dl(ev);
                },
            ))
        } else {
            None
        };
        let center_zone: NodeId = view! {
            column {
                style: center_zone_style
                canvas {
                    style: orb_canvas_style
                    role: A11yRole::Image
                    a11y_label: VCALL_A11Y_ORB.to_string()
                    painter: paint_orb
                }
                text {
                    style: caption_style
                    { caption_text }
                }
            }
        };
        if let Some(dl_pill) = download_opt {
            let ctx_dl: Context = current_context();
            ctx_dl.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.append_child(center_zone, dl_pill);
                },
                (),
            );
        }
        let is_muted: bool = snap.get_muted();
        let mute_icon: &'static str = if is_muted {
            ICON_KEY_MIC_OFF
        } else {
            ICON_KEY_VOICE
        };
        let cb_mute: Rc<FM> = Rc::clone(&on_mute);
        let mute_btn: NodeId = mount_voice_call_circle_btn(
            mute_icon,
            VCALL_A11Y_MUTE,
            VCALL_SIDE_BTN_PX,
            VCALL_SIDE_ICON_PX,
            (false, is_muted),
            live_tok,
            move |ev: &UiEvent| cb_mute(ev),
        );
        let cb_end: Rc<FE> = Rc::clone(&on_end);
        let hangup_btn: NodeId = mount_voice_call_circle_btn(
            ICON_KEY_PHONE_OFF,
            VCALL_A11Y_END_CALL,
            VCALL_HANGUP_BTN_PX,
            VCALL_HANGUP_ICON_PX,
            (true, false),
            live_tok,
            move |ev: &UiEvent| cb_end(ev),
        );
        let is_speaking: bool = call_state == VoiceCallState::Speaking;
        let cb_int: Rc<FI> = Rc::clone(&on_interrupt);
        let cb_flush: Rc<FF> = Rc::clone(&on_flush);
        let right_btn: NodeId = if is_speaking {
            mount_voice_call_circle_btn(
                ICON_KEY_VOLUME,
                VCALL_A11Y_INTERRUPT,
                VCALL_SIDE_BTN_PX,
                VCALL_SIDE_ICON_PX,
                (false, true),
                live_tok,
                move |ev: &UiEvent| cb_int(ev),
            )
        } else {
            mount_voice_call_circle_btn(
                ICON_KEY_SEND,
                VCALL_A11Y_FLUSH,
                VCALL_SIDE_BTN_PX,
                VCALL_SIDE_ICON_PX,
                (false, false),
                live_tok,
                move |ev: &UiEvent| cb_flush(ev),
            )
        };
        let slot_style: Style = style! {
            Width(Length::Px(VCALL_HANGUP_BTN_PX))
            Height(Length::Px(VCALL_HANGUP_BTN_PX))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::Center
            FlexShrink(0.0)
        };
        let bottom_dock_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::Center
            Gap(SPACE_LG)
            Padding(Edges::new(SPACE_SM, 0.0, SPACE_XS, 0.0))
            FlexShrink(0.0)
        };
        let bottom_dock: NodeId = view! {
            row {
                style: bottom_dock_style
                row {
                    style: slot_style
                    { mute_btn }
                }
                row {
                    style: slot_style
                    { hangup_btn }
                }
                row {
                    style: slot_style
                    { right_btn }
                }
            }
        };
        vec![top_zone, center_zone, bottom_dock]
    };
    let root_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        JustifyContent::SpaceBetween
        AlignItems::Center
        Padding(compute_pad(init_safe))
        Background(init_pal.get_background())
        Overflow::Hidden
    };
    let root: NodeId = view! {
        column {
            style: root_style
            role: A11yRole::Group
            a11y_label: VCALL_OVERLAY_A11Y.to_string()
            bind_children: build_call_zones
        }
    };
    let ctx: Context = current_context();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(init_tok);
            if prev_theme_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let bg: Color = live_tok.get_palette().get_background();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg));
                        tree.mark_dirty(root, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = compute_pad(safe);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_theme_owned(tree, &[root]);
            tree.attach_scope(root, safe_scope);
        },
        (),
    );
    root
}
