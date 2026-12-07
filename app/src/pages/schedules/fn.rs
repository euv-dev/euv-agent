use super::*;

/// Mounts the Scheduled Tasks center workbench panel allowing users to create, toggle, run immediately, and delete recurring agent tasks.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable Scheduled Tasks panel handle.
#[must_use]
pub fn mount_schedules_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let form_notice: Signal<String> = Signal::new(String::new());
    let name_input: NodeId = view! {
        EuvInput {
            value: state.get_schedule_form_name()
            placeholder: SCHED_FIELD_NAME_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: SCHED_FIELD_NAME_LABEL.to_string()
            error: String::new()
            control: name_input
            tokens: tokens
        }
    };
    let prompt_input: NodeId = view! {
        EuvInput {
            value: state.get_schedule_form_prompt()
            placeholder: SCHED_FIELD_PROMPT_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let prompt_field: NodeId = view! {
        EuvField {
            label: SCHED_FIELD_PROMPT_LABEL.to_string()
            error: String::new()
            control: prompt_input
            tokens: tokens
        }
    };
    let interval_options: Vec<String> = SCHEDULE_INTERVAL_LABELS
        .iter()
        .map(|s: &&str| (*s).to_string())
        .collect();
    let interval_seg: NodeId = view! {
        EuvSegmented {
            options: interval_options
            selected: state.get_schedule_form_interval_idx()
            tokens: tokens
        }
    };
    let interval_field: NodeId = view! {
        EuvField {
            label: SCHED_FIELD_INTERVAL_LABEL.to_string()
            error: String::new()
            control: interval_seg
            tokens: tokens
        }
    };
    let st_add: AgentClientState = state.clone();
    let notice_add: Signal<String> = form_notice;
    let on_add = move |_: &UiEvent| match st_add.add_scheduled_task_from_form() {
        Ok(created) => {
            let _: bool = notice_add.set(format!(
                "Added `{}` ({})",
                created.get_name(),
                format_schedule_interval(created.get_interval_secs())
            ));
        }
        Err(err_msg) => {
            let _: bool = notice_add.set(err_msg);
        }
    };
    let add_btn: NodeId = view! {
        EuvButton {
            label: SCHED_BTN_ADD.to_string()
            tokens: tokens
            on_click: on_add
        }
    };
    let build_notice = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let msg: String = form_notice.get();
        if msg.is_empty() {
            return Vec::new();
        }
        let notice_style: Style = style! {
            FontSize(12.0)
            TextColor(live_tok.get_palette().get_muted_foreground())
        };
        let node: NodeId = view! {
            text {
                style: notice_style
                { msg }
            }
        };
        vec![node]
    };
    let action_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let notice_host_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Row
        AlignItems::Center
    };
    let form_body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let form_body: NodeId = view! {
        column {
            style: form_body_style
            { name_field }
            { prompt_field }
            { interval_field }
            row {
                style: action_row_style
                { add_btn }
                row {
                    style: notice_host_style
                    bind_children: build_notice
                }
            }
        }
    };
    let create_section: NodeId = EuvSection::new(SCHED_SEC_CREATE_TITLE.to_string(), tokens)
        .subtitle(SCHED_SEC_CREATE_SUB)
        .child(form_body)
        .mount();
    let tasks_sig: Signal<Vec<ScheduledAgentTask>> = state.get_scheduled_tasks();
    let st_list: AgentClientState = state.clone();
    let build_task_cards = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let tasks: Vec<ScheduledAgentTask> = tasks_sig.get();
        if tasks.is_empty() {
            let empty_style: Style = style! {
                FontSize(12.5)
                TextColor(lp.get_muted_foreground())
                Padding(Edges::new(SPACE_SM, 0.0, SPACE_SM, 0.0))
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { SCHED_EMPTY_LABEL }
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
                        SCHED_BADGE_ACTIVE.to_string()
                    } else {
                        SCHED_BADGE_PAUSED.to_string()
                    }
                    tone: if is_enabled {
                        EuvTone::Success
                    } else {
                        EuvTone::Neutral
                    }
                    tokens: live_tok
                }
            };
            let interval_badge: NodeId = view! {
                EuvBadge {
                    label: format_schedule_interval(task.get_interval_secs())
                    tone: EuvTone::Primary
                    tokens: live_tok
                }
            };
            let tid_run: String = task.get_id().clone();
            let st_run: AgentClientState = st_list.clone();
            let on_run = move |_: &UiEvent| {
                let _: bool = st_run.run_scheduled_task_now(&tid_run);
            };
            let run_btn: NodeId = view! {
                EuvButton {
                    label: SCHED_BTN_RUN_NOW.to_string()
                    tokens: live_tok
                    small()
                    on_click: on_run
                }
            };
            let tid_toggle: String = task.get_id().clone();
            let st_toggle: AgentClientState = st_list.clone();
            let on_toggle = move |_: &UiEvent| {
                st_toggle.toggle_scheduled_task(&tid_toggle);
            };
            let toggle_btn: NodeId = view! {
                EuvButton {
                    label: if is_enabled {
                        SCHED_BTN_PAUSE.to_string()
                    } else {
                        SCHED_BTN_RESUME.to_string()
                    }
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_toggle
                }
            };
            let tid_del: String = task.get_id().clone();
            let st_del: AgentClientState = st_list.clone();
            let on_del = move |_: &UiEvent| {
                st_del.delete_scheduled_task(&tid_del);
            };
            let del_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Trash,
                SCHED_BTN_DELETE,
                SHELL_ICON_BTN_SIZE_PX,
                live_tok,
                on_del,
            );
            let title_style: Style = style! {
                FontSize(13.5)
                FontWeight::SemiBold
                TextColor(lp.get_foreground())
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let prompt_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(12.5)
                TextColor(lp.get_foreground())
            };
            let next_caption: String = if !is_enabled {
                SCHEDULE_STATUS_PAUSED.to_string()
            } else {
                let rem: u64 = task.get_next_run_epoch_secs().saturating_sub(now_epoch);
                if rem == 0 {
                    "Due now".to_string()
                } else if rem >= 60 {
                    format!("Next in {}m {}s", rem / 60, rem % 60)
                } else {
                    format!("Next in {rem}s")
                }
            };
            let meta_text: String = format!(
                "Runs: {} · Last: {} · {} · {}",
                task.get_run_count(),
                task.get_last_run_at(),
                next_caption,
                task.get_last_status()
            );
            let meta_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(11.5)
                TextColor(lp.get_muted_foreground())
            };
            let top_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                JustifyContent::SpaceBetween
                Gap(SPACE_XS)
            };
            let badges_row_style: Style = style! {
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
                FlexShrink(0.0)
            };
            let btn_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                JustifyContent::End
                Gap(SPACE_XS)
            };
            let card_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::all(SPACE_SM))
                Background(lp.get_card())
                Border::new(lg.get_border_width(), lp.get_border())
                Radius(lg.get_radius_md())
            };
            let card_node: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: top_row_style
                        text {
                            style: title_style
                            { task.get_name().clone() }
                        }
                        row {
                            style: badges_row_style
                            { interval_badge }
                            { status_badge }
                        }
                    }
                    text {
                        style: prompt_style
                        { task.get_prompt().clone() }
                    }
                    text {
                        style: meta_style
                        { meta_text }
                    }
                    row {
                        style: btn_row_style
                        { run_btn }
                        { toggle_btn }
                        { del_btn }
                    }
                }
            };
            cards.push(card_node);
        }
        cards
    };
    let list_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let list_host: NodeId = view! {
        column {
            style: list_col_style
            bind_children: build_task_cards
        }
    };
    let list_section: NodeId = EuvSection::new(SCHED_SEC_LIST_TITLE.to_string(), tokens)
        .subtitle(SCHED_SEC_LIST_SUB)
        .child(list_host)
        .mount();
    let heading_style: Style = style! {
        FontSize(18.0)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let sub_style: Style = style! {
        FontSize(12.5)
        TextColor(pal.get_muted_foreground())
    };
    let hdr_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(4.0)
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pad: Edges = Edges::new(
        SPACE_MD,
        SPACE_MD + init_safe.get_right().max(0.0),
        SPACE_MD + init_safe.get_bottom().max(0.0),
        SPACE_MD + init_safe.get_left().max(0.0),
    );
    let inner_col_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(CENTER_READING_MAX_WIDTH_PX))
        AlignSelf::Center
        FlexDirection::Column
        Gap(SPACE_MD)
        Padding(init_pad)
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Overflow::Scroll
        Background(pal.get_background())
    };
    let mut inner_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: inner_col
                style: inner_col_style
                column {
                    style: hdr_col_style
                    text {
                        style: heading_style
                        { SCHED_PAGE_TITLE }
                    }
                    text {
                        style: sub_style
                        { SCHED_PAGE_SUBTITLE }
                    }
                }
                { create_section }
                { list_section }
            }
        }
    };
    let ctx: Context = current_context();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                SPACE_MD,
                SPACE_MD + safe.get_right().max(0.0),
                SPACE_MD + safe.get_bottom().max(0.0),
                SPACE_MD + safe.get_left().max(0.0),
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
