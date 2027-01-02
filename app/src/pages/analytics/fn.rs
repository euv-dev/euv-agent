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
pub(crate) fn format_analytics_tokens(tokens: u64) -> String {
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
pub(crate) fn format_analytics_latency(ms: u64) -> String {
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
pub(crate) fn build_token_line_chart_option(
    snap: &AnalyticsDashboardSnapshot,
    tokens: ThemeTokens,
) -> EuvChartOption {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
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
    let mut peak_val: f32 = 0.0;
    for val in totals
        .iter()
        .chain(prompts.iter())
        .chain(completions.iter())
        .chain(cached.iter())
    {
        if val.is_finite() && *val > peak_val {
            peak_val = *val;
        }
    }
    let y_max: f32 = if peak_val <= 0.0 {
        10.0
    } else {
        (peak_val * 1.12).ceil()
    };
    let total_line: EuvChartLineSeries = EuvChartLineSeries::from_values(totals)
        .smooth(false)
        .area(0.14);
    let prompt_line: EuvChartLineSeries = EuvChartLineSeries::from_values(prompts).smooth(false);
    let completion_line: EuvChartLineSeries =
        EuvChartLineSeries::from_values(completions).smooth(false);
    let cached_line: EuvChartLineSeries = EuvChartLineSeries::from_values(cached)
        .smooth(false)
        .area(0.10);
    let loc: AppLocale = current_ui_locale();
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
        .y_axis(EuvChartAxis::default().min(0.0).max(y_max))
        .add_series(EuvChartSeries::new(
            t(loc, I18N_KEY_ANALYTICS_SERIES_TOTAL),
            EuvChartSeriesData::Line(total_line),
        ))
        .add_series(EuvChartSeries::new(
            t(loc, I18N_KEY_ANALYTICS_SERIES_PROMPT),
            EuvChartSeriesData::Line(prompt_line),
        ))
        .add_series(EuvChartSeries::new(
            t(loc, I18N_KEY_ANALYTICS_SERIES_COMPLETION),
            EuvChartSeriesData::Line(completion_line),
        ))
        .add_series(EuvChartSeries::new(
            t(loc, I18N_KEY_ANALYTICS_SERIES_CACHED),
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
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let pad: f32 = if is_compact { 10.0 } else { 14.0 };
    let val_size: f32 = if is_compact { 16.0 } else { 19.0 };
    let lbl_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let val_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(val_size))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let cap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(3.0))
        Space::Padding(Edges::all(pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Layout::Overflow(Overflow::Hidden)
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
/// - `bool` - `true` on compact mobile viewports.
/// - `u16` - Quantized KPI grid column count (`2`, `3`, or `5`).
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive KPI grid node handle.
fn mount_analytics_kpi_grid(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    cols: u16,
    tokens: ThemeTokens,
) -> NodeId {
    let locale: AppLocale = current_ui_locale();
    let tok_val: String = format_analytics_tokens(snap.get_total_tokens());
    let tok_cap: String = format!(
        "↑{} · ↓{}",
        format_analytics_tokens(snap.get_total_prompt_tokens()),
        format_analytics_tokens(snap.get_total_completion_tokens())
    );
    let cache_val: String = if snap.get_total_prompt_tokens() > 0 {
        format!("{:.1}%", snap.get_cache_hit_rate_pct())
    } else {
        ANALYTICS_DASH_EMPTY.to_string()
    };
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
    let turns_count_str: String = snap.get_total_turns().to_string();
    let turns_val: String = t_replace(
        locale,
        I18N_KEY_ANALYTICS_TURNS_COUNT,
        &[(I18N_PH_COUNT, turns_count_str.as_str())],
    );
    let threads_count_str: String = snap.get_active_threads().to_string();
    let turns_cap: String = t_replace(
        locale,
        I18N_KEY_ANALYTICS_THREADS_COUNT,
        &[(I18N_PH_COUNT, threads_count_str.as_str())],
    );
    let tools_count_str: String = snap.get_total_tool_calls().to_string();
    let tools_val: String = t_replace(
        locale,
        I18N_KEY_ANALYTICS_TOOLS_COUNT,
        &[(I18N_PH_COUNT, tools_count_str.as_str())],
    );
    let tools_cap: String = if snap.get_total_turns() == 0 {
        ANALYTICS_DASH_EMPTY.to_string()
    } else {
        let avg_latency: String = format_analytics_latency(snap.get_avg_latency_ms());
        t_replace(
            locale,
            I18N_KEY_ANALYTICS_AVG_VALUE,
            &[(I18N_PH_VALUE, avg_latency.as_str())],
        )
    };
    let model_val: String = if snap.get_top_model().is_empty() {
        t(locale, I18N_KEY_ANALYTICS_NONE_YET).to_string()
    } else {
        snap.get_top_model().clone()
    };
    let model_cap: String = if snap.get_total_turns() == 0 {
        ANALYTICS_DASH_EMPTY.to_string()
    } else {
        let pct_str: String = format!("{:.0}", snap.get_success_rate_pct());
        t_replace(
            locale,
            I18N_KEY_ANALYTICS_PCT_OK,
            &[(I18N_PH_PCT, pct_str.as_str())],
        )
    };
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
    let cols_compact: u16 = if is_compact { 2 } else { cols.clamp(1, 2) };
    let cols_medium: u16 = cols.clamp(2, 3);
    let cols_expanded: u16 = cols.max(2);
    EuvResponsiveGrid::new(tokens)
        .cols_compact(cols_compact)
        .cols_medium(cols_medium)
        .cols_expanded(cols_expanded)
        .gap(SPACE_SM)
        .children(vec![
            card_tokens,
            card_cache,
            card_turns,
            card_tools,
            card_model,
        ])
        .mount()
}

/// Computes the exact square cell edge size in logical pixels for the 7x24 activity heatmap so every tile renders as `cell_size x cell_size`.
///
/// # Arguments
///
/// - `f32` - Available canvas width in logical pixels.
/// - `f32` - Available canvas height in logical pixels.
/// - `f32` - Left weekday label gutter width in logical pixels.
/// - `f32` - Top hour-axis caption height in logical pixels.
/// - `f32` - Uniform inter-cell gap in logical pixels.
///
/// # Returns
///
/// - `f32` - Positive square tile dimension shared by both width and height.
#[must_use]
pub(crate) fn compute_heatmap_square_cell_size(
    bounds_w: f32,
    bounds_h: f32,
    label_left: f32,
    top_axis: f32,
    gap: f32,
) -> f32 {
    let safe_w: f32 = if bounds_w.is_finite() { bounds_w } else { 0.0 };
    let safe_h: f32 = if bounds_h.is_finite() { bounds_h } else { 0.0 };
    let grid_w: f32 = (safe_w - label_left).max(48.0);
    let grid_h: f32 = (safe_h - top_axis).max(42.0);
    let cols_f: f32 = ANALYTICS_HEATMAP_HOURS as f32;
    let rows_f: f32 = ANALYTICS_HEATMAP_DAYS as f32;
    let max_w: f32 = (grid_w - gap * (cols_f - 1.0)) / cols_f;
    let max_h: f32 = (grid_h - gap * (rows_f - 1.0)) / rows_f;
    max_w.min(max_h).max(4.0)
}

/// Mounts a compact localized Fullscreen button for an analytics chart card header when `on_open_fullscreen` is wired.
///
/// # Arguments
///
/// - `AnalyticsFullscreenChartKind` - Chart kind opened when clicked.
/// - `&str` - Localized chart card title used to build a unique accessibility label.
/// - `Option<AnalyticsOpenFullscreenHandler>` - Optional fullscreen open callback.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted fullscreen button node or `None` when disabled.
#[must_use]
fn mount_chart_fullscreen_trigger_btn(
    kind: AnalyticsFullscreenChartKind,
    card_title: &str,
    on_open_fullscreen: Option<AnalyticsOpenFullscreenHandler>,
    tokens: ThemeTokens,
) -> Option<NodeId> {
    let cb: AnalyticsOpenFullscreenHandler = on_open_fullscreen?;
    let loc: AppLocale = current_ui_locale();
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let btn_label: String = t(loc, I18N_KEY_CHART_FULLSCREEN).to_string();
    let a11y_label: String = format!("{} - {card_title}", t(loc, I18N_KEY_CHART_FULLSCREEN_A11Y));
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(24.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let txt_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Clip)
        Interact::PointerEvents(PointerEvents::None)
    };
    let node: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_label
            on_click: move |_: &Event| {
                cb(kind);
            }
            text {
                style: txt_style
                { btn_label }
            }
        }
    };
    Some(node)
}

/// Mounts the Token Consumption Trend card powered by native GPU [`EuvEChart`].
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot.
/// - `bool` - `true` on compact mobile viewports.
/// - `Option<AnalyticsOpenFullscreenHandler>` - Optional fullscreen open callback.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted line-chart card handle.
fn mount_token_trend_card(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    on_open_fullscreen: Option<AnalyticsOpenFullscreenHandler>,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = current_ui_locale();
    let card_title: &str = t(loc, I18N_KEY_ANALYTICS_SEC_TREND);
    let option: EuvChartOption = build_token_line_chart_option(snap, tokens);
    let chart_h: f32 = if is_compact { 192.0 } else { 228.0 };
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let chart_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Height::Size(Length::Number(chart_h))
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
    };
    let chart_node: NodeId = view! {
        EuvEChart {
            option: option
            tokens: tokens
            style: chart_style
        }
    };
    let title_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let gran_label: String = {
        let base: &str = localized_granularity_label(current_ui_locale(), snap.get_granularity());
        let first_lbl: Option<&str> = snap
            .get_series()
            .first()
            .map(|b: &AnalyticsTimeBucket| b.get_label().as_str());
        let last_lbl: Option<&str> = snap
            .get_series()
            .last()
            .map(|b: &AnalyticsTimeBucket| b.get_label().as_str());
        match (first_lbl, last_lbl) {
            (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => format!("{base} · {a}–{b}"),
            _ => base.to_string(),
        }
    };
    let gran_badge: NodeId = view! {
        EuvBadge {
            label: gran_label
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let fs_btn: Option<NodeId> = mount_chart_fullscreen_trigger_btn(
        AnalyticsFullscreenChartKind::TokenTrend,
        card_title,
        on_open_fullscreen,
        tokens,
    );
    let right_actions_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Flex::Shrink(FlexFactor::None)
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: card_style
            row {
                style: head_style
                text {
                    style: title_style
                    { card_title }
                }
                row {
                    style: right_actions_style
                    { gran_badge }
                    if let Some(btn) = fs_btn {
                        { btn }
                    }
                }
            }
            { chart_node }
        }
    }
}

/// Mounts the 24h x 7d Token Activity Heatmap card rendered via GPU vector [`DisplayList`] exact square tiles and theme-tokenized intensity ramps.
///
/// # Arguments
///
/// - `&AnalyticsDashboardSnapshot` - Active aggregated dashboard snapshot containing `heatmap_7x24`.
/// - `bool` - `true` on compact mobile viewports.
/// - `Option<AnalyticsOpenFullscreenHandler>` - Optional fullscreen open callback.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted activity heatmap card handle.
fn mount_activity_heatmap_card(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    on_open_fullscreen: Option<AnalyticsOpenFullscreenHandler>,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = current_ui_locale();
    let card_title: &str = t(loc, I18N_KEY_ANALYTICS_SEC_HEATMAP);
    let intensities: Vec<f32> = snap
        .get_heatmap_7x24()
        .iter()
        .map(|cell: &AnalyticsHeatmapCell| cell.get_intensity())
        .collect();
    let now_epoch_secs: u64 = snap
        .get_series()
        .last()
        .map(|b: &AnalyticsTimeBucket| b.get_bucket_epoch_secs())
        .filter(|secs: &u64| *secs > 0)
        .unwrap_or_else(current_epoch_secs);
    let now_local_secs: u64 = now_epoch_secs;
    let now_days: u64 = now_local_secs / 86_400;
    let now_weekday_row: usize = ((now_days + 3) % 7) as usize;
    let now_hour_col: usize = ((now_local_secs % 86_400) / 3_600) as usize;
    let paint_heatmap = move |bounds: Rect, dl: &mut DisplayList| {
        dl.push(DrawCommand::PushClip(bounds));
        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let cur_pal: ThemePalette = cur_tok.get_palette();
        let narrow: bool = bounds.get_width() < 360.0;
        let label_left: f32 = if narrow { 28.0 } else { 34.0 };
        let top_axis: f32 = 16.0;
        let gap: f32 = if narrow { 1.5 } else { 3.0 };
        let cell_size: f32 = compute_heatmap_square_cell_size(
            bounds.get_width(),
            bounds.get_height(),
            label_left,
            top_axis,
            gap,
        );
        let cols_f: f32 = ANALYTICS_HEATMAP_HOURS as f32;
        let rows_f: f32 = ANALYTICS_HEATMAP_DAYS as f32;
        let total_grid_w: f32 = cols_f * cell_size + (cols_f - 1.0) * gap;
        let total_grid_h: f32 = rows_f * cell_size + (rows_f - 1.0) * gap;
        let avail_w: f32 = (bounds.get_width() - label_left).max(total_grid_w);
        let avail_h: f32 = (bounds.get_height() - top_axis).max(total_grid_h);
        let grid_origin_x: f32 =
            bounds.get_x() + label_left + (avail_w - total_grid_w).max(0.0) * 0.5;
        let grid_origin_y: f32 =
            bounds.get_y() + top_axis + (avail_h - total_grid_h).max(0.0) * 0.5;
        let tile_radius: CornerRadius =
            CornerRadius::all(AgentSafeSync::clamp_f32(cell_size * 0.22, 1.5, 4.0));
        let mut tick_style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = tick_style
            .set_font_size(if narrow { 9.0 } else { 10.0 })
            .set_color(cur_pal.get_muted_foreground());
        let max_tick_x: f32 = (bounds.get_x() + bounds.get_width() - 16.0).max(grid_origin_x);
        for (col_idx, caption) in ANALYTICS_HEATMAP_HOUR_TICKS.iter() {
            let raw_x: f32 = grid_origin_x + (*col_idx as f32) * (cell_size + gap);
            let x_pos: f32 = raw_x.min(max_tick_x);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(
                    x_pos,
                    (grid_origin_y - top_axis).max(bounds.get_y()),
                    16.0,
                    14.0,
                ),
                text: (*caption).to_string(),
                style: tick_style,
            });
        }
        let muted_bg: Color = cur_pal.get_muted();
        let primary_fg: Color = cur_pal.get_primary();
        let border_col: Color = cur_pal.get_border();
        let hm_loc: AppLocale = current_ui_locale();
        for row_idx in 0..ANALYTICS_WEEKDAY_LABELS.len() {
            let day_name: &str = localized_weekday_label(hm_loc, row_idx);
            let y_pos: f32 = grid_origin_y + (row_idx as f32) * (cell_size + gap);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(
                    bounds.get_x(),
                    y_pos + (cell_size - 12.0).max(0.0) * 0.5,
                    (label_left - 2.0).max(22.0),
                    14.0,
                ),
                text: day_name.to_string(),
                style: tick_style,
            });
            for col_idx in 0..ANALYTICS_HEATMAP_HOURS {
                let flat_idx: usize = row_idx * ANALYTICS_HEATMAP_HOURS + col_idx;
                let intensity: f32 = intensities.get(flat_idx).copied().unwrap_or(0.0);
                let fill: Color = if intensity <= 0.001 {
                    muted_bg
                } else {
                    let quantized: f32 =
                        0.22 + AgentSafeSync::clamp_f32(intensity, 0.0, 1.0) * 0.78;
                    muted_bg.lerp(primary_fg, quantized)
                };
                let x_pos: f32 = grid_origin_x + (col_idx as f32) * (cell_size + gap);
                let is_now_cell: bool = row_idx == now_weekday_row && col_idx == now_hour_col;
                let cell_border: Border = if is_now_cell {
                    Border::new(1.5, primary_fg)
                } else {
                    Border::new(0.5, border_col.with_alpha(90))
                };
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(x_pos, y_pos, cell_size, cell_size),
                    color: fill,
                    radius: tile_radius,
                    border: cell_border,
                });
            }
        }
        dl.push(DrawCommand::PopClip);
    };
    let canvas_h: f32 = if is_compact { 132.0 } else { 156.0 };
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let canvas_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Height::Size(Length::Number(canvas_h))
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
    };
    let legend_lbl_style: Style = style! {
        Text::Size(Length::Number(10.5))
        Text::Color(pal.get_muted_foreground())
    };
    let mut swatch_nodes: Vec<NodeId> = Vec::with_capacity(ANALYTICS_HEATMAP_LEGEND_STEPS.len());
    for step in ANALYTICS_HEATMAP_LEGEND_STEPS.iter().copied() {
        let swatch_color: Color = if step <= 0.001 {
            pal.get_muted()
        } else {
            pal.get_muted().lerp(pal.get_primary(), 0.22 + step * 0.78)
        };
        let swatch_style: Style = style! {
            Width::Size(Length::Number(10.0))
            Height::Size(Length::Number(10.0))
            Paint::Background(swatch_color)
            Paint::Border(Border::new(0.5, pal.get_border()))
            Paint::Radius(Length::Number(2.5))
            Flex::Shrink(FlexFactor::None)
        };
        swatch_nodes.push(view! {
            view {
                style: swatch_style
            }
        });
    }
    let legend_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(4.0))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let legend_row: NodeId = view! {
        row {
            style: legend_row_style
            text {
                style: legend_lbl_style
                { t(loc, I18N_KEY_ANALYTICS_HEATMAP_LESS) }
            }
        }
    };
    let more_text: NodeId = view! {
        text {
            style: legend_lbl_style
            { t(loc, I18N_KEY_ANALYTICS_HEATMAP_MORE) }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for swatch in swatch_nodes.into_iter() {
                tree.append_child(legend_row, swatch);
            }
            tree.append_child(legend_row, more_text);
        },
        (),
    );
    let fs_btn: Option<NodeId> = mount_chart_fullscreen_trigger_btn(
        AnalyticsFullscreenChartKind::ActivityHeatmap,
        card_title,
        on_open_fullscreen,
        tokens,
    );
    let right_actions_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(8.0))
        Flex::Shrink(FlexFactor::None)
    };
    let title_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Flex::Shrink(FlexFactor::None)
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: card_style
            row {
                style: head_style
                text {
                    style: title_style
                    { card_title }
                }
                row {
                    style: right_actions_style
                    { legend_row }
                    if let Some(btn) = fs_btn {
                        { btn }
                    }
                }
            }
            canvas {
                style: canvas_style
                role: A11yRole::Image
                a11y_label: t(loc, I18N_KEY_ANALYTICS_A11Y_HEATMAP).to_string()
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
/// - `Option<AnalyticsOpenFullscreenHandler>` - Optional fullscreen open callback.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted model distribution card handle.
fn mount_model_distribution_card(
    snap: &AnalyticsDashboardSnapshot,
    is_compact: bool,
    on_open_fullscreen: Option<AnalyticsOpenFullscreenHandler>,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = current_ui_locale();
    let card_title: &str = t(loc, I18N_KEY_ANALYTICS_SEC_MODELS);
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let title_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(120.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let fs_btn: Option<NodeId> = mount_chart_fullscreen_trigger_btn(
        AnalyticsFullscreenChartKind::ModelDistribution,
        card_title,
        on_open_fullscreen,
        tokens,
    );
    let hdr_txt_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_muted_foreground())
    };
    let empty_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Flex::Shrink(FlexFactor::None)
        Layout::Overflow(Overflow::Hidden)
    };
    let models: &[AnalyticsModelBreakdown] = snap.get_models().as_slice();
    if models.is_empty() {
        return view! {
            column {
                style: card_style
                row {
                    style: head_style
                    text {
                        style: title_style
                        { card_title }
                    }
                    if let Some(btn) = fs_btn {
                        { btn }
                    }
                }
                text {
                    style: empty_style
                    { t(loc, I18N_KEY_ANALYTICS_MODELS_EMPTY) }
                }
            }
        };
    }
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(0.0, 0.0, 2.0, 0.0))
    };
    let mut rows: Vec<NodeId> = Vec::with_capacity(models.len());
    for model in models.iter() {
        let share_pct: f32 = AgentSafeSync::clamp_f32(model.get_share_pct(), 0.0, 100.0);
        let bar_pct: f32 = if share_pct <= 0.0 {
            0.0
        } else {
            share_pct.max(2.0)
        };
        let name_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pal.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(120.0))
            Width::Min(Length::Number(0.0))
        };
        let meta_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Color(pal.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
        };
        let track_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(6.0))
            Paint::Background(pal.get_muted())
            Paint::Radius(Length::Number(RADIUS_PILL))
            Layout::Overflow(Overflow::Hidden)
            Flex::Shrink(FlexFactor::None)
        };
        let fill_style: Style = style! {
            Width::Size(Length::Percent(bar_pct))
            Height::Size(Length::Percent(100.0))
            Paint::Background(pal.get_primary())
            Paint::Radius(Length::Number(RADIUS_PILL))
        };
        let top_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let sub_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let item_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(4.0))
            Space::Padding(Edges::new(6.0, 0.0, 6.0, 0.0))
            Flex::Shrink(FlexFactor::None)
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
            row {
                style: head_style
                text {
                    style: title_style
                    { card_title }
                }
                if let Some(btn) = fs_btn {
                    { btn }
                }
            }
            row {
                style: hdr_row_style
                text {
                    style: hdr_txt_style
                    { t(loc, I18N_KEY_ANALYTICS_HDR_MODEL) }
                }
                text {
                    style: hdr_txt_style
                    { t(loc, I18N_KEY_ANALYTICS_HDR_SHARE) }
                }
                text {
                    style: hdr_txt_style
                    { t(loc, I18N_KEY_ANALYTICS_HDR_METRICS) }
                }
            }
        }
    };
    let ctx: Context = Context::current();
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
/// - `Option<AnalyticsOpenFullscreenHandler>` - Optional fullscreen open callback.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted local sessions card handle.
fn mount_sessions_breakdown_card(
    snap: &AnalyticsDashboardSnapshot,
    on_select_thread: Rc<dyn Fn(&str)>,
    is_compact: bool,
    on_open_fullscreen: Option<AnalyticsOpenFullscreenHandler>,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = current_ui_locale();
    let card_title: &str = t(loc, I18N_KEY_ANALYTICS_SEC_SESSIONS);
    let card_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let title_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(120.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let fs_btn: Option<NodeId> = mount_chart_fullscreen_trigger_btn(
        AnalyticsFullscreenChartKind::SessionsBreakdown,
        card_title,
        on_open_fullscreen,
        tokens,
    );
    let empty_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Flex::Shrink(FlexFactor::None)
        Layout::Overflow(Overflow::Hidden)
    };
    let threads: &[AnalyticsThreadBreakdown] = snap.get_threads().as_slice();
    if threads.is_empty() {
        return view! {
            column {
                style: card_style
                row {
                    style: head_style
                    text {
                        style: title_style
                        { card_title }
                    }
                    if let Some(btn) = fs_btn {
                        { btn }
                    }
                }
                text {
                    style: empty_style
                    { t(loc, I18N_KEY_ANALYTICS_SESSIONS_EMPTY) }
                }
            }
        };
    }
    let row_radius: f32 = geo.get_radius_sm();
    let mut row_nodes: Vec<NodeId> = Vec::with_capacity(threads.len());
    let ctx: Context = Context::current();
    for thread in threads.iter().take(20) {
        let th_id: String = thread.get_thread_id().clone();
        let cb: Rc<dyn Fn(&str)> = Rc::clone(&on_select_thread);
        let on_click = move |_: &Event| {
            cb(th_id.as_str());
        };
        let th_title_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(pal.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let model_pill_style: Style = style! {
            Width::Size(Length::FitContent)
            Width::Max(Length::Number(160.0))
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(pal.get_muted_foreground())
            Paint::Background(pal.get_muted())
            Paint::Radius(Length::Number(RADIUS_PILL))
            Space::Padding(Edges::new(2.0, 8.0, 2.0, 8.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Flex::Shrink(FlexFactor::One)
        };
        let stat_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Color(pal.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
        };
        let title_str: String = I18nLabels::default_thread_title(loc, thread.get_thread_title());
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
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(4.0))
                Space::Padding(Edges::new(6.0, SPACE_XS, 6.0, SPACE_XS))
                Paint::Radius(Length::Number(row_radius))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let line_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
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
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
                Paint::Radius(Length::Number(row_radius))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(CursorIcon::Pointer)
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
        let row_hover_colors: SurfaceColors =
            pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
        let hover_paint: PaintStyle = style! {
            Paint::Background(row_hover_colors.get_bg())
            Paint::Radius(Length::Number(row_radius))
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
            row {
                style: head_style
                text {
                    style: title_style
                    { card_title }
                }
                if let Some(btn) = fs_btn {
                    { btn }
                }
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
    ClickFn: Fn(&Event) + 'static,
{
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let pill_role: InteractionRole = if is_active {
        InteractionRole::SolidPrimary
    } else {
        InteractionRole::SecondarySurface
    };
    let idle_colors: SurfaceColors = pal.interaction_colors(pill_role, false, false, false);
    let hover_colors: SurfaceColors = pal.interaction_colors(pill_role, false, true, false);
    let bg_color: Color = idle_colors.get_bg();
    let fg_color: Color = idle_colors.get_fg();
    let border_color: Color = idle_colors.get_border();
    let hover_bg: Color = hover_colors.get_bg();
    let hover_border: Color = hover_colors.get_border();
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_color)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let pill_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(68.0))
        Height::Size(Length::Number(ANALYTICS_FILTER_PILL_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 10.0, 0.0, 10.0))
        Paint::Background(bg_color)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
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
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), hover_border))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let ctx: Context = Context::current();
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
#[cfg(test)]
#[must_use]
pub(crate) fn mount_analytics_dashboard_view<SelectThreadFn, RefreshFn>(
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
/// - `AnalyticsDashboardHandlers` - Dashboard action callbacks tuple `(select_thread, refresh, open_fullscreen)`.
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
    handlers: AnalyticsDashboardHandlers,
    tokens: ThemeTokens,
) -> NodeId {
    let (select_thread_cb, refresh_cb, open_fs_cb): (
        AnalyticsSelectThreadHandler,
        AnalyticsRefreshHandler,
        Option<AnalyticsOpenFullscreenHandler>,
    ) = handlers;
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_vp: Size = vp_sig.get_untracked();
    let gran_idx: Signal<usize> = Signal::new(gran_sig.get_untracked().to_index());
    let prev_gran_idx: Rc<Cell<usize>> = Rc::new(Cell::new(gran_idx.get_untracked()));
    let prev_gran_sync: Rc<Cell<usize>> = Rc::clone(&prev_gran_idx);
    let gran_loc: AppLocale = current_ui_locale();
    let gran_options: Vec<String> = AnalyticsGranularity::all()
        .iter()
        .map(|g: &AnalyticsGranularity| localized_granularity_label(gran_loc, *g).to_string())
        .collect();
    let gran_seg: NodeId = view! {
        EuvSegmented {
            options: gran_options
            selected: gran_idx
            tokens: tokens
        }
    };
    let gran_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let refresh_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        t(gran_loc, I18N_KEY_ANALYTICS_A11Y_REFRESH),
        SHELL_ICON_BTN_SIZE_PX,
        tokens,
        move |_: &Event| {
            refresh_cb();
        },
    );
    let ctx: Context = Context::current();
    let title_style: Style = style! {
        Text::Size(Length::Number(16.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let hdr_controls_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
        Width::Min(Length::Number(0.0))
    };
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let build_model_filters = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let active_filter: Option<String> = model_filter_sig.get();
        let models: Vec<String> = available_models_sig.get();
        let mut pills: Vec<NodeId> = Vec::with_capacity(models.len() + 1);
        let all_active: bool = active_filter.is_none();
        let all_lbl: &str = t(current_ui_locale(), I18N_KEY_ANALYTICS_FILTER_ALL);
        pills.push(mount_analytics_filter_pill(
            all_lbl,
            all_active,
            cur_tok,
            move |_: &Event| {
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
                move |_: &Event| {
                    let _: bool = model_filter_sig.set_if_changed(Some(target_model.clone()));
                },
            ));
        }
        pills
    };
    let filter_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let select_thread_cb: Rc<dyn Fn(&str)> = Rc::clone(&select_thread_cb);
    let analytics_bp_memo: Memo<(bool, u16)> = Memo::new(move || {
        let vp_w: f32 = vp_sig.get().get_width();
        let is_compact: bool = vp_w < ANALYTICS_COMPACT_BP_PX;
        let cols: u16 = if vp_w >= ANALYTICS_WIDE_KPI_BP_PX {
            5
        } else if vp_w >= ANALYTICS_MID_KPI_BP_PX {
            3
        } else {
            2
        };
        (is_compact, cols)
    });
    let build_body = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (is_compact, kpi_cols): (bool, u16) = analytics_bp_memo.get();
        let snap: AnalyticsDashboardSnapshot = snapshot_sig.get();
        let kpi_node: NodeId = mount_analytics_kpi_grid(&snap, is_compact, kpi_cols, cur_tok);
        let trend_node: NodeId =
            mount_token_trend_card(&snap, is_compact, open_fs_cb.clone(), cur_tok);
        let heatmap_node: NodeId =
            mount_activity_heatmap_card(&snap, is_compact, open_fs_cb.clone(), cur_tok);
        let models_node: NodeId =
            mount_model_distribution_card(&snap, is_compact, open_fs_cb.clone(), cur_tok);
        let sessions_node: NodeId = mount_sessions_breakdown_card(
            &snap,
            Rc::clone(&select_thread_cb),
            is_compact,
            open_fs_cb.clone(),
            cur_tok,
        );
        vec![
            kpi_node,
            trend_node,
            heatmap_node,
            models_node,
            sessions_node,
        ]
    };
    let body_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let compute_inner_pad: fn(SafeAreaInsets, f32) -> Edges =
        |safe: SafeAreaInsets, vp_w: f32| -> Edges {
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
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(1040.0))
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(compute_inner_pad(init_safe, init_vp.get_width()))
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
        Paint::Background(pal.get_background())
    };
    let analytics_loc: AppLocale = current_ui_locale();
    let analytics_title: &str = t(analytics_loc, I18N_KEY_ANALYTICS_TITLE);
    let mut inner_node: NodeId = NodeId::default();
    let mut body_host_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: inner_node
                style: inner_style
                column {
                    style: header_row_style
                    row {
                        style: hdr_controls_style
                        text {
                            style: title_style
                            { analytics_title }
                        }
                        { refresh_btn }
                    }
                    column {
                        style: gran_wrap_style
                        { gran_seg }
                    }
                }
                row {
                    style: filter_row_style
                    bind_children: build_model_filters
                }
                column {
                    node_ref: body_host_node
                    style: body_host_style
                    bind_children: build_body
                }
            }
        }
    };
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_anim: SceneHandle = handle_safe.clone();
    let prev_anim_key: Cell<(AnalyticsGranularity, Option<usize>)> = Cell::new((
        gran_sig.get_untracked(),
        model_filter_sig.get_untracked().as_ref().map(String::len),
    ));
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let cur_gran: AnalyticsGranularity = gran_sig.get();
            let cur_f: Option<usize> = model_filter_sig.get().as_ref().map(String::len);
            if prev_anim_key.replace((cur_gran, cur_f)) == (cur_gran, cur_f) {
                return;
            }
            handle_anim.with_write(
                |tree: &mut SceneTree| {
                    animate_tab_content_enter(
                        tree,
                        body_host_node,
                        ThemeTokens::is_reduced_motion(),
                    );
                },
                (),
            );
        });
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

/// Renders the unified fullscreen live data chart viewer overlay backing [`ChartFullscreenModal`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fullscreen chart overlay handle.
#[must_use]
pub(crate) fn render_chart_fullscreen_modal(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let is_open_sig: Signal<bool> = state.get_chart_fullscreen_open();
    let chart_kind_sig: Signal<Option<AnalyticsFullscreenChartKind>> =
        state.get_analytics_fullscreen_chart();
    let snap_sig: Signal<AnalyticsDashboardSnapshot> = state.get_analytics_snapshot();
    let gran_memo: Memo<AnalyticsGranularity> = Memo::new(move || {
        if !is_open_sig.get() {
            return AnalyticsGranularity::Day;
        }
        snap_sig.with_ref(AnalyticsDashboardSnapshot::get_granularity)
    });
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_pal: ThemePalette = init_tok.get_palette();
    let st_fs: AgentClientState = state.clone();
    let build_fs_header = move || -> Vec<NodeId> {
        if !is_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let loc: AppLocale = locale_sig.get();
        let gran: AnalyticsGranularity = gran_memo.get();
        let kind: AnalyticsFullscreenChartKind = chart_kind_sig
            .get()
            .unwrap_or(AnalyticsFullscreenChartKind::TokenTrend);
        let title_str: String = match kind {
            AnalyticsFullscreenChartKind::TokenTrend => {
                t(loc, I18N_KEY_ANALYTICS_SEC_TREND).to_string()
            }
            AnalyticsFullscreenChartKind::ActivityHeatmap => {
                t(loc, I18N_KEY_ANALYTICS_SEC_HEATMAP).to_string()
            }
            AnalyticsFullscreenChartKind::ModelDistribution => {
                t(loc, I18N_KEY_ANALYTICS_SEC_MODELS).to_string()
            }
            AnalyticsFullscreenChartKind::SessionsBreakdown => {
                t(loc, I18N_KEY_ANALYTICS_SEC_SESSIONS).to_string()
            }
        };
        let close_lbl: String = t(loc, I18N_KEY_CHART_FULLSCREEN_CLOSE).to_string();
        let st_close: AgentClientState = st_fs.clone();
        let close_btn: NodeId = view! {
            EuvButton {
                label: close_lbl
                tokens: live_tok
                outline()
                small()
                on_click: move |_: &Event| {
                    st_close.close_chart_fullscreen();
                }
            }
        };
        let gran_badge: NodeId = view! {
            EuvBadge {
                label: localized_granularity_label(loc, gran).to_string()
                tone: EuvTone::Neutral
                tokens: live_tok
            }
        };
        let title_style: Style = style! {
            Text::Size(Length::Number(16.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let hdr_right_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let hdr_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
            Paint::Background(lp.get_card())
            Flex::Shrink(FlexFactor::None)
        };
        let hdr_node: NodeId = view! {
            row {
                style: hdr_style
                text {
                    style: title_style
                    { title_str }
                }
                row {
                    style: hdr_right_style
                    { gran_badge }
                    { close_btn }
                }
            }
        };
        let div_node: NodeId = view! {
            EuvDivider {
                tokens: live_tok
            }
        };
        vec![hdr_node, div_node]
    };
    let st_fs_content: AgentClientState = state.clone();
    let build_fs_content = move || -> Vec<NodeId> {
        if !is_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let loc: AppLocale = locale_sig.get();
        let kind: AnalyticsFullscreenChartKind = chart_kind_sig
            .get()
            .unwrap_or(AnalyticsFullscreenChartKind::TokenTrend);
        let content_node: NodeId = match kind {
            AnalyticsFullscreenChartKind::TokenTrend => {
                let init_snap: AnalyticsDashboardSnapshot = snap_sig.get_untracked();
                let mut no_nested_fs_toolbox: EuvChartToolbox = EuvChartToolbox::default();
                let _: &mut EuvChartToolbox =
                    no_nested_fs_toolbox.set_show(false).set_fullscreen(false);
                let opt_sig: Signal<EuvChartOption> = Signal::new(
                    build_token_line_chart_option(&init_snap, live_tok)
                        .toolbox(no_nested_fs_toolbox.clone()),
                );
                let chart_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                    Height::Size(Length::Number(420.0))
                    Flex::Shrink(FlexFactor::One)
                    Layout::Overflow(Overflow::Hidden)
                };
                let chart_node: NodeId = view! {
                    EuvEChart {
                        option_signal: opt_sig
                        tokens: live_tok
                        style: chart_style
                    }
                };
                let (chart_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        if !is_open_sig.get() {
                            return;
                        }
                        let cur_snap: AnalyticsDashboardSnapshot = snap_sig.get();
                        let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(live_tok);
                        let _: bool = opt_sig.set(
                            build_token_line_chart_option(&cur_snap, cur_tok)
                                .toolbox(no_nested_fs_toolbox.clone()),
                        );
                    })
                });
                let ctx_chart: Context = Context::current();
                ctx_chart.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(chart_node, chart_scope);
                    },
                    (),
                );
                chart_node
            }
            AnalyticsFullscreenChartKind::ActivityHeatmap => {
                let paint_fs_heatmap = move |bounds: Rect, dl: &mut DisplayList| {
                    dl.push(DrawCommand::PushClip(bounds));
                    let cur_tok: ThemeTokens = UiThemeState::live_tokens_untracked(live_tok);
                    let cur_pal: ThemePalette = cur_tok.get_palette();
                    let cur_snap: AnalyticsDashboardSnapshot = snap_sig.get_untracked();
                    let intensities: Vec<f32> = cur_snap
                        .get_heatmap_7x24()
                        .iter()
                        .map(|cell: &AnalyticsHeatmapCell| cell.get_intensity())
                        .collect();
                    let label_left: f32 = 38.0;
                    let top_axis: f32 = 20.0;
                    let gap: f32 = 4.0;
                    let cell_size: f32 = compute_heatmap_square_cell_size(
                        bounds.get_width(),
                        bounds.get_height(),
                        label_left,
                        top_axis,
                        gap,
                    );
                    let cols_f: f32 = ANALYTICS_HEATMAP_HOURS as f32;
                    let rows_f: f32 = ANALYTICS_HEATMAP_DAYS as f32;
                    let total_grid_w: f32 = cols_f * cell_size + (cols_f - 1.0) * gap;
                    let total_grid_h: f32 = rows_f * cell_size + (rows_f - 1.0) * gap;
                    let avail_w: f32 = (bounds.get_width() - label_left).max(total_grid_w);
                    let avail_h: f32 = (bounds.get_height() - top_axis).max(total_grid_h);
                    let grid_origin_x: f32 =
                        bounds.get_x() + label_left + (avail_w - total_grid_w).max(0.0) * 0.5;
                    let grid_origin_y: f32 =
                        bounds.get_y() + top_axis + (avail_h - total_grid_h).max(0.0) * 0.5;
                    let tile_radius: CornerRadius =
                        CornerRadius::all(AgentSafeSync::clamp_f32(cell_size * 0.22, 2.0, 5.0));
                    let mut tick_style: TextStyle = TextStyle::default();
                    let _: &mut TextStyle = tick_style
                        .set_font_size(11.0)
                        .set_color(cur_pal.get_muted_foreground());
                    for (col_idx, caption) in ANALYTICS_HEATMAP_HOUR_TICKS.iter() {
                        let x_pos: f32 = grid_origin_x + (*col_idx as f32) * (cell_size + gap);
                        dl.push(DrawCommand::TextRun {
                            rect: Rect::new(
                                x_pos,
                                (grid_origin_y - top_axis).max(bounds.get_y()),
                                20.0,
                                16.0,
                            ),
                            text: (*caption).to_string(),
                            style: tick_style,
                        });
                    }
                    let muted_bg: Color = cur_pal.get_muted();
                    let primary_fg: Color = cur_pal.get_primary();
                    let border_col: Color = cur_pal.get_border();
                    let fs_hm_loc: AppLocale = current_ui_locale();
                    for row_idx in 0..ANALYTICS_WEEKDAY_LABELS.len() {
                        let day_name: &str = localized_weekday_label(fs_hm_loc, row_idx);
                        let y_pos: f32 = grid_origin_y + (row_idx as f32) * (cell_size + gap);
                        dl.push(DrawCommand::TextRun {
                            rect: Rect::new(
                                bounds.get_x(),
                                y_pos + (cell_size - 14.0).max(0.0) * 0.5,
                                label_left - 4.0,
                                16.0,
                            ),
                            text: day_name.to_string(),
                            style: tick_style,
                        });
                        for col_idx in 0..ANALYTICS_HEATMAP_HOURS {
                            let flat_idx: usize = row_idx * ANALYTICS_HEATMAP_HOURS + col_idx;
                            let intensity: f32 = intensities.get(flat_idx).copied().unwrap_or(0.0);
                            let fill: Color = if intensity <= 0.001 {
                                muted_bg
                            } else {
                                let q: f32 =
                                    0.22 + AgentSafeSync::clamp_f32(intensity, 0.0, 1.0) * 0.78;
                                muted_bg.lerp(primary_fg, q)
                            };
                            let x_pos: f32 = grid_origin_x + (col_idx as f32) * (cell_size + gap);
                            dl.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(x_pos, y_pos, cell_size, cell_size),
                                color: fill,
                                radius: tile_radius,
                                border: Border::new(0.5, border_col.with_alpha(90)),
                            });
                        }
                    }
                    dl.push(DrawCommand::PopClip);
                };
                let fs_canvas_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                    Height::Size(Length::Number(280.0))
                    Flex::Shrink(FlexFactor::One)
                    Layout::Overflow(Overflow::Hidden)
                };
                let canvas_node: NodeId = view! {
                    canvas {
                        style: fs_canvas_style
                        role: A11yRole::Image
                        a11y_label: t(loc, I18N_KEY_ANALYTICS_A11Y_HEATMAP).to_string()
                        painter: paint_fs_heatmap
                    }
                };
                let ctx_hm: Context = Context::current();
                let hm_scene: WeakSceneHandle = ctx_hm.get_scene().downgrade();
                let (hm_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        if !is_open_sig.get() {
                            return;
                        }
                        let _: usize = snap_sig
                            .with_ref(|s: &AnalyticsDashboardSnapshot| s.get_heatmap_7x24().len());
                        if let Some(scene) = hm_scene.upgrade() {
                            scene.with_write(
                                |tree: &mut SceneTree| {
                                    tree.mark_dirty(canvas_node, DIRTY_PAINT);
                                },
                                (),
                            );
                        }
                    })
                });
                ctx_hm.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(canvas_node, hm_scope);
                    },
                    (),
                );
                canvas_node
            }
            AnalyticsFullscreenChartKind::ModelDistribution => {
                let snap: AnalyticsDashboardSnapshot = snap_sig.get();
                mount_model_distribution_card(&snap, false, None, live_tok)
            }
            AnalyticsFullscreenChartKind::SessionsBreakdown => {
                let snap: AnalyticsDashboardSnapshot = snap_sig.get();
                let st_jump: AgentClientState = st_fs_content.clone();
                let on_sel: Rc<dyn Fn(&str)> = Rc::new(move |tid: &str| {
                    st_jump.close_chart_fullscreen();
                    st_jump.select_thread(tid);
                    st_jump.select_plugin_view(VIEW_ID_CORE_CHAT);
                });
                mount_sessions_breakdown_card(&snap, on_sel, false, None, live_tok)
            }
        };
        let card_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(lp.get_card())
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_lg()))
            Flex::Shrink(FlexFactor::One)
            Layout::Overflow(Overflow::Hidden)
        };
        let card_wrap: NodeId = view! {
            column {
                style: card_wrap_style
                { content_node }
            }
        };
        vec![card_wrap]
    };
    let hdr_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let scroll_inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(SPACE_MD))
        Flex::Shrink(FlexFactor::None)
    };
    let scroll_style_fn = move || -> Style {
        let cur_pal: ThemePalette = if is_open_sig.get() {
            UiThemeState::use_live_tokens(tokens).get_palette()
        } else {
            init_pal
        };
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Scroll)
            Paint::Background(cur_pal.get_background())
        }
    };
    let body_style_fn = move || -> Style {
        let cur_pal: ThemePalette = if is_open_sig.get() {
            UiThemeState::use_live_tokens(tokens).get_palette()
        } else {
            init_pal
        };
        style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(cur_pal.get_background())
        }
    };
    let body: NodeId = view! {
        column {
            bind_style: body_style_fn
            column {
                style: hdr_host_style
                bind_children: build_fs_header
            }
            scroll {
                bind_style: scroll_style_fn
                column {
                    style: scroll_inner_style
                    bind_children: build_fs_content
                }
            }
        }
    };
    let dialog_a11y: &'static str = t(
        state.active_locale_untracked(),
        I18N_KEY_ANALYTICS_A11Y_CHART_FULLSCREEN_DIALOG,
    );
    mount_fullscreen_overlay(
        state,
        OverlayLayer::ChartFullscreenModal,
        dialog_a11y,
        ANALYTICS_CHART_FULLSCREEN_OVERLAY_NAME,
        body,
        true,
        tokens,
    )
}
