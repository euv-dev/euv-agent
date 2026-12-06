use super::*;

/// Mounts the Codex Center Chat panel containing quick commands, scrollable conversation thread, inline Dynamic AI UI blocks, and anchored composer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact mobile screens for tighter thread height.
///
/// # Returns
///
/// - `NodeId` - Mounted chat stage column handle.
#[must_use]
pub fn mount_chat_panel(state: &AgentClientState, tokens: ThemeTokens, is_compact: bool) -> NodeId {
    let st_status: AgentClientState = state.clone();
    let on_status = move |_: &UiEvent| {
        st_status.submit_user_input(CMD_STATUS);
    };
    let status_btn: NodeId = view! {
        EuvButton {
            label: CHAT_BTN_STATUS.to_string()
            tokens: tokens
            outline()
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
    let toolbar: NodeId = if is_compact {
        EuvToolbar::new(tokens)
            .surface(true)
            .left_item(status_btn)
            .left_item(help_btn)
            .right_item(target_badge_host)
            .mount()
    } else {
        EuvToolbar::new(tokens)
            .surface(true)
            .left_item(status_btn)
            .left_item(help_btn)
            .left_item(skills_btn)
            .left_item(clear_btn)
            .right_item(target_badge_host)
            .mount()
    };
    let thread_height: f32 = if is_compact { 260.0 } else { 360.0 };
    let chat_thread: NodeId = EuvChatThread::new(state.get_chat_messages(), tokens)
        .max_height(thread_height)
        .empty_title(CHAT_EMPTY_TITLE)
        .empty_subtitle(CHAT_EMPTY_SUBTITLE)
        .mount();
    let blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let st_dyn: AgentClientState = state.clone();
    let build_dynamic_strip = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let blocks: Vec<DynamicUiBlock> = blocks_sig.get();
        if blocks.is_empty() {
            return Vec::new();
        }
        let children: Vec<NodeId> = blocks
            .iter()
            .map(|block: &DynamicUiBlock| mount_dynamic_ui_block(block, &st_dyn, live_tok))
            .collect();
        let inner_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(SPACE_SM)
        };
        let dyn_scroll_style: Style = style! {
            Width(Length::Percent(100.0))
            MaxHeight(Length::Px(if is_compact { 180.0 } else { 240.0 }))
            Overflow::Scroll
        };
        let dyn_col: NodeId = view! {
            column {
                style: inner_style
            }
        };
        let ctx: Context = current_context();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for child in children.iter() {
                    tree.append_child(dyn_col, *child);
                }
            },
            (),
        );
        let strip: NodeId = view! {
            scroll {
                style: dyn_scroll_style
                { dyn_col }
            }
        };
        vec![strip]
    };
    let dyn_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(1.0)
    };
    let dynamic_host: NodeId = view! {
        column {
            style: dyn_host_style
            bind_children: build_dynamic_strip
        }
    };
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
    let main_area_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::all(SPACE_SM))
    };
    view! {
        column {
            style: panel_style
            column {
                style: main_area_style
                { toolbar }
                { chat_thread }
                { dynamic_host }
            }
            { composer }
        }
    }
}
