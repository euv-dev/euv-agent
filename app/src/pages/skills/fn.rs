use super::*;

/// Builds a [`DotAgentsSkillStore`] bound to `state`'s active workspace and persistent home directory.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `DotAgentsSkillStore` - Skill store scoped to the active workspace and persistent home.
#[must_use]
fn skill_store_for_state(state: &AgentClientState) -> DotAgentsSkillStore {
    let ws_root: PathBuf = state.get_engine().workspace_root();
    let user_home: Option<PathBuf> = state
        .active_persistent_home_dir()
        .or_else(DotAgentsSkillStore::default_user_home);
    let sources_path: PathBuf = state
        .active_persistent_data_dir()
        .join(SKILL_SOURCES_FILE_NAME);
    DotAgentsSkillStore::new(ws_root, user_home, sources_path)
}

/// Resolves `(idle_bg, hover_bg, fg, border_col)` for a skills pill button from `pal` and `tone`.
///
/// # Arguments
///
/// - `ThemePalette` - Resolved live theme color palette.
/// - `EuvTone` - Semantic visual tone (`Primary`, `Destructive`, `Warning`, or `Neutral`).
///
/// # Returns
///
/// - `(Color, Color, Color, Color)` - Tuple of `(idle_bg, hover_bg, fg, border_col)`.
#[must_use]
pub(crate) fn skills_pill_colors(pal: ThemePalette, tone: EuvTone) -> (Color, Color, Color, Color) {
    match tone {
        EuvTone::Primary => {
            let bg: Color = pal.get_primary();
            let text_col: Color = pal.readable_foreground_with(pal.get_primary_foreground(), bg);
            let hov: Color = ThemeTokens::blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Destructive => {
            let bg: Color = pal.get_destructive();
            let text_col: Color =
                pal.readable_foreground_with(pal.get_destructive_foreground(), bg);
            let hov: Color = ThemeTokens::blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, bg)
        }
        EuvTone::Warning => (
            pal.get_muted(),
            pal.get_accent(),
            pal.get_foreground(),
            pal.get_warning(),
        ),
        EuvTone::Neutral | EuvTone::Success => (
            pal.get_muted(),
            pal.get_accent(),
            pal.get_foreground(),
            pal.get_border(),
        ),
        EuvTone::Custom(colors) => {
            let bg: Color = colors.get_bg();
            let text_col: Color = pal.readable_foreground_with(colors.get_fg(), bg);
            let hov: Color = ThemeTokens::blend_over(pal.get_background().with_alpha(32), bg);
            (bg, hov, text_col, colors.get_border())
        }
    }
}

/// Mounts a unified `28px` `RADIUS_PILL` action button matching `euv-ui` hover invariance across all 34 themes.
///
/// # Arguments
///
/// - `String` - Concise button label text.
/// - `String` - Accessible screen-reader / automation label.
/// - `EuvTone` - Semantic visual tone (`Primary`, `Destructive`, `Warning`, or `Neutral`).
/// - `bool` - When `true`, stretches evenly (`FlexGrow(1.0)`) to fill equal shares of a full-width action bar.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted pill button handle.
#[must_use]
fn mount_skills_pill_btn<F>(
    label: String,
    a11y_label: String,
    tone: EuvTone,
    fill_width: bool,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let (idle_bg, hover_bg, fg, border_col): (Color, Color, Color, Color) =
        skills_pill_colors(pal, tone);
    let lbl_style: Style = style! {
        Text::Size(Length::Number(SKILLS_PILL_FONT_PX))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_rad: f32 = geo.get_radius_sm();
    let btn_style: Style = if fill_width {
        style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(SKILLS_PILL_HEIGHT_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Padding(Edges::new(0.0, SKILLS_PILL_PAD_X_PX, 0.0, SKILLS_PILL_PAD_X_PX))
            Paint::Background(idle_bg)
            Paint::Border(Border::new(geo.get_border_width(), border_col))
            Paint::Radius(Length::Number(btn_rad))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
    } else {
        style! {
            Width::Size(Length::FitContent)
            Width::Max(Length::Percent(100.0))
            Height::Size(Length::Number(SKILLS_PILL_HEIGHT_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Padding(Edges::new(0.0, SKILLS_PILL_PAD_X_PX, 0.0, SKILLS_PILL_PAD_X_PX))
            Paint::Background(idle_bg)
            Paint::Border(Border::new(geo.get_border_width(), border_col))
            Paint::Radius(Length::Number(btn_rad))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Flex::Shrink(FlexFactor::None)
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(btn_rad))
    }
    .get_paint();
    let mut lbl_node: NodeId = NodeId::default();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_label
            on_click: on_click
            text {
                node_ref: lbl_node
                style: lbl_style
                { label }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (pill_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (next_idle, next_hov, next_fg, next_border): (Color, Color, Color, Color) =
                skills_pill_colors(lp, tone);
            let next_hover: PaintStyle = style! {
                Paint::Background(next_hov)
                Paint::Border(Border::new(lg.get_border_width(), next_border))
                Paint::Radius(Length::Number(lg.get_radius_md()))
            }
            .get_paint();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        tree.mark_dirty(btn, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(lbl_node) {
                        let _: &mut TextStyle =
                            node.get_mut_style().get_mut_text().set_color(next_fg);
                        tree.mark_dirty(lbl_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
            UiThemeState::mark_owned(tree, &[btn, lbl_node]);
            tree.attach_scope(btn, pill_scope);
        },
        (),
    );
    btn
}

/// Bumps the local skills revision counter and triggers a Tier 0 progressive rescan so workspace switches and mutations refresh immediately.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared client state holding the workspace engine and progressive state.
/// - `Signal<u64>` - Reactive revision counter driving managed skill list re-reads.
fn refresh_managed_skills_inventory(state: &AgentClientState, refresh_rev: Signal<u64>) {
    let next_rev: u64 = refresh_rev.get_untracked().wrapping_add(1);
    let _: bool = refresh_rev.set(next_rev);
    state.rescan_progressive_rules();
}

/// Polls a background native skill fetch channel using non-blocking `Context::schedule_timeout` without freezing the UI thread.
///
/// # Arguments
///
/// - `(Context, AgentClientState)` - Active UI context for scheduling non-blocking poll timers and shared client state for refreshing progressive skills upon completion.
/// - `(Rc<Cell<bool>>, Rc<Cell<u64>>)` - Section alive flag and active timer slot cancelled on unmount.
/// - `Receiver<Result<SkillFetchOutcome, String>>` - One-shot worker channel receiving the remote fetch outcome.
/// - `Signal<u64>` - Reactive managed skills revision counter.
/// - `Signal<Option<SkillNameConflict>>` - Pending collision card signal.
/// - `(Signal<String>, Signal<(bool, String)>)` - Active busy indicator and status notice `(is_error, message)` signals.
/// - `Signal<String>` - URL draft input signal cleared upon successful install.
#[cfg(not(target_arch = "wasm32"))]
fn schedule_fetch_poll(
    (ctx, state): (Context, AgentClientState),
    (poll_alive, poll_timer): (Rc<Cell<bool>>, Rc<Cell<u64>>),
    rx: Receiver<Result<SkillFetchOutcome, String>>,
    refresh_rev: Signal<u64>,
    conflict_sig: Signal<Option<SkillNameConflict>>,
    (busy_sig, notice_sig): (Signal<String>, Signal<(bool, String)>),
    url_sig: Signal<String>,
) {
    if !poll_alive.get() {
        return;
    }
    let prev_tid: u64 = poll_timer.replace(0);
    if prev_tid != 0 {
        ctx.cancel_timeout(prev_tid);
    }
    let retry_ctx: Context = ctx.clone();
    let cb_alive: Rc<Cell<bool>> = Rc::clone(&poll_alive);
    let cb_timer: Rc<Cell<u64>> = Rc::clone(&poll_timer);
    let tid: u64 = ctx.schedule_timeout(SKILLS_POLL_INTERVAL_MS, move || {
        cb_timer.set(0);
        if !cb_alive.get() {
            return;
        }
        match rx.try_recv() {
            Ok(Ok(SkillFetchOutcome::Installed(item))) => {
                let loc: AppLocale = state.active_locale_untracked();
                let _: bool = busy_sig.set(String::new());
                let _: bool = conflict_sig.set(None);
                let _: bool = url_sig.set(String::new());
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        loc,
                        I18N_KEY_SKILLS_MSG_INSTALLED,
                        &[
                            (I18N_PH_NAME, item.get_name().as_str()),
                            (I18N_PH_SCOPE, item.get_scope().dir_hint()),
                        ],
                    ),
                ));
                refresh_managed_skills_inventory(&state, refresh_rev);
            }
            Ok(Ok(SkillFetchOutcome::Overwritten(item))) => {
                let loc: AppLocale = state.active_locale_untracked();
                let _: bool = busy_sig.set(String::new());
                let _: bool = conflict_sig.set(None);
                let _: bool = url_sig.set(String::new());
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        loc,
                        I18N_KEY_SKILLS_MSG_OVERWROTE_IN,
                        &[
                            (I18N_PH_NAME, item.get_name().as_str()),
                            (I18N_PH_SCOPE, item.get_scope().dir_hint()),
                        ],
                    ),
                ));
                refresh_managed_skills_inventory(&state, refresh_rev);
            }
            Ok(Ok(SkillFetchOutcome::Conflict(conflict))) => {
                let loc: AppLocale = state.active_locale_untracked();
                let _: bool = busy_sig.set(String::new());
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        loc,
                        I18N_KEY_SKILLS_MSG_COLLISION,
                        &[(I18N_PH_NAME, conflict.get_skill_name().as_str())],
                    ),
                ));
                let _: bool = conflict_sig.set(Some(conflict));
            }
            Ok(Err(err)) => {
                let _: bool = busy_sig.set(String::new());
                let _: bool = notice_sig.set((true, err));
            }
            Err(TryRecvError::Empty) => {
                schedule_fetch_poll(
                    (retry_ctx, state),
                    (cb_alive, cb_timer),
                    rx,
                    refresh_rev,
                    conflict_sig,
                    (busy_sig, notice_sig),
                    url_sig,
                );
            }
            Err(TryRecvError::Disconnected) => {
                let loc: AppLocale = state.active_locale_untracked();
                let _: bool = busy_sig.set(String::new());
                let _: bool =
                    notice_sig.set((true, t(loc, I18N_KEY_SKILLS_MSG_WORKER_CLOSED).to_string()));
            }
        }
    });
    poll_timer.set(tid);
}

/// Polls a background native skill re-fetch channel using `Context::schedule_timeout` and updates reactive signals when complete.
///
/// # Arguments
///
/// - `(Context, AgentClientState)` - Active UI context for scheduling non-blocking poll timers and shared client state for refreshing progressive skills upon completion.
/// - `(Rc<Cell<bool>>, Rc<Cell<u64>>)` - Section alive flag and active timer slot cancelled on unmount.
/// - `Receiver<Result<ManagedSkillItem, String>>` - One-shot worker channel receiving the updated skill item.
/// - `Signal<u64>` - Reactive managed skills revision counter.
/// - `Signal<String>` - Active busy indicator signal.
/// - `Signal<(bool, String)>` - Status notice `(is_error, message)` signal.
#[cfg(not(target_arch = "wasm32"))]
fn schedule_refetch_poll(
    (ctx, state): (Context, AgentClientState),
    (poll_alive, poll_timer): (Rc<Cell<bool>>, Rc<Cell<u64>>),
    rx: Receiver<Result<ManagedSkillItem, String>>,
    refresh_rev: Signal<u64>,
    busy_sig: Signal<String>,
    notice_sig: Signal<(bool, String)>,
) {
    if !poll_alive.get() {
        return;
    }
    let prev_tid: u64 = poll_timer.replace(0);
    if prev_tid != 0 {
        ctx.cancel_timeout(prev_tid);
    }
    let retry_ctx: Context = ctx.clone();
    let cb_alive: Rc<Cell<bool>> = Rc::clone(&poll_alive);
    let cb_timer: Rc<Cell<u64>> = Rc::clone(&poll_timer);
    let tid: u64 = ctx.schedule_timeout(SKILLS_POLL_INTERVAL_MS, move || {
        cb_timer.set(0);
        if !cb_alive.get() {
            return;
        }
        match rx.try_recv() {
            Ok(Ok(item)) => {
                let loc: AppLocale = state.active_locale_untracked();
                let _: bool = busy_sig.set(String::new());
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        loc,
                        I18N_KEY_SKILLS_MSG_REFETCHED,
                        &[
                            (I18N_PH_NAME, item.get_name().as_str()),
                            (
                                I18N_PH_SCOPE,
                                I18nLabels::skill_install_scope(loc, item.get_scope()),
                            ),
                        ],
                    ),
                ));
                refresh_managed_skills_inventory(&state, refresh_rev);
            }
            Ok(Err(err)) => {
                let _: bool = busy_sig.set(String::new());
                let _: bool = notice_sig.set((true, err));
            }
            Err(TryRecvError::Empty) => {
                schedule_refetch_poll(
                    (retry_ctx, state),
                    (cb_alive, cb_timer),
                    rx,
                    refresh_rev,
                    busy_sig,
                    notice_sig,
                );
            }
            Err(TryRecvError::Disconnected) => {
                let loc: AppLocale = state.active_locale_untracked();
                let _: bool = busy_sig.set(String::new());
                let _: bool =
                    notice_sig.set((true, t(loc, I18N_KEY_SKILLS_MSG_WORKER_CLOSED).to_string()));
            }
        }
    });
    poll_timer.set(tid);
}

/// Mounts a compact comparison box inside the Skill Name Collision Decision Card.
///
/// # Arguments
///
/// - `&str` - Box heading (`Existing` or `Incoming`).
/// - `&str` - Source badge label (`Local` or `URL`).
/// - `String` - Description line.
/// - `String` - Secondary path, URL, or content preview caption.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted comparison panel node.
#[must_use]
fn mount_conflict_side_box(
    heading: &str,
    source_badge: &str,
    description: String,
    detail: String,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let badge: NodeId = view! {
        EuvBadge {
            label: source_badge.to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let box_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(SPACE_SM, SPACE_SM, SPACE_SM, SPACE_SM))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    };
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let hdr_txt_style: Style = style! {
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let desc_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let detail_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.0))
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let heading_owned: String = heading.to_string();
    view! {
        column {
            style: box_style
            row {
                style: hdr_row_style
                text {
                    style: hdr_txt_style
                    { heading_owned }
                }
                { badge }
            }
            text {
                style: desc_style
                { description }
            }
            text {
                style: detail_style
                { detail }
            }
        }
    }
}

/// Mounts the interactive Name Collision Decision Card offering `Keep Existing`, `Overwrite`, and `Auto-Rename (<name>-2)`.
///
/// # Arguments
///
/// - `&SkillNameConflict` - Active name collision payload.
/// - `&AgentClientState` - Shared client state.
/// - `Signal<u64>` - Reactive managed skills revision counter.
/// - `Signal<Option<SkillNameConflict>>` - Pending conflict signal cleared once resolved.
/// - `Signal<(bool, String)>` - Status notice signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted collision decision card node.
#[must_use]
fn mount_skill_conflict_card(
    conflict: &SkillNameConflict,
    state: &AgentClientState,
    refresh_rev: Signal<u64>,
    conflict_sig: Signal<Option<SkillNameConflict>>,
    notice_sig: Signal<(bool, String)>,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_loc: AppLocale = state.active_locale_untracked();
    let scope_badge: NodeId = view! {
        EuvBadge {
            label: I18nLabels::skill_install_scope(card_loc, conflict.get_scope()).to_string()
            tone: EuvTone::Warning
            tokens: tokens
        }
    };
    let existing_detail: String = conflict
        .try_get_existing_source_url()
        .map(|url: &str| url.to_string())
        .unwrap_or_else(|| conflict.get_existing_path().clone());
    let existing_is_url: bool = conflict
        .try_get_existing_source_url()
        .is_some_and(|url: &str| !url.trim().is_empty());
    let existing_box: NodeId = mount_conflict_side_box(
        t(card_loc, I18N_KEY_SKILLS_CONFLICT_EXISTING_HDR),
        I18nLabels::skill_source_label(card_loc, existing_is_url),
        conflict.get_existing_description().clone(),
        existing_detail,
        tokens,
    );
    let incoming_detail: String = if conflict.get_incoming_content_preview().is_empty() {
        conflict.get_incoming_source_url().clone()
    } else {
        format!(
            "{} · {}",
            conflict.get_incoming_source_url(),
            conflict.get_incoming_content_preview()
        )
    };
    let incoming_box: NodeId = mount_conflict_side_box(
        t(card_loc, I18N_KEY_SKILLS_CONFLICT_INCOMING_HDR),
        I18nLabels::skill_source_label(card_loc, true),
        conflict.get_incoming_description().clone(),
        incoming_detail,
        tokens,
    );
    let conflict_keep: SkillNameConflict = conflict.clone();
    let st_keep: AgentClientState = state.clone();
    let on_keep = move |_: &Event| {
        let store: DotAgentsSkillStore = skill_store_for_state(&st_keep);
        match store.resolve_conflict(&conflict_keep, SkillCollisionResolution::KeepExisting) {
            Ok(_) => {
                let _: bool = conflict_sig.set(None);
                let _: bool = notice_sig.set((
                    false,
                    t(card_loc, I18N_KEY_SKILLS_MSG_KEPT_EXISTING).to_string(),
                ));
                refresh_managed_skills_inventory(&st_keep, refresh_rev);
            }
            Err(err) => {
                let _: bool = notice_sig.set((true, err));
            }
        }
    };
    let keep_btn: NodeId = mount_skills_pill_btn(
        I18nLabels::skill_collision_resolution(card_loc, SkillCollisionResolution::KeepExisting)
            .to_string(),
        t(card_loc, I18N_KEY_SKILLS_A11Y_KEEP_EXISTING).to_string(),
        EuvTone::Neutral,
        true,
        tokens,
        on_keep,
    );
    let conflict_over: SkillNameConflict = conflict.clone();
    let st_over: AgentClientState = state.clone();
    let on_overwrite = move |_: &Event| {
        let store: DotAgentsSkillStore = skill_store_for_state(&st_over);
        match store.resolve_conflict(&conflict_over, SkillCollisionResolution::OverwriteIncoming) {
            Ok(Some(item)) => {
                let _: bool = conflict_sig.set(None);
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        card_loc,
                        I18N_KEY_SKILLS_MSG_OVERWROTE_SHORT,
                        &[
                            (I18N_PH_NAME, item.get_name().as_str()),
                            (I18N_PH_SCOPE, item.get_scope().dir_hint()),
                        ],
                    ),
                ));
                refresh_managed_skills_inventory(&st_over, refresh_rev);
            }
            Ok(None) => {
                let _: bool = conflict_sig.set(None);
            }
            Err(err) => {
                let _: bool = notice_sig.set((true, err));
            }
        }
    };
    let overwrite_btn: NodeId = mount_skills_pill_btn(
        I18nLabels::skill_collision_resolution(
            card_loc,
            SkillCollisionResolution::OverwriteIncoming,
        )
        .to_string(),
        t(card_loc, I18N_KEY_SKILLS_A11Y_OVERWRITE).to_string(),
        EuvTone::Destructive,
        true,
        tokens,
        on_overwrite,
    );
    let conflict_ren: SkillNameConflict = conflict.clone();
    let st_ren: AgentClientState = state.clone();
    let on_rename = move |_: &Event| {
        let store: DotAgentsSkillStore = skill_store_for_state(&st_ren);
        match store.resolve_conflict(&conflict_ren, SkillCollisionResolution::AutoRename) {
            Ok(Some(item)) => {
                let _: bool = conflict_sig.set(None);
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        card_loc,
                        I18N_KEY_SKILLS_MSG_AUTORENAME_INSTALLED,
                        &[
                            (I18N_PH_NAME, item.get_name().as_str()),
                            (I18N_PH_SCOPE, item.get_scope().dir_hint()),
                        ],
                    ),
                ));
                refresh_managed_skills_inventory(&st_ren, refresh_rev);
            }
            Ok(None) => {
                let _: bool = conflict_sig.set(None);
            }
            Err(err) => {
                let _: bool = notice_sig.set((true, err));
            }
        }
    };
    let rename_prefix: &str =
        I18nLabels::skill_collision_resolution(card_loc, SkillCollisionResolution::AutoRename);
    let rename_label: String = format!("{rename_prefix} ({})", conflict.get_suggested_rename());
    let rename_btn: NodeId = mount_skills_pill_btn(
        rename_label,
        t(card_loc, I18N_KEY_SKILLS_A11Y_AUTORENAME).to_string(),
        EuvTone::Primary,
        true,
        tokens,
        on_rename,
    );
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_warning()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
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
    let title_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let badge_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(pal.get_muted_foreground())
    };
    let compare_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let actions_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
    };
    let title_text: String = format!(
        "{}: {}",
        t(card_loc, I18N_KEY_SKILLS_CONFLICT_TITLE),
        conflict.get_skill_name()
    );
    let sub_text: &str = t(card_loc, I18N_KEY_SKILLS_CONFLICT_SUBTITLE);
    view! {
        column {
            style: card_style
            row {
                style: top_row_style
                text {
                    style: title_style
                    { title_text }
                }
                row {
                    style: badge_slot_style
                    { scope_badge }
                }
            }
            text {
                style: sub_style
                { sub_text }
            }
            row {
                style: compare_row_style
                { existing_box }
                { incoming_box }
            }
            row {
                style: actions_row_style
                { keep_btn }
                { overwrite_btn }
                { rename_btn }
            }
        }
    }
}

/// Mounts a compact cross-scope duplicate resolution card allowing the user to keep one scope or auto-rename the duplicate.
///
/// # Arguments
///
/// - `&str` - Duplicated skill name present in both Workspace and Global `.agents/skills/`.
/// - `&AgentClientState` - Shared client state.
/// - `Signal<u64>` - Reactive managed skills revision counter.
/// - `Signal<(bool, String)>` - Status notice signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted cross-scope duplicate decision card.
#[must_use]
fn mount_cross_scope_duplicate_card(
    skill_name: &str,
    state: &AgentClientState,
    refresh_rev: Signal<u64>,
    notice_sig: Signal<(bool, String)>,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_loc: AppLocale = state.active_locale_untracked();
    let dup_badge: NodeId = view! {
        EuvBadge {
            label: t(card_loc, I18N_KEY_SKILLS_BADGE_DUPLICATE).to_string()
            tone: EuvTone::Warning
            tokens: tokens
        }
    };
    let name_ws: String = skill_name.to_string();
    let st_ws: AgentClientState = state.clone();
    let on_keep_ws = move |_: &Event| {
        let store: DotAgentsSkillStore = skill_store_for_state(&st_ws);
        match store.resolve_cross_scope_duplicate(
            &name_ws,
            SkillInstallScope::WorkspaceDotAgents,
            false,
        ) {
            Ok(()) => {
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        card_loc,
                        I18N_KEY_SKILLS_MSG_KEPT_WS_DUP,
                        &[(I18N_PH_NAME, name_ws.as_str())],
                    ),
                ));
                refresh_managed_skills_inventory(&st_ws, refresh_rev);
            }
            Err(err) => {
                let _: bool = notice_sig.set((true, err));
            }
        }
    };
    let keep_ws_lbl: &str = t(card_loc, I18N_KEY_SKILLS_KEEP_WORKSPACE);
    let keep_ws_btn: NodeId = mount_skills_pill_btn(
        keep_ws_lbl.to_string(),
        format!("{keep_ws_lbl} {skill_name}"),
        EuvTone::Neutral,
        true,
        tokens,
        on_keep_ws,
    );
    let name_gl: String = skill_name.to_string();
    let st_gl: AgentClientState = state.clone();
    let on_keep_gl = move |_: &Event| {
        let store: DotAgentsSkillStore = skill_store_for_state(&st_gl);
        match store.resolve_cross_scope_duplicate(
            &name_gl,
            SkillInstallScope::GlobalDotAgents,
            false,
        ) {
            Ok(()) => {
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        card_loc,
                        I18N_KEY_SKILLS_MSG_KEPT_GLOBAL_DUP,
                        &[(I18N_PH_NAME, name_gl.as_str())],
                    ),
                ));
                refresh_managed_skills_inventory(&st_gl, refresh_rev);
            }
            Err(err) => {
                let _: bool = notice_sig.set((true, err));
            }
        }
    };
    let keep_gl_lbl: &str = t(card_loc, I18N_KEY_SKILLS_KEEP_GLOBAL);
    let keep_gl_btn: NodeId = mount_skills_pill_btn(
        keep_gl_lbl.to_string(),
        format!("{keep_gl_lbl} {skill_name}"),
        EuvTone::Neutral,
        true,
        tokens,
        on_keep_gl,
    );
    let name_ren: String = skill_name.to_string();
    let st_ren: AgentClientState = state.clone();
    let on_rename_gl = move |_: &Event| {
        let store: DotAgentsSkillStore = skill_store_for_state(&st_ren);
        match store.resolve_cross_scope_duplicate(
            &name_ren,
            SkillInstallScope::WorkspaceDotAgents,
            true,
        ) {
            Ok(()) => {
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        card_loc,
                        I18N_KEY_SKILLS_MSG_RENAMED_GLOBAL_DUP,
                        &[(I18N_PH_NAME, name_ren.as_str())],
                    ),
                ));
                refresh_managed_skills_inventory(&st_ren, refresh_rev);
            }
            Err(err) => {
                let _: bool = notice_sig.set((true, err));
            }
        }
    };
    let rename_gl_lbl: &str = t(card_loc, I18N_KEY_SKILLS_RENAME_GLOBAL);
    let rename_btn: NodeId = mount_skills_pill_btn(
        rename_gl_lbl.to_string(),
        format!("{rename_gl_lbl} {skill_name}"),
        EuvTone::Primary,
        true,
        tokens,
        on_rename_gl,
    );
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_warning()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    };
    let top_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let dup_badge_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
    };
    let title_text: String = format!("{}: {skill_name}", t(card_loc, I18N_KEY_SKILLS_DUP_TITLE));
    view! {
        column {
            style: card_style
            row {
                style: top_style
                text {
                    style: title_style
                    { title_text }
                }
                row {
                    style: dup_badge_slot_style
                    { dup_badge }
                }
            }
            row {
                style: row_style
                { keep_ws_btn }
                { keep_gl_btn }
                { rename_btn }
            }
        }
    }
}

/// Mounts a single unified `.agents` skill row card displaying badges and `Load`/`Unload`, `Re-Fetch`, and `Delete` actions.
///
/// # Arguments
///
/// - `&ManagedSkillItem` - Unified local or URL-managed skill item.
/// - `bool` - Whether this skill is currently loaded in Tier 1 active context.
/// - `&AgentClientState` - Shared client state.
/// - `Signal<u64>` - Reactive managed skills revision counter.
/// - `(Signal<String>, Signal<(bool, String)>)` - Active busy indicator and status notice signals.
/// - `(Rc<Cell<bool>>, Rc<Cell<u64>>)` - Section alive flag and active poll timer slot cancelled on unmount.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted managed skill card node.
#[must_use]
fn mount_managed_skill_card(
    item: &ManagedSkillItem,
    is_active: bool,
    state: &AgentClientState,
    refresh_rev: Signal<u64>,
    (busy_sig, notice_sig): (Signal<String>, Signal<(bool, String)>),
    (poll_alive, poll_timer): (Rc<Cell<bool>>, Rc<Cell<u64>>),
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_loc: AppLocale = state.active_locale_untracked();
    let scope_badge: NodeId = view! {
        EuvBadge {
            label: I18nLabels::skill_install_scope(card_loc, item.get_scope()).to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let source_tone: EuvTone = if item.is_url_managed() {
        EuvTone::Primary
    } else {
        EuvTone::Neutral
    };
    let source_badge: NodeId = view! {
        EuvBadge {
            label: I18nLabels::skill_source_label(card_loc, item.is_url_managed()).to_string()
            tone: source_tone
            tokens: tokens
        }
    };
    let open_path: String = item.get_skill_md_path().clone();
    let open_name: String = item.get_name().clone();
    let st_open: AgentClientState = state.clone();
    let on_open = move |_: &Event| {
        st_open.open_local_file_preview(&open_path, &open_name);
    };
    let name_style: Style = style! {
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let title_btn_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(Edges::new(3.0, 6.0, 3.0, 6.0))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let title_hover: PaintStyle = style! {
        Paint::Background(pal.get_accent())
        Paint::Radius(Length::Number(geo.get_radius_sm()))
    }
    .get_paint();
    let title_a11y: String = format!(
        "{} {}",
        t(card_loc, I18N_KEY_SKILLS_A11Y_OPEN_SKILL),
        item.get_name()
    );
    let title_btn: NodeId = view! {
        row {
            style: title_btn_style
            role: A11yRole::Button
            a11y_label: title_a11y
            on_click: on_open
            text {
                style: name_style
                { item.get_name().clone() }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(title_btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(title_hover));
            }
        },
        (),
    );
    let badge_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Width::Max(Length::Percent(100.0))
        Space::Gap(Length::Number(4.0))
        Flex::Shrink(FlexFactor::None)
    };
    let badges_row: NodeId = view! {
        row {
            style: badge_row_style
            { scope_badge }
            { source_badge }
        }
    };
    if is_active {
        let active_badge: NodeId = view! {
            EuvBadge {
                label: t(card_loc, I18N_KEY_SKILLS_BADGE_ACTIVE).to_string()
                tone: EuvTone::Success
                tokens: tokens
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(badges_row, active_badge);
            },
            (),
        );
    }
    if item.get_has_duplicate_across_scopes() {
        let dup_badge: NodeId = view! {
            EuvBadge {
                label: t(card_loc, I18N_KEY_SKILLS_BADGE_DUPLICATE).to_string()
                tone: EuvTone::Warning
                tokens: tokens
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(badges_row, dup_badge);
            },
            (),
        );
    }
    let top_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(6.0))
    };
    let top_row: NodeId = view! {
        row {
            style: top_row_style
            { title_btn }
            { badges_row }
        }
    };
    let desc_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let meta_caption: String = match (item.try_get_source_url(), item.try_get_fetched_at()) {
        (Some(url), Some(ts)) if !ts.is_empty() => format!("{url} · {ts}"),
        (Some(url), _) => url.to_string(),
        (None, _) => item.get_skill_md_path().clone(),
    };
    let meta_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.0))
        Text::Color(pal.get_muted_foreground())
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let actions_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
    };
    let actions_row: NodeId = view! {
        row {
            style: actions_row_style
        }
    };
    let load_name: String = item.get_name().clone();
    let st_load: AgentClientState = state.clone();
    let toggle_btn: NodeId = if is_active {
        let on_unload = move |_: &Event| {
            st_load.unload_progressive_skill(&load_name);
            let next_rev: u64 = refresh_rev.get_untracked().wrapping_add(1);
            let _: bool = refresh_rev.set(next_rev);
        };
        mount_skills_pill_btn(
            t(card_loc, I18N_KEY_SKILLS_BTN_UNLOAD).to_string(),
            format!(
                "{} {}",
                t(card_loc, I18N_KEY_SKILLS_A11Y_UNLOAD),
                item.get_name()
            ),
            EuvTone::Neutral,
            true,
            tokens,
            on_unload,
        )
    } else {
        let on_load = move |_: &Event| {
            st_load.load_progressive_skill(&load_name);
            let next_rev: u64 = refresh_rev.get_untracked().wrapping_add(1);
            let _: bool = refresh_rev.set(next_rev);
        };
        mount_skills_pill_btn(
            t(card_loc, I18N_KEY_SKILLS_BTN_LOAD).to_string(),
            format!(
                "{} {}",
                t(card_loc, I18N_KEY_SKILLS_A11Y_LOAD),
                item.get_name()
            ),
            EuvTone::Primary,
            true,
            tokens,
            on_load,
        )
    };
    let mut action_btns: Vec<NodeId> = vec![toggle_btn];
    if item.is_url_managed() {
        let refetch_name: String = item.get_name().clone();
        let refetch_scope: SkillInstallScope = item.get_scope();
        let st_refetch: AgentClientState = state.clone();
        let ctx_refetch: Context = Context::current();
        let refetch_alive: Rc<Cell<bool>> = Rc::clone(&poll_alive);
        let refetch_timer: Rc<Cell<u64>> = Rc::clone(&poll_timer);
        let on_refetch = move |_: &Event| {
            if !busy_sig.get_untracked().is_empty() {
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let store: DotAgentsSkillStore = skill_store_for_state(&st_refetch);
                let target_name: String = refetch_name.clone();
                let _: bool =
                    busy_sig.set(t(card_loc, I18N_KEY_SKILLS_MSG_REFETCHING_REMOTE).to_string());
                let _: bool = notice_sig.set((
                    false,
                    t_replace(
                        card_loc,
                        I18N_KEY_SKILLS_MSG_REFETCHING_NAME,
                        &[(I18N_PH_NAME, target_name.as_str())],
                    ),
                ));
                let (tx, rx): SkillRefetchChannel = channel();
                let _: JoinHandle<()> = spawn(move || {
                    let res: Result<ManagedSkillItem, String> =
                        store.refetch_and_overwrite(&target_name, refetch_scope);
                    let _: Result<(), SendError<Result<ManagedSkillItem, String>>> = tx.send(res);
                });
                schedule_refetch_poll(
                    (ctx_refetch.clone(), st_refetch.clone()),
                    (Rc::clone(&refetch_alive), Rc::clone(&refetch_timer)),
                    rx,
                    refresh_rev,
                    busy_sig,
                    notice_sig,
                );
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: &Context = &ctx_refetch;
                let _: &String = &refetch_name;
                let _: SkillInstallScope = refetch_scope;
                let _: &AgentClientState = &st_refetch;
                let _: &Rc<Cell<bool>> = &refetch_alive;
                let _: &Rc<Cell<u64>> = &refetch_timer;
                let _: bool = notice_sig.set((
                    true,
                    t(card_loc, I18N_KEY_SKILLS_ERR_WASM_FETCH).to_string(),
                ));
            }
        };
        let refetch_btn: NodeId = mount_skills_pill_btn(
            t(card_loc, I18N_KEY_SKILLS_BTN_REFETCH).to_string(),
            format!(
                "{} {}",
                t(card_loc, I18N_KEY_SKILLS_A11Y_REFETCH),
                item.get_name()
            ),
            EuvTone::Neutral,
            true,
            tokens,
            on_refetch,
        );
        action_btns.push(refetch_btn);
    }
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for btn in action_btns.into_iter() {
                tree.append_child(actions_row, btn);
            }
        },
        (),
    );
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    };
    view! {
        column {
            style: card_style
            { top_row }
            text {
                style: desc_style
                { item.get_description().clone() }
            }
            text {
                style: meta_style
                { meta_caption }
            }
            { actions_row }
        }
    }
}

/// Mounts the minimalist responsive `.agents` Skills URL Manager section supporting URL auto-fetch, interactive collision resolution, re-fetch overwrite, safe delete, and Load/Unload.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive Skills Manager container ready to embed in the Skills panel.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_skills_manager_section(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    view! {
        SkillsManagerSection {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the skills registry manager section backing [`SkillsManagerSection`].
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
pub(crate) fn render_skills_manager_section(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_loc: AppLocale = state.active_locale_untracked();
    let url_input_sig: Signal<String> = Signal::new(String::new());
    let scope_idx_sig: Signal<usize> =
        Signal::new(SkillInstallScope::WorkspaceDotAgents.to_index());
    let refresh_rev: Signal<u64> = Signal::new(0);
    let conflict_sig: Signal<Option<SkillNameConflict>> = Signal::new(None);
    let busy_sig: Signal<String> = Signal::new(String::new());
    let notice_sig: Signal<(bool, String)> = Signal::new((false, String::new()));
    let skills_rev_sig: Signal<u64> = state.get_skills_revision();
    let lifted_conflict_sig: Signal<Option<String>> = state.get_skill_conflict_dialog();
    let loc_sig: Signal<AppLocale> = state.get_active_locale();
    let prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let poll_alive: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let active_poll_timer: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let input_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
    };
    let st_hdr: AgentClientState = state.clone();
    let build_header_controls = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let scope_idx: usize = scope_idx_sig.get();
        let scope_label: &str = if scope_idx == 1 {
            t(card_loc, I18N_KEY_SKILLS_SCOPE_BTN_GLOBAL)
        } else {
            t(card_loc, I18N_KEY_SKILLS_SCOPE_BTN_WORKSPACE)
        };
        let on_toggle_scope = move |_: &Event| {
            let next_idx: usize = if scope_idx_sig.get_untracked() == 0 {
                1
            } else {
                0
            };
            let _: bool = scope_idx_sig.set(next_idx);
        };
        let scope_btn: NodeId = mount_skills_pill_btn(
            scope_label.to_string(),
            t(card_loc, I18N_KEY_SKILLS_A11Y_TOGGLE_SCOPE).to_string(),
            EuvTone::Neutral,
            false,
            live_tok,
            on_toggle_scope,
        );
        let st_ref: AgentClientState = st_hdr.clone();
        let on_refresh = move |_: &Event| {
            refresh_managed_skills_inventory(&st_ref, refresh_rev);
        };
        let refresh_btn: NodeId = mount_skills_pill_btn(
            t(card_loc, I18N_KEY_SKILLS_BTN_REFRESH).to_string(),
            t(card_loc, I18N_KEY_SKILLS_A11Y_REFRESH).to_string(),
            EuvTone::Neutral,
            false,
            live_tok,
            on_refresh,
        );
        vec![scope_btn, refresh_btn]
    };
    let hdr_controls_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Max(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_controls_row: NodeId = view! {
        row {
            style: hdr_controls_style
            bind_children: build_header_controls
        }
    };
    let st_fetch_slot: AgentClientState = state.clone();
    let fetch_slot_alive: Rc<Cell<bool>> = Rc::clone(&poll_alive);
    let fetch_slot_timer: Rc<Cell<u64>> = Rc::clone(&active_poll_timer);
    let build_fetch_btn = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let busy_text: String = busy_sig.get();
        let is_busy: bool = !busy_text.is_empty();
        let st_fetch: AgentClientState = st_fetch_slot.clone();
        let ctx_fetch: Context = Context::current();
        let fetch_alive: Rc<Cell<bool>> = Rc::clone(&fetch_slot_alive);
        let fetch_timer: Rc<Cell<u64>> = Rc::clone(&fetch_slot_timer);
        let on_fetch = move |_: &Event| {
            if !busy_sig.get_untracked().is_empty() {
                return;
            }
            let raw_url: String = url_input_sig.get_untracked().trim().to_string();
            if raw_url.is_empty() {
                let _: bool =
                    notice_sig.set((true, t(card_loc, I18N_KEY_SKILLS_ERR_EMPTY_URL).to_string()));
                return;
            }
            let target_scope: SkillInstallScope =
                SkillInstallScope::from_index(scope_idx_sig.get_untracked());
            #[cfg(not(target_arch = "wasm32"))]
            {
                let store: DotAgentsSkillStore = skill_store_for_state(&st_fetch);
                let fetching_msg: String =
                    t(card_loc, I18N_KEY_SKILLS_MSG_FETCHING_REMOTE).to_string();
                let _: bool = busy_sig.set(fetching_msg.clone());
                let _: bool = notice_sig.set((false, fetching_msg));
                let (tx, rx): SkillFetchChannel = channel();
                let _: JoinHandle<()> = spawn(move || {
                    let res: Result<SkillFetchOutcome, String> =
                        store.fetch_from_url(&raw_url, target_scope, None);
                    let _: Result<(), SendError<Result<SkillFetchOutcome, String>>> = tx.send(res);
                });
                schedule_fetch_poll(
                    (ctx_fetch.clone(), st_fetch.clone()),
                    (Rc::clone(&fetch_alive), Rc::clone(&fetch_timer)),
                    rx,
                    refresh_rev,
                    conflict_sig,
                    (busy_sig, notice_sig),
                    url_input_sig,
                );
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: &Context = &ctx_fetch;
                let _: SkillInstallScope = target_scope;
                let _: &AgentClientState = &st_fetch;
                let _: &Rc<Cell<bool>> = &fetch_alive;
                let _: &Rc<Cell<u64>> = &fetch_timer;
                let _: bool = notice_sig.set((
                    true,
                    t(card_loc, I18N_KEY_SKILLS_ERR_WASM_FETCH).to_string(),
                ));
            }
        };
        let fetch_lbl: &str = if is_busy {
            t(card_loc, I18N_KEY_SKILLS_BTN_FETCHING)
        } else {
            t(card_loc, I18N_KEY_SKILLS_BTN_FETCH)
        };
        let fetch_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let fetch_btn: NodeId = view! {
            EuvButton {
                label: fetch_lbl.to_string()
                tokens: live_tok
                ghost()
                small()
                style: fetch_btn_style
                on_click: on_fetch
            }
        };
        vec![fetch_btn]
    };
    let fetch_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let fetch_slot: NodeId = view! {
        row {
            style: fetch_slot_style
            bind_children: build_fetch_btn
        }
    };
    let url_field_input: NodeId = view! {
        EuvInput {
            value: url_input_sig
            placeholder: t(card_loc, I18N_KEY_SKILLS_URL_PLACEHOLDER).to_string()
            tokens: tokens
            trailing: fetch_slot
        }
    };
    let add_bar_row: NodeId = view! {
        column {
            style: input_wrap_style
            { url_field_input }
        }
    };
    let build_notice = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let (is_err, msg): (bool, String) = notice_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let tone: EuvTone = if is_err {
            EuvTone::Destructive
        } else {
            EuvTone::Primary
        };
        let alert: NodeId = view! {
            EuvAlert {
                title: t(card_loc, I18N_KEY_SKILLS_NOTICE_TITLE).to_string()
                description: msg
                tone: tone
                tokens: live_tok
            }
        };
        vec![alert]
    };
    let notice_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let notice_host: NodeId = view! {
        column {
            style: notice_host_style
            bind_children: build_notice
        }
    };
    let st_conflict: AgentClientState = state.clone();
    let build_conflict_host = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let _: u64 = refresh_rev.get();
        let _: usize = prog_sig.get().get_discovered().len();
        let mut nodes: Vec<NodeId> = Vec::new();
        if let Some(conflict) = conflict_sig.get() {
            nodes.push(mount_skill_conflict_card(
                &conflict,
                &st_conflict,
                refresh_rev,
                conflict_sig,
                notice_sig,
                live_tok,
            ));
        }
        let store: DotAgentsSkillStore = skill_store_for_state(&st_conflict);
        let items: Vec<ManagedSkillItem> = store.list_skills();
        let mut seen_dups: BTreeSet<String> = BTreeSet::new();
        for item in items.iter() {
            if item.get_has_duplicate_across_scopes()
                && seen_dups.insert(item.get_name().to_ascii_lowercase())
            {
                nodes.push(mount_cross_scope_duplicate_card(
                    item.get_name(),
                    &st_conflict,
                    refresh_rev,
                    notice_sig,
                    live_tok,
                ));
            }
        }
        nodes
    };
    let conflict_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let conflict_host: NodeId = view! {
        column {
            style: conflict_host_style
            bind_children: build_conflict_host
        }
    };
    let st_list: AgentClientState = state.clone();
    let list_poll_alive: Rc<Cell<bool>> = Rc::clone(&poll_alive);
    let list_poll_timer: Rc<Cell<u64>> = Rc::clone(&active_poll_timer);
    let build_skill_list = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_loc: AppLocale = loc_sig.get();
        let _: u64 = refresh_rev.get();
        let _: u64 = skills_rev_sig.get();
        let prog: ProgressiveContextState = prog_sig.get();
        let store: DotAgentsSkillStore = skill_store_for_state(&st_list);
        let items: Vec<ManagedSkillItem> = store.list_skills();
        if items.is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: t(cur_loc, I18N_KEY_SKILLS_MGR_EMPTY_TITLE).to_string()
                    description: t(cur_loc, I18N_KEY_SKILLS_MGR_EMPTY_DESC).to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
        }
        let mut cards: Vec<NodeId> = Vec::with_capacity(items.len());
        for item in items.iter() {
            let active: bool = prog
                .get_active_skills()
                .keys()
                .any(|k: &String| k.eq_ignore_ascii_case(item.get_name()));
            cards.push(mount_managed_skill_card(
                item,
                active,
                &st_list,
                refresh_rev,
                (busy_sig, notice_sig),
                (Rc::clone(&list_poll_alive), Rc::clone(&list_poll_timer)),
                live_tok,
            ));
        }
        cards
    };
    let list_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let list_host: NodeId = view! {
        column {
            style: list_host_style
            bind_children: build_skill_list
        }
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(120.0))
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let card_hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let subtitle_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(pal.get_muted_foreground())
    };
    let add_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::None)
    };
    let root_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let skills_mgr_title: &str = t(card_loc, I18N_KEY_SKILLS_MGR_TITLE);
    let skills_mgr_sub: &str = t(card_loc, I18N_KEY_SKILLS_MGR_SUB);
    let root_node: NodeId = view! {
        column {
            style: root_style
            column {
                style: add_card_style
                row {
                    style: card_hdr_row_style
                    text {
                        style: title_style
                        { skills_mgr_title }
                    }
                    { hdr_controls_row }
                }
                text {
                    style: subtitle_style
                    { skills_mgr_sub }
                }
                { add_bar_row }
                { notice_host }
            }
            { conflict_host }
            { list_host }
        }
    };
    let ctx_cleanup: Context = Context::current();
    let (conflict_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            poll_alive.set(false);
            let pending_tid: u64 = active_poll_timer.replace(0);
            if pending_tid != 0 {
                ctx_cleanup.cancel_timeout(pending_tid);
            }
        });
        let _: Effect = Effect::new(move || {
            let has_conflict: bool = conflict_sig.get().is_some();
            let next_lifted: Option<String> = has_conflict.then(|| "skill_conflict".to_string());
            let _: bool = lifted_conflict_sig.set_if_changed(next_lifted);
        });
        Effect::new(move || {
            if lifted_conflict_sig.get().is_none() && conflict_sig.get_untracked().is_some() {
                let _: bool = conflict_sig.set(None);
            }
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, conflict_scope);
        },
        (),
    );
    root_node
}
