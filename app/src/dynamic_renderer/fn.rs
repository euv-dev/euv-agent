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
pub(crate) fn map_dynamic_tone(tone: DynamicTone) -> EuvTone {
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
pub(crate) fn map_dynamic_chart_kind(kind: DynamicChartKind) -> EuvChartKind {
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_dynamic_ui_block(
    block: &DynamicUiBlock,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        DynamicUiBlockView {
            block: block.clone()
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Maps a protocol [`DynamicButtonVariant`] onto its `euv-ui` [`EuvButtonVariant`].
///
/// # Arguments
///
/// - `DynamicButtonVariant` - Protocol button variant.
///
/// # Returns
///
/// - `EuvButtonVariant` - Equivalent `euv-ui` button variant.
#[must_use]
fn map_dynamic_button_variant(variant: DynamicButtonVariant) -> EuvButtonVariant {
    match variant {
        DynamicButtonVariant::Primary => EuvButtonVariant::Primary,
        DynamicButtonVariant::Secondary => EuvButtonVariant::Secondary,
        DynamicButtonVariant::Outline => EuvButtonVariant::Outline,
        DynamicButtonVariant::Destructive => EuvButtonVariant::Destructive,
        DynamicButtonVariant::Ghost => EuvButtonVariant::Ghost,
    }
}

/// Computes a balanced column count for `MetricGrid` rows so cards share row width evenly without leaving a single orphan card wrapped onto the last row.
///
/// # Arguments
///
/// - `usize` - Number of metric cards in the grid.
/// - `f32` - Available viewport width in logical pixels.
///
/// # Returns
///
/// - `usize` - Balanced column count for the grid.
fn resolve_balanced_metric_grid_columns(item_count: usize, viewport_width: f32) -> usize {
    if item_count <= 1 {
        return 1;
    }
    let max_cols: usize = if viewport_width < 480.0 {
        2
    } else if viewport_width < 820.0 {
        3
    } else {
        4
    };
    let cap: usize = max_cols.min(item_count);
    if item_count <= cap {
        return item_count;
    }
    for cols in (2..=cap).rev() {
        if item_count % cols != 1 {
            return cols;
        }
    }
    cap.max(1)
}

/// Renders a validated [`DynamicUiBlock`] backing [`DynamicUiBlockView`].
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Validated dynamic UI block specification.
/// - `&AgentClientState` - Reactive client state receiving interactive callbacks.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` scene node.
#[must_use]
pub(crate) fn render_dynamic_ui_block(
    block: &DynamicUiBlock,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let card_no_shrink: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
    };
    let inner: NodeId = match block {
        DynamicUiBlock::MetricGrid { title, items } => {
            let vp_w: f32 = EuvHooks::use_viewport_size().get_untracked().get_width();
            let cols_per_row: usize = resolve_balanced_metric_grid_columns(items.len(), vp_w);
            let mut row_nodes: Vec<NodeId> = Vec::new();
            for chunk in items.chunks(cols_per_row) {
                let mut cells: Vec<NodeId> = Vec::with_capacity(chunk.len());
                for item in chunk.iter() {
                    let card: NodeId = view! {
                        EuvStatCard {
                            label: item.get_label().clone()
                            value: item.get_value().clone()
                            caption: item.get_delta().clone()
                            tokens: live_tok
                        }
                    };
                    let ctx_mg: Context = Context::current();
                    ctx_mg.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(card) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_flex_grow(1.0)
                                    .set_min_width(Length::Number(0.0));
                            }
                        },
                        (),
                    );
                    let cell_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Flex::Basis(Length::Number(0.0))
                        Width::Min(Length::Number(0.0))
                        Flex::Direction(FlexDirection::Column)
                        Flex::AlignItems(AlignItems::Stretch)
                    };
                    let cell: NodeId = view! {
                        column {
                            style: cell_style
                            { card }
                        }
                    };
                    cells.push(cell);
                }
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Stretch)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let row_node: NodeId = view! {
                    row {
                        style: row_style
                        ..cells
                    }
                };
                row_nodes.push(row_node);
            }
            let grid_col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let grid_node: NodeId = view! {
                column {
                    style: grid_col_style
                    ..row_nodes
                }
            };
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
            let grid_node: NodeId = view! {
                EuvDataGrid {
                    columns: schema
                    rows: rows.clone()
                    page_size: 24
                    selectable: false
                    searchable: true
                    tokens: live_tok
                }
            };
            let geo: ThemeGeometry = live_tok.get_geometry();
            let table_wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::One)
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(10.0, 12.0, 10.0, 12.0))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geo.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            };
            let table_title_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_foreground())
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
            let code_node: NodeId = view! {
                EuvCodeBlock {
                    code: code.clone()
                    tokens: live_tok
                    language: EuvCodeLanguage::from(language.as_str())
                    filename: filename.clone()
                    show_line_numbers: true
                    highlight_lines: highlight_lines.clone()
                    size_mode: EuvCodeBlockSizeMode::AutoExpandHeight
                }
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let title_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_foreground())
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
                DiffViewMode::Auto
            } else {
                DiffViewMode::Unified
            };
            let resolved_new_title: String = if title.trim().is_empty()
                || title.trim() == new_title.trim()
                || title.trim() == old_title.trim()
            {
                new_title.clone()
            } else if new_title.trim().is_empty() {
                title.clone()
            } else {
                format!("{title} · {new_title}")
            };
            let diff_scroll_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Max(Length::Number(420.0))
                Flex::Direction(FlexDirection::Column)
                Flex::Shrink(FlexFactor::None)
                Layout::Overflow(Overflow::Scroll)
            };
            let diff_node_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                scroll {
                    style: diff_scroll_style
                    EuvDiffViewer {
                        old_text: old_text.clone()
                        new_text: new_text.clone()
                        tokens: live_tok
                        old_title: old_title.clone()
                        new_title: resolved_new_title
                        mode: diff_mode
                        style: diff_node_style
                    }
                }
            }
        }
        DynamicUiBlock::JsonInspector { title, json_source } => {
            view! {
                EuvJsonTree {
                    source: json_source.clone()
                    tokens: live_tok
                    title: title.clone()
                    default_expand_depth: 2
                    show_search: true
                }
            }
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
                watch!((selected) => move |selected_opt: Option<usize>| {
                    if let Some(idx) = selected_opt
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
            let ctx: Context = Context::current();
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
            let mut action_row_nodes: Vec<NodeId> = Vec::with_capacity(actions.len());
            let mut primary_used: bool = false;
            for item in actions.iter() {
                let cmd_str: String = item.get_command().clone();
                let st_click: AgentClientState = state.clone();
                let on_act = move |_: &Event| {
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
                let btn_variant: EuvButtonVariant = map_dynamic_button_variant(effective_variant);
                let btn_node: NodeId = view! {
                    EuvButton {
                        label: item.get_label().clone()
                        tokens: live_tok
                        variant: btn_variant
                        small()
                        on_click: on_act
                    }
                };
                action_row_nodes.push(btn_node);
            }
            let row_node: NodeId = view! {
                EuvActionRow {
                    ..action_row_nodes
                }
            };
            let geo: ThemeGeometry = live_tok.get_geometry();
            let panel_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(10.0, 14.0, 10.0, 14.0))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geo.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            let title_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_foreground())
            };
            let sub_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(palette.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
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
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(palette.get_muted_foreground())
            };
            let body_col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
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
            view! {
                EuvDescriptions {
                    title: title.clone()
                    items: desc_items
                    columns: 2
                    bordered: true
                    tokens: live_tok
                }
            }
        }
        DynamicUiBlock::ApprovalGate {
            approval_id,
            title,
            command_or_path,
            risk_summary,
            allow_yolo_shortcut,
        } => view! {
            ApprovalGateCard {
                approval_id: approval_id.as_str()
                title: title.as_str()
                command_or_path: command_or_path.as_str()
                risk_summary: risk_summary.as_str()
                allow_yolo_shortcut: *allow_yolo_shortcut
                state: state.clone()
                tokens: live_tok
            }
        },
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
            let grid_node: NodeId = view! {
                EuvStatGrid {
                    { c1 }
                    { c2 }
                    { c3 }
                }
            };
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
        } => view! {
            WebviewSurfaceCard {
                title: title.as_str()
                url: url.as_str()
                height_px: *height_px
                state: state.clone()
                tokens: live_tok
            }
        },
        DynamicUiBlock::LiveEuvApp {
            app_id,
            title,
            initial_state,
            root,
            handlers,
        } => view! {
            LiveEuvAppView {
                app_id: app_id.as_str()
                title: title.as_str()
                initial_state: initial_state.clone()
                root: root.as_ref().clone()
                handlers: handlers.clone()
                state: state.clone()
                tokens: live_tok
            }
        },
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_approval_gate_card(
    approval_id: &str,
    title: &str,
    command_or_path: &str,
    risk_summary: &str,
    allow_yolo_shortcut: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        ApprovalGateCard {
            approval_id: approval_id
            title: title
            command_or_path: command_or_path
            risk_summary: risk_summary
            allow_yolo_shortcut: allow_yolo_shortcut
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders an interactive tool approval gate card backing [`ApprovalGateCard`].
///
/// # Arguments
///
/// - `&str` - Unique approval request identifier.
/// - `&str` - Human-readable approval heading.
/// - `&str` - Command or path requesting approval.
/// - `&str` - Risk summary text.
/// - `bool` - Whether the `/yolo` shortcut is shown.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive permission gate card handle.
#[must_use]
pub(crate) fn render_approval_gate_card(
    approval_id: &str,
    title: &str,
    command_or_path: &str,
    risk_summary: &str,
    allow_yolo_shortcut: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let (warn_bg, _): (Color, Color) = EuvTone::Warning.colors(pal);
    let card_bg: Color = pal.get_card();
    let header_bg: Color = ThemeTokens::blend_over(warn_bg.with_alpha(30), card_bg);
    let code_bg: Color = ThemeTokens::blend_over(pal.get_muted().with_alpha(180), card_bg);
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
    let gate_loc: AppLocale = state.active_locale_untracked();
    let badge: NodeId = view! {
        EuvBadge {
            label: t(gate_loc, I18N_KEY_APPROVAL_TITLE).to_string()
            tone: EuvTone::Warning
            tokens: live_tok
        }
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(heading_fg)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let id_tag_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Color(pal.get_muted_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let id_label: String = format!("#{approval_id}");
    let head_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(8.0, 12.0, 8.0, 12.0))
        Paint::Background(header_bg)
        Flex::Shrink(FlexFactor::None)
    };
    let cmd_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Percent(100.0))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(12.0))
        Text::LineHeight(LineHeight::Number(1.42))
        Text::Color(code_fg)
        Text::Overflow(TextOverflow::Wrap)
        Text::SelectMode(TextSelectMode::SelectAndCopy)
    };
    let cmd_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::new(7.0, 10.0, 7.0, 10.0))
        Paint::Background(code_bg)
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Flex::Shrink(FlexFactor::None)
    };
    let summary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::LineHeight(LineHeight::Number(1.40))
        Text::Color(summary_fg)
        Text::Overflow(TextOverflow::Wrap)
    };
    let id_approve: String = approval_id.to_string();
    let st_approve: AgentClientState = state.clone();
    let on_approve = move |_: &Event| {
        st_approve.resolve_approval_async(&id_approve, true, false);
    };
    let approve_btn: NodeId = view! {
        EuvButton {
            label: t(gate_loc, I18N_KEY_APPROVAL_ALLOW_ONCE).to_string()
            tokens: live_tok
            small()
            on_click: on_approve
        }
    };
    let id_deny: String = approval_id.to_string();
    let st_deny: AgentClientState = state.clone();
    let on_deny = move |_: &Event| {
        st_deny.resolve_approval_async(&id_deny, false, false);
    };
    let deny_btn: NodeId = view! {
        EuvButton {
            label: t(gate_loc, I18N_KEY_APPROVAL_DENY).to_string()
            tokens: live_tok
            destructive()
            small()
            on_click: on_deny
        }
    };
    let mut action_nodes: Vec<NodeId> = vec![approve_btn];
    if allow_yolo_shortcut {
        let id_yolo: String = approval_id.to_string();
        let st_yolo: AgentClientState = state.clone();
        let on_yolo = move |_: &Event| {
            st_yolo.resolve_approval_async(&id_yolo, true, true);
        };
        let yolo_btn: NodeId = view! {
            EuvButton {
                label: t(gate_loc, I18N_KEY_APPROVAL_YOLO).to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_yolo
            }
        };
        action_nodes.push(yolo_btn);
    }
    action_nodes.push(deny_btn);
    let actions_node: NodeId = view! {
        EuvActionRow {
            ..action_nodes
        }
    };
    let body_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(8.0, 12.0, 10.0, 12.0))
        Flex::Shrink(FlexFactor::None)
    };
    let main_col_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
    };
    let rail_style: Style = style! {
        Width::Size(Length::Number(GATE_ACCENT_RAIL_PX))
        Flex::Shrink(FlexFactor::None)
        Flex::AlignSelf(AlignSelf::Stretch)
        Paint::Background(warn_bg)
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(0.0))
        Paint::Background(card_bg)
        Paint::Border(Border::new(1.5, warn_bg))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_pending_approval_dock(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        PendingApprovalDock {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the sticky pending-approval dock backing [`PendingApprovalDock`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted sticky pending-approval dock handle.
#[must_use]
pub(crate) fn render_pending_approval_dock(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let has_initial: bool = blocks_sig
        .get_untracked()
        .iter()
        .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
    let st_dock: AgentClientState = state.clone();
    let build_pending_cards = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live_tok.get_palette();
        let blocks: Vec<DynamicUiBlock> = blocks_sig.get();
        let mut pending_gates: Vec<&DynamicUiBlock> = Vec::new();
        let mut seen_ids: BTreeSet<&str> = BTreeSet::new();
        for blk in blocks.iter() {
            if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk
                && seen_ids.insert(approval_id.as_str())
            {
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
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_muted_foreground())
                Flex::Shrink(FlexFactor::None)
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
                nodes.push(view! {
                    ApprovalGateCard {
                        approval_id: approval_id.as_str()
                        title: title.as_str()
                        command_or_path: command_or_path.as_str()
                        risk_summary: risk_summary.as_str()
                        allow_yolo_shortcut: *allow_yolo_shortcut
                        state: st_dock.clone()
                        tokens: live_tok
                    }
                });
            }
        }
        if total > GATE_DOCK_MAX_VISIBLE {
            let rem: usize = total - GATE_DOCK_MAX_VISIBLE;
            let more_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Color(pal.get_muted_foreground())
                Flex::Shrink(FlexFactor::None)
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
    let ctx: Context = Context::current();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let init_max_h: f32 = (vp_sig.get_untracked().get_height() * 0.42).clamp(160.0, 300.0);
    let dock_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(init_max_h))
        Height::Min(Length::Number(0.0))
        if has_initial { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Layout::Overflow(Overflow::Scroll)
        Flex::Shrink(FlexFactor::None)
    };
    let mut dock_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            node_ref: dock_node
            style: dock_style
            role: A11yRole::Group
            a11y_label: GATE_DOCK_A11Y.to_string()
            bind_children: build_pending_cards
        }
    };
    let handle_vis: SceneHandle = ctx.get_scene().clone();
    let handle_vp: SceneHandle = ctx.get_scene().clone();
    let (vis_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next_max_h: f32 = (vp_sig.get().get_height() * 0.42).clamp(160.0, 300.0);
            handle_vp.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(dock_node) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_max_height(Length::Number(next_max_h));
                        tree.mark_dirty(dock_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_streaming_ui_placeholder(
    tag: &str,
    bytes_received: usize,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        StreamingUiPlaceholder {
            tag: tag
            bytes_received: bytes_received
            tokens: tokens
        }
    }
}

/// Renders the streaming UI placeholder card backing [`StreamingUiPlaceholder`].
///
/// # Arguments
///
/// - `&str` - Dynamic block tag currently streaming.
/// - `usize` - Bytes received so far.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted placeholder card handle.
#[must_use]
pub(crate) fn render_streaming_ui_placeholder(
    tag: &str,
    bytes_received: usize,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let sk_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(48.0))
    };
    let sk_node: NodeId = view! {
        EuvSkeleton {
            tokens: live_tok
            style: Some(sk_style)
        }
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_webview_surface_card(
    title: &str,
    url: &str,
    height_px: f32,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        WebviewSurfaceCard {
            title: title
            url: url
            height_px: height_px
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the interactive webview surface card backing [`WebviewSurfaceCard`].
///
/// # Arguments
///
/// - `&str` - Card display title.
/// - `&str` - Target webview URL.
/// - `f32` - Requested logical height in pixels.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive WebView surface card node handle.
#[must_use]
pub(crate) fn render_webview_surface_card(
    title: &str,
    url: &str,
    height_px: f32,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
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
    let open_btn: NodeId = view! {
        EuvButton {
            label: BTN_OPEN_WEBVIEW.to_string()
            tokens: init_tok
            small()
            fill(true)
            on_click: move |_: &Event| {
                let _: bool = st_open.open_dynamic_webview(&open_url, &open_title);
            }
        }
    };
    let reload_url: String = clean_url.clone();
    let reload_title: String = clean_title.clone();
    let st_reload: AgentClientState = state.clone();
    let reload_btn: NodeId = view! {
        EuvButton {
            label: BTN_RELOAD_WEBVIEW.to_string()
            tokens: init_tok
            outline()
            small()
            fill(true)
            on_click: move |_: &Event| {
                let _: bool = st_reload.open_dynamic_webview(&reload_url, &reload_title);
            }
        }
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(10.0, 12.0, 10.0, 12.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Flex::Shrink(FlexFactor::None)
    };
    let head_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let url_pill_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(Edges::new(6.0, 10.0, 6.0, 10.0))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
    };
    let url_text_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.5))
        Text::Color(pal.get_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Text::SelectMode(TextSelectMode::SelectAndCopy)
    };
    let caption_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let actions_cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let actions_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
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
                column {
                    style: actions_cell_style
                    { open_btn }
                }
                column {
                    style: actions_cell_style
                    { reload_btn }
                }
            }
        }
    }
}

/// Parses an optional hex color string (`#RGB`, `#RRGGBB`, or `#RRGGBBAA`) into a [`Color`].
///
/// # Arguments
///
/// - `&str` - Candidate hex color string.
///
/// # Returns
///
/// - `Option<Color>` - Parsed RGBA color or `None` when empty or invalid.
#[must_use]
fn parse_dynamic_hex_color(raw: &str) -> Option<Color> {
    let hex: &str = raw.trim().strip_prefix('#')?;
    if !hex.is_ascii() {
        return None;
    }
    let bytes: &[u8] = hex.as_bytes();
    match bytes.len() {
        3 => {
            let r: u8 = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g: u8 = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b: u8 = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some(Color::rgb(r, g, b))
        }
        6 => {
            let r: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Color::rgb(r, g, b))
        }
        8 => {
            let r: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a: u8 = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Color::rgba(r, g, b, a))
        }
        _ => None,
    }
}

/// Builds a merged state lookup map overlaying scoped `Repeat` loop variables on top of `base`.
///
/// # Arguments
///
/// - `&BTreeMap<String, Value>` - Reactive app state map.
/// - `&BTreeMap<String, Value>` - Scoped loop variables (`item`, `index`, etc.).
///
/// # Returns
///
/// - `BTreeMap<String, Value>` - Merged read-only evaluation map.
#[must_use]
fn merged_dynamic_state(
    base: &BTreeMap<String, Value>,
    locals: &BTreeMap<String, Value>,
) -> BTreeMap<String, Value> {
    if locals.is_empty() {
        return base.clone();
    }
    let mut out: BTreeMap<String, Value> = base.clone();
    for (k, v) in locals.iter() {
        let _: Option<Value> = out.insert(k.clone(), v.clone());
    }
    out
}

/// Evaluates a dynamic value expression supporting JSON literals, `{{...}}` templates, and sandboxed expressions.
///
/// # Arguments
///
/// - `&str` - Raw value expression string.
/// - `&BTreeMap<String, Value>` - Merged state and loop-local lookup map.
///
/// # Returns
///
/// - `Value` - Evaluated JSON value.
#[must_use]
fn eval_dynamic_value_expr(expr: &str, eval_map: &BTreeMap<String, Value>) -> Value {
    let trimmed: &str = expr.trim();
    if trimmed.is_empty() {
        return Value::Null;
    }
    let expanded: String = if trimmed.contains("{{") {
        DynamicUiBlock::interpolate_template(trimmed, eval_map)
    } else {
        trimmed.to_string()
    };
    let clean: &str = expanded.trim();
    let is_json_container: bool = (clean.starts_with('{') && clean.ends_with('}'))
        || (clean.starts_with('[') && clean.ends_with(']'));
    if is_json_container && let Ok(parsed) = from_str::<Value>(clean) {
        return parsed;
    }
    if let Ok(val) = DynamicUiBlock::evaluate_expr(trimmed, eval_map)
        && !val.is_null()
    {
        return val;
    }
    if let Ok(parsed) = from_str::<Value>(clean) {
        return parsed;
    }
    Value::String(expanded)
}

/// Evaluates a zero-based non-negative array index expression against `eval_map`.
///
/// # Arguments
///
/// - `&str` - Index expression or template (for example `"index"`, `"0"`, or `"{{idx}}"`).
/// - `&BTreeMap<String, Value>` - Merged state and loop-local lookup map.
///
/// # Returns
///
/// - `Option<usize>` - Parsed non-negative array index when valid.
#[must_use]
fn eval_dynamic_index_expr(expr: &str, eval_map: &BTreeMap<String, Value>) -> Option<usize> {
    let trimmed: &str = expr.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(val) = DynamicUiBlock::evaluate_expr(trimmed, eval_map) {
        if let Some(u) = val.as_u64() {
            return Some(u as usize);
        }
        if let Some(f) = val.as_f64()
            && f.is_finite()
            && f >= 0.0
        {
            return Some(f.round() as usize);
        }
        if let Some(s) = val.as_str()
            && let Ok(u) = s.trim().parse::<usize>()
        {
            return Some(u);
        }
    }
    let expanded: String = DynamicUiBlock::interpolate_template(trimmed, eval_map);
    expanded.trim().parse::<usize>().ok()
}

/// Generates 3D vertices and triangle face indices for a [`Dynamic3dShape`] primitive.
///
/// # Arguments
///
/// - `Dynamic3dShape` - Requested geometric primitive shape.
///
/// # Returns
///
/// - `(Vec<[f32; 3]>, Vec<[usize; 3]>)` - Mesh vertex positions and counter-clockwise triangle index triples.
#[must_use]
fn build_dynamic_3d_mesh(shape: Dynamic3dShape) -> (Vec<[f32; 3]>, Vec<[usize; 3]>) {
    match shape {
        Dynamic3dShape::Cube => {
            let verts: Vec<[f32; 3]> = vec![
                [-0.85, -0.85, -0.85],
                [0.85, -0.85, -0.85],
                [0.85, 0.85, -0.85],
                [-0.85, 0.85, -0.85],
                [-0.85, -0.85, 0.85],
                [0.85, -0.85, 0.85],
                [0.85, 0.85, 0.85],
                [-0.85, 0.85, 0.85],
            ];
            let tris: Vec<[usize; 3]> = vec![
                [0, 2, 1],
                [0, 3, 2],
                [4, 5, 6],
                [4, 6, 7],
                [0, 1, 5],
                [0, 5, 4],
                [2, 3, 7],
                [2, 7, 6],
                [1, 2, 6],
                [1, 6, 5],
                [3, 0, 4],
                [3, 4, 7],
            ];
            (verts, tris)
        }
        Dynamic3dShape::Octahedron => {
            let verts: Vec<[f32; 3]> = vec![
                [0.0, 1.15, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [-1.0, 0.0, 0.0],
                [0.0, 0.0, -1.0],
                [0.0, -1.15, 0.0],
            ];
            let tris: Vec<[usize; 3]> = vec![
                [0, 2, 1],
                [0, 3, 2],
                [0, 4, 3],
                [0, 1, 4],
                [5, 1, 2],
                [5, 2, 3],
                [5, 3, 4],
                [5, 4, 1],
            ];
            (verts, tris)
        }
        Dynamic3dShape::Pyramid => {
            let verts: Vec<[f32; 3]> = vec![
                [0.0, 1.05, 0.0],
                [-0.95, -0.75, -0.95],
                [0.95, -0.75, -0.95],
                [0.95, -0.75, 0.95],
                [-0.95, -0.75, 0.95],
            ];
            let tris: Vec<[usize; 3]> = vec![
                [0, 1, 2],
                [0, 2, 3],
                [0, 3, 4],
                [0, 4, 1],
                [1, 3, 2],
                [1, 4, 3],
            ];
            (verts, tris)
        }
        Dynamic3dShape::Sphere => {
            let rings: usize = 8;
            let segs: usize = 12;
            let mut verts: Vec<[f32; 3]> = Vec::new();
            let mut tris: Vec<[usize; 3]> = Vec::new();
            for r in 0..=rings {
                let phi: f32 = PI * (r as f32) / (rings as f32);
                let y: f32 = phi.cos() * 1.05;
                let ring_r: f32 = phi.sin() * 1.05;
                for s in 0..segs {
                    let theta: f32 = 2.0 * PI * (s as f32) / (segs as f32);
                    verts.push([ring_r * theta.cos(), y, ring_r * theta.sin()]);
                }
            }
            for r in 0..rings {
                for s in 0..segs {
                    let next_s: usize = (s + 1) % segs;
                    let a: usize = r * segs + s;
                    let b: usize = r * segs + next_s;
                    let c: usize = (r + 1) * segs + s;
                    let d: usize = (r + 1) * segs + next_s;
                    tris.push([a, c, b]);
                    tris.push([b, c, d]);
                }
            }
            (verts, tris)
        }
        Dynamic3dShape::Torus => {
            let major_segs: usize = 12;
            let minor_segs: usize = 8;
            let major_r: f32 = 0.82;
            let minor_r: f32 = 0.34;
            let mut verts: Vec<[f32; 3]> = Vec::new();
            let mut tris: Vec<[usize; 3]> = Vec::new();
            for i in 0..major_segs {
                let u: f32 = 2.0 * PI * (i as f32) / (major_segs as f32);
                let cu: f32 = u.cos();
                let su: f32 = u.sin();
                for j in 0..minor_segs {
                    let v: f32 = 2.0 * PI * (j as f32) / (minor_segs as f32);
                    let cv: f32 = v.cos();
                    let sv: f32 = v.sin();
                    let ring: f32 = major_r + minor_r * cv;
                    verts.push([ring * cu, minor_r * sv, ring * su]);
                }
            }
            for i in 0..major_segs {
                let ni: usize = (i + 1) % major_segs;
                for j in 0..minor_segs {
                    let nj: usize = (j + 1) % minor_segs;
                    let a: usize = i * minor_segs + j;
                    let b: usize = ni * minor_segs + j;
                    let c: usize = i * minor_segs + nj;
                    let d: usize = ni * minor_segs + nj;
                    tris.push([a, b, c]);
                    tris.push([b, d, c]);
                }
            }
            (verts, tris)
        }
    }
}

/// Paints a rotatable shaded and wireframe 3D mesh primitive directly onto an `euv` [`DisplayList`].
///
/// # Arguments
///
/// - `&mut DisplayList` - Target GPU vector display list.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `&[[f32; 3]]` - Precomputed 3D mesh vertices.
/// - `&[[usize; 3]]` - Precomputed 3D mesh triangle indices.
/// - `(f32, f32)` - Camera yaw and pitch in radians.
/// - `Color` - Accent tint color for shaded faces and wireframe edges.
/// - `ThemePalette` - Active theme palette for background and edge contrast.
fn paint_dynamic_viewport_3d(
    dl: &mut DisplayList,
    bounds: Rect,
    verts: &[[f32; 3]],
    tris: &[[usize; 3]],
    camera: (f32, f32),
    accent: Color,
    pal: ThemePalette,
) {
    let (yaw, pitch): (f32, f32) = camera;
    dl.push(DrawCommand::PushClip(bounds));
    let cy: f32 = yaw.cos();
    let sy: f32 = yaw.sin();
    let cp: f32 = pitch.cos();
    let sp: f32 = pitch.sin();
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy_px: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let focal: f32 = bounds.get_width().min(bounds.get_height()) * 0.92;
    let mut transformed: Vec<[f32; 3]> = Vec::with_capacity(verts.len());
    let mut projected: Vec<Point> = Vec::with_capacity(verts.len());
    for v in verts.iter() {
        let x1: f32 = v[0] * cy + v[2] * sy;
        let z1: f32 = -v[0] * sy + v[2] * cy;
        let y2: f32 = v[1] * cp - z1 * sp;
        let z2: f32 = v[1] * sp + z1 * cp;
        transformed.push([x1, y2, z2]);
        let depth: f32 = (z2 + 3.4).max(0.6);
        let px: f32 = cx + (x1 * focal) / depth;
        let py: f32 = cy_px - (y2 * focal) / depth;
        projected.push(Point::new(px, py));
    }
    let mut sorted_faces: Vec<(f32, [usize; 3], f32)> = Vec::with_capacity(tris.len());
    for tri in tris.iter() {
        let a: [f32; 3] = transformed[tri[0]];
        let b: [f32; 3] = transformed[tri[1]];
        let c: [f32; 3] = transformed[tri[2]];
        let ux: f32 = b[0] - a[0];
        let uy: f32 = b[1] - a[1];
        let uz: f32 = b[2] - a[2];
        let vx: f32 = c[0] - a[0];
        let vy: f32 = c[1] - a[1];
        let vz: f32 = c[2] - a[2];
        let nx: f32 = uy * vz - uz * vy;
        let ny: f32 = uz * vx - ux * vz;
        let nz: f32 = ux * vy - uy * vx;
        let nlen: f32 = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
        let lum: f32 = ((nx * 0.45 + ny * 0.65 - nz * 0.62) / nlen)
            .abs()
            .clamp(0.22, 1.0);
        let avg_z: f32 = (a[2] + b[2] + c[2]) / 3.0;
        sorted_faces.push((avg_z, *tri, lum));
    }
    sorted_faces
        .sort_by(|a: &(f32, [usize; 3], f32), b: &(f32, [usize; 3], f32)| b.0.total_cmp(&a.0));
    let edge_color: Color = ThemeTokens::blend_over(accent.with_alpha(230), pal.get_foreground());
    for (_, tri, lum) in sorted_faces.into_iter() {
        let p0: Point = projected[tri[0]];
        let p1: Point = projected[tri[1]];
        let p2: Point = projected[tri[2]];
        let shade_alpha: u8 = ((1.0 - lum).clamp(0.0, 1.0) * 255.0).round() as u8;
        let face_col: Color =
            ThemeTokens::blend_over(pal.get_background().with_alpha(shade_alpha), accent)
                .with_alpha(195);
        dl.push(DrawCommand::Triangle {
            p0,
            p1,
            p2,
            color: face_col,
        });
        dl.push(DrawCommand::Line {
            from: p0,
            to: p1,
            color: edge_color,
            width: 1.0,
        });
        dl.push(DrawCommand::Line {
            from: p1,
            to: p2,
            color: edge_color,
            width: 1.0,
        });
        dl.push(DrawCommand::Line {
            from: p2,
            to: p0,
            color: edge_color,
            width: 1.0,
        });
    }
    dl.push(DrawCommand::PopClip);
}

/// Compares two JSON values deterministically for `DynamicLogicOp::SortItems`.
///
/// # Arguments
///
/// - `&Value` - First JSON value to compare.
/// - `&Value` - Second JSON value to compare.
///
/// # Returns
///
/// - `cmp::Ordering` - Deterministic ascending ordering.
fn compare_dynamic_json_values_ui(a: &Value, b: &Value) -> cmp::Ordering {
    if let (Some(na), Some(nb)) = (a.as_f64(), b.as_f64()) {
        return na.partial_cmp(&nb).unwrap_or(cmp::Ordering::Equal);
    }
    DynamicUiBlock::format_value(a).cmp(&DynamicUiBlock::format_value(b))
}

/// Core recursive sandboxed [`DynamicLogicOp`] executor supporting loops, functional transforms, subroutine calls, and live telemetry.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Ordered logic operations to execute.
/// - `&mut BTreeMap<String, Value>` - Mutable dynamic application state.
/// - `(&mut bool, &mut usize, &mut bool)` - Mutable dirty, step-count, and return flags.
/// - `(Signal<BTreeMap<String, Value>>, Signal<String>)` - Reactive state and toast signals.
/// - `&AgentClientState` - Shared client state for external effects.
/// - `usize` - Current recursive nesting depth.
/// - `DynamicLogicExecutionContext<'_>` - Borrowed handlers, initial state, locals, and app identity.
fn execute_dynamic_logic_ops_inner(
    ops: &[DynamicLogicOp],
    map: &mut BTreeMap<String, Value>,
    counters: (&mut bool, &mut usize, &mut bool),
    signals: (Signal<BTreeMap<String, Value>>, Signal<String>),
    state: &AgentClientState,
    depth: usize,
    context: DynamicLogicExecutionContext<'_>,
) {
    let (dirty, steps, returned): (&mut bool, &mut usize, &mut bool) = counters;
    let (app_state_sig, toast_sig): (Signal<BTreeMap<String, Value>>, Signal<String>) = signals;
    let (handlers, initial_state, repeat_locals, app_id, app_title): DynamicLogicExecutionContext<
        '_,
    > = context;
    if depth > MAX_LOGIC_EXEC_DEPTH || ops.is_empty() || *returned {
        return;
    }
    for op in ops.iter() {
        if *returned {
            break;
        }
        *steps = steps.saturating_add(1);
        if *steps > MAX_DYNAMIC_LOGIC_STEPS {
            let _: bool = toast_sig.set(format!(
                "{ERR_DYNAMIC_LOGIC_PREFIX}: exceeded max {MAX_DYNAMIC_LOGIC_STEPS} steps"
            ));
            break;
        }
        let eval_map: Cow<'_, BTreeMap<String, Value>> =
            DynamicUiBlock::borrow_or_merge_state(map, repeat_locals);
        match op {
            DynamicLogicOp::SetState { key, value } => {
                let resolved_val: Value = match value {
                    Value::String(raw) if raw.contains("{{") => {
                        Value::String(DynamicUiBlock::interpolate_template(raw, eval_map.as_ref()))
                    }
                    other => other.clone(),
                };
                let _: Option<Value> = map.insert(key.clone(), resolved_val);
                *dirty = true;
            }
            DynamicLogicOp::SetPath { path, value_expr } => {
                let next_val: Value = eval_dynamic_value_expr(value_expr, eval_map.as_ref());
                DynamicUiBlock::set_state_path(map, path, next_val);
                *dirty = true;
            }
            DynamicLogicOp::ToggleState { key } => {
                let next_flag: bool = !map.get(key).is_some_and(DynamicUiBlock::value_is_truthy);
                let _: Option<Value> = map.insert(key.clone(), Value::Bool(next_flag));
                *dirty = true;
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
                *dirty = true;
            }
            DynamicLogicOp::EvalExpr { target_key, expr } => {
                match DynamicUiBlock::evaluate_expr(expr, eval_map.as_ref()) {
                    Ok(result) => {
                        let _: Option<Value> = map.insert(target_key.clone(), result);
                        *dirty = true;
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
                let url: String = DynamicUiBlock::resolve_string_expr(url_expr, eval_map.as_ref());
                let title: String =
                    DynamicUiBlock::resolve_string_expr(title_expr, eval_map.as_ref());
                let _: bool = state.open_dynamic_webview(&url, &title);
            }
            DynamicLogicOp::CloseWebView => {
                state.close_dynamic_webview();
            }
            DynamicLogicOp::CopyText { text_expr } => {
                let text: String =
                    DynamicUiBlock::resolve_string_expr(text_expr, eval_map.as_ref());
                let _: bool = Context::current().copy_to_clipboard(&text);
                let _: bool = toast_sig.set(TOAST_COPIED_TO_CLIPBOARD.to_string());
            }
            DynamicLogicOp::SendPrompt { prompt_expr } => {
                let prompt: String =
                    DynamicUiBlock::resolve_string_expr(prompt_expr, eval_map.as_ref());
                if !prompt.trim().is_empty() {
                    state.submit_user_input(&prompt);
                }
            }
            DynamicLogicOp::HttpFetch {
                url_expr,
                target_key,
            } => {
                let url: String = DynamicUiBlock::resolve_string_expr(url_expr, eval_map.as_ref());
                if DynamicUiBlock::is_valid_webview_url(&url) {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let (tx, rx): DynamicFetchChannel = channel();
                        let fetch_url: String = url.clone();
                        let _: JoinHandle<()> = spawn(move || {
                            let res: Result<String, String> =
                                ProviderStepResponse::fetch_dynamic_ui_http_get(&fetch_url);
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
                let cond_ok: bool =
                    DynamicUiBlock::evaluate_expr(condition_expr, eval_map.as_ref())
                        .map(|val: Value| DynamicUiBlock::value_is_truthy(&val))
                        .unwrap_or(false);
                drop(eval_map);
                let branch: &[DynamicLogicOp] = if cond_ok { then_ops } else { else_ops };
                execute_dynamic_logic_ops_inner(
                    branch,
                    map,
                    (&mut *dirty, &mut *steps, &mut *returned),
                    (app_state_sig, toast_sig),
                    state,
                    depth + 1,
                    (handlers, initial_state, repeat_locals, app_id, app_title),
                );
            }
            DynamicLogicOp::ForEach {
                items_expr,
                item_var,
                index_var,
                ops: body_ops,
            } => {
                let items_val: Value = eval_dynamic_value_expr(items_expr, eval_map.as_ref());
                drop(eval_map);
                if let Value::Array(items) = items_val {
                    let iv: &str = if item_var.trim().is_empty() {
                        DEFAULT_REPEAT_ITEM_VAR
                    } else {
                        item_var.trim()
                    };
                    let idx_v: &str = if index_var.trim().is_empty() {
                        DEFAULT_REPEAT_INDEX_VAR
                    } else {
                        index_var.trim()
                    };
                    for (idx, item) in items.into_iter().enumerate() {
                        if *returned || *steps > MAX_DYNAMIC_LOGIC_STEPS {
                            break;
                        }
                        let mut loop_locals: BTreeMap<String, Value> = repeat_locals.clone();
                        let _: Option<Value> = loop_locals.insert(iv.to_string(), item);
                        let _: Option<Value> =
                            loop_locals.insert(idx_v.to_string(), Value::from(idx as u64));
                        execute_dynamic_logic_ops_inner(
                            body_ops,
                            map,
                            (&mut *dirty, &mut *steps, &mut *returned),
                            (app_state_sig, toast_sig),
                            state,
                            depth + 1,
                            (handlers, initial_state, &loop_locals, app_id, app_title),
                        );
                    }
                }
            }
            DynamicLogicOp::While {
                condition_expr,
                max_iterations,
                ops: body_ops,
            } => {
                drop(eval_map);
                let cap: usize = (*max_iterations).clamp(1, MAX_DYNAMIC_LOGIC_STEPS);
                let mut iter_count: usize = 0;
                while iter_count < cap && !*returned && *steps <= MAX_DYNAMIC_LOGIC_STEPS {
                    let cur_eval: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(map, repeat_locals);
                    let keep_going: bool =
                        DynamicUiBlock::evaluate_expr(condition_expr, cur_eval.as_ref())
                            .map(|val: Value| DynamicUiBlock::value_is_truthy(&val))
                            .unwrap_or(false);
                    drop(cur_eval);
                    if !keep_going {
                        break;
                    }
                    iter_count += 1;
                    execute_dynamic_logic_ops_inner(
                        body_ops,
                        map,
                        (&mut *dirty, &mut *steps, &mut *returned),
                        (app_state_sig, toast_sig),
                        state,
                        depth + 1,
                        (handlers, initial_state, repeat_locals, app_id, app_title),
                    );
                }
            }
            DynamicLogicOp::FilterItems {
                source_key,
                target_key,
                item_var,
                predicate_expr,
            } => {
                let src: Vec<Value> =
                    DynamicUiBlock::lookup_state_path(source_key, eval_map.as_ref())
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                drop(eval_map);
                let iv: &str = if item_var.trim().is_empty() {
                    DEFAULT_REPEAT_ITEM_VAR
                } else {
                    item_var.trim()
                };
                let mut kept: Vec<Value> = Vec::with_capacity(src.len());
                for (idx, item) in src.into_iter().enumerate() {
                    *steps = steps.saturating_add(1);
                    if *steps > MAX_DYNAMIC_LOGIC_STEPS {
                        break;
                    }
                    let mut loop_locals: BTreeMap<String, Value> = repeat_locals.clone();
                    let _: Option<Value> = loop_locals.insert(iv.to_string(), item.clone());
                    let _: Option<Value> = loop_locals.insert(
                        DEFAULT_REPEAT_INDEX_VAR.to_string(),
                        Value::from(idx as u64),
                    );
                    let cur_eval: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(map, &loop_locals);
                    if DynamicUiBlock::evaluate_expr(predicate_expr, cur_eval.as_ref())
                        .map(|v: Value| DynamicUiBlock::value_is_truthy(&v))
                        .unwrap_or(false)
                    {
                        kept.push(item);
                    }
                }
                let _: Option<Value> = map.insert(target_key.clone(), Value::Array(kept));
                *dirty = true;
            }
            DynamicLogicOp::MapItems {
                source_key,
                target_key,
                item_var,
                index_var,
                value_expr,
            } => {
                let src: Vec<Value> =
                    DynamicUiBlock::lookup_state_path(source_key, eval_map.as_ref())
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                drop(eval_map);
                let iv: &str = if item_var.trim().is_empty() {
                    DEFAULT_REPEAT_ITEM_VAR
                } else {
                    item_var.trim()
                };
                let idx_v: &str = if index_var.trim().is_empty() {
                    DEFAULT_REPEAT_INDEX_VAR
                } else {
                    index_var.trim()
                };
                let mut mapped: Vec<Value> = Vec::with_capacity(src.len());
                for (idx, item) in src.into_iter().enumerate() {
                    *steps = steps.saturating_add(1);
                    if *steps > MAX_DYNAMIC_LOGIC_STEPS {
                        break;
                    }
                    let mut loop_locals: BTreeMap<String, Value> = repeat_locals.clone();
                    let _: Option<Value> = loop_locals.insert(iv.to_string(), item);
                    let _: Option<Value> =
                        loop_locals.insert(idx_v.to_string(), Value::from(idx as u64));
                    let cur_eval: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(map, &loop_locals);
                    mapped.push(eval_dynamic_value_expr(value_expr, cur_eval.as_ref()));
                }
                let _: Option<Value> = map.insert(target_key.clone(), Value::Array(mapped));
                *dirty = true;
            }
            DynamicLogicOp::SortItems {
                key,
                by_field,
                descending,
            } => {
                drop(eval_map);
                if let Some(Value::Array(arr)) = map.get_mut(key) {
                    let field_trimmed: &str = by_field.trim();
                    arr.sort_by(|a: &Value, b: &Value| {
                        let va: &Value = if field_trimmed.is_empty() {
                            a
                        } else {
                            a.get(field_trimmed).unwrap_or(&Value::Null)
                        };
                        let vb: &Value = if field_trimmed.is_empty() {
                            b
                        } else {
                            b.get(field_trimmed).unwrap_or(&Value::Null)
                        };
                        let ord: cmp::Ordering = compare_dynamic_json_values_ui(va, vb);
                        if *descending { ord.reverse() } else { ord }
                    });
                    *dirty = true;
                }
            }
            DynamicLogicOp::CallHandler { handler_id, args } => {
                let mut call_locals: BTreeMap<String, Value> = repeat_locals.clone();
                for (arg_k, arg_expr) in args.iter() {
                    let val: Value = eval_dynamic_value_expr(arg_expr, eval_map.as_ref());
                    let _: Option<Value> = call_locals.insert(arg_k.clone(), val);
                }
                drop(eval_map);
                if let Some(sub_ops) = handlers.get(handler_id.trim()) {
                    let mut sub_returned: bool = false;
                    execute_dynamic_logic_ops_inner(
                        sub_ops,
                        map,
                        (&mut *dirty, &mut *steps, &mut sub_returned),
                        (app_state_sig, toast_sig),
                        state,
                        depth + 1,
                        (handlers, initial_state, &call_locals, app_id, app_title),
                    );
                }
            }
            DynamicLogicOp::EmitEvent {
                event_type,
                target_id,
                payload_expr,
            } => {
                let et: &str = if event_type.trim().is_empty() {
                    "custom"
                } else {
                    event_type.trim()
                };
                let payload: Value = if payload_expr.trim().is_empty() {
                    Value::Null
                } else {
                    eval_dynamic_value_expr(payload_expr, eval_map.as_ref())
                };
                let _: DynamicUiEventRecord =
                    state.record_dynamic_ui_event(app_id, app_title, et, target_id, "", payload);
            }
            DynamicLogicOp::Return { .. } => {
                *returned = true;
            }
            DynamicLogicOp::Toast { message_expr } => {
                let msg: String =
                    DynamicUiBlock::resolve_string_expr(message_expr, eval_map.as_ref());
                let _: bool = toast_sig.set(msg);
            }
            DynamicLogicOp::AppendItem { key, value_expr } => {
                let item_val: Value = eval_dynamic_value_expr(value_expr, eval_map.as_ref());
                let entry: &mut Value = map
                    .entry(key.clone())
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Value::Array(arr) = entry {
                    arr.push(item_val);
                } else {
                    *entry = Value::Array(vec![item_val]);
                }
                *dirty = true;
            }
            DynamicLogicOp::RemoveItem { key, index_expr } => {
                if let Some(idx) = eval_dynamic_index_expr(index_expr, eval_map.as_ref())
                    && let Some(Value::Array(arr)) = map.get_mut(key)
                    && idx < arr.len()
                {
                    let _: Value = arr.remove(idx);
                    *dirty = true;
                }
            }
            DynamicLogicOp::UpdateItemField {
                key,
                index_expr,
                field,
                value_expr,
            } => {
                if let Some(idx) = eval_dynamic_index_expr(index_expr, eval_map.as_ref()) {
                    let next_val: Value = eval_dynamic_value_expr(value_expr, eval_map.as_ref());
                    if let Some(Value::Array(arr)) = map.get_mut(key)
                        && let Some(Value::Object(obj)) = arr.get_mut(idx)
                    {
                        let _: Option<Value> = obj.insert(field.clone(), next_val);
                        *dirty = true;
                    }
                }
            }
            DynamicLogicOp::ToggleItemField {
                key,
                index_expr,
                field,
            } => {
                if let Some(idx) = eval_dynamic_index_expr(index_expr, eval_map.as_ref())
                    && let Some(Value::Array(arr)) = map.get_mut(key)
                    && let Some(Value::Object(obj)) = arr.get_mut(idx)
                {
                    let next_flag: bool =
                        !obj.get(field).is_some_and(DynamicUiBlock::value_is_truthy);
                    let _: Option<Value> = obj.insert(field.clone(), Value::Bool(next_flag));
                    *dirty = true;
                }
            }
            DynamicLogicOp::ResetState => {
                *map = initial_state.clone();
                let _: bool = toast_sig.set(String::new());
                *dirty = true;
            }
            DynamicLogicOp::RunScript { code } => {
                let mut event_map: BTreeMap<String, Value> = BTreeMap::new();
                if let Some(Value::Object(ev_obj)) = eval_map.get(DYNAMIC_EVENT_VAR) {
                    for (k, v) in ev_obj.iter() {
                        let _: Option<Value> = event_map.insert(k.clone(), v.clone());
                    }
                }
                let cw: f32 = event_map
                    .get(GAME_EVENT_WIDTH_FIELD)
                    .and_then(|v: &Value| v.as_f64())
                    .map(|n: f64| n as f32)
                    .unwrap_or(400.0);
                let ch: f32 = event_map
                    .get(GAME_EVENT_HEIGHT_FIELD)
                    .and_then(|v: &Value| v.as_f64())
                    .map(|n: f64| n as f32)
                    .unwrap_or(280.0);
                match DynamicScriptVm::execute(code, map, &event_map, (cw, ch)) {
                    Ok(exec_res) => {
                        *map = exec_res.get_next_state().clone();
                        *dirty = true;
                        if let Some(toast_msg) = exec_res.try_get_toast_message() {
                            let _: bool = toast_sig.set(toast_msg.clone());
                        }
                    }
                    Err(err) => {
                        let _: bool = toast_sig.set(format!("{ERR_DYNAMIC_LOGIC_PREFIX}: {err}"));
                    }
                }
            }
        }
    }
}

/// Executes a sandboxed [`DynamicLogicOp`] pipeline with full handler registry, app telemetry identity, and scoped locals.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Ordered logic operations to execute.
/// - `Signal<BTreeMap<String, Value>>` - Reactive per-app state signal.
/// - `Signal<String>` - Reactive per-app toast banner signal.
/// - `&AgentClientState` - Shared client state for external effects.
/// - `usize` - Current recursive nesting depth.
/// - `DynamicLogicExecutionContext<'_>` - Handler registry, initial state, repeat locals, application ID and title.
pub(crate) fn execute_dynamic_logic_ops_full(
    ops: &[DynamicLogicOp],
    app_state_sig: Signal<BTreeMap<String, Value>>,
    toast_sig: Signal<String>,
    state: &AgentClientState,
    depth: usize,
    context: DynamicLogicExecutionContext<'_>,
) {
    let (_, _, _, app_id, app_title): DynamicLogicExecutionContext<'_> = context;
    if depth > MAX_LOGIC_EXEC_DEPTH || ops.is_empty() {
        return;
    }
    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
    let mut dirty: bool = false;
    let mut steps: usize = 0;
    let mut returned: bool = false;
    execute_dynamic_logic_ops_inner(
        ops,
        &mut map,
        (&mut dirty, &mut steps, &mut returned),
        (app_state_sig, toast_sig),
        state,
        depth,
        context,
    );
    if dirty {
        if !app_id.trim().is_empty() {
            state.sync_dynamic_app_state(app_id, app_title, map.clone());
        }
        let _: bool = app_state_sig.set(map);
    }
}

/// Executes a sandboxed [`DynamicLogicOp`] pipeline with scoped `Repeat` locals and `initial_state` snapshot.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Ordered logic operations to execute.
/// - `Signal<BTreeMap<String, Value>>` - Reactive per-app state signal.
/// - `Signal<String>` - Reactive per-app toast banner signal.
/// - `&AgentClientState` - Shared client state for external effects.
/// - `usize` - Current recursive nesting depth.
/// - `&Rc<BTreeMap<String, Value>>` - Shared initial state snapshot.
/// - `&BTreeMap<String, Value>` - Scoped repeat locals.
#[cfg(test)]
pub(crate) fn execute_dynamic_logic_ops_with_context(
    ops: &[DynamicLogicOp],
    app_state_sig: Signal<BTreeMap<String, Value>>,
    toast_sig: Signal<String>,
    state: &AgentClientState,
    depth: usize,
    initial_state: &Rc<BTreeMap<String, Value>>,
    repeat_locals: &BTreeMap<String, Value>,
) {
    let empty_handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    execute_dynamic_logic_ops_full(
        ops,
        app_state_sig,
        toast_sig,
        state,
        depth,
        (
            &empty_handlers,
            initial_state.as_ref(),
            repeat_locals,
            "",
            "",
        ),
    );
}

/// Builds a rich JSON `event` object for click interactions including target identity, visible text/label, pointer coords, `Repeat` item/index, and custom payload.
///
/// # Arguments
///
/// - `&str` - Stable target identifier.
/// - `&str` - Resolved visible label or text.
/// - `&Event` - Native pointer event.
/// - `&BTreeMap<String, Value>` - Scoped repeat locals.
/// - `&Value` - Custom interaction payload.
///
/// # Returns
///
/// - `Value` - JSON click event payload.
fn build_dynamic_click_event_value(
    target_id: &str,
    label_or_text: &str,
    ev: &Event,
    repeat_locals: &BTreeMap<String, Value>,
    payload: &Value,
) -> Value {
    let (px, py): (f32, f32) = match ev.get_kind() {
        EventKind::PointerDown(pt) | EventKind::PointerUp(pt) | EventKind::PointerMove(pt) => {
            (pt.get_x(), pt.get_y())
        }
        _ => (0.0, 0.0),
    };
    let mut obj: Map<String, Value> = Map::new();
    let _: Option<Value> = obj.insert(
        DYNAMIC_PAYLOAD_TYPE.to_string(),
        Value::String(DYNAMIC_EVENT_CLICK.to_string()),
    );
    let _: Option<Value> = obj.insert(
        DYNAMIC_PAYLOAD_TARGET_ID.to_string(),
        Value::String(target_id.to_string()),
    );
    let _: Option<Value> = obj.insert(
        DYNAMIC_PAYLOAD_LABEL.to_string(),
        Value::String(label_or_text.to_string()),
    );
    let _: Option<Value> = obj.insert(
        DYNAMIC_PAYLOAD_TEXT.to_string(),
        Value::String(label_or_text.to_string()),
    );
    let _: Option<Value> = obj.insert(DYNAMIC_PAYLOAD_X.to_string(), Value::from(f64::from(px)));
    let _: Option<Value> = obj.insert(DYNAMIC_PAYLOAD_Y.to_string(), Value::from(f64::from(py)));
    if !payload.is_null() {
        let _: Option<Value> = obj.insert(DYNAMIC_PAYLOAD_PAYLOAD.to_string(), payload.clone());
    }
    if let Some(item_v) = repeat_locals.get(DEFAULT_REPEAT_ITEM_VAR) {
        let _: Option<Value> = obj.insert(DEFAULT_REPEAT_ITEM_VAR.to_string(), item_v.clone());
    }
    if let Some(idx_v) = repeat_locals.get(DEFAULT_REPEAT_INDEX_VAR) {
        let _: Option<Value> = obj.insert(DEFAULT_REPEAT_INDEX_VAR.to_string(), idx_v.clone());
    }
    Value::Object(obj)
}

/// Attaches a click telemetry and optional handler listener to a mounted dynamic scene node.
///
/// # Arguments
///
/// - `NodeId` - Mounted scene node receiving the listener.
/// - `(&str, &str, &str, Value)` - Target identifier, label template, action, and payload.
/// - `(Signal<BTreeMap<String, Value>>, Signal<String>)` - Reactive state and toast signals.
/// - `&DynamicNodeCtxMaps` - Shared handler, initial-state, local, and identity maps.
/// - `&AgentClientState` - Shared client state for telemetry and effects.
fn attach_dynamic_click_listener(
    node_id: NodeId,
    interaction: (&str, &str, &str, Value),
    signals: (Signal<BTreeMap<String, Value>>, Signal<String>),
    ctx_maps: &DynamicNodeCtxMaps,
    state: &AgentClientState,
) {
    let (target_id, label_tpl, on_click_action, payload): (&str, &str, &str, Value) = interaction;
    let clean_action: String = on_click_action.trim().to_string();
    let clean_id: String = target_id.trim().to_string();
    if clean_action.is_empty() && clean_id.is_empty() {
        return;
    }
    let (app_state_sig, toast_sig): (Signal<BTreeMap<String, Value>>, Signal<String>) = signals;
    let handlers_c: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&ctx_maps.0);
    let init_c: Rc<BTreeMap<String, Value>> = Rc::clone(&ctx_maps.1);
    let locals_c: Rc<BTreeMap<String, Value>> = Rc::clone(&ctx_maps.2);
    let app_meta_c: Rc<(String, String)> = Rc::clone(&ctx_maps.3);
    let st_c: AgentClientState = state.clone();
    let lbl_owned: String = label_tpl.to_string();
    let mut ctx: Context = Context::current();
    ctx.on_click(node_id, move |ev: &Event| {
        let cur_state: BTreeMap<String, Value> = app_state_sig.get_untracked();
        let merged: Cow<'_, BTreeMap<String, Value>> =
            DynamicUiBlock::borrow_or_merge_state(&cur_state, &locals_c);
        let resolved_label: String = if lbl_owned.contains("{{") {
            DynamicUiBlock::interpolate_template(&lbl_owned, merged.as_ref())
        } else {
            lbl_owned.clone()
        };
        let event_val: Value =
            build_dynamic_click_event_value(&clean_id, &resolved_label, ev, &locals_c, &payload);
        let _: DynamicUiEventRecord = st_c.record_dynamic_ui_event(
            &app_meta_c.0,
            &app_meta_c.1,
            DYNAMIC_EVENT_CLICK,
            &clean_id,
            &resolved_label,
            event_val.clone(),
        );
        if !clean_action.is_empty()
            && let Some(ops) = handlers_c.get(&clean_action)
        {
            let mut click_locals: BTreeMap<String, Value> = (*locals_c).clone();
            let _: Option<Value> =
                click_locals.insert(DYNAMIC_EVENT_VAR.to_string(), event_val.clone());
            let _: Option<Value> =
                click_locals.insert(DYNAMIC_EVENT_DOLLAR_VAR.to_string(), event_val);
            execute_dynamic_logic_ops_full(
                ops,
                app_state_sig,
                toast_sig,
                &st_c,
                0,
                (
                    &handlers_c,
                    &init_c,
                    &click_locals,
                    &app_meta_c.0,
                    &app_meta_c.1,
                ),
            );
        }
    });
}

/// Executes a sandboxed [`DynamicLogicOp`] pipeline triggered by a `LiveEuvApp` interactive control.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Ordered logic operations to execute.
/// - `Signal<BTreeMap<String, Value>>` - Reactive per-app state signal.
/// - `Signal<String>` - Reactive per-app toast banner signal.
/// - `&AgentClientState` - Shared client state for `OpenWebView`, `CloseWebView`, `SendPrompt`, and `HttpFetch`.
/// - `usize` - Current recursive `If` nesting depth.
#[cfg(test)]
pub(crate) fn execute_dynamic_logic_ops(
    ops: &[DynamicLogicOp],
    app_state_sig: Signal<BTreeMap<String, Value>>,
    toast_sig: Signal<String>,
    state: &AgentClientState,
    depth: usize,
) {
    let empty_init: Rc<BTreeMap<String, Value>> = Rc::new(BTreeMap::new());
    let empty_locals: BTreeMap<String, Value> = BTreeMap::new();
    execute_dynamic_logic_ops_with_context(
        ops,
        app_state_sig,
        toast_sig,
        state,
        depth,
        &empty_init,
        &empty_locals,
    );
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_live_euv_app(
    app_id: &str,
    title: &str,
    initial_state: &BTreeMap<String, Value>,
    root: &EuvDynamicNode,
    handlers: &BTreeMap<String, Vec<DynamicLogicOp>>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        LiveEuvAppView {
            app_id: app_id
            title: title
            initial_state: initial_state.clone()
            root: root.clone()
            handlers: handlers.clone()
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders a live sandboxed dynamic mini-app backing [`LiveEuvAppView`].
///
/// # Arguments
///
/// - `&str` - Unique live app identifier.
/// - `&str` - Display title.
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
pub(crate) fn render_live_euv_app(
    app_id: &str,
    title: &str,
    initial_state: &BTreeMap<String, Value>,
    root: &EuvDynamicNode,
    handlers: &BTreeMap<String, Vec<DynamicLogicOp>>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let app_state_sig: Signal<BTreeMap<String, Value>> = Signal::new(initial_state.clone());
    let init_state_rc: Rc<BTreeMap<String, Value>> = Rc::new(initial_state.clone());
    let empty_locals: Rc<BTreeMap<String, Value>> = Rc::new(BTreeMap::new());
    let toast_sig: Signal<String> = Signal::new(String::new());
    let handlers_rc: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::new(handlers.clone());
    let display_title: String = if title.trim().is_empty() {
        LIVE_APP_FALLBACK_TITLE.to_string()
    } else {
        title.trim().to_string()
    };
    let clean_app_id: String = if app_id.trim().is_empty() {
        DEFAULT_LIVE_APP_ID.to_string()
    } else {
        app_id.trim().to_string()
    };
    state.register_dynamic_app(&clean_app_id, &display_title, initial_state, handlers);
    let app_meta_rc: Rc<(String, String)> = Rc::new((clean_app_id.clone(), display_title.clone()));
    let badge: NodeId = view! {
        EuvBadge {
            label: BADGE_LIVE_EUV_APP.to_string()
            tone: EuvTone::Success
            tokens: init_tok
        }
    };
    let body_node: NodeId = mount_euv_dynamic_node(
        root,
        (app_state_sig, toast_sig),
        (
            Rc::clone(&handlers_rc),
            Rc::clone(&init_state_rc),
            Rc::clone(&empty_locals),
            Rc::clone(&app_meta_rc),
        ),
        state,
        init_tok,
    );
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(12.0, 14.0, 12.0, 14.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Flex::Shrink(FlexFactor::None)
    };
    let head_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let toast_box_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let visible: bool = !toast_sig.get().trim().is_empty();
        let tint_bg: Color =
            ThemeTokens::blend_over(lp.get_primary().with_alpha(24), lp.get_card());
        style! {
            Width::Size(Length::Percent(100.0))
            if visible { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(6.0, 10.0, 6.0, 10.0))
            Paint::Background(tint_bg)
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_sm()))
            Flex::Shrink(FlexFactor::None)
        }
    };
    let toast_text_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(init_tok).get_palette();
        style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.get_foreground())
            Text::Overflow(TextOverflow::Wrap)
        }
    };
    let toast_text = move || -> String { toast_sig.get() };
    let divider: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let a11y_label: String = if app_id.trim().is_empty() {
        format!("{LIVE_APP_CARD_A11Y}: {display_title}")
    } else {
        format!("{LIVE_APP_CARD_A11Y}: {display_title} ({app_id})")
    };
    let root_card: NodeId = view! {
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
    };
    let sync_st: AgentClientState = state.clone();
    let sync_meta: Rc<(String, String)> = Rc::clone(&app_meta_rc);
    let (state_sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let latest: BTreeMap<String, Value> = app_state_sig.get();
            sync_st.sync_dynamic_app_state(&sync_meta.0, &sync_meta.1, latest);
        })
    });
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_card, state_sync_scope);
        },
        (),
    );
    root_card
}

/// Mounts a slice of child [`EuvDynamicNode`] specifications using shared reactive signals and context maps.
///
/// # Arguments
///
/// - `&[EuvDynamicNode]` - Ordered child declarative specifications.
/// - `(Signal<BTreeMap<String, Value>>, Signal<String>)` - Reactive `(app_state, toast)` signals.
/// - `&DynamicNodeCtxMaps` - Shared `(handlers, initial_state, repeat_locals, app_meta)` maps.
/// - `&AgentClientState` - Shared client state.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `Vec<NodeId>` - Mounted child scene node handles.
#[must_use]
fn mount_euv_dynamic_children(
    children: &[EuvDynamicNode],
    signals: (Signal<BTreeMap<String, Value>>, Signal<String>),
    ctx_maps: &DynamicNodeCtxMaps,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> Vec<NodeId> {
    children
        .iter()
        .map(|child: &EuvDynamicNode| {
            mount_euv_dynamic_node(
                child,
                signals,
                (
                    Rc::clone(&ctx_maps.0),
                    Rc::clone(&ctx_maps.1),
                    Rc::clone(&ctx_maps.2),
                    Rc::clone(&ctx_maps.3),
                ),
                state,
                tokens,
            )
        })
        .collect()
}

/// Appends mounted `children` onto `parent` inside the current scene tree.
///
/// # Arguments
///
/// - `NodeId` - Destination parent scene node handle.
/// - `&[NodeId]` - Ordered mounted child handles to append.
fn append_dynamic_children(parent: NodeId, children: &[NodeId]) {
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.append_children(parent, children);
        },
        (),
    );
}

/// Recursively mounts one declarative [`EuvDynamicNode`] into native `euv-ui` scene nodes wired to `app_state_sig` and `handlers`.
///
/// # Arguments
///
/// - `&EuvDynamicNode` - Declarative dynamic node specification.
/// - `(Signal<BTreeMap<String, Value>>, Signal<String>)` - Tuple of `(app_state_sig, toast_sig)`.
/// - `DynamicNodeCtxMaps` - Tuple of `(handlers, initial_state, repeat_locals)`.
/// - `&AgentClientState` - Shared client state.
/// - `ThemeTokens` - Live resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted native `euv-ui` scene node handle.
#[must_use]
fn mount_euv_dynamic_node(
    node: &EuvDynamicNode,
    signals: (Signal<BTreeMap<String, Value>>, Signal<String>),
    ctx_maps: DynamicNodeCtxMaps,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let (app_state_sig, toast_sig): (Signal<BTreeMap<String, Value>>, Signal<String>) = signals;
    let (handlers, initial_state, repeat_locals, app_meta): DynamicNodeCtxMaps = ctx_maps;
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let shared_maps: DynamicNodeCtxMaps = (
        Rc::clone(&handlers),
        Rc::clone(&initial_state),
        Rc::clone(&repeat_locals),
        Rc::clone(&app_meta),
    );
    match node {
        EuvDynamicNode::Column {
            id,
            gap,
            on_click_action,
            children,
        } => {
            let col_gap: f32 = gap.clamp(0.0, 32.0);
            let clickable: bool = !on_click_action.trim().is_empty();
            let col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(col_gap))
                if clickable { Interact::Cursor(CursorIcon::Pointer) } else { Interact::Cursor(CursorIcon::Default) }
                Flex::Shrink(FlexFactor::None)
            };
            let mounted: Vec<NodeId> = mount_euv_dynamic_children(
                children,
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
                live_tok,
            );
            let col_node: NodeId = view! {
                column {
                    style: col_style
                }
            };
            append_dynamic_children(col_node, &mounted);
            attach_dynamic_click_listener(
                col_node,
                (id, id, on_click_action, Value::Null),
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
            );
            col_node
        }
        EuvDynamicNode::Row {
            id,
            gap,
            wrap,
            on_click_action,
            children,
        } => {
            let row_gap: f32 = gap.clamp(0.0, 32.0);
            let wrap_mode: FlexWrap = if *wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            };
            let clickable: bool = !on_click_action.trim().is_empty();
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(wrap_mode)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(row_gap))
                if clickable { Interact::Cursor(CursorIcon::Pointer) } else { Interact::Cursor(CursorIcon::Default) }
                Flex::Shrink(FlexFactor::None)
            };
            let mounted: Vec<NodeId> = mount_euv_dynamic_children(
                children,
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
                live_tok,
            );
            let row_node: NodeId = view! {
                row {
                    style: row_style
                }
            };
            append_dynamic_children(row_node, &mounted);
            attach_dynamic_click_listener(
                row_node,
                (id, id, on_click_action, Value::Null),
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
            );
            row_node
        }
        EuvDynamicNode::Card {
            id,
            title,
            subtitle,
            on_click_action,
            children,
        } => {
            let clickable: bool = !on_click_action.trim().is_empty();
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(pal.get_background())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                if clickable { Interact::Cursor(CursorIcon::Pointer) } else { Interact::Cursor(CursorIcon::Default) }
                Flex::Shrink(FlexFactor::None)
            };
            let title_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let sub_style: Style = style! {
                Text::Size(Length::Number(11.5))
                Text::Color(pal.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let title_tpl: String = title.clone();
            let sub_tpl: String = subtitle.clone();
            let has_title: bool = !title_tpl.trim().is_empty();
            let has_sub: bool = !sub_tpl.trim().is_empty();
            let title_dynamic: bool = title_tpl.contains("{{");
            let sub_dynamic: bool = sub_tpl.contains("{{");
            let title_locals: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let sub_locals: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let title_closure = move || -> String {
                if !title_dynamic {
                    return title_tpl.clone();
                }
                let st_snap: BTreeMap<String, Value> = app_state_sig.get();
                let merged: Cow<'_, BTreeMap<String, Value>> =
                    DynamicUiBlock::borrow_or_merge_state(&st_snap, &title_locals);
                DynamicUiBlock::interpolate_template(&title_tpl, merged.as_ref())
            };
            let sub_closure = move || -> String {
                if !sub_dynamic {
                    return sub_tpl.clone();
                }
                let st_snap: BTreeMap<String, Value> = app_state_sig.get();
                let merged: Cow<'_, BTreeMap<String, Value>> =
                    DynamicUiBlock::borrow_or_merge_state(&st_snap, &sub_locals);
                DynamicUiBlock::interpolate_template(&sub_tpl, merged.as_ref())
            };
            let mounted: Vec<NodeId> = mount_euv_dynamic_children(
                children,
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
                live_tok,
            );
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
            append_dynamic_children(card_node, &mounted);
            let click_lbl: &str = if !title.trim().is_empty() { title } else { id };
            attach_dynamic_click_listener(
                card_node,
                (id, click_lbl, on_click_action, Value::Null),
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
            );
            card_node
        }
        EuvDynamicNode::Grid {
            columns,
            gap,
            children,
        } => {
            let cols: u16 = (*columns).clamp(1, 6) as u16;
            let grid_gap: f32 = gap.clamp(0.0, 24.0);
            let mounted: Vec<NodeId> = mount_euv_dynamic_children(
                children,
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
                live_tok,
            );
            view! {
                EuvResponsiveGrid {
                    tokens: live_tok
                    cols_compact: cols.min(2)
                    cols_medium: cols.min(3)
                    cols_expanded: cols
                    gap: grid_gap
                    children: mounted
                }
            }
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
            let init_tabs: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
            let locals_tabs: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let meta_tabs: Rc<(String, String)> = Rc::clone(&app_meta);
            let state_tabs: AgentClientState = state.clone();
            let prev_dyn_tab: Cell<usize> = Cell::new(init_idx);
            let build_pane = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let idx: usize = active_tab_sig.get();
                let switched: bool = prev_dyn_tab.replace(idx) != idx;
                let Some(pane) = panes_owned.get(idx) else {
                    return Vec::new();
                };
                let mounted_pane: Vec<NodeId> = pane
                    .get_children()
                    .iter()
                    .map(|child: &EuvDynamicNode| {
                        mount_euv_dynamic_node(
                            child,
                            (app_state_sig, toast_sig),
                            (
                                Rc::clone(&handlers_tabs),
                                Rc::clone(&init_tabs),
                                Rc::clone(&locals_tabs),
                                Rc::clone(&meta_tabs),
                            ),
                            &state_tabs,
                            tok_now,
                        )
                    })
                    .collect();
                if switched {
                    let reduced_tab: bool = state_tabs.get_reduced_motion().get_untracked();
                    if let Some(&first_node) = mounted_pane.first() {
                        Context::current().get_scene().with_write(
                            |tree: &mut SceneTree| {
                                animate_tab_content_enter(tree, first_node, reduced_tab);
                            },
                            (),
                        );
                    }
                }
                mounted_pane
            };
            let wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
                Flex::Shrink(FlexFactor::None)
            };
            let pane_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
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
                let st_tab: AgentClientState = state.clone();
                let meta_tab: Rc<(String, String)> = Rc::clone(&app_meta);
                let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let idx: usize = active_tab_sig.get();
                        let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                        let next_v: Value = Value::from(idx as u64);
                        if map.get(&key_owned) != Some(&next_v) {
                            let _: Option<Value> = map.insert(key_owned.clone(), next_v.clone());
                            let _: bool = app_state_sig.set(map);
                            let _: DynamicUiEventRecord = st_tab.record_dynamic_ui_event(
                                &meta_tab.0,
                                &meta_tab.1,
                                "tab",
                                &key_owned,
                                &idx.to_string(),
                                next_v,
                            );
                        }
                    })
                });
                let ctx: Context = Context::current();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(root_tabs, sync_scope);
                    },
                    (),
                );
            }
            root_tabs
        }
        EuvDynamicNode::Divider => view! {
            EuvDivider {
                tokens: live_tok
            }
        },
        EuvDynamicNode::Scroll {
            id,
            max_height_px,
            scroll_state_key,
            on_scroll_action,
            children,
        } => {
            let max_h: f32 = max_height_px.clamp(80.0, 800.0);
            let scroll_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Max(Length::Number(max_h))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Overflow(Overflow::Scroll)
                Flex::Shrink(FlexFactor::None)
            };
            let mounted: Vec<NodeId> = mount_euv_dynamic_children(
                children,
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
                live_tok,
            );
            let scroll_node: NodeId = view! {
                scroll {
                    style: scroll_style
                }
            };
            append_dynamic_children(scroll_node, &mounted);
            let target_id_owned: String = if !id.trim().is_empty() {
                id.trim().to_string()
            } else if !scroll_state_key.trim().is_empty() {
                scroll_state_key.trim().to_string()
            } else {
                DYNAMIC_EVENT_SCROLL.to_string()
            };
            let scroll_key_owned: String = scroll_state_key.trim().to_string();
            let scroll_action_owned: String = on_scroll_action.trim().to_string();
            let handlers_sc: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
            let init_sc: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
            let locals_sc: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let meta_sc: Rc<(String, String)> = Rc::clone(&app_meta);
            let st_sc: AgentClientState = state.clone();
            let mut ctx: Context = Context::current();
            let scene_sc: SceneHandle = ctx.get_scene().clone();
            ctx.on_scroll(scroll_node, move |ev: &Event| {
                let (dx, dy): (f32, f32) = match ev.get_kind() {
                    EventKind::Scroll(delta) => (delta.get_x(), delta.get_y()),
                    _ => (0.0, 0.0),
                };
                let (sx, sy, vh, ch): (f32, f32, f32, f32) = scene_sc.with_read(
                    |tree: &SceneTree| {
                        tree.get_node(scroll_node)
                            .map(|n: &SceneNode| {
                                let lb: LayoutBox = n.get_layout_box();
                                (
                                    lb.get_scroll_offset().get_x(),
                                    lb.get_scroll_offset().get_y(),
                                    lb.get_bounds().get_height(),
                                    lb.get_content_size().get_height(),
                                )
                            })
                            .unwrap_or((0.0, 0.0, 0.0, 0.0))
                    },
                    (0.0, 0.0, 0.0, 0.0),
                );
                let max_scroll: f32 = (ch - vh).max(0.0);
                let progress: f32 = if max_scroll > 0.5 {
                    (sy / max_scroll).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let metrics: DynamicScrollMetrics =
                    DynamicScrollMetrics::new(sx, sy, dx, dy, vh, ch, progress);
                st_sc.update_dynamic_scroll_metrics(
                    &meta_sc.0,
                    &meta_sc.1,
                    &target_id_owned,
                    metrics,
                );
                let mut payload_map: Map<String, Value> = Map::new();
                let _: Option<Value> = payload_map.insert(
                    "type".to_string(),
                    Value::String(DYNAMIC_EVENT_SCROLL.to_string()),
                );
                let _: Option<Value> = payload_map.insert(
                    "target_id".to_string(),
                    Value::String(target_id_owned.clone()),
                );
                let _: Option<Value> =
                    payload_map.insert("x".to_string(), Value::from(f64::from(sx)));
                let _: Option<Value> =
                    payload_map.insert("y".to_string(), Value::from(f64::from(sy)));
                let _: Option<Value> =
                    payload_map.insert("scroll_x".to_string(), Value::from(f64::from(sx)));
                let _: Option<Value> =
                    payload_map.insert("scroll_y".to_string(), Value::from(f64::from(sy)));
                let _: Option<Value> =
                    payload_map.insert("delta_x".to_string(), Value::from(f64::from(dx)));
                let _: Option<Value> =
                    payload_map.insert("delta_y".to_string(), Value::from(f64::from(dy)));
                let _: Option<Value> =
                    payload_map.insert("viewport_height".to_string(), Value::from(f64::from(vh)));
                let _: Option<Value> =
                    payload_map.insert("content_height".to_string(), Value::from(f64::from(ch)));
                let _: Option<Value> =
                    payload_map.insert("progress".to_string(), Value::from(f64::from(progress)));
                let scroll_event_val: Value = Value::Object(payload_map);
                let _: DynamicUiEventRecord = st_sc.record_dynamic_ui_event(
                    &meta_sc.0,
                    &meta_sc.1,
                    DYNAMIC_EVENT_SCROLL,
                    &target_id_owned,
                    "",
                    scroll_event_val.clone(),
                );
                if !scroll_key_owned.is_empty() {
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let _: Option<Value> =
                        map.insert(scroll_key_owned.clone(), scroll_event_val.clone());
                    let _: bool = app_state_sig.set(map);
                }
                if !scroll_action_owned.is_empty()
                    && let Some(ops) = handlers_sc.get(&scroll_action_owned)
                {
                    let mut sc_locals: BTreeMap<String, Value> = (*locals_sc).clone();
                    let _: Option<Value> =
                        sc_locals.insert(DYNAMIC_EVENT_VAR.to_string(), scroll_event_val.clone());
                    let _: Option<Value> =
                        sc_locals.insert(DYNAMIC_EVENT_DOLLAR_VAR.to_string(), scroll_event_val);
                    execute_dynamic_logic_ops_full(
                        ops,
                        app_state_sig,
                        toast_sig,
                        &st_sc,
                        0,
                        (&handlers_sc, &init_sc, &sc_locals, &meta_sc.0, &meta_sc.1),
                    );
                }
            });
            scroll_node
        }
        EuvDynamicNode::Text {
            id,
            text,
            muted,
            monospace,
            on_click_action,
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
            let clickable: bool = !on_click_action.trim().is_empty();
            let txt_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Family(fam)
                Text::Color(fg)
                if clickable { Interact::Cursor(CursorIcon::Pointer) } else { Interact::Cursor(CursorIcon::Default) }
                Text::Overflow(TextOverflow::Wrap)
            };
            let tpl: String = text.clone();
            let is_dynamic: bool = tpl.contains("{{");
            let txt_locals: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let txt_node: NodeId = if is_dynamic {
                let text_closure = move || -> String {
                    let st_snap: BTreeMap<String, Value> = app_state_sig.get();
                    let merged: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(&st_snap, &txt_locals);
                    DynamicUiBlock::interpolate_template(&tpl, merged.as_ref())
                };
                view! {
                    text {
                        style: txt_style
                        { text_closure }
                    }
                }
            } else {
                view! {
                    text {
                        style: txt_style
                        { tpl }
                    }
                }
            };
            attach_dynamic_click_listener(
                txt_node,
                (id, text, on_click_action, Value::Null),
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
            );
            txt_node
        }
        EuvDynamicNode::Heading { text, level } => {
            let font_sz: f32 = match *level {
                1 => 19.0,
                2 => 16.0,
                3 => 14.0,
                _ => 13.0,
            };
            let hd_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(font_sz))
                Text::Weight(FontWeight::Bold)
                Text::Color(pal.get_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let tpl: String = text.clone();
            if tpl.contains("{{") {
                let hd_locals: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
                let hd_closure = move || -> String {
                    let st_snap: BTreeMap<String, Value> = app_state_sig.get();
                    let merged: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(&st_snap, &hd_locals);
                    DynamicUiBlock::interpolate_template(&tpl, merged.as_ref())
                };
                view! {
                    text {
                        style: hd_style
                        { hd_closure }
                    }
                }
            } else {
                view! {
                    text {
                        style: hd_style
                        { tpl }
                    }
                }
            }
        }
        EuvDynamicNode::Badge {
            id,
            label,
            tone,
            on_click_action,
        } => {
            let (bg, fg): (Color, Color) = map_dynamic_tone(*tone).colors(pal);
            let clickable: bool = !on_click_action.trim().is_empty();
            let badge_style: Style = style! {
                Width::Size(Length::FitContent)
                Space::Padding(Edges::new(3.0, 8.0, 3.0, 8.0))
                Paint::Background(bg)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(fg)
                if clickable { Interact::Cursor(CursorIcon::Pointer) } else { Interact::Cursor(CursorIcon::Default) }
                Flex::Shrink(FlexFactor::None)
            };
            let tpl: String = label.clone();
            let badge_node: NodeId = if tpl.contains("{{") {
                let lbl_locals: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
                let lbl_closure = move || -> String {
                    let st_snap: BTreeMap<String, Value> = app_state_sig.get();
                    let merged: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(&st_snap, &lbl_locals);
                    DynamicUiBlock::interpolate_template(&tpl, merged.as_ref())
                };
                view! {
                    text {
                        style: badge_style
                        { lbl_closure }
                    }
                }
            } else {
                view! {
                    text {
                        style: badge_style
                        { tpl }
                    }
                }
            };
            attach_dynamic_click_listener(
                badge_node,
                (id, label, on_click_action, Value::Null),
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
            );
            badge_node
        }
        EuvDynamicNode::Alert {
            title,
            description,
            tone,
        } => {
            let init_state: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let resolved_title: String = DynamicUiBlock::interpolate_template(title, &init_state);
            let resolved_desc: String =
                DynamicUiBlock::interpolate_template(description, &init_state);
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
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let lp: ThemePalette = tok_now.get_palette();
                let map: BTreeMap<String, Value> = app_state_sig.get();
                let raw_val: f32 = DynamicUiBlock::evaluate_expr(&expr_owned, &map)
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
                    let expanded: String = DynamicUiBlock::interpolate_template(&lbl_owned, &map);
                    let lbl_style: Style = style! {
                        Text::Size(Length::Number(11.5))
                        Text::Color(lp.get_muted_foreground())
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
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(4.0))
                Flex::Shrink(FlexFactor::None)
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
                DynamicUiBlock::interpolate_template(&src_tpl, &app_state_sig.get_untracked());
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
                DynamicUiBlock::interpolate_template(code, &app_state_sig.get_untracked());
            if !filename.trim().is_empty() {
                view! {
                    EuvCodeBlock {
                        code: init_code
                        tokens: live_tok
                        language: EuvCodeLanguage::from(language.as_str())
                        filename: filename.clone()
                        show_line_numbers: true
                        size_mode: EuvCodeBlockSizeMode::AutoExpandHeight
                    }
                }
            } else {
                view! {
                    EuvCodeBlock {
                        code: init_code
                        tokens: live_tok
                        language: EuvCodeLanguage::from(language.as_str())
                        show_line_numbers: true
                        size_mode: EuvCodeBlockSizeMode::AutoExpandHeight
                    }
                }
            }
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
            view! {
                EuvDataGrid {
                    columns: schema
                    rows: rows.clone()
                    page_size: 12
                    selectable: false
                    searchable: true
                    tokens: live_tok
                }
            }
        }
        EuvDynamicNode::KeyValues { title, items } => {
            let map: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let desc_items: Vec<EuvDescriptionItem> = items
                .iter()
                .map(|kv: &DynamicKeyValue| {
                    EuvDescriptionItem::new(
                        DynamicUiBlock::interpolate_template(kv.get_key(), &map),
                        DynamicUiBlock::interpolate_template(kv.get_value(), &map),
                    )
                })
                .collect();
            let desc_title: String = title.trim().to_string();
            view! {
                EuvDescriptions {
                    title: desc_title
                    items: desc_items
                    columns: 2
                    bordered: true
                    tokens: live_tok
                }
            }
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
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Number(w))
                Height::Size(Length::Number(h))
                Paint::Background(pal.get_background())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Flex::Shrink(FlexFactor::One)
            };
            let painter = move |bounds: Rect, dl: &mut DisplayList| {
                let lp: ThemePalette = UiThemeState::live_tokens_untracked(live_tok).get_palette();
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
                            let expanded: String = DynamicUiBlock::interpolate_template(text, &map);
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
            let ctx: Context = Context::current();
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
            let resolved_title: String = DynamicUiBlock::interpolate_template(title, &map);
            let resolved_url: String = DynamicUiBlock::interpolate_template(url, &map);
            if !url.contains("{{") && !title.contains("{{") {
                return view! {
                    WebviewSurfaceCard {
                        title: resolved_title
                        url: resolved_url
                        height_px: *height_px
                        state: state.clone()
                        tokens: live_tok
                    }
                };
            }
            let title_tpl: String = title.clone();
            let url_tpl: String = url.clone();
            let h_px: f32 = *height_px;
            let st_web: AgentClientState = state.clone();
            let build_web = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let live_map: BTreeMap<String, Value> = app_state_sig.get();
                let next_title: String =
                    DynamicUiBlock::interpolate_template(&title_tpl, &live_map);
                let next_url: String = DynamicUiBlock::interpolate_template(&url_tpl, &live_map);
                vec![view! {
                    WebviewSurfaceCard {
                        title: next_title
                        url: next_url
                        height_px: h_px
                        state: st_web.clone()
                        tokens: tok_now
                    }
                }]
            };
            let host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                column {
                    style: host_style
                    bind_children: build_web
                }
            }
        }
        EuvDynamicNode::Button {
            id,
            label,
            variant,
            action_id,
            payload,
        } => {
            let init_state_snap: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let init_merged: Cow<'_, BTreeMap<String, Value>> =
                DynamicUiBlock::borrow_or_merge_state(&init_state_snap, &repeat_locals);
            let init_label: String =
                DynamicUiBlock::interpolate_template(label, init_merged.as_ref());
            let clean_label: String = if init_label.trim().is_empty() {
                LIVE_BTN_FALLBACK_LABEL.to_string()
            } else {
                init_label
            };
            let btn_id_owned: String = if !id.trim().is_empty() {
                id.trim().to_string()
            } else {
                action_id.trim().to_string()
            };
            let btn_lbl_for_ev: String = clean_label.clone();
            let payload_owned: Value = payload.clone();
            let action_owned: String = action_id.clone();
            let handlers_btn: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
            let init_btn: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
            let locals_btn: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let meta_btn: Rc<(String, String)> = Rc::clone(&app_meta);
            let st_btn: AgentClientState = state.clone();
            let btn_variant: EuvButtonVariant = map_dynamic_button_variant(*variant);
            view! {
                EuvButton {
                    label: clean_label
                    tokens: live_tok
                    variant: btn_variant
                    small()
                    on_click: move |ev: &Event| {
                        let event_val: Value = build_dynamic_click_event_value(
                            &btn_id_owned,
                            &btn_lbl_for_ev,
                            ev,
                            &locals_btn,
                            &payload_owned,
                        );
                        let _: DynamicUiEventRecord = st_btn.record_dynamic_ui_event(
                            &meta_btn.0,
                            &meta_btn.1,
                            "click",
                            &btn_id_owned,
                            &btn_lbl_for_ev,
                            event_val.clone(),
                        );
                        if let Some(ops) = handlers_btn.get(&action_owned) {
                            let mut click_locals: BTreeMap<String, Value> = (*locals_btn).clone();
                            let _: Option<Value> =
                            click_locals.insert(DYNAMIC_EVENT_VAR.to_string(), event_val.clone());
                            let _: Option<Value> =
                            click_locals.insert(DYNAMIC_EVENT_DOLLAR_VAR.to_string(), event_val);
                            execute_dynamic_logic_ops_full(
                                ops,
                                app_state_sig,
                                toast_sig,
                                &st_btn,
                                0,
                                (&handlers_btn, &init_btn, &click_locals, &meta_btn.0, &meta_btn.1),
                            );
                        }
                    }
                }
            }
        }
        EuvDynamicNode::Input {
            state_key,
            placeholder,
        } => {
            let init_str: String = app_state_sig
                .get_untracked()
                .get(state_key)
                .map(DynamicUiBlock::format_value)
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
            let st_inp: AgentClientState = state.clone();
            let meta_inp: Rc<(String, String)> = Rc::clone(&app_meta);
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let typed: String = input_sig.get();
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let prev_str: String = map
                        .get(&key_to_state)
                        .map(DynamicUiBlock::format_value)
                        .unwrap_or_default();
                    if prev_str != typed {
                        let _: Option<Value> =
                            map.insert(key_to_state.clone(), Value::String(typed.clone()));
                        let _: bool = app_state_sig.set(map);
                        let _: DynamicUiEventRecord = st_inp.record_dynamic_ui_event(
                            &meta_inp.0,
                            &meta_inp.1,
                            "input",
                            &key_to_state,
                            &typed,
                            Value::String(typed.clone()),
                        );
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    let next_str: String = map
                        .get(&key_from_state)
                        .map(DynamicUiBlock::format_value)
                        .unwrap_or_default();
                    let _: bool = input_sig.set_if_changed(next_str);
                })
            });
            let ctx: Context = Context::current();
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
                .is_some_and(DynamicUiBlock::value_is_truthy);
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
            let lbl_sw: String = label.clone();
            let st_sw: AgentClientState = state.clone();
            let meta_sw: Rc<(String, String)> = Rc::clone(&app_meta);
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let flag: bool = checked_sig.get();
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let prev: bool = map
                        .get(&key_to_state)
                        .is_some_and(DynamicUiBlock::value_is_truthy);
                    if prev != flag {
                        let _: Option<Value> = map.insert(key_to_state.clone(), Value::Bool(flag));
                        let _: bool = app_state_sig.set(map);
                        let _: DynamicUiEventRecord = st_sw.record_dynamic_ui_event(
                            &meta_sw.0,
                            &meta_sw.1,
                            "toggle",
                            &key_to_state,
                            &lbl_sw,
                            Value::Bool(flag),
                        );
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    let next_flag: bool = map
                        .get(&key_from_state)
                        .is_some_and(DynamicUiBlock::value_is_truthy);
                    let _: bool = checked_sig.set_if_changed(next_flag);
                })
            });
            let ctx: Context = Context::current();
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
                .map(|n: f64| AgentSafeSync::clamp_f32(n as f32, lo, hi))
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
            let st_sl: AgentClientState = state.clone();
            let meta_sl: Rc<(String, String)> = Rc::clone(&app_meta);
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let raw: f32 = slider_sig.get();
                    let quantized: f32 = AgentSafeSync::clamp_f32(
                        ((raw - lo) / step_val).round() * step_val + lo,
                        lo,
                        hi,
                    );
                    let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let prev: f32 = map
                        .get(&key_to_state)
                        .and_then(|v: &Value| v.as_f64())
                        .map(|n: f64| n as f32)
                        .unwrap_or(f32::NAN);
                    if !prev.is_finite() || (prev - quantized).abs() > 1e-4 {
                        let next_v: Value = Value::from(f64::from(quantized));
                        let _: Option<Value> = map.insert(key_to_state.clone(), next_v.clone());
                        let _: bool = app_state_sig.set(map);
                        let _: DynamicUiEventRecord = st_sl.record_dynamic_ui_event(
                            &meta_sl.0,
                            &meta_sl.1,
                            "slider",
                            &key_to_state,
                            &quantized.to_string(),
                            next_v,
                        );
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    if let Some(next_num) = map
                        .get(&key_from_state)
                        .and_then(|v: &Value| v.as_f64())
                        .map(|n: f64| AgentSafeSync::clamp_f32(n as f32, lo, hi))
                    {
                        let cur: f32 = slider_sig.get_untracked();
                        if (cur - next_num).abs() > 1e-4 {
                            let _: bool = slider_sig.set(next_num);
                        }
                    }
                })
            });
            let ctx: Context = Context::current();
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
                .map(DynamicUiBlock::format_value)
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
            let st_sel: AgentClientState = state.clone();
            let meta_sel: Rc<(String, String)> = Rc::clone(&app_meta);
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let idx: usize = sel_sig.get();
                    if let Some(chosen) = opts_to_state.get(idx) {
                        let mut map: BTreeMap<String, Value> = app_state_sig.get_untracked();
                        let prev: String = map
                            .get(&key_to_state)
                            .map(DynamicUiBlock::format_value)
                            .unwrap_or_default();
                        if prev != *chosen {
                            let _: Option<Value> =
                                map.insert(key_to_state.clone(), Value::String(chosen.clone()));
                            let _: bool = app_state_sig.set(map);
                            let _: DynamicUiEventRecord = st_sel.record_dynamic_ui_event(
                                &meta_sel.0,
                                &meta_sel.1,
                                "select",
                                &key_to_state,
                                chosen,
                                Value::String(chosen.clone()),
                            );
                        }
                    }
                });
                Effect::new(move || {
                    let map: BTreeMap<String, Value> = app_state_sig.get();
                    let current_str: String = map
                        .get(&key_from_state)
                        .map(DynamicUiBlock::format_value)
                        .unwrap_or_default();
                    if let Some(idx) = opts_from_state
                        .iter()
                        .position(|opt: &String| opt == &current_str)
                    {
                        let _: bool = sel_sig.set_if_changed(idx);
                    }
                })
            });
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(sel_node, sync_scope);
                },
                (),
            );
            sel_node
        }
        EuvDynamicNode::Conditional {
            when_expr,
            then_nodes,
            else_nodes,
        } => {
            let cond_expr: String = when_expr.clone();
            let then_owned: Vec<EuvDynamicNode> = then_nodes.clone();
            let else_owned: Vec<EuvDynamicNode> = else_nodes.clone();
            let handlers_c: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
            let init_c: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
            let locals_c: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let meta_c: Rc<(String, String)> = Rc::clone(&app_meta);
            let st_c: AgentClientState = state.clone();
            let init_snap: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let init_merged: Cow<'_, BTreeMap<String, Value>> =
                DynamicUiBlock::borrow_or_merge_state(&init_snap, &locals_c);
            let init_ok: bool = DynamicUiBlock::evaluate_expr(&cond_expr, init_merged.as_ref())
                .map(|val: Value| DynamicUiBlock::value_is_truthy(&val))
                .unwrap_or(false);
            let branch_sig: Signal<bool> = Signal::new(init_ok);
            let cond_expr_eff: String = cond_expr;
            let locals_eff: Rc<BTreeMap<String, Value>> = Rc::clone(&locals_c);
            let (cond_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let st_now: BTreeMap<String, Value> = app_state_sig.get();
                    let merged: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(&st_now, &locals_eff);
                    let ok: bool = DynamicUiBlock::evaluate_expr(&cond_expr_eff, merged.as_ref())
                        .map(|val: Value| DynamicUiBlock::value_is_truthy(&val))
                        .unwrap_or(false);
                    let _: bool = branch_sig.set_if_changed(ok);
                })
            });
            let build_branch = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let ok: bool = branch_sig.get();
                let active_nodes: &[EuvDynamicNode] = if ok { &then_owned } else { &else_owned };
                active_nodes
                    .iter()
                    .map(|child: &EuvDynamicNode| {
                        mount_euv_dynamic_node(
                            child,
                            (app_state_sig, toast_sig),
                            (
                                Rc::clone(&handlers_c),
                                Rc::clone(&init_c),
                                Rc::clone(&locals_c),
                                Rc::clone(&meta_c),
                            ),
                            &st_c,
                            tok_now,
                        )
                    })
                    .collect()
            };
            let host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let cond_node: NodeId = view! {
                column {
                    style: host_style
                    bind_children: build_branch
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(cond_node, cond_scope);
                },
                (),
            );
            cond_node
        }
        EuvDynamicNode::Repeat {
            items_key,
            item_var,
            index_var,
            template,
            empty_text,
        } => {
            let key_owned: String = items_key.clone();
            let item_v: String = if item_var.trim().is_empty() {
                DEFAULT_REPEAT_ITEM_VAR.to_string()
            } else {
                item_var.trim().to_string()
            };
            let index_v: String = if index_var.trim().is_empty() {
                DEFAULT_REPEAT_INDEX_VAR.to_string()
            } else {
                index_var.trim().to_string()
            };
            let tpl_node: EuvDynamicNode = (**template).clone();
            let empty_owned: String = empty_text.clone();
            let handlers_r: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
            let init_r: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
            let parent_locals: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let meta_r: Rc<(String, String)> = Rc::clone(&app_meta);
            let st_r: AgentClientState = state.clone();
            let init_snap: BTreeMap<String, Value> = app_state_sig.get_untracked();
            let init_merged: Cow<'_, BTreeMap<String, Value>> =
                DynamicUiBlock::borrow_or_merge_state(&init_snap, &parent_locals);
            let init_items: Vec<Value> =
                DynamicUiBlock::lookup_state_path(&key_owned, init_merged.as_ref())
                    .and_then(|val: &Value| val.as_array())
                    .cloned()
                    .unwrap_or_default();
            let items_sig: Signal<Vec<Value>> = Signal::new(init_items);
            let key_eff: String = key_owned;
            let locals_eff: Rc<BTreeMap<String, Value>> = Rc::clone(&parent_locals);
            let (repeat_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let st_now: BTreeMap<String, Value> = app_state_sig.get();
                    let merged: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(&st_now, &locals_eff);
                    let next_items: Vec<Value> =
                        DynamicUiBlock::lookup_state_path(&key_eff, merged.as_ref())
                            .and_then(|val: &Value| val.as_array())
                            .cloned()
                            .unwrap_or_default();
                    let _: bool = items_sig.set_if_changed(next_items);
                })
            });
            let build_rows = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let lp: ThemePalette = tok_now.get_palette();
                let items_slice: Vec<Value> = items_sig.get();
                if items_slice.is_empty() {
                    if empty_owned.trim().is_empty() {
                        return Vec::new();
                    }
                    let empty_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(12.0))
                        Text::Color(lp.get_muted_foreground())
                        Text::Overflow(TextOverflow::Wrap)
                    };
                    let st_now: BTreeMap<String, Value> = app_state_sig.get_untracked();
                    let merged: Cow<'_, BTreeMap<String, Value>> =
                        DynamicUiBlock::borrow_or_merge_state(&st_now, &parent_locals);
                    let empty_str: String =
                        DynamicUiBlock::interpolate_template(&empty_owned, merged.as_ref());
                    return vec![view! {
                        text {
                            style: empty_style
                            { empty_str }
                        }
                    }];
                }
                let mut rows: Vec<NodeId> = Vec::with_capacity(items_slice.len());
                for (idx, item_val) in items_slice.into_iter().enumerate() {
                    let mut row_locals: BTreeMap<String, Value> = (*parent_locals).clone();
                    let _: Option<Value> = row_locals.insert(item_v.clone(), item_val);
                    let _: Option<Value> =
                        row_locals.insert(index_v.clone(), Value::from(idx as u64));
                    rows.push(mount_euv_dynamic_node(
                        &tpl_node,
                        (app_state_sig, toast_sig),
                        (
                            Rc::clone(&handlers_r),
                            Rc::clone(&init_r),
                            Rc::new(row_locals),
                            Rc::clone(&meta_r),
                        ),
                        &st_r,
                        tok_now,
                    ));
                }
                rows
            };
            let list_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let repeat_node: NodeId = view! {
                column {
                    style: list_style
                    bind_children: build_rows
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(repeat_node, repeat_scope);
                },
                (),
            );
            repeat_node
        }
        EuvDynamicNode::Stat {
            id,
            label,
            value,
            delta,
            tone,
            on_click_action,
        } => {
            let lbl_tpl: String = label.clone();
            let val_tpl: String = value.clone();
            let delta_tpl: String = delta.clone();
            let stat_tone: DynamicTone = *tone;
            let locals_s: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let build_stat = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let lp: ThemePalette = tok_now.get_palette();
                let lg: ThemeGeometry = tok_now.get_geometry();
                let st_snap: BTreeMap<String, Value> = app_state_sig.get();
                let merged: Cow<'_, BTreeMap<String, Value>> =
                    DynamicUiBlock::borrow_or_merge_state(&st_snap, &locals_s);
                let exp_lbl: String =
                    DynamicUiBlock::interpolate_template(&lbl_tpl, merged.as_ref());
                let exp_val: String =
                    DynamicUiBlock::interpolate_template(&val_tpl, merged.as_ref());
                let exp_delta: String =
                    DynamicUiBlock::interpolate_template(&delta_tpl, merged.as_ref());
                let tone_col: Color = resolve_dynamic_tone_color(stat_tone, lp);
                let card_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Gap(Length::Number(4.0))
                    Space::Padding(Edges::new(10.0, 12.0, 10.0, 12.0))
                    Paint::Background(lp.get_background())
                    Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                    Paint::Radius(Length::Number(lg.get_radius_md()))
                    Flex::Shrink(FlexFactor::None)
                };
                let top_row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let lbl_style: Style = style! {
                    Text::Size(Length::Number(11.5))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(lp.get_muted_foreground())
                };
                let val_style: Style = style! {
                    Text::Size(Length::Number(20.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(lp.get_foreground())
                };
                let accent_dot_style: Style = style! {
                    Width::Size(Length::Number(8.0))
                    Height::Size(Length::Number(8.0))
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(tone_col)
                    Flex::Shrink(FlexFactor::None)
                };
                let has_delta: bool = !exp_delta.trim().is_empty();
                let delta_badge: NodeId = view! {
                    EuvBadge {
                        label: exp_delta
                        tone: map_dynamic_tone(stat_tone)
                        tokens: tok_now
                    }
                };
                vec![view! {
                    column {
                        style: card_style
                        row {
                            style: top_row_style
                            text {
                                style: lbl_style
                                { exp_lbl }
                            }
                            column {
                                style: accent_dot_style
                            }
                        }
                        text {
                            style: val_style
                            { exp_val }
                        }
                        if has_delta {
                            { delta_badge }
                        }
                    }
                }]
            };
            let clickable: bool = !on_click_action.trim().is_empty();
            let stat_host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                if clickable { Interact::Cursor(CursorIcon::Pointer) } else { Interact::Cursor(CursorIcon::Default) }
                Flex::Shrink(FlexFactor::None)
            };
            let stat_node: NodeId = view! {
                column {
                    style: stat_host_style
                    bind_children: build_stat
                }
            };
            let click_lbl: &str = if !label.trim().is_empty() { label } else { id };
            attach_dynamic_click_listener(
                stat_node,
                (id, click_lbl, on_click_action, Value::Null),
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
            );
            stat_node
        }
        EuvDynamicNode::Steps { items, active_expr } => {
            let step_labels: Vec<String> = items.clone();
            let max_idx: usize = step_labels.len().saturating_sub(1);
            let expr_owned: String = active_expr.clone();
            let locals_st: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let init_merged: BTreeMap<String, Value> =
                merged_dynamic_state(&app_state_sig.get_untracked(), &locals_st);
            let init_idx: usize = eval_dynamic_index_expr(&expr_owned, &init_merged)
                .unwrap_or(0)
                .min(max_idx);
            let active_sig: Signal<usize> = Signal::new(init_idx);
            let steps_node: NodeId = view! {
                EuvSteps {
                    labels: step_labels
                    active: active_sig
                    tokens: live_tok
                }
            };
            let (steps_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let merged: BTreeMap<String, Value> =
                        merged_dynamic_state(&app_state_sig.get(), &locals_st);
                    let next_idx: usize = eval_dynamic_index_expr(&expr_owned, &merged)
                        .unwrap_or(0)
                        .min(max_idx);
                    let _: bool = active_sig.set_if_changed(next_idx);
                })
            });
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(steps_node, steps_scope);
                },
                (),
            );
            steps_node
        }
        EuvDynamicNode::Collapsible {
            title,
            default_open,
            children,
        } => {
            let init_merged: BTreeMap<String, Value> =
                merged_dynamic_state(&app_state_sig.get_untracked(), &repeat_locals);
            let expanded_title: String = DynamicUiBlock::interpolate_template(title, &init_merged);
            let clean_title: String = if expanded_title.trim().is_empty() {
                COLLAPSIBLE_FALLBACK_TITLE.to_string()
            } else {
                expanded_title
            };
            let open_sig: Signal<bool> = Signal::new(*default_open);
            let body_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let mounted: Vec<NodeId> = mount_euv_dynamic_children(
                children,
                (app_state_sig, toast_sig),
                &shared_maps,
                state,
                live_tok,
            );
            let body_col: NodeId = view! {
                column {
                    style: body_style
                }
            };
            append_dynamic_children(body_col, &mounted);
            view! {
                EuvCollapsible {
                    open: open_sig
                    title: clean_title
                    content: body_col
                    tokens: live_tok
                }
            }
        }
        EuvDynamicNode::KeyValue { items } => {
            let items_owned: Vec<DynamicKeyValue> = items.clone();
            let locals_kv: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let build_kv = move || -> Vec<NodeId> {
                let tok_now: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                let merged: BTreeMap<String, Value> =
                    merged_dynamic_state(&app_state_sig.get(), &locals_kv);
                let desc_items: Vec<EuvDescriptionItem> = items_owned
                    .iter()
                    .map(|kv: &DynamicKeyValue| {
                        EuvDescriptionItem::new(
                            DynamicUiBlock::interpolate_template(kv.get_key(), &merged),
                            DynamicUiBlock::interpolate_template(kv.get_value(), &merged),
                        )
                    })
                    .collect();
                vec![view! {
                    EuvDescriptions {
                        items: desc_items
                        columns: 2
                        bordered: true
                        tokens: tok_now
                    }
                }]
            };
            let kv_host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                column {
                    style: kv_host_style
                    bind_children: build_kv
                }
            }
        }
        EuvDynamicNode::Canvas2d {
            width,
            height,
            background,
            commands,
            draw_script,
            on_tick_handler,
            tick_ms,
            on_key_handler,
            on_pointer_down_handler,
            on_pointer_move_handler,
            interactive_controls,
        } => {
            let w: f32 = width.clamp(80.0, 960.0);
            let h: f32 = height.clamp(40.0, 640.0);
            let bg_override: Option<Color> = parse_dynamic_hex_color(background);
            let canvas_bg: Color = bg_override.unwrap_or_else(|| pal.get_background());
            let cmds_owned: Vec<DynamicCanvas2dCommand> = commands.clone();
            let draw_script_owned: String = draw_script.clone();
            let locals_cv: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
            let canvas_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Number(w))
                Height::Size(Length::Number(h))
                Paint::Background(canvas_bg)
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Flex::Shrink(FlexFactor::One)
            };
            let painter = move |bounds: Rect, dl: &mut DisplayList| {
                let lp: ThemePalette = UiThemeState::live_tokens_untracked(live_tok).get_palette();
                let merged: BTreeMap<String, Value> =
                    merged_dynamic_state(&app_state_sig.get_untracked(), &locals_cv);
                let ox: f32 = bounds.get_x();
                let oy: f32 = bounds.get_y();
                let bw: f32 = bounds.get_width().max(1.0);
                let bh: f32 = bounds.get_height().max(1.0);
                dl.push(DrawCommand::PushClip(bounds));
                let mut frame_cmds: Vec<DynamicCanvas2dCommand> = cmds_owned.clone();
                if !draw_script_owned.trim().is_empty()
                    && let Ok(script_cmds) =
                        DynamicScriptVm::render_canvas(&draw_script_owned, &merged, (bw, bh))
                {
                    frame_cmds.extend(script_cmds);
                }
                for cmd in frame_cmds.iter() {
                    match cmd {
                        DynamicCanvas2dCommand::Rect {
                            x,
                            y,
                            w: rw,
                            h: rh,
                            radius,
                            color,
                            tone,
                            filled,
                            stroke_width,
                        } => {
                            let col: Color = parse_dynamic_hex_color(color)
                                .unwrap_or_else(|| resolve_dynamic_tone_color(*tone, lp));
                            let sw: f32 = stroke_width.clamp(0.5, 16.0);
                            let (fill_c, border): (Color, Border) = if *filled {
                                (col, Border::new(0.0, COLOR_TRANSPARENT))
                            } else {
                                (COLOR_TRANSPARENT, Border::new(sw, col))
                            };
                            dl.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(ox + *x, oy + *y, rw.max(1.0), rh.max(1.0)),
                                color: fill_c,
                                radius: CornerRadius::all(radius.max(0.0)),
                                border,
                            });
                        }
                        DynamicCanvas2dCommand::Circle {
                            cx,
                            cy,
                            r,
                            color,
                            tone,
                            filled,
                            stroke_width,
                        } => {
                            let col: Color = parse_dynamic_hex_color(color)
                                .unwrap_or_else(|| resolve_dynamic_tone_color(*tone, lp));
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
                                    border: Border::new(stroke_width.clamp(0.5, 16.0), col),
                                });
                            }
                        }
                        DynamicCanvas2dCommand::Line {
                            x1,
                            y1,
                            x2,
                            y2,
                            width: lw,
                            color,
                            tone,
                        } => {
                            let col: Color = parse_dynamic_hex_color(color)
                                .unwrap_or_else(|| resolve_dynamic_tone_color(*tone, lp));
                            dl.push(DrawCommand::Line {
                                from: Point::new(ox + *x1, oy + *y1),
                                to: Point::new(ox + *x2, oy + *y2),
                                color: col,
                                width: lw.clamp(0.5, 16.0),
                            });
                        }
                        DynamicCanvas2dCommand::Polyline {
                            points,
                            width: lw,
                            color,
                            closed,
                            tone,
                        } => {
                            if points.len() >= 2 {
                                let col: Color = parse_dynamic_hex_color(color)
                                    .unwrap_or_else(|| resolve_dynamic_tone_color(*tone, lp));
                                let sw: f32 = lw.clamp(0.5, 16.0);
                                for seg in points.windows(2) {
                                    dl.push(DrawCommand::Line {
                                        from: Point::new(ox + seg[0][0], oy + seg[0][1]),
                                        to: Point::new(ox + seg[1][0], oy + seg[1][1]),
                                        color: col,
                                        width: sw,
                                    });
                                }
                                if *closed && points.len() >= 3 {
                                    let first: [f32; 2] = points[0];
                                    let last: [f32; 2] = points[points.len() - 1];
                                    dl.push(DrawCommand::Line {
                                        from: Point::new(ox + last[0], oy + last[1]),
                                        to: Point::new(ox + first[0], oy + first[1]),
                                        color: col,
                                        width: sw,
                                    });
                                }
                            }
                        }
                        DynamicCanvas2dCommand::Text {
                            x,
                            y,
                            text,
                            size,
                            color,
                            tone,
                        } => {
                            let col: Color = parse_dynamic_hex_color(color)
                                .unwrap_or_else(|| resolve_dynamic_tone_color(*tone, lp));
                            let expanded: String =
                                DynamicUiBlock::interpolate_template(text, &merged);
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
            let mut ctx: Context = Context::current();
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
            let running_sig: Signal<bool> = Signal::new(true);
            let key_handler_name: String = on_key_handler.trim().to_string();
            let tick_handler_name: String = on_tick_handler.trim().to_string();
            let ptr_down_name: String = on_pointer_down_handler.trim().to_string();
            let ptr_move_name: String = on_pointer_move_handler.trim().to_string();
            let clamped_tick_ms: u64 = if !tick_handler_name.is_empty() && *tick_ms > 0 {
                (*tick_ms).clamp(16, 1000) as u64
            } else {
                0
            };
            if !ptr_down_name.is_empty() {
                let h_map: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
                let init_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
                let loc_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
                let meta_ref: Rc<(String, String)> = Rc::clone(&app_meta);
                let st_ptr: AgentClientState = state.clone();
                let sc_ptr: SceneHandle = ctx.get_scene().clone();
                let h_name: String = ptr_down_name.clone();
                ctx.on_pointer_down(canvas_node, move |ev: &Event| {
                    let EventKind::PointerDown(pt) = ev.get_kind() else {
                        return;
                    };
                    let (lx, ly, cw, ch): (f32, f32, f32, f32) = sc_ptr.with_read(
                        |tree: &SceneTree| {
                            tree.get_node(canvas_node)
                                .map(|n: &SceneNode| {
                                    let b: Rect = n.get_layout_box().get_bounds();
                                    (
                                        (pt.get_x() - b.get_x()).clamp(0.0, b.get_width().max(1.0)),
                                        (pt.get_y() - b.get_y())
                                            .clamp(0.0, b.get_height().max(1.0)),
                                        b.get_width().max(1.0),
                                        b.get_height().max(1.0),
                                    )
                                })
                                .unwrap_or((0.0, 0.0, w, h))
                        },
                        (0.0, 0.0, w, h),
                    );
                    dispatch_canvas_script_event(
                        &h_name,
                        json!({
                            DYNAMIC_PAYLOAD_X: lx,
                            DYNAMIC_PAYLOAD_Y: ly,
                            GAME_EVENT_WIDTH_FIELD: cw,
                            GAME_EVENT_HEIGHT_FIELD: ch,
                        }),
                        (app_state_sig, toast_sig),
                        (&h_map, &init_ref, &loc_ref, &meta_ref),
                        &st_ptr,
                    );
                });
            }
            if !ptr_move_name.is_empty() {
                let h_map: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
                let init_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
                let loc_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
                let meta_ref: Rc<(String, String)> = Rc::clone(&app_meta);
                let st_ptr: AgentClientState = state.clone();
                let sc_ptr: SceneHandle = ctx.get_scene().clone();
                let h_name: String = ptr_move_name.clone();
                ctx.on_pointer_move(canvas_node, move |ev: &Event| {
                    let EventKind::PointerMove(pt) = ev.get_kind() else {
                        return;
                    };
                    let (lx, ly, cw, ch): (f32, f32, f32, f32) = sc_ptr.with_read(
                        |tree: &SceneTree| {
                            tree.get_node(canvas_node)
                                .map(|n: &SceneNode| {
                                    let b: Rect = n.get_layout_box().get_bounds();
                                    (
                                        (pt.get_x() - b.get_x()).clamp(0.0, b.get_width().max(1.0)),
                                        (pt.get_y() - b.get_y())
                                            .clamp(0.0, b.get_height().max(1.0)),
                                        b.get_width().max(1.0),
                                        b.get_height().max(1.0),
                                    )
                                })
                                .unwrap_or((0.0, 0.0, w, h))
                        },
                        (0.0, 0.0, w, h),
                    );
                    dispatch_canvas_script_event(
                        &h_name,
                        json!({
                            DYNAMIC_PAYLOAD_X: lx,
                            DYNAMIC_PAYLOAD_Y: ly,
                            GAME_EVENT_WIDTH_FIELD: cw,
                            GAME_EVENT_HEIGHT_FIELD: ch,
                        }),
                        (app_state_sig, toast_sig),
                        (&h_map, &init_ref, &loc_ref, &meta_ref),
                        &st_ptr,
                    );
                });
            }
            if !key_handler_name.is_empty() {
                let h_map: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
                let init_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
                let loc_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
                let meta_ref: Rc<(String, String)> = Rc::clone(&app_meta);
                let st_key: AgentClientState = state.clone();
                let h_name: String = key_handler_name.clone();
                ctx.on_key(canvas_node, move |ev: &Event| {
                    if let EventKind::KeyDown(code, _) = ev.get_kind() {
                        let key_str: String = match code {
                            KeyCode::ArrowUp => GAME_KEY_ARROW_UP.to_string(),
                            KeyCode::ArrowDown => GAME_KEY_ARROW_DOWN.to_string(),
                            KeyCode::ArrowLeft => GAME_KEY_ARROW_LEFT.to_string(),
                            KeyCode::ArrowRight => GAME_KEY_ARROW_RIGHT.to_string(),
                            KeyCode::Space => GAME_KEY_SPACE.to_string(),
                            KeyCode::Enter => GAME_KEY_ENTER.to_string(),
                            KeyCode::Escape => GAME_KEY_ESCAPE.to_string(),
                            KeyCode::Character(ch) => ch.to_string(),
                            _ => return,
                        };
                        dispatch_canvas_script_event(
                            &h_name,
                            json!({
                                GAME_EVENT_KEY_FIELD: key_str,
                                GAME_EVENT_WIDTH_FIELD: w,
                                GAME_EVENT_HEIGHT_FIELD: h,
                            }),
                            (app_state_sig, toast_sig),
                            (&h_map, &init_ref, &loc_ref, &meta_ref),
                            &st_key,
                        );
                    }
                });
            }
            if clamped_tick_ms > 0 {
                schedule_canvas_game_tick(
                    canvas_node,
                    tick_handler_name.clone(),
                    clamped_tick_ms,
                    (w, h),
                    (running_sig, app_state_sig, toast_sig),
                    (
                        Rc::clone(&handlers),
                        Rc::clone(&initial_state),
                        Rc::clone(&repeat_locals),
                        Rc::clone(&app_meta),
                    ),
                    state.clone(),
                );
            }
            if !*interactive_controls {
                return canvas_node;
            }
            let wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let ctrl_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Number(w))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let grp_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let btn_fit_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Shrink(FlexFactor::None)
            };
            let toggle_host_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Shrink(FlexFactor::None)
            };
            let toggle_btn: NodeId = view! {
                row {
                    style: toggle_host_style
                }
            };
            let toggle_btn_fit: Style = btn_fit_style;
            ctx.bind_children(toggle_btn, move || -> Vec<NodeId> {
                let is_running: bool = running_sig.get();
                let lbl: String = if is_running {
                    BTN_GAME_PAUSE.to_string()
                } else {
                    BTN_GAME_PLAY.to_string()
                };
                let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                vec![view! {
                    EuvButton {
                        label: lbl
                        tokens: cur_tok
                        outline()
                        small()
                        style: toggle_btn_fit
                        on_click: move |_: &Event| {
                            let _: bool = running_sig.set(!running_sig.get_untracked());
                        }
                    }
                }]
            });
            let init_reset: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
            let reset_btn: NodeId = view! {
                EuvButton {
                    label: BTN_GAME_RESET.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    style: btn_fit_style
                    on_click: move |_: &Event| {
                        let _: bool = app_state_sig.set((*init_reset).clone());
                        let _: bool = toast_sig.set(String::new());
                    }
                }
            };
            let left_grp: NodeId = view! {
                row {
                    style: grp_style
                    { toggle_btn }
                    { reset_btn }
                }
            };
            let mut ctrl_children: Vec<NodeId> = vec![left_grp];
            if !key_handler_name.is_empty() {
                let dpad_specs: [(&str, &str); 4] = [
                    (GAME_DPAD_LEFT, GAME_KEY_ARROW_LEFT),
                    (GAME_DPAD_UP, GAME_KEY_ARROW_UP),
                    (GAME_DPAD_DOWN, GAME_KEY_ARROW_DOWN),
                    (GAME_DPAD_RIGHT, GAME_KEY_ARROW_RIGHT),
                ];
                let dpad_row: NodeId = view! {
                    row {
                        style: grp_style
                    }
                };
                for (glyph, key_const) in dpad_specs {
                    let h_map: Rc<BTreeMap<String, Vec<DynamicLogicOp>>> = Rc::clone(&handlers);
                    let init_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&initial_state);
                    let loc_ref: Rc<BTreeMap<String, Value>> = Rc::clone(&repeat_locals);
                    let meta_ref: Rc<(String, String)> = Rc::clone(&app_meta);
                    let st_pad: AgentClientState = state.clone();
                    let h_name: String = key_handler_name.clone();
                    let k_str: String = key_const.to_string();
                    let pad_btn: NodeId = view! {
                        EuvButton {
                            label: glyph.to_string()
                            tokens: live_tok
                            outline()
                            small()
                            style: btn_fit_style
                            on_click: move |_: &Event| {
                                dispatch_canvas_script_event(
                                    &h_name,
                                    json!({
                                        GAME_EVENT_KEY_FIELD: k_str,
                                        GAME_EVENT_WIDTH_FIELD: w,
                                        GAME_EVENT_HEIGHT_FIELD: h,
                                    }),
                                    (app_state_sig, toast_sig),
                                    (&h_map, &init_ref, &loc_ref, &meta_ref),
                                    &st_pad,
                                );
                            }
                        }
                    };
                    ctx.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            tree.append_child(dpad_row, pad_btn);
                        },
                        (),
                    );
                }
                ctrl_children.push(dpad_row);
            }
            let ctrl_row: NodeId = view! {
                row {
                    style: ctrl_row_style
                }
            };
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for child in ctrl_children.into_iter() {
                        tree.append_child(ctrl_row, child);
                    }
                },
                (),
            );
            view! {
                column {
                    style: wrap_style
                    { canvas_node }
                    { ctrl_row }
                }
            }
        }
        EuvDynamicNode::Viewport3d {
            title,
            shape,
            accent_hex,
            auto_rotate,
        } => {
            let init_merged: BTreeMap<String, Value> =
                merged_dynamic_state(&app_state_sig.get_untracked(), &repeat_locals);
            let resolved_title: String = DynamicUiBlock::interpolate_template(title, &init_merged);
            let display_title: String = if resolved_title.trim().is_empty() {
                VIEWPORT3D_FALLBACK_TITLE.to_string()
            } else {
                resolved_title
            };
            let shape_val: Dynamic3dShape = *shape;
            let shape_label: &str = match shape_val {
                Dynamic3dShape::Cube => SHAPE_LABEL_CUBE,
                Dynamic3dShape::Octahedron => SHAPE_LABEL_OCTAHEDRON,
                Dynamic3dShape::Sphere => SHAPE_LABEL_SPHERE,
                Dynamic3dShape::Torus => SHAPE_LABEL_TORUS,
                Dynamic3dShape::Pyramid => SHAPE_LABEL_PYRAMID,
            };
            let accent_override: Option<Color> = parse_dynamic_hex_color(accent_hex);
            let init_yaw: f32 = if *auto_rotate {
                VIEWPORT3D_INIT_YAW + 0.18
            } else {
                VIEWPORT3D_INIT_YAW
            };
            let yaw_sig: Signal<f32> = Signal::new(init_yaw);
            let pitch_sig: Signal<f32> = Signal::new(VIEWPORT3D_INIT_PITCH);
            let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let last_pt: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new((0.0, 0.0)));
            let canvas_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Height::Size(Length::Number(VIEWPORT3D_CANVAS_HEIGHT_PX))
                Paint::Background(pal.get_background())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Grab)
                Flex::Shrink(FlexFactor::One)
            };
            let (mesh_verts, mesh_tris): (Vec<[f32; 3]>, Vec<[usize; 3]>) =
                build_dynamic_3d_mesh(shape_val);
            let painter = move |bounds: Rect, dl: &mut DisplayList| {
                let lp: ThemePalette = UiThemeState::live_tokens_untracked(live_tok).get_palette();
                let accent: Color = accent_override.unwrap_or_else(|| lp.get_primary());
                paint_dynamic_viewport_3d(
                    dl,
                    bounds,
                    &mesh_verts,
                    &mesh_tris,
                    (yaw_sig.get_untracked(), pitch_sig.get_untracked()),
                    accent,
                    lp,
                );
            };
            let canvas_node: NodeId = view! {
                canvas {
                    style: canvas_style
                    painter: painter
                }
            };
            let mut ctx: Context = Context::current();
            let drag_down: Rc<Cell<bool>> = Rc::clone(&dragging);
            let pt_down: Rc<Cell<(f32, f32)>> = Rc::clone(&last_pt);
            ctx.on_pointer_down(canvas_node, move |ev: &Event| {
                if let EventKind::PointerDown(pt) = ev.get_kind() {
                    drag_down.set(true);
                    pt_down.set((pt.get_x(), pt.get_y()));
                }
            });
            let drag_move: Rc<Cell<bool>> = Rc::clone(&dragging);
            let pt_move: Rc<Cell<(f32, f32)>> = Rc::clone(&last_pt);
            ctx.on_pointer_move(canvas_node, move |ev: &Event| {
                if !drag_move.get() {
                    return;
                }
                if let EventKind::PointerMove(pt) = ev.get_kind() {
                    let nx: f32 = pt.get_x();
                    let ny: f32 = pt.get_y();
                    let (px, py): (f32, f32) = pt_move.replace((nx, ny));
                    let dx: f32 = nx - px;
                    let dy: f32 = ny - py;
                    let next_yaw: f32 = yaw_sig.get_untracked() + dx * 0.012;
                    let next_pitch: f32 =
                        (pitch_sig.get_untracked() + dy * 0.012).clamp(-1.45, 1.45);
                    let _: bool = yaw_sig.set(next_yaw);
                    let _: bool = pitch_sig.set(next_pitch);
                }
            });
            let drag_up: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_up(canvas_node, move |_: &Event| {
                drag_up.set(false);
            });
            let drag_cancel: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_cancel(canvas_node, move |_: &Event| {
                drag_cancel.set(false);
            });
            let paint_scene: SceneHandle = ctx.get_scene().clone();
            let (vp_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let _: f32 = yaw_sig.get();
                    let _: f32 = pitch_sig.get();
                    paint_scene.with_write(
                        |tree: &mut SceneTree| {
                            tree.mark_dirty(canvas_node, DIRTY_PAINT);
                        },
                        (),
                    );
                })
            });
            let reset_btn: NodeId = view! {
                EuvButton {
                    label: BTN_RESET_3D_VIEW.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: move |_: &Event| {
                        let _: bool = yaw_sig.set(init_yaw);
                        let _: bool = pitch_sig.set(VIEWPORT3D_INIT_PITCH);
                    }
                }
            };
            let shape_badge: NodeId = view! {
                EuvBadge {
                    label: shape_label.to_string()
                    tone: EuvTone::Primary
                    tokens: live_tok
                }
            };
            let wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(pal.get_card())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let head_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let title_grp_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
            };
            let title_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_foreground())
            };
            let hint_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Color(pal.get_muted_foreground())
            };
            let vp_card: NodeId = view! {
                column {
                    style: wrap_style
                    row {
                        style: head_style
                        row {
                            style: title_grp_style
                            { shape_badge }
                            text {
                                style: title_style
                                { display_title }
                            }
                        }
                        { reset_btn }
                    }
                    { canvas_node }
                    text {
                        style: hint_style
                        { VIEWPORT3D_DRAG_HINT }
                    }
                }
            };
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(vp_card, vp_scope);
                },
                (),
            );
            vp_card
        }
    }
}

/// Dispatches one interactive `Canvas2d` / `GameCanvas` event (`tick`, `key`, `pointer`) into a registered `LiveEuvApp` handler.
///
/// # Arguments
///
/// - `&str` - Registered handler key in `handlers`.
/// - `Value` - Structured JSON event payload bound to `event` and `$event`.
/// - `(Signal<BTreeMap<String, Value>>, Signal<String>)` - Live app state and toast signals.
/// - `CanvasScriptCtxRefs<'_>` - Shared handler registry, initial state, locals, and app metadata.
/// - `&AgentClientState` - Shared client state.
fn dispatch_canvas_script_event(
    handler_name: &str,
    event_val: Value,
    signals: (Signal<BTreeMap<String, Value>>, Signal<String>),
    ctx_maps: CanvasScriptCtxRefs<'_>,
    state: &AgentClientState,
) {
    let Some(ops) = ctx_maps.0.get(handler_name) else {
        return;
    };
    let mut ev_locals: BTreeMap<String, Value> = ctx_maps.2.as_ref().clone();
    let _: Option<Value> = ev_locals.insert(DYNAMIC_EVENT_VAR.to_string(), event_val.clone());
    let _: Option<Value> = ev_locals.insert(DYNAMIC_EVENT_DOLLAR_VAR.to_string(), event_val);
    execute_dynamic_logic_ops_full(
        ops,
        signals.0,
        signals.1,
        state,
        0,
        (
            ctx_maps.0,
            ctx_maps.1,
            &ev_locals,
            &ctx_maps.3.0,
            &ctx_maps.3.1,
        ),
    );
}

/// Schedules the next lifecycle-safe interactive game tick for a mounted `Canvas2d`, automatically terminating when the canvas node unmounts from the scene tree.
///
/// # Arguments
///
/// - `NodeId` - Mounted canvas scene node handle.
/// - `String` - Handler key invoked on each tick.
/// - `u64` - Clamped tick interval in milliseconds (`16..=1000`).
/// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
/// - `CanvasGameSignals` - Running flag, app state, and toast signals.
/// - `DynamicNodeCtxMaps` - Shared handler registry, initial state, locals, and app metadata.
/// - `AgentClientState` - Shared client state.
fn schedule_canvas_game_tick(
    canvas_node: NodeId,
    handler_name: String,
    tick_ms: u64,
    dims: (f32, f32),
    signals: CanvasGameSignals,
    ctx_maps: DynamicNodeCtxMaps,
    state: AgentClientState,
) {
    let ctx: Context = Context::current();
    let scene: SceneHandle = ctx.get_scene().clone();
    let _: u64 = ctx.schedule_timeout(tick_ms, move || {
        let alive: bool = scene.with_read(
            |tree: &SceneTree| tree.get_node(canvas_node).is_some(),
            false,
        );
        if !alive {
            return;
        }
        if signals.0.get_untracked() {
            let dt_secs: f64 = (tick_ms as f64) / 1000.0;
            dispatch_canvas_script_event(
                &handler_name,
                json!({
                    GAME_EVENT_DT_FIELD: dt_secs,
                    GAME_EVENT_WIDTH_FIELD: dims.0,
                    GAME_EVENT_HEIGHT_FIELD: dims.1,
                }),
                (signals.1, signals.2),
                (&ctx_maps.0, &ctx_maps.1, &ctx_maps.2, &ctx_maps.3),
                &state,
            );
        }
        schedule_canvas_game_tick(
            canvas_node,
            handler_name,
            tick_ms,
            dims,
            signals,
            ctx_maps,
            state,
        );
    });
}

#[cfg(test)]
#[path = "../../tests/dynamic_renderer/mod.rs"]
mod tests;
