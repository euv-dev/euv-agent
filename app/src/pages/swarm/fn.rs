use super::*;

/// Maps an [`AsyncSubAgentTaskState`] to its semantic [`EuvTone`] badge color.
///
/// # Arguments
///
/// - `AsyncSubAgentTaskState` - Current async sub-agent task state.
///
/// # Returns
///
/// - `EuvTone` - Matching semantic badge tone.
fn task_state_tone(state: AsyncSubAgentTaskState) -> EuvTone {
    match state {
        AsyncSubAgentTaskState::Queued => EuvTone::Neutral,
        AsyncSubAgentTaskState::Running | AsyncSubAgentTaskState::Waiting => EuvTone::Primary,
        AsyncSubAgentTaskState::Completed => EuvTone::Success,
        AsyncSubAgentTaskState::TimedOut | AsyncSubAgentTaskState::Cancelled => EuvTone::Warning,
        AsyncSubAgentTaskState::Failed => EuvTone::Destructive,
    }
}

/// Converts a segmented workspace index (`0=inherit`, `1=share`, `2=branch`) to [`SwarmWorkspaceMode`].
///
/// # Arguments
///
/// - `usize` - Segmented control index.
///
/// # Returns
///
/// - `SwarmWorkspaceMode` - Corresponding workspace mode variant.
fn workspace_mode_from_idx(idx: usize) -> SwarmWorkspaceMode {
    match idx {
        1 => SwarmWorkspaceMode::Share,
        2 => SwarmWorkspaceMode::Branch,
        _ => SwarmWorkspaceMode::Inherit,
    }
}

/// Builds the 1-click starter template action button for `kind` (`researcher`, `coder`, `reviewer`, `verifier`).
///
/// # Arguments
///
/// - `&str` - Button label.
/// - `&'static str` - Starter template kind identifier.
/// - `Signal<SubAgentConfigStore>` - Reactive sub-agent profile store signal.
/// - `AsyncSubAgentScheduler` - Live scheduler synchronized with saved profiles.
/// - `AgentClientState` - Shared reactive client state persisting sub-agents through `ClientConfigBundle`.
/// - `Signal<String>` - Reactive status notice signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted compact outline button.
fn mount_template_button(
    label: &str,
    kind: &'static str,
    profiles_sig: Signal<SubAgentConfigStore>,
    scheduler: AsyncSubAgentScheduler,
    state: AgentClientState,
    notice_sig: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let on_add_tpl = move |_: &Event| {
        let tpl: SubAgentProfile = SwarmSession::starter_subagent_template(kind);
        let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
        next.upsert_profile(tpl.clone());
        let clean: SubAgentConfigStore = next.sanitized();
        scheduler.define_dynamic_profile(tpl.clone());
        state.save_subagent_config_store(clean.clone());
        let _: bool = profiles_sig.set(clean);
        let _: bool = notice_sig.set(format!(
            "Added @{} ({}) profile.",
            tpl.get_name(),
            tpl.get_role()
        ));
    };
    view! {
        EuvButton {
            label: label.to_string()
            tokens: tokens
            outline()
            small()
            fill(true)
            on_click: on_add_tpl
        }
    }
}

/// Mounts the **Profiles** tab containing 1-click starter templates, custom profile editor, and live saved profile cards.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<SubAgentConfigStore>` - Reactive sub-agent configuration store signal.
/// - `AsyncSubAgentScheduler` - Live async sub-agent scheduler handle.
/// - `Signal<Vec<AsyncSubAgentTaskRecord>>` - Reactive async tasks snapshot signal.
/// - `Signal<String>` - Status notice signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Profiles tab container.
pub(crate) fn mount_profiles_tab(
    state: &AgentClientState,
    profiles_sig: Signal<SubAgentConfigStore>,
    scheduler: AsyncSubAgentScheduler,
    tasks_sig: Signal<Vec<AsyncSubAgentTaskRecord>>,
    notice_sig: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let tpl_researcher: NodeId = mount_template_button(
        SWARM_BTN_TPL_RESEARCHER,
        SUBAGENT_TEMPLATE_RESEARCHER,
        profiles_sig,
        scheduler.clone(),
        state.clone(),
        notice_sig,
        live_tok,
    );
    let tpl_coder: NodeId = mount_template_button(
        SWARM_BTN_TPL_CODER,
        SUBAGENT_TEMPLATE_CODER,
        profiles_sig,
        scheduler.clone(),
        state.clone(),
        notice_sig,
        live_tok,
    );
    let tpl_reviewer: NodeId = mount_template_button(
        SWARM_BTN_TPL_REVIEWER,
        SUBAGENT_TEMPLATE_REVIEWER,
        profiles_sig,
        scheduler.clone(),
        state.clone(),
        notice_sig,
        live_tok,
    );
    let tpl_verifier: NodeId = mount_template_button(
        SWARM_BTN_TPL_VERIFIER,
        SUBAGENT_TEMPLATE_VERIFIER,
        profiles_sig,
        scheduler.clone(),
        state.clone(),
        notice_sig,
        live_tok,
    );
    let tpl_row: NodeId = view! {
        EuvResponsiveGrid {
            tokens: live_tok
            cols_compact: 2
            cols_medium: 4
            cols_expanded: 4
            gap: SPACE_XS
            children: vec![tpl_researcher, tpl_coder, tpl_reviewer, tpl_verifier]
        }
    };
    let prof_name: Signal<String> = Signal::new(String::new());
    let prof_role: Signal<String> = Signal::new(String::new());
    let prof_model: Signal<String> = Signal::new(String::new());
    let prof_prompt: Signal<String> = Signal::new(String::new());
    let prof_ws_idx: Signal<usize> = Signal::new(0);
    let prof_read_only: Signal<bool> = Signal::new(false);
    let st_cards: AgentClientState = state.clone();
    let sched_cards: AsyncSubAgentScheduler = scheduler.clone();
    let build_profile_cards = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = cur_tok.get_palette();
        let geo: ThemeGeometry = cur_tok.get_geometry();
        let store: SubAgentConfigStore = profiles_sig.get();
        if store.get_profiles().is_empty() {
            let empty_node: NodeId = view! {
                EuvEmpty {
                    title: SWARM_PROFILES_EMPTY_TITLE.to_string()
                    description: SWARM_PROFILES_EMPTY_DESC.to_string()
                    tokens: cur_tok
                }
            };
            return vec![empty_node];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(store.get_profiles().len());
        for prof in store.get_profiles().iter() {
            let name_style: Style = style! {
                Text::Size(Length::Number(geo.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_foreground())
            };
            let meta_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(pal.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let role_badge: NodeId = view! {
                EuvBadge {
                    label: prof.get_role().clone()
                    tone: EuvTone::Primary
                    tokens: cur_tok
                }
            };
            let ws_badge: NodeId = view! {
                EuvBadge {
                    label: prof.get_workspace_mode().as_str().to_string()
                    tone: EuvTone::Neutral
                    tokens: cur_tok
                }
            };
            let ro_badge: NodeId = view! {
                EuvBadge {
                    label: if prof.get_read_only() {
                        SWARM_BADGE_READ_ONLY.to_string()
                    } else {
                        SWARM_BADGE_READ_WRITE.to_string()
                    }
                    tone: if prof.get_read_only() {
                        EuvTone::Warning
                    } else {
                        EuvTone::Success
                    }
                    tokens: cur_tok
                }
            };
            let enabled_badge: NodeId = view! {
                EuvBadge {
                    label: if prof.get_enabled() {
                        SWARM_BADGE_ROLE_ON.to_string()
                    } else {
                        SWARM_BADGE_ROLE_OFF.to_string()
                    }
                    tone: if prof.get_enabled() {
                        EuvTone::Success
                    } else {
                        EuvTone::Neutral
                    }
                    tokens: cur_tok
                }
            };
            let prof_for_spawn: SubAgentProfile = prof.clone();
            let st_spawn: AgentClientState = st_cards.clone();
            let sched_spawn: AsyncSubAgentScheduler = sched_cards.clone();
            let on_spawn_prof = move |_: &Event| {
                let brief: String = if prof_for_spawn.get_description().is_empty() {
                    SWARM_DEFAULT_SPAWN_BRIEF.to_string()
                } else {
                    prof_for_spawn.get_description().clone()
                };
                st_spawn.dispatch_swarm_command(
                    SwarmCommand::Add {
                        name: prof_for_spawn.get_name().clone(),
                        workspace: prof_for_spawn.get_workspace_mode(),
                        brief: brief.clone(),
                        count: 1,
                        tasks: Vec::new(),
                        fork: None,
                    },
                    SWARM_COORDINATOR_NAME,
                );
                let mut req: SubAgentDispatchRequest = SubAgentDispatchRequest::from_profile(
                    &prof_for_spawn,
                    brief,
                    SWARM_COORDINATOR_NAME.to_string(),
                );
                let _: &mut SubAgentDispatchRequest =
                    req.set_thread_id(st_spawn.get_active_thread_id().get_untracked());
                let rec: AsyncSubAgentTaskRecord = sched_spawn.spawn_board_task(req);
                let _: bool = tasks_sig.set(sched_spawn.list_tasks());
                let _: bool = notice_sig.set(format!(
                    "Spawned @{} (task {}).",
                    prof_for_spawn.get_name(),
                    rec.get_task_id()
                ));
            };
            let spawn_btn: NodeId = view! {
                EuvButton {
                    label: SWARM_BTN_SPAWN_SHORT.to_string()
                    tokens: cur_tok
                    small()
                    fill(true)
                    on_click: on_spawn_prof
                }
            };
            let prof_for_edit: SubAgentProfile = prof.clone();
            let on_edit_prof = move |_: &Event| {
                let ws_idx: usize = match prof_for_edit.get_workspace_mode() {
                    SwarmWorkspaceMode::Inherit => 0,
                    SwarmWorkspaceMode::Share => 1,
                    SwarmWorkspaceMode::Branch => 2,
                };
                let _: bool = prof_name.set(prof_for_edit.get_name().clone());
                let _: bool = prof_role.set(prof_for_edit.get_role().clone());
                let _: bool = prof_model.set(prof_for_edit.get_model_profile_id().clone());
                let _: bool = prof_prompt.set(prof_for_edit.get_system_prompt().clone());
                let _: bool = prof_ws_idx.set(ws_idx);
                let _: bool = prof_read_only.set(prof_for_edit.get_read_only());
                let _: bool =
                    notice_sig.set(format!("Editing @{} below.", prof_for_edit.get_name()));
            };
            let edit_btn: NodeId = view! {
                EuvButton {
                    label: SWARM_BTN_EDIT_SHORT.to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    fill(true)
                    on_click: on_edit_prof
                }
            };
            let tog_name: String = prof.get_name().clone();
            let sched_tog: AsyncSubAgentScheduler = sched_cards.clone();
            let st_tog: AgentClientState = st_cards.clone();
            let on_toggle_prof = move |_: &Event| {
                let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
                if let Some(target) = next
                    .get_mut_profiles()
                    .iter_mut()
                    .find(|p: &&mut SubAgentProfile| p.get_name().as_str() == tog_name.as_str())
                {
                    let flipped: bool = !target.get_enabled();
                    let _: &mut SubAgentProfile = target.set_enabled(flipped);
                    sched_tog.define_dynamic_profile(target.clone());
                }
                let clean: SubAgentConfigStore = next.sanitized();
                st_tog.save_subagent_config_store(clean.clone());
                let _: bool = profiles_sig.set(clean);
            };
            let toggle_btn: NodeId = view! {
                EuvButton {
                    label: if prof.get_enabled() {
                        SWARM_BADGE_ROLE_OFF.to_string()
                    } else {
                        SWARM_BADGE_ROLE_ON.to_string()
                    }
                    tokens: cur_tok
                    outline()
                    small()
                    fill(true)
                    on_click: on_toggle_prof
                }
            };
            let del_name: String = prof.get_name().clone();
            let sched_del: AsyncSubAgentScheduler = sched_cards.clone();
            let st_del: AgentClientState = st_cards.clone();
            let on_delete_prof = move |_: &Event| {
                let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
                let _: bool = next.remove_profile(&del_name);
                let _: bool = sched_del.remove_profile(&del_name);
                st_del.save_subagent_config_store(next.clone());
                let _: bool = profiles_sig.set(next);
                let _: bool = notice_sig.set(format!("Removed @{del_name} profile."));
            };
            let del_btn: NodeId = view! {
                EuvButton {
                    label: SWARM_BTN_DELETE_SHORT.to_string()
                    tokens: cur_tok
                    outline()
                    small()
                    fill(true)
                    on_click: on_delete_prof
                }
            };
            let header_left_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let actions_grid: NodeId = view! {
                EuvResponsiveGrid {
                    tokens: cur_tok
                    cols_compact: 2
                    cols_medium: 4
                    cols_expanded: 4
                    gap: SPACE_XS
                    children: vec![spawn_btn, edit_btn, toggle_btn, del_btn]
                }
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(pal.get_card())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let model_caption: String = if prof.get_model_profile_id().is_empty() {
                SWARM_LABEL_INHERIT_MODEL.to_string()
            } else {
                prof.get_model_profile_id().clone()
            };
            let summary_line: String = if prof.get_system_prompt().is_empty() {
                format!("Model: {model_caption}")
            } else {
                format!("Model: {model_caption} · {}", prof.get_system_prompt())
            };
            let card: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: header_left_style
                        text {
                            style: name_style
                            { format!("@{}", prof.get_name()) }
                        }
                        { role_badge }
                        { ws_badge }
                        { ro_badge }
                        { enabled_badge }
                    }
                    text {
                        style: meta_style
                        { summary_line }
                    }
                    { actions_grid }
                }
            };
            nodes.push(card);
        }
        nodes
    };
    let cards_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let cards_host: NodeId = view! {
        column {
            style: cards_col_style
            bind_children: build_profile_cards
        }
    };
    let profiles_section: NodeId = view! {
        EuvSection {
            title: SWARM_SEC_PROFILES_TITLE.to_string()
            subtitle: SWARM_SEC_PROFILES_SUB
            tokens: live_tok
            { tpl_row }
            { cards_host }
        }
    };
    let name_input: NodeId = view! {
        EuvInput {
            value: prof_name
            placeholder: SWARM_PLACEHOLDER_PROF_NAME.to_string()
            tokens: live_tok
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_PROF_NAME.to_string()
            error: String::new()
            control: name_input
            tokens: live_tok
        }
    };
    let role_input: NodeId = view! {
        EuvInput {
            value: prof_role
            placeholder: SWARM_PLACEHOLDER_PROF_ROLE.to_string()
            tokens: live_tok
        }
    };
    let role_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_PROF_ROLE.to_string()
            error: String::new()
            control: role_input
            tokens: live_tok
        }
    };
    let model_input: NodeId = view! {
        EuvInput {
            value: prof_model
            placeholder: SWARM_PLACEHOLDER_PROF_MODEL.to_string()
            tokens: live_tok
        }
    };
    let model_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_PROF_MODEL.to_string()
            error: String::new()
            control: model_input
            tokens: live_tok
        }
    };
    let prompt_input: NodeId = view! {
        EuvInput {
            value: prof_prompt
            placeholder: SWARM_PLACEHOLDER_PROF_PROMPT.to_string()
            tokens: live_tok
        }
    };
    let prompt_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_PROF_PROMPT.to_string()
            error: String::new()
            control: prompt_input
            tokens: live_tok
        }
    };
    let ws_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SWARM_WS_INHERIT.to_string(),
                SWARM_WS_SHARE.to_string(),
                SWARM_WS_BRANCH.to_string(),
            ]
            selected: prof_ws_idx
            tokens: live_tok
        }
    };
    let ws_field: NodeId = view! {
        EuvField {
            label: SWARM_ROW_WS_LABEL.to_string()
            error: String::new()
            control: ws_seg
            tokens: live_tok
        }
    };
    let ro_switch: NodeId = view! {
        EuvSwitch {
            checked: prof_read_only
            label: String::new()
            tokens: live_tok
        }
    };
    let ro_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let ro_row: NodeId = view! {
        EuvSettingRow {
            title: SWARM_ROW_READONLY_LABEL.to_string()
            description: SWARM_ROW_READONLY_DESC
            control: ro_switch
            divider: false
            tokens: live_tok
            style: ro_no_shrink
        }
    };
    let st_save: AgentClientState = state.clone();
    let on_save_profile = move |_: &Event| {
        let raw_name: String = prof_name.get_untracked();
        if raw_name.trim().is_empty() {
            let _: bool = notice_sig.set(SWARM_ERR_PROFILE_NAME_REQUIRED.to_string());
            return;
        }
        let raw_role: String = prof_role.get_untracked();
        let role: String = if raw_role.trim().is_empty() {
            SWARM_DEFAULT_ROLE_LABEL.to_string()
        } else {
            raw_role.trim().to_string()
        };
        let prompt_text: String = prof_prompt.get_untracked();
        let mut prof: SubAgentProfile = SubAgentProfile::new(
            raw_name.clone(),
            raw_name,
            role,
            workspace_mode_from_idx(prof_ws_idx.get_untracked()),
            prof_read_only.get_untracked(),
        );
        let mut next: SubAgentConfigStore = profiles_sig.get_untracked();
        let preserved_enabled: bool = next
            .get_profiles()
            .iter()
            .find(|existing: &&SubAgentProfile| {
                existing.get_name().as_str() == prof.get_name().trim()
            })
            .map(|existing: &SubAgentProfile| existing.get_enabled())
            .unwrap_or(true);
        let _: &mut SubAgentProfile = prof
            .set_description(prompt_text.clone())
            .set_model_profile_id(prof_model.get_untracked())
            .set_system_prompt(prompt_text)
            .set_enabled(preserved_enabled)
            .set_can_delegate(true);
        let clean_prof: SubAgentProfile = prof.sanitized();
        next.upsert_profile(clean_prof.clone());
        let clean_store: SubAgentConfigStore = next.sanitized();
        scheduler.define_dynamic_profile(clean_prof.clone());
        st_save.save_subagent_config_store(clean_store.clone());
        let _: bool = profiles_sig.set(clean_store);
        let _: bool = prof_name.set_if_changed(String::new());
        let _: bool = prof_role.set_if_changed(String::new());
        let _: bool = prof_model.set_if_changed(String::new());
        let _: bool = prof_prompt.set_if_changed(String::new());
        let _: bool = notice_sig.set(format!("Saved sub-agent @{}.", clean_prof.get_name()));
    };
    let save_btn: NodeId = view! {
        EuvButton {
            label: SWARM_BTN_SAVE_PROFILE.to_string()
            tokens: live_tok
            small()
            on_click: on_save_profile
        }
    };
    let save_actions: NodeId = view! {
        EuvActionRow {
            { save_btn }
        }
    };
    let editor_section: NodeId = view! {
        EuvSection {
            title: SWARM_SEC_NEW_PROFILE_TITLE.to_string()
            subtitle: SWARM_SEC_NEW_PROFILE_SUB
            tokens: live_tok
            { name_field }
            { role_field }
            { model_field }
            { ws_field }
            { ro_row }
            { prompt_field }
            { save_actions }
        }
    };
    let tab_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_MD))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: tab_col_style
            { profiles_section }
            { editor_section }
        }
    }
}

/// Mounts the **Roster & Kanban** tab with multi-agent collaboration trigger, live async sub-agent tasks, quick worker spawn, and Kanban board.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<SubAgentConfigStore>` - Reactive sub-agent profile store signal.
/// - `AsyncSubAgentScheduler` - Live async sub-agent scheduler handle.
/// - `Signal<Vec<AsyncSubAgentTaskRecord>>` - Reactive async task list signal.
/// - `Signal<String>` - Status notice signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Roster & Kanban tab container.
fn mount_roster_kanban_tab(
    state: &AgentClientState,
    profiles_sig: Signal<SubAgentConfigStore>,
    scheduler: AsyncSubAgentScheduler,
    tasks_sig: Signal<Vec<AsyncSubAgentTaskRecord>>,
    notice_sig: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let collab_targets: Signal<String> = Signal::new(String::new());
    let collab_goal: Signal<String> = Signal::new(String::new());
    let targets_input: NodeId = view! {
        EuvInput {
            value: collab_targets
            placeholder: SWARM_PLACEHOLDER_COLLAB_TARGETS.to_string()
            tokens: live_tok
        }
    };
    let targets_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_COLLAB_TARGETS.to_string()
            error: String::new()
            control: targets_input
            tokens: live_tok
        }
    };
    let goal_input: NodeId = view! {
        EuvInput {
            value: collab_goal
            placeholder: SWARM_PLACEHOLDER_COLLAB_GOAL.to_string()
            tokens: live_tok
        }
    };
    let goal_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_COLLAB_GOAL.to_string()
            error: String::new()
            control: goal_input
            tokens: live_tok
        }
    };
    let st_collab: AgentClientState = state.clone();
    let sched_collab: AsyncSubAgentScheduler = scheduler.clone();
    let on_collaborate = move |_: &Event| {
        let goal_text: String = collab_goal.get_untracked().trim().to_string();
        if goal_text.is_empty() {
            let _: bool = notice_sig.set(SWARM_ERR_COLLAB_GOAL_REQUIRED.to_string());
            return;
        }
        let store: SubAgentConfigStore = profiles_sig.get_untracked();
        let raw_targets: String = collab_targets.get_untracked();
        let mut target_names: Vec<String> = raw_targets
            .split(',')
            .map(|part: &str| part.trim().trim_start_matches('@'))
            .filter(|part: &&str| !part.is_empty())
            .map(SwarmSession::normalize_subagent_name)
            .collect();
        if target_names.is_empty() {
            target_names = store
                .enabled_profiles()
                .into_iter()
                .map(|p: &SubAgentProfile| p.get_name().clone())
                .collect();
        }
        if target_names.is_empty() {
            let _: bool = notice_sig.set(SWARM_ERR_NO_COLLAB_TARGETS.to_string());
            return;
        }
        let existing_names: Vec<String> = st_collab
            .get_swarm_session()
            .get_untracked()
            .get_members()
            .iter()
            .map(|m: &SwarmMember| m.get_name().clone())
            .collect();
        for name in target_names.iter() {
            let prof_opt: Option<&SubAgentProfile> = store.find_profile(name);
            let ws_mode: SwarmWorkspaceMode = prof_opt
                .map(|p: &SubAgentProfile| p.get_workspace_mode())
                .unwrap_or(SwarmWorkspaceMode::Inherit);
            if !existing_names.iter().any(|e: &String| e == name) {
                st_collab.dispatch_swarm_command(
                    SwarmCommand::Add {
                        name: name.clone(),
                        workspace: ws_mode,
                        brief: goal_text.clone(),
                        count: 1,
                        tasks: Vec::new(),
                        fork: None,
                    },
                    SWARM_COORDINATOR_NAME,
                );
            }
            let req: SubAgentDispatchRequest = match prof_opt {
                Some(prof) => SubAgentDispatchRequest::from_profile(
                    prof,
                    goal_text.clone(),
                    SWARM_COORDINATOR_NAME.to_string(),
                ),
                None => {
                    let mut fallback_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
                        name.clone(),
                        SWARM_DEFAULT_ROLE_LABEL.to_string(),
                        goal_text.clone(),
                        ws_mode,
                        false,
                        SWARM_COORDINATOR_NAME.to_string(),
                    );
                    let _: &mut SubAgentDispatchRequest =
                        fallback_req.set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS);
                    fallback_req
                }
            };
            let _: AsyncSubAgentTaskRecord = sched_collab.spawn_board_task(req);
        }
        let mentions_line: String = target_names
            .iter()
            .map(|n: &String| format!("@{n}"))
            .collect::<Vec<String>>()
            .join(" ");
        st_collab.dispatch_swarm_command(
            SwarmCommand::Post {
                sender: SWARM_COORDINATOR_NAME.to_string(),
                message: format!("{mentions_line} {goal_text}"),
            },
            SWARM_COORDINATOR_NAME,
        );
        let _: bool = tasks_sig.set(sched_collab.list_tasks());
        let _: bool = collab_goal.set_if_changed(String::new());
        let _: bool = notice_sig.set(format!(
            "Dispatched collaboration to {} agent(s): {mentions_line}",
            target_names.len()
        ));
    };
    let collab_btn: NodeId = view! {
        EuvButton {
            label: SWARM_BTN_COLLABORATE.to_string()
            tokens: live_tok
            small()
            on_click: on_collaborate
        }
    };
    let collab_actions: NodeId = view! {
        EuvActionRow {
            { collab_btn }
        }
    };
    let collab_section: NodeId = view! {
        EuvSection {
            title: SWARM_SEC_COLLAB_TITLE.to_string()
            subtitle: SWARM_SEC_COLLAB_SUB
            tokens: live_tok
            { targets_field }
            { goal_field }
            { collab_actions }
        }
    };
    let sched_refresh: AsyncSubAgentScheduler = scheduler.clone();
    let on_refresh_tasks = move |_: &Event| {
        let _: bool = tasks_sig.set(sched_refresh.list_tasks());
    };
    let refresh_btn: NodeId = view! {
        EuvButton {
            label: SWARM_BTN_REFRESH_SHORT.to_string()
            tokens: live_tok
            outline()
            small()
            on_click: on_refresh_tasks
        }
    };
    let sched_tasks: AsyncSubAgentScheduler = scheduler.clone();
    let build_async_tasks = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let tasks: Vec<AsyncSubAgentTaskRecord> = tasks_sig.get();
        if tasks.is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: SWARM_TASKS_EMPTY_TITLE.to_string()
                    description: SWARM_TASKS_EMPTY_DESC.to_string()
                    tokens: cur_tok
                }
            };
            return vec![empty];
        }
        let mut cards: Vec<NodeId> = Vec::with_capacity(tasks.len());
        for task in tasks.iter().rev() {
            let title_style: Style = style! {
                Text::Size(Length::Number(cg.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(cp.get_foreground())
            };
            let detail_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(cp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let state_badge: NodeId = view! {
                EuvBadge {
                    label: task.get_state().display_label().to_string()
                    tone: task_state_tone(task.get_state())
                    tokens: cur_tok
                }
            };
            let role_badge: NodeId = view! {
                EuvBadge {
                    label: task.get_role().clone()
                    tone: EuvTone::Neutral
                    tokens: cur_tok
                }
            };
            let left_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let top_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(cp.get_card())
                Paint::Border(Border::new(cg.get_border_width(), cp.get_border()))
                Paint::Radius(Length::Number(cg.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let preview: String = if !task.get_output().is_empty() {
                task.get_output().clone()
            } else if !task.get_error().is_empty() {
                task.get_error().clone()
            } else {
                task.get_brief().clone()
            };
            let header_text: String =
                format!("{} · @{}", task.get_task_id(), task.get_agent_name());
            let card: NodeId = if !task.get_state().is_terminal() {
                let tid: String = task.get_task_id().clone();
                let sched_cancel: AsyncSubAgentScheduler = sched_tasks.clone();
                let on_cancel = move |_: &Event| {
                    let _: bool = sched_cancel.cancel_task(&tid);
                    let _: bool = tasks_sig.set(sched_cancel.list_tasks());
                };
                let cancel_btn: NodeId = view! {
                    EuvButton {
                        label: SWARM_BTN_CANCEL_SHORT.to_string()
                        tokens: cur_tok
                        outline()
                        small()
                        on_click: on_cancel
                    }
                };
                view! {
                    column {
                        style: card_style
                        row {
                            style: top_row_style
                            row {
                                style: left_row_style
                                text {
                                    style: title_style
                                    { header_text }
                                }
                                { state_badge }
                                { role_badge }
                            }
                            { cancel_btn }
                        }
                        text {
                            style: detail_style
                            { preview }
                        }
                    }
                }
            } else {
                view! {
                    column {
                        style: card_style
                        row {
                            style: top_row_style
                            row {
                                style: left_row_style
                                text {
                                    style: title_style
                                    { header_text }
                                }
                                { state_badge }
                                { role_badge }
                            }
                        }
                        text {
                            style: detail_style
                            { preview }
                        }
                    }
                }
            };
            cards.push(card);
        }
        cards
    };
    let tasks_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let tasks_host: NodeId = view! {
        column {
            style: tasks_col_style
            bind_children: build_async_tasks
        }
    };
    let tasks_actions: NodeId = view! {
        EuvActionRow {
            { refresh_btn }
        }
    };
    let tasks_section: NodeId = view! {
        EuvSection {
            title: SWARM_SEC_TASKS_TITLE.to_string()
            subtitle: SWARM_SEC_TASKS_SUB
            tokens: live_tok
            { tasks_actions }
            { tasks_host }
        }
    };
    let name_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_name_input()
            placeholder: SWARM_PLACEHOLDER_NAME.to_string()
            tokens: live_tok
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_NAME.to_string()
            error: String::new()
            control: name_input
            tokens: live_tok
        }
    };
    let brief_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_brief_input()
            placeholder: SWARM_PLACEHOLDER_BRIEF.to_string()
            tokens: live_tok
        }
    };
    let brief_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_BRIEF.to_string()
            error: String::new()
            control: brief_input
            tokens: live_tok
        }
    };
    let tasks_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_tasks_input()
            placeholder: SWARM_PLACEHOLDER_TASKS.to_string()
            tokens: live_tok
        }
    };
    let tasks_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_TASKS.to_string()
            error: String::new()
            control: tasks_input
            tokens: live_tok
        }
    };
    let ws_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                SWARM_WS_INHERIT.to_string(),
                SWARM_WS_SHARE.to_string(),
                SWARM_WS_BRANCH.to_string(),
            ]
            selected: state.get_swarm_ws_mode_idx()
            tokens: live_tok
        }
    };
    let ws_desc_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_muted_foreground())
    };
    let ws_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let ws_control: NodeId = view! {
        column {
            style: ws_col_style
            { ws_seg }
            text {
                style: ws_desc_style
                { SWARM_ROW_WS_DESC }
            }
        }
    };
    let ws_row: NodeId = view! {
        EuvField {
            label: SWARM_ROW_WS_LABEL.to_string()
            error: String::new()
            control: ws_control
            tokens: live_tok
        }
    };
    let st_spawn: AgentClientState = state.clone();
    let on_spawn = move |_: &Event| {
        let name: String = st_spawn.get_swarm_name_input().get_untracked();
        let brief: String = st_spawn.get_swarm_brief_input().get_untracked();
        let tasks_raw: String = st_spawn.get_swarm_tasks_input().get_untracked();
        let tasks: Vec<String> = tasks_raw
            .split(',')
            .map(|part: &str| part.trim().to_string())
            .filter(|part: &String| !part.is_empty())
            .collect();
        let workspace: SwarmWorkspaceMode =
            workspace_mode_from_idx(st_spawn.get_swarm_ws_mode_idx().get_untracked());
        st_spawn.dispatch_swarm_command(
            SwarmCommand::Add {
                name: name.trim().to_string(),
                workspace,
                brief,
                count: 1,
                tasks,
                fork: None,
            },
            SWARM_COORDINATOR_NAME,
        );
    };
    let spawn_btn: NodeId = view! {
        EuvButton {
            label: SWARM_BTN_SPAWN.to_string()
            tokens: live_tok
            small()
            on_click: on_spawn
        }
    };
    let spawn_actions: NodeId = view! {
        EuvActionRow {
            { spawn_btn }
        }
    };
    let spawn_section: NodeId = view! {
        EuvSection {
            title: SWARM_SEC_SPAWN_TITLE.to_string()
            subtitle: SWARM_SEC_SPAWN_SUB
            tokens: live_tok
            { name_field }
            { brief_field }
            { tasks_field }
            { ws_row }
            { spawn_actions }
        }
    };
    let kanban: NodeId = view! {
        EuvKanbanBoard {
            columns: state.get_swarm_kanban_columns()
            tokens: live_tok
        }
    };
    let kanban_section: NodeId = view! {
        EuvSection {
            title: SWARM_SEC_KANBAN_TITLE.to_string()
            subtitle: SWARM_SEC_KANBAN_SUB
            tokens: live_tok
            { kanban }
        }
    };
    let tab_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_MD))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: tab_col_style
            { collab_section }
            { tasks_section }
            { spawn_section }
            { kanban_section }
        }
    }
}

/// Mounts the **Collaboration Board** tab rendering chronological `#seq` messages with highlighted `@mention` badges and a post bar.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Collaboration Board tab container.
fn mount_collaboration_board_tab(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let swarm_sig: Signal<SwarmSession> = state.get_swarm_session();
    let build_board_children = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = cur_tok.get_palette();
        let geo: ThemeGeometry = cur_tok.get_geometry();
        let session: SwarmSession = swarm_sig.get();
        if session.get_board().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: SWARM_BOARD_EMPTY_TITLE.to_string()
                    description: SWARM_BOARD_EMPTY_DESC.to_string()
                    tokens: cur_tok
                }
            };
            return vec![empty];
        }
        let mut cards: Vec<NodeId> = Vec::with_capacity(session.get_board().len());
        for msg in session.get_board().iter() {
            let seq_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_primary())
            };
            let sender_style: Style = style! {
                Text::Size(Length::Number(geo.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_foreground())
            };
            let ts_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Color(pal.get_muted_foreground())
            };
            let body_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(geo.get_font_body()))
                Text::Color(pal.get_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let mut mention_badges: Vec<NodeId> = Vec::new();
            if msg.get_broadcast_all() {
                let all_badge: NodeId = view! {
                    EuvBadge {
                        label: SWARM_ALL_BADGE_LABEL.to_string()
                        tone: EuvTone::Warning
                        tokens: cur_tok
                    }
                };
                mention_badges.push(all_badge);
            }
            for target in msg.get_mentions().iter() {
                let badge: NodeId = view! {
                    EuvBadge {
                        label: format!("@{target}")
                        tone: EuvTone::Primary
                        tokens: cur_tok
                    }
                };
                mention_badges.push(badge);
            }
            let mentions_row: NodeId = view! {
                EuvActionRow {
                    ..mention_badges
                }
            };
            let header_left_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let header_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(pal.get_card())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Flex::Shrink(FlexFactor::None)
            };
            let card: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: header_row_style
                        row {
                            style: header_left_style
                            text {
                                style: seq_style
                                { format!("#{}", msg.get_id()) }
                            }
                            text {
                                style: sender_style
                                { format!("@{}", msg.get_sender()) }
                            }
                            { mentions_row }
                        }
                        text {
                            style: ts_style
                            { msg.get_timestamp().clone() }
                        }
                    }
                    text {
                        style: body_style
                        { msg.get_body().clone() }
                    }
                }
            };
            cards.push(card);
        }
        cards
    };
    let board_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let board_host: NodeId = view! {
        column {
            style: board_col_style
            bind_children: build_board_children
        }
    };
    let st_post: AgentClientState = state.clone();
    let on_post = move |_: &Event| {
        let body: String = st_post.get_swarm_post_input().get_untracked();
        if !body.trim().is_empty() {
            st_post.dispatch_swarm_command(
                SwarmCommand::Post {
                    sender: SWARM_COORDINATOR_NAME.to_string(),
                    message: body,
                },
                SWARM_COORDINATOR_NAME,
            );
            let _: bool = st_post.get_swarm_post_input().set_if_changed(String::new());
        }
    };
    let post_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let post_btn: NodeId = view! {
        EuvButton {
            label: SWARM_BTN_POST.to_string()
            tokens: live_tok
            small()
            style: post_btn_style
            on_click: on_post
        }
    };
    let post_row: NodeId = view! {
        EuvInput {
            value: state.get_swarm_post_input()
            placeholder: SWARM_POST_PLACEHOLDER.to_string()
            tokens: live_tok
            trailing: post_btn
        }
    };
    view! {
        EuvSection {
            title: SWARM_SEC_BOARD_TITLE.to_string()
            subtitle: SWARM_SEC_BOARD_SUB
            tokens: live_tok
            { board_host }
            { post_row }
        }
    }
}

/// Mounts the Antigravity Swarm & Sub-Agents workbench panel with 3-tab navigation (`Profiles`, `Roster & Kanban`, `Collaboration Board`), live async task tracking, and `@mention` coordination.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable Swarm & Sub-Agents panel handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_swarm_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        SwarmPanel {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the Antigravity Swarm coordination panel backing [`SwarmPanel`].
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
pub(crate) fn render_swarm_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let scheduler: AsyncSubAgentScheduler = state.subagent_scheduler();
    let init_store: SubAgentConfigStore = scheduler.config_store_snapshot();
    let active_tab: Signal<usize> = Signal::new(0);
    let profiles_sig: Signal<SubAgentConfigStore> = Signal::new(init_store);
    let tasks_sig: Signal<Vec<AsyncSubAgentTaskRecord>> = Signal::new(scheduler.list_tasks());
    let notice_sig: Signal<String> = Signal::new(String::new());
    let heading_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading() + 1.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let swarm_loc: AppLocale = state.active_locale_untracked();
    let tabs_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(swarm_loc, I18N_KEY_SWARM_TAB_PROFILES).to_string(),
                t(swarm_loc, I18N_KEY_SWARM_TAB_ROSTER).to_string(),
                t(swarm_loc, I18N_KEY_SWARM_TAB_BOARD).to_string(),
            ]
            selected: active_tab
            tokens: live_tok
        }
    };
    let seg_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Direction(FlexDirection::Column)
    };
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let header_row: NodeId = view! {
        column {
            style: header_row_style
            text {
                style: heading_style
                { t(swarm_loc, I18N_KEY_SWARM_TITLE) }
            }
            column {
                style: seg_wrap_style
                { tabs_seg }
            }
        }
    };
    let build_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let msg: String = notice_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let cp: ThemePalette = cur_tok.get_palette();
        let notice_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(cp.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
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
    let notice_host: NodeId = view! {
        column {
            style: notice_host_style
            bind_children: build_notice
        }
    };
    let st_tabs: AgentClientState = state.clone();
    let sched_tabs: AsyncSubAgentScheduler = scheduler.clone();
    let prev_swarm_tab: Cell<usize> = Cell::new(active_tab.get_untracked());
    let build_active_tab = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let idx: usize = active_tab.get();
        let switched: bool = prev_swarm_tab.replace(idx) != idx;
        let content: NodeId = match idx {
            1 => mount_roster_kanban_tab(
                &st_tabs,
                profiles_sig,
                sched_tabs.clone(),
                tasks_sig,
                notice_sig,
                cur_tok,
            ),
            2 => mount_collaboration_board_tab(&st_tabs, cur_tok),
            _ => mount_profiles_tab(
                &st_tabs,
                profiles_sig,
                sched_tabs.clone(),
                tasks_sig,
                notice_sig,
                cur_tok,
            ),
        };
        if switched {
            let ctx_anim: Context = Context::current();
            let reduced: bool = st_tabs.get_reduced_motion().get_untracked();
            ctx_anim.get_scene().with_write(
                |tree: &mut SceneTree| {
                    animate_tab_content_enter(tree, content, reduced);
                },
                (),
            );
        }
        vec![content]
    };
    let body_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_MD))
        Flex::Shrink(FlexFactor::None)
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
            bind_children: build_active_tab
        }
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pad: Edges = Edges::new(
        SPACE_SM,
        SPACE_SM + init_safe.get_right().max(0.0),
        SPACE_SM + init_safe.get_bottom().max(0.0),
        SPACE_SM + init_safe.get_left().max(0.0),
    );
    let inner_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(init_pad)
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
    };
    let mut inner_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: inner_col
                style: inner_col_style
                { header_row }
                { notice_host }
                { body_host }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let swarm_session_sig: Signal<SwarmSession> = state.get_swarm_session();
    let sched_sync: AsyncSubAgentScheduler = scheduler.clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let _snap: SwarmSession = swarm_session_sig.get();
            let _: bool = tasks_sig.set(sched_sync.list_tasks());
        });
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                SPACE_SM,
                SPACE_SM + safe.get_right().max(0.0),
                SPACE_SM + safe.get_bottom().max(0.0),
                SPACE_SM + safe.get_left().max(0.0),
            );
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
