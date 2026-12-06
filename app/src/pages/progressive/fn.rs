use super::*;

/// Mounts the 3-Tier Progressive Rules & Skills Inspector panel inside the single unified workspace verifying zero built-ins.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable progressive inspector panel handle.
#[must_use]
pub fn mount_progressive_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let zero_alert: NodeId = view! {
        EuvAlert {
            title: PROG_ZERO_ALERT_TITLE.to_string()
            description: PROG_ZERO_ALERT_DESC.to_string()
            tone: EuvTone::Success
            tokens: tokens
        }
    };
    let st_rescan: AgentClientState = state.clone();
    let on_rescan = move |_: &UiEvent| {
        st_rescan.rescan_progressive_rules();
    };
    let rescan_btn: NodeId = view! {
        EuvButton {
            label: PROG_BTN_RESCAN.to_string()
            tokens: tokens
            small()
            on_click: on_rescan
        }
    };
    let toolbar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(rescan_btn)
        .mount();
    let prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let build_kpi_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let prog: ProgressiveContextState = prog_sig.get();
        let c1: NodeId = view! {
            EuvStatCard {
                label: PROG_STAT_BUILTIN.to_string()
                value: format!("{BUILTIN_SKILL_COUNT} / {BUILTIN_PROMPT_COUNT}")
                caption: PROG_STAT_BUILTIN_CAP.to_string()
                tokens: live_tok
            }
        };
        let c2: NodeId = view! {
            EuvStatCard {
                label: PROG_STAT_TIER0.to_string()
                value: prog.get_discovered().len().to_string()
                caption: format!("{} metadata tokens", prog.get_total_tier0_tokens())
                tokens: live_tok
            }
        };
        let c3: NodeId = view! {
            EuvStatCard {
                label: PROG_STAT_TIER1.to_string()
                value: prog.get_active_skills().len().to_string()
                caption: format!("{} loaded body/resource tokens", prog.get_total_loaded_tokens())
                tokens: live_tok
            }
        };
        vec![EuvStatGrid::new().card(c1).card(c2).card(c3).mount()]
    };
    let kpi_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
    };
    let kpi_host: NodeId = view! {
        column {
            style: kpi_col_style
            bind_children: build_kpi_children
        }
    };
    let st_list: AgentClientState = state.clone();
    let build_discovered_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let prog: ProgressiveContextState = prog_sig.get();
        if prog.get_discovered().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: PROG_EMPTY_TITLE.to_string()
                    description: PROG_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(prog.get_discovered().len());
        for meta in prog.get_discovered().iter() {
            let skill_id: String = meta.get_id().clone();
            let is_loaded: bool = prog.get_active_skills().contains_key(&skill_id);
            let st_action: AgentClientState = st_list.clone();
            let id_click: String = skill_id.clone();
            let on_toggle = move |_: &UiEvent| {
                if is_loaded {
                    st_action.unload_progressive_skill(&id_click);
                } else {
                    st_action.load_progressive_skill(&id_click);
                }
            };
            let action_btn: NodeId = if is_loaded {
                view! {
                    EuvButton {
                        label: PROG_BTN_UNLOAD.to_string()
                        tokens: live_tok
                        outline()
                        small()
                        on_click: on_toggle
                    }
                }
            } else {
                view! {
                    EuvButton {
                        label: PROG_BTN_LOAD.to_string()
                        tokens: live_tok
                        small()
                        on_click: on_toggle
                    }
                }
            };
            let title: String = format!(
                "{} [{} · ~{} tok]",
                meta.get_name(),
                meta.get_vendor().display_name(),
                meta.get_estimated_meta_tokens()
            );
            let row_node: NodeId = EuvSettingRow::new(title, action_btn, live_tok)
                .description(meta.get_description().clone())
                .mount();
            nodes.push(row_node);
        }
        nodes
    };
    let list_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
    };
    let discovered_host: NodeId = view! {
        column {
            style: list_col_style
            bind_children: build_discovered_children
        }
    };
    let discovered_section: NodeId = EuvSection::new(PROG_SEC_DISCOVERED_TITLE.to_string(), tokens)
        .subtitle(PROG_SEC_DISCOVERED_SUB)
        .child(discovered_host)
        .mount();
    let st_res: AgentClientState = state.clone();
    let build_loaded_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let prog: ProgressiveContextState = prog_sig.get();
        if prog.get_active_skills().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: PROG_ACTIVE_EMPTY_TITLE.to_string()
                    description: PROG_ACTIVE_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
        }
        let mut cards: Vec<NodeId> = Vec::new();
        for (skill_id, loaded) in prog.get_active_skills().iter() {
            let md_node: NodeId = view! {
                EuvMarkdown {
                    source: loaded.get_body_markdown().clone()
                    tokens: live_tok
                }
            };
            let mut res_row: EuvActionRow = EuvActionRow::new();
            for res_path in loaded.get_metadata().get_resource_paths().iter() {
                let st_r: AgentClientState = st_res.clone();
                let s_id: String = skill_id.clone();
                let r_path: String = res_path.clone();
                let on_res = move |_: &UiEvent| {
                    st_r.load_progressive_resource(&s_id, &r_path);
                };
                let btn: NodeId = view! {
                    EuvButton {
                        label: format!("Tier 2: {res_path}")
                        tokens: live_tok
                        outline()
                        small()
                        on_click: on_res
                    }
                };
                res_row = res_row.child(btn);
            }
            let res_bar: NodeId = res_row.mount();
            let card_col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_SM)
            };
            let body: NodeId = view! {
                column {
                    style: card_col_style
                    { res_bar }
                    { md_node }
                }
            };
            let card: NodeId = view! {
                EuvCard {
                    title: loaded.get_metadata().get_name().clone()
                    subtitle: format!(
                        "{} · {} tok · {} Tier 2 loaded",
                        loaded.get_metadata().get_entry_path(),
                        loaded.get_loaded_tokens(),
                        loaded.get_loaded_resources().len()
                    )
                    tokens: live_tok
                    { body }
                }
            };
            cards.push(card);
        }
        cards
    };
    let loaded_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_MD)
    };
    let loaded_host: NodeId = view! {
        column {
            style: loaded_col_style
            bind_children: build_loaded_children
        }
    };
    let loaded_section: NodeId = EuvSection::new(PROG_SEC_LOADED_TITLE.to_string(), tokens)
        .subtitle(PROG_SEC_LOADED_SUB)
        .child(loaded_host)
        .mount();
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Gap(SPACE_MD)
        Padding(Edges::all(SPACE_SM))
        Overflow::Scroll
    };
    view! {
        scroll {
            style: scroll_style
            { zero_alert }
            { toolbar }
            { kpi_host }
            { discovered_section }
            { loaded_section }
        }
    }
}
