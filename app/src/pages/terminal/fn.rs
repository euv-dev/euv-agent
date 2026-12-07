use super::*;

/// Mounts the unified Center Terminal, Execution Target Switcher (PC <-> Mobile), 5-Tier YOLO/Permission bar, and Virtualized Log Viewer panel.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted terminal workbench panel handle.
#[must_use]
pub fn mount_terminal_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let target_idx: Signal<usize> = Signal::new(
        if state.get_execution_target().get_untracked() == ExecutionTarget::RemotePeer {
            1
        } else {
            0
        },
    );
    let target_seg: NodeId = view! {
        EuvSegmented {
            options: vec![TARGET_LABEL_LOCAL.to_string(), TARGET_LABEL_REMOTE.to_string()]
            selected: target_idx
            tokens: tokens
        }
    };
    let perm_options: Vec<String> = vec![
        PERM_KEY_ASK.to_string(),
        PERM_KEY_PLAN.to_string(),
        PERM_KEY_ACCEPT_EDITS.to_string(),
        PERM_KEY_AUTO.to_string(),
        PERM_KEY_YOLO.to_string(),
    ];
    let perm_idx: Signal<usize> = Signal::new(
        match state.get_permission_policy().get_untracked().get_mode() {
            PermissionMode::AskAlways => 0,
            PermissionMode::PlanReadOnly => 1,
            PermissionMode::AcceptEdits => 2,
            PermissionMode::AutoSafe => 3,
            PermissionMode::Yolo => 4,
        },
    );
    let perm_seg: NodeId = view! {
        EuvSegmented {
            options: perm_options
            selected: perm_idx
            tokens: tokens
        }
    };
    let target_sig: Signal<ExecutionTarget> = state.get_execution_target();
    let perm_policy_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let st_perm: AgentClientState = state.clone();
    let (policy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let ext_target_idx: usize = match target_sig.get() {
                ExecutionTarget::Local => 0,
                ExecutionTarget::RemotePeer => 1,
            };
            let _: bool = target_idx.set_if_changed(ext_target_idx);
        });
        let _: Effect = Effect::new(move || {
            let ext_perm_idx: usize = match perm_policy_sig.get().get_mode() {
                PermissionMode::AskAlways => 0,
                PermissionMode::PlanReadOnly => 1,
                PermissionMode::AcceptEdits => 2,
                PermissionMode::AutoSafe => 3,
                PermissionMode::Yolo => 4,
            };
            let _: bool = perm_idx.set_if_changed(ext_perm_idx);
        });
        let _: Effect = Effect::new(move || {
            let next_target: ExecutionTarget = if target_idx.get() == 1 {
                ExecutionTarget::RemotePeer
            } else {
                ExecutionTarget::Local
            };
            let _: bool = target_sig.set_if_changed(next_target);
        });
        Effect::new(move || {
            let desired: PermissionMode = match perm_idx.get() {
                1 => PermissionMode::PlanReadOnly,
                2 => PermissionMode::AcceptEdits,
                3 => PermissionMode::AutoSafe,
                4 => PermissionMode::Yolo,
                _ => PermissionMode::AskAlways,
            };
            if st_perm.get_permission_policy().get_untracked().get_mode() != desired {
                st_perm.set_permission_mode(desired);
            }
        })
    });
    let target_wrap_style: Style = style! {
        Width(Length::Px(190.0))
        MaxWidth(Length::Percent(100.0))
        FlexShrink(0.0)
        FlexDirection::Column
    };
    let target_wrap: NodeId = view! {
        column {
            style: target_wrap_style
            { target_seg }
        }
    };
    let perm_wrap_style: Style = style! {
        Width(Length::Px(360.0))
        MaxWidth(Length::Percent(100.0))
        FlexShrink(1.0)
        FlexDirection::Column
    };
    let perm_wrap: NodeId = view! {
        column {
            style: perm_wrap_style
            { perm_seg }
        }
    };
    let policy_bar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(target_wrap)
        .right_item(perm_wrap)
        .mount();
    let cmd_input: NodeId = view! {
        EuvInput {
            value: state.get_terminal_cmd_input()
            placeholder: TERM_CMD_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let st_run: AgentClientState = state.clone();
    let on_run = move |_: &UiEvent| {
        let cmd: String = st_run.get_terminal_cmd_input().get_untracked();
        st_run.run_command(&cmd);
    };
    let run_btn: NodeId = view! {
        EuvButton {
            label: TERM_BTN_RUN.to_string()
            tokens: tokens
            small()
            on_click: on_run
        }
    };
    let st_git: AgentClientState = state.clone();
    let on_git = move |_: &UiEvent| {
        st_git.run_command(TERM_QUICK_GIT_STATUS);
    };
    let git_btn: NodeId = view! {
        EuvButton {
            label: TERM_BTN_GIT_STATUS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_git
        }
    };
    let logs_sig_clear: Signal<Vec<LogEntry>> = state.get_log_entries();
    let on_clear_logs = move |_: &UiEvent| {
        let _: bool = logs_sig_clear.set(Vec::new());
    };
    let clear_btn: NodeId = view! {
        EuvButton {
            label: TERM_BTN_CLEAR_LOGS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_clear_logs
        }
    };
    let run_actions: NodeId = EuvActionRow::new()
        .child(run_btn)
        .child(git_btn)
        .child(clear_btn)
        .mount();
    let log_viewer: NodeId = EuvLogViewer::new(state.get_log_entries(), tokens)
        .title(TERM_LOG_VIEWER_TITLE)
        .viewport_height(380.0)
        .follow_tail(true)
        .mount();
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(SPACE_SM))
    };
    let panel_node: NodeId = view! {
        column {
            style: panel_style
            { policy_bar }
            { cmd_input }
            { run_actions }
            { log_viewer }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(panel_node, policy_scope);
        },
        (),
    );
    panel_node
}
