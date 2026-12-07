use super::*;

/// Mounts the Antigravity Swarm workbench panel inside the single unified workspace with spawn controls, Kanban lanes, and `@mention` board.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable Swarm panel handle.
#[must_use]
pub fn mount_swarm_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let name_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_name_input()
            placeholder: SWARM_PLACEHOLDER_NAME.to_string()
            tokens: tokens
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_NAME.to_string()
            error: String::new()
            control: name_input
            tokens: tokens
        }
    };
    let brief_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_brief_input()
            placeholder: SWARM_PLACEHOLDER_BRIEF.to_string()
            tokens: tokens
        }
    };
    let brief_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_BRIEF.to_string()
            error: String::new()
            control: brief_input
            tokens: tokens
        }
    };
    let tasks_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_tasks_input()
            placeholder: SWARM_PLACEHOLDER_TASKS.to_string()
            tokens: tokens
        }
    };
    let tasks_field: NodeId = view! {
        EuvField {
            label: SWARM_FIELD_TASKS.to_string()
            error: String::new()
            control: tasks_input
            tokens: tokens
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
            tokens: tokens
        }
    };
    let pal: ThemePalette = tokens.get_palette();
    let ws_desc_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        TextColor(pal.get_muted_foreground())
    };
    let ws_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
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
            tokens: tokens
        }
    };
    let st_spawn: AgentClientState = state.clone();
    let on_spawn = move |_: &UiEvent| {
        let name: String = st_spawn.get_swarm_name_input().get_untracked();
        let brief: String = st_spawn.get_swarm_brief_input().get_untracked();
        let tasks_raw: String = st_spawn.get_swarm_tasks_input().get_untracked();
        let tasks: Vec<String> = tasks_raw
            .split(',')
            .map(|part: &str| part.trim().to_string())
            .filter(|part: &String| !part.is_empty())
            .collect();
        let workspace: SwarmWorkspaceMode = match st_spawn.get_swarm_ws_mode_idx().get_untracked() {
            1 => SwarmWorkspaceMode::Share,
            2 => SwarmWorkspaceMode::Branch,
            _ => SwarmWorkspaceMode::Inherit,
        };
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
            tokens: tokens
            small()
            on_click: on_spawn
        }
    };
    let spawn_actions: NodeId = EuvActionRow::new().child(spawn_btn).mount();
    let spawn_section: NodeId = EuvSection::new(SWARM_SEC_SPAWN_TITLE.to_string(), tokens)
        .subtitle(SWARM_SEC_SPAWN_SUB)
        .child(name_field)
        .child(brief_field)
        .child(tasks_field)
        .child(ws_row)
        .child(spawn_actions)
        .mount();
    let kanban: NodeId = EuvKanbanBoard::new(state.get_swarm_kanban_columns(), tokens).mount();
    let kanban_section: NodeId = EuvSection::new(SWARM_SEC_KANBAN_TITLE.to_string(), tokens)
        .subtitle(SWARM_SEC_KANBAN_SUB)
        .child(kanban)
        .mount();
    let swarm_sig: Signal<SwarmSession> = state.get_swarm_session();
    let build_board_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let session: SwarmSession = swarm_sig.get();
        if session.get_board().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: SWARM_BOARD_EMPTY_TITLE.to_string()
                    description: SWARM_BOARD_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
        }
        let items: Vec<EuvTimelineItem> = session
            .get_board()
            .iter()
            .map(|msg: &SwarmBoardMessage| {
                EuvTimelineItem::new(
                    format!("@{}", msg.get_sender()),
                    msg.get_timestamp().clone(),
                    msg.get_body().clone(),
                )
            })
            .collect();
        let timeline: NodeId = view! {
            EuvTimeline {
                items: items
                tokens: live_tok
            }
        };
        vec![timeline]
    };
    let board_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let board_host: NodeId = view! {
        column {
            style: board_col_style
            bind_children: build_board_children
        }
    };
    let post_input: NodeId = view! {
        EuvInput {
            value: state.get_swarm_post_input()
            placeholder: SWARM_POST_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let st_post: AgentClientState = state.clone();
    let on_post = move |_: &UiEvent| {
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
    let post_btn: NodeId = view! {
        EuvButton {
            label: SWARM_BTN_POST.to_string()
            tokens: tokens
            small()
            on_click: on_post
        }
    };
    let post_actions: NodeId = EuvActionRow::new().child(post_btn).mount();
    let board_section: NodeId = EuvSection::new(SWARM_SEC_BOARD_TITLE.to_string(), tokens)
        .subtitle(SWARM_SEC_BOARD_SUB)
        .child(board_host)
        .child(post_input)
        .child(post_actions)
        .mount();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pad: Edges = Edges::new(
        SPACE_SM,
        SPACE_SM + init_safe.get_right().max(0.0),
        SPACE_SM + init_safe.get_bottom().max(0.0),
        SPACE_SM + init_safe.get_left().max(0.0),
    );
    let inner_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_MD)
        Padding(init_pad)
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Scroll
    };
    let mut inner_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                node_ref: inner_col
                style: inner_col_style
                { spawn_section }
                { kanban_section }
                { board_section }
            }
        }
    };
    let ctx: Context = current_context();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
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
