use super::*;

/// Formats a raw token count into a compact human-readable label (`1.2M`, `14.5k`, `840`).
///
/// # Arguments
///
/// - `u64` - Raw token count.
///
/// # Returns
///
/// - `String` - Compact formatted token string.
#[must_use]
pub fn format_analytics_tokens(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        let millions: f64 = (tokens as f64) / 1_000_000.0;
        format!("{millions:.1}M")
    } else if tokens >= 1_000 {
        let thousands: f64 = (tokens as f64) / 1_000.0;
        format!("{thousands:.1}k")
    } else {
        format!("{tokens}")
    }
}

/// Formats a millisecond duration into a compact latency caption (`1.4s` or `320ms`).
///
/// # Arguments
///
/// - `u64` - Duration in milliseconds.
///
/// # Returns
///
/// - `String` - Compact latency label.
#[must_use]
pub fn format_analytics_latency(ms: u64) -> String {
    if ms >= 1_000 {
        let secs: f64 = (ms as f64) / 1_000.0;
        format!("{secs:.1}s")
    } else {
        format!("{ms}ms")
    }
}

/// Builds the native GPU vector [`EuvChartOption`] for the multi-series Token Consumption Line Chart (`Total`, `Prompt`, `Completion`).
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `ThemeTokens` - Active design tokens providing 100% theme-tokenized series colors.
///
/// # Returns
///
/// - `EuvChartOption` - Declarative ECharts option ready for [`EuvEChart`].
#[must_use]
pub fn build_token_line_chart_option(
    snap: &AnalyticsDashboardSnapshot,
    tokens: ThemeTokens,
) -> EuvChartOption {
    let pal: ThemePalette = tokens.get_palette();
    let series_buckets: &[AnalyticsTimeBucket] = snap.get_series().as_slice();
    let labels: Vec<String> = series_buckets
        .iter()
        .map(|bucket: &AnalyticsTimeBucket| bucket.get_label().clone())
        .collect();
    let totals: Vec<f32> = series_buckets
        .iter()
        .map(|bucket: &AnalyticsTimeBucket| bucket.get_total_tokens() as f32)
        .collect();
    let prompts: Vec<f32> = series_buckets
        .iter()
        .map(|bucket: &AnalyticsTimeBucket| bucket.get_prompt_tokens() as f32)
        .collect();
    let completions: Vec<f32> = series_buckets
        .iter()
        .map(|bucket: &AnalyticsTimeBucket| bucket.get_completion_tokens() as f32)
        .collect();
    let total_line: EuvChartLineSeries = EuvChartLineSeries::from_values(totals)
        .smooth(true)
        .area(0.14);
    let prompt_line: EuvChartLineSeries = EuvChartLineSeries::from_values(prompts).smooth(true);
    let completion_line: EuvChartLineSeries =
        EuvChartLineSeries::from_values(completions).smooth(true);
    EuvChartOption::default()
        .legend(EuvChartLegend::default())
        .tooltip(EuvChartTooltip::new(
            EuvChartTooltipTrigger::Axis,
            EuvChartAxisPointerType::Line,
        ))
        .color_palette(vec![
            pal.get_primary(),
            pal.get_success(),
            pal.get_warning(),
        ])
        .x_axis(EuvChartAxis::category(labels))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            ANALYTICS_SERIES_TOTAL,
            EuvChartSeriesData::Line(total_line),
        ))
        .add_series(EuvChartSeries::new(
            ANALYTICS_SERIES_PROMPT,
            EuvChartSeriesData::Line(prompt_line),
        ))
        .add_series(EuvChartSeries::new(
            ANALYTICS_SERIES_COMPLETION,
            EuvChartSeriesData::Line(completion_line),
        ))
}

/// Mounts the 4-card KPI strip (`Total Tokens`, `Sessions & Turns`, `Tools & Latency`, `Top Model`) using [`EuvStatGrid`].
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted stat grid node handle.
fn mount_analytics_kpi_grid(snap: &AnalyticsDashboardSnapshot, tokens: ThemeTokens) -> NodeId {
    let tok_val: String = format_analytics_tokens(snap.get_total_tokens());
    let tok_cap: String = format!(
        "↑{} · ↓{}",
        format_analytics_tokens(snap.get_total_prompt_tokens()),
        format_analytics_tokens(snap.get_total_completion_tokens())
    );
    let turns_val: String = format!("{} turns", snap.get_total_turns());
    let turns_cap: String = format!("{} local threads", snap.get_active_threads());
    let tools_val: String = format!("{} tools", snap.get_total_tool_calls());
    let tools_cap: String = format!(
        "Avg {}",
        format_analytics_latency(snap.get_avg_latency_ms())
    );
    let model_val: String = if snap.get_top_model().is_empty() {
        ANALYTICS_NONE_YET.to_string()
    } else {
        snap.get_top_model().clone()
    };
    let model_cap: String = format!("{:.0}% success", snap.get_success_rate_pct());
    let card_tokens: NodeId = EuvStatCard::new(
        ANALYTICS_KPI_TOKENS_LABEL.to_string(),
        tok_val,
        tok_cap,
        tokens,
    )
    .mount();
    let card_turns: NodeId = EuvStatCard::new(
        ANALYTICS_KPI_TURNS_LABEL.to_string(),
        turns_val,
        turns_cap,
        tokens,
    )
    .mount();
    let card_tools: NodeId = EuvStatCard::new(
        ANALYTICS_KPI_TOOLS_LABEL.to_string(),
        tools_val,
        tools_cap,
        tokens,
    )
    .mount();
    let card_model: NodeId = EuvStatCard::new(
        ANALYTICS_KPI_MODEL_LABEL.to_string(),
        model_val,
        model_cap,
        tokens,
    )
    .mount();
    let grid: NodeId = EuvStatGrid::new()
        .card(card_tokens)
        .card(card_turns)
        .card(card_tools)
        .card(card_model)
        .mount();
    let wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    view! {
        column {
            style: wrap_style
            { grid }
        }
    }
}

/// Mounts the Token Consumption Trend card powered by native GPU [`EuvEChart`].
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted line-chart card handle.
fn mount_token_trend_card(snap: &AnalyticsDashboardSnapshot, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let option: EuvChartOption = build_token_line_chart_option(snap, tokens);
    let chart_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(228.0))
        FlexShrink(0.0)
    };
    let chart_node: NodeId = EuvEChart::new(option, tokens).style(chart_style).mount();
    let title_style: Style = style! {
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let gran_badge: NodeId = view! {
        EuvBadge {
            label: snap.get_granularity().label().to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let head_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(SPACE_MD))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        FlexShrink(0.0)
    };
    view! {
        column {
            style: card_style
            row {
                style: head_style
                text {
                    style: title_style
                    { ANALYTICS_SEC_TREND_TITLE }
                }
                { gran_badge }
            }
            { chart_node }
        }
    }
}

/// Mounts the 24h x 7d Token Activity Heatmap card rendered via GPU vector [`DisplayList`] tiles and theme-tokenized intensity ramps.
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot containing `heatmap_7x24`.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted activity heatmap card handle.
fn mount_activity_heatmap_card(snap: &AnalyticsDashboardSnapshot, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let intensities: Vec<f32> = snap
        .get_heatmap_7x24()
        .iter()
        .map(|cell: &AnalyticsHeatmapCell| cell.get_intensity())
        .collect();
    let paint_heatmap = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let cur_pal: ThemePalette = cur_tok.get_palette();
        let label_left: f32 = 36.0;
        let top_axis: f32 = 18.0;
        let grid_w: f32 = (bounds.get_width() - label_left).max(48.0);
        let grid_h: f32 = (bounds.get_height() - top_axis).max(42.0);
        let gap: f32 = 3.0;
        let cols_f: f32 = ANALYTICS_HEATMAP_HOURS as f32;
        let rows_f: f32 = ANALYTICS_HEATMAP_DAYS as f32;
        let cell_w: f32 = ((grid_w - gap * (cols_f - 1.0)) / cols_f).max(4.0);
        let cell_h: f32 = ((grid_h - gap * (rows_f - 1.0)) / rows_f).max(4.0);
        let tile_radius: CornerRadius = CornerRadius::all((cell_h * 0.24).clamp(2.0, 4.0));
        let mut tick_style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = tick_style
            .set_font_size(10.0)
            .set_color(cur_pal.get_muted_foreground());
        for (col_idx, caption) in ANALYTICS_HEATMAP_HOUR_TICKS.iter() {
            let x_pos: f32 = bounds.get_x() + label_left + (*col_idx as f32) * (cell_w + gap);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(x_pos, bounds.get_y(), 24.0, 14.0),
                text: (*caption).to_string(),
                style: tick_style,
            });
        }
        let muted_bg: Color = cur_pal.get_muted();
        let primary_fg: Color = cur_pal.get_primary();
        let border_col: Color = cur_pal.get_border();
        for (row_idx, day_name) in ANALYTICS_WEEKDAY_LABELS.iter().enumerate() {
            let y_pos: f32 = bounds.get_y() + top_axis + (row_idx as f32) * (cell_h + gap);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(
                    bounds.get_x(),
                    y_pos + (cell_h - 12.0).max(0.0) * 0.5,
                    32.0,
                    14.0,
                ),
                text: (*day_name).to_string(),
                style: tick_style,
            });
            for col_idx in 0..ANALYTICS_HEATMAP_HOURS {
                let flat_idx: usize = row_idx * ANALYTICS_HEATMAP_HOURS + col_idx;
                let intensity: f32 = intensities.get(flat_idx).copied().unwrap_or(0.0);
                let fill: Color = if intensity <= 0.001 {
                    muted_bg
                } else {
                    let quantized: f32 = 0.22 + intensity.clamp(0.0, 1.0) * 0.78;
                    muted_bg.lerp(primary_fg, quantized)
                };
                let x_pos: f32 = bounds.get_x() + label_left + (col_idx as f32) * (cell_w + gap);
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(x_pos, y_pos, cell_w, cell_h),
                    color: fill,
                    radius: tile_radius,
                    border: Border::new(0.5, border_col.with_alpha(90)),
                });
            }
        }
    };
    let canvas_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(148.0))
        FlexShrink(0.0)
    };
    let legend_lbl_style: Style = style! {
        FontSize(10.5)
        TextColor(pal.get_muted_foreground())
    };
    let mut swatch_nodes: Vec<NodeId> = Vec::with_capacity(ANALYTICS_HEATMAP_LEGEND_STEPS.len());
    for step in ANALYTICS_HEATMAP_LEGEND_STEPS.iter().copied() {
        let swatch_color: Color = if step <= 0.001 {
            pal.get_muted()
        } else {
            pal.get_muted().lerp(pal.get_primary(), 0.22 + step * 0.78)
        };
        let swatch_style: Style = style! {
            Width(Length::Px(10.0))
            Height(Length::Px(10.0))
            Background(swatch_color)
            Border::new(0.5, pal.get_border())
            Radius(2.5)
            FlexShrink(0.0)
        };
        swatch_nodes.push(view! {
            view {
                style: swatch_style
            }
        });
    }
    let legend_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(4.0)
        FlexShrink(0.0)
    };
    let legend_row: NodeId = view! {
        row {
            style: legend_row_style
            text {
                style: legend_lbl_style
                { ANALYTICS_HEATMAP_LESS }
            }
        }
    };
    let more_text: NodeId = view! {
        text {
            style: legend_lbl_style
            { ANALYTICS_HEATMAP_MORE }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for swatch in swatch_nodes.into_iter() {
                tree.append_child(legend_row, swatch);
            }
            tree.append_child(legend_row, more_text);
        },
        (),
    );
    let title_style: Style = style! {
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let head_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(SPACE_MD))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        FlexShrink(0.0)
    };
    view! {
        column {
            style: card_style
            row {
                style: head_style
                text {
                    style: title_style
                    { ANALYTICS_SEC_HEATMAP_TITLE }
                }
                { legend_row }
            }
            canvas {
                style: canvas_style
                role: A11yRole::Image
                a11y_label: ANALYTICS_A11Y_HEATMAP.to_string()
                painter: paint_heatmap
            }
        }
    }
}

/// Mounts the Model Distribution proportional horizontal bar chart and breakdown table card.
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted model distribution card handle.
fn mount_model_distribution_card(snap: &AnalyticsDashboardSnapshot, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let title_style: Style = style! {
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let hdr_txt_style: Style = style! {
        FontSize(11.0)
        FontWeight::Medium
        TextColor(pal.get_muted_foreground())
    };
    let empty_style: Style = style! {
        FontSize(12.5)
        TextColor(pal.get_muted_foreground())
        TextOverflow::Wrap
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(SPACE_MD))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        FlexShrink(0.0)
    };
    let models: &[AnalyticsModelBreakdown] = snap.get_models().as_slice();
    if models.is_empty() {
        return view! {
            column {
                style: card_style
                text {
                    style: title_style
                    { ANALYTICS_SEC_MODELS_TITLE }
                }
                text {
                    style: empty_style
                    { ANALYTICS_MODELS_EMPTY }
                }
            }
        };
    }
    let hdr_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(0.0, 0.0, 2.0, 0.0))
    };
    let mut rows: Vec<NodeId> = Vec::with_capacity(models.len());
    for model in models.iter() {
        let share_pct: f32 = model.get_share_pct().clamp(0.0, 100.0);
        let bar_pct: f32 = share_pct.max(2.0);
        let name_style: Style = style! {
            FontSize(12.5)
            FontWeight::SemiBold
            TextColor(pal.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let meta_style: Style = style! {
            FontFamily::Monospace
            FontSize(11.5)
            TextColor(pal.get_muted_foreground())
            FlexShrink(0.0)
        };
        let track_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(6.0))
            Background(pal.get_muted())
            Radius(RADIUS_PILL)
            Overflow::Hidden
            FlexShrink(0.0)
        };
        let fill_style: Style = style! {
            Width(Length::Percent(bar_pct))
            Height(Length::Percent(100.0))
            Background(pal.get_primary())
            Radius(RADIUS_PILL)
        };
        let top_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(SPACE_SM)
        };
        let sub_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(SPACE_SM)
        };
        let item_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(4.0)
            Padding(Edges::new(6.0, 0.0, 6.0, 0.0))
            FlexShrink(0.0)
        };
        let model_title: String =
            format!("{} · {}", model.get_model_id(), model.get_provider_name());
        let share_label: String = format!(
            "{} ({:.1}%)",
            format_analytics_tokens(model.get_total_tokens()),
            share_pct
        );
        let tok_split: String = format!(
            "↑{} ↓{}",
            format_analytics_tokens(model.get_prompt_tokens()),
            format_analytics_tokens(model.get_completion_tokens())
        );
        let metrics_label: String = format!(
            "{}t · {} · {:.0}%",
            model.get_turn_count(),
            format_analytics_latency(model.get_avg_latency_ms()),
            model.get_success_rate_pct()
        );
        rows.push(view! {
            column {
                style: item_style
                row {
                    style: top_row_style
                    text {
                        style: name_style
                        { model_title }
                    }
                    text {
                        style: meta_style
                        { share_label }
                    }
                }
                view {
                    style: track_style
                    view {
                        style: fill_style
                    }
                }
                row {
                    style: sub_row_style
                    text {
                        style: meta_style
                        { tok_split }
                    }
                    text {
                        style: meta_style
                        { metrics_label }
                    }
                }
            }
        });
    }
    let card: NodeId = view! {
        column {
            style: card_style
            text {
                style: title_style
                { ANALYTICS_SEC_MODELS_TITLE }
            }
            row {
                style: hdr_row_style
                text {
                    style: hdr_txt_style
                    { ANALYTICS_HDR_MODEL }
                }
                text {
                    style: hdr_txt_style
                    { ANALYTICS_HDR_SHARE }
                }
                text {
                    style: hdr_txt_style
                    { ANALYTICS_HDR_METRICS }
                }
            }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for row_node in rows.into_iter() {
                tree.append_child(card, row_node);
            }
        },
        (),
    );
    card
}

/// Mounts the clickable Local Sessions breakdown card listing threads ordered by token usage.
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `Rc<dyn Fn(&str)>` - Callback invoked with the clicked `thread_id`.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted local sessions card handle.
fn mount_sessions_breakdown_card(
    snap: &AnalyticsDashboardSnapshot,
    on_select_thread: Rc<dyn Fn(&str)>,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let title_style: Style = style! {
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let empty_style: Style = style! {
        FontSize(12.5)
        TextColor(pal.get_muted_foreground())
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(Edges::all(SPACE_MD))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        FlexShrink(0.0)
    };
    let threads: &[AnalyticsThreadBreakdown] = snap.get_threads().as_slice();
    if threads.is_empty() {
        return view! {
            column {
                style: card_style
                text {
                    style: title_style
                    { ANALYTICS_SEC_SESSIONS_TITLE }
                }
                text {
                    style: empty_style
                    { ANALYTICS_SESSIONS_EMPTY }
                }
            }
        };
    }
    let row_radius: f32 = geo.get_radius_sm();
    let mut row_nodes: Vec<NodeId> = Vec::with_capacity(threads.len());
    let ctx: Context = current_context();
    for thread in threads.iter().take(20) {
        let th_id: String = thread.get_thread_id().clone();
        let cb: Rc<dyn Fn(&str)> = Rc::clone(&on_select_thread);
        let on_click = move |_: &UiEvent| {
            cb(th_id.as_str());
        };
        let th_title_style: Style = style! {
            FontSize(12.5)
            FontWeight::Medium
            TextColor(pal.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let model_pill_style: Style = style! {
            Width(Length::FitContent)
            FontSize(10.5)
            FontWeight::Medium
            TextColor(pal.get_muted_foreground())
            Background(pal.get_muted())
            Radius(RADIUS_PILL)
            Padding(Edges::new(2.0, 8.0, 2.0, 8.0))
            FlexShrink(0.0)
        };
        let stat_style: Style = style! {
            FontFamily::Monospace
            FontSize(11.5)
            TextColor(pal.get_muted_foreground())
            FlexShrink(0.0)
        };
        let row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            Gap(SPACE_SM)
            Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
            Radius(row_radius)
            FlexShrink(0.0)
            CursorIcon::Pointer
        };
        let title_str: String = thread.get_thread_title().clone();
        let model_str: String = thread.get_primary_model().clone();
        let stat_str: String = format!(
            "{} · {}t · {}",
            format_analytics_tokens(thread.get_total_tokens()),
            thread.get_turn_count(),
            thread.get_last_active_at()
        );
        let row_node: NodeId = view! {
            row {
                style: row_style
                role: A11yRole::Button
                a11y_label: title_str.clone()
                on_click: on_click
                text {
                    style: th_title_style
                    { title_str }
                }
                text {
                    style: model_pill_style
                    { model_str }
                }
                text {
                    style: stat_style
                    { stat_str }
                }
            }
        };
        let hover_paint: PaintStyle = style! {
            Background(pal.get_accent())
            Radius(row_radius)
        }
        .get_paint();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(row_node) {
                    let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                }
            },
            (),
        );
        row_nodes.push(row_node);
    }
    let card: NodeId = view! {
        column {
            style: card_style
            text {
                style: title_style
                { ANALYTICS_SEC_SESSIONS_TITLE }
            }
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for node in row_nodes.into_iter() {
                tree.append_child(card, node);
            }
        },
        (),
    );
    card
}

/// Mounts a model filter pill chip with consistent rounded hover styling (`Radius(RADIUS_PILL)`).
///
/// # Arguments
///
/// - `&str` - Visible pill caption.
/// - `bool` - `true` when this filter chip is active.
/// - `ThemeTokens` - Active design tokens.
/// - `ClickFn` - Click event callback.
///
/// # Returns
///
/// - `NodeId` - Mounted filter pill node handle.
fn mount_analytics_filter_pill<ClickFn>(
    label: &str,
    is_active: bool,
    tokens: ThemeTokens,
    on_click_fn: ClickFn,
) -> NodeId
where
    ClickFn: Fn(&UiEvent) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let bg_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_card()
    };
    let fg_color: Color = if is_active {
        pal.get_primary_foreground()
    } else {
        pal.get_foreground()
    };
    let border_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_border()
    };
    let hover_bg: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_accent()
    };
    let lbl_style: Style = style! {
        FontSize(11.5)
        FontWeight::Medium
        TextColor(fg_color)
        FlexShrink(0.0)
    };
    let pill_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(26.0))
        FlexDirection::Row
        AlignItems::Center
        Padding(Edges::new(0.0, 10.0, 0.0, 10.0))
        Background(bg_color)
        Border::new(geo.get_border_width(), border_color)
        Radius(RADIUS_PILL)
        FlexShrink(0.0)
        CursorIcon::Pointer
    };
    let owned: String = label.to_string();
    let pill_node: NodeId = view! {
        row {
            style: pill_style
            role: A11yRole::Button
            a11y_label: owned.clone()
            on_click: on_click_fn
            text {
                style: lbl_style
                { owned }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_color)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(pill_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    pill_node
}

/// Mounts the complete reactive Local Session Analytics multi-chart dashboard view (`Min/Hour/Day/Month/Year`, KPI grid, GPU Line Chart, 7x24 Activity Heatmap, Model Distribution, and Local Sessions).
///
/// # Arguments
///
/// - `Signal<AnalyticsDashboardSnapshot>` - Reactive aggregated snapshot signal.
/// - `Signal<AnalyticsGranularity>` - Reactive time-series granularity signal.
/// - `Signal<Option<String>>` - Reactive active model filter (`None` = All Models).
/// - `Signal<Vec<String>>` - Reactive list of selectable model identifiers.
/// - `SelectThreadFn` - Callback invoked when clicking a local session row.
/// - `RefreshFn` - Callback invoked when clicking the header Refresh icon button.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable analytics dashboard root handle.
#[must_use]
pub fn mount_analytics_dashboard_view<SelectThreadFn, RefreshFn>(
    snapshot_sig: Signal<AnalyticsDashboardSnapshot>,
    gran_sig: Signal<AnalyticsGranularity>,
    model_filter_sig: Signal<Option<String>>,
    available_models_sig: Signal<Vec<String>>,
    on_select_thread: SelectThreadFn,
    on_refresh: RefreshFn,
    tokens: ThemeTokens,
) -> NodeId
where
    SelectThreadFn: Fn(&str) + 'static,
    RefreshFn: Fn() + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let gran_idx: Signal<usize> = Signal::new(gran_sig.get_untracked().to_index());
    let prev_gran_idx: Rc<Cell<usize>> = Rc::new(Cell::new(gran_idx.get_untracked()));
    let prev_gran_sync: Rc<Cell<usize>> = Rc::clone(&prev_gran_idx);
    let gran_options: Vec<String> = AnalyticsGranularity::all()
        .iter()
        .map(|g: &AnalyticsGranularity| g.label().to_string())
        .collect();
    let gran_seg: NodeId = view! {
        EuvSegmented {
            options: gran_options
            selected: gran_idx
            tokens: tokens
        }
    };
    let gran_wrap_style: Style = style! {
        MaxWidth(Length::Px(310.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let refresh_cb: Rc<dyn Fn()> = Rc::new(on_refresh);
    let refresh_click_cb: Rc<dyn Fn()> = Rc::clone(&refresh_cb);
    let refresh_icon_fg: Color = pal.get_muted_foreground();
    let refresh_icon_style: Style = style! {
        Width(Length::Px(15.0))
        Height(Length::Px(15.0))
        PointerEvents::None
    };
    let paint_refresh = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(refresh_icon_fg, tokens, cur_tok);
        draw_euv_icon(EuvIconName::Refresh, bounds, dl, fg);
    };
    let btn_radius: f32 = geo.get_radius_md();
    let refresh_btn_style: Style = style! {
        Width(Length::Px(30.0))
        Height(Length::Px(30.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Background(COLOR_TRANSPARENT)
        Radius(btn_radius)
        FlexShrink(0.0)
        CursorIcon::Pointer
    };
    let refresh_btn: NodeId = view! {
        row {
            style: refresh_btn_style
            role: A11yRole::Button
            a11y_label: ANALYTICS_A11Y_REFRESH.to_string()
            on_click: move |_: &UiEvent| {
                refresh_click_cb();
            }
            canvas {
                style: refresh_icon_style
                painter: paint_refresh
            }
        }
    };
    let refresh_hover: PaintStyle = style! {
        Background(pal.get_accent())
        Radius(btn_radius)
    }
    .get_paint();
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(refresh_btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(refresh_hover));
            }
        },
        (),
    );
    let title_style: Style = style! {
        FontSize(16.0)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        FlexShrink(0.0)
    };
    let hdr_controls_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let header_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        FlexWrap::Wrap
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let build_model_filters = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active_filter: Option<String> = model_filter_sig.get();
        let models: Vec<String> = available_models_sig.get();
        let mut pills: Vec<NodeId> = Vec::with_capacity(models.len() + 1);
        let all_active: bool = active_filter.is_none();
        pills.push(mount_analytics_filter_pill(
            ANALYTICS_FILTER_ALL_LABEL,
            all_active,
            cur_tok,
            move |_: &UiEvent| {
                let _: bool = model_filter_sig.set_if_changed(None);
            },
        ));
        for model_id in models.into_iter().take(6) {
            let is_selected: bool = active_filter
                .as_ref()
                .is_some_and(|cur: &String| cur.eq_ignore_ascii_case(&model_id));
            let target_model: String = model_id.clone();
            pills.push(mount_analytics_filter_pill(
                &model_id,
                is_selected,
                cur_tok,
                move |_: &UiEvent| {
                    let _: bool = model_filter_sig.set_if_changed(Some(target_model.clone()));
                },
            ));
        }
        pills
    };
    let filter_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        FlexWrap::Wrap
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let select_thread_cb: Rc<dyn Fn(&str)> = Rc::new(on_select_thread);
    let build_body = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let snap: AnalyticsDashboardSnapshot = snapshot_sig.get();
        let kpi_node: NodeId = mount_analytics_kpi_grid(&snap, cur_tok);
        let trend_node: NodeId = mount_token_trend_card(&snap, cur_tok);
        let heatmap_node: NodeId = mount_activity_heatmap_card(&snap, cur_tok);
        let models_node: NodeId = mount_model_distribution_card(&snap, cur_tok);
        let sessions_node: NodeId =
            mount_sessions_breakdown_card(&snap, Rc::clone(&select_thread_cb), cur_tok);
        vec![
            kpi_node,
            trend_node,
            heatmap_node,
            models_node,
            sessions_node,
        ]
    };
    let body_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_MD)
        FlexShrink(0.0)
    };
    let compute_inner_pad = |safe: SafeAreaInsets| -> Edges {
        Edges::new(
            12.0,
            SPACE_MD + safe.get_right().max(0.0),
            SPACE_LG + safe.get_bottom().max(0.0),
            SPACE_MD + safe.get_left().max(0.0),
        )
    };
    let inner_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(1040.0))
        AlignSelf::Center
        FlexDirection::Column
        Gap(SPACE_MD)
        Padding(compute_inner_pad(init_safe))
        FlexShrink(0.0)
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Overflow::Scroll
        Background(pal.get_background())
    };
    let mut inner_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: inner_node
                style: inner_style
                row {
                    style: header_row_style
                    text {
                        style: title_style
                        { ANALYTICS_PAGE_TITLE }
                    }
                    row {
                        style: hdr_controls_style
                        column {
                            style: gran_wrap_style
                            { gran_seg }
                        }
                        { refresh_btn }
                    }
                }
                row {
                    style: filter_row_style
                    bind_children: build_model_filters
                }
                column {
                    style: body_host_style
                    bind_children: build_body
                }
            }
        }
    };
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next_gran: AnalyticsGranularity = gran_sig.get();
            let next_idx: usize = next_gran.to_index();
            prev_gran_sync.set(next_idx);
            let _: bool = gran_idx.set_if_changed(next_idx);
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = gran_idx.get();
            if prev_gran_idx.replace(idx) == idx {
                return;
            }
            let _: bool = gran_sig.set_if_changed(AnalyticsGranularity::from_index(idx));
        });
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = compute_inner_pad(safe);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(inner_node) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(inner_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, scope);
        },
        (),
    );
    root
}
