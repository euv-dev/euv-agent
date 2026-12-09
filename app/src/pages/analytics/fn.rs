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
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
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
    let cached: Vec<f32> = series_buckets
        .iter()
        .map(|bucket: &AnalyticsTimeBucket| bucket.get_cache_read_tokens() as f32)
        .collect();
    let total_line: EuvChartLineSeries = EuvChartLineSeries::from_values(totals)
        .smooth(true)
        .area(0.14);
    let prompt_line: EuvChartLineSeries = EuvChartLineSeries::from_values(prompts).smooth(true);
    let completion_line: EuvChartLineSeries =
        EuvChartLineSeries::from_values(completions).smooth(true);
    let cached_line: EuvChartLineSeries = EuvChartLineSeries::from_values(cached)
        .smooth(true)
        .area(0.10);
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
            pal.get_primary().lerp(pal.get_success(), 0.5),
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
        .add_series(EuvChartSeries::new(
            ANALYTICS_SERIES_CACHED,
            EuvChartSeriesData::Line(cached_line),
        ))
}

/// Mounts one compact theme-tokenized Analytics KPI card with ellipsized value and caption that never overflows narrow `360px` viewports.
///
/// # Arguments
///
/// - `&str` - Micro KPI heading label.
/// - `String` - Primary formatted KPI metric value.
/// - `String` - Secondary concise caption text.
/// - `bool` - `true` on compact mobile viewports for tighter internal padding.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted KPI card handle.
#[must_use]
fn mount_analytics_kpi_card(
    label: &str,
    value: String,
    caption: String,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let pad: f32 = if is_compact { 10.0 } else { 14.0 };
    let val_size: f32 = if is_compact { 16.0 } else { 19.0 };
    let lbl_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(11.0)
        FontWeight::Medium
        TextColor(pal.get_muted_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let val_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(val_size)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let cap_style: Style = style! {
        Width(Length::Percent(100.0))
        FontFamily::Monospace
        FontSize(10.5)
        TextColor(pal.get_muted_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
        Gap(3.0)
        Padding(Edges::all(pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_md())
        geo.get_shadow_sm()
        Overflow::Hidden
    };
    let label_owned: String = label.to_string();
    view! {
        column {
            style: card_style
            text {
                style: lbl_style
                { label_owned }
            }
            text {
                style: val_style
                { value }
            }
            text {
                style: cap_style
                { caption }
            }
        }
    }
}

/// Mounts the responsive 4-card KPI strip (`2x2` on Mobile/Tablet, `4x1` on Desktop) with zero orphan cards and zero mobile overflow.
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `f32` - Active logical viewport width in pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive KPI grid node handle.
fn mount_analytics_kpi_grid(
    snap: &AnalyticsDashboardSnapshot,
    vp_width: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let locale: AppLocale = current_ui_locale();
    let is_compact: bool = vp_width < ANALYTICS_COMPACT_BP_PX;
    let cols: u16 = if vp_width >= ANALYTICS_WIDE_KPI_BP_PX {
        5
    } else if vp_width >= ANALYTICS_MID_KPI_BP_PX {
        3
    } else {
        2
    };
    let tok_val: String = format_analytics_tokens(snap.get_total_tokens());
    let tok_cap: String = format!(
        "↑{} · ↓{}",
        format_analytics_tokens(snap.get_total_prompt_tokens()),
        format_analytics_tokens(snap.get_total_completion_tokens())
    );
    let cache_val: String = format!("{:.1}%", snap.get_cache_hit_rate_pct());
    let cached_prefix: &str = t(locale, I18N_KEY_ANALYTICS_CACHE_CACHED_PREFIX);
    let input_suffix: &str = t(locale, I18N_KEY_ANALYTICS_CACHE_INPUT_SUFFIX);
    let write_suffix: &str = t(locale, I18N_KEY_ANALYTICS_CACHE_WRITE_SUFFIX);
    let cache_cap: String = if snap.get_total_cache_creation_tokens() > 0 {
        format!(
            "{cached_prefix}: {} / {} {input_suffix} · +{} {write_suffix}",
            format_analytics_tokens(snap.get_total_cache_read_tokens()),
            format_analytics_tokens(snap.get_total_prompt_tokens()),
            format_analytics_tokens(snap.get_total_cache_creation_tokens())
        )
    } else {
        format!(
            "{cached_prefix}: {} / {} {input_suffix}",
            format_analytics_tokens(snap.get_total_cache_read_tokens()),
            format_analytics_tokens(snap.get_total_prompt_tokens())
        )
    };
    let turns_val: String = format!("{} turns", snap.get_total_turns());
    let turns_cap: String = format!("{} threads", snap.get_active_threads());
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
    let model_cap: String = format!("{:.0}% ok", snap.get_success_rate_pct());
    let card_tokens: NodeId = mount_analytics_kpi_card(
        t(locale, I18N_KEY_ANALYTICS_KPI_TOKENS),
        tok_val,
        tok_cap,
        is_compact,
        tokens,
    );
    let card_cache: NodeId = mount_analytics_kpi_card(
        t(locale, I18N_KEY_ANALYTICS_KPI_CACHE),
        cache_val,
        cache_cap,
        is_compact,
        tokens,
    );
    let card_turns: NodeId = mount_analytics_kpi_card(
        t(locale, I18N_KEY_ANALYTICS_KPI_TURNS),
        turns_val,
        turns_cap,
        is_compact,
        tokens,
    );
    let card_tools: NodeId = mount_analytics_kpi_card(
        t(locale, I18N_KEY_ANALYTICS_KPI_TOOLS),
        tools_val,
        tools_cap,
        is_compact,
        tokens,
    );
    let card_model: NodeId = mount_analytics_kpi_card(
        t(locale, I18N_KEY_ANALYTICS_KPI_MODEL),
        model_val,
        model_cap,
        is_compact,
        tokens,
    );
    let grid_style: Style = style! {
        GridColumns(cols)
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        grid {
            style: grid_style
            { card_tokens }
            { card_cache }
            { card_turns }
            { card_tools }
            { card_model }
        }
    }
}

/// Mounts the Token Consumption Trend card powered by native GPU [`EuvEChart`].
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted line-chart card handle.
fn mount_token_trend_card(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let option: EuvChartOption = build_token_line_chart_option(snap, tokens);
    let chart_h: f32 = if is_compact { 192.0 } else { 228.0 };
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let chart_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(chart_h))
        FlexShrink(0.0)
    };
    let chart_node: NodeId = view! {
        EuvEChart {
            option: option
            tokens: tokens
            style: chart_style
        }
    };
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
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_lg())
        geo.get_shadow_sm()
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
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted activity heatmap card handle.
fn mount_activity_heatmap_card(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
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
        let narrow: bool = bounds.get_width() < 360.0;
        let label_left: f32 = if narrow { 28.0 } else { 34.0 };
        let top_axis: f32 = 16.0;
        let gap: f32 = if narrow { 1.5 } else { 3.0 };
        let grid_w: f32 = (bounds.get_width() - label_left).max(48.0);
        let grid_h: f32 = (bounds.get_height() - top_axis).max(42.0);
        let cols_f: f32 = ANALYTICS_HEATMAP_HOURS as f32;
        let rows_f: f32 = ANALYTICS_HEATMAP_DAYS as f32;
        let cell_w: f32 = ((grid_w - gap * (cols_f - 1.0)) / cols_f).max(2.5);
        let cell_h: f32 = ((grid_h - gap * (rows_f - 1.0)) / rows_f).max(4.0);
        let tile_radius: CornerRadius = CornerRadius::all((cell_h * 0.22).clamp(1.5, 4.0));
        let mut tick_style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = tick_style
            .set_font_size(if narrow { 9.0 } else { 10.0 })
            .set_color(cur_pal.get_muted_foreground());
        let max_tick_x: f32 =
            (bounds.get_x() + bounds.get_width() - 16.0).max(bounds.get_x() + label_left);
        for (col_idx, caption) in ANALYTICS_HEATMAP_HOUR_TICKS.iter() {
            let raw_x: f32 = bounds.get_x() + label_left + (*col_idx as f32) * (cell_w + gap);
            let x_pos: f32 = raw_x.min(max_tick_x);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(x_pos, bounds.get_y(), 16.0, 14.0),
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
                    (label_left - 2.0).max(22.0),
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
    let canvas_h: f32 = if is_compact { 132.0 } else { 148.0 };
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let canvas_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(canvas_h))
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
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_lg())
        geo.get_shadow_sm()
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
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted model distribution card handle.
fn mount_model_distribution_card(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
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
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_lg())
        geo.get_shadow_sm()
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
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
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
            FontSize(11.0)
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
            FlexWrap::Wrap
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(SPACE_XS)
        };
        let sub_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(SPACE_XS)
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
        let cache_lbl_prefix: &str = t(current_ui_locale(), I18N_KEY_ANALYTICS_MODEL_CACHE_BADGE);
        let cache_badge_label: String = format!(
            "{cache_lbl_prefix} {:.1}% · {}",
            model.get_cache_hit_rate_pct(),
            format_analytics_tokens(model.get_cache_read_tokens())
        );
        let cache_badge: NodeId = view! {
            EuvBadge {
                label: cache_badge_label
                tone: if model.get_cache_read_tokens() > 0 {
                    EuvTone::Success
                } else {
                    EuvTone::Neutral
                }
                tokens: tokens
            }
        };
        let split_wrap_style: Style = style! {
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
            Gap(SPACE_XS)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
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
                    row {
                        style: split_wrap_style
                        text {
                            style: meta_style
                            { tok_split }
                        }
                        { cache_badge }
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

/// Mounts the clickable Local Sessions breakdown card listing threads ordered by token usage, adapting cleanly to 2-line rows on narrow phones.
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `Rc<dyn Fn(&str)>` - Callback invoked with the clicked `thread_id`.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted local sessions card handle.
fn mount_sessions_breakdown_card(
    snap: &AnalyticsDashboardSnapshot,
    on_select_thread: Rc<dyn Fn(&str)>,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let title_style: Style = style! {
        FontSize(13.5)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let empty_style: Style = style! {
        FontSize(12.5)
        TextColor(pal.get_muted_foreground())
        TextOverflow::Wrap
    };
    let card_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(Edges::all(card_pad))
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_lg())
        geo.get_shadow_sm()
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
            MaxWidth(Length::Px(160.0))
            FontSize(10.5)
            FontWeight::Medium
            TextColor(pal.get_muted_foreground())
            Background(pal.get_muted())
            Radius(RADIUS_PILL)
            Padding(Edges::new(2.0, 8.0, 2.0, 8.0))
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexShrink(1.0)
        };
        let stat_style: Style = style! {
            FontFamily::Monospace
            FontSize(11.0)
            TextColor(pal.get_muted_foreground())
            FlexShrink(0.0)
        };
        let title_str: String = thread.get_thread_title().clone();
        let model_str: String = thread.get_primary_model().clone();
        let tok_str: String = format_analytics_tokens(thread.get_total_tokens());
        let stat_str: String = format!(
            "{tok_str} · {}t · {}",
            thread.get_turn_count(),
            thread.get_last_active_at()
        );
        let row_node: NodeId = if is_compact {
            let sub_meta: String = format!(
                "{}t · {}",
                thread.get_turn_count(),
                thread.get_last_active_at()
            );
            let item_col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(4.0)
                Padding(Edges::new(6.0, SPACE_XS, 6.0, SPACE_XS))
                Radius(row_radius)
                FlexShrink(0.0)
                CursorIcon::Pointer
            };
            let line_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                JustifyContent::SpaceBetween
                Gap(SPACE_XS)
            };
            view! {
                column {
                    style: item_col_style
                    role: A11yRole::Button
                    a11y_label: title_str.clone()
                    on_click: on_click
                    row {
                        style: line_style
                        text {
                            style: th_title_style
                            { title_str }
                        }
                        text {
                            style: stat_style
                            { tok_str }
                        }
                    }
                    row {
                        style: line_style
                        text {
                            style: model_pill_style
                            { model_str }
                        }
                        text {
                            style: stat_style
                            { sub_meta }
                        }
                    }
                }
            }
        } else {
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
            view! {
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
                    let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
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
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let bg_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_card()
    };
    let fg_color: Color = if is_active {
        pal.readable_foreground_with(pal.get_primary_foreground(), bg_color)
    } else {
        pal.get_foreground()
    };
    let border_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_border()
    };
    let hover_bg: Color = if is_active {
        blend_over(pal.get_foreground().with_alpha(24), bg_color)
    } else {
        pal.get_muted()
    };
    let lbl_style: Style = style! {
        FontSize(12.0)
        FontWeight::Medium
        TextColor(fg_color)
        FlexShrink(0.0)
        PointerEvents::None
    };
    let pill_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(ANALYTICS_FILTER_PILL_HEIGHT_PX))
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
    view! {
        AnalyticsDashboardView {
            snapshot_sig: snapshot_sig
            gran_sig: gran_sig
            model_filter_sig: model_filter_sig
            available_models_sig: available_models_sig
            on_select_thread: on_select_thread
            on_refresh: on_refresh
            tokens: tokens
        }
    }
}

/// Renders the interactive analytics dashboard view backing [`AnalyticsDashboardView`].
///
/// # Arguments
///
/// - `Signal<AnalyticsDashboardSnapshot>` - Reactive analytics snapshot signal.
/// - `Signal<AnalyticsGranularity>` - Reactive granularity signal.
/// - `Signal<Option<String>>` - Reactive optional model filter signal.
/// - `Signal<Vec<String>>` - Reactive available models signal.
/// - `AnalyticsSelectThreadHandler` - Callback invoked when selecting a thread row.
/// - `AnalyticsRefreshHandler` - Callback invoked when refreshing analytics.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable analytics dashboard root handle.
#[must_use]
pub(crate) fn render_analytics_dashboard_view(
    snapshot_sig: Signal<AnalyticsDashboardSnapshot>,
    gran_sig: Signal<AnalyticsGranularity>,
    model_filter_sig: Signal<Option<String>>,
    available_models_sig: Signal<Vec<String>>,
    select_thread_cb: AnalyticsSelectThreadHandler,
    refresh_cb: AnalyticsRefreshHandler,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_vp: Size = vp_sig.get_untracked();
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
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        MaxWidth(Length::Px(300.0))
        FlexDirection::Column
    };
    let refresh_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        ANALYTICS_A11Y_REFRESH,
        SHELL_ICON_BTN_SIZE_PX,
        tokens,
        move |_: &UiEvent| {
            refresh_cb();
        },
    );
    let ctx: Context = current_context();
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
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        MaxWidth(Length::Px(340.0))
        JustifyContent::End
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
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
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
    let select_thread_cb: Rc<dyn Fn(&str)> = Rc::clone(&select_thread_cb);
    let build_body = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = use_live_tokens(tokens);
        let snap: AnalyticsDashboardSnapshot = snapshot_sig.get();
        let vp_w: f32 = vp_sig.get().get_width();
        let is_compact: bool = vp_w < ANALYTICS_COMPACT_BP_PX;
        let kpi_node: NodeId = mount_analytics_kpi_grid(&snap, vp_w, cur_tok);
        let trend_node: NodeId = mount_token_trend_card(&snap, is_compact, cur_tok);
        let heatmap_node: NodeId = mount_activity_heatmap_card(&snap, is_compact, cur_tok);
        let models_node: NodeId = mount_model_distribution_card(&snap, is_compact, cur_tok);
        let sessions_node: NodeId =
            mount_sessions_breakdown_card(&snap, Rc::clone(&select_thread_cb), is_compact, cur_tok);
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
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let compute_inner_pad = |safe: SafeAreaInsets, vp_w: f32| -> Edges {
        let side: f32 = if vp_w < ANALYTICS_COMPACT_BP_PX {
            SPACE_SM
        } else {
            SPACE_MD
        };
        Edges::new(
            12.0,
            side + safe.get_right().max(0.0),
            SPACE_LG + safe.get_bottom().max(0.0),
            side + safe.get_left().max(0.0),
        )
    };
    let inner_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(1040.0))
        AlignSelf::Center
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(compute_inner_pad(init_safe, init_vp.get_width()))
        FlexShrink(0.0)
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Overflow::Scroll
        Background(pal.get_background())
    };
    let analytics_loc: AppLocale = current_ui_locale();
    let analytics_title: &str = t(analytics_loc, I18N_KEY_ANALYTICS_TITLE);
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
                        { analytics_title }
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
            let vp_w: f32 = vp_sig.get().get_width();
            let next_pad: Edges = compute_inner_pad(safe, vp_w);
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
