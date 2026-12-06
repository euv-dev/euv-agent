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
    let mut preset_row: EuvActionRow = EuvActionRow::new();
    for preset in default_provider_presets().into_iter() {
        let st_pre: AgentClientState = state.clone();
        let label: String = preset.get_name().clone();
        let on_preset = move |_: &UiEvent| {
            st_pre.apply_provider_preset(&preset);
        };
        let btn: NodeId = view! {
            EuvButton {
                label: label
                tokens: tokens
                outline()
                small()
                on_click: on_preset
            }
        };
        preset_row = preset_row.child(btn);
    }
    let st_imp: AgentClientState = state.clone();
    let on_import = move |_: &UiEvent| {
        st_imp.import_local_agent_configs();
    };
    let import_btn: NodeId = view! {
        EuvButton {
            label: MOD_BTN_IMPORT.to_string()
            tokens: tokens
            small()
            on_click: on_import
        }
    };
    let presets_bar: NodeId = preset_row.child(import_btn).mount();
    let presets_section: NodeId = EuvSection::new(MOD_SEC_PRESETS_TITLE.to_string(), tokens)
        .subtitle(MOD_SEC_PRESETS_SUB)
        .child(presets_bar)
        .mount();
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let st_saved: AgentClientState = state.clone();
    let build_saved_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let store: ModelConfigStore = store_sig.get();
        if store.get_profiles().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: MOD_EMPTY_TITLE.to_string()
                    description: MOD_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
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
            let del_btn: NodeId = view! {
                EuvButton {
                    label: MOD_BTN_DELETE.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_del
                }
            };
            let ctrl_row_style: Style = style! {
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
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
                .mount();
            rows.push(row_node);
        }
        rows
    };
    let saved_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
    };
    let saved_host: NodeId = view! {
        column {
            style: saved_col_style
            bind_children: build_saved_rows
        }
    };
    let saved_section: NodeId = EuvSection::new(MOD_SEC_SAVED_TITLE.to_string(), tokens)
        .subtitle(MOD_SEC_SAVED_SUB)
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
    let wire_row: NodeId = EuvSettingRow::new(MOD_ROW_WIRE_LABEL.to_string(), wire_seg, tokens)
        .description(MOD_ROW_WIRE_DESC)
        .mount();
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
    let effort_row: NodeId =
        EuvSettingRow::new(MOD_ROW_EFFORT_LABEL.to_string(), effort_seg, tokens)
            .description(MOD_ROW_EFFORT_DESC)
            .divider(false)
            .mount();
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
            .child(chip_row.mount())
            .mount();
        vec![sec]
    };
    let disc_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
    };
    let discovered_host: NodeId = view! {
        column {
            style: disc_col_style
            bind_children: build_discovered
        }
    };
    let editor_section: NodeId = EuvSection::new(MOD_SEC_EDITOR_TITLE.to_string(), tokens)
        .subtitle(MOD_SEC_EDITOR_SUB)
        .child(id_field)
        .child(name_field)
        .child(wire_row)
        .child(url_field)
        .child(key_field)
        .child(model_field)
        .child(max_tok_field)
        .child(temp_field)
        .child(effort_row)
        .child(form_actions)
        .child(notice_host)
        .mount();
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxHeight(Length::Px(540.0))
        FlexDirection::Column
        Gap(SPACE_MD)
        Overflow::Scroll
    };
    view! {
        scroll {
            style: scroll_style
            { presets_section }
            { saved_section }
            { editor_section }
            { discovered_host }
        }
    }
}
