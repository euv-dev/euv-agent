use super::*;

/// Formats a model profile context window token capacity into a compact label (`128K ctx`, `1.0M ctx`).
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `u32` - Model context window token capacity (`0` falls back to [`DEFAULT_MODEL_CONTEXT_WINDOW`]).
///
/// # Returns
///
/// - `String` - Compact human-readable context window label.
#[must_use]
fn format_model_ctx_window(loc: AppLocale, window_tokens: u32) -> String {
    let effective: u32 = if window_tokens > 0 {
        window_tokens
    } else {
        DEFAULT_MODEL_CONTEXT_WINDOW
    };
    if effective >= 1_000_000 {
        let millions: f64 = f64::from(effective) / 1_000_000.0;
        let formatted: String = format!("{millions:.1}");
        t_replace(
            loc,
            I18N_KEY_MODELS_CTX_M,
            &[(I18N_PH_VAL, formatted.as_str())],
        )
    } else if effective >= 1_000 {
        let thousands: u32 = effective / 1_000;
        let formatted: String = thousands.to_string();
        t_replace(
            loc,
            I18N_KEY_MODELS_CTX_K,
            &[(I18N_PH_VAL, formatted.as_str())],
        )
    } else {
        let formatted: String = effective.to_string();
        t_replace(
            loc,
            I18N_KEY_MODELS_CTX_N,
            &[(I18N_PH_VAL, formatted.as_str())],
        )
    }
}

/// Mounts a single labeled [`EuvInput`] wrapped in [`EuvField`] with optional password masking.
///
/// # Arguments
///
/// - `&str` - Field label text.
/// - `Signal<String>` - Bound reactive input text signal.
/// - `&str` - Input placeholder text.
/// - `bool` - `true` to mask sensitive API keys as password dots.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted labeled form field handle.
#[must_use]
fn mount_model_text_field(
    label: &str,
    value: Signal<String>,
    placeholder: &str,
    is_password: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let input_node: NodeId = view! {
        EuvInput {
            value: value
            placeholder: placeholder.to_string()
            password: is_password
            tokens: tokens
        }
    };
    let a11y_hint: String = label.to_string();
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(a11y) = tree
                .get_node_mut(input_node)
                .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
            {
                let _: &mut A11yProps = a11y.set_hint(a11y_hint);
            }
        },
        (),
    );
    view! {
        EuvField {
            label: label.to_string()
            error: String::new()
            control: input_node
            tokens: tokens
        }
    }
}

/// Returns `true` when an HTTP header name looks sensitive and should be masked as a password field in the Model Configuration editor.
///
/// # Arguments
///
/// - `&str` - Candidate HTTP header name.
///
/// # Returns
///
/// - `bool` - `true` when the header name matches any secret header marker.
#[must_use]
fn is_sensitive_custom_header_name(header_name: &str) -> bool {
    let lower: String = header_name.trim().to_ascii_lowercase();
    !lower.is_empty()
        && CC_SNAP_SECRET_HEADER_MARKERS
            .iter()
            .any(|marker: &&str| lower.contains(*marker))
}

/// Mounts an editable generic key-value section (add, inline edit without focus loss, and delete) for arbitrary model request parameters or custom HTTP headers.
///
/// # Arguments
///
/// - `(&str, &str)` - Section heading tuple `(title, empty_state_hint)`.
/// - `(&str, &str)` - Placeholder tuple `(key_placeholder, value_placeholder)`.
/// - `(&str, &str)` - Localized action labels `(add_button_label, remove_button_a11y_label)`.
/// - `(Signal<Vec<(String, String)>>, Signal<u64>)` - Backing KV rows signal and structural revision signal.
/// - `(AddFn, UpdateFn, RemoveFn)` - Row add, in-place update, and remove callbacks.
/// - `bool` - When `true`, masks values of secret-looking header keys (such as `Authorization` or `X-Api-Key`) using password inputs.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted generic key-value editor column handle.
#[must_use]
fn mount_model_kv_editor<AddFn, UpdateFn, RemoveFn>(
    heading: (&str, &str),
    placeholders: (&str, &str),
    action_labels: (&str, &str),
    signals: (Signal<Vec<(String, String)>>, Signal<u64>),
    callbacks: (AddFn, UpdateFn, RemoveFn),
    mask_secret_values: bool,
    tokens: ThemeTokens,
) -> NodeId
where
    AddFn: Fn() + Clone + 'static,
    UpdateFn: Fn(usize, String, String) + Clone + 'static,
    RemoveFn: Fn(usize) + Clone + 'static,
{
    let (title, hint): (&str, &str) = heading;
    let (key_ph, val_ph): (&str, &str) = placeholders;
    let (add_label, remove_a11y): (&str, &str) = action_labels;
    let (rows_sig, rev_sig): (Signal<Vec<(String, String)>>, Signal<u64>) = signals;
    let (on_add, on_update, on_remove): (AddFn, UpdateFn, RemoveFn) = callbacks;
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let heading_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(tokens.get_palette().get_foreground())
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let add_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let add_btn: NodeId = view! {
        EuvButton {
            label: add_label.to_string()
            tokens: tokens
            outline()
            small()
            style: add_btn_style
            on_click: move |_: &Event| {
                on_add();
            }
        }
    };
    let header_row: NodeId = view! {
        row {
            style: header_row_style
            text {
                style: heading_style
                { title }
            }
            { add_btn }
        }
    };
    let hint_owned: String = hint.to_string();
    let key_ph_owned: String = key_ph.to_string();
    let val_ph_owned: String = val_ph.to_string();
    let remove_a11y_owned: String = remove_a11y.to_string();
    let build_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let _rev: u64 = rev_sig.get();
        let rows: Vec<(String, String)> = rows_sig.get_untracked();
        if rows.is_empty() {
            let empty_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(live_tok.get_palette().get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            let hint_node: NodeId = view! {
                text {
                    style: empty_style
                    { hint_owned.clone() }
                }
            };
            return vec![hint_node];
        }
        let kv_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let kv_cell_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
        };
        let mut nodes: Vec<NodeId> = Vec::with_capacity(rows.len());
        for (idx, (init_k, init_v)) in rows.into_iter().enumerate() {
            let key_sig: Signal<String> = Signal::new(init_k);
            let val_sig: Signal<String> = Signal::new(init_v);
            let key_input: NodeId = view! {
                EuvInput {
                    value: key_sig
                    placeholder: key_ph_owned.clone()
                    tokens: live_tok
                }
            };
            let key_hint_a11y: String = key_ph_owned.clone();
            Context::current().get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(a11y) = tree
                        .get_node_mut(key_input)
                        .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
                    {
                        let _: &mut A11yProps = a11y.set_hint(key_hint_a11y);
                    }
                },
                (),
            );
            let val_cell: NodeId = if mask_secret_values {
                let is_secret_memo: Memo<bool> =
                    Memo::new(move || is_sensitive_custom_header_name(&key_sig.get()));
                let val_ph_mask: String = val_ph_owned.clone();
                let build_val_input = move || -> Vec<NodeId> {
                    let masked: bool = is_secret_memo.get();
                    let val_node: NodeId = view! {
                        EuvInput {
                            value: val_sig
                            placeholder: val_ph_mask.clone()
                            password: masked
                            tokens: live_tok
                        }
                    };
                    let val_hint_a11y: String = val_ph_mask.clone();
                    Context::current().get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(a11y) = tree
                                .get_node_mut(val_node)
                                .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
                            {
                                let _: &mut A11yProps = a11y.set_hint(val_hint_a11y);
                            }
                        },
                        (),
                    );
                    vec![val_node]
                };
                view! {
                    column {
                        style: kv_cell_style
                        bind_children: build_val_input
                    }
                }
            } else {
                let val_input: NodeId = view! {
                    EuvInput {
                        value: val_sig
                        placeholder: val_ph_owned.clone()
                        tokens: live_tok
                    }
                };
                let val_hint_a11y: String = val_ph_owned.clone();
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(a11y) = tree
                            .get_node_mut(val_input)
                            .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
                        {
                            let _: &mut A11yProps = a11y.set_hint(val_hint_a11y);
                        }
                    },
                    (),
                );
                view! {
                    column {
                        style: kv_cell_style
                        { val_input }
                    }
                }
            };
            let rm_cb: RemoveFn = on_remove.clone();
            let rm_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Trash,
                &remove_a11y_owned,
                MOD_ICON_BTN_PX,
                live_tok,
                move |_: &Event| {
                    rm_cb(idx);
                },
            );
            let row_node: NodeId = view! {
                row {
                    style: kv_row_style
                    column {
                        style: kv_cell_style
                        { key_input }
                    }
                    { val_cell }
                    { rm_btn }
                }
            };
            let upd_cb: UpdateFn = on_update.clone();
            let (row_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let cur_k: String = key_sig.get();
                    let cur_v: String = val_sig.get();
                    upd_cb(idx, cur_k, cur_v);
                })
            });
            Context::current().get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(row_node, row_scope);
                },
                (),
            );
            nodes.push(row_node);
        }
        nodes
    };
    let rows_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let rows_host: NodeId = view! {
        column {
            style: rows_col_style
            role: A11yRole::List
            a11y_label: title.to_string()
            bind_children: build_rows
        }
    };
    let sec_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: sec_style
            { header_row }
            { rows_host }
        }
    }
}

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
pub(crate) fn mount_models_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        ModelsModalBody {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the models configuration modal body backing [`ModelsModalBody`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active theme tokens snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
#[must_use]
pub(crate) fn render_models_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let loc: AppLocale = state.active_locale_untracked();
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let st_saved: AgentClientState = state.clone();
    let build_saved_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let store: ModelConfigStore = store_sig.get();
        if store.get_profiles().is_empty() {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(live_tok.get_palette().get_muted_foreground())
                Space::Padding(Edges::new(2.0, 0.0, 2.0, 0.0))
            };
            let empty_hint: NodeId = view! {
                text {
                    style: empty_style
                    { t(loc, I18N_KEY_MODELS_EMPTY_DESC) }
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
            let on_use = move |_: &Event| {
                let _: bool = st_use.select_model_profile(&pid_use);
            };
            let prof_edit: ModelProviderProfile = profile.clone();
            let st_edit: AgentClientState = st_saved.clone();
            let on_edit = move |_: &Event| {
                st_edit.load_profile_into_form(&prof_edit);
            };
            let pid_del: String = profile.get_id().clone();
            let st_del: AgentClientState = st_saved.clone();
            let on_del = move |_: &Event| {
                st_del.delete_model_profile(&pid_del);
            };
            let use_ctrl: NodeId = if is_active {
                view! {
                    EuvBadge {
                        label: t(loc, I18N_KEY_MODELS_BADGE_ACTIVE).to_string()
                        tone: EuvTone::Success
                        tokens: live_tok
                    }
                }
            } else {
                let use_btn_style: Style = style! {
                    Width::Size(Length::FitContent)
                    Flex::Shrink(FlexFactor::None)
                };
                view! {
                    EuvButton {
                        label: t(loc, I18N_KEY_MODELS_BTN_USE).to_string()
                        tokens: live_tok
                        small()
                        style: use_btn_style
                        on_click: on_use
                    }
                }
            };
            let edit_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Gear,
                t(loc, I18N_KEY_MODELS_BTN_EDIT),
                MOD_ICON_BTN_PX,
                live_tok,
                on_edit,
            );
            let del_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Trash,
                t(loc, I18N_KEY_MODELS_BTN_DELETE),
                MOD_ICON_BTN_PX,
                live_tok,
                on_del,
            );
            let ctrl_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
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
            let desc: String = format!(
                "{} · {}",
                format_model_ctx_window(loc, profile.get_context_window()),
                profile.normalized_base_url()
            );
            let no_shrink_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
            };
            let row_node: NodeId = view! {
                EuvSettingRow {
                    title: title
                    description: desc
                    control: controls
                    tokens: live_tok
                    style: no_shrink_style
                }
            };
            rows.push(row_node);
        }
        rows
    };
    let saved_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let saved_host: NodeId = view! {
        column {
            style: saved_col_style
            role: A11yRole::List
            a11y_label: t(loc, I18N_KEY_MODELS_A11Y_SAVED_LIST).to_string()
            bind_children: build_saved_rows
        }
    };
    let st_add: AgentClientState = state.clone();
    let on_add_model = move |_: &Event| {
        st_add.open_empty_model_form();
    };
    let add_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let add_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_MODELS_BTN_ADD).to_string()
            tokens: tokens
            small()
            style: add_btn_style
            on_click: on_add_model
        }
    };
    let saved_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let saved_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_MODELS_SAVED).to_string()
            trailing_actions: vec![add_btn]
            tokens: tokens
            style: saved_no_shrink
            { saved_host }
        }
    };
    let id_field: NodeId = mount_model_text_field(
        t(loc, I18N_KEY_MODELS_FIELD_ID),
        state.get_model_form_id(),
        MOD_FIELD_ID_PLACEHOLDER,
        false,
        tokens,
    );
    let name_field: NodeId = mount_model_text_field(
        t(loc, I18N_KEY_MODELS_FIELD_NAME),
        state.get_model_form_name(),
        t(loc, I18N_KEY_MODELS_FIELD_NAME_PLACEHOLDER),
        false,
        tokens,
    );
    let pair_cell_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(MOD_PAIR_FIELD_MIN_PX))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
    };
    let pair_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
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
            label: t(loc, I18N_KEY_MODELS_FIELD_WIRE).to_string()
            error: String::new()
            control: wire_seg
            tokens: tokens
        }
    };
    let url_field: NodeId = mount_model_text_field(
        t(loc, I18N_KEY_MODELS_FIELD_URL),
        state.get_model_form_base_url(),
        MOD_FIELD_URL_PLACEHOLDER,
        false,
        tokens,
    );
    let key_field: NodeId = mount_model_text_field(
        t(loc, I18N_KEY_MODELS_FIELD_KEY),
        state.get_model_form_api_key(),
        t(loc, I18N_KEY_MODELS_FIELD_KEY_PLACEHOLDER),
        true,
        tokens,
    );
    let model_field: NodeId = mount_model_text_field(
        t(loc, I18N_KEY_MODELS_FIELD_MODEL),
        state.get_model_form_model_id(),
        MOD_FIELD_MODEL_PLACEHOLDER,
        false,
        tokens,
    );
    let ctx_win_field: NodeId = mount_model_text_field(
        t(loc, I18N_KEY_MODELS_FIELD_CTX),
        state.get_model_form_context_window(),
        MOD_FIELD_CTX_WIN_PLACEHOLDER,
        false,
        tokens,
    );
    let st_p_add: AgentClientState = state.clone();
    let st_p_upd: AgentClientState = state.clone();
    let st_p_rm: AgentClientState = state.clone();
    let request_params_editor: NodeId = mount_model_kv_editor(
        (
            t(loc, I18N_KEY_MODELS_SEC_PARAMS),
            t(loc, I18N_KEY_MODELS_SEC_PARAMS_HINT),
        ),
        (
            t(loc, I18N_KEY_MODELS_PARAM_KEY_PLACEHOLDER),
            t(loc, I18N_KEY_MODELS_PARAM_VAL_PLACEHOLDER),
        ),
        (
            t(loc, I18N_KEY_MODELS_BTN_ADD_KV),
            t(loc, I18N_KEY_MODELS_BTN_REMOVE_PARAM),
        ),
        (
            state.get_model_form_request_params(),
            state.get_model_form_request_params_rev(),
        ),
        (
            move || {
                st_p_add.add_model_form_request_param(String::new(), String::new());
            },
            move |idx: usize, k: String, v: String| {
                st_p_upd.update_model_form_request_param(idx, k, v);
            },
            move |idx: usize| {
                st_p_rm.remove_model_form_request_param(idx);
            },
        ),
        false,
        tokens,
    );
    let st_h_add: AgentClientState = state.clone();
    let st_h_upd: AgentClientState = state.clone();
    let st_h_rm: AgentClientState = state.clone();
    let custom_headers_editor: NodeId = mount_model_kv_editor(
        (
            t(loc, I18N_KEY_MODELS_SEC_HEADERS),
            t(loc, I18N_KEY_MODELS_SEC_HEADERS_HINT),
        ),
        (
            t(loc, I18N_KEY_MODELS_HEADER_KEY_PLACEHOLDER),
            t(loc, I18N_KEY_MODELS_HEADER_VAL_PLACEHOLDER),
        ),
        (
            t(loc, I18N_KEY_MODELS_BTN_ADD_KV),
            t(loc, I18N_KEY_MODELS_BTN_REMOVE_HEADER),
        ),
        (
            state.get_model_form_custom_headers(),
            state.get_model_form_custom_headers_rev(),
        ),
        (
            move || {
                st_h_add.add_model_form_custom_header(String::new(), String::new());
            },
            move |idx: usize, k: String, v: String| {
                st_h_upd.update_model_form_custom_header(idx, k, v);
            },
            move |idx: usize| {
                st_h_rm.remove_model_form_custom_header(idx);
            },
        ),
        true,
        tokens,
    );
    let st_save: AgentClientState = state.clone();
    let on_save = move |_: &Event| {
        let _: Result<(), String> = st_save.save_model_form_and_activate();
    };
    let save_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    let save_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_MODELS_SAVE).to_string()
            tokens: tokens
            small()
            style: save_btn_style
            on_click: on_save
        }
    };
    let st_fetch: AgentClientState = state.clone();
    let on_fetch = move |_: &Event| {
        st_fetch.fetch_models_from_form();
    };
    let fetch_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        t(loc, I18N_KEY_MODELS_BTN_FETCH),
        MOD_ICON_BTN_PX,
        tokens,
        on_fetch,
    );
    let st_test: AgentClientState = state.clone();
    let on_test = move |_: &Event| {
        st_test.test_connection_from_form();
    };
    let test_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Sparkles,
        t(loc, I18N_KEY_MODELS_BTN_TEST),
        MOD_ICON_BTN_PX,
        tokens,
        on_test,
    );
    let notice_sig: Signal<String> = state.get_model_status_notice();
    let notice_err_sig: Signal<bool> = state.get_model_status_is_error();
    let build_notice = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let text: String = notice_sig.get();
        let is_err: bool = notice_err_sig.get();
        if text.trim().is_empty() {
            return Vec::new();
        }
        let tone: EuvTone = if is_err {
            EuvTone::Destructive
        } else {
            EuvTone::Primary
        };
        let alert: NodeId = view! {
            EuvAlert {
                title: t(loc, I18N_KEY_MODELS_STATUS_TITLE).to_string()
                description: text
                tone: tone
                tokens: live_tok
            }
        };
        vec![alert]
    };
    let notice_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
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
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let list: Vec<String> = discovered_sig.get();
        if list.is_empty() {
            return Vec::new();
        }
        let chip_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let mut chip_nodes: Vec<NodeId> = Vec::with_capacity(list.len().min(24));
        for model_name in list.into_iter().take(24) {
            let pick: String = model_name.clone();
            let target_sig: Signal<String> = model_id_sig;
            let on_pick = move |_: &Event| {
                let _: bool = target_sig.set_if_changed(pick.clone());
            };
            let btn: NodeId = view! {
                EuvButton {
                    label: model_name
                    tokens: live_tok
                    outline()
                    small()
                    style: chip_btn_style
                    on_click: on_pick
                }
            };
            chip_nodes.push(btn);
        }
        let chip_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let chip_row: NodeId = view! {
            row {
                style: chip_row_style
            }
        };
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for chip in chip_nodes.into_iter() {
                    tree.append_child(chip_row, chip);
                }
            },
            (),
        );
        let sec_no_shrink: Style = style! {
            Flex::Shrink(FlexFactor::None)
        };
        let sec: NodeId = view! {
            EuvSection {
                title: t(loc, I18N_KEY_MODELS_SEC_DISCOVERED).to_string()
                tokens: live_tok
                style: sec_no_shrink
                { chip_row }
            }
        };
        vec![sec]
    };
    let disc_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let discovered_host: NodeId = view! {
        column {
            style: disc_col_style
            bind_children: build_discovered
        }
    };
    let st_close_editor: AgentClientState = state.clone();
    let on_close_editor = move |_: &Event| {
        st_close_editor.close_model_form();
    };
    let close_editor_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        t(loc, I18N_KEY_MODELS_BTN_CLOSE),
        MOD_ICON_BTN_PX,
        tokens,
        on_close_editor,
    );
    let adv_body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let adv_section: NodeId = view! {
        column {
            style: adv_body_style
            { ctx_win_field }
            { request_params_editor }
            { custom_headers_editor }
        }
    };
    let editor_no_shrink: Style = style! {
        Flex::Shrink(FlexFactor::None)
    };
    let key_model_row: NodeId = view! {
        row {
            style: pair_row_style
            column {
                style: pair_cell_style
                { key_field }
            }
            column {
                style: pair_cell_style
                { model_field }
            }
        }
    };
    let editor_section: NodeId = view! {
        EuvSection {
            title: t(loc, I18N_KEY_MODELS_EDITOR).to_string()
            trailing_actions: vec![fetch_btn, test_btn, save_btn, close_editor_btn]
            tokens: tokens
            style: editor_no_shrink
            { id_name_row }
            { wire_row }
            { url_field }
            { key_model_row }
            { adv_section }
            { notice_host }
        }
    };
    let form_open_sig: Signal<bool> = state.get_model_form_open();
    let build_editor_visibility = move || -> Vec<NodeId> {
        let show_editor: bool = form_open_sig.get();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(editor_section) {
                    let _: &mut LayoutStyle =
                        node.get_mut_style()
                            .get_mut_layout()
                            .set_display(if show_editor {
                                Display::Flex
                            } else {
                                Display::None
                            });
                    let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    tree.mark_dirty(editor_section, dirty_layout | DIRTY_PAINT);
                }
            },
            (),
        );
        Vec::new()
    };
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, 0.0, SPACE_SM, 0.0))
        Flex::Shrink(FlexFactor::None)
    };
    let vis_sync_style: Style = style! {
        Layout::Display(Display::None)
    };
    view! {
        column {
            style: body_style
            { saved_section }
            { editor_section }
            { discovered_host }
            view {
                style: vis_sync_style
                bind_children: build_editor_visibility
            }
        }
    }
}
