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
