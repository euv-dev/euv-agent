use super::*;

/// Mounts the Codex/Cline/OpenCode-aligned Custom Model & Provider Configuration modal body.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted scrollable custom model configuration container handle.
#[must_use]
pub fn mount_models_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let st_saved: AgentClientState = state.clone();
    let build_saved_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let store: ModelConfigStore = store_sig.get();
        if store.get_profiles().is_empty() {
            let empty_style: Style = style! {
                FontSize(12.0)
                TextColor(live_tok.get_palette().get_muted_foreground())
                Padding(Edges::new(2.0, 0.0, 2.0, 0.0))
            };
            let empty_hint: NodeId = view! {
                text {
                    style: empty_style
                    { MOD_EMPTY_DESC }
                }
            };
            return vec![empty_hint];
        }
        let active_id: &str = store.get_active_profile_id().as_str();
        let mut rows: Vec<NodeId> = Vec::with_capacity(store.get_profiles().len());
        for profile in store.get_profiles().iter() {
            let is_active: bool = profile.get_id().as_str() == active_id;
            let pid_use: String = profile.get_id().clone();
            let st_use: AgentClientState = st_saved.clone();
            let on_use = move |_: &UiEvent| {
                let _: bool = st_use.select_model_profile(&pid_use);
            };
            let prof_edit: ModelProviderProfile = profile.clone();
            let st_edit: AgentClientState = st_saved.clone();
            let on_edit = move |_: &UiEvent| {
                st_edit.load_profile_into_form(&prof_edit);
            };
            let pid_del: String = profile.get_id().clone();
            let st_del: AgentClientState = st_saved.clone();
            let on_del = move |_: &UiEvent| {
                st_del.delete_model_profile(&pid_del);
            };
            let use_ctrl: NodeId = if is_active {
                view! {
                    EuvBadge {
                        label: MOD_BADGE_ACTIVE.to_string()
                        tone: EuvTone::Success
                        tokens: live_tok
                    }
                }
            } else {
                view! {
                    EuvButton {
                        label: MOD_BTN_USE.to_string()
                        tokens: live_tok
                        small()
                        on_click: on_use
                    }
                }
            };
            let edit_btn: NodeId = view! {
                EuvButton {
                    label: MOD_BTN_EDIT.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_edit
                }
            };
            let del_btn: NodeId =
                mount_icon_action_btn(AppIconGlyph::Trash, MOD_BTN_DELETE, 30.0, live_tok, on_del);
            let ctrl_row_style: Style = style! {
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
                FlexShrink(0.0)
            };
            let controls: NodeId = view! {
                row {
                    style: ctrl_row_style
                    { use_ctrl }
                    { edit_btn }
                    { del_btn }
                }
            };
            let title: String = format!(
                "{} · {} [{}]",
                profile.get_name(),
                profile.get_model_id(),
                profile.get_wire_api().display_label()
            );
            let row_node: NodeId = EuvSettingRow::new(title, controls, live_tok)
                .description(profile.normalized_base_url())
                .style(style! { FlexShrink(0.0) })
                .mount();
            rows.push(row_node);
        }
        rows
    };
    let saved_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let saved_host: NodeId = view! {
        column {
            style: saved_col_style
            bind_children: build_saved_rows
        }
    };
    let saved_section: NodeId = EuvSection::new(MOD_SEC_SAVED_TITLE.to_string(), tokens)
        .subtitle(MOD_SEC_SAVED_SUB)
        .style(style! { FlexShrink(0.0) })
        .child(saved_host)
        .mount();
    let id_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_id()
            placeholder: MOD_FIELD_ID_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let id_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_ID_LABEL.to_string()
            error: String::new()
            control: id_input
            tokens: tokens
        }
    };
    let name_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_name()
            placeholder: MOD_FIELD_NAME_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let name_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_NAME_LABEL.to_string()
            error: String::new()
            control: name_input
            tokens: tokens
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
        FlexShrink(0.0)
    };
    let id_name_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { id_field }
            }
            column {
                style: pair_cell_style
                { name_field }
            }
        }
    };
    let wire_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                WIRE_LABEL_OPENAI_CHAT.to_string(),
                WIRE_LABEL_OPENAI_RESPONSES.to_string(),
                WIRE_LABEL_ANTHROPIC_MESSAGES.to_string(),
                WIRE_LABEL_GEMINI_GENERATE.to_string(),
            ]
            selected: state.get_model_form_wire_idx()
            tokens: tokens
        }
    };
    let wire_row: NodeId = view! {
        EuvField {
            label: MOD_ROW_WIRE_LABEL.to_string()
            error: String::new()
            control: wire_seg
            tokens: tokens
        }
    };
    let url_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_base_url()
            placeholder: MOD_FIELD_URL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let url_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_URL_LABEL.to_string()
            error: String::new()
            control: url_input
            tokens: tokens
        }
    };
    let key_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_api_key()
            placeholder: MOD_FIELD_KEY_PLACEHOLDER.to_string()
            password: true
            tokens: tokens
        }
    };
    let key_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_KEY_LABEL.to_string()
            error: String::new()
            control: key_input
            tokens: tokens
        }
    };
    let model_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_model_id()
            placeholder: MOD_FIELD_MODEL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let model_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_MODEL_LABEL.to_string()
            error: String::new()
            control: model_input
            tokens: tokens
        }
    };
    let max_tok_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_max_tokens()
            placeholder: MOD_FIELD_MAX_TOK_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let max_tok_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_MAX_TOK_LABEL.to_string()
            error: String::new()
            control: max_tok_input
            tokens: tokens
        }
    };
    let temp_input: NodeId = view! {
        EuvInput {
            value: state.get_model_form_temperature()
            placeholder: MOD_FIELD_TEMP_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let temp_field: NodeId = view! {
        EuvField {
            label: MOD_FIELD_TEMP_LABEL.to_string()
            error: String::new()
            control: temp_input
            tokens: tokens
        }
    };
    let numeric_pair_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { max_tok_field }
            }
            column {
                style: pair_cell_style
                { temp_field }
            }
        }
    };
    let effort_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                EFFORT_LABEL_DEFAULT.to_string(),
                EFFORT_LABEL_LOW.to_string(),
                EFFORT_LABEL_MEDIUM.to_string(),
                EFFORT_LABEL_HIGH.to_string(),
            ]
            selected: state.get_model_form_effort_idx()
            tokens: tokens
        }
    };
    let effort_row: NodeId = view! {
        EuvField {
            label: MOD_ROW_EFFORT_LABEL.to_string()
            error: String::new()
            control: effort_seg
            tokens: tokens
        }
    };
    let st_save: AgentClientState = state.clone();
    let on_save = move |_: &UiEvent| {
        let _: Result<(), String> = st_save.save_model_form_and_activate();
    };
    let save_btn: NodeId = view! {
        EuvButton {
            label: MOD_BTN_SAVE.to_string()
            tokens: tokens
            small()
            on_click: on_save
        }
    };
    let st_fetch: AgentClientState = state.clone();
    let on_fetch = move |_: &UiEvent| {
        st_fetch.fetch_models_from_form();
    };
    let fetch_btn: NodeId = view! {
        EuvButton {
            label: MOD_BTN_FETCH.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_fetch
        }
    };
    let st_test: AgentClientState = state.clone();
    let on_test = move |_: &UiEvent| {
        st_test.test_connection_from_form();
    };
    let test_btn: NodeId = view! {
        EuvButton {
            label: MOD_BTN_TEST.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_test
        }
    };
    let form_actions: NodeId = EuvActionRow::new()
        .child(save_btn)
        .child(fetch_btn)
        .child(test_btn)
        .mount();
    let notice_sig: Signal<String> = state.get_model_status_notice();
    let build_notice = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let text: String = notice_sig.get();
        if text.trim().is_empty() {
            return Vec::new();
        }
        let tone: EuvTone =
            if text.contains("failed") || text.contains("HTTP ") || text.contains("must ") {
                EuvTone::Destructive
            } else {
                EuvTone::Primary
            };
        let alert: NodeId = view! {
            EuvAlert {
                title: MOD_STATUS_TITLE.to_string()
                description: text
                tone: tone
                tokens: live_tok
            }
        };
        vec![alert]
    };
    let notice_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let notice_host: NodeId = view! {
        column {
            style: notice_col_style
            bind_children: build_notice
        }
    };
    let discovered_sig: Signal<Vec<String>> = state.get_model_discovered_list();
    let model_id_sig: Signal<String> = state.get_model_form_model_id();
    let build_discovered = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let list: Vec<String> = discovered_sig.get();
        if list.is_empty() {
            return Vec::new();
        }
        let mut chip_row: EuvActionRow = EuvActionRow::new();
        for model_name in list.into_iter().take(24) {
            let pick: String = model_name.clone();
            let target_sig: Signal<String> = model_id_sig;
            let on_pick = move |_: &UiEvent| {
                let _: bool = target_sig.set_if_changed(pick.clone());
            };
            let btn: NodeId = view! {
                EuvButton {
                    label: model_name
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_pick
                }
            };
            chip_row = chip_row.child(btn);
        }
        let sec: NodeId = EuvSection::new(MOD_SEC_DISCOVERED_TITLE.to_string(), live_tok)
            .subtitle(MOD_SEC_DISCOVERED_SUB)
            .style(style! { FlexShrink(0.0) })
            .child(chip_row.mount())
            .mount();
        vec![sec]
    };
    let disc_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let discovered_host: NodeId = view! {
        column {
            style: disc_col_style
            bind_children: build_discovered
        }
    };
    let editor_section: NodeId = EuvSection::new(MOD_SEC_EDITOR_TITLE.to_string(), tokens)
        .style(style! { FlexShrink(0.0) })
        .child(id_name_row)
        .child(wire_row)
        .child(url_field)
        .child(key_field)
        .child(model_field)
        .child(numeric_pair_row)
        .child(effort_row)
        .child(form_actions)
        .child(notice_host)
        .mount();
    let body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        FlexShrink(0.0)
    };
    view! {
        column {
            style: body_style
            { saved_section }
            { editor_section }
            { discovered_host }
        }
    }
}
