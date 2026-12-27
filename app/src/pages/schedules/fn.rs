use super::*;

/// Formats a scheduled timeout duration in seconds into a concise badge string (`5m`, `30m`, `1h`, `4h`, or `Ns`).
///
/// # Arguments
///
/// - `u64` - Duration in seconds.
///
/// # Returns
///
/// - `String` - Compact human-readable duration label.
#[must_use]
fn format_timeout_label(secs: u64) -> String {
    if secs >= 3_600 && secs.is_multiple_of(3_600) {
        format!("{}h", secs / 3_600)
    } else if secs >= 60 && secs.is_multiple_of(60) {
        format!("{}m", secs / 60)
    } else {
        format!("{secs}s")
    }
}

/// Formats an elapsed execution duration in milliseconds into a concise scannable string.
///
/// # Arguments
///
/// - `u64` - Elapsed duration in milliseconds.
/// - `AppLocale` - Active UI locale for minute/second formatting.
///
/// # Returns
///
/// - `String` - Formatted duration string (`ms`, `s`, or localized `m s`).
#[must_use]
fn format_run_duration_ms(duration_ms: u64, locale: AppLocale) -> String {
    if duration_ms < 1_000 {
        format!("{duration_ms}ms")
    } else if duration_ms < 60_000 {
        let secs: u64 = duration_ms / 1_000;
        let tenths: u64 = (duration_ms % 1_000) / 100;
        format!("{secs}.{tenths}s")
    } else {
        let total_secs: u64 = duration_ms / 1_000;
        let mins_str: String = (total_secs / 60).to_string();
        let secs_str: String = (total_secs % 60).to_string();
        t_replace(
            locale,
            I18N_KEY_COMMON_DURATION_MS,
            &[
                (I18N_PH_MINS, mins_str.as_str()),
                (I18N_PH_SECS, secs_str.as_str()),
            ],
        )
    }
}

/// Resolves the localized display label for a [`ScheduleOverlapPolicy`].
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `ScheduleOverlapPolicy` - Overlap policy variant to label.
///
/// # Returns
///
/// - `&'static str` - Localized concise overlap policy label.
#[must_use]
fn localized_overlap_policy(locale: AppLocale, policy: ScheduleOverlapPolicy) -> &'static str {
    let key: &str = match policy {
        ScheduleOverlapPolicy::SkipIfRunning => I18N_KEY_SCHEDULES_OVERLAP_SKIP,
        ScheduleOverlapPolicy::QueueOne => I18N_KEY_SCHEDULES_OVERLAP_QUEUE,
        ScheduleOverlapPolicy::AllowConcurrent => I18N_KEY_SCHEDULES_OVERLAP_PARALLEL,
    };
    t(locale, key)
}

/// Maps a [`ScheduledTaskRunState`] to the semantic [`EuvTone`] used on history badges.
///
/// # Arguments
///
/// - `ScheduledTaskRunState` - Run lifecycle state.
///
/// # Returns
///
/// - `EuvTone` - Matching semantic badge tone.
#[must_use]
fn run_state_tone(state: ScheduledTaskRunState) -> EuvTone {
    match state {
        ScheduledTaskRunState::Succeeded => EuvTone::Success,
        ScheduledTaskRunState::Failed | ScheduledTaskRunState::TimedOut => EuvTone::Destructive,
        ScheduledTaskRunState::Cancelled => EuvTone::Warning,
        ScheduledTaskRunState::Running => EuvTone::Primary,
        ScheduledTaskRunState::Queued => EuvTone::Neutral,
    }
}

/// Derives the human-readable live execution state label for a scheduled task summary strip.
///
/// # Arguments
///
/// - `&ScheduledAgentTask` - Scheduled task metadata.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `&'static str` - Localized live status label (`Running`, `Queued`, `Retrying`, `Armed`, or `Paused`).
#[must_use]
fn derive_task_live_state_label(task: &ScheduledAgentTask, locale: AppLocale) -> &'static str {
    if !task.get_enabled() {
        return t(locale, I18N_KEY_SCHEDULES_BADGE_PAUSED);
    }
    let last_status: &str = task.get_last_status().trim();
    if last_status.eq_ignore_ascii_case(SCHED_STATE_RUNNING) {
        t(locale, I18N_KEY_SIDEBAR_STATUS_RUNNING)
    } else if last_status.eq_ignore_ascii_case(SCHED_STATE_QUEUED) {
        t(locale, I18N_KEY_SCHEDULES_STATE_QUEUED)
    } else if task.get_consecutive_failures() > 0
        && task.get_consecutive_failures() <= task.effective_max_retries()
    {
        t(locale, I18N_KEY_SCHEDULES_STATE_RETRYING)
    } else {
        t(locale, I18N_KEY_SCHEDULES_STATE_ARMED)
    }
}

/// Formats a complete plain-text clipboard payload for an expanded scheduled task run record.
///
/// # Arguments
///
/// - `&ScheduledTaskRunRecord` - Run history record to format.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `String` - Multi-line plain-text summary including untruncated output and error diagnostics.
#[must_use]
fn format_run_copy_payload(record: &ScheduledTaskRunRecord, locale: AppLocale) -> String {
    let retry_str: String = record.get_retry_attempt().to_string();
    let retry_lbl: String = t_replace(
        locale,
        I18N_KEY_SCHEDULES_RETRY_SUFFIX,
        &[(I18N_PH_COUNT, retry_str.as_str())],
    );
    let header: String = format!(
        "[{}] {} ({} -> {}, {}, {})",
        I18nLabels::scheduled_run_state(locale, record.get_state()),
        record.get_run_id(),
        record.get_started_at(),
        record.get_finished_at(),
        format_run_duration_ms(record.get_duration_ms(), locale),
        retry_lbl
    );
    let mut sections: Vec<String> = vec![header];
    let output_text: &str = record.get_output_preview().trim();
    if !output_text.is_empty() {
        sections.push(format!(
            "{}:\n{output_text}",
            t(locale, I18N_KEY_COMMON_OUTPUT)
        ));
    }
    if let Some(err_text) = record.error_ref() {
        let trimmed: &str = err_text.trim();
        if !trimmed.is_empty() {
            sections.push(format!("{}:\n{trimmed}", t(locale, I18N_KEY_STATUS_ERROR)));
        }
    }
    sections.join("\n\n")
}

/// Mounts a compact labeled selector group for the collapsible task creator drawer.
///
/// # Arguments
///
/// - `&str` - Short micro field label.
/// - `NodeId` - Segmented control node.
/// - `f32` - Preferred width in logical pixels.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted labeled selector container.
#[must_use]
fn mount_policy_selector_group(
    label: &str,
    control: NodeId,
    _width_px: f32,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let lbl_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_muted_foreground())
    };
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
    };
    let label_text: String = label.to_string();
    view! {
        column {
            style: wrap_style
            text {
                style: lbl_style
                { label_text }
            }
            { control }
        }
    }
}

/// Mounts one clickable execution history row that expands on click to reveal full untruncated output, error details, and a copy button with consistent rounded hover corners.
///
/// # Arguments
///
/// - `&ScheduledTaskRunRecord` - Execution record to render.
/// - `bool` - Whether this run row is currently expanded.
/// - `bool` - Whether this run payload was most recently copied to clipboard.
/// - `Signal<BTreeSet<String>>` - Expanded run identifier set signal.
/// - `Signal<Option<String>>` - Most recently copied run identifier signal.
/// - `AppLocale` - Active UI locale.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted run history item node.
#[must_use]
fn mount_run_history_item(
    record: &ScheduledTaskRunRecord,
    is_expanded: bool,
    is_copied: bool,
    expanded_run_ids: Signal<BTreeSet<String>>,
    copied_run_id: Signal<Option<String>>,
    locale: AppLocale,
    tokens: ThemeTokens,
) -> NodeId {
    let lp: ThemePalette = tokens.get_palette();
    let lg: ThemeGeometry = tokens.get_geometry();
    let row_radius: f32 = lg.get_radius_sm();
    let rec_badge: NodeId = view! {
        EuvBadge {
            label: I18nLabels::scheduled_run_state(locale, record.get_state()).to_string()
            tone: run_state_tone(record.get_state())
            tokens: tokens
        }
    };
    let retry_suffix: String = if record.get_retry_attempt() > 0 {
        let retry_str: String = record.get_retry_attempt().to_string();
        format!(
            " · {}",
            t_replace(
                locale,
                I18N_KEY_SCHEDULES_RETRY_SUFFIX,
                &[(I18N_PH_COUNT, retry_str.as_str())],
            )
        )
    } else {
        String::new()
    };
    let summary_line: String = format!(
        "{} · {} -> {} · {}{}",
        record.get_run_id(),
        record.get_started_at(),
        record.get_finished_at(),
        format_run_duration_ms(record.get_duration_ms(), locale),
        retry_suffix
    );
    let summary_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.0))
        Text::Color(lp.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let chevron_style: Style = style! {
        Width::Size(Length::Number(SCHED_CHEVRON_PX))
        Height::Size(Length::Number(SCHED_CHEVRON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let paint_chevron = move |bounds: Rect, dl: &mut DisplayList| {
        let fg: Color = UiThemeState::live_tokens_untracked(init_tok)
            .get_palette()
            .get_muted_foreground();
        EuvIcon::draw_disclosure_chevron(is_expanded, bounds, dl, fg);
    };
    let rid_toggle: String = record.get_run_id().clone();
    let on_toggle_run = move |_: &Event| {
        let mut next: BTreeSet<String> = expanded_run_ids.get_untracked();
        if next.contains(rid_toggle.as_str()) {
            let _: bool = next.remove(rid_toggle.as_str());
        } else {
            let _: bool = next.insert(rid_toggle.clone());
        }
        let _: bool = expanded_run_ids.set(next);
    };
    let idle_bg: Color = lp.get_card();
    let hover_bg: Color = ThemeTokens::blend_over(lp.get_accent().with_alpha(52), idle_bg);
    let header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
        Paint::Background(idle_bg)
        Paint::Radius(Length::Number(row_radius))
        Interact::Cursor(CursorIcon::Pointer)
    };
    let header_hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Radius(Length::Number(row_radius))
    }
    .get_paint();
    let toggle_a11y_label: String = t_replace(
        locale,
        I18N_KEY_SCHEDULES_A11Y_TOGGLE_RUN,
        &[(I18N_PH_SUMMARY, summary_line.as_str())],
    );
    let header_node: NodeId = view! {
        row {
            style: header_style
            role: A11yRole::Button
            a11y_label: toggle_a11y_label
            on_click: on_toggle_run
            canvas {
                style: chevron_style
                painter: paint_chevron
            }
            { rec_badge }
            text {
                style: summary_style
                { summary_line }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_hdr_theme: SceneHandle = ctx.get_scene().clone();
    let prev_hdr_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (hdr_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_hdr_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let next_radius: f32 = live_g.get_radius_sm();
            let next_idle_bg: Color = live_p.get_card();
            let next_hover_bg: Color =
                ThemeTokens::blend_over(live_p.get_accent().with_alpha(52), next_idle_bg);
            let next_hover_paint: PaintStyle = style! {
                Paint::Background(next_hover_bg)
                Paint::Radius(Length::Number(next_radius))
            }
            .get_paint();
            handle_hdr_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(header_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle_bg));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover_paint));
                        tree.mark_dirty(header_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(header_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(header_hover_paint));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            UiThemeState::mark_owned(tree, &[header_node]);
            tree.attach_scope(header_node, hdr_theme_scope);
        },
        (),
    );
    let item_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Flex::Shrink(FlexFactor::None)
    };
    if !is_expanded {
        return view! {
            column {
                style: item_wrap_style
                { header_node }
            }
        };
    }
    let copy_payload: String = format_run_copy_payload(record, locale);
    let rid_copy: String = record.get_run_id().clone();
    let on_copy = move |_: &Event| {
        let _: bool = Context::current().copy_to_clipboard(copy_payload.as_str());
        let _: bool = copied_run_id.set(Some(rid_copy.clone()));
    };
    let copy_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let copy_btn: NodeId = view! {
        EuvButton {
            label: if is_copied {
                t(locale, I18N_KEY_CHAT_BTN_COPIED).to_string()
            } else {
                t(locale, I18N_KEY_CHAT_BTN_COPY).to_string()
            }
            tokens: tokens
            outline()
            small()
            style: copy_btn_style
            on_click: on_copy
        }
    };
    let detail_bg: Color = lp.get_card();
    let detail_fg: Color = lp.readable_foreground_with(lp.get_foreground(), detail_bg);
    let detail_muted_fg: Color = lp.readable_foreground_with(lp.get_muted_foreground(), detail_bg);
    let run_dur_str: String = format_run_duration_ms(record.get_duration_ms(), locale);
    let retry_num_str: String = record.get_retry_attempt().to_string();
    let detail_meta: String = t_replace(
        locale,
        I18N_KEY_SCHEDULES_RUN_SUMMARY_HEADER,
        &[
            (I18N_PH_ID, record.get_run_id().as_str()),
            (I18N_PH_START, record.get_started_at().as_str()),
            (I18N_PH_END, record.get_finished_at().as_str()),
            (I18N_PH_DURATION, run_dur_str.as_str()),
            (I18N_PH_RETRY, retry_num_str.as_str()),
        ],
    );
    let detail_meta_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Color(detail_muted_fg)
        Text::Overflow(TextOverflow::Wrap)
        Text::SelectMode(TextSelectMode::SelectAndCopy)
    };
    let detail_hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(6.0))
    };
    let mut detail_children: Vec<NodeId> = vec![view! {
        row {
            style: detail_hdr_style
            text {
                style: detail_meta_style
                { detail_meta }
            }
            { copy_btn }
        }
    }];
    let output_text: &str = record.get_output_preview().trim();
    if !output_text.is_empty() {
        let out_lbl_style: Style = style! {
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(detail_muted_fg)
        };
        let out_body_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Max(Length::Percent(100.0))
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::LineHeight(LineHeight::Number(1.45))
            Text::Color(detail_fg)
            Text::Overflow(TextOverflow::Wrap)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let out_lbl_text: &str = t(locale, I18N_KEY_COMMON_OUTPUT);
        let out_owned: String = output_text.to_string();
        detail_children.push(view! {
            text {
                style: out_lbl_style
                { out_lbl_text }
            }
        });
        detail_children.push(view! {
            text {
                style: out_body_style
                { out_owned }
            }
        });
    }
    if let Some(err_raw) = record.error_ref() {
        let err_trimmed: &str = err_raw.trim();
        if !err_trimmed.is_empty() {
            let err_lbl_style: Style = style! {
                Text::Size(Length::Number(10.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_destructive())
            };
            let err_body_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Max(Length::Percent(100.0))
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(11.5))
                Text::LineHeight(LineHeight::Number(1.45))
                Text::Color(lp.get_destructive())
                Text::Overflow(TextOverflow::Wrap)
                Text::SelectMode(TextSelectMode::SelectAndCopy)
            };
            let err_lbl_text: &str = t(locale, I18N_KEY_STATUS_ERROR);
            let err_owned: String = err_trimmed.to_string();
            detail_children.push(view! {
                text {
                    style: err_lbl_style
                    { err_lbl_text }
                }
            });
            detail_children.push(view! {
                text {
                    style: err_body_style
                    { err_owned }
                }
            });
        }
    }
    if output_text.is_empty()
        && record
            .error_ref()
            .map(|e: &str| e.trim().is_empty())
            .unwrap_or(true)
    {
        let empty_body_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(detail_muted_fg)
        };
        let empty_payload_lbl: &str = t(locale, I18N_KEY_SCHEDULES_EMPTY_RUN_PAYLOAD);
        detail_children.push(view! {
            text {
                style: empty_body_style
                { empty_payload_lbl }
            }
        });
    }
    let detail_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
        Paint::Background(detail_bg)
        Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
        Paint::Radius(Length::Number(row_radius))
    };
    let detail_box: NodeId = view! {
        column {
            style: detail_box_style
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for child in detail_children {
                tree.append_child(detail_box, child);
            }
        },
        (),
    );
    view! {
        column {
            style: item_wrap_style
            { header_node }
            { detail_box }
        }
    }
}

/// Mounts the expanded detailed execution inspector drawer inside a scheduled task card.
///
/// # Arguments
///
/// - `&ScheduledAgentTask` - Scheduled task being inspected.
/// - `&str` - Pre-formatted next due countdown caption.
/// - `&BTreeSet<String>` - Currently expanded run identifier set.
/// - `Option<&str>` - Most recently copied run identifier.
/// - `Signal<BTreeSet<String>>` - Expanded run identifier set signal.
/// - `Signal<Option<String>>` - Copied run identifier signal.
/// - `(AppLocale, ThemeTokens)` - Active UI locale paired with active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted detailed execution inspector container.
#[must_use]
fn mount_task_detail_inspector(
    task: &ScheduledAgentTask,
    next_caption: &str,
    expanded_runs: &BTreeSet<String>,
    copied_run: Option<&str>,
    expanded_run_ids: Signal<BTreeSet<String>>,
    copied_run_id: Signal<Option<String>>,
    (locale, tokens): (AppLocale, ThemeTokens),
) -> NodeId {
    let lp: ThemePalette = tokens.get_palette();
    let lg: ThemeGeometry = tokens.get_geometry();
    let live_state: &str = derive_task_live_state_label(task, locale);
    let last_dur_str: String = if task.get_last_duration_ms() > 0 {
        format_run_duration_ms(task.get_last_duration_ms(), locale)
    } else {
        "-".to_string()
    };
    let thread_suffix: String = match task.dedicated_thread_id_ref() {
        Some(tid) if !tid.trim().is_empty() => format!(
            " · {}",
            t_replace(
                locale,
                I18N_KEY_SCHEDULES_THREAD_SUFFIX,
                &[(I18N_PH_ID, tid)]
            )
        ),
        _ => String::new(),
    };
    let failures_str: String = task.get_consecutive_failures().to_string();
    let timeout_str: String = format_timeout_label(task.effective_timeout_secs());
    let retries_str: String = task.effective_max_retries().to_string();
    let backoff_str: String = task.effective_retry_backoff_secs().to_string();
    let overlap_lbl: &str = localized_overlap_policy(locale, task.get_overlap_policy());
    let status_summary: String = t_replace(
        locale,
        I18N_KEY_SCHEDULES_DETAIL_META,
        &[
            (I18N_PH_STATE, live_state),
            (I18N_PH_NEXT, next_caption),
            (I18N_PH_DURATION, last_dur_str.as_str()),
            (I18N_PH_FAILURES, failures_str.as_str()),
            (I18N_PH_OVERLAP, overlap_lbl),
            (I18N_PH_TIMEOUT, timeout_str.as_str()),
            (I18N_PH_RETRIES, retries_str.as_str()),
            (I18N_PH_BACKOFF, backoff_str.as_str()),
            (I18N_PH_THREAD, thread_suffix.as_str()),
        ],
    );
    let section_lbl_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(lp.get_muted_foreground())
    };
    let summary_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::LineHeight(LineHeight::Number(1.4))
        Text::Color(lp.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
        Text::SelectMode(TextSelectMode::SelectAndCopy)
    };
    let body_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Percent(100.0))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.5))
        Text::LineHeight(LineHeight::Number(1.45))
        Text::Color(lp.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
        Text::SelectMode(TextSelectMode::SelectAndCopy)
    };
    let prompt_lbl: &str = t(locale, I18N_KEY_SCHEDULES_LABEL_PROMPT);
    let mut children: Vec<NodeId> = vec![
        view! {
            text {
                style: summary_text_style
                { status_summary }
            }
        },
        view! {
            text {
                style: section_lbl_style
                { prompt_lbl }
            }
        },
        view! {
            text {
                style: body_text_style
                { task.get_prompt().clone() }
            }
        },
    ];
    let ckpt: &str = task.get_checkpoint_summary().trim();
    if !ckpt.is_empty() {
        let ckpt_owned: String = ckpt.to_string();
        let ckpt_lbl: &str = t(locale, I18N_KEY_SCHEDULES_LABEL_CHECKPOINT);
        children.push(view! {
            text {
                style: section_lbl_style
                { ckpt_lbl }
            }
        });
        children.push(view! {
            text {
                style: body_text_style
                { ckpt_owned }
            }
        });
    }
    let history: &Vec<ScheduledTaskRunRecord> = task.get_run_history();
    let hist_title: String = format!(
        "{} ({})",
        t(locale, I18N_KEY_SCHEDULES_HISTORY_LABEL),
        history.len()
    );
    children.push(view! {
        text {
            style: section_lbl_style
            { hist_title }
        }
    });
    if history.is_empty() {
        let empty_hist_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
        };
        let empty_hist_lbl: &str = t(locale, I18N_KEY_SCHEDULES_EMPTY_RUN_HISTORY);
        children.push(view! {
            text {
                style: empty_hist_style
                { empty_hist_lbl }
            }
        });
    } else {
        for rec in history.iter().rev() {
            let rid: &str = rec.get_run_id().as_str();
            let is_run_open: bool = expanded_runs.contains(rid);
            let is_run_copied: bool = copied_run == Some(rid);
            children.push(mount_run_history_item(
                rec,
                is_run_open,
                is_run_copied,
                expanded_run_ids,
                copied_run_id,
                locale,
                tokens,
            ));
        }
    }
    let inspector_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
        Paint::Background(lp.get_muted())
        Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
        Paint::Radius(Length::Number(lg.get_radius_sm()))
    };
    let inspector_node: NodeId = view! {
        column {
            style: inspector_style
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for child in children {
                tree.append_child(inspector_node, child);
            }
        },
        (),
    );
    inspector_node
}

/// Mounts the minimalist Scheduled Tasks center workbench panel with a 1-line header, collapsible long-run task creator, policy micro-pills, checkpoint summary, and expandable detailed execution inspector.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable Scheduled Tasks panel handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_schedules_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        SchedulesPanel {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the scheduled tasks management panel backing [`SchedulesPanel`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active theme tokens snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
#[must_use]
pub(crate) fn render_schedules_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let creator_open: Signal<bool> = state.get_schedule_creator_open();
    let form_notice: Signal<String> = Signal::new(String::new());
    let timeout_idx_sig: Signal<usize> = Signal::new(SCHED_DEFAULT_TIMEOUT_PRESET_IDX);
    let overlap_idx_sig: Signal<usize> = Signal::new(SCHED_DEFAULT_OVERLAP_PRESET_IDX);
    let retry_idx_sig: Signal<usize> = Signal::new(SCHED_DEFAULT_RETRY_PRESET_IDX);
    let expanded_task_ids: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let expanded_run_ids: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let copied_run_id: Signal<Option<String>> = Signal::new(None);
    let heading_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let sched_loc: AppLocale = state.active_locale_untracked();
    let sched_close_lbl: &str = t(sched_loc, I18N_KEY_EXPLORER_CLOSE);
    let sched_new_lbl: &str = t(sched_loc, I18N_KEY_SCHEDULES_BTN_NEW);
    let build_new_toggle = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let is_open: bool = creator_open.get();
        let on_toggle = move |_: &Event| {
            let _: bool = creator_open.set_if_changed(!is_open);
        };
        let toggle_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let btn: NodeId = if is_open {
            view! {
                EuvButton {
                    label: sched_close_lbl.to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    style: toggle_btn_style
                    on_click: on_toggle
                }
            }
        } else {
            view! {
                EuvButton {
                    label: sched_new_lbl.to_string()
                    tokens: cur_tok
                    small()
                    style: toggle_btn_style
                    on_click: on_toggle
                }
            }
        };
        vec![btn]
    };
    let toggle_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let sched_title: &str = t(sched_loc, I18N_KEY_SCHEDULES_TITLE);
    let header_row: NodeId = view! {
        row {
            style: hdr_row_style
            text {
                style: heading_style
                { sched_title }
            }
            row {
                style: toggle_slot_style
                bind_children: build_new_toggle
            }
        }
    };
    let st_creator: AgentClientState = state.clone();
    let build_creator_drawer = move || -> Vec<NodeId> {
        if !creator_open.get() {
            return Vec::new();
        }
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let name_input: NodeId = view! {
            EuvInput {
                value: st_creator.get_schedule_form_name()
                placeholder: t(sched_loc, I18N_KEY_SCHEDULES_FIELD_NAME_PLACEHOLDER).to_string()
                tokens: cur_tok
            }
        };
        let interval_options: Vec<String> = SCHEDULE_INTERVAL_LABELS
            .iter()
            .map(|s: &&str| (*s).to_string())
            .collect();
        let interval_seg: NodeId = view! {
            EuvSegmented {
                options: interval_options
                selected: st_creator.get_schedule_form_interval_idx()
                tokens: cur_tok
            }
        };
        let timeout_options: Vec<String> = SCHED_TIMEOUT_PRESET_LABELS
            .iter()
            .map(|s: &&str| (*s).to_string())
            .collect();
        let timeout_seg: NodeId = view! {
            EuvSegmented {
                options: timeout_options
                selected: timeout_idx_sig
                tokens: cur_tok
            }
        };
        let overlap_options: Vec<String> = vec![
            t(sched_loc, I18N_KEY_SCHEDULES_OVERLAP_SKIP).to_string(),
            t(sched_loc, I18N_KEY_SCHEDULES_OVERLAP_QUEUE).to_string(),
            t(sched_loc, I18N_KEY_SCHEDULES_OVERLAP_PARALLEL).to_string(),
        ];
        let overlap_seg: NodeId = view! {
            EuvSegmented {
                options: overlap_options
                selected: overlap_idx_sig
                tokens: cur_tok
            }
        };
        let retry_options: Vec<String> = SCHED_RETRY_PRESET_LABELS
            .iter()
            .map(|s: &&str| (*s).to_string())
            .collect();
        let retry_seg: NodeId = view! {
            EuvSegmented {
                options: retry_options
                selected: retry_idx_sig
                tokens: cur_tok
            }
        };
        let interval_group: NodeId = mount_policy_selector_group(
            t(sched_loc, I18N_KEY_SCHEDULES_LABEL_INTERVAL),
            interval_seg,
            SCHED_INTERVAL_SEG_WIDTH_PX,
            cur_tok,
        );
        let timeout_group: NodeId = mount_policy_selector_group(
            t(sched_loc, I18N_KEY_SCHEDULES_LABEL_TIMEOUT),
            timeout_seg,
            SCHED_SEG_WIDTH_TIMEOUT_PX,
            cur_tok,
        );
        let overlap_group: NodeId = mount_policy_selector_group(
            t(sched_loc, I18N_KEY_SCHEDULES_LABEL_OVERLAP),
            overlap_seg,
            SCHED_SEG_WIDTH_OVERLAP_PX,
            cur_tok,
        );
        let retry_group: NodeId = mount_policy_selector_group(
            t(sched_loc, I18N_KEY_SCHEDULES_LABEL_RETRIES),
            retry_seg,
            SCHED_SEG_WIDTH_RETRIES_PX,
            cur_tok,
        );
        let st_add: AgentClientState = st_creator.clone();
        let notice_add: Signal<String> = form_notice;
        let on_add = move |_: &Event| match st_add.add_scheduled_task_from_form() {
            Ok(created) => {
                let t_idx: usize = timeout_idx_sig.get_untracked();
                let o_idx: usize = overlap_idx_sig.get_untracked();
                let r_idx: usize = retry_idx_sig.get_untracked();
                let chosen_timeout: u64 = SCHED_TIMEOUT_PRESET_SECS
                    .get(t_idx)
                    .copied()
                    .unwrap_or(SCHEDULE_TIMEOUT_DEFAULT_SECS);
                let chosen_overlap: ScheduleOverlapPolicy =
                    ScheduleOverlapPolicy::from_index(o_idx);
                let chosen_retries: u32 = SCHED_RETRY_PRESET_COUNTS
                    .get(r_idx)
                    .copied()
                    .unwrap_or(SCHEDULE_MAX_RETRIES_DEFAULT);
                let created_id: String = created.get_id().clone();
                let mut tasks: Vec<ScheduledAgentTask> =
                    st_add.get_scheduled_tasks().get_untracked();
                if let Some(entry) = tasks
                    .iter_mut()
                    .find(|item: &&mut ScheduledAgentTask| item.get_id().as_str() == created_id)
                {
                    let _: &mut ScheduledAgentTask = entry
                        .set_timeout_secs(ScheduledAgentTask::clamp_timeout_secs(chosen_timeout))
                        .set_overlap_policy(chosen_overlap)
                        .set_max_retries(ScheduledAgentTask::clamp_max_retries(chosen_retries))
                        .set_retry_backoff_secs(SCHEDULE_RETRY_BACKOFF_DEFAULT_SECS);
                }
                st_add.commit_scheduled_tasks(tasks);
                let interval_str: String =
                    I18nLabels::format_schedule_interval(sched_loc, created.get_interval_secs());
                let timeout_str: String = format_timeout_label(chosen_timeout);
                let retries_str: String = chosen_retries.to_string();
                let overlap_lbl: &str = localized_overlap_policy(sched_loc, chosen_overlap);
                let _: bool = notice_add.set(t_replace(
                    sched_loc,
                    I18N_KEY_SCHEDULES_MSG_ADDED,
                    &[
                        (I18N_PH_NAME, created.get_name().as_str()),
                        (I18N_PH_INTERVAL, interval_str.as_str()),
                        (I18N_PH_OVERLAP, overlap_lbl),
                        (I18N_PH_TIMEOUT, timeout_str.as_str()),
                        (I18N_PH_RETRIES, retries_str.as_str()),
                    ],
                ));
                let _: bool = creator_open.set_if_changed(false);
            }
            Err(err_msg) => {
                let _: bool = notice_add.set(err_msg);
            }
        };
        let add_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let add_btn: NodeId = view! {
            EuvButton {
                label: t(sched_loc, I18N_KEY_SCHEDULES_BTN_ADD).to_string()
                tokens: cur_tok
                ghost()
                small()
                style: add_btn_style
                on_click: on_add
            }
        };
        let prompt_input: NodeId = view! {
            EuvInput {
                value: st_creator.get_schedule_form_prompt()
                placeholder: t(sched_loc, I18N_KEY_SCHEDULES_FIELD_PROMPT_PLACEHOLDER).to_string()
                tokens: cur_tok
                trailing: add_btn
            }
        };
        let policy_grid: NodeId = EuvResponsiveGrid::new(cur_tok)
            .cols_compact(1)
            .cols_medium(2)
            .cols_expanded(2)
            .gap(SPACE_SM)
            .children(vec![
                interval_group,
                timeout_group,
                overlap_group,
                retry_group,
            ])
            .mount();
        let name_wrap_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(140.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        let prompt_wrap_style: Style = style! {
            Flex::Grow(FlexFactor::Number(1.6))
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(160.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        let fields_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let hint_style: Style = style! {
            Text::Size(Length::Number(11.5))
            Text::Color(cp.get_muted_foreground())
            Width::Size(Length::Percent(100.0))
            Text::Overflow(TextOverflow::Wrap)
        };
        let creator_card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(cp.get_card())
            Paint::Border(Border::new(cg.get_border_width(), cp.get_border()))
            Paint::Radius(Length::Number(cg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let create_sub_lbl: &str = t(sched_loc, I18N_KEY_SCHEDULES_SEC_CREATE_SUB);
        let card: NodeId = view! {
            column {
                style: creator_card_style
                row {
                    style: fields_row_style
                    column {
                        style: name_wrap_style
                        { name_input }
                    }
                    column {
                        style: prompt_wrap_style
                        { prompt_input }
                    }
                }
                { policy_grid }
                text {
                    style: hint_style
                    { create_sub_lbl }
                }
            }
        };
        vec![card]
    };
    let creator_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let build_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let msg: String = form_notice.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let notice_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(cur_tok.get_palette().get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
        };
        let node: NodeId = view! {
            text {
                style: notice_style
                { msg }
            }
        };
        vec![node]
    };
    let notice_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let tasks_sig: Signal<Vec<ScheduledAgentTask>> = state.get_scheduled_tasks();
    let st_list: AgentClientState = state.clone();
    let build_task_cards = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = cur_tok.get_palette();
        let lg: ThemeGeometry = cur_tok.get_geometry();
        let tasks: Vec<ScheduledAgentTask> = tasks_sig.get();
        let expanded_tasks: BTreeSet<String> = expanded_task_ids.get();
        let expanded_runs: BTreeSet<String> = expanded_run_ids.get();
        let copied_run: Option<String> = copied_run_id.get();
        if tasks.is_empty() {
            let empty_node: NodeId = view! {
                EuvEmpty {
                    title: t(sched_loc, I18N_KEY_SCHEDULES_EMPTY).to_string()
                    description: t(sched_loc, I18N_KEY_SCHEDULES_EMPTY_DESC).to_string()
                    tokens: cur_tok
                }
            };
            return vec![empty_node];
        }
        let now_epoch: u64 = current_epoch_secs();
        let mut cards: Vec<NodeId> = Vec::with_capacity(tasks.len());
        for task in tasks.iter() {
            let is_enabled: bool = task.get_enabled();
            let status_badge: NodeId = view! {
                EuvBadge {
                    label: if is_enabled {
                        t(sched_loc, I18N_KEY_SCHEDULES_BADGE_ACTIVE).to_string()
                    } else {
                        t(sched_loc, I18N_KEY_SCHEDULES_BADGE_PAUSED).to_string()
                    }
                    tone: if is_enabled {
                        EuvTone::Success
                    } else {
                        EuvTone::Neutral
                    }
                    tokens: cur_tok
                }
            };
            let interval_badge: NodeId = view! {
                EuvBadge {
                    label: I18nLabels::format_schedule_interval(sched_loc, task.get_interval_secs())
                    tone: EuvTone::Primary
                    tokens: cur_tok
                }
            };
            let overlap_pill: NodeId = view! {
                EuvBadge {
                    label: localized_overlap_policy(sched_loc, task.get_overlap_policy()).to_string()
                    tone: EuvTone::Neutral
                    tokens: cur_tok
                }
            };
            let timeout_pill: NodeId = view! {
                EuvBadge {
                    label: format!("T {}", format_timeout_label(task.effective_timeout_secs()))
                    tone: EuvTone::Neutral
                    tokens: cur_tok
                }
            };
            let retry_cnt_str: String = task.effective_max_retries().to_string();
            let retry_pill: NodeId = view! {
                EuvBadge {
                    label: t_replace(
                        sched_loc,
                        I18N_KEY_SCHEDULES_CHIP_RETRIES,
                        &[(I18N_PH_COUNT, retry_cnt_str.as_str())],
                    )
                    tone: EuvTone::Neutral
                    tokens: cur_tok
                }
            };
            let tid_run: String = task.get_id().clone();
            let st_run: AgentClientState = st_list.clone();
            let on_run = move |_: &Event| {
                let _: bool = st_run.run_scheduled_task_now(&tid_run);
            };
            let card_btn_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Shrink(FlexFactor::None)
            };
            let run_btn: NodeId = view! {
                EuvButton {
                    label: t(sched_loc, I18N_KEY_SCHEDULES_BTN_RUN).to_string()
                    tokens: cur_tok
                    small()
                    style: card_btn_style
                    on_click: on_run
                }
            };
            let tid_toggle: String = task.get_id().clone();
            let st_toggle: AgentClientState = st_list.clone();
            let on_toggle = move |_: &Event| {
                st_toggle.toggle_scheduled_task(&tid_toggle);
            };
            let toggle_btn: NodeId = view! {
                EuvButton {
                    label: if is_enabled {
                        t(sched_loc, I18N_KEY_SCHEDULES_BTN_PAUSE).to_string()
                    } else {
                        t(sched_loc, I18N_KEY_SCHEDULES_BTN_RESUME).to_string()
                    }
                    tokens: cur_tok
                    outline()
                    small()
                    style: card_btn_style
                    on_click: on_toggle
                }
            };
            let tid_details: String = task.get_id().clone();
            let is_details_open: bool = expanded_tasks.contains(tid_details.as_str());
            let run_history_len: usize = task.get_run_history().len();
            let details_label: String = if is_details_open {
                t(sched_loc, I18N_KEY_SCHEDULES_BTN_HIDE_FULL).to_string()
            } else if run_history_len > 0 {
                let len_str: String = run_history_len.to_string();
                t_replace(
                    sched_loc,
                    I18N_KEY_SCHEDULES_RUNS_HEADING,
                    &[(I18N_PH_COUNT, len_str.as_str())],
                )
            } else {
                t(sched_loc, I18N_KEY_SCHEDULES_BTN_DETAILS).to_string()
            };
            let on_toggle_details = move |_: &Event| {
                let mut next_set: BTreeSet<String> = expanded_task_ids.get_untracked();
                if next_set.contains(tid_details.as_str()) {
                    let _: bool = next_set.remove(tid_details.as_str());
                } else {
                    let _: bool = next_set.insert(tid_details.clone());
                }
                let _: bool = expanded_task_ids.set(next_set);
            };
            let details_btn: NodeId = view! {
                EuvButton {
                    label: details_label
                    tokens: cur_tok
                    outline()
                    small()
                    style: card_btn_style
                    on_click: on_toggle_details
                }
            };
            let tid_del: String = task.get_id().clone();
            let st_del: AgentClientState = st_list.clone();
            let on_del = move |_: &Event| {
                st_del.delete_scheduled_task(&tid_del);
            };
            let del_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Trash,
                t(sched_loc, I18N_KEY_SCHEDULES_BTN_DELETE),
                SHELL_ICON_BTN_SM_PX,
                cur_tok,
                on_del,
            );
            let title_style: Style = style! {
                Text::Size(Length::Number(13.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let prompt_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Color(lp.get_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let next_caption: String = if !is_enabled {
                t(sched_loc, I18N_KEY_SCHEDULES_BADGE_PAUSED).to_string()
            } else {
                let rem: u64 = task.get_next_run_epoch_secs().saturating_sub(now_epoch);
                if rem == 0 {
                    t(sched_loc, I18N_KEY_SCHEDULES_LABEL_DUE_NOW).to_string()
                } else if rem >= 60 {
                    let mins_str: String = (rem / 60).to_string();
                    let secs_str: String = (rem % 60).to_string();
                    t_replace(
                        sched_loc,
                        I18N_KEY_SCHEDULES_NEXT_IN_MS,
                        &[
                            (I18N_PH_MINS, mins_str.as_str()),
                            (I18N_PH_SECS, secs_str.as_str()),
                        ],
                    )
                } else {
                    let secs_str: String = rem.to_string();
                    t_replace(
                        sched_loc,
                        I18N_KEY_SCHEDULES_NEXT_IN_S,
                        &[(I18N_PH_SECS, secs_str.as_str())],
                    )
                }
            };
            let duration_segment: String = if task.get_last_duration_ms() > 0 {
                format!(
                    " · {}",
                    format_run_duration_ms(task.get_last_duration_ms(), sched_loc)
                )
            } else {
                String::new()
            };
            let failure_segment: String = if task.get_consecutive_failures() > 0 {
                let fail_str: String = task.get_consecutive_failures().to_string();
                format!(
                    " · {}",
                    t_replace(
                        sched_loc,
                        I18N_KEY_SCHEDULES_FAIL_SUFFIX,
                        &[(I18N_PH_COUNT, fail_str.as_str())],
                    )
                )
            } else {
                String::new()
            };
            let runs_str: String = task.get_run_count().to_string();
            let meta_text: String = t_replace(
                sched_loc,
                I18N_KEY_SCHEDULES_CARD_META,
                &[
                    (I18N_PH_RUNS, runs_str.as_str()),
                    (I18N_PH_LAST, task.get_last_run_at().as_str()),
                    (I18N_PH_DURATION, duration_segment.as_str()),
                    (I18N_PH_NEXT, next_caption.as_str()),
                    (I18N_PH_STATE, task.get_last_status().as_str()),
                    (I18N_PH_FAILS, failure_segment.as_str()),
                ],
            );
            let meta_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let left_info_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(6.0))
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
            };
            let right_actions_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let top_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let pills_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(6.0))
            };
            let mut extra_rows: Vec<NodeId> = Vec::new();
            let checkpoint_text: &str = task.get_checkpoint_summary().trim();
            if !checkpoint_text.is_empty() && !is_details_open {
                let ckpt_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.5))
                    Text::Color(lp.get_muted_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                };
                let ckpt_line: String = t_replace(
                    sched_loc,
                    I18N_KEY_SCHEDULES_CHECKPOINT_LINE,
                    &[(I18N_PH_TEXT, checkpoint_text)],
                );
                let ckpt_node: NodeId = view! {
                    text {
                        style: ckpt_style
                        { ckpt_line }
                    }
                };
                extra_rows.push(ckpt_node);
            }
            if is_details_open {
                extra_rows.push(mount_task_detail_inspector(
                    task,
                    next_caption.as_str(),
                    &expanded_runs,
                    copied_run.as_deref(),
                    expanded_run_ids,
                    copied_run_id,
                    (sched_loc, cur_tok),
                ));
            }
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(4.0))
                Space::Padding(Edges::new(10.0, SPACE_MD, 10.0, SPACE_MD))
                Paint::Background(lp.get_card())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(lg.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let extra_col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(4.0))
            };
            let extra_col: NodeId = view! {
                column {
                    style: extra_col_style
                }
            };
            let card_ctx: Context = Context::current();
            card_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for extra in extra_rows {
                        tree.append_child(extra_col, extra);
                    }
                },
                (),
            );
            let card_node: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: top_row_style
                        row {
                            style: left_info_style
                            text {
                                style: title_style
                                { task.get_name().clone() }
                            }
                        }
                        row {
                            style: right_actions_style
                            { details_btn }
                            { run_btn }
                            { toggle_btn }
                            { del_btn }
                        }
                    }
                    row {
                        style: pills_row_style
                        { interval_badge }
                        { status_badge }
                        { overlap_pill }
                        { timeout_pill }
                        { retry_pill }
                    }
                    text {
                        style: prompt_style
                        { task.get_prompt().clone() }
                    }
                    text {
                        style: meta_style
                        { meta_text }
                    }
                    { extra_col }
                }
            };
            cards.push(card_node);
        }
        cards
    };
    let list_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_vp_w: f32 = vp_sig.get_untracked().get_width();
    let compute_pad: fn(SafeAreaInsets, f32) -> Edges =
        |safe: SafeAreaInsets, vp_w: f32| -> Edges {
            let side: f32 = if vp_w < 600.0 { SPACE_SM } else { SPACE_MD };
            Edges::new(
                side,
                side + safe.get_right().max(0.0),
                SPACE_MD + safe.get_bottom().max(0.0),
                side + safe.get_left().max(0.0),
            )
        };
    let inner_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(CENTER_READING_MAX_WIDTH_PX))
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(compute_pad(init_safe, init_vp_w))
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
    let mut inner_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: inner_col
                style: inner_col_style
                { header_row }
                column {
                    style: creator_host_style
                    bind_children: build_creator_drawer
                }
                column {
                    style: notice_host_style
                    bind_children: build_notice
                }
                column {
                    style: list_col_style
                    bind_children: build_task_cards
                }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let vp_w: f32 = vp_sig.get().get_width();
            let next_pad: Edges = compute_pad(safe, vp_w);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(inner_col) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(inner_col, DIRTY_LAYOUT | DIRTY_PAINT);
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
