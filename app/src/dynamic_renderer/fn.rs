use super::*;

/// Maps a protocol [`DynamicTone`] directly onto canonical `euv_ui::EuvTone`.
///
/// # Arguments
///
/// - `DynamicTone` - Protocol semantic tone.
///
/// # Returns
///
/// - `EuvTone` - Canonical `euv-ui` semantic tone.
#[must_use]
pub fn map_dynamic_tone(tone: DynamicTone) -> EuvTone {
    match tone {
        DynamicTone::Neutral => EuvTone::Neutral,
        DynamicTone::Primary => EuvTone::Primary,
        DynamicTone::Success => EuvTone::Success,
        DynamicTone::Warning => EuvTone::Warning,
        DynamicTone::Destructive => EuvTone::Destructive,
    }
}

/// Maps a protocol [`DynamicChartKind`] directly onto canonical `euv_ui::EuvChartKind`.
///
/// # Arguments
///
/// - `DynamicChartKind` - Protocol chart type.
///
/// # Returns
///
/// - `EuvChartKind` - Native vector `EuvChart` kind.
#[must_use]
pub fn map_dynamic_chart_kind(kind: DynamicChartKind) -> EuvChartKind {
    match kind {
        DynamicChartKind::Bar => EuvChartKind::Bar,
        DynamicChartKind::Line => EuvChartKind::Line,
        DynamicChartKind::Area => EuvChartKind::Area,
    }
}

/// Mounts a single AI-emitted [`DynamicUiBlock`] strictly from canonical `euv-ui` components obeying all theme, contrast, hover-invariance, and single-primary action-row rules.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Validated dynamic UI block specification.
/// - `&AgentClientState` - Reactive client state receiving interactive callbacks (actions, questionnaire answers, approvals).
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` scene node.
#[must_use]
pub fn mount_dynamic_ui_block(
    block: &DynamicUiBlock,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let card_no_shrink: Style = style! {
        Width(Length::Percent(100.0))
        FlexShrink(0.0)
    };
    let inner: NodeId = match block {
        DynamicUiBlock::MetricGrid { title, items } => {
            let mut grid: EuvStatGrid = EuvStatGrid::new();
            for item in items.iter() {
                let card: NodeId = view! {
                    EuvStatCard {
                        label: item.get_label().clone()
                        value: item.get_value().clone()
                        caption: item.get_delta().clone()
                        tokens: live_tok
                    }
                };
                grid = grid.card(card);
            }
            let grid_node: NodeId = grid.mount();
            view! {
                EuvCard {
                    title: title.clone()
                    tokens: live_tok
                    { grid_node }
                }
            }
        }
        DynamicUiBlock::Callout {
            title,
            description,
            tone,
        } => {
            let ui_tone: EuvTone = map_dynamic_tone(*tone);
            view! {
                EuvAlert {
                    title: title.clone()
                    description: description.clone()
                    tone: ui_tone
                    tokens: live_tok
                }
            }
        }
        DynamicUiBlock::DataTable {
            title,
            columns,
            rows,
        } => {
            let schema: Vec<EuvDataGridColumn> = columns
                .iter()
                .enumerate()
                .map(|(idx, col_title): (usize, &String)| {
                    let mut col: EuvDataGridColumn =
                        EuvDataGridColumn::new(format!("col-{idx}"), col_title.clone());
                    col.set_width(DYN_TABLE_COL_WIDTH);
                    col
                })
                .collect();
            let grid_node: NodeId = EuvDataGrid::new(schema, rows.clone(), live_tok)
                .page_size(24)
                .selectable(false)
                .searchable(true)
                .mount();
            let geo: ThemeGeometry = live_tok.get_geometry();
            let table_wrap_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::new(10.0, 12.0, 10.0, 12.0))
                Background(palette.get_card())
                Border::new(geo.get_border_width(), palette.get_border())
                Radius(geo.get_radius_lg())
            };
            let table_title_style: Style = style! {
                FontSize(13.0)
                FontWeight::SemiBold
                TextColor(palette.get_foreground())
            };
            view! {
                column {
                    style: table_wrap_style
                    text {
                        style: table_title_style
                        { title.clone() }
                    }
                    { grid_node }
                }
            }
        }
        DynamicUiBlock::Chart {
            title,
            kind,
            points,
        } => {
            let data: Vec<EuvChartPoint> = points
                .iter()
                .map(|pt: &DynamicChartDatum| {
                    EuvChartPoint::new(pt.get_label().clone(), pt.get_value())
                })
                .collect();
            let chart_kind: EuvChartKind = map_dynamic_chart_kind(*kind);
            view! {
                EuvChart {
                    title: title.clone()
                    kind: chart_kind
                    data: data
                    tokens: live_tok
                }
            }
        }
        DynamicUiBlock::Diagram {
            title,
            mermaid_source,
        } => {
            let mermaid_node: NodeId = view! {
                EuvMermaid {
                    source: mermaid_source.clone()
                    tokens: live_tok
                }
            };
            view! {
                EuvCard {
                    title: title.clone()
                    tokens: live_tok
                    { mermaid_node }
                }
            }
        }
        DynamicUiBlock::CodePreview {
            title,
            filename,
            language,
            code,
            highlight_lines,
        } => {
            let mut block_widget: EuvCodeBlock = EuvCodeBlock::new(code.clone(), live_tok);
            block_widget.set_language(language.clone());
            block_widget.set_filename(Some(filename.clone()));
            block_widget.set_show_line_numbers(true);
            block_widget.set_highlight_lines(highlight_lines.clone());
            block_widget.set_size_mode(EuvCodeBlockSizeMode::AutoExpandHeight);
            let code_node: NodeId = block_widget.mount();
            let card_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
            };
            let title_style: Style = style! {
                FontSize(12.5)
                FontWeight::SemiBold
                TextColor(palette.get_foreground())
            };
            view! {
                column {
                    style: card_style
                    text {
                        style: title_style
                        { format!("{title} · {filename}") }
                    }
                    { code_node }
                }
            }
        }
        DynamicUiBlock::DiffPreview {
            title,
            old_title,
            new_title,
            old_text,
            new_text,
            side_by_side,
        } => {
            let diff_mode: DiffViewMode = if *side_by_side {
                DiffViewMode::SideBySide
            } else {
                DiffViewMode::Unified
            };
            let diff_node: NodeId =
                EuvDiffViewer::new(old_text.clone(), new_text.clone(), live_tok)
                    .old_title(old_title.clone())
                    .new_title(new_title.clone())
                    .mode(diff_mode)
                    .mount();
            view! {
                EuvCard {
                    title: title.clone()
                    tokens: live_tok
                    { diff_node }
                }
            }
        }
        DynamicUiBlock::JsonInspector { title, json_source } => {
            EuvJsonTree::new(json_source.clone(), live_tok)
                .title(title.clone())
                .default_expand_depth(2)
                .show_search(true)
                .mount()
        }
        DynamicUiBlock::Questionnaire {
            id,
            prompt,
            options,
        } => {
            let selected: Signal<Option<usize>> = Signal::new(None);
            let options_clone: Vec<String> = options.clone();
            let q_id: String = id.clone();
            let state_c: AgentClientState = state.clone();
            let q_node: NodeId = view! {
                EuvQuestionnaire {
                    prompt: prompt.clone()
                    options: options.clone()
                    selected: selected
                    tokens: live_tok
                }
            };
            let (q_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    if let Some(idx) = selected.get()
                        && let Some(chosen) = options_clone.get(idx)
                    {
                        state_c.push_log(
                            LogLevel::Info,
                            LOG_SRC_EXEC,
                            format!("Questionnaire `{q_id}` selected: {chosen}"),
                        );
                    }
                })
            });
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(q_node, q_scope);
                },
                (),
            );
            q_node
        }
        DynamicUiBlock::ActionPanel {
            title,
            subtitle,
            actions,
        } => {
            let mut action_row: EuvActionRow = EuvActionRow::new();
            let mut primary_used: bool = false;
            for item in actions.iter() {
                let cmd_str: String = item.get_command().clone();
                let st_click: AgentClientState = state.clone();
                let on_act = move |_: &UiEvent| {
                    st_click.submit_user_input(&cmd_str);
                };
                let effective_variant: DynamicButtonVariant =
                    if item.get_variant() == DynamicButtonVariant::Primary {
                        if primary_used {
                            DynamicButtonVariant::Outline
                        } else {
                            primary_used = true;
                            DynamicButtonVariant::Primary
                        }
                    } else {
                        item.get_variant()
                    };
                let mut btn: EuvButton = EuvButton::new(item.get_label().clone(), live_tok);
                btn = match effective_variant {
                    DynamicButtonVariant::Primary => btn,
                    DynamicButtonVariant::Secondary => btn.secondary(),
                    DynamicButtonVariant::Outline => btn.outline(),
                    DynamicButtonVariant::Destructive => btn.destructive(),
                    DynamicButtonVariant::Ghost => btn.ghost(),
                };
                let btn_node: NodeId = btn.small().on_click(on_act).mount();
                action_row = action_row.child(btn_node);
            }
            let row_node: NodeId = action_row.mount();
            let geo: ThemeGeometry = live_tok.get_geometry();
            let panel_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::new(10.0, 14.0, 10.0, 14.0))
                Background(palette.get_card())
                Border::new(geo.get_border_width(), palette.get_border())
                Radius(geo.get_radius_lg())
            };
            let title_style: Style = style! {
                FontSize(13.0)
                FontWeight::SemiBold
                TextColor(palette.get_foreground())
            };
            let sub_style: Style = style! {
                FontSize(12.0)
                TextColor(palette.get_muted_foreground())
                TextOverflow::Wrap
            };
            view! {
                column {
                    style: panel_style
                    text {
                        style: title_style
                        { title.clone() }
                    }
                    if !subtitle.is_empty() {
                        text {
                            style: sub_style
                            { subtitle.clone() }
                        }
                    }
                    { row_node }
                }
            }
        }
        DynamicUiBlock::WorkflowSteps {
            title,
            labels,
            active_index,
        } => {
            let active_sig: Signal<usize> = Signal::new(*active_index);
            let steps_node: NodeId = view! {
                EuvSteps {
                    labels: labels.clone()
                    active: active_sig
                    tokens: live_tok
                }
            };
            view! {
                EuvCard {
                    title: title.clone()
                    tokens: live_tok
                    { steps_node }
                }
            }
        }
        DynamicUiBlock::ExecutionTrace { title, spans } => {
            let ui_spans: Vec<EuvTraceSpan> = spans
                .iter()
                .map(|sp: &DynamicTraceSpan| {
                    EuvTraceSpan::new(
                        sp.get_name().clone(),
                        sp.get_duration_ms(),
                        sp.get_offset_frac().clamp(0.0, 1.0),
                        sp.get_width_frac().clamp(0.05, 1.0),
                        map_dynamic_tone(sp.get_tone()),
                    )
                })
                .collect();
            view! {
                EuvTrace {
                    title: title.clone()
                    spans: ui_spans
                    tokens: live_tok
                }
            }
        }
        DynamicUiBlock::ProgressCard {
            title,
            detail,
            progress,
            tone,
        } => {
            let clamped: f32 = progress.clamp(0.0, 1.0);
            let pct: u32 = (clamped * 100.0).round() as u32;
            let badge_label: String = if pct >= 100 {
                format!("{PROGRESS_STATUS_COMPLETE} ({pct}%)")
            } else {
                format!("{PROGRESS_STATUS_RUNNING} ({pct}%)")
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: badge_label
                    tone: map_dynamic_tone(*tone)
                    tokens: live_tok
                }
            };
            let bar: NodeId = view! {
                EuvProgress {
                    value: clamped
                    tokens: live_tok
                }
            };
            let caption_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(13.0)
                TextColor(palette.get_muted_foreground())
            };
            let body_col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_SM)
            };
            let body: NodeId = view! {
                column {
                    style: body_col_style
                    { badge }
                    { bar }
                    text {
                        style: caption_style
                        { detail.as_str() }
                    }
                }
            };
            view! {
                EuvCard {
                    title: title.clone()
                    tokens: live_tok
                    { body }
                }
            }
        }
        DynamicUiBlock::KeyValues { title, items } => {
            let desc_items: Vec<EuvDescriptionItem> = items
                .iter()
                .map(|kv: &DynamicKeyValue| {
                    EuvDescriptionItem::new(kv.get_key().clone(), kv.get_value().clone())
                })
                .collect();
            EuvDescriptions::new(desc_items, live_tok)
                .title(title.clone())
                .columns(2)
                .bordered(true)
                .mount()
        }
        DynamicUiBlock::ApprovalGate {
            approval_id,
            title,
            command_or_path,
            risk_summary,
            allow_yolo_shortcut,
        } => mount_approval_gate_card(
            approval_id,
            title,
            command_or_path,
            risk_summary,
            *allow_yolo_shortcut,
            state,
            live_tok,
        ),
        DynamicUiBlock::SwarmSummary {
            title,
            goal,
            active_workers,
            waiting_workers,
            completed_tasks,
        } => {
            let c1: NodeId = view! {
                EuvStatCard {
                    label: SWARM_KPI_ACTIVE.to_string()
                    value: active_workers.to_string()
                    caption: SWARM_KPI_ACTIVE_CAP.to_string()
                    tokens: live_tok
                }
            };
            let c2: NodeId = view! {
                EuvStatCard {
                    label: SWARM_KPI_WAITING.to_string()
                    value: waiting_workers.to_string()
                    caption: SWARM_KPI_WAITING_CAP.to_string()
                    tokens: live_tok
                }
            };
            let c3: NodeId = view! {
                EuvStatCard {
                    label: SWARM_KPI_DONE.to_string()
                    value: completed_tasks.to_string()
                    caption: SWARM_KPI_DONE_CAP.to_string()
                    tokens: live_tok
                }
            };
            let grid_node: NodeId = EuvStatGrid::new().card(c1).card(c2).card(c3).mount();
            view! {
                EuvCard {
                    title: title.clone()
                    subtitle: goal.clone()
                    tokens: live_tok
                    { grid_node }
                }
            }
        }
        DynamicUiBlock::WebViewSurface {
            title,
            url,
            height_px,
            ..
        } => mount_webview_surface_card(title, url, *height_px, state, live_tok),
        DynamicUiBlock::LiveEuvApp {
            app_id,
            title,
            initial_state,
            root,
            handlers,
        } => mount_live_euv_app(
            app_id,
            title,
            initial_state,
            root,
            handlers,
            state,
            live_tok,
        ),
    };
    view! {
        column {
            style: card_no_shrink
            { inner }
        }
    }
}

/// Mounts a high-visibility, non-shrinking `ApprovalGate` permission confirmation card with a warning accent rail, untruncated monospace command/path preview, and one-click `Approve Once` / `Enable YOLO` / `Deny` actions.
///
/// # Arguments
///
/// - `&str` - Pending approval identifier.
/// - `&str` - Gate heading text.
/// - `&str` - Target command, file path, or repository URL awaiting permission.
/// - `&str` - Risk or policy rationale summary.
/// - `bool` - Whether to display the one-click `Enable YOLO` shortcut button.
/// - `&AgentClientState` - Shared reactive client state receiving approval resolution.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive permission gate card handle.
#[must_use]
pub fn mount_approval_gate_card(
    approval_id: &str,
    title: &str,
    command_or_path: &str,
    risk_summary: &str,
    allow_yolo_shortcut: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let (warn_bg, _): (Color, Color) = EuvTone::Warning.colors(pal);
    let card_bg: Color = pal.get_card();
    let header_bg: Color = blend_over(warn_bg.with_alpha(30), card_bg);
    let code_bg: Color = blend_over(pal.get_muted().with_alpha(180), card_bg);
    let heading_fg: Color = pal.readable_foreground_with(pal.get_foreground(), header_bg);
    let code_fg: Color = pal.readable_foreground_with(pal.get_foreground(), code_bg);
    let summary_fg: Color = pal.readable_foreground_with(pal.get_muted_foreground(), card_bg);
    let effective_title: String = if title.trim().is_empty() {
        GATE_FALLBACK_TITLE.to_string()
    } else {
        title.to_string()
    };
    let effective_summary: String = if risk_summary.trim().is_empty() {
        GATE_DEFAULT_RISK_SUMMARY.to_string()
    } else {
        risk_summary.to_string()
    };
    let badge: NodeId = view! {
        EuvBadge {
            label: GATE_BADGE_REQUIRED.to_string()
            tone: EuvTone::Warning
            tokens: live_tok
        }
    };
    let title_style: Style = style! {
        FontSize(13.0)
        FontWeight::SemiBold
        TextColor(heading_fg)
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let id_tag_style: Style = style! {
        FontFamily::Monospace
        FontSize(10.5)
        TextColor(pal.get_muted_foreground())
        FlexShrink(0.0)
    };
    let id_label: String = format!("#{approval_id}");
    let head_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        Gap(SPACE_XS)
        Padding(Edges::new(8.0, 12.0, 8.0, 12.0))
        Background(header_bg)
        FlexShrink(0.0)
    };
    let cmd_text_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Percent(100.0))
        FontFamily::Monospace
        FontSize(12.0)
        LineHeight(1.42)
        TextColor(code_fg)
        TextOverflow::Wrap
        TextSelectMode::SelectAndCopy
    };
    let cmd_box_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Padding(Edges::new(7.0, 10.0, 7.0, 10.0))
        Background(code_bg)
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_sm())
        FlexShrink(0.0)
    };
    let summary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        LineHeight(1.40)
        TextColor(summary_fg)
        TextOverflow::Wrap
    };
    let id_approve: String = approval_id.to_string();
    let st_approve: AgentClientState = state.clone();
    let on_approve = move |_: &UiEvent| {
        st_approve.resolve_approval(&id_approve, true, false);
    };
    let approve_btn: NodeId = view! {
        EuvButton {
            label: BTN_APPROVE_ONCE.to_string()
            tokens: live_tok
            small()
            on_click: on_approve
        }
    };
    let id_deny: String = approval_id.to_string();
    let st_deny: AgentClientState = state.clone();
    let on_deny = move |_: &UiEvent| {
        st_deny.resolve_approval(&id_deny, false, false);
    };
    let deny_btn: NodeId = view! {
        EuvButton {
            label: BTN_DENY_ACTION.to_string()
            tokens: live_tok
            destructive()
            small()
            on_click: on_deny
        }
    };
    let mut row_builder: EuvActionRow = EuvActionRow::new().child(approve_btn);
    if allow_yolo_shortcut {
        let id_yolo: String = approval_id.to_string();
        let st_yolo: AgentClientState = state.clone();
        let on_yolo = move |_: &UiEvent| {
            st_yolo.resolve_approval(&id_yolo, true, true);
        };
        let yolo_btn: NodeId = view! {
            EuvButton {
                label: BTN_ENABLE_YOLO.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_yolo
            }
        };
        row_builder = row_builder.child(yolo_btn);
    }
    let actions_node: NodeId = row_builder.child(deny_btn).mount();
    let body_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(Edges::new(8.0, 12.0, 10.0, 12.0))
        FlexShrink(0.0)
    };
    let main_col_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
        Gap(0.0)
    };
    let rail_style: Style = style! {
        Width(Length::Px(GATE_ACCENT_RAIL_PX))
        FlexShrink(0.0)
        AlignSelf::Stretch
        Background(warn_bg)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexShrink(0.0)
        FlexDirection::Row
        AlignItems::Stretch
        Gap(0.0)
        Background(card_bg)
        Border::new(1.5, warn_bg)
        Radius(geo.get_radius_md())
        Overflow::Hidden
    };
    let cmd_owned: String = command_or_path.to_string();
    view! {
        row {
            style: card_style
            role: A11yRole::Group
            a11y_label: effective_title.clone()
            row {
                style: rail_style
            }
            column {
                style: main_col_style
                row {
                    style: head_row_style
                    { badge }
                    text {
                        style: title_style
                        { effective_title }
                    }
                    text {
                        style: id_tag_style
                        { id_label }
                    }
                }
                column {
                    style: body_col_style
                    column {
                        style: cmd_box_style
                        text {
                            style: cmd_text_style
                            { cmd_owned }
                        }
                    }
                    text {
                        style: summary_style
                        { effective_summary }
                    }
                    { actions_node }
                }
            }
        }
    }
}

/// Mounts an unmissable reactive Sticky Pending-Approval Dock intended to sit directly above the Chat Composer, collapsing to `Display::None` (0px height) when no approvals are pending.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state whose `dynamic_blocks` tracks active `ApprovalGate` items.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted sticky pending-approval dock handle.
#[must_use]
pub fn mount_pending_approval_dock(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let has_initial: bool = blocks_sig
        .get_untracked()
        .iter()
        .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
    let st_dock: AgentClientState = state.clone();
    let build_pending_cards = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let pal: ThemePalette = live_tok.get_palette();
        let blocks: Vec<DynamicUiBlock> = blocks_sig.get();
        let mut pending_gates: Vec<&DynamicUiBlock> = Vec::new();
        for blk in blocks.iter() {
            if matches!(blk, DynamicUiBlock::ApprovalGate { .. }) {
                pending_gates.push(blk);
            }
        }
        if pending_gates.is_empty() {
            return Vec::new();
        }
        let total: usize = pending_gates.len();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(total.min(GATE_DOCK_MAX_VISIBLE) + 2);
        if total > 1 {
            let count_style: Style = style! {
                FontSize(11.0)
                FontWeight::SemiBold
                TextColor(pal.get_muted_foreground())
                FlexShrink(0.0)
            };
            let count_label: String = format!("{total} {GATE_DOCK_MULTI_SUFFIX}");
            nodes.push(view! {
                text {
                    style: count_style
                    { count_label }
                }
            });
        }
        for gate in pending_gates.iter().take(GATE_DOCK_MAX_VISIBLE) {
            if let DynamicUiBlock::ApprovalGate {
                approval_id,
                title,
                command_or_path,
                risk_summary,
                allow_yolo_shortcut,
            } = gate
            {
                nodes.push(mount_approval_gate_card(
                    approval_id,
                    title,
                    command_or_path,
                    risk_summary,
                    *allow_yolo_shortcut,
                    &st_dock,
                    live_tok,
                ));
            }
        }
        if total > GATE_DOCK_MAX_VISIBLE {
            let rem: usize = total - GATE_DOCK_MAX_VISIBLE;
            let more_style: Style = style! {
                FontSize(11.0)
                TextColor(pal.get_muted_foreground())
                FlexShrink(0.0)
            };
            let more_label: String = format!("+{rem} {GATE_DOCK_MORE_SUFFIX}");
            nodes.push(view! {
                text {
                    style: more_style
                    { more_label }
                }
            });
        }
        nodes
    };
    let dock_style: Style = style! {
        Width(Length::Percent(100.0))
        if has_initial { Display::Flex } else { Display::None }
        FlexDirection::Column
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let mut dock_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            node_ref: dock_node
            style: dock_style
            role: A11yRole::Group
            a11y_label: GATE_DOCK_A11Y.to_string()
            bind_children: build_pending_cards
        }
    };
    let ctx: Context = current_context();
    let handle_vis: SceneHandle = ctx.get_scene().clone();
    let (vis_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let has_pending: bool = blocks_sig
                .get()
                .iter()
                .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
            handle_vis.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(dock_node) {
                        let next_display: Display = if has_pending {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        if node.get_style().get_layout().get_display() != next_display {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(next_display);
                            let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(dock_node, dirty_layout_sub | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, vis_scope);
        },
        (),
    );
    root
}

/// Mounts a non-flickering skeleton placeholder card while a dynamic `euv-ui` block is streaming.
///
/// # Arguments
///
/// - `&str` - Opening fence tag (for example `"euv-ui"`).
/// - `usize` - Number of payload bytes received so far.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted placeholder card handle.
#[must_use]
pub fn mount_streaming_ui_placeholder(
    tag: &str,
    bytes_received: usize,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let sk_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(48.0))
    };
    let sk_node: NodeId = view! {
        EuvSkeleton {
            tokens: live_tok
            style: Some(sk_style)
        }
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexShrink(0.0)
    };
    view! {
        EuvCard {
            title: STREAMING_UI_CARD_TITLE.to_string()
            subtitle: format!("```{tag} ({bytes_received} bytes)")
            tokens: live_tok
            style: Some(card_style)
            { sk_node }
        }
    }
}

/// Resolves a semantic [`DynamicTone`] color from `palette` for live vector canvas drawing.
///
/// # Arguments
///
/// - `DynamicTone` - Semantic color tone.
/// - `ThemePalette` - Active theme palette.
///
/// # Returns
///
/// - `Color` - Live theme-derived accent or foreground color.
#[must_use]
fn resolve_dynamic_tone_color(tone: DynamicTone, palette: ThemePalette) -> Color {
    match tone {
        DynamicTone::Neutral => palette.get_foreground(),
        DynamicTone::Primary => palette.get_primary(),
        DynamicTone::Success => palette.get_success(),
        DynamicTone::Warning => palette.get_warning(),
        DynamicTone::Destructive => palette.get_destructive(),
    }
}

/// Mounts a crisp interactive `euv-ui` WebView surface card launching or reloading the shared native `EuvWebViewSheet`.
///
/// # Arguments
///
/// - `&str` - Display title for the WebView surface card and sheet header.
/// - `&str` - Target `http://` or `https://` URL.
/// - `f32` - Requested logical WebView height hint in pixels.
/// - `&AgentClientState` - Shared reactive client state owning the native `EuvWebViewSheet` host.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive WebView surface card node handle.
#[must_use]
pub fn mount_webview_surface_card(
    title: &str,
    url: &str,
    height_px: f32,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let clean_title: String = if title.trim().is_empty() {
        DEFAULT_DYNAMIC_WEBVIEW_TITLE.to_string()
    } else {
        title.trim().to_string()
    };
    let clean_url: String = url.trim().to_string();
    let _clamped_h: f32 =
        height_px.clamp(MIN_DYNAMIC_WEBVIEW_HEIGHT_PX, MAX_DYNAMIC_WEBVIEW_HEIGHT_PX);
    let badge: NodeId = view! {
        EuvBadge {
            label: BADGE_LIVE_WEBVIEW.to_string()
            tone: EuvTone::Primary
            tokens: init_tok
        }
    };
    let open_url: String = clean_url.clone();
    let open_title: String = clean_title.clone();
    let st_open: AgentClientState = state.clone();
    let open_btn: NodeId = EuvButton::new(BTN_OPEN_WEBVIEW.to_string(), init_tok)
        .small()
        .on_click(move |_: &UiEvent| {
            let _: bool = st_open.open_dynamic_webview(&open_url, &open_title);
        })
        .mount();
    let reload_url: String = clean_url.clone();
    let reload_title: String = clean_title.clone();
    let st_reload: AgentClientState = state.clone();
    let reload_btn: NodeId = EuvButton::new(BTN_RELOAD_WEBVIEW.to_string(), init_tok)
        .outline()
        .small()
        .on_click(move |_: &UiEvent| {
            let _: bool = st_reload.open_dynamic_webview(&reload_url, &reload_title);
        })
        .mount();
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::new(10.0, 12.0, 10.0, 12.0))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_lg())
        FlexShrink(0.0)
    };
    let head_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let title_style: Style = style! {
        FontSize(13.0)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let url_pill_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Padding(Edges::new(6.0, 10.0, 6.0, 10.0))
        Background(pal.get_muted())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_sm())
        Overflow::Hidden
        FlexShrink(0.0)
    };
    let url_text_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FontFamily::Monospace
        FontSize(11.5)
        TextColor(pal.get_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
        TextSelectMode::SelectAndCopy
    };
    let caption_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(11.5)
        TextColor(pal.get_muted_foreground())
        TextOverflow::Wrap
    };
    let actions_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::NoWrap
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let a11y_label: String = format!("{WEBVIEW_CARD_A11Y}: {clean_title}");
    view! {
        column {
            style: card_style
            role: A11yRole::Region
            a11y_label: a11y_label
            row {
                style: head_row_style
                { badge }
                text {
                    style: title_style
                    { clean_title }
                }
            }
            row {
                style: url_pill_style
                text {
                    style: url_text_style
                    { clean_url }
                }
            }
            text {
                style: caption_style
                { WEBVIEW_CARD_CAPTION }
            }
            row {
                style: actions_row_style
                { open_btn }
                { reload_btn }
            }
        }
    }
}

/// Executes a sandboxed sequence of [`DynamicLogicOp`] instructions against a live per-app reactive state store.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Ordered logic operations to execute.
/// - `Signal<BTreeMap<String, Value>>` - Reactive per-app state signal.
/// - `Signal<String>` - Reactive per-app toast banner signal.
/// - `&AgentClientState` - Shared client state for `OpenWebView`, `CloseWebView`, `SendPrompt`, and `HttpFetch`.
/// - `usize` - Current recursive `If` nesting depth.
pub fn execute_dynamic_logic_ops(
    ops: &[DynamicLogicOp],
    app_state_sig: Signal<BTreeMap<String, Value>>,
    toast_sig: Signal<String>,
    state: &AgentClientState,
    depth: usize,
) {
    if depth > MAX_LOGIC_EXEC_DEPTH || ops.is_empty() {
        return;
    }
    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
    let mut dirty: bool = false;
    for op in ops.iter() {
        match op {
            DynamicLogicOp::SetState { key, value } => {
                let resolved_val: Value = match value {
                    Value::String(raw) if raw.contains("{{") => {
                        Value::String(interpolate_dynamic_template(raw, &map))
                    }
                    other => other.clone(),
                };
                let _: Option<Value> = map.insert(key.clone(), resolved_val);
                dirty = true;
            }
            DynamicLogicOp::ToggleState { key } => {
                let next_flag: bool = !map.get(key).is_some_and(value_is_truthy);
                let _: Option<Value> = map.insert(key.clone(), Value::Bool(next_flag));
                dirty = true;
            }
            DynamicLogicOp::Increment { key, delta } => {
                let cur: f64 = map
                    .get(key)
                    .and_then(|v: &Value| {
                        v.as_f64()
                            .or_else(|| v.as_str().and_then(|s: &str| s.trim().parse::<f64>().ok()))
                    })
                    .unwrap_or(0.0);
                let next_val: f64 = cur + *delta;
                let json_num: Value = if next_val.is_finite()
                    && next_val.fract().abs() <= f64::EPSILON
                    && next_val >= (i64::MIN as f64)
                    && next_val <= (i64::MAX as f64)
                {
                    Value::from(next_val as i64)
                } else {
                    Value::from(next_val)
                };
                let _: Option<Value> = map.insert(key.clone(), json_num);
                dirty = true;
            }
            DynamicLogicOp::EvalExpr { target_key, expr } => {
                match evaluate_dynamic_expr(expr, &map) {
                    Ok(result) => {
                        let _: Option<Value> = map.insert(target_key.clone(), result);
                        dirty = true;
                    }
                    Err(err_msg) => {
                        let _: bool =
                            toast_sig.set(format!("{ERR_DYNAMIC_LOGIC_PREFIX}: {err_msg}"));
                    }
                }
            }
            DynamicLogicOp::OpenWebView {
                url_expr,
                title_expr,
            } => {
                let url: String = resolve_dynamic_string_expr(url_expr, &map);
                let title: String = resolve_dynamic_string_expr(title_expr, &map);
                let _: bool = state.open_dynamic_webview(&url, &title);
            }
            DynamicLogicOp::CloseWebView => {
                state.close_dynamic_webview();
            }
            DynamicLogicOp::CopyText { text_expr } => {
                let text: String = resolve_dynamic_string_expr(text_expr, &map);
                let _: bool = current_context().copy_to_clipboard(&text);
                let _: bool = toast_sig.set(TOAST_COPIED_TO_CLIPBOARD.to_string());
            }
            DynamicLogicOp::SendPrompt { prompt_expr } => {
                let prompt: String = resolve_dynamic_string_expr(prompt_expr, &map);
                if !prompt.trim().is_empty() {
                    state.submit_user_input(&prompt);
                }
            }
            DynamicLogicOp::HttpFetch {
                url_expr,
                target_key,
            } => {
                let url: String = resolve_dynamic_string_expr(url_expr, &map);
                if is_valid_dynamic_webview_url(&url) {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let (tx, rx): DynamicFetchChannel = channel();
                        let fetch_url: String = url.clone();
                        let _: JoinHandle<()> = spawn(move || {
                            let res: Result<String, String> = fetch_dynamic_ui_http_get(&fetch_url);
                            let _: Result<(), _> = tx.send(res);
                        });
                        let target_owned: String = target_key.clone();
                        let app_sig_cb: Signal<BTreeMap<String, Value>> = app_state_sig;
                        let toast_cb: Signal<String> = toast_sig;
                        let cb: DynamicFetchCallback =
                            Rc::new(move |res: Result<String, String>| match res {
                                Ok(body_text) => {
                                    let parsed_val: Value = from_str::<Value>(body_text.trim())
                                        .unwrap_or(Value::String(body_text));
                                    let mut latest: BTreeMap<String, Value> =
                                        app_sig_cb.get_untracked();
                                    let _: Option<Value> =
                                        latest.insert(target_owned.clone(), parsed_val);
                                    let _: bool = app_sig_cb.set(latest);
                                }
                                Err(err_msg) => {
                                    let _: bool = toast_cb
                                        .set(format!("{ERR_DYNAMIC_LOGIC_PREFIX}: {err_msg}"));
                                }
                            });
                        state.register_dynamic_fetch(rx, cb);
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _: &String = target_key;
                        let _: bool = toast_sig.set(ERR_HTTP_FETCH_WASM.to_string());
                    }
                }
            }
            DynamicLogicOp::If {
                condition_expr,
                then_ops,
                else_ops,
            } => {
                if dirty {
                    let _: bool = app_state_sig.set(map.clone());
                    dirty = false;
                }
                let cond_ok: bool = evaluate_dynamic_expr(condition_expr, &map)
                    .map(|val: Value| value_is_truthy(&val))
                    .unwrap_or(false);
                if cond_ok {
                    execute_dynamic_logic_ops(then_ops, app_state_sig, toast_sig, state, depth + 1);
                } else {
                    execute_dynamic_logic_ops(else_ops, app_state_sig, toast_sig, state, depth + 1);
                }
                map = app_state_sig.get_untracked();
            }
            DynamicLogicOp::Toast { message_expr } => {
                let msg: String = resolve_dynamic_string_expr(message_expr, &map);
                let _: bool = toast_sig.set(msg);
            }
        }
    }
    if dirty {
        let _: bool = app_state_sig.set(map);
    }
}

/// Mounts a declarative [`DynamicUiBlock::LiveEuvApp`] backed by a real reactive per-app state store and sandboxed dynamic logic handlers.
///
/// # Arguments
///
/// - `&str` - Stable application instance identifier.
/// - `&str` - Card display heading title.
/// - `&BTreeMap<String, Value>` - Initial reactive state map.
/// - `&EuvDynamicNode` - Declarative root component tree.
/// - `&BTreeMap<String, Vec<DynamicLogicOp>>` - Named sandboxed event handler pipelines.
/// - `&AgentClientState` - Shared client state.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive live app card handle.
#[must_use]
pub fn mount_live_euv_app(
    app_id: &str,
    title: &str,
    initial_state: &BTreeMap<String, Value>,
    root: &EuvDynamicNode,
    handlers: &BTreeMap<String, Vec<DynamicLogicOp>>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let app_state_sig: Signal<BTreeMap<String, Value>> = Signal::new(initial_state.clone());
    let toast_sig: Signal<String> = Signal::new(String::new());
    let handlers_rc: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::new(handlers.clone());
    let display_title: String = if title.trim().is_empty() {
        LIVE_APP_FALLBACK_TITLE.to_string()
    } else {
        title.trim().to_string()
    };
    let badge: NodeId = view! {
        EuvBadge {
            label: BADGE_LIVE_EUV_APP.to_string()
            tone: EuvTone::Success
            tokens: init_tok
        }
    };
    let body_node: NodeId = mount_euv_dynamic_node(
        root,
        app_state_sig,
        toast_sig,
        Rc::clone(&handlers_rc),
        state,
        init_tok,
    );
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::new(12.0, 14.0, 12.0, 14.0))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_lg())
        FlexShrink(0.0)
    };
    let head_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let title_style: Style = style! {
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let toast_box_style = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(init_tok);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let visible: bool = !toast_sig.get().trim().is_empty();
        let tint_bg: Color = blend_over(lp.get_primary().with_alpha(24), lp.get_card());
        style! {
            Width(Length::Percent(100.0))
            if visible { Display::Flex } else { Display::None }
            FlexDirection::Row
            AlignItems::Center
            Padding(Edges::new(6.0, 10.0, 6.0, 10.0))
            Background(tint_bg)
            Border::new(lg.get_border_width(), lp.get_border())
            Radius(lg.get_radius_sm())
            FlexShrink(0.0)
        }
    };
    let toast_text_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(init_tok).get_palette();
        style! {
            FontSize(12.0)
            FontWeight::Medium
            TextColor(lp.get_foreground())
            TextOverflow::Wrap
        }
    };
    let toast_text = move || -> String { toast_sig.get() };
    let divider: NodeId = EuvDivider::horizontal(init_tok).mount();
    let a11y_label: String = if app_id.trim().is_empty() {
        format!("{LIVE_APP_CARD_A11Y}: {display_title}")
    } else {
        format!("{LIVE_APP_CARD_A11Y}: {display_title} ({app_id})")
    };
    view! {
        column {
            style: card_style
            role: A11yRole::Region
            a11y_label: a11y_label
            row {
                style: head_row_style
                { badge }
                text {
                    style: title_style
                    { display_title }
                }
            }
            { divider }
            row {
                bind_style: toast_box_style
                text {
                    bind_style: toast_text_style
                    { toast_text }
                }
            }
            { body_node }
        }
    }
}

/// Recursively mounts one declarative [`EuvDynamicNode`] into native `euv-ui` scene nodes wired to `app_state_sig` and `handlers`.
///
/// # Arguments
///
/// - `&EuvDynamicNode` - Declarative dynamic node specification.
/// - `Signal<BTreeMap<String, Value>>` - Reactive per-app state signal.
/// - `Signal<String>` - Reactive per-app toast message signal.
/// - `Rc<BTreeMap<String, Vec<DynamicLogicOp>>>` - Shared map of named logic handlers.
/// - `&AgentClientState` - Shared client state.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` scene node handle.
#[must_use]
fn mount_euv_dynamic_node(
    node: &EuvDynamicNode,
    app_state_sig: Signal<BTreeMap<String, Value>>,
    toast_sig: Signal<String>,
    handlers: Rc<BTreeMap<String, Vec<DynamicLogicOp>>>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    match node {
        EuvDynamicNode::Column { gap, children } => {
            let col_gap: f32 = gap.clamp(0.0, 32.0);
            let col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(col_gap)
                FlexShrink(0.0)
            };
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|child: &EuvDynamicNode| {
                    mount_euv_dynamic_node(
                        child,
                        app_state_sig,
                        toast_sig,
                        Rc::clone(&handlers),
                        state,
                        live_tok,
                    )
                })
                .collect();
            let col_node: NodeId = view! {
                column {
                    style: col_style
                }
            };
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.append_children(col_node, &mounted);
                },
                (),
            );
            col_node
        }
        EuvDynamicNode::Row {
            gap,
            wrap,
            children,
        } => {
            let row_gap: f32 = gap.clamp(0.0, 32.0);
            let wrap_mode: FlexWrap = if *wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            };
            let row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                wrap_mode
                AlignItems::Center
                Gap(row_gap)
                FlexShrink(0.0)
            };
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|child: &EuvDynamicNode| {
                    mount_euv_dynamic_node(
                        child,
                        app_state_sig,
                        toast_sig,
                        Rc::clone(&handlers),
                        state,
                        live_tok,
                    )
                })
                .collect();
            let row_node: NodeId = view! {
                row {
                    style: row_style
                }
            };
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.append_children(row_node, &mounted);
                },
                (),
            );
            row_node
        }
        EuvDynamicNode::Card {
            title,
            subtitle,
            children,
        } => {
            let card_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::all(SPACE_SM))
                Background(pal.get_background())
                Border::new(geo.get_border_width(), pal.get_border())
                Radius(geo.get_radius_md())
                FlexShrink(0.0)
            };
            let title_style: Style = style! {
                FontSize(13.0)
                FontWeight::SemiBold
                TextColor(pal.get_foreground())
                TextOverflow::Wrap
            };
            let sub_style: Style = style! {
                FontSize(11.5)
                TextColor(pal.get_muted_foreground())
                TextOverflow::Wrap
            };
            let title_tpl: String = title.clone();
            let sub_tpl: String = subtitle.clone();
            let has_title: bool = !title_tpl.trim().is_empty();
            let has_sub: bool = !sub_tpl.trim().is_empty();
            let title_closure = move || -> String {
                interpolate_dynamic_template(&title_tpl, &app_state_sig.get())
            };
            let sub_closure =
                move || -> String { interpolate_dynamic_template(&sub_tpl, &app_state_sig.get()) };
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|child: &EuvDynamicNode| {
                    mount_euv_dynamic_node(
                        child,
                        app_state_sig,
                        toast_sig,
                        Rc::clone(&handlers),
                        state,
                        live_tok,
                    )
                })
                .collect();
            let card_node: NodeId = view! {
                column {
                    style: card_style
                    if has_title {
                        text {
                            style: title_style
                            { title_closure }
                        }
                    }
                    if has_sub {
                        text {
                            style: sub_style
                            { sub_closure }
                        }
                    }
                }
            };
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.append_children(card_node, &mounted);
                },
                (),
            );
            card_node
        }
        EuvDynamicNode::Grid {
            columns,
            gap,
            children,
        } => {
            let cols: usize = (*columns).clamp(1, 6);
            let grid_gap: f32 = gap.clamp(0.0, 24.0);
            let basis_pct: f32 = (100.0 / (cols as f32) - 4.0).max(20.0);
            let grid_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                FlexWrap::Wrap
                AlignItems::Stretch
                Gap(grid_gap)
                FlexShrink(0.0)
            };
            let mut cells: Vec<NodeId> = Vec::with_capacity(children.len());
            for child in children.iter() {
                let inner_node: NodeId = mount_euv_dynamic_node(
                    child,
                    app_state_sig,
                    toast_sig,
                    Rc::clone(&handlers),
                    state,
                    live_tok,
                );
                let cell_style: Style = style! {
                    FlexGrow(1.0)
                    FlexShrink(1.0)
                    FlexBasis(Length::Percent(basis_pct))
                    MinWidth(Length::Px(120.0))
                    FlexDirection::Column
                };
                cells.push(view! {
                    column {
                        style: cell_style
                        { inner_node }
                    }
                });
            }
            let grid_node: NodeId = view! {
                row {
                    style: grid_style
                }
            };
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.append_children(grid_node, &cells);
                },
                (),
            );
            grid_node
        }
        EuvDynamicNode::Tabs { state_key, tabs } => {
            let labels: Vec<String> = tabs
                .iter()
                .map(|pane: &DynamicTabPane| pane.get_label().clone())
                .collect();
            let init_idx: usize = if !state_key.trim().is_empty() {
                app_state_sig
                    .get_untracked()
                    .get(state_key)
                    .and_then(|v: &Value| v.as_u64())
                    .map(|u: u64| u as usize)
                    .unwrap_or(0)
            } else {
                0
            }
            .min(tabs.len().saturating_sub(1));
            let active_tab_sig: Signal<usize> = Signal::new(init_idx);
            let tabs_bar: NodeId = view! {
                EuvTabs {
                    labels: labels
                    active: active_tab_sig
                    tokens: live_tok
                }
            };
            let panes_owned: Vec<DynamicTabPane> = tabs.clone();
            let handlers_tabs: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
            let state_tabs: AgentClientState = state.clone();
            let build_pane = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = use_live_tokens(live_tok);
                let idx: usize = active_tab_sig.get();
                let Some(pane) = panes_owned.get(idx) else {
                    return Vec::new();
                };
                pane.get_children()
                    .iter()
                    .map(|child: &EuvDynamicNode| {
                        mount_euv_dynamic_node(
                            child,
                            app_state_sig,
                            toast_sig,
                            Rc::clone(&handlers_tabs),
                            &state_tabs,
                            tok_now,
                        )
                    })
                    .collect()
            };
            let wrap_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_SM)
                FlexShrink(0.0)
            };
            let pane_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                FlexShrink(0.0)
            };
            let root_tabs: NodeId = view! {
                column {
                    style: wrap_style
                    { tabs_bar }
                    column {
                        style: pane_style
                        bind_children: build_pane
                    }
                }
            };
            if !state_key.trim().is_empty() {
                let key_owned: String = state_key.clone();
                let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let idx: usize = active_tab_sig.get();
                        let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                        let next_v: Value = Value::from(idx as u64);
                        if map.get(&key_owned) != Some(&next_v) {
                            let _: Option<Value> = map.insert(key_owned.clone(), next_v);
                            let _: bool = app_state_sig.set(map);
                        }
                    })
                });
                let ctx: Context = current_context();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(root_tabs, sync_scope);
                    },
                    (),
                );
            }
            root_tabs
        }
        EuvDynamicNode::Divider => EuvDivider::horizontal(live_tok).mount(),
        EuvDynamicNode::Scroll {
            max_height_px,
            children,
        } => {
            let max_h: f32 = max_height_px.clamp(80.0, 800.0);
            let scroll_style: Style = style! {
                Width(Length::Percent(100.0))
                MaxHeight(Length::Px(max_h))
                FlexDirection::Column
                Gap(SPACE_XS)
                Overflow::Scroll
                FlexShrink(0.0)
            };
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|child: &EuvDynamicNode| {
                    mount_euv_dynamic_node(
                        child,
                        app_state_sig,
                        toast_sig,
                        Rc::clone(&handlers),
                        state,
                        live_tok,
                    )
                })
                .collect();
            let scroll_node: NodeId = view! {
                scroll {
                    style: scroll_style
                }
            };
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.append_children(scroll_node, &mounted);
                },
                (),
            );
            scroll_node
        }
        EuvDynamicNode::Text {
            text,
            muted,
            monospace,
        } => {
            let fg: Color = if *muted {
                pal.get_muted_foreground()
            } else {
                pal.get_foreground()
            };
            let fam: FontFamily = if *monospace {
                FontFamily::Monospace
            } else {
                FontFamily::Sans
            };
            let txt_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(12.5)
                fam
                TextColor(fg)
                TextOverflow::Wrap
            };
            let tpl: String = text.clone();
            let text_closure =
                move || -> String { interpolate_dynamic_template(&tpl, &app_state_sig.get()) };
            view! {
                text {
                    style: txt_style
                    { text_closure }
                }
            }
        }
        EuvDynamicNode::Heading { text, level } => {
            let font_sz: f32 = match *level {
                1 => 19.0,
                2 => 16.0,
                3 => 14.0,
                _ => 13.0,
            };
            let hd_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(font_sz)
                FontWeight::Bold
                TextColor(pal.get_foreground())
                TextOverflow::Wrap
            };
            let tpl: String = text.clone();
            let hd_closure =
                move || -> String { interpolate_dynamic_template(&tpl, &app_state_sig.get()) };
            view! {
                text {
                    style: hd_style
                    { hd_closure }
                }
            }
        }
        EuvDynamicNode::Badge { label, tone } => {
            let (bg, fg): (Color, Color) = map_dynamic_tone(*tone).colors(pal);
            let badge_style: Style = style! {
                Width(Length::FitContent)
                Padding(Edges::new(3.0, 8.0, 3.0, 8.0))
                Background(bg)
                Radius(RADIUS_PILL)
                FontSize(11.0)
                FontWeight::Medium
                TextColor(fg)
                FlexShrink(0.0)
            };
            let tpl: String = label.clone();
            let lbl_closure =
                move || -> String { interpolate_dynamic_template(&tpl, &app_state_sig.get()) };
            view! {
                text {
                    style: badge_style
                    { lbl_closure }
                }
            }
        }
        EuvDynamicNode::Alert {
            title,
            description,
            tone,
        } => {
            let init_state: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let resolved_title: String = interpolate_dynamic_template(title, &init_state);
            let resolved_desc: String = interpolate_dynamic_template(description, &init_state);
            view! {
                EuvAlert {
                    title: resolved_title
                    description: resolved_desc
                    tone: map_dynamic_tone(*tone)
                    tokens: live_tok
                }
            }
        }
        EuvDynamicNode::Progress { value_expr, label } => {
            let expr_owned: String = value_expr.clone();
            let lbl_owned: String = label.clone();
            let build_prog = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = use_live_tokens(live_tok);
                let lp: ThemePalette = tok_now.get_palette();
                let map: BTreeMap<String, Value> = app_state_sig.get();
                let raw_val: f32 = evaluate_dynamic_expr(&expr_owned, &map)
                    .ok()
                    .and_then(|v: Value| v.as_f64())
                    .map(|n: f64| n as f32)
                    .unwrap_or(0.0);
                let normalized: f32 = if raw_val > 1.0 && raw_val <= 100.0 {
                    (raw_val / 100.0).clamp(0.0, 1.0)
                } else {
                    raw_val.clamp(0.0, 1.0)
                };
                let bar: NodeId = view! {
                    EuvProgress {
                        value: normalized
                        tokens: tok_now
                    }
                };
                let mut out: Vec<NodeId> = Vec::with_capacity(2);
                if !lbl_owned.trim().is_empty() {
                    let expanded: String = interpolate_dynamic_template(&lbl_owned, &map);
                    let lbl_style: Style = style! {
                        FontSize(11.5)
                        TextColor(lp.get_muted_foreground())
                    };
                    out.push(view! {
                        text {
                            style: lbl_style
                            { expanded }
                        }
                    });
                }
                out.push(bar);
                out
            };
            let prog_col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(4.0)
                FlexShrink(0.0)
            };
            view! {
                column {
                    style: prog_col_style
                    bind_children: build_prog
                }
            }
        }
        EuvDynamicNode::Markdown { source } => {
            let src_tpl: String = source.clone();
            let init_md: String =
                interpolate_dynamic_template(&src_tpl, &app_state_sig.get_untracked());
            view! {
                EuvMarkdown {
                    source: init_md
                    tokens: live_tok
                }
            }
        }
        EuvDynamicNode::CodeBlock {
            filename,
            language,
            code,
        } => {
            let init_code: String =
                interpolate_dynamic_template(code, &app_state_sig.get_untracked());
            let mut widget: EuvCodeBlock = EuvCodeBlock::new(init_code, live_tok);
            widget.set_language(language.clone());
            if !filename.trim().is_empty() {
                widget.set_filename(Some(filename.clone()));
            }
            widget.set_show_line_numbers(true);
            widget.set_size_mode(EuvCodeBlockSizeMode::AutoExpandHeight);
            widget.mount()
        }
        EuvDynamicNode::Mermaid { source } => view! {
            EuvMermaid {
                source: source.clone()
                tokens: live_tok
            }
        },
        EuvDynamicNode::Chart {
            title,
            kind,
            points,
        } => {
            let data: Vec<EuvChartPoint> = points
                .iter()
                .map(|pt: &DynamicChartDatum| {
                    EuvChartPoint::new(pt.get_label().clone(), pt.get_value())
                })
                .collect();
            view! {
                EuvChart {
                    title: title.clone()
                    kind: map_dynamic_chart_kind(*kind)
                    data: data
                    tokens: live_tok
                }
            }
        }
        EuvDynamicNode::Table { columns, rows } => {
            let schema: Vec<EuvDataGridColumn> = columns
                .iter()
                .enumerate()
                .map(|(idx, col_title): (usize, &String)| {
                    let mut col: EuvDataGridColumn =
                        EuvDataGridColumn::new(format!("dyn-col-{idx}"), col_title.clone());
                    col.set_width(DYN_TABLE_COL_WIDTH);
                    col
                })
                .collect();
            EuvDataGrid::new(schema, rows.clone(), live_tok)
                .page_size(12)
                .selectable(false)
                .searchable(true)
                .mount()
        }
        EuvDynamicNode::KeyValues { title, items } => {
            let map: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let desc_items: Vec<EuvDescriptionItem> = items
                .iter()
                .map(|kv: &DynamicKeyValue| {
                    EuvDescriptionItem::new(
                        interpolate_dynamic_template(kv.get_key(), &map),
                        interpolate_dynamic_template(kv.get_value(), &map),
                    )
                })
                .collect();
            let mut widget: EuvDescriptions = EuvDescriptions::new(desc_items, live_tok)
                .columns(2)
                .bordered(true);
            if !title.trim().is_empty() {
                widget = widget.title(title.clone());
            }
            widget.mount()
        }
        EuvDynamicNode::Canvas {
            width_px,
            height_px,
            ops,
        } => {
            let w: f32 = width_px.clamp(80.0, 960.0);
            let h: f32 = height_px.clamp(40.0, 640.0);
            let ops_owned: Vec<DynamicCanvasOp> = ops.clone();
            let canvas_style: Style = style! {
                Width(Length::Percent(100.0))
                MaxWidth(Length::Px(w))
                Height(Length::Px(h))
                Background(pal.get_background())
                Border::new(geo.get_border_width(), pal.get_border())
                Radius(geo.get_radius_md())
                FlexShrink(0.0)
            };
            let painter = move |bounds: Rect, dl: &mut DisplayList| {
                let lp: ThemePalette = live_tokens_untracked(live_tok).get_palette();
                let map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                let ox: f32 = bounds.get_x();
                let oy: f32 = bounds.get_y();
                dl.push(DrawCommand::PushClip(bounds));
                for op in ops_owned.iter() {
                    match op {
                        DynamicCanvasOp::Rect {
                            x,
                            y,
                            w: rw,
                            h: rh,
                            radius,
                            tone,
                            filled,
                        } => {
                            let col: Color = resolve_dynamic_tone_color(*tone, lp);
                            let (fill_c, border): (Color, Border) = if *filled {
                                (col, Border::new(0.0, COLOR_TRANSPARENT))
                            } else {
                                (COLOR_TRANSPARENT, Border::new(1.5, col))
                            };
                            dl.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(ox + *x, oy + *y, rw.max(1.0), rh.max(1.0)),
                                color: fill_c,
                                radius: CornerRadius::all(radius.max(0.0)),
                                border,
                            });
                        }
                        DynamicCanvasOp::Circle {
                            cx,
                            cy,
                            r,
                            tone,
                            filled,
                        } => {
                            let col: Color = resolve_dynamic_tone_color(*tone, lp);
                            let rad: f32 = r.max(1.0);
                            if *filled {
                                dl.push(DrawCommand::Circle {
                                    center: Point::new(ox + *cx, oy + *cy),
                                    radius: rad,
                                    color: col,
                                });
                            } else {
                                dl.push(DrawCommand::FillRoundedRect {
                                    rect: Rect::new(
                                        ox + *cx - rad,
                                        oy + *cy - rad,
                                        rad * 2.0,
                                        rad * 2.0,
                                    ),
                                    color: COLOR_TRANSPARENT,
                                    radius: CornerRadius::all(rad),
                                    border: Border::new(1.5, col),
                                });
                            }
                        }
                        DynamicCanvasOp::Line {
                            x1,
                            y1,
                            x2,
                            y2,
                            width,
                            tone,
                        } => {
                            let col: Color = resolve_dynamic_tone_color(*tone, lp);
                            dl.push(DrawCommand::Line {
                                from: Point::new(ox + *x1, oy + *y1),
                                to: Point::new(ox + *x2, oy + *y2),
                                color: col,
                                width: width.clamp(0.5, 16.0),
                            });
                        }
                        DynamicCanvasOp::Text {
                            x,
                            y,
                            text,
                            size,
                            tone,
                        } => {
                            let col: Color = resolve_dynamic_tone_color(*tone, lp);
                            let expanded: String = interpolate_dynamic_template(text, &map);
                            let mut ts: TextStyle = TextStyle::default();
                            let _: &mut TextStyle =
                                ts.set_font_size(size.clamp(9.0, 48.0)).set_color(col);
                            dl.push(DrawCommand::TextRun {
                                rect: Rect::new(
                                    ox + *x,
                                    oy + *y,
                                    (bounds.get_width() - *x).max(20.0),
                                    size.clamp(9.0, 48.0) * 1.4,
                                ),
                                text: expanded,
                                style: ts,
                            });
                        }
                    }
                }
                dl.push(DrawCommand::PopClip);
            };
            let canvas_node: NodeId = view! {
                canvas {
                    style: canvas_style
                    painter: painter
                }
            };
            let ctx: Context = current_context();
            let paint_scene: SceneHandle = ctx.get_scene().clone();
            let (canvas_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let _: BTreeMap<String, Value> = app_state_sig.get();
                    paint_scene.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(canvas_node, canvas_scope);
                },
                (),
            );
            canvas_node
        }
        EuvDynamicNode::WebView {
            title,
            url,
            height_px,
            ..
        } => {
            let map: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let resolved_title: String = interpolate_dynamic_template(title, &map);
            let resolved_url: String = interpolate_dynamic_template(url, &map);
            if !url.contains("{{") && !title.contains("{{") {
                return mount_webview_surface_card(
                    &resolved_title,
                    &resolved_url,
                    *height_px,
                    state,
                    live_tok,
                );
            }
            let title_tpl: String = title.clone();
            let url_tpl: String = url.clone();
            let h_px: f32 = *height_px;
            let st_web: AgentClientState = state.clone();
            let build_web = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = use_live_tokens(live_tok);
                let live_map: BTreeMap<String, Value> = app_state_sig.get();
                let next_title: String = interpolate_dynamic_template(&title_tpl, &live_map);
                let next_url: String = interpolate_dynamic_template(&url_tpl, &live_map);
                vec![mount_webview_surface_card(
                    &next_title,
                    &next_url,
                    h_px,
                    &st_web,
                    tok_now,
                )]
            };
            let host_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                FlexShrink(0.0)
            };
            view! {
                column {
                    style: host_style
                    bind_children: build_web
                }
            }
        }
        EuvDynamicNode::Button {
            label,
            variant,
            action_id,
        } => {
            let init_label: String =
                interpolate_dynamic_template(label, &app_state_sig.get_untracked());
            let clean_label: String = if init_label.trim().is_empty() {
                LIVE_BTN_FALLBACK_LABEL.to_string()
            } else {
                init_label
            };
            let action_owned: String = action_id.clone();
            let handlers_btn: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
            let st_btn: AgentClientState = state.clone();
            let mut btn: EuvButton = EuvButton::new(clean_label, live_tok);
            btn = match *variant {
                DynamicButtonVariant::Primary => btn,
                DynamicButtonVariant::Secondary => btn.secondary(),
                DynamicButtonVariant::Outline => btn.outline(),
                DynamicButtonVariant::Destructive => btn.destructive(),
                DynamicButtonVariant::Ghost => btn.ghost(),
            };
            btn.small()
                .on_click(move |_: &UiEvent| {
                    if let Some(ops) = handlers_btn.get(&action_owned) {
                        execute_dynamic_logic_ops(ops, app_state_sig, toast_sig, &st_btn, 0);
                    }
                })
                .mount()
        }
        EuvDynamicNode::Input {
            state_key,
            placeholder,
        } => {
            let init_str: String = app_state_sig
                .get_untracked()
                .get(state_key)
                .map(format_dynamic_value)
                .unwrap_or_default();
            let input_sig: Signal<String> = Signal::new(init_str);
            let input_node: NodeId = view! {
                EuvInput {
                    value: input_sig
                    placeholder: placeholder.clone()
                    tokens: live_tok
                }
            };
            let key_to_state: String = state_key.clone();
            let key_from_state: String = state_key.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let typed: String = input_sig.get();
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let prev_str: String = map
                        .get(&key_to_state)
                        .map(format_dynamic_value)
                        .unwrap_or_default();
                    if prev_str != typed {
                        let _: Option<Value> =
                            map.insert(key_to_state.clone(), Value::String(typed));
                        let _: bool = app_state_sig.set(map);
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    let next_str: String = map
                        .get(&key_from_state)
                        .map(format_dynamic_value)
                        .unwrap_or_default();
                    let _: bool = input_sig.set_if_changed(next_str);
                })
            });
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(input_node, sync_scope);
                },
                (),
            );
            input_node
        }
        EuvDynamicNode::Switch { state_key, label } => {
            let init_checked: bool = app_state_sig
                .get_untracked()
                .get(state_key)
                .is_some_and(value_is_truthy);
            let checked_sig: Signal<bool> = Signal::new(init_checked);
            let sw_node: NodeId = view! {
                EuvSwitch {
                    checked: checked_sig
                    label: label.clone()
                    tokens: live_tok
                }
            };
            let key_to_state: String = state_key.clone();
            let key_from_state: String = state_key.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let flag: bool = checked_sig.get();
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let prev: bool = map.get(&key_to_state).is_some_and(value_is_truthy);
                    if prev != flag {
                        let _: Option<Value> = map.insert(key_to_state.clone(), Value::Bool(flag));
                        let _: bool = app_state_sig.set(map);
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    let next_flag: bool = map.get(&key_from_state).is_some_and(value_is_truthy);
                    let _: bool = checked_sig.set_if_changed(next_flag);
                })
            });
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(sw_node, sync_scope);
                },
                (),
            );
            sw_node
        }
        EuvDynamicNode::Slider {
            state_key,
            min,
            max,
            step,
        } => {
            let lo: f32 = if min.is_finite() { *min } else { 0.0 };
            let hi: f32 = if max.is_finite() && *max > lo {
                *max
            } else {
                lo + 100.0
            };
            let step_val: f32 = if step.is_finite() && *step > 0.0 {
                *step
            } else {
                1.0
            };
            let init_num: f32 = app_state_sig
                .get_untracked()
                .get(state_key)
                .and_then(|v: &Value| v.as_f64())
                .map(|n: f64| (n as f32).clamp(lo, hi))
                .unwrap_or(lo);
            let slider_sig: Signal<f32> = Signal::new(init_num);
            let slider_node: NodeId = view! {
                EuvSlider {
                    value: slider_sig
                    min: lo
                    max: hi
                    tokens: live_tok
                }
            };
            let key_to_state: String = state_key.clone();
            let key_from_state: String = state_key.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let raw: f32 = slider_sig.get();
                    let quantized: f32 =
                        (((raw - lo) / step_val).round() * step_val + lo).clamp(lo, hi);
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let prev: f32 = map
                        .get(&key_to_state)
                        .and_then(|v: &Value| v.as_f64())
                        .map(|n: f64| n as f32)
                        .unwrap_or(f32::NAN);
                    if !prev.is_finite() || (prev - quantized).abs() > 1e-4 {
                        let _: Option<Value> =
                            map.insert(key_to_state.clone(), Value::from(f64::from(quantized)));
                        let _: bool = app_state_sig.set(map);
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    if let Some(next_num) = map
                        .get(&key_from_state)
                        .and_then(|v: &Value| v.as_f64())
                        .map(|n: f64| (n as f32).clamp(lo, hi))
                    {
                        let cur: f32 = slider_sig.get_untracked();
                        if (cur - next_num).abs() > 1e-4 {
                            let _: bool = slider_sig.set(next_num);
                        }
                    }
                })
            });
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(slider_node, sync_scope);
                },
                (),
            );
            slider_node
        }
        EuvDynamicNode::Select { state_key, options } => {
            let opts: Vec<String> = options.clone();
            let init_str: String = app_state_sig
                .get_untracked()
                .get(state_key)
                .map(format_dynamic_value)
                .unwrap_or_default();
            let init_idx: usize = opts
                .iter()
                .position(|opt: &String| opt == &init_str)
                .unwrap_or(0);
            let sel_sig: Signal<usize> = Signal::new(init_idx);
            let open_sig: Signal<bool> = Signal::new(false);
            let sel_node: NodeId = view! {
                EuvSelect {
                    options: opts.clone()
                    selected: sel_sig
                    open: open_sig
                    tokens: live_tok
                }
            };
            let key_to_state: String = state_key.clone();
            let key_from_state: String = state_key.clone();
            let opts_to_state: Vec<String> = opts.clone();
            let opts_from_state: Vec<String> = opts;
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let idx: usize = sel_sig.get();
                    if let Some(chosen) = opts_to_state.get(idx) {
                        let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                        let prev: String = map
                            .get(&key_to_state)
                            .map(format_dynamic_value)
                            .unwrap_or_default();
                        if prev != *chosen {
                            let _: Option<Value> =
                                map.insert(key_to_state.clone(), Value::String(chosen.clone()));
                            let _: bool = app_state_sig.set(map);
                        }
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    let current_str: String = map
                        .get(&key_from_state)
                        .map(format_dynamic_value)
                        .unwrap_or_default();
                    if let Some(idx) = opts_from_state
                        .iter()
                        .position(|opt: &String| opt == &current_str)
                    {
                        let _: bool = sel_sig.set_if_changed(idx);
                    }
                })
            });
            let ctx: Context = current_context();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(sel_node, sync_scope);
                },
                (),
            );
            sel_node
        }
    }
}
