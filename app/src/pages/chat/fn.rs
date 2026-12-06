use super::*;

/// Mounts the Codex Center Chat stage with a clean centered reading lane, viewport-scaled conversation scroll area, welcome command pills when empty, inline Dynamic AI UI blocks, and anchored bottom composer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact mobile screens for tighter padding.
/// - `f32` - Active viewport logical height used to scale the conversation pane smoothly.
///
/// # Returns
///
/// - `NodeId` - Mounted chat stage column handle.
#[must_use]
pub fn mount_chat_panel(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    vp_height: f32,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let reserved_h: f32 = if is_compact { 270.0 } else { 230.0 };
    let thread_height: f32 = (vp_height - reserved_h).max(260.0);
    let chat_thread: NodeId = EuvChatThread::new(state.get_chat_messages(), tokens)
        .max_height(thread_height)
        .empty_title(CHAT_EMPTY_TITLE)
        .empty_subtitle(CHAT_EMPTY_SUBTITLE)
        .mount();
    let msg_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let st_quick: AgentClientState = state.clone();
    let build_welcome_chips = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        if !msg_sig.get().is_empty() {
            return Vec::new();
        }
        let st_m: AgentClientState = st_quick.clone();
        let on_models = move |_: &UiEvent| {
            let _: bool = st_m.get_models_modal_open().set_if_changed(true);
        };
        let models_chip: NodeId = view! {
            EuvButton {
                label: CMD_MODELS.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_models
            }
        };
        let st_s: AgentClientState = st_quick.clone();
        let on_status = move |_: &UiEvent| {
            st_s.submit_user_input(CMD_STATUS);
        };
        let status_chip: NodeId = view! {
            EuvButton {
                label: CHAT_BTN_STATUS.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_status
            }
        };
        let st_k: AgentClientState = st_quick.clone();
        let on_skills = move |_: &UiEvent| {
            st_k.submit_user_input(CMD_SKILLS);
        };
        let skills_chip: NodeId = view! {
            EuvButton {
                label: CHAT_BTN_SKILLS.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_skills
            }
        };
        let st_h: AgentClientState = st_quick.clone();
        let on_help = move |_: &UiEvent| {
            st_h.submit_user_input(CMD_HELP);
        };
        let help_chip: NodeId = view! {
            EuvButton {
                label: CHAT_BTN_HELP.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_help
            }
        };
        let chip_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            JustifyContent::Center
            AlignItems::Center
            Gap(SPACE_XS)
            Padding(Edges::new(0.0, 0.0, SPACE_XS, 0.0))
        };
        let row_node: NodeId = view! {
            row {
                style: chip_row_style
                { models_chip }
                { status_chip }
                { skills_chip }
                { help_chip }
            }
        };
        vec![row_node]
    };
    let welcome_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let welcome_host: NodeId = view! {
        column {
            style: welcome_host_style
            bind_children: build_welcome_chips
        }
    };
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
            MaxHeight(Length::Px(if is_compact { 180.0 } else { 260.0 }))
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
    let draft_sig: Signal<String> = state.get_composer_draft();
    let st_slash: AgentClientState = state.clone();
    let build_slash_suggestions = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let draft: String = draft_sig.get();
        let trimmed: &str = draft.trim_start();
        if !trimmed.starts_with('/') || trimmed.contains('\n') {
            return Vec::new();
        }
        let head_query: String = trimmed
            .split_whitespace()
            .next()
            .unwrap_or("/")
            .to_ascii_lowercase();
        let matches: Vec<(&'static str, &'static str, bool)> = HERMES_SLASH_SUGGESTIONS
            .iter()
            .copied()
            .filter(|(cmd, _, _): &(&str, &str, bool)| cmd.starts_with(head_query.as_str()))
            .take(6)
            .collect();
        if matches.is_empty() {
            return Vec::new();
        }
        let mut items: Vec<NodeId> = Vec::with_capacity(matches.len());
        for (cmd, desc, instant_exec) in matches {
            let st_pick: AgentClientState = st_slash.clone();
            let draft_target: Signal<String> = draft_sig;
            let on_pick = move |_: &UiEvent| {
                if instant_exec {
                    let _: bool = draft_target.set_if_changed(String::new());
                    st_pick.submit_user_input(cmd);
                } else {
                    let _: bool = draft_target.set_if_changed(format!("{cmd} "));
                }
            };
            let cmd_style: Style = style! {
                FontSize(12.0)
                FontWeight::SemiBold
                TextColor(lp.get_primary())
                FlexShrink(0.0)
            };
            let desc_style: Style = style! {
                FontSize(11.5)
                TextColor(lp.get_muted_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
            };
            let item_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_SM)
                Padding(Edges::new(4.0, SPACE_SM, 4.0, SPACE_SM))
                Radius(lg.get_radius_sm())
                CursorIcon::Pointer
            };
            let row_node: NodeId = view! {
                row {
                    style: item_row_style
                    on_click: on_pick
                    text {
                        style: cmd_style
                        { cmd }
                    }
                    text {
                        style: desc_style
                        { desc }
                    }
                }
            };
            items.push(row_node);
        }
        let tray_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(2.0)
            Padding(Edges::all(4.0))
            Background(lp.get_card())
            Border::new(lg.get_border_width(), lp.get_border())
            Radius(lg.get_radius_md())
            FlexShrink(0.0)
        };
        let tray: NodeId = view! {
            column {
                style: tray_style
            }
        };
        let ctx: Context = current_context();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for item in items {
                    tree.append_child(tray, item);
                }
            },
            (),
        );
        vec![tray]
    };
    let slash_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let slash_host: NodeId = view! {
        column {
            style: slash_host_style
            bind_children: build_slash_suggestions
        }
    };
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let st_composer: AgentClientState = state.clone();
    let build_composer_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let _store: ModelConfigStore = store_sig.get();
        let labels: Vec<String> = st_composer.composer_model_labels();
        let st_send: AgentClientState = st_composer.clone();
        let composer: NodeId = EuvChatComposer::new(
            st_composer.get_composer_draft(),
            st_composer.get_composer_streaming(),
            live_tok,
        )
        .placeholder(CHAT_COMPOSER_PLACEHOLDER)
        .models(labels)
        .selected_model(st_composer.get_selected_model_idx())
        .on_send(move |prompt: &str| {
            st_send.submit_user_input(prompt);
        })
        .mount();
        vec![composer]
    };
    let composer_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let composer_host: NodeId = view! {
        column {
            style: composer_wrap_style
            bind_children: build_composer_slot
        }
    };
    let model_idx_sig: Signal<usize> = state.get_selected_model_idx();
    let st_model_watch: AgentClientState = state.clone();
    let (model_pick_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let idx: usize = model_idx_sig.get();
            let store: ModelConfigStore = st_model_watch.get_model_store().get_untracked();
            if let Some(chosen) = store.get_profiles().get(idx)
                && chosen.get_id().as_str() != store.get_active_profile_id().as_str()
            {
                let _: bool = st_model_watch.select_model_profile(chosen.get_id());
            }
        })
    });
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(composer_host, model_pick_scope);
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
    let lane_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let reading_lane_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(CENTER_READING_MAX_WIDTH_PX))
        Height(Length::Percent(100.0))
        AlignSelf::Center
        FlexDirection::Column
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(lane_pad, lane_pad, lane_pad, lane_pad))
    };
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Background(pal.get_background())
    };
    view! {
        column {
            style: panel_style
            column {
                style: reading_lane_style
                column {
                    style: main_area_style
                    { chat_thread }
                    { dynamic_host }
                }
                { welcome_host }
                { slash_host }
                { composer_host }
            }
        }
    }
}
