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
        VoiceCallState::Transcribing | VoiceCallState::Thinking => EuvTone::Warning.colors(pal).0,
        VoiceCallState::Error => pal.get_destructive(),
        VoiceCallState::Muted | VoiceCallState::Inactive => pal.get_muted_foreground(),
    }
}

/// Maps a [`VoiceCallState`] to its header status [`EuvTone`].
///
/// # Arguments
///
/// - `VoiceCallState` - Current voice call lifecycle state.
///
/// # Returns
///
/// - `EuvTone` - Semantic badge tone.
#[must_use]
fn resolve_voice_call_badge_tone(state: VoiceCallState) -> EuvTone {
    match state {
        VoiceCallState::Listening | VoiceCallState::Speaking => EuvTone::Primary,
        VoiceCallState::Transcribing | VoiceCallState::Thinking | VoiceCallState::Connecting => {
            EuvTone::Warning
        }
        VoiceCallState::Error => EuvTone::Destructive,
        VoiceCallState::Muted | VoiceCallState::Inactive => EuvTone::Neutral,
    }
}

/// Paints the custom-drawn animated GPU Voice Orb (concentric soft-alpha halo rings + luminous core) and symmetrical 24-bar real-time waveform visualizer.
///
/// # Arguments
///
/// - `VoiceCallState` - Active call state controlling orb color semantics.
/// - `f32` - Normalized scalar audio RMS energy (`0.0..=1.0`).
/// - `&[f32]` - Normalized 24-bar audio spectrum levels (`0.0..=1.0`).
/// - `bool` - Whether reduced-motion mode is enabled (freezes halo expansion calmly).
/// - `Rect` - Canvas bounds in logical pixels.
/// - `&mut DisplayList` - Target GPU display list.
/// - `ThemeTokens` - Base theme tokens remapped live on every paint.
fn draw_voice_call_orb_and_waveform(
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
    let clamped_energy: f32 = if reduced_motion {
        0.18
    } else {
        energy.clamp(0.0, 1.0)
    };
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let orb_cy: f32 = bounds.get_y() + bounds.get_height() * 0.36;
    let base_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.165).clamp(24.0, 40.0);
    let ring_outer_r: f32 = base_r + 22.0 + clamped_energy * 26.0;
    let ring_mid_r: f32 = base_r + 12.0 + clamped_energy * 15.0;
    let ring_inner_r: f32 = base_r + 5.0 + clamped_energy * 7.0;
    let center: Point = Point::new(cx, orb_cy);
    dl.push(DrawCommand::Circle {
        center,
        radius: ring_outer_r,
        color: orb_color.with_alpha(26),
    });
    dl.push(DrawCommand::Circle {
        center,
        radius: ring_mid_r,
        color: orb_color.with_alpha(48),
    });
    dl.push(DrawCommand::Circle {
        center,
        radius: ring_inner_r,
        color: orb_color.with_alpha(86),
    });
    dl.push(DrawCommand::Circle {
        center,
        radius: base_r,
        color: orb_color,
    });
    let core_glow: Color = blend_over(pal.get_card().with_alpha(90), orb_color);
    dl.push(DrawCommand::Circle {
        center: Point::new(cx - base_r * 0.18, orb_cy - base_r * 0.18),
        radius: base_r * 0.44,
        color: core_glow.with_alpha(110),
    });
    let bar_count: usize = VOICE_CALL_WAVEFORM_BARS;
    let wave_w: f32 = (bounds.get_width() - 28.0).max(120.0);
    let wave_x0: f32 = bounds.get_x() + (bounds.get_width() - wave_w) * 0.5;
    let wave_cy: f32 = bounds.get_y() + bounds.get_height() * 0.84;
    let max_bar_h: f32 = (bounds.get_height() * 0.24).clamp(24.0, 56.0);
    let slot_w: f32 = wave_w / (bar_count as f32);
    let bar_w: f32 = (slot_w * 0.54).clamp(3.0, 7.0);
    let bar_r: f32 = bar_w * 0.5;
    let inactive_bar_col: Color = pal.get_border();
    for idx in 0..bar_count {
        let raw_lvl: f32 = bars.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        let dist_center: f32 =
            ((idx as f32 + 0.5) - (bar_count as f32 * 0.5)).abs() / (bar_count as f32 * 0.5);
        let bell_weight: f32 = (1.0 - dist_center * 0.48).clamp(0.42, 1.0);
        let eff_lvl: f32 = if reduced_motion {
            (0.18 + raw_lvl * 0.35) * bell_weight
        } else {
            (0.12 + raw_lvl * 0.88) * bell_weight
        };
        let bar_h: f32 = (max_bar_h * eff_lvl).max(5.0);
        let bx: f32 = wave_x0 + (idx as f32) * slot_w + (slot_w - bar_w) * 0.5;
        let by: f32 = wave_cy - bar_h * 0.5;
        let bar_col: Color = if raw_lvl > 0.04 || state == VoiceCallState::Speaking {
            orb_color.with_alpha(210)
        } else {
            inactive_bar_col
        };
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(bx, by, bar_w, bar_h),
            color: bar_col,
            radius: CornerRadius::all(bar_r),
            border: Border::default(),
        });
    }
}

/// Mounts a tactile circular/pill control button for the Voice Call dock with strictly matching `Radius(RADIUS_PILL)` across idle and hover states.
///
/// # Arguments
///
/// - `&str` - Visible concise button label.
/// - `&str` - Accessible screen-reader / automation label.
/// - `bool` - Whether to style as bold destructive call-end action.
/// - `bool` - Whether the button is currently toggled active.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted tactile call control pill button handle.
#[must_use]
fn mount_voice_call_control_btn<F>(
    label: &str,
    a11y_label: &str,
    destructive: bool,
    active: bool,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&UiEvent) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let idle_bg: Color = if destructive {
        pal.get_destructive()
    } else if active {
        pal.get_accent()
    } else {
        pal.get_card()
    };
    let hover_bg: Color = if destructive {
        blend_over(pal.get_foreground().with_alpha(28), pal.get_destructive())
    } else if active {
        blend_over(pal.get_primary().with_alpha(28), pal.get_accent())
    } else {
        pal.get_muted()
    };
    let border_col: Color = if destructive {
        pal.get_destructive()
    } else if active {
        pal.get_primary()
    } else {
        pal.get_border()
    };
    let fg_col: Color = if destructive {
        pal.readable_foreground_with(pal.get_destructive_foreground(), idle_bg)
    } else {
        pal.readable_foreground_with(pal.get_foreground(), idle_bg)
    };
    let lbl_style: Style = style! {
        FontSize(12.5)
        FontWeight::SemiBold
        TextColor(fg_col)
        PointerEvents::None
    };
    let btn_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(VCALL_CTRL_BTN_HEIGHT_PX))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Padding(Edges::symmetric(0.0, 16.0))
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
    let lbl_owned: String = label.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click
            text {
                style: lbl_style
                { lbl_owned }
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

/// Mounts the custom-drawn full-featured GPU Voice Call interface with live status header, animated orb + 24-bar waveform, dual-stream STT/TTS captions, open-source model readiness CTA, and tactile circular call controls.
///
/// # Arguments
///
/// - `Signal<VoiceCallSnapshot>` - Reactive live voice call snapshot driving orb, waveform, timer, and captions.
/// - `(FMute, FFlush, FInterrupt)` - Tuple of `(on_toggle_mute, on_flush_utterance, on_interrupt)` callbacks.
/// - `(FEnd, FDownload)` - Tuple of `(on_end_call, on_download_models)` callbacks.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether reduced-motion mode is enabled.
///
/// # Returns
///
/// - `NodeId` - Mounted custom GPU Voice Call overlay panel handle.
#[must_use]
pub fn mount_voice_call_overlay<FMute, FFlush, FInterrupt, FEnd, FDownload>(
    snapshot_sig: Signal<VoiceCallSnapshot>,
    speech_actions: (FMute, FFlush, FInterrupt),
    session_actions: (FEnd, FDownload),
    tokens: ThemeTokens,
    reduced_motion: bool,
) -> NodeId
where
    FMute: Fn(&UiEvent) + 'static,
    FFlush: Fn(&UiEvent) + 'static,
    FInterrupt: Fn(&UiEvent) + 'static,
    FEnd: Fn(&UiEvent) + 'static,
    FDownload: Fn(&UiEvent) + 'static,
{
    let (on_mute_raw, on_flush_raw, on_interrupt_raw): (FMute, FFlush, FInterrupt) = speech_actions;
    let (on_end_raw, on_download_raw): (FEnd, FDownload) = session_actions;
    let on_mute: Rc<FMute> = Rc::new(on_mute_raw);
    let on_flush: Rc<FFlush> = Rc::new(on_flush_raw);
    let on_interrupt: Rc<FInterrupt> = Rc::new(on_interrupt_raw);
    let on_end: Rc<FEnd> = Rc::new(on_end_raw);
    let on_download: Rc<FDownload> = Rc::new(on_download_raw);
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let build_call_card = move || -> Vec<NodeId> {
        let snap: VoiceCallSnapshot = snapshot_sig.get();
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let pal: ThemePalette = live_tok.get_palette();
        let geo: ThemeGeometry = live_tok.get_geometry();
        let call_state: VoiceCallState = snap.get_state();
        let state_badge: NodeId = view! {
            EuvBadge {
                label: call_state.display_label().to_string()
                tone: resolve_voice_call_badge_tone(call_state)
                tokens: live_tok
            }
        };
        let timer_text: String = format_voice_call_elapsed(snap.get_elapsed_secs());
        let timer_style: Style = style! {
            FontFamily::Monospace
            FontSize(12.5)
            FontWeight::SemiBold
            TextColor(pal.get_foreground())
            FlexShrink(0.0)
        };
        let header_left_style: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            Gap(SPACE_XS)
            FlexShrink(0.0)
        };
        let stt_pill: NodeId = view! {
            EuvBadge {
                label: snap.get_active_stt_model().clone()
                tone: EuvTone::Neutral
                tokens: live_tok
            }
        };
        let tts_pill: NodeId = view! {
            EuvBadge {
                label: snap.get_active_tts_model().clone()
                tone: EuvTone::Neutral
                tokens: live_tok
            }
        };
        let header_right_style: Style = style! {
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
            Gap(6.0)
            FlexShrink(1.0)
        };
        let header_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
            FlexShrink(0.0)
        };
        let header_row: NodeId = view! {
            row {
                style: header_style
                row {
                    style: header_left_style
                    { state_badge }
                    text {
                        style: timer_style
                        { timer_text }
                    }
                }
                row {
                    style: header_right_style
                    { stt_pill }
                    { tts_pill }
                }
            }
        };
        let energy: f32 = snap.get_energy_level();
        let bars_owned: Vec<f32> = snap.get_waveform_bars().clone();
        let canvas_style: Style = style! {
            Width(Length::Px(VCALL_CANVAS_WIDTH_PX))
            MaxWidth(Length::Percent(100.0))
            Height(Length::Px(VCALL_CANVAS_HEIGHT_PX))
            AlignSelf::Center
            FlexShrink(0.0)
        };
        let paint_orb = move |bounds: Rect, dl: &mut DisplayList| {
            draw_voice_call_orb_and_waveform(
                call_state,
                energy,
                &bars_owned,
                reduced_motion,
                bounds,
                dl,
                live_tok,
            );
        };
        let orb_stage_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            AlignItems::Center
            JustifyContent::Center
            Padding(Edges::symmetric(4.0, 0.0))
            FlexShrink(0.0)
        };
        let orb_stage: NodeId = view! {
            column {
                style: orb_stage_style
                canvas {
                    style: canvas_style
                    painter: paint_orb
                }
            }
        };
        let cap_label_style: Style = style! {
            FontSize(10.5)
            FontWeight::SemiBold
            TextColor(pal.get_muted_foreground())
            FlexShrink(0.0)
        };
        let you_text: String = if snap.get_user_transcript().trim().is_empty() {
            VCALL_EMPTY_YOU.to_string()
        } else {
            snap.get_user_transcript().clone()
        };
        let you_color: Color = if snap.get_user_transcript().trim().is_empty() {
            pal.get_muted_foreground()
        } else {
            pal.get_foreground()
        };
        let you_body_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            LineHeight(1.42)
            TextColor(you_color)
            TextOverflow::Wrap
        };
        let ai_text: String = if snap.get_ai_transcript().trim().is_empty() {
            VCALL_EMPTY_AI.to_string()
        } else {
            snap.get_ai_transcript().clone()
        };
        let ai_color: Color = if snap.get_ai_transcript().trim().is_empty() {
            pal.get_muted_foreground()
        } else {
            pal.get_foreground()
        };
        let ai_body_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            LineHeight(1.42)
            TextColor(ai_color)
            TextOverflow::Wrap
        };
        let queued_count: usize = snap.get_queued_tts_sentences();
        let queue_label: String = format!("{queued_count} {VCALL_QUEUE_SUFFIX}");
        let ai_head_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let cap_div: NodeId = EuvDivider::horizontal(live_tok).mount();
        let caption_card_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(SPACE_XS)
            Padding(Edges::all(SPACE_SM))
            Background(blend_over(pal.get_muted().with_alpha(120), pal.get_card()))
            Border::new(geo.get_border_width(), pal.get_border())
            Radius(geo.get_radius_md())
            FlexShrink(0.0)
        };
        let caption_panel: NodeId = view! {
            column {
                style: caption_card_style
                text {
                    style: cap_label_style
                    { VCALL_CAPTION_YOU }
                }
                text {
                    style: you_body_style
                    { you_text }
                }
                { cap_div }
                row {
                    style: ai_head_style
                    text {
                        style: cap_label_style
                        { VCALL_CAPTION_AI }
                    }
                    if queued_count > 0 {
                        EuvBadge {
                            label: queue_label
                            tone: EuvTone::Primary
                            tokens: live_tok
                        }
                    }
                }
                text {
                    style: ai_body_style
                    { ai_text }
                }
            }
        };
        let mute_lbl: &str = if snap.get_muted() {
            VCALL_BTN_UNMUTE
        } else {
            VCALL_BTN_MUTE
        };
        let cb_mute: Rc<FMute> = Rc::clone(&on_mute);
        let mute_btn: NodeId = mount_voice_call_control_btn(
            mute_lbl,
            VCALL_A11Y_MUTE,
            false,
            snap.get_muted(),
            live_tok,
            move |ev: &UiEvent| cb_mute(ev),
        );
        let cb_flush: Rc<FFlush> = Rc::clone(&on_flush);
        let flush_btn: NodeId = mount_voice_call_control_btn(
            VCALL_BTN_FLUSH,
            VCALL_A11Y_FLUSH,
            false,
            false,
            live_tok,
            move |ev: &UiEvent| cb_flush(ev),
        );
        let cb_int: Rc<FInterrupt> = Rc::clone(&on_interrupt);
        let interrupt_btn: NodeId = mount_voice_call_control_btn(
            VCALL_BTN_INTERRUPT,
            VCALL_A11Y_INTERRUPT,
            false,
            call_state == VoiceCallState::Speaking,
            live_tok,
            move |ev: &UiEvent| cb_int(ev),
        );
        let cb_end: Rc<FEnd> = Rc::clone(&on_end);
        let end_btn: NodeId = mount_voice_call_control_btn(
            VCALL_BTN_END_CALL,
            VCALL_A11Y_END_CALL,
            true,
            false,
            live_tok,
            move |ev: &UiEvent| cb_end(ev),
        );
        let controls_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            JustifyContent::Center
            AlignItems::Center
            Gap(SPACE_SM)
            Padding(Edges::new(4.0, 0.0, 0.0, 0.0))
            FlexShrink(0.0)
        };
        let controls_row: NodeId = view! {
            row {
                style: controls_row_style
                { mute_btn }
                { flush_btn }
                { interrupt_btn }
                { end_btn }
            }
        };
        let mut sections: Vec<NodeId> = vec![header_row, orb_stage, caption_panel];
        if !snap.get_models_ready() {
            let hint_text: String = snap.get_status_hint().clone();
            let warn_alert: NodeId = view! {
                EuvAlert {
                    title: VCALL_MODELS_BANNER_TITLE.to_string()
                    description: hint_text
                    tone: EuvTone::Warning
                    tokens: live_tok
                }
            };
            let cb_dl: Rc<FDownload> = Rc::clone(&on_download);
            let dl_btn: NodeId = view! {
                EuvButton {
                    label: VCALL_BTN_DOWNLOAD_MODELS.to_string()
                    tokens: live_tok
                    small()
                    on_click: move |ev: &UiEvent| cb_dl(ev)
                }
            };
            let banner_col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                FlexShrink(0.0)
            };
            let banner_node: NodeId = view! {
                column {
                    style: banner_col_style
                    { warn_alert }
                    { dl_btn }
                }
            };
            sections.push(banner_node);
        }
        sections.push(controls_row);
        let card_style: Style = style! {
            Width(Length::Percent(100.0))
            MaxWidth(Length::Px(VCALL_CARD_MAX_WIDTH_PX))
            FlexDirection::Column
            Gap(SPACE_SM)
            Padding(Edges::all(SPACE_MD))
            Background(pal.get_card())
            Border::new(geo.get_border_width(), pal.get_border())
            Radius(geo.get_radius_lg())
            FlexShrink(0.0)
        };
        let card: NodeId = view! {
            column {
                style: card_style
                role: A11yRole::Group
                a11y_label: VCALL_OVERLAY_A11Y.to_string()
            }
        };
        let ctx: Context = current_context();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for sec in sections.into_iter() {
                    tree.append_child(card, sec);
                }
            },
            (),
        );
        vec![card]
    };
    let host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        JustifyContent::Center
        Padding(Edges::new(
            SPACE_MD,
            SPACE_MD,
            init_safe.get_bottom().max(SPACE_MD),
            SPACE_MD,
        ))
        FlexShrink(0.0)
    };
    let mut host_node: NodeId = NodeId::default();
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Overflow::Scroll
    };
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: host_node
                style: host_style
                bind_children: build_call_card
            }
        }
    };
    let ctx: Context = current_context();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                SPACE_MD,
                SPACE_MD,
                safe.get_bottom().max(SPACE_MD),
                SPACE_MD,
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(host_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(host_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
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
