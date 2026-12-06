use super::*;

/// Mounts the unified Center Chat stage with a single vertical scroll lane (auto-height messages & system command cards with horizontal-only inner scrolling), Hermes `/` slash-command autocomplete tray, and safe-area-padded bottom composer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact mobile screens where the floating bottom dock sits below the pane.
/// - `f32` - Active viewport logical height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted chat stage column handle.
#[must_use]
pub fn mount_chat_panel(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    _vp_height: f32,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let messages_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let msg_blocks_sig: Signal<BTreeMap<String, Vec<DynamicUiBlock>>> = state.get_message_blocks();
    let streaming_sig: Signal<bool> = state.get_composer_streaming();
    let stream_content_sig: Signal<String> = state.get_streaming_msg_content();
    let stream_author_sig: Signal<String> = state.get_streaming_msg_author();
    let st_stream: AgentClientState = state.clone();
    let build_message_stream = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let messages: Vec<ChatMessageData> = messages_sig.get();
        let blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> = msg_blocks_sig.get();
        if messages.is_empty() && !streaming_sig.get() {
            let empty_title_style: Style = style! {
                FontSize(16.0)
                FontWeight::SemiBold
                TextColor(lp.get_foreground())
            };
            let empty_sub_style: Style = style! {
                FontSize(12.5)
                TextColor(lp.get_muted_foreground())
                MaxWidth(Length::Px(520.0))
            };
            let empty_box_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                AlignItems::Center
                JustifyContent::Center
                Gap(SPACE_XS)
                Padding(Edges::new(44.0, SPACE_MD, 32.0, SPACE_MD))
            };
            let empty_node: NodeId = view! {
                column {
                    style: empty_box_style
                    text {
                        style: empty_title_style
                        { CHAT_EMPTY_TITLE }
                    }
                    text {
                        style: empty_sub_style
                        { CHAT_EMPTY_SUBTITLE }
                    }
                }
            };
            return vec![empty_node];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(messages.len() + blocks_map.len());
        for msg in messages.iter() {
            let content_sig: Signal<String> = Signal::new(msg.get_content().clone());
            let is_streaming_sig: Signal<bool> = Signal::new(msg.get_is_streaming());
            let mut msg_widget: EuvChatMessage =
                EuvChatMessage::new(msg.get_role(), content_sig, is_streaming_sig, live_tok)
                    .message_id(msg.get_id().clone())
                    .author(msg.get_author().clone())
                    .timestamp(msg.get_timestamp().clone())
                    .attachments(msg.get_attachments().clone())
                    .tool_calls(msg.get_tool_calls().clone())
                    .token_usage(msg.get_token_usage().clone());
            if !msg.get_citations().is_empty() {
                msg_widget = msg_widget.citations(Signal::new(msg.get_citations().clone()));
            }
            nodes.push(msg_widget.mount());
            if let Some(inline_blocks) = blocks_map.get(msg.get_id()) {
                for block in inline_blocks.iter() {
                    nodes.push(mount_dynamic_ui_block(block, &st_stream, live_tok));
                }
            }
        }
        nodes
    };
    let msg_list_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    let messages_host: NodeId = view! {
        column {
            style: msg_list_style
            bind_children: build_message_stream
        }
    };
    let build_streaming_slot = move || -> Vec<NodeId> {
        if !streaming_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let author: String = stream_author_sig.get_untracked();
        let live_msg: NodeId = EuvChatMessage::new(
            ChatRole::Assistant,
            stream_content_sig,
            streaming_sig,
            live_tok,
        )
        .message_id("streaming-live")
        .author(author)
        .timestamp("Live")
        .mount();
        vec![live_msg]
    };
    let streaming_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let streaming_host: NodeId = view! {
        column {
            style: streaming_host_style
            bind_children: build_streaming_slot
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
                    let _: bool = draft_target.set(String::new());
                    st_pick.submit_user_input(cmd);
                } else {
                    let _: bool = draft_target.set(format!("{cmd} "));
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
            let hover_paint: PaintStyle = style! {
                Background(lp.get_accent())
                Radius(lg.get_radius_sm())
            }
            .get_paint();
            let row_ctx: Context = current_context();
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(row_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                    }
                },
                (),
            );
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
        let st_stop: AgentClientState = st_composer.clone();
        let composer: NodeId = EuvChatComposer::new(
            st_composer.get_composer_draft(),
            st_composer.get_composer_streaming(),
            live_tok,
        )
        .placeholder(CHAT_COMPOSER_PLACEHOLDER)
        .models(labels)
        .selected_model(st_composer.get_selected_model_idx())
        .status_text(st_composer.get_composer_telemetry())
        .on_send(move |prompt: &str| {
            st_send.submit_user_input(prompt);
        })
        .on_stop(move || {
            st_stop.cancel_active_llm_turn();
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
    let lane_pad: f32 = if is_compact { SPACE_SM } else { SPACE_MD };
    let compute_dock_pad = move |safe: SafeAreaInsets| -> Edges {
        let bottom_pad: f32 =
            safe.get_bottom().max(0.0) + if is_compact { SPACE_SM } else { SPACE_MD };
        Edges::new(
            SPACE_XS,
            lane_pad + safe.get_right().max(0.0),
            bottom_pad,
            lane_pad + safe.get_left().max(0.0),
        )
    };
    let dock_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(compute_dock_pad(init_safe))
        FlexShrink(0.0)
    };
    let mut composer_dock: NodeId = NodeId::default();
    let mut stream_anchor: NodeId = NodeId::default();
    let anchor_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(1.0))
        FlexShrink(0.0)
    };
    let stream_inner_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::new(lane_pad, lane_pad, SPACE_SM, lane_pad))
    };
    let stream_scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Scroll
    };
    let reading_lane_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(CENTER_READING_MAX_WIDTH_PX))
        Height(Length::Percent(100.0))
        AlignSelf::Center
        FlexDirection::Column
        Overflow::Hidden
    };
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Background(pal.get_background())
    };
    let root: NodeId = view! {
        column {
            style: panel_style
            column {
                style: reading_lane_style
                scroll {
                    style: stream_scroll_style
                    column {
                        style: stream_inner_style
                        { messages_host }
                        { streaming_host }
                        column {
                            node_ref: stream_anchor
                            style: anchor_style
                        }
                    }
                }
                column {
                    node_ref: composer_dock
                    style: dock_style
                    { slash_host }
                    { composer_host }
                }
            }
        }
    };
    let ctx: Context = current_context();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_scroll: SceneHandle = ctx.get_scene().clone();
    let model_idx_sig: Signal<usize> = state.get_selected_model_idx();
    let st_model_watch: AgentClientState = state.clone();
    let (panel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = compute_dock_pad(safe);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(composer_dock) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(composer_dock, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let msg_count: usize = messages_sig.get().len();
            let is_streaming_now: bool = streaming_sig.get();
            let stream_len: usize = stream_content_sig.get().len();
            if msg_count > 0 || is_streaming_now || stream_len > 0 {
                handle_scroll.with_write(
                    |tree: &mut SceneTree| {
                        tree.request_scroll_into_view(stream_anchor);
                    },
                    (),
                );
            }
        });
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
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, panel_scope);
        },
        (),
    );
    root
}
