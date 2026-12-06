use super::*;

/// Mounts the unified PC <-> Mobile Peer Interop, Bridge Host, Dark Mode, and 17-Scheme Theme Settings modal body.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable settings modal body handle.
#[must_use]
pub fn mount_settings_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let bind_input: NodeId = view! {
        EuvInput {
            value: state.get_host_bind_input()
            placeholder: SET_FIELD_BIND_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let bind_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_BIND_LABEL.to_string()
            error: String::new()
            control: bind_input
            tokens: tokens
        }
    };
    let token_input: NodeId = view! {
        EuvInput {
            value: state.get_peer_token_input()
            placeholder: SET_FIELD_TOKEN_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let token_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_TOKEN_LABEL.to_string()
            error: String::new()
            control: token_input
            tokens: tokens
        }
    };
    let st_start: AgentClientState = state.clone();
    let on_start_host = move |_: &UiEvent| {
        let addr: String = st_start.get_host_bind_input().get_untracked();
        let tok: String = st_start.get_peer_token_input().get_untracked();
        if let Err(err_msg) = st_start.start_local_peer_host(&addr, tok) {
            st_start.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
        }
    };
    let start_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_START_HOST.to_string()
            tokens: tokens
            small()
            on_click: on_start_host
        }
    };
    let st_stop: AgentClientState = state.clone();
    let on_stop_host = move |_: &UiEvent| {
        st_stop.stop_local_peer_host();
    };
    let stop_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_STOP_HOST.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_stop_host
        }
    };
    let host_actions: NodeId = EuvActionRow::new().child(start_btn).child(stop_btn).mount();
    let host_url_sig: Signal<String> = state.get_host_bridge_url();
    let build_host_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let url_text: String = host_url_sig.get();
        let tone: EuvTone = if url_text == STATUS_BRIDGE_STOPPED {
            EuvTone::Neutral
        } else {
            EuvTone::Success
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: url_text
                tone: tone
                tokens: live_tok
            }
        };
        vec![badge]
    };
    let badge_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
    };
    let host_badge_host: NodeId = view! {
        row {
            style: badge_row_style
            bind_children: build_host_badge
        }
    };
    let pair_cell_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Column
    };
    let pair_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Start
        Gap(SPACE_SM)
    };
    let host_fields_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { bind_field }
            }
            column {
                style: pair_cell_style
                { token_field }
            }
        }
    };
    let host_section: NodeId = EuvSection::new(SET_SEC_HOST_TITLE.to_string(), tokens)
        .child(host_badge_host)
        .child(host_fields_row)
        .child(host_actions)
        .mount();
    let endpoint_input: NodeId = view! {
        EuvInput {
            value: state.get_peer_endpoint_input()
            placeholder: SET_FIELD_ENDPOINT_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let endpoint_field: NodeId = view! {
        EuvField {
            label: SET_FIELD_ENDPOINT_LABEL.to_string()
            error: String::new()
            control: endpoint_input
            tokens: tokens
        }
    };
    let st_connect: AgentClientState = state.clone();
    let on_connect = move |_: &UiEvent| {
        let ep: String = st_connect.get_peer_endpoint_input().get_untracked();
        let tok: String = st_connect.get_peer_token_input().get_untracked();
        if let Err(err_msg) = st_connect.connect_remote_peer(&ep, &tok) {
            st_connect.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
        }
    };
    let connect_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_CONNECT.to_string()
            tokens: tokens
            small()
            on_click: on_connect
        }
    };
    let st_sync: AgentClientState = state.clone();
    let on_sync = move |_: &UiEvent| {
        let _: usize = st_sync.poll_remote_events();
    };
    let sync_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_SYNC.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_sync
        }
    };
    let st_disc: AgentClientState = state.clone();
    let on_disconnect = move |_: &UiEvent| {
        st_disc.disconnect_remote_peer();
    };
    let disc_btn: NodeId = view! {
        EuvButton {
            label: SET_BTN_DISCONNECT.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_disconnect
        }
    };
    let remote_actions: NodeId = EuvActionRow::new()
        .child(connect_btn)
        .child(sync_btn)
        .child(disc_btn)
        .mount();
    let remote_section: NodeId = EuvSection::new(SET_SEC_REMOTE_TITLE.to_string(), tokens)
        .child(endpoint_field)
        .child(remote_actions)
        .mount();
    let dark_checked: Signal<bool> =
        Signal::new(state.get_theme().get_mode().get_untracked() == ThemeMode::Dark);
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let (mode_sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let is_dark: bool = theme_mode_sig.get() == ThemeMode::Dark;
            let _: bool = dark_checked.set_if_changed(is_dark);
        });
        Effect::new(move || {
            let want_mode: ThemeMode = if dark_checked.get() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            if theme_mode_sig.get_untracked() != want_mode {
                let _: bool = theme_mode_sig.set_if_changed(want_mode);
            }
        })
    });
    let dark_switch: NodeId = view! {
        EuvSwitch {
            checked: dark_checked
            label: String::new()
            tokens: tokens
        }
    };
    let dark_row: NodeId = EuvSettingRow::new(SET_ROW_DARK_LABEL.to_string(), dark_switch, tokens)
        .description(SET_ROW_DARK_DESC)
        .mount();
    let motion_switch: NodeId = view! {
        EuvSwitch {
            checked: state.get_reduced_motion()
            label: String::new()
            tokens: tokens
        }
    };
    let motion_row: NodeId =
        EuvSettingRow::new(SET_ROW_MOTION_LABEL.to_string(), motion_switch, tokens)
            .description(SET_ROW_MOTION_DESC)
            .divider(false)
            .mount();
    let mut scheme_row: EuvActionRow = EuvActionRow::new();
    for scheme in DesignScheme::all().into_iter() {
        let st_sc: AgentClientState = state.clone();
        let on_sc = move |_: &UiEvent| {
            st_sc.select_design_scheme(scheme);
        };
        let btn: NodeId = view! {
            EuvButton {
                label: scheme.as_str().to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_sc
            }
        };
        scheme_row = scheme_row.child(btn);
    }
    let scheme_bar: NodeId = scheme_row.mount();
    let appearance_section: NodeId = EuvSection::new(SET_SEC_APPEARANCE_TITLE.to_string(), tokens)
        .child(dark_row)
        .child(motion_row)
        .child(scheme_bar)
        .mount();
    let body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let body_node: NodeId = view! {
        column {
            style: body_style
            { host_section }
            { remote_section }
            { appearance_section }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(body_node, mode_sync_scope);
        },
        (),
    );
    body_node
}
