use super::*;

/// Mounts the primary `/` Agent Chat, Slash Command, Permission/YOLO, and Dynamic AI UI workspace page.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvPageScaffold` handle.
#[must_use]
pub fn mount_chat_page(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let st_status: AgentClientState = state.clone();
    let on_status = move |_: &UiEvent| {
        st_status.submit_user_input(CMD_STATUS);
    };
    let status_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_STATUS.to_string()
            tokens: tokens
            small()
            on_click: on_status
        }
    };
    let st_help: AgentClientState = state.clone();
    let on_help = move |_: &UiEvent| {
        st_help.submit_user_input(CMD_HELP);
    };
    let help_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_HELP.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_help
        }
    };
    let st_skills: AgentClientState = state.clone();
    let on_skills = move |_: &UiEvent| {
        st_skills.submit_user_input(CMD_SKILLS);
    };
    let skills_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_SKILLS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_skills
        }
    };
    let st_swarm: AgentClientState = state.clone();
    let on_swarm = move |_: &UiEvent| {
        st_swarm.submit_user_input(CMD_SWARM);
    };
    let swarm_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_SWARM.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_swarm
        }
    };
    let st_clear: AgentClientState = state.clone();
    let on_clear = move |_: &UiEvent| {
        st_clear.submit_user_input(CMD_CLEAR);
    };
    let clear_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_CLEAR.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_clear
        }
    };
    let target_sig: Signal<ExecutionTarget> = state.get_execution_target();
    let build_target_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let (label, tone): (&str, EuvTone) = match target_sig.get() {
            ExecutionTarget::Local => (TARGET_LABEL_LOCAL, EuvTone::Neutral),
            ExecutionTarget::RemotePeer => (TARGET_LABEL_REMOTE, EuvTone::Success),
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: label.to_string()
                tone: tone
                tokens: live_tok
            }
        };
        vec![badge]
    };
    let badge_host_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
    };
    let target_badge_host: NodeId = view! {
        row {
            style: badge_host_style
            bind_children: build_target_badge
        }
    };
    let toolbar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(status_btn)
        .left_item(help_btn)
        .left_item(skills_btn)
        .left_item(swarm_btn)
        .left_item(clear_btn)
        .right_item(target_badge_host)
        .mount();
    let chat_thread: NodeId = EuvChatThread::new(state.get_chat_messages(), tokens)
        .max_height(360.0)
        .empty_title(CHAT_EMPTY_TITLE)
        .empty_subtitle(CHAT_EMPTY_SUBTITLE)
        .mount();
    let harness_labels: Vec<String> = vec![
        HARNESS_LABEL_NATIVE.to_string(),
        HARNESS_LABEL_CLAUDE.to_string(),
        HARNESS_LABEL_CODEX.to_string(),
        HARNESS_LABEL_GEMINI.to_string(),
        HARNESS_LABEL_AGY.to_string(),
        HARNESS_LABEL_OPENCODE.to_string(),
    ];
    let st_send: AgentClientState = state.clone();
    let composer: NodeId = EuvChatComposer::new(
        state.get_composer_draft(),
        state.get_composer_streaming(),
        tokens,
    )
    .placeholder(CHAT_COMPOSER_PLACEHOLDER)
    .models(harness_labels)
    .selected_model(state.get_selected_model_idx())
    .on_send(move |prompt: &str| {
        st_send.submit_user_input(prompt);
    })
    .mount();
    let model_idx_sig: Signal<usize> = state.get_selected_model_idx();
    let harness_sig: Signal<AgentHarnessKind> = state.get_active_harness();
    let (harness_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_harness: AgentHarnessKind = match model_idx_sig.get() {
                1 => AgentHarnessKind::ClaudeCode,
                2 => AgentHarnessKind::Codex,
                3 => AgentHarnessKind::GeminiCli,
                4 => AgentHarnessKind::Antigravity,
                5 => AgentHarnessKind::OpenCode,
                _ => AgentHarnessKind::Native,
            };
            let _: bool = harness_sig.set_if_changed(next_harness);
        })
    });
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(composer, harness_scope);
        },
        (),
    );
    let thread_section: NodeId = EuvSection::new(CHAT_SEC_THREAD_TITLE.to_string(), tokens)
        .subtitle(CHAT_SEC_THREAD_SUB)
        .child(toolbar)
        .child(chat_thread)
        .child(composer)
        .mount();
    let blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let st_dyn: AgentClientState = state.clone();
    let build_dynamic_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let blocks: Vec<DynamicUiBlock> = blocks_sig.get();
        if blocks.is_empty() {
            let empty_node: NodeId = view! {
                EuvEmpty {
                    title: CHAT_DYNAMIC_EMPTY_TITLE.to_string()
                    description: CHAT_DYNAMIC_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty_node];
        }
        blocks
            .iter()
            .map(|block: &DynamicUiBlock| mount_dynamic_ui_block(block, &st_dyn, live_tok))
            .collect()
    };
    let dynamic_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_MD)
    };
    let dynamic_host: NodeId = view! {
        column {
            style: dynamic_col_style
            bind_children: build_dynamic_children
        }
    };
    let dynamic_section: NodeId = EuvSection::new(CHAT_SEC_DYNAMIC_TITLE.to_string(), tokens)
        .subtitle(CHAT_SEC_DYNAMIC_SUB)
        .child(dynamic_host)
        .mount();
    EuvPageScaffold::new(CHAT_PAGE_TITLE.to_string(), tokens)
        .subtitle(CHAT_PAGE_SUBTITLE)
        .eyebrow(CHAT_PAGE_EYEBROW)
        .badge(CHAT_PAGE_BADGE)
        .child(thread_section)
        .child(dynamic_section)
        .mount()
}
