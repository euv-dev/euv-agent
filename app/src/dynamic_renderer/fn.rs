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
    match block {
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
        } => {
            let alert_node: NodeId = view! {
                EuvAlert {
                    title: command_or_path.clone()
                    description: risk_summary.clone()
                    tone: EuvTone::Warning
                    tokens: live_tok
                }
            };
            let id_approve: String = approval_id.clone();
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
            let id_deny: String = approval_id.clone();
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
            if *allow_yolo_shortcut {
                let id_yolo: String = approval_id.clone();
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
            let col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_SM)
            };
            let body: NodeId = view! {
                column {
                    style: col_style
                    { alert_node }
                    { actions_node }
                }
            };
            view! {
                EuvCard {
                    title: title.clone()
                    subtitle: GATE_SUBTITLE.to_string()
                    tokens: live_tok
                    { body }
                }
            }
        }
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
    }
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
    view! {
        EuvCard {
            title: STREAMING_UI_CARD_TITLE.to_string()
            subtitle: format!("```{tag} ({bytes_received} bytes)")
            tokens: live_tok
            { sk_node }
        }
    }
}
