use super::*;

/// Maps a [`PermissionMode`] to its 3-tier approval selector index (`0 = Ask`, `1 = Auto`, `2 = YOLO`), mapping legacy `AcceptEdits` cleanly to `Auto`.
///
/// # Arguments
///
/// - `PermissionMode` - Current runtime permission mode.
///
/// # Returns
///
/// - `usize` - Segmented tier index in `0..3`.
#[must_use]
fn term_approval_tier_index(mode: PermissionMode) -> usize {
    match mode {
        PermissionMode::AskAlways => 0,
        PermissionMode::Yolo => 2,
        PermissionMode::AutoSafe | PermissionMode::AcceptEdits | PermissionMode::PlanReadOnly => 1,
    }
}

/// Maps a 3-tier approval selector index (`0..3`) back to its concrete non-Plan [`PermissionMode`].
///
/// # Arguments
///
/// - `usize` - Segmented tier index (`0 = Ask`, `1 = Auto`, `2 = YOLO`).
///
/// # Returns
///
/// - `PermissionMode` - Corresponding approval tier mode.
#[must_use]
fn term_index_to_approval_mode(idx: usize) -> PermissionMode {
    match idx {
        0 => PermissionMode::AskAlways,
        2 => PermissionMode::Yolo,
        _ => PermissionMode::AutoSafe,
    }
}

/// Normalizes any non-Plan [`PermissionMode`] into one of the 3 canonical approval tiers (`AskAlways`, `AutoSafe`, or `Yolo`).
///
/// # Arguments
///
/// - `PermissionMode` - Input permission mode.
///
/// # Returns
///
/// - `PermissionMode` - Canonical approval tier mode.
#[must_use]
fn term_sanitize_approval_mode(mode: PermissionMode) -> PermissionMode {
    match mode {
        PermissionMode::AskAlways => PermissionMode::AskAlways,
        PermissionMode::Yolo => PermissionMode::Yolo,
        PermissionMode::AutoSafe | PermissionMode::AcceptEdits | PermissionMode::PlanReadOnly => {
            PermissionMode::AutoSafe
        }
    }
}

/// Returns whether a [`LogLevel`] matches the selected level filter chip (`0 = All`, `1 = Info`, `2 = Warn`, `3 = Error`).
///
/// # Arguments
///
/// - `LogLevel` - Severity level of a log entry.
/// - `usize` - Active level filter index.
///
/// # Returns
///
/// - `bool` - `true` when the entry should remain visible.
#[must_use]
fn term_level_matches_filter(level: LogLevel, filter_idx: usize) -> bool {
    match filter_idx {
        1 => level == LogLevel::Info,
        2 => level == LogLevel::Warn,
        3 => level == LogLevel::Error,
        _ => true,
    }
}

/// Checks whether text contains a lowercased needle while retaining Unicode lowercasing semantics.
///
/// # Arguments
///
/// - `&str` - Text to search.
/// - `&str` - Non-empty lowercased trimmed search query.
///
/// # Returns
///
/// - `bool` - `true` when the original Unicode-aware lowercase text contains the needle.
#[must_use]
fn term_contains_needle(text: &str, needle_lower: &str) -> bool {
    if text.is_ascii() {
        return needle_lower.is_empty()
            || text
                .as_bytes()
                .windows(needle_lower.len())
                .any(|window: &[u8]| window.eq_ignore_ascii_case(needle_lower.as_bytes()));
    }
    text.to_lowercase().contains(needle_lower)
}

/// Checks whether the formatted entry ID contains the lowercased search needle.
///
/// # Arguments
///
/// - `u64` - Monotonic entry identifier.
/// - `&str` - Non-empty lowercased trimmed search query.
///
/// # Returns
///
/// - `bool` - `true` when `#id` contains the needle.
#[must_use]
fn term_id_matches_query(id: u64, needle_lower: &str) -> bool {
    if needle_lower == "#" {
        return true;
    }
    let digits: &str = needle_lower.strip_prefix('#').unwrap_or(needle_lower);
    if digits.is_empty() || !digits.bytes().all(|byte: u8| byte.is_ascii_digit()) {
        return false;
    }
    let mut stack_buf: [u8; 24] = [0u8; 24];
    let mut pos: usize = stack_buf.len();
    let mut n: u64 = id;
    if n == 0 {
        pos -= 1;
        stack_buf[pos] = b'0';
    } else {
        while n > 0 && pos > 1 {
            pos -= 1;
            stack_buf[pos] = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
    pos -= 1;
    stack_buf[pos] = b'#';
    let id_slice: &str = from_utf8(&stack_buf[pos..]).unwrap_or("");
    id_slice.contains(needle_lower)
}

/// Checks whether a [`LogEntry`] matches the active case-insensitive substring filter across message, source, timestamp, and entry ID.
///
/// # Arguments
///
/// - `&LogEntry` - Structured log record.
/// - `&str` - Lowercased trimmed search query.
///
/// # Returns
///
/// - `bool` - `true` when the query is empty or matches any indexed field.
#[must_use]
fn term_entry_matches_query(entry: &LogEntry, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    term_contains_needle(entry.get_message(), needle_lower)
        || term_contains_needle(entry.get_source(), needle_lower)
        || term_contains_needle(entry.get_timestamp(), needle_lower)
        || term_id_matches_query(entry.get_id(), needle_lower)
}

/// Clones only the newest capped matching log rows for node construction.
///
/// # Arguments
///
/// - `Signal<Vec<LogEntry>>` - Tracked structured log history.
/// - `usize` - Active level filter index.
/// - `&str` - Lowercased trimmed search query.
///
/// # Returns
///
/// - `(usize, Vec<LogEntry>)` - Total history length and newest-first visible rows.
#[must_use]
fn term_visible_log_rows(
    logs_sig: Signal<Vec<LogEntry>>,
    active_filter: usize,
    needle_lower: &str,
) -> (usize, Vec<LogEntry>) {
    logs_sig.with_ref(|entries: &Vec<LogEntry>| {
        let rows: Vec<LogEntry> = entries
            .iter()
            .rev()
            .filter(|entry: &&LogEntry| {
                term_level_matches_filter(entry.get_level(), active_filter)
                    && term_entry_matches_query(entry, needle_lower)
            })
            .take(TERM_MAX_RENDERED_LOGS)
            .cloned()
            .collect();
        (entries.len(), rows)
    })
}

/// Collapses embedded newlines and tabs into spaces for crisp single-line collapsed log previews.
///
/// # Arguments
///
/// - `&str` - Complete untruncated log message.
///
/// # Returns
///
/// - `String` - Normalized single-line preview string.
#[must_use]
fn term_single_line_preview(message: &str) -> String {
    let mut out: String = String::with_capacity(message.len().min(256));
    let mut prev_space: bool = false;
    for ch in message.chars() {
        if ch == '\n' || ch == '\r' || ch == '\t' {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            prev_space = ch == ' ';
            out.push(ch);
        }
    }
    out
}

/// Resolves the theme-tokenized accent bar color corresponding to a [`LogLevel`].
///
/// # Arguments
///
/// - `LogLevel` - Entry severity level.
/// - `ThemePalette` - Active theme palette.
///
/// # Returns
///
/// - `Color` - Accent color for the expanded entry left rail.
#[must_use]
fn term_level_accent_color(level: LogLevel, pal: ThemePalette) -> Color {
    let (_, tone): (&'static str, EuvTone) = EuvLogViewer::log_level_meta(level);
    let (tone_bg, _): (Color, Color) = tone.colors(pal);
    match level {
        LogLevel::Trace | LogLevel::Debug => pal.get_border(),
        LogLevel::Info => pal.get_primary(),
        LogLevel::Warn | LogLevel::Error | LogLevel::Custom(_) => tone_bg,
    }
}

/// Formats a complete structured log entry with metadata and untruncated message body for clipboard copy.
///
/// # Arguments
///
/// - `&LogEntry` - Structured log record to serialize.
///
/// # Returns
///
/// - `String` - Multi-line plain-text clipboard payload.
#[must_use]
fn term_format_copy_payload(entry: &LogEntry) -> String {
    let (lvl_lbl, _): (&'static str, EuvTone) = EuvLogViewer::log_level_meta(entry.get_level());
    let src: &str = if entry.get_source().is_empty() {
        TERM_FALLBACK_SOURCE
    } else {
        entry.get_source().as_str()
    };
    format!(
        "#{} · {} · {} · {}\n{}",
        entry.get_id(),
        entry.get_timestamp(),
        src,
        lvl_lbl,
        entry.get_message()
    )
}

/// Mounts a compact theme-tokenized pill button with hover feedback that preserves foreground and border tokens.
///
/// # Arguments
///
/// - `&str` - Visible pill text label.
/// - `&str` - Accessibility label describing the button action.
/// - `bool` - Whether the pill is rendered in its active/selected visual state.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler.
///
/// # Returns
///
/// - `NodeId` - Mounted pill button handle.
#[must_use]
fn mount_term_pill_button<F>(
    label: &str,
    a11y_text: &str,
    active: bool,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let idle_bg: Color = if active {
        pal.get_accent()
    } else {
        pal.get_card()
    };
    let hover_bg: Color = if active {
        ThemeTokens::blend_over(pal.get_primary().with_alpha(32), pal.get_accent())
    } else {
        pal.get_muted()
    };
    let base_fg: Color = if active {
        pal.readable_foreground_with(pal.get_foreground(), idle_bg)
    } else {
        pal.readable_foreground_with(pal.get_muted_foreground(), idle_bg)
    };
    let border_color: Color = pal.get_border();
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(base_fg)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(TERM_PILL_HEIGHT))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::symmetric(0.0, 10.0))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let lbl_owned: String = label.to_string();
    let a11y_owned: String = a11y_text.to_string();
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
    let ctx: Context = Context::current();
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

/// Mounts the orthogonal `Plan (Read-Only)` toggle pill with a live theme-remapped status dot.
///
/// # Arguments
///
/// - `bool` - Whether `PermissionMode::PlanReadOnly` is currently active.
/// - `AppLocale` - Active UI locale.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler toggling read-only plan mode.
///
/// # Returns
///
/// - `NodeId` - Mounted Plan (Read-Only) toggle pill handle.
#[must_use]
fn mount_plan_readonly_pill<F>(
    is_active: bool,
    locale: AppLocale,
    tokens: ThemeTokens,
    on_toggle: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let idle_bg: Color = if is_active {
        ThemeTokens::blend_over(pal.get_primary().with_alpha(28), pal.get_card())
    } else {
        pal.get_card()
    };
    let hover_bg: Color = if is_active {
        ThemeTokens::blend_over(pal.get_primary().with_alpha(44), pal.get_card())
    } else {
        pal.get_muted()
    };
    let border_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_border()
    };
    let fg_color: Color = if is_active {
        pal.readable_foreground_with(pal.get_foreground(), idle_bg)
    } else {
        pal.readable_foreground_with(pal.get_muted_foreground(), idle_bg)
    };
    let dot_base_color: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_muted_foreground().with_alpha(150)
    };
    let dot_style: Style = style! {
        Width::Size(Length::Number(TERM_PLAN_DOT_PX))
        Height::Size(Length::Number(TERM_PLAN_DOT_PX))
        Interact::PointerEvents(PointerEvents::None)
        Flex::Shrink(FlexFactor::None)
    };
    let paint_dot = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fill: Color = UiThemeState::remap_color(dot_base_color, tokens, live_tok);
        let radius: f32 = bounds.get_width().min(bounds.get_height()) * 0.5;
        let center: Point = Point::new(
            bounds.get_x() + bounds.get_width() * 0.5,
            bounds.get_y() + bounds.get_height() * 0.5,
        );
        dl.push(DrawCommand::Circle {
            center,
            radius,
            color: fill,
        });
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_color)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(TERM_PILL_HEIGHT))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::symmetric(0.0, 11.0))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: t(locale, I18N_KEY_TERMINAL_A11Y_PLAN_READONLY).to_string()
            on_click: on_toggle
            canvas {
                style: dot_style
                painter: paint_dot
            }
            text {
                style: lbl_style
                { t(locale, I18N_KEY_APPROVAL_PLAN_READONLY).to_string() }
            }
        }
    };
    let ctx: Context = Context::current();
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

/// Mounts one clickable terminal log row whose expand/collapse and copy states react locally via fine-grained per-row memos without tearing down sibling rows.
///
/// # Arguments
///
/// - `usize` - Visual row index for zebra striping.
/// - `&LogEntry` - Structured log record.
/// - `(Signal<BTreeSet<u64>>, Signal<Option<u64>>)` - Shared expanded-ID set and copied-ID signals.
/// - `AppLocale` - Active UI locale.
/// - `ThemeTokens` - Active theme tokens.
///
/// # Returns
///
/// - `NodeId` - Retained expandable log row node.
#[must_use]
fn mount_expandable_log_row(
    vis_idx: usize,
    entry: &LogEntry,
    signals: (Signal<BTreeSet<u64>>, Signal<Option<u64>>),
    locale: AppLocale,
    tokens: ThemeTokens,
) -> NodeId {
    let (expanded_ids, copied_id): (Signal<BTreeSet<u64>>, Signal<Option<u64>>) = signals;
    let pal: ThemePalette = tokens.get_palette();
    let entry_id: u64 = entry.get_id();
    let row_expanded: Memo<bool> =
        Memo::new(move || expanded_ids.with_ref(|set: &BTreeSet<u64>| set.contains(&entry_id)));
    let row_copied: Memo<bool> = Memo::new(move || copied_id.get() == Some(entry_id));
    let initial_expanded: bool = ReactiveRuntime::untracked(|| row_expanded.get());
    let (lvl_lbl, lvl_tone): (&'static str, EuvTone) =
        EuvLogViewer::log_level_meta(entry.get_level());
    let (badge_raw_bg, badge_raw_fg): (Color, Color) = lvl_tone.colors(pal);
    let card_bg: Color = pal.get_card();
    let collapsed_bg: Color = if vis_idx.is_multiple_of(2) {
        card_bg
    } else {
        ThemeTokens::blend_over(pal.get_muted().with_alpha(64), card_bg)
    };
    let expanded_bg: Color = ThemeTokens::blend_over(pal.get_accent().with_alpha(90), card_bg);
    let idle_bg: Color = if initial_expanded {
        expanded_bg
    } else {
        collapsed_bg
    };
    let hover_bg: Color = ThemeTokens::blend_over(pal.get_accent().with_alpha(130), card_bg);
    let badge_bg: Color = ThemeTokens::blend_over(badge_raw_bg, idle_bg);
    let badge_fg: Color =
        if ThemeTokens::contrast_ratio(badge_raw_fg, badge_bg) >= CONTRAST_MIN_TEXT {
            badge_raw_fg
        } else {
            pal.readable_foreground_with(badge_raw_fg, badge_bg)
        };
    let row_fg: Color = pal.readable_foreground_with(pal.get_foreground(), idle_bg);
    let muted_fg: Color = pal.readable_foreground_with(pal.get_muted_foreground(), idle_bg);
    let chev_base_fg: Color = muted_fg;
    let chev_style: Style = style! {
        Width::Size(Length::Number(TERM_CHEVRON_PX))
        Height::Size(Length::Number(TERM_CHEVRON_PX))
        Interact::PointerEvents(PointerEvents::None)
        Flex::Shrink(FlexFactor::None)
    };
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fg: Color = UiThemeState::remap_color(chev_base_fg, tokens, live_tok);
        let is_exp_now: bool = ReactiveRuntime::untracked(|| row_expanded.get());
        EuvIcon::draw_disclosure_chevron(is_exp_now, bounds, dl, fg);
    };
    let chev_node: NodeId = view! {
        canvas {
            style: chev_style
            painter: paint_chev
        }
    };
    let ts_style: Style = style! {
        Width::Size(Length::Number(66.0))
        Flex::Shrink(FlexFactor::None)
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Color(muted_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let badge_style: Style = style! {
        Width::Size(Length::Number(48.0))
        Height::Size(Length::Number(18.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(badge_bg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let badge_txt_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(9.5))
        Text::Weight(FontWeight::Bold)
        Text::Color(badge_fg)
        Text::Align(TextAlign::Center)
        Text::Overflow(TextOverflow::Clip)
        Interact::PointerEvents(PointerEvents::None)
    };
    let src_text: String = if entry.get_source().is_empty() {
        TERM_FALLBACK_SOURCE.to_string()
    } else {
        entry.get_source().clone()
    };
    let src_style: Style = style! {
        Width::Size(Length::Number(88.0))
        Flex::Shrink(FlexFactor::None)
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(muted_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let preview_text: String = term_single_line_preview(entry.get_message().as_str());
    let msg_preview_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(12.0))
        Text::Color(row_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(TERM_LOG_ROW_HEIGHT))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(8.0))
        Space::Padding(Edges::symmetric(0.0, 10.0))
        Paint::Background(idle_bg)
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let header_hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
    }
    .get_paint();
    let a11y_prefix: &str = if initial_expanded {
        t(locale, I18N_KEY_TERMINAL_A11Y_ROW_COLLAPSE)
    } else {
        t(locale, I18N_KEY_TERMINAL_A11Y_ROW_EXPAND)
    };
    let a11y_row: String = format!("{a11y_prefix} #{entry_id}");
    let on_toggle_row = move |_: &Event| {
        let _: bool = expanded_ids.update(|set: &mut BTreeSet<u64>| {
            if set.contains(&entry_id) {
                let _: bool = set.remove(&entry_id);
            } else {
                let _: bool = set.insert(entry_id);
            }
            true
        });
    };
    let ts_owned: String = entry.get_timestamp().clone();
    let lvl_owned: String = lvl_lbl.to_string();
    let header_node: NodeId = view! {
        row {
            style: header_style
            role: A11yRole::Button
            a11y_label: a11y_row
            on_click: on_toggle_row
            { chev_node }
            text {
                style: ts_style
                { ts_owned }
            }
            row {
                style: badge_style
                text {
                    style: badge_txt_style
                    { lvl_owned }
                }
            }
            text {
                style: src_style
                { src_text.clone() }
            }
            text {
                style: msg_preview_style
                { preview_text }
            }
        }
    };
    let ctx: Context = Context::current();
    let scene_hdr: SceneHandle = ctx.get_scene().clone();
    scene_hdr.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(header_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(header_hover_paint));
            }
        },
        (),
    );
    let detail_entry_ts: String = entry.get_timestamp().clone();
    let detail_entry_src: String = src_text;
    let detail_entry_msg: String = entry.get_message().clone();
    let detail_entry_lvl: LogLevel = entry.get_level();
    let copy_payload_shared: String = term_format_copy_payload(entry);
    let build_detail_slot = move || -> Vec<NodeId> {
        if !row_expanded.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let live_pal: ThemePalette = live_tok.get_palette();
        let live_card_bg: Color = live_pal.get_card();
        let detail_bg: Color =
            ThemeTokens::blend_over(live_pal.get_muted().with_alpha(150), live_card_bg);
        let detail_fg: Color =
            live_pal.readable_foreground_with(live_pal.get_foreground(), detail_bg);
        let detail_muted_fg: Color =
            live_pal.readable_foreground_with(live_pal.get_muted_foreground(), detail_bg);
        let accent_color: Color = term_level_accent_color(detail_entry_lvl, live_pal);
        let accent_bar_style: Style = style! {
            Width::Size(Length::Number(2.5))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Stretch)
            Paint::Background(accent_color)
            Paint::Radius(Length::Number(RADIUS_PILL))
        };
        let meta_text: String = format!(
            "#{} · {} · {} · {}",
            entry_id, detail_entry_ts, detail_entry_src, lvl_lbl
        );
        let meta_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(detail_muted_fg)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let copy_payload_btn: String = copy_payload_shared.clone();
        let build_copy_btn = move || -> Vec<NodeId> {
            let is_copied_now: bool = row_copied.get();
            let copy_lbl: &str = if is_copied_now {
                t(locale, I18N_KEY_CHAT_BTN_COPIED)
            } else {
                t(locale, I18N_KEY_CHAT_BTN_COPY)
            };
            let copy_payload_click: String = copy_payload_btn.clone();
            let on_copy = move |_: &Event| {
                let copy_ctx: Context = Context::current();
                let _: bool = copy_ctx.copy_to_clipboard(copy_payload_click.as_str());
                let _: bool = copied_id.set_if_changed(Some(entry_id));
            };
            vec![mount_term_pill_button(
                copy_lbl,
                t(locale, I18N_KEY_TERMINAL_A11Y_COPY_ENTRY),
                is_copied_now,
                live_tok,
                on_copy,
            )]
        };
        let copy_slot_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
        };
        let copy_slot: NodeId = view! {
            row {
                style: copy_slot_style
                bind_children: build_copy_btn
            }
        };
        let meta_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(8.0))
            Flex::Shrink(FlexFactor::None)
        };
        let full_msg_text: String = detail_entry_msg.clone();
        let full_msg_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Max(Length::Percent(100.0))
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(12.0))
            Text::LineHeight(LineHeight::Number(1.48))
            Text::Color(detail_fg)
            Text::Overflow(TextOverflow::Wrap)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let detail_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(6.0))
        };
        let detail_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(10.0))
            Space::Padding(Edges::new(8.0, 12.0, 10.0, 26.0))
            Paint::Background(detail_bg)
        };
        let detail_node: NodeId = view! {
            row {
                style: detail_row_style
                row {
                    style: accent_bar_style
                }
                column {
                    style: detail_col_style
                    row {
                        style: meta_row_style
                        text {
                            style: meta_style
                            { meta_text }
                        }
                        { copy_slot }
                    }
                    text {
                        style: full_msg_style
                        { full_msg_text }
                    }
                }
            }
        };
        vec![detail_node]
    };
    let detail_slot_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Column)
    };
    let detail_slot: NodeId = view! {
        column {
            style: detail_slot_style
            bind_children: build_detail_slot
        }
    };
    let sep_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(1.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(pal.get_border().with_alpha(72))
    };
    let sep_node: NodeId = view! {
        row {
            style: sep_style
        }
    };
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
    };
    let row_root: NodeId = view! {
        column {
            style: wrap_style
            role: A11yRole::ListItem
            { header_node }
            { detail_slot }
            { sep_node }
        }
    };
    let last_exp_state: Cell<bool> = Cell::new(initial_expanded);
    let scene_exp: SceneHandle = scene_hdr.clone();
    let (exp_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_exp_now: bool = row_expanded.get();
            if last_exp_state.get() == is_exp_now {
                return;
            }
            last_exp_state.set(is_exp_now);
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
            let raw_bg: Color = if is_exp_now {
                expanded_bg
            } else {
                collapsed_bg
            };
            let next_bg: Color = UiThemeState::remap_color(raw_bg, tokens, live_tok);
            let next_prefix: &str = if is_exp_now {
                t(locale, I18N_KEY_TERMINAL_A11Y_ROW_COLLAPSE)
            } else {
                t(locale, I18N_KEY_TERMINAL_A11Y_ROW_EXPAND)
            };
            let next_a11y: String = format!("{next_prefix} #{entry_id}");
            scene_exp.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(header_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_bg));
                        if let Some(mut props) = node.a11y_props_ref().cloned() {
                            let _: &mut A11yProps = props.set_label(next_a11y);
                            let _: &mut SceneNode = node.set_a11y(Some(props));
                        }
                        tree.mark_dirty(header_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(chev_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    scene_hdr.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(row_root, exp_scope);
        },
        (),
    );
    row_root
}

/// Mounts the unified Center Terminal with orthogonal Execution Target, 3-tier Approval Policy (`Ask / Auto / YOLO`), `Plan (Read-Only)` toggle, command runner, and click-to-expand Log/Execution Stream.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted terminal workbench panel handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_terminal_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        TerminalPanel {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the terminal and YOLO command execution panel backing [`TerminalPanel`].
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
pub(crate) fn render_terminal_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let initial_mode: PermissionMode = state.get_permission_policy().get_untracked().get_mode();
    let initial_target_idx: usize =
        if state.get_execution_target().get_untracked() == ExecutionTarget::RemotePeer {
            1
        } else {
            0
        };
    let target_idx: Signal<usize> = Signal::new(initial_target_idx);
    let prev_target_idx: Rc<Cell<usize>> = Rc::new(Cell::new(initial_target_idx));
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let term_loc: AppLocale = state.active_locale_untracked();
    let target_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(term_loc, I18N_KEY_TERMINAL_TARGET_LOCAL).to_string(),
                t(term_loc, I18N_KEY_TERMINAL_TARGET_REMOTE).to_string(),
            ]
            selected: target_idx
            tokens: tokens
        }
    };
    let approval_options: Vec<String> = vec![
        t(term_loc, I18N_KEY_APPROVAL_ASK).to_string(),
        t(term_loc, I18N_KEY_APPROVAL_AUTO).to_string(),
        t(term_loc, I18N_KEY_APPROVAL_YOLO).to_string(),
    ];
    let initial_approval_idx: usize = term_approval_tier_index(initial_mode);
    let approval_idx: Signal<usize> = Signal::new(initial_approval_idx);
    let last_approval_mode: Signal<PermissionMode> =
        Signal::new(term_sanitize_approval_mode(initial_mode));
    let plan_active: Signal<bool> = Signal::new(initial_mode == PermissionMode::PlanReadOnly);
    let prev_approval_idx: Rc<Cell<usize>> = Rc::new(Cell::new(initial_approval_idx));
    let approval_seg: NodeId = view! {
        EuvSegmented {
            options: approval_options
            selected: approval_idx
            tokens: tokens
        }
    };
    let target_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(120.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let target_wrap: NodeId = view! {
        column {
            style: target_wrap_style
            { target_seg }
        }
    };
    let approval_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(216.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let approval_wrap: NodeId = view! {
        column {
            style: approval_wrap_style
            { approval_seg }
        }
    };
    let st_plan: AgentClientState = state.clone();
    let build_plan_pill = move || -> Vec<NodeId> {
        let is_plan: bool = plan_active.get();
        let cur_loc: AppLocale = locale_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let st_toggle: AgentClientState = st_plan.clone();
        let pill: NodeId =
            mount_plan_readonly_pill(is_plan, cur_loc, live_tok, move |_: &Event| {
                let currently_plan: bool =
                    st_toggle.get_permission_policy().get_untracked().get_mode()
                        == PermissionMode::PlanReadOnly;
                if currently_plan {
                    let restore: PermissionMode =
                        term_sanitize_approval_mode(last_approval_mode.get_untracked());
                    st_toggle.set_permission_mode(restore);
                } else {
                    st_toggle.set_permission_mode(PermissionMode::PlanReadOnly);
                }
            });
        vec![pill]
    };
    let plan_slot_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
    };
    let plan_slot: NodeId = view! {
        row {
            style: plan_slot_style
            bind_children: build_plan_pill
        }
    };
    let policy_right_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(224.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(8.0))
    };
    let policy_right: NodeId = view! {
        row {
            style: policy_right_style
            { approval_wrap }
            { plan_slot }
        }
    };
    let policy_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::symmetric(8.0, 10.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    };
    let policy_bar: NodeId = view! {
        row {
            style: policy_bar_style
            { target_wrap }
            { policy_right }
        }
    };
    let st_run: AgentClientState = state.clone();
    let on_run = move |_: &Event| {
        let cmd: String = st_run.get_terminal_cmd_input().get_untracked();
        st_run.run_command(&cmd);
    };
    let run_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let run_btn: NodeId = view! {
        EuvButton {
            label: t(term_loc, I18N_KEY_LOGS_BTN_RUN).to_string()
            tokens: tokens
            small()
            style: run_btn_style
            on_click: on_run
        }
    };
    let st_git: AgentClientState = state.clone();
    let on_git = move |_: &Event| {
        st_git.run_command(TERM_QUICK_GIT_STATUS);
    };
    let git_btn: NodeId = view! {
        EuvButton {
            label: TERM_BTN_GIT_STATUS.to_string()
            tokens: tokens
            secondary()
            small()
            style: run_btn_style
            on_click: on_git
        }
    };
    let cmd_input: NodeId = view! {
        EuvInput {
            value: state.get_terminal_cmd_input()
            placeholder: t(term_loc, I18N_KEY_TERMINAL_CMD_PLACEHOLDER).to_string()
            tokens: tokens
            trailing_actions(vec![run_btn, git_btn])
        }
    };
    let run_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Column)
    };
    let run_bar: NodeId = view! {
        column {
            style: run_bar_style
            { cmd_input }
        }
    };
    let level_filter: Signal<usize> = Signal::new(0);
    let search_query: Signal<String> = Signal::new(String::new());
    let expanded_log_ids: Signal<BTreeSet<u64>> = Signal::new(BTreeSet::new());
    let copied_log_id: Signal<Option<u64>> = Signal::new(None);
    let logs_sig: Signal<Vec<LogEntry>> = state.get_log_entries();
    let build_filter_pills = move || -> Vec<NodeId> {
        let active_filter: usize = level_filter.get();
        let cur_loc: AppLocale = locale_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let labels: [&str; 4] = [
            t(cur_loc, I18N_KEY_LOGS_FILTER_ALL),
            t(cur_loc, I18N_KEY_LOGS_FILTER_INFO),
            t(cur_loc, I18N_KEY_LOGS_FILTER_WARN),
            t(cur_loc, I18N_KEY_LOGS_FILTER_ERROR),
        ];
        let mut pills: Vec<NodeId> = Vec::with_capacity(4);
        let ctx_pills: Context = Context::current();
        for (idx, lbl) in labels.into_iter().enumerate() {
            let btn: NodeId = mount_term_pill_button(
                lbl,
                lbl,
                active_filter == idx,
                live_tok,
                move |_: &Event| {
                    let _: bool = level_filter.set_if_changed(idx);
                },
            );
            ctx_pills.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_width(Length::Auto)
                            .set_flex_grow(1.0)
                            .set_flex_shrink(1.0)
                            .set_flex_basis(Length::Number(0.0))
                            .set_min_width(Length::Number(0.0));
                    }
                },
                (),
            );
            pills.push(btn);
        }
        pills
    };
    let filter_pills_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let filter_pills_host: NodeId = view! {
        row {
            style: filter_pills_host_style
            bind_children: build_filter_pills
        }
    };
    let filtered_logs_memo: Memo<(usize, Rc<Vec<LogEntry>>)> = Memo::new(move || {
        let active_filter: usize = level_filter.get();
        let needle_lower: String = search_query.with_ref(|q: &String| q.trim().to_lowercase());
        let (total_count, rows): (usize, Vec<LogEntry>) =
            term_visible_log_rows(logs_sig, active_filter, needle_lower.as_str());
        (total_count, Rc::new(rows))
    });
    let has_expanded_memo: Memo<bool> =
        Memo::new(move || expanded_log_ids.with_ref(|s: &BTreeSet<u64>| !s.is_empty()));
    let build_stream_actions = move || -> Vec<NodeId> {
        let active_filter: usize = level_filter.get();
        let query_empty: bool = search_query.with_ref(|q: &String| q.trim().is_empty());
        let has_expanded: bool = has_expanded_memo.get();
        let cur_loc: AppLocale = locale_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_pal: ThemePalette = live_tok.get_palette();
        let (shown_count, total_count): (usize, usize) = filtered_logs_memo
            .with_ref(|(total, rows): &(usize, Rc<Vec<LogEntry>>)| (rows.len(), *total));
        let count_label: String = if active_filter == 0 && query_empty {
            let count_key: &str = if shown_count == 1 {
                I18N_KEY_TERMINAL_ENTRY_SINGULAR
            } else {
                I18N_KEY_TERMINAL_ENTRY_PLURAL
            };
            let shown_text: String = shown_count.to_string();
            t_replace(cur_loc, count_key, &[(I18N_PH_COUNT, shown_text.as_str())])
        } else {
            format!("{shown_count} / {total_count}")
        };
        let count_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(live_pal.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
        };
        let count_node: NodeId = view! {
            text {
                style: count_style
                { count_label }
            }
        };
        let mut action_nodes: Vec<NodeId> = vec![count_node];
        if has_expanded {
            let collapse_btn_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Shrink(FlexFactor::None)
            };
            let collapse_btn: NodeId = view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_LOGS_BTN_COLLAPSE_ALL).to_string()
                    tokens: live_tok
                    ghost()
                    small()
                    style: collapse_btn_style
                    on_click: move |_: &Event| {
                        let _: bool = expanded_log_ids.set(BTreeSet::new());
                    }
                }
            };
            action_nodes.push(collapse_btn);
        }
        let clear_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let clear_btn: NodeId = view! {
            EuvButton {
                label: t(cur_loc, I18N_KEY_TERMINAL_BTN_CLEAR_SHORT).to_string()
                tokens: live_tok
                ghost()
                small()
                style: clear_btn_style
                on_click: move |_: &Event| {
                    let _: bool = logs_sig.set(Vec::new());
                    let _: bool = expanded_log_ids.set(BTreeSet::new());
                    let _: bool = copied_log_id.set(None);
                }
            }
        };
        action_nodes.push(clear_btn);
        action_nodes
    };
    let stream_actions_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let stream_actions_host: NodeId = view! {
        row {
            style: stream_actions_host_style
            bind_children: build_stream_actions
        }
    };
    let search_icon_fg: Color = pal.get_muted_foreground();
    let search_icon_style: Style = style! {
        Width::Size(Length::Number(TERM_SEARCH_ICON_PX))
        Height::Size(Length::Number(TERM_SEARCH_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_search = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fg: Color = UiThemeState::remap_color(search_icon_fg, tokens, live_tok);
        draw_app_icon_glyph(AppIconGlyph::Search, bounds, dl, fg);
    };
    let search_icon: NodeId = view! {
        canvas {
            style: search_icon_style
            painter: paint_search
        }
    };
    let search_input: NodeId = view! {
        EuvInput {
            value: search_query
            placeholder: t(term_loc, I18N_KEY_LOGS_SEARCH_PLACEHOLDER).to_string()
            leading: search_icon
            trailing: stream_actions_host
            tokens: tokens
        }
    };
    let search_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(160.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let search_wrap: NodeId = view! {
        column {
            style: search_wrap_style
            role: A11yRole::Group
            a11y_label: t(term_loc, I18N_KEY_TERMINAL_A11Y_FILTER_LOGS).to_string()
            { search_input }
        }
    };
    let stream_toolbar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(8.0))
        Space::Padding(Edges::symmetric(8.0, 10.0))
        Paint::Background(ThemeTokens::blend_over(pal.get_muted().with_alpha(96), pal.get_card()))
    };
    let stream_toolbar: NodeId = view! {
        row {
            style: stream_toolbar_style
            { filter_pills_host }
            { search_wrap }
        }
    };
    let stream_divider_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(1.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(pal.get_border())
    };
    let stream_divider: NodeId = view! {
        row {
            style: stream_divider_style
        }
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let initial_safe: SafeAreaInsets = safe_sig.get_untracked();
    let build_log_rows = move || -> Vec<NodeId> {
        let cur_loc: AppLocale = locale_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_pal: ThemePalette = live_tok.get_palette();
        let (total_count, entries): (usize, Rc<Vec<LogEntry>>) = filtered_logs_memo.get();
        if entries.is_empty() {
            let empty_msg: &str = if total_count == 0 {
                t(cur_loc, I18N_KEY_LOGS_EMPTY)
            } else {
                t(cur_loc, I18N_KEY_TERMINAL_EMPTY_FILTERED)
            };
            let empty_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(28.0, 16.0))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
            };
            let empty_txt_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Color(live_pal.get_muted_foreground())
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Wrap)
            };
            let empty_node: NodeId = view! {
                column {
                    style: empty_style
                    text {
                        style: empty_txt_style
                        { empty_msg.to_string() }
                    }
                }
            };
            return vec![empty_node];
        }
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(entries.len());
        for (vis_idx, entry) in entries.iter().enumerate() {
            let row_node: NodeId = mount_expandable_log_row(
                vis_idx,
                entry,
                (expanded_log_ids, copied_log_id),
                cur_loc,
                live_tok,
            );
            row_nodes.push(row_node);
        }
        row_nodes
    };
    let term_right_gutter: f32 = if state.active_device_platform().is_mobile() {
        0.0
    } else {
        DESKTOP_SCROLLBAR_GUTTER_PX
    };
    let rows_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
        Space::Padding(Edges::new(
            0.0,
            term_right_gutter,
            initial_safe.get_bottom().max(SPACE_SM),
            0.0,
        ))
        Flex::Shrink(FlexFactor::None)
    };
    let rows_host: NodeId = view! {
        column {
            style: rows_host_style
            bind_children: build_log_rows
        }
    };
    let scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(120.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
    };
    let log_scroll: NodeId = view! {
        scroll {
            style: scroll_style
            { rows_host }
        }
    };
    let stream_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(220.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let stream_card: NodeId = view! {
        column {
            style: stream_card_style
            { stream_toolbar }
            { stream_divider }
            { log_scroll }
        }
    };
    let recovered_terms_sig: Signal<Vec<TerminalSessionCheckpoint>> =
        state.get_recovered_terminal_sessions();
    let st_rec_term: AgentClientState = state.clone();
    let build_term_recovery_banner = move || -> Vec<NodeId> {
        let sessions: Vec<TerminalSessionCheckpoint> = recovered_terms_sig.get();
        let Some(first) = sessions.first().cloned() else {
            return Vec::new();
        };
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let cur_loc: AppLocale = locale_sig.get();
        let title_str: String = t(cur_loc, I18N_KEY_RECOVERY_TERM_TITLE).to_string();
        let detail_str: String = if first.get_was_running_at_exit()
            && let Some(cmd) = first.last_running_command()
        {
            t_replace(
                cur_loc,
                I18N_KEY_RECOVERY_TERM_RUNNING,
                &[(I18N_PH_CMD, cmd)],
            )
        } else {
            let hist_count: String = first.get_command_history().len().to_string();
            t_replace(
                cur_loc,
                I18N_KEY_RECOVERY_TERM_RESTORED,
                &[
                    (I18N_PH_COUNT, hist_count.as_str()),
                    (I18N_PH_CWD, first.get_working_dir().as_str()),
                ],
            )
        };
        let sid_rerun: String = first.get_session_id().clone();
        let sid_dismiss: String = first.get_session_id().clone();
        let st_rerun: AgentClientState = st_rec_term.clone();
        let st_dismiss: AgentClientState = st_rec_term.clone();
        let has_cmd: bool =
            first.last_running_command().is_some() || !first.get_command_history().is_empty();
        let title_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
        };
        let detail_style: Style = style! {
            Text::Size(Length::Number(11.5))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let text_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(2.0))
        };
        let actions_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(6.0))
            Flex::Shrink(FlexFactor::None)
        };
        let dismiss_btn: NodeId = view! {
            EuvButton {
                label: t(cur_loc, I18N_KEY_RECOVERY_BTN_DISMISS).to_string()
                tokens: live_tok
                outline()
                small()
                fill(true)
                on_click: move |_: &Event| {
                    let _: bool = st_dismiss.dismiss_recovered_terminal_session(&sid_dismiss);
                }
            }
        };
        let actions_row: NodeId = if has_cmd {
            let rerun_btn: NodeId = view! {
                EuvButton {
                    label: t(cur_loc, I18N_KEY_RECOVERY_BTN_RERUN).to_string()
                    tokens: live_tok
                    small()
                    fill(true)
                    on_click: move |_: &Event| {
                        let _: bool = st_rerun.rerun_recovered_terminal_command(&sid_rerun);
                    }
                }
            };
            let btn_cell_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
            };
            view! {
                row {
                    style: actions_row_style
                    column {
                        style: btn_cell_style
                        { rerun_btn }
                    }
                    column {
                        style: btn_cell_style
                        { dismiss_btn }
                    }
                }
            }
        } else {
            view! {
                row {
                    style: actions_row_style
                    { dismiss_btn }
                }
            }
        };
        let banner_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(8.0, 12.0))
            Paint::Background(ThemeTokens::blend_over(lp.get_warning().with_alpha(26), lp.get_card()))
            Paint::Border(Border::new(lg.get_border_width(), lp.get_warning().with_alpha(130)))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let banner: NodeId = view! {
            row {
                style: banner_style
                role: A11yRole::Group
                a11y_label: t(cur_loc, I18N_KEY_TERMINAL_A11Y_RECOVERY_BANNER).to_string()
                column {
                    style: text_col_style
                    text {
                        style: title_style
                        { title_str }
                    }
                    text {
                        style: detail_style
                        { detail_str }
                    }
                }
                { actions_row }
            }
        };
        vec![banner]
    };
    let init_has_term_recovery: bool = !recovered_terms_sig.get_untracked().is_empty();
    let term_recovery_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        if init_has_term_recovery { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let term_recovery_host: NodeId = view! {
        column {
            style: term_recovery_host_style
            bind_children: build_term_recovery_banner
        }
    };
    let panel_inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(12.0, 14.0, SPACE_SM, 14.0))
        Flex::Shrink(FlexFactor::None)
    };
    let panel_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
    };
    let panel_node: NodeId = view! {
        scroll {
            style: panel_style
            column {
                style: panel_inner_style
                { policy_bar }
                { run_bar }
                { term_recovery_host }
                { stream_card }
            }
        }
    };
    let target_sig: Signal<ExecutionTarget> = state.get_execution_target();
    let perm_policy_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let st_perm: AgentClientState = state.clone();
    let prev_target_ext: Rc<Cell<usize>> = Rc::clone(&prev_target_idx);
    let prev_target_ui: Rc<Cell<usize>> = Rc::clone(&prev_target_idx);
    let prev_idx_ext: Rc<Cell<usize>> = Rc::clone(&prev_approval_idx);
    let prev_idx_ui: Rc<Cell<usize>> = Rc::clone(&prev_approval_idx);
    let ctx: Context = Context::current();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_rec_vis: SceneHandle = ctx.get_scene().clone();
    let (panel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let st_rec_motion: AgentClientState = state.clone();
        let prev_show_rec: Cell<bool> = Cell::new(init_has_term_recovery);
        let _: Effect = Effect::new(move || {
            let show_rec: bool = !recovered_terms_sig.get().is_empty();
            if prev_show_rec.replace(show_rec) == show_rec {
                return;
            }
            let reduced: bool = is_app_reduced_motion(&st_rec_motion);
            handle_rec_vis.with_write(
                |tree: &mut SceneTree| {
                    if show_rec {
                        animate_reveal_section(tree, term_recovery_host, reduced);
                    } else {
                        animate_reveal_exit(tree, term_recovery_host, true);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(0.0, 0.0, safe.get_bottom().max(SPACE_SM), 0.0);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(rows_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(rows_host, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let ext_target_idx: usize = match target_sig.get() {
                ExecutionTarget::Local => 0,
                ExecutionTarget::RemotePeer => 1,
            };
            prev_target_ext.set(ext_target_idx);
            let _: bool = target_idx.set_if_changed(ext_target_idx);
        });
        let _: Effect = Effect::new(move || {
            let ext_mode: PermissionMode = perm_policy_sig.get().get_mode();
            let is_plan: bool = ext_mode == PermissionMode::PlanReadOnly;
            let _: bool = plan_active.set_if_changed(is_plan);
            if !is_plan {
                let sanitized: PermissionMode = term_sanitize_approval_mode(ext_mode);
                let ext_idx: usize = term_approval_tier_index(sanitized);
                let _: bool = last_approval_mode.set_if_changed(sanitized);
                prev_idx_ext.set(ext_idx);
                let _: bool = approval_idx.set_if_changed(ext_idx);
            }
        });
        let _: Effect = Effect::new(move || {
            let chosen_target_idx: usize = target_idx.get();
            if prev_target_ui.replace(chosen_target_idx) == chosen_target_idx {
                return;
            }
            let next_target: ExecutionTarget = if chosen_target_idx == 1 {
                ExecutionTarget::RemotePeer
            } else {
                ExecutionTarget::Local
            };
            let _: bool = target_sig.set_if_changed(next_target);
        });
        Effect::new(move || {
            let chosen_idx: usize = approval_idx.get();
            if chosen_idx == prev_idx_ui.get() {
                return;
            }
            prev_idx_ui.set(chosen_idx);
            let desired: PermissionMode = term_index_to_approval_mode(chosen_idx);
            let _: bool = last_approval_mode.set_if_changed(desired);
            if st_perm.get_permission_policy().get_untracked().get_mode() != desired {
                st_perm.set_permission_mode(desired);
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(panel_node, panel_scope);
        },
        (),
    );
    panel_node
}
