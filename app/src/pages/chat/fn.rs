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
    let chat_thread: NodeId = EuvChatThread::new(state.get_chat_messages(), tokens)
        .auto_height(true)
        .empty_title(CHAT_EMPTY_TITLE)
        .empty_subtitle(CHAT_EMPTY_SUBTITLE)
        .mount();
    let blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let st_dyn: AgentClientState = state.clone();
    let build_dynamic_strip = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let blocks: Vec<DynamicUiBlock> = blocks_sig.get();
        if blocks.is_empty() {
            return Vec::new();
        }
        let st_clear: AgentClientState = st_dyn.clone();
        let on_dismiss = move |_: &UiEvent| {
            let _: bool = st_clear.get_dynamic_blocks().set(Vec::new());
        };
        let dismiss_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Close,
            EXP_BTN_CLOSE_MODAL,
            SHELL_ICON_BTN_SM_PX,
            live_tok,
            on_dismiss,
        );
        let lbl_style: Style = style! {
            FontSize(11.5)
            FontWeight::SemiBold
            TextColor(lp.get_muted_foreground())
        };
        let hdr_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Padding(Edges::new(2.0, 2.0, 0.0, 2.0))
        };
        let hdr_row: NodeId = view! {
            row {
                style: hdr_style
                text {
                    style: lbl_style
                    { CHAT_SEC_DYNAMIC_TITLE }
                }
                { dismiss_btn }
            }
        };
        let children: Vec<NodeId> = blocks
            .iter()
            .map(|block: &DynamicUiBlock| mount_dynamic_ui_block(block, &st_dyn, live_tok))
            .collect();
        let inner_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(SPACE_SM)
            Padding(Edges::new(SPACE_XS, 0.0, SPACE_XS, 0.0))
        };
        let dyn_col: NodeId = view! {
            column {
                style: inner_style
                { hdr_row }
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
        vec![dyn_col]
    };
    let dyn_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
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
                        { chat_thread }
                        { dynamic_host }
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
