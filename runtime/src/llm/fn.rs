use super::*;

/// Constructs a JSON object [`Value`] from key-value pairs without string-literal macros.
///
/// # Arguments
///
/// - `Vec<(&str, Value)>` - Ordered object field entries.
///
/// # Returns
///
/// - `Value` - Constructed JSON object value.
fn json_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(entries.len());
    for (key, val) in entries.into_iter() {
        let _: Option<Value> = map.insert(key.to_string(), val);
    }
    Value::Object(map)
}

/// Converts a string slice into a [`Value::String`].
///
/// # Arguments
///
/// - `&str` - Source string slice.
///
/// # Returns
///
/// - `Value` - JSON string value.
fn jstr(text: &str) -> Value {
    Value::String(text.to_string())
}

/// Builds a single OpenAI-compatible function tool schema [`Value`].
///
/// # Arguments
///
/// - `&str` - Tool identifier name.
/// - `&str` - Tool description shown to the model.
/// - `Vec<(&str, &str, &str)>` - Parameter triples `(name, json_type, description)`.
/// - `&[&str]` - Required parameter names.
///
/// # Returns
///
/// - `Value` - OpenAI function tool schema object.
fn build_tool_schema(
    name: &str,
    description: &str,
    properties: Vec<(&str, &str, &str)>,
    required: &[&str],
) -> Value {
    let mut prop_entries: Vec<(&str, Value)> = Vec::with_capacity(properties.len());
    for (p_name, p_type, p_desc) in properties.into_iter() {
        prop_entries.push((
            p_name,
            json_obj(vec![
                (JKEY_TYPE, jstr(p_type)),
                (JKEY_DESCRIPTION, jstr(p_desc)),
            ]),
        ));
    }
    let mut param_entries: Vec<(&str, Value)> = vec![
        (JKEY_TYPE, jstr(JVAL_OBJECT)),
        (JKEY_PROPERTIES, json_obj(prop_entries)),
    ];
    if !required.is_empty() {
        let req_arr: Vec<Value> = required.iter().map(|r: &&str| jstr(r)).collect();
        param_entries.push((JKEY_REQUIRED, Value::Array(req_arr)));
    }
    json_obj(vec![
        (JKEY_TYPE, jstr(JVAL_FUNCTION)),
        (
            JKEY_FUNCTION,
            json_obj(vec![
                (JKEY_NAME, jstr(name)),
                (JKEY_DESCRIPTION, jstr(description)),
                (JKEY_PARAMETERS, json_obj(param_entries)),
            ]),
        ),
    ])
}

/// Returns the default persistent path (`~/.euv-agent/models.json`) for storing custom model configurations.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON configuration file path.
#[must_use]
pub fn default_model_config_path() -> PathBuf {
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(MODEL_CONFIG_FILE_NAME);
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return PathBuf::from(profile)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(MODEL_CONFIG_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(MODEL_CONFIG_FILE_NAME)
}

/// Loads persisted custom model configurations from `config_path`, returning an empty clean store if absent.
///
/// # Arguments
///
/// - `&Path` - Path to the `models.json` file.
///
/// # Returns
///
/// - `ModelConfigStore` - Loaded custom model profiles or clean empty store.
#[must_use]
pub fn load_model_config_store(config_path: &Path) -> ModelConfigStore {
    let Ok(raw) = fs::read_to_string(config_path) else {
        return ModelConfigStore::default();
    };
    from_str::<ModelConfigStore>(&raw).unwrap_or_default()
}

/// Atomically saves `store` to `config_path` creating parent directories as needed.
///
/// # Arguments
///
/// - `&Path` - Destination `models.json` file path.
/// - `&ModelConfigStore` - Model configuration store to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable write or filesystem error message.
pub fn save_model_config_store(config_path: &Path, store: &ModelConfigStore) -> Result<(), String> {
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create config dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize models config failed: {err}"))?;
    let tmp_path: PathBuf = config_path.with_extension(CONFIG_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp models config failed: {err}"))?;
    fs::rename(&tmp_path, config_path)
        .map_err(|err: io::Error| format!("commit models config failed: {err}"))
}

/// Resolves the runtime API key string for `profile`, expanding `{secret:<key_id>}` from `secrets.json` as well as `{env:VAR}` or `$VAR` references safely.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
///
/// # Returns
///
/// - `String` - Resolved bearer/API key value (empty if unset).
#[must_use]
pub fn resolve_profile_api_key(profile: &ModelProviderProfile) -> String {
    resolve_secret_value_default(profile.get_api_key())
}

/// Imports user-configured custom model providers from existing Codex (`~/.codex/config.toml`), OpenCode (`~/.config/opencode/opencode.json`), and Cline (`~/.cline/data/settings/providers.json`) files under `user_home`.
///
/// # Arguments
///
/// - `&Path` - User home directory to inspect.
///
/// # Returns
///
/// - `Vec<ModelProviderProfile>` - Validated profiles discovered from local external agent configs.
#[must_use]
pub fn import_external_agent_model_configs(user_home: &Path) -> Vec<ModelProviderProfile> {
    let mut imported: Vec<ModelProviderProfile> = Vec::new();
    let codex_path: PathBuf = user_home.join(EXTERNAL_CODEX_CONFIG_REL);
    if let Ok(toml_raw) = fs::read_to_string(&codex_path) {
        imported.extend(parse_codex_toml_providers(&toml_raw));
    }
    let opencode_path: PathBuf = user_home.join(EXTERNAL_OPENCODE_CONFIG_REL);
    if let Ok(json_raw) = fs::read_to_string(&opencode_path) {
        imported.extend(parse_opencode_json_providers(&json_raw));
    }
    let cline_path: PathBuf = user_home.join(EXTERNAL_CLINE_CONFIG_REL);
    if let Ok(json_raw) = fs::read_to_string(&cline_path) {
        imported.extend(parse_cline_json_providers(&json_raw));
    }
    imported
}

/// Parses `[model_providers.<id>]` tables from a Codex `config.toml` file.
///
/// # Arguments
///
/// - `&str` - Raw `config.toml` content.
///
/// # Returns
///
/// - `Vec<ModelProviderProfile>` - Discovered Codex custom provider profiles.
#[must_use]
pub fn parse_codex_toml_providers(raw: &str) -> Vec<ModelProviderProfile> {
    let mut top_model: String = String::new();
    let mut current_id: Option<String> = None;
    let mut table_map: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let header: &str = trimmed.trim_start_matches('[').trim_end_matches(']').trim();
            if let Some(prov_id) = header.strip_prefix(CODEX_PROVIDER_PREFIX) {
                let clean_id: String = prov_id.trim().trim_matches('"').to_string();
                current_id = Some(clean_id);
            } else {
                current_id = None;
            }
            continue;
        }
        if let Some((k_raw, v_raw)) = trimmed.split_once('=') {
            let key: String = k_raw.trim().to_string();
            let val: String = v_raw
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string();
            if let Some(ref pid) = current_id {
                let entry: &mut BTreeMap<String, String> =
                    table_map.entry(pid.clone()).or_default();
                let _: Option<String> = entry.insert(key, val);
            } else if key == JKEY_MODEL {
                top_model = val;
            }
        }
    }
    let mut out: Vec<ModelProviderProfile> = Vec::new();
    for (pid, fields) in table_map.into_iter() {
        let Some(base_url) = fields.get(JKEY_BASE_URL).cloned() else {
            continue;
        };
        let name: String = fields
            .get(JKEY_NAME)
            .cloned()
            .unwrap_or_else(|| pid.clone());
        let api_key: String = fields
            .get(JKEY_ENV_KEY)
            .map(|env_k: &String| format!("{ENV_SECRET_PREFIX}{env_k}{ENV_SECRET_SUFFIX}"))
            .or_else(|| fields.get(JKEY_API_KEY).cloned())
            .unwrap_or_default();
        let wire_api: ProviderWireApi = fields
            .get(JKEY_WIRE_API)
            .map(|w: &String| ProviderWireApi::from_str_loose(w))
            .unwrap_or(ProviderWireApi::OpenAiResponses);
        let model_id: String = fields
            .get(JKEY_MODEL)
            .cloned()
            .filter(|m: &String| !m.is_empty())
            .unwrap_or_else(|| {
                if top_model.is_empty() {
                    PRESET_MODEL_CODEX.to_string()
                } else {
                    top_model.clone()
                }
            });
        let profile: ModelProviderProfile =
            ModelProviderProfile::with_defaults(pid, name, wire_api, base_url, api_key, model_id);
        if profile.validate().is_ok() {
            out.push(profile);
        }
    }
    out
}

/// Parses `provider.<id>` definitions from an OpenCode `opencode.json` file.
///
/// # Arguments
///
/// - `&str` - Raw JSON content.
///
/// # Returns
///
/// - `Vec<ModelProviderProfile>` - Discovered OpenCode provider profiles.
#[must_use]
pub fn parse_opencode_json_providers(raw: &str) -> Vec<ModelProviderProfile> {
    let Ok(root) = from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(providers) = root.get(JKEY_PROVIDER).and_then(|v: &Value| v.as_object()) else {
        return Vec::new();
    };
    let mut out: Vec<ModelProviderProfile> = Vec::new();
    for (pid, cfg) in providers.iter() {
        let Some(opts) = cfg.get(JKEY_OPTIONS).and_then(|v: &Value| v.as_object()) else {
            continue;
        };
        let Some(base_url) = opts
            .get(JKEY_BASE_URL_UPPER)
            .or_else(|| opts.get(JKEY_BASE_URL))
            .and_then(|v: &Value| v.as_str())
        else {
            continue;
        };
        let api_key: String = opts
            .get(JKEY_API_KEY_CAMEL)
            .or_else(|| opts.get(JKEY_API_KEY))
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .to_string();
        let name: String = cfg
            .get(JKEY_NAME)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or(pid.as_str())
            .to_string();
        let npm_pkg: &str = cfg
            .get(JKEY_NPM)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let wire_api: ProviderWireApi = ProviderWireApi::from_str_loose(npm_pkg);
        let available: Vec<String> = cfg
            .get(JKEY_MODELS)
            .and_then(|v: &Value| v.as_object())
            .map(|m: &Map<String, Value>| m.keys().cloned().collect())
            .unwrap_or_default();
        let model_id: String = available
            .first()
            .cloned()
            .unwrap_or_else(|| PRESET_MODEL_CUSTOM.to_string());
        let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
            pid.clone(),
            name,
            wire_api,
            base_url.to_string(),
            api_key,
            model_id,
        );
        profile.set_available_models(available);
        if profile.validate().is_ok() {
            out.push(profile);
        }
    }
    out
}

/// Parses `providers.<id>` entries from a Cline `providers.json` file.
///
/// # Arguments
///
/// - `&str` - Raw JSON content.
///
/// # Returns
///
/// - `Vec<ModelProviderProfile>` - Discovered Cline provider profiles.
#[must_use]
pub fn parse_cline_json_providers(raw: &str) -> Vec<ModelProviderProfile> {
    let Ok(root) = from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(providers) = root.get(JKEY_PROVIDERS).and_then(|v: &Value| v.as_object()) else {
        return Vec::new();
    };
    let mut out: Vec<ModelProviderProfile> = Vec::new();
    for (pid, cfg) in providers.iter() {
        let Some(base_url) = cfg
            .get(JKEY_BASE_URL_CAMEL)
            .or_else(|| cfg.get(JKEY_BASE_URL))
            .and_then(|v: &Value| v.as_str())
        else {
            continue;
        };
        let api_key: String = cfg
            .get(JKEY_API_KEY_CAMEL)
            .or_else(|| cfg.get(JKEY_API_KEY))
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .to_string();
        let model_id: String = cfg
            .get(JKEY_MODEL)
            .or_else(|| cfg.get(JKEY_MODEL_ID))
            .and_then(|v: &Value| v.as_str())
            .unwrap_or(PRESET_MODEL_CUSTOM)
            .to_string();
        let wire_api: ProviderWireApi = ProviderWireApi::from_str_loose(pid);
        let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
            pid.clone(),
            pid.clone(),
            wire_api,
            base_url.to_string(),
            api_key,
            model_id,
        );
        if profile.validate().is_ok() {
            out.push(profile);
        }
    }
    out
}

/// Builds the optional progressive external system context message; returns `None` when zero external rules or skills are active (strictly zero built-in prompts).
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
///
/// # Returns
///
/// - `Option<String>` - External progressive context string or `None` when empty.
#[must_use]
pub fn build_progressive_system_context(engine: &AgentRuntimeEngine) -> Option<String> {
    let resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
        workspace_root: None,
    });
    let AgentRpcResponse::ProgressiveState(prog) = resp else {
        return None;
    };
    if prog.get_discovered().is_empty() && prog.get_active_skills().is_empty() {
        return None;
    }
    let mut sections: Vec<String> = Vec::new();
    if !prog.get_discovered().is_empty() {
        let mut lines: Vec<String> = Vec::with_capacity(prog.get_discovered().len() + 1);
        lines.push(PROG_TIER0_CONTEXT_HEADING.to_string());
        for meta in prog.get_discovered().iter() {
            lines.push(format!(
                "- {} [{}]: {}",
                meta.get_id(),
                meta.get_vendor().display_name(),
                meta.get_description()
            ));
        }
        sections.push(lines.join("\n"));
    }
    for (skill_id, loaded) in prog.get_active_skills().iter() {
        sections.push(format!(
            "Active external skill `{skill_id}`:\n{}",
            loaded.get_body_markdown()
        ));
        for (res_path, res_body) in loaded.get_loaded_resources().iter() {
            sections.push(format!(
                "Active external skill `{skill_id}` resource `{res_path}`:\n{res_body}"
            ));
        }
    }
    if sections.is_empty() {
        None
    } else {
        Some(sections.join("\n\n"))
    }
}

/// Builds a single OpenAI-compatible function tool schema [`Value`] from a [`PluginToolSpec`].
///
/// # Arguments
///
/// - `&PluginToolSpec` - Active plugin tool specification.
///
/// # Returns
///
/// - `Value` - OpenAI-compatible function tool schema object.
#[must_use]
pub fn build_plugin_tool_schema(spec: &PluginToolSpec) -> Value {
    let raw_params: &str = spec.get_parameters_schema_json().trim();
    let params_val: Value = if raw_params.is_empty() {
        json_obj(vec![
            (JKEY_TYPE, jstr(JVAL_OBJECT)),
            (JKEY_PROPERTIES, Value::Object(Map::new())),
        ])
    } else {
        match from_str::<Value>(raw_params) {
            Ok(val) if val.is_object() => val,
            _ => json_obj(vec![
                (JKEY_TYPE, jstr(JVAL_OBJECT)),
                (JKEY_PROPERTIES, Value::Object(Map::new())),
            ]),
        }
    };
    json_obj(vec![
        (JKEY_TYPE, jstr(JVAL_FUNCTION)),
        (
            JKEY_FUNCTION,
            json_obj(vec![
                (JKEY_NAME, jstr(spec.get_name())),
                (JKEY_DESCRIPTION, jstr(spec.get_description())),
                (JKEY_PARAMETERS, params_val),
            ]),
        ),
    ])
}

/// Builds the combined OpenAI-style tool schema array containing core workspace tools plus active plugin tools.
///
/// # Arguments
///
/// - `&[PluginToolSpec]` - Active LLM-callable tools contributed by enabled plugins.
///
/// # Returns
///
/// - `Vec<Value>` - Deduplicated JSON tool definitions preserving core tools first.
#[must_use]
pub fn build_agent_tool_schemas_with_plugins(plugin_tools: &[PluginToolSpec]) -> Vec<Value> {
    let mut schemas: Vec<Value> = build_agent_tool_schemas();
    let mut seen: HashSet<String> = schemas
        .iter()
        .filter_map(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .map(str::to_string)
        })
        .collect();
    for spec in plugin_tools.iter() {
        let clean_name: &str = spec.get_name().trim();
        if !clean_name.is_empty() && seen.insert(clean_name.to_string()) {
            schemas.push(build_plugin_tool_schema(spec));
        }
    }
    schemas
}

/// Composes optional system context messages from an explicit user persona and external progressive rules, emitting zero messages when both are empty.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `Option<&str>` - Optional user-authored custom system persona (`UserPreferences::custom_system_persona`).
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Zero, one, or two system messages with strictly zero built-in prompts.
#[must_use]
pub fn compose_system_context_messages(
    engine: &AgentRuntimeEngine,
    custom_system_persona: Option<&str>,
) -> Vec<LlmChatMessage> {
    let mut messages: Vec<LlmChatMessage> = Vec::new();
    if let Some(persona) = custom_system_persona {
        let trimmed: &str = persona.trim();
        if !trimmed.is_empty() {
            messages.push(LlmChatMessage::new(
                LlmMessageRole::System,
                trimmed.to_string(),
            ));
        }
    }
    if let Some(ext_ctx) = build_progressive_system_context(engine) {
        messages.push(LlmChatMessage::new(LlmMessageRole::System, ext_ctx));
    }
    messages
}

/// Returns `true` when `tool_name` identifies one of the built-in runtime workspace tools.
///
/// # Arguments
///
/// - `&str` - Tool identifier requested by the model.
///
/// # Returns
///
/// - `bool` - `true` for core runtime workspace tools, `false` for plugin or unknown tools.
#[must_use]
fn is_builtin_runtime_tool(tool_name: &str) -> bool {
    matches!(
        tool_name,
        TOOL_LIST_DIRECTORY
            | TOOL_READ_FILE
            | TOOL_WRITE_FILE
            | TOOL_SEARCH_FILES
            | TOOL_RUN_COMMAND
            | TOOL_GIT_CLONE
            | TOOL_LOAD_SKILL
    )
}

/// Executes a single LLM tool call, routing non-core tool names through `plugin_dispatch` before falling back to runtime RPC.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing core workspace tools.
/// - `&LlmToolCall` - Tool invocation emitted by the LLM.
/// - `&mut PluginFn` - Callback resolving and executing active plugin tools.
///
/// # Returns
///
/// - `(String, bool, Option<LlmPendingApproval>)` - Serialized JSON tool output, mutation flag, and optional pending approval.
#[must_use]
pub fn execute_agent_tool_call_with_plugin<PluginFn>(
    engine: &AgentRuntimeEngine,
    call: &LlmToolCall,
    plugin_dispatch: &mut PluginFn,
) -> (String, bool, Option<LlmPendingApproval>)
where
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    if !is_builtin_runtime_tool(call.get_name()) {
        let req: PluginToolCallRequest =
            PluginToolCallRequest::new(call.get_name().clone(), call.get_arguments_json().clone());
        if let Some(plugin_res) = plugin_dispatch(&req) {
            let serialized: String =
                to_string(&plugin_res).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
            return (serialized, false, None);
        }
    }
    execute_agent_tool_call(engine, call)
}

/// Builds the OpenAI-style function tool schema array exposing real workspace operations to the LLM.
///
/// # Returns
///
/// - `Vec<Value>` - JSON tool definitions.
#[must_use]
pub fn build_agent_tool_schemas() -> Vec<Value> {
    vec![
        build_tool_schema(
            TOOL_LIST_DIRECTORY,
            TOOL_DESC_LIST_DIRECTORY,
            vec![
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_DIR_PATH),
                (JKEY_MAX_DEPTH, JVAL_INTEGER, PARAM_DESC_MAX_DEPTH),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_READ_FILE,
            TOOL_DESC_READ_FILE,
            vec![(JKEY_PATH, JVAL_STRING, PARAM_DESC_FILE_PATH)],
            &[JKEY_PATH],
        ),
        build_tool_schema(
            TOOL_WRITE_FILE,
            TOOL_DESC_WRITE_FILE,
            vec![
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_FILE_PATH),
                (JKEY_CONTENT, JVAL_STRING, PARAM_DESC_FILE_CONTENT),
            ],
            &[JKEY_PATH, JKEY_CONTENT],
        ),
        build_tool_schema(
            TOOL_SEARCH_FILES,
            TOOL_DESC_SEARCH_FILES,
            vec![(JKEY_QUERY, JVAL_STRING, PARAM_DESC_SEARCH_QUERY)],
            &[JKEY_QUERY],
        ),
        build_tool_schema(
            TOOL_RUN_COMMAND,
            TOOL_DESC_RUN_COMMAND,
            vec![(JKEY_COMMAND, JVAL_STRING, PARAM_DESC_SHELL_COMMAND)],
            &[JKEY_COMMAND],
        ),
        build_tool_schema(
            TOOL_GIT_CLONE,
            TOOL_DESC_GIT_CLONE,
            vec![
                (JKEY_URL, JVAL_STRING, PARAM_DESC_GIT_URL),
                (JKEY_TARGET_DIR, JVAL_STRING, PARAM_DESC_TARGET_DIR),
            ],
            &[JKEY_URL],
        ),
        build_tool_schema(
            TOOL_LOAD_SKILL,
            TOOL_DESC_LOAD_SKILL,
            vec![(JKEY_SKILL_ID, JVAL_STRING, PARAM_DESC_SKILL_ID)],
            &[JKEY_SKILL_ID],
        ),
    ]
}

/// Formats a [`CommandExecutionOutcome`] as a flat structured JSON tool result payload for LLM consumption.
///
/// # Arguments
///
/// - `&CommandExecutionOutcome` - Executed command outcome containing exit code, cwd, stdout, and stderr.
///
/// # Returns
///
/// - `String` - Compact JSON string encoding the command verdict, exit code, duration, cwd, stdout, and stderr.
#[must_use]
pub fn format_command_outcome_tool_json(outcome: &CommandExecutionOutcome) -> String {
    let verdict: &str = match outcome.get_verdict() {
        PermissionVerdict::Allow => JVAL_ALLOW,
        PermissionVerdict::RequireApproval => JVAL_REQUIRE_APPROVAL,
        PermissionVerdict::Deny => JVAL_DENY,
    };
    let payload: Value = json_obj(vec![
        (JKEY_VERDICT, jstr(verdict)),
        (JKEY_COMMAND, jstr(outcome.get_command())),
        (JKEY_CWD, jstr(outcome.get_cwd())),
        (JKEY_EXIT_CODE, Value::from(outcome.get_exit_code())),
        (JKEY_DURATION_MS, Value::from(outcome.get_duration_ms())),
        (JKEY_STDOUT, jstr(outcome.get_stdout())),
        (JKEY_STDERR, jstr(outcome.get_stderr())),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Formats a [`FileWriteOutcome`] as a flat structured JSON tool result payload for LLM consumption.
///
/// # Arguments
///
/// - `&FileWriteOutcome` - Executed file write outcome containing relative path, byte count, and diff stats.
///
/// # Returns
///
/// - `String` - Compact JSON string encoding the write verdict, relative path, bytes written, and diff summary.
#[must_use]
pub fn format_file_write_outcome_tool_json(outcome: &FileWriteOutcome) -> String {
    let verdict: &str = match outcome.get_verdict() {
        PermissionVerdict::Allow => JVAL_ALLOW,
        PermissionVerdict::RequireApproval => JVAL_REQUIRE_APPROVAL,
        PermissionVerdict::Deny => JVAL_DENY,
    };
    let diff: &FileDiffPayload = outcome.get_diff();
    let diff_obj: Value = json_obj(vec![
        (JKEY_REL_PATH, jstr(diff.get_rel_path())),
        (JKEY_ADDED_LINES, Value::from(diff.get_added_lines())),
        (JKEY_REMOVED_LINES, Value::from(diff.get_removed_lines())),
    ]);
    let payload: Value = json_obj(vec![
        (JKEY_VERDICT, jstr(verdict)),
        (JKEY_REL_PATH, jstr(outcome.get_rel_path())),
        (JKEY_BYTES_WRITTEN, Value::from(outcome.get_bytes_written())),
        (JKEY_DIFF, diff_obj),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Formats an explicit user permission denial as a structured JSON tool result payload for LLM consumption.
///
/// # Returns
///
/// - `String` - Compact JSON string informing the model that permission was denied by the user.
#[must_use]
pub fn format_approval_denied_tool_json() -> String {
    let payload: Value = json_obj(vec![
        (JKEY_VERDICT, jstr(JVAL_DENY)),
        (JKEY_APPROVED, Value::Bool(false)),
        (JKEY_REASON, jstr(MSG_TOOL_APPROVAL_DENIED)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Formats a runtime tool execution error as a structured JSON tool result payload for LLM consumption.
///
/// # Arguments
///
/// - `&str` - Machine-readable error code.
/// - `&str` - Human-readable error message.
///
/// # Returns
///
/// - `String` - Compact JSON string encoding the error verdict, code, and message.
#[must_use]
pub fn format_tool_error_json(code: &str, message: &str) -> String {
    let payload: Value = json_obj(vec![
        (JKEY_VERDICT, jstr(JVAL_ERROR)),
        (JKEY_CODE, jstr(code)),
        (JKEY_MESSAGE, jstr(message)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Executes a single LLM-requested tool call against `engine` respecting active Permission/YOLO rules.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&LlmToolCall` - Tool invocation emitted by the LLM.
///
/// # Returns
///
/// - `(String, bool, Option<LlmPendingApproval>)` - Serialized JSON tool output, mutation flag, and optional pending HITL approval request.
#[must_use]
pub fn execute_agent_tool_call(
    engine: &AgentRuntimeEngine,
    call: &LlmToolCall,
) -> (String, bool, Option<LlmPendingApproval>) {
    let args: Value =
        from_str::<Value>(call.get_arguments_json()).unwrap_or_else(|_| Value::Object(Map::new()));
    let origin: String = engine.device_info().get_device_id().clone();
    let mut mutated: bool = false;
    let resp: AgentRpcResponse = match call.get_name().as_str() {
        TOOL_LIST_DIRECTORY => {
            let path: String = args
                .get(JKEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let max_depth: usize = args
                .get(JKEY_MAX_DEPTH)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(3);
            engine.dispatch_rpc(AgentRpcRequest::ListDirectory { path, max_depth })
        }
        TOOL_READ_FILE => {
            let path: String = args
                .get(JKEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            engine.dispatch_rpc(AgentRpcRequest::ReadFile {
                path,
                max_bytes: DEFAULT_MAX_PREVIEW_BYTES,
            })
        }
        TOOL_WRITE_FILE => {
            let path: String = args
                .get(JKEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let content: String = args
                .get(JKEY_CONTENT)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let out: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::WriteFile {
                path,
                content,
                origin_device: origin,
            });
            if let AgentRpcResponse::FileWriteResult(ref res) = out
                && res.get_verdict() == PermissionVerdict::Allow
            {
                mutated = true;
            }
            out
        }
        TOOL_SEARCH_FILES => {
            let query: String = args
                .get(JKEY_QUERY)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let ws_root: String = engine.device_info().get_workspace_root().clone();
            let hits: Vec<String> =
                search_workspace_text(Path::new(&ws_root), &query, 40).unwrap_or_default();
            let match_vals: Vec<Value> = hits.into_iter().map(Value::String).collect();
            let payload: Value = json_obj(vec![(JKEY_MATCHES, Value::Array(match_vals))]);
            return (
                to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
                false,
                None,
            );
        }
        TOOL_RUN_COMMAND => {
            let command: String = args
                .get(JKEY_COMMAND)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
                command,
                cwd: None,
                harness: AgentHarnessKind::Native,
                origin_device: origin,
            })
        }
        TOOL_GIT_CLONE => {
            let url: String = args
                .get(JKEY_URL)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let target_dir: Option<String> = args
                .get(JKEY_TARGET_DIR)
                .and_then(|v: &Value| v.as_str())
                .filter(|s: &&str| !s.trim().is_empty())
                .map(|s: &str| s.to_string());
            let out: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::GitClone {
                url,
                target_dir,
                origin_device: origin,
            });
            if let AgentRpcResponse::CommandResult(ref res) = out
                && res.get_verdict() == PermissionVerdict::Allow
                && res.get_exit_code() == 0
            {
                mutated = true;
            }
            out
        }
        TOOL_LOAD_SKILL => {
            let skill_id: String = args
                .get(JKEY_SKILL_ID)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            engine.dispatch_rpc(AgentRpcRequest::LoadProgressiveSkill { skill_id })
        }
        other => AgentRpcResponse::Error {
            code: RPC_ERR_BAD_REQUEST.to_string(),
            message: format!("unknown tool `{other}`"),
        },
    };
    let pending_approval: Option<LlmPendingApproval> = match &resp {
        AgentRpcResponse::CommandResult(res)
            if res.get_verdict() == PermissionVerdict::RequireApproval =>
        {
            res.pending_approval_id().map(|aid: &str| {
                let reason: String = if res.get_stderr().trim().is_empty() {
                    format!(
                        "Command `{}` requires permission approval.",
                        res.get_command()
                    )
                } else {
                    res.get_stderr().clone()
                };
                let mut approval: LlmPendingApproval =
                    LlmPendingApproval::new(aid.to_string(), res.get_command().clone(), reason);
                approval.set_tool_call_id(call.get_call_id().clone());
                approval.set_tool_name(call.get_name().clone());
                approval
            })
        }
        AgentRpcResponse::FileWriteResult(res)
            if res.get_verdict() == PermissionVerdict::RequireApproval =>
        {
            res.pending_approval_id().map(|aid: &str| {
                let mut approval: LlmPendingApproval = LlmPendingApproval::new(
                    aid.to_string(),
                    res.get_rel_path().clone(),
                    format!(
                        "File write to `{}` requires permission approval.",
                        res.get_rel_path()
                    ),
                );
                approval.set_tool_call_id(call.get_call_id().clone());
                approval.set_tool_name(call.get_name().clone());
                approval
            })
        }
        _ => None,
    };
    let serialized: String = match &resp {
        AgentRpcResponse::CommandResult(res) => format_command_outcome_tool_json(res),
        AgentRpcResponse::FileWriteResult(res) => format_file_write_outcome_tool_json(res),
        _ => to_string(&resp).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
    };
    (serialized, mutated, pending_approval)
}

/// Builds a configured native `http-request` [`HttpClient`] for LLM requests with connect/read timeouts, compression decoding, keep-alive pooling, and bounded redirects.
///
/// # Arguments
///
/// - `u64` - Overall request timeout in seconds.
///
/// # Returns
///
/// - `HttpClient` - Configured synchronous HTTP client instance.
#[cfg(not(target_arch = "wasm32"))]
fn build_llm_http_client(timeout_secs: u64) -> HttpClient {
    let timeout_ms: u64 = timeout_secs.saturating_mul(1000);
    let connect_ms: u64 = LLM_CONNECT_TIMEOUT_MS.min(timeout_ms);
    HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(connect_ms)
        .keep_alive(true)
        .decode(true)
        .redirect(LLM_MAX_REDIRECTS)
        .build()
}

/// Applies provider authentication, optional JSON content-type, and custom headers to a native `http-request` request builder.
///
/// # Arguments
///
/// - `&mut RequestBuilder` - Outgoing HTTP request builder.
/// - `&ModelProviderProfile` - Target provider profile.
/// - `&str` - Resolved runtime API key string.
/// - `bool` - Whether to attach `Content-Type: application/json`.
#[cfg(not(target_arch = "wasm32"))]
fn apply_request_headers(
    req: &mut RequestBuilder,
    profile: &ModelProviderProfile,
    resolved_key: &str,
    include_json_content_type: bool,
) {
    if include_json_content_type {
        let _: &mut RequestBuilder = req.header(HEADER_CONTENT_TYPE, MIME_JSON);
    }
    match profile.get_wire_api() {
        ProviderWireApi::OpenAiChat | ProviderWireApi::OpenAiResponses => {
            if !resolved_key.is_empty() {
                let _: &mut RequestBuilder = req.header(
                    HEADER_AUTHORIZATION,
                    format!("{AUTH_BEARER_PREFIX}{resolved_key}"),
                );
            }
        }
        ProviderWireApi::AnthropicMessages => {
            if !resolved_key.is_empty() {
                let _: &mut RequestBuilder = req.header(HEADER_ANTHROPIC_KEY, resolved_key);
            }
            let _: &mut RequestBuilder =
                req.header(HEADER_ANTHROPIC_VERSION, ANTHROPIC_API_VERSION);
        }
        ProviderWireApi::GeminiGenerateContent => {
            if !resolved_key.is_empty() {
                let _: &mut RequestBuilder = req.header(HEADER_GEMINI_KEY, resolved_key);
            }
        }
    }
    for (hk, hv) in profile.get_custom_headers().iter() {
        let _: &mut RequestBuilder = req.header(hk.as_str(), hv.as_str());
    }
}

/// Fetches available model IDs from the user's configured custom provider endpoint (`GET /models`).
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Sorted discovered model identifiers or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
pub fn fetch_provider_models(profile: &ModelProviderProfile) -> Result<Vec<String>, String> {
    profile.validate()?;
    let base: String = profile.normalized_base_url();
    let key: String = resolve_profile_api_key(profile);
    let url: String = match profile.get_wire_api() {
        ProviderWireApi::AnthropicMessages => {
            if base.ends_with(ANTHROPIC_V1_SUFFIX) {
                format!("{base}/models")
            } else {
                format!("{base}/v1/models")
            }
        }
        _ => format!("{base}/models"),
    };
    let client: HttpClient = build_llm_http_client(LLM_PROBE_TIMEOUT_SECS);
    let mut req: RequestBuilder = client.get(&url);
    apply_request_headers(&mut req, profile, &key, false);
    let resp: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("HTTP GET `{url}` failed: {err}"))?;
    let status: usize = resp.get_status_code();
    let body_text: String = resp.text();
    if !(200..300).contains(&status) {
        let snippet: String = body_text.chars().take(240).collect();
        return Err(format!("HTTP {status} from `{url}`: {snippet}"));
    }
    let parsed: Value = from_str::<Value>(&body_text)
        .map_err(|err: Error| format!("invalid JSON from `{url}`: {err}"))?;
    let mut ids: Vec<String> = Vec::new();
    if let Some(arr) = parsed.get(JKEY_DATA).and_then(|v: &Value| v.as_array()) {
        for item in arr.iter() {
            if let Some(id_str) = item.get(JKEY_ID).and_then(|v: &Value| v.as_str()) {
                ids.push(id_str.to_string());
            }
        }
    }
    if let Some(arr) = parsed.get(JKEY_MODELS).and_then(|v: &Value| v.as_array()) {
        for item in arr.iter() {
            if let Some(name_str) = item.get(JKEY_NAME).and_then(|v: &Value| v.as_str()) {
                let clean: &str = name_str
                    .strip_prefix(GEMINI_MODELS_PREFIX)
                    .unwrap_or(name_str);
                ids.push(clean.to_string());
            } else if let Some(id_str) = item.get(JKEY_ID).and_then(|v: &Value| v.as_str()) {
                ids.push(id_str.to_string());
            }
        }
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

/// WebAssembly stub returning an unsupported error for native HTTP model discovery.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub fn fetch_provider_models(_profile: &ModelProviderProfile) -> Result<Vec<String>, String> {
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// Tests connectivity and authentication against `profile`, returning HTTP status, round-trip latency, and discovered model count.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target custom model profile to probe.
///
/// # Returns
///
/// - `ModelConnectionTestResult` - Structured probe outcome.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn test_provider_connection(profile: &ModelProviderProfile) -> ModelConnectionTestResult {
    let started: Instant = Instant::now();
    match fetch_provider_models(profile) {
        Ok(models) => {
            let latency_ms: u64 = started.elapsed().as_millis() as u64;
            let count: usize = models.len();
            ModelConnectionTestResult::new(
                true,
                200,
                latency_ms,
                count,
                format!(
                    "Connected to {} ({latency_ms}ms · {count} models discovered)",
                    profile.get_name()
                ),
            )
        }
        Err(err_msg) => {
            let latency_ms: u64 = started.elapsed().as_millis() as u64;
            ModelConnectionTestResult::new(false, 0, latency_ms, 0, err_msg)
        }
    }
}

/// WebAssembly stub returning an unsupported connection probe result.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile (unused on WebAssembly).
///
/// # Returns
///
/// - `ModelConnectionTestResult` - Failed probe result explaining native runtime requirement.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn test_provider_connection(_profile: &ModelProviderProfile) -> ModelConnectionTestResult {
    ModelConnectionTestResult::new(false, 0, 0, 0, ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// Parses one OpenAI `/chat/completions` JSON response into `(text, tool_calls, prompt_tokens, completion_tokens)`.
///
/// # Arguments
///
/// - `&Value` - Decoded OpenAI Chat Completions JSON response.
///
/// # Returns
///
/// - `(String, Vec<LlmToolCall>, u32, u32)` - Assistant text, tool calls, prompt tokens, and completion tokens.
#[cfg(not(target_arch = "wasm32"))]
fn parse_openai_chat_response(parsed: &Value) -> (String, Vec<LlmToolCall>, u32, u32) {
    let prompt_tok: u32 = parsed
        .pointer(JPTR_USAGE_PROMPT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let comp_tok: u32 = parsed
        .pointer(JPTR_USAGE_COMPLETION_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let Some(msg) = parsed.pointer(JPTR_CHOICES_0_MESSAGE) else {
        return (String::new(), Vec::new(), prompt_tok, comp_tok);
    };
    let text: String = msg
        .get(JKEY_CONTENT)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut calls: Vec<LlmToolCall> = Vec::new();
    if let Some(arr) = msg.get(JKEY_TOOL_CALLS).and_then(|v: &Value| v.as_array()) {
        for (idx, item) in arr.iter().enumerate() {
            let call_id: String = item
                .get(JKEY_ID)
                .and_then(|v: &Value| v.as_str())
                .map(|s: &str| s.to_string())
                .unwrap_or_else(|| format!("call-{idx}"));
            let name: String = item
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let args_json: String = item
                .pointer(JPTR_FUNCTION_ARGUMENTS)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or(EMPTY_JSON_OBJ)
                .to_string();
            if !name.is_empty() {
                calls.push(LlmToolCall::new(call_id, name, args_json));
            }
        }
    }
    (text, calls, prompt_tok, comp_tok)
}

/// Parses one OpenAI `/responses` (Codex) JSON response into `(text, tool_calls, prompt_tokens, completion_tokens)`.
///
/// # Arguments
///
/// - `&Value` - Decoded OpenAI Responses JSON payload.
///
/// # Returns
///
/// - `(String, Vec<LlmToolCall>, u32, u32)` - Assistant text, tool calls, input tokens, and output tokens.
#[cfg(not(target_arch = "wasm32"))]
fn parse_openai_responses_payload(parsed: &Value) -> (String, Vec<LlmToolCall>, u32, u32) {
    let prompt_tok: u32 = parsed
        .pointer(JPTR_USAGE_INPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let comp_tok: u32 = parsed
        .pointer(JPTR_USAGE_OUTPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let mut text_parts: Vec<String> = Vec::new();
    let mut calls: Vec<LlmToolCall> = Vec::new();
    if let Some(top_text) = parsed
        .get(JKEY_OUTPUT_TEXT)
        .and_then(|v: &Value| v.as_str())
        && !top_text.is_empty()
    {
        text_parts.push(top_text.to_string());
    }
    if let Some(outputs) = parsed.get(JKEY_OUTPUT).and_then(|v: &Value| v.as_array()) {
        for (idx, item) in outputs.iter().enumerate() {
            let kind: &str = item
                .get(JKEY_TYPE)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            if kind == JVAL_MESSAGE
                && let Some(content) = item.get(JKEY_CONTENT).and_then(|v: &Value| v.as_array())
            {
                for part in content.iter() {
                    if let Some(txt) = part.get(JKEY_TEXT).and_then(|v: &Value| v.as_str()) {
                        text_parts.push(txt.to_string());
                    }
                }
            } else if kind == JVAL_FUNCTION_CALL {
                let call_id: String = item
                    .get(JKEY_CALL_ID)
                    .or_else(|| item.get(JKEY_ID))
                    .and_then(|v: &Value| v.as_str())
                    .map(|s: &str| s.to_string())
                    .unwrap_or_else(|| format!("resp-call-{idx}"));
                let name: String = item
                    .get(JKEY_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let args: String = item
                    .get(JKEY_ARGUMENTS)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or(EMPTY_JSON_OBJ)
                    .to_string();
                if !name.is_empty() {
                    calls.push(LlmToolCall::new(call_id, name, args));
                }
            }
        }
    }
    (text_parts.join("\n"), calls, prompt_tok, comp_tok)
}

/// Parses one Anthropic `/v1/messages` JSON response into `(text, tool_calls, prompt_tokens, completion_tokens)`.
///
/// # Arguments
///
/// - `&Value` - Decoded Anthropic Messages JSON payload.
///
/// # Returns
///
/// - `(String, Vec<LlmToolCall>, u32, u32)` - Assistant text, tool calls, input tokens, and output tokens.
#[cfg(not(target_arch = "wasm32"))]
fn parse_anthropic_response(parsed: &Value) -> (String, Vec<LlmToolCall>, u32, u32) {
    let prompt_tok: u32 = parsed
        .pointer(JPTR_USAGE_INPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let comp_tok: u32 = parsed
        .pointer(JPTR_USAGE_OUTPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let mut text_parts: Vec<String> = Vec::new();
    let mut calls: Vec<LlmToolCall> = Vec::new();
    if let Some(blocks) = parsed.get(JKEY_CONTENT).and_then(|v: &Value| v.as_array()) {
        for (idx, block) in blocks.iter().enumerate() {
            let kind: &str = block
                .get(JKEY_TYPE)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            if kind == JVAL_TEXT
                && let Some(txt) = block.get(JKEY_TEXT).and_then(|v: &Value| v.as_str())
            {
                text_parts.push(txt.to_string());
            } else if kind == JVAL_TOOL_USE {
                let call_id: String = block
                    .get(JKEY_ID)
                    .and_then(|v: &Value| v.as_str())
                    .map(|s: &str| s.to_string())
                    .unwrap_or_else(|| format!("anth-call-{idx}"));
                let name: String = block
                    .get(JKEY_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let args: String = block
                    .get(JKEY_INPUT)
                    .map(|v: &Value| to_string(v).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()))
                    .unwrap_or_else(|| EMPTY_JSON_OBJ.to_string());
                if !name.is_empty() {
                    calls.push(LlmToolCall::new(call_id, name, args));
                }
            }
        }
    }
    (text_parts.join("\n"), calls, prompt_tok, comp_tok)
}

/// Parses one Google Gemini `generateContent` JSON response into `(text, tool_calls, prompt_tokens, completion_tokens)`.
///
/// # Arguments
///
/// - `&Value` - Decoded Gemini `generateContent` JSON payload.
///
/// # Returns
///
/// - `(String, Vec<LlmToolCall>, u32, u32)` - Assistant text, tool calls, prompt tokens, and candidate tokens.
#[cfg(not(target_arch = "wasm32"))]
fn parse_gemini_response(parsed: &Value) -> (String, Vec<LlmToolCall>, u32, u32) {
    let prompt_tok: u32 = parsed
        .pointer(JPTR_GEMINI_PROMPT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let comp_tok: u32 = parsed
        .pointer(JPTR_GEMINI_CANDIDATE_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let mut text_parts: Vec<String> = Vec::new();
    let mut calls: Vec<LlmToolCall> = Vec::new();
    if let Some(parts) = parsed
        .pointer(JPTR_GEMINI_CANDIDATES_0_PARTS)
        .and_then(|v: &Value| v.as_array())
    {
        for (idx, part) in parts.iter().enumerate() {
            if let Some(txt) = part.get(JKEY_TEXT).and_then(|v: &Value| v.as_str()) {
                text_parts.push(txt.to_string());
            }
            if let Some(fc) = part.get(JKEY_FUNCTION_CALL) {
                let name: String = fc
                    .get(JKEY_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let args: String = fc
                    .get(JKEY_ARGS)
                    .map(|v: &Value| to_string(v).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()))
                    .unwrap_or_else(|| EMPTY_JSON_OBJ.to_string());
                if !name.is_empty() {
                    calls.push(LlmToolCall::new(format!("gem-call-{idx}"), name, args));
                }
            }
        }
    }
    (text_parts.join("\n"), calls, prompt_tok, comp_tok)
}

/// Reads an OpenAI/Anthropic/Gemini Server-Sent Events stream incrementally using lossy UTF-8 byte framing, forwarding text deltas live via `on_delta`.
///
/// # Arguments
///
/// - `ProviderWireApi` - Active provider wire protocol.
/// - `R` - Buffered stream reader over the HTTP response body.
/// - `&AtomicBool` - Cancellation flag checked between SSE lines.
/// - `&mut DeltaFn` - Live delta callback invoked for each incoming Markdown text chunk.
///
/// # Returns
///
/// - `Result<(String, Vec<LlmToolCall>, u32, u32), String>` - Accumulated assistant text, tool calls, prompt tokens, and completion tokens.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_provider_sse_stream<R, DeltaFn>(
    wire_api: ProviderWireApi,
    reader: R,
    cancel_flag: &AtomicBool,
    on_delta: &mut DeltaFn,
) -> Result<(String, Vec<LlmToolCall>, u32, u32), String>
where
    R: BufRead,
    DeltaFn: FnMut(&str),
{
    let mut full_text: String = String::new();
    let mut prompt_tokens: u32 = 0;
    let mut completion_tokens: u32 = 0;
    let mut openai_calls: BTreeMap<usize, (String, String, String)> = BTreeMap::new();
    let mut anth_calls: BTreeMap<usize, (String, String, String)> = BTreeMap::new();
    let mut direct_calls: Vec<LlmToolCall> = Vec::new();
    let mut responses_final: Option<(String, Vec<LlmToolCall>, u32, u32)> = None;
    let mut buf_reader: R = reader;
    let mut raw_line: Vec<u8> = Vec::new();
    loop {
        if cancel_flag.load(Ordering::Acquire) {
            break;
        }
        raw_line.clear();
        let read_bytes: usize = match buf_reader.read_until(b'\n', &mut raw_line) {
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(format!("SSE stream interrupted: {err}")),
        };
        if read_bytes == 0 {
            break;
        }
        let line_cow: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&raw_line);
        let trimmed: &str = line_cow.trim();
        let Some(data_raw) = trimmed.strip_prefix(SSE_DATA_PREFIX) else {
            continue;
        };
        let data: &str = data_raw.trim();
        if data.is_empty() || data == SSE_DONE_SENTINEL {
            continue;
        }
        let Ok(val) = from_str::<Value>(data) else {
            continue;
        };
        match wire_api {
            ProviderWireApi::OpenAiChat => {
                if let Some(p) = val
                    .pointer(JPTR_USAGE_PROMPT_TOKENS)
                    .and_then(|v: &Value| v.as_u64())
                {
                    prompt_tokens = p as u32;
                }
                if let Some(c) = val
                    .pointer(JPTR_USAGE_COMPLETION_TOKENS)
                    .and_then(|v: &Value| v.as_u64())
                {
                    completion_tokens = c as u32;
                }
                if let Some(delta) = val.pointer(JPTR_CHOICES_0_DELTA) {
                    if let Some(chunk) = delta.get(JKEY_CONTENT).and_then(|v: &Value| v.as_str())
                        && !chunk.is_empty()
                    {
                        full_text.push_str(chunk);
                        on_delta(chunk);
                    }
                    if let Some(tc_arr) = delta
                        .get(JKEY_TOOL_CALLS)
                        .and_then(|v: &Value| v.as_array())
                    {
                        for item in tc_arr.iter() {
                            let explicit_idx: Option<usize> = item
                                .get(JKEY_INDEX)
                                .and_then(|v: &Value| v.as_u64())
                                .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX));
                            let has_id: bool = item
                                .get(JKEY_ID)
                                .and_then(|v: &Value| v.as_str())
                                .is_some_and(|s: &str| !s.is_empty());
                            let idx: usize = explicit_idx.unwrap_or_else(|| {
                                if has_id {
                                    openai_calls
                                        .keys()
                                        .next_back()
                                        .map(|k: &usize| k.saturating_add(1))
                                        .unwrap_or(0)
                                } else {
                                    openai_calls.keys().next_back().copied().unwrap_or(0)
                                }
                            });
                            let entry: &mut (String, String, String) =
                                openai_calls.entry(idx).or_default();
                            if let Some(id) = item.get(JKEY_ID).and_then(|v: &Value| v.as_str())
                                && !id.is_empty()
                            {
                                entry.0 = id.to_string();
                            }
                            if let Some(fn_obj) = item.get(JKEY_FUNCTION) {
                                if let Some(nm) =
                                    fn_obj.get(JKEY_NAME).and_then(|v: &Value| v.as_str())
                                    && !nm.is_empty()
                                {
                                    entry.1.push_str(nm);
                                }
                                if let Some(ar) =
                                    fn_obj.get(JKEY_ARGUMENTS).and_then(|v: &Value| v.as_str())
                                    && !ar.is_empty()
                                {
                                    entry.2.push_str(ar);
                                }
                            }
                        }
                    }
                }
            }
            ProviderWireApi::OpenAiResponses => {
                let ev_type: &str = val
                    .get(JKEY_TYPE)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                if ev_type == SSE_EV_RESPONSE_TEXT_DELTA
                    && let Some(chunk) = val.get(JKEY_DELTA).and_then(|v: &Value| v.as_str())
                    && !chunk.is_empty()
                {
                    full_text.push_str(chunk);
                    on_delta(chunk);
                } else if ev_type == SSE_EV_RESPONSE_COMPLETED
                    && let Some(resp_obj) = val.get(JKEY_RESPONSE)
                {
                    responses_final = Some(parse_openai_responses_payload(resp_obj));
                }
            }
            ProviderWireApi::AnthropicMessages => {
                let ev_type: &str = val
                    .get(JKEY_TYPE)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                if ev_type == SSE_EV_MESSAGE_START {
                    if let Some(p) = val
                        .pointer(JPTR_ANTHROPIC_MSG_INPUT_TOKENS)
                        .and_then(|v: &Value| v.as_u64())
                    {
                        prompt_tokens = p as u32;
                    }
                } else if ev_type == SSE_EV_MESSAGE_DELTA {
                    if let Some(c) = val
                        .pointer(JPTR_USAGE_OUTPUT_TOKENS)
                        .and_then(|v: &Value| v.as_u64())
                    {
                        completion_tokens = c as u32;
                    }
                } else if ev_type == SSE_EV_CONTENT_BLOCK_START {
                    let idx: usize = val
                        .get(JKEY_INDEX)
                        .and_then(|v: &Value| v.as_u64())
                        .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX))
                        .unwrap_or(0);
                    if let Some(block) = val.get(JKEY_CONTENT_BLOCK)
                        && block.get(JKEY_TYPE).and_then(|v: &Value| v.as_str())
                            == Some(JVAL_TOOL_USE)
                    {
                        let id: String = block
                            .get(JKEY_ID)
                            .and_then(|v: &Value| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let name: String = block
                            .get(JKEY_NAME)
                            .and_then(|v: &Value| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let _: Option<(String, String, String)> =
                            anth_calls.insert(idx, (id, name, String::new()));
                    }
                } else if ev_type == SSE_EV_CONTENT_BLOCK_DELTA {
                    let idx: usize = val
                        .get(JKEY_INDEX)
                        .and_then(|v: &Value| v.as_u64())
                        .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX))
                        .unwrap_or(0);
                    if let Some(delta) = val.get(JKEY_DELTA) {
                        let d_type: &str = delta
                            .get(JKEY_TYPE)
                            .and_then(|v: &Value| v.as_str())
                            .unwrap_or("");
                        if d_type == SSE_DELTA_TEXT
                            && let Some(chunk) =
                                delta.get(JKEY_TEXT).and_then(|v: &Value| v.as_str())
                            && !chunk.is_empty()
                        {
                            full_text.push_str(chunk);
                            on_delta(chunk);
                        } else if d_type == SSE_DELTA_INPUT_JSON
                            && let Some(part) = delta
                                .get(JKEY_PARTIAL_JSON)
                                .and_then(|v: &Value| v.as_str())
                            && let Some(entry) = anth_calls.get_mut(&idx)
                        {
                            entry.2.push_str(part);
                        }
                    }
                }
            }
            ProviderWireApi::GeminiGenerateContent => {
                let (chunk_text, chunk_calls, p_tok, c_tok): (String, Vec<LlmToolCall>, u32, u32) =
                    parse_gemini_response(&val);
                if !chunk_text.is_empty() {
                    full_text.push_str(&chunk_text);
                    on_delta(&chunk_text);
                }
                direct_calls.extend(chunk_calls);
                if p_tok > 0 {
                    prompt_tokens = p_tok;
                }
                if c_tok > 0 {
                    completion_tokens = c_tok;
                }
            }
        }
    }
    if let Some((resp_text, resp_calls, p_tok, c_tok)) = responses_final {
        let final_out: String = if full_text.is_empty() {
            resp_text
        } else {
            full_text
        };
        return Ok((final_out, resp_calls, p_tok, c_tok));
    }
    for (idx, (id, name, args)) in openai_calls.into_iter() {
        if !name.is_empty() {
            let call_id: String = if id.is_empty() {
                format!("call_{idx}")
            } else {
                id
            };
            let args_json: String = if args.trim().is_empty() {
                EMPTY_JSON_OBJ.to_string()
            } else {
                args
            };
            direct_calls.push(LlmToolCall::new(call_id, name, args_json));
        }
    }
    for (idx, (id, name, args)) in anth_calls.into_iter() {
        if !name.is_empty() {
            let call_id: String = if id.is_empty() {
                format!("toolu_{idx}")
            } else {
                id
            };
            let args_json: String = if args.trim().is_empty() {
                EMPTY_JSON_OBJ.to_string()
            } else {
                args
            };
            direct_calls.push(LlmToolCall::new(call_id, name, args_json));
        }
    }
    Ok((full_text, direct_calls, prompt_tokens, completion_tokens))
}

/// Builds the wire-protocol endpoint URL and JSON request payload for a single LLM completion step across all supported provider APIs.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile specifying wire protocol, endpoint base URL, and generation parameters.
/// - `&[LlmChatMessage]` - Ordered conversation history including system instructions, user turns, assistant tool calls, and tool outputs.
/// - `&[Value]` - OpenAI-style function tool schemas available to the model.
/// - `bool` - Whether SSE streaming fields or endpoint variants should be enabled.
///
/// # Returns
///
/// - `(String, Value)` - Target HTTP endpoint URL and serialized JSON request payload.
#[must_use]
pub fn build_provider_request_payload(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
    tools: &[Value],
    request_stream: bool,
) -> (String, Value) {
    let base: String = profile.normalized_base_url();
    let max_tokens: u32 = if profile.get_max_tokens() == 0 {
        DEFAULT_MODEL_MAX_TOKENS
    } else {
        profile.get_max_tokens()
    };
    let (url, mut payload): (String, Value) = match profile.get_wire_api() {
        ProviderWireApi::OpenAiChat => {
            let wire_msgs: Vec<Value> = messages
                .iter()
                .map(|m: &LlmChatMessage| match m.get_role() {
                    LlmMessageRole::System => json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_SYSTEM)),
                        (JKEY_CONTENT, jstr(m.get_content())),
                    ]),
                    LlmMessageRole::User => json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_USER)),
                        (JKEY_CONTENT, jstr(m.get_content())),
                    ]),
                    LlmMessageRole::Assistant => {
                        if m.get_tool_calls().is_empty() {
                            json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_ASSISTANT)),
                                (JKEY_CONTENT, jstr(m.get_content())),
                            ])
                        } else {
                            let tc_json: Vec<Value> = m
                                .get_tool_calls()
                                .iter()
                                .map(|tc: &LlmToolCall| {
                                    json_obj(vec![
                                        (JKEY_ID, jstr(tc.get_call_id())),
                                        (JKEY_TYPE, jstr(JVAL_FUNCTION)),
                                        (
                                            JKEY_FUNCTION,
                                            json_obj(vec![
                                                (JKEY_NAME, jstr(tc.get_name())),
                                                (JKEY_ARGUMENTS, jstr(tc.get_arguments_json())),
                                            ]),
                                        ),
                                    ])
                                })
                                .collect();
                            json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_ASSISTANT)),
                                (JKEY_CONTENT, jstr(m.get_content())),
                                (JKEY_TOOL_CALLS, Value::Array(tc_json)),
                            ])
                        }
                    }
                    LlmMessageRole::Tool => json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_TOOL)),
                        (JKEY_TOOL_CALL_ID, jstr(m.get_tool_call_id())),
                        (JKEY_CONTENT, jstr(m.get_content())),
                    ]),
                })
                .collect();
            let mut body_entries: Vec<(&str, Value)> = vec![
                (JKEY_MODEL, jstr(profile.get_model_id())),
                (JKEY_MESSAGES, Value::Array(wire_msgs)),
                (JKEY_MAX_TOKENS, Value::from(max_tokens)),
                (JKEY_TEMPERATURE, Value::from(profile.get_temperature())),
                (JKEY_TOOLS, Value::Array(tools.to_vec())),
            ];
            if profile.get_reasoning_effort() != ReasoningEffort::Default {
                body_entries.push((
                    JKEY_REASONING_EFFORT,
                    jstr(profile.get_reasoning_effort().as_str()),
                ));
            }
            (format!("{base}/chat/completions"), json_obj(body_entries))
        }
        ProviderWireApi::OpenAiResponses => {
            let mut input_items: Vec<Value> = Vec::new();
            let mut instructions_parts: Vec<String> = Vec::new();
            for m in messages.iter() {
                match m.get_role() {
                    LlmMessageRole::System => instructions_parts.push(m.get_content().clone()),
                    LlmMessageRole::User => {
                        input_items.push(json_obj(vec![
                            (JKEY_ROLE, jstr(JVAL_USER)),
                            (JKEY_CONTENT, jstr(m.get_content())),
                        ]));
                    }
                    LlmMessageRole::Assistant => {
                        if !m.get_content().is_empty() {
                            input_items.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_ASSISTANT)),
                                (JKEY_CONTENT, jstr(m.get_content())),
                            ]));
                        }
                        for tc in m.get_tool_calls().iter() {
                            input_items.push(json_obj(vec![
                                (JKEY_TYPE, jstr(JVAL_FUNCTION_CALL)),
                                (JKEY_CALL_ID, jstr(tc.get_call_id())),
                                (JKEY_NAME, jstr(tc.get_name())),
                                (JKEY_ARGUMENTS, jstr(tc.get_arguments_json())),
                            ]));
                        }
                    }
                    LlmMessageRole::Tool => {
                        input_items.push(json_obj(vec![
                            (JKEY_TYPE, jstr(JVAL_FUNCTION_CALL_OUTPUT)),
                            (JKEY_CALL_ID, jstr(m.get_tool_call_id())),
                            (JKEY_OUTPUT, jstr(m.get_content())),
                        ]));
                    }
                }
            }
            let resp_tools: Vec<Value> = tools
                .iter()
                .filter_map(|t: &Value| {
                    let f: &Value = t.get(JKEY_FUNCTION)?;
                    Some(json_obj(vec![
                        (JKEY_TYPE, jstr(JVAL_FUNCTION)),
                        (JKEY_NAME, f.get(JKEY_NAME).cloned().unwrap_or(Value::Null)),
                        (
                            JKEY_DESCRIPTION,
                            f.get(JKEY_DESCRIPTION).cloned().unwrap_or(Value::Null),
                        ),
                        (
                            JKEY_PARAMETERS,
                            f.get(JKEY_PARAMETERS).cloned().unwrap_or(Value::Null),
                        ),
                    ]))
                })
                .collect();
            let mut body_entries: Vec<(&str, Value)> = vec![
                (JKEY_MODEL, jstr(profile.get_model_id())),
                (JKEY_INPUT, Value::Array(input_items)),
                (JKEY_MAX_OUTPUT_TOKENS, Value::from(max_tokens)),
                (JKEY_TOOLS, Value::Array(resp_tools)),
            ];
            if !instructions_parts.is_empty() {
                body_entries.push((JKEY_INSTRUCTIONS, jstr(&instructions_parts.join("\n\n"))));
            }
            (format!("{base}/responses"), json_obj(body_entries))
        }
        ProviderWireApi::AnthropicMessages => {
            let mut sys_parts: Vec<String> = Vec::new();
            let mut wire_msgs: Vec<Value> = Vec::new();
            for m in messages.iter() {
                match m.get_role() {
                    LlmMessageRole::System => sys_parts.push(m.get_content().clone()),
                    LlmMessageRole::User => {
                        wire_msgs.push(json_obj(vec![
                            (JKEY_ROLE, jstr(JVAL_USER)),
                            (JKEY_CONTENT, jstr(m.get_content())),
                        ]));
                    }
                    LlmMessageRole::Assistant => {
                        if m.get_tool_calls().is_empty() {
                            wire_msgs.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_ASSISTANT)),
                                (JKEY_CONTENT, jstr(m.get_content())),
                            ]));
                        } else {
                            let mut blocks: Vec<Value> = Vec::new();
                            if !m.get_content().is_empty() {
                                blocks.push(json_obj(vec![
                                    (JKEY_TYPE, jstr(JVAL_TEXT)),
                                    (JKEY_TEXT, jstr(m.get_content())),
                                ]));
                            }
                            for tc in m.get_tool_calls().iter() {
                                let inp: Value = from_str::<Value>(tc.get_arguments_json())
                                    .unwrap_or_else(|_| Value::Object(Map::new()));
                                blocks.push(json_obj(vec![
                                    (JKEY_TYPE, jstr(JVAL_TOOL_USE)),
                                    (JKEY_ID, jstr(tc.get_call_id())),
                                    (JKEY_NAME, jstr(tc.get_name())),
                                    (JKEY_INPUT, inp),
                                ]));
                            }
                            wire_msgs.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_ASSISTANT)),
                                (JKEY_CONTENT, Value::Array(blocks)),
                            ]));
                        }
                    }
                    LlmMessageRole::Tool => {
                        let tool_block: Value = json_obj(vec![
                            (JKEY_TYPE, jstr(JVAL_TOOL_RESULT)),
                            (JKEY_TOOL_USE_ID, jstr(m.get_tool_call_id())),
                            (JKEY_CONTENT, jstr(m.get_content())),
                        ]);
                        let merged: bool = if let Some(prev) = wire_msgs.last_mut()
                            && prev.get(JKEY_ROLE).and_then(|v: &Value| v.as_str())
                                == Some(JVAL_USER)
                            && let Some(arr) = prev
                                .get_mut(JKEY_CONTENT)
                                .and_then(|v: &mut Value| v.as_array_mut())
                        {
                            arr.push(tool_block.clone());
                            true
                        } else {
                            false
                        };
                        if !merged {
                            wire_msgs.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_CONTENT, Value::Array(vec![tool_block])),
                            ]));
                        }
                    }
                }
            }
            let anth_tools: Vec<Value> = tools
                .iter()
                .filter_map(|t: &Value| {
                    let f: &Value = t.get(JKEY_FUNCTION)?;
                    Some(json_obj(vec![
                        (JKEY_NAME, f.get(JKEY_NAME).cloned().unwrap_or(Value::Null)),
                        (
                            JKEY_DESCRIPTION,
                            f.get(JKEY_DESCRIPTION).cloned().unwrap_or(Value::Null),
                        ),
                        (
                            JKEY_INPUT_SCHEMA,
                            f.get(JKEY_PARAMETERS).cloned().unwrap_or(Value::Null),
                        ),
                    ]))
                })
                .collect();
            let mut body_entries: Vec<(&str, Value)> = vec![
                (JKEY_MODEL, jstr(profile.get_model_id())),
                (JKEY_MAX_TOKENS, Value::from(max_tokens)),
                (JKEY_MESSAGES, Value::Array(wire_msgs)),
                (JKEY_TOOLS, Value::Array(anth_tools)),
            ];
            if !sys_parts.is_empty() {
                body_entries.push((JKEY_SYSTEM, jstr(&sys_parts.join("\n\n"))));
            }
            let endpoint: String = if base.ends_with(ANTHROPIC_V1_SUFFIX) {
                format!("{base}/messages")
            } else {
                format!("{base}/v1/messages")
            };
            (endpoint, json_obj(body_entries))
        }
        ProviderWireApi::GeminiGenerateContent => {
            let mut sys_parts: Vec<String> = Vec::new();
            let mut contents: Vec<Value> = Vec::new();
            for m in messages.iter() {
                match m.get_role() {
                    LlmMessageRole::System => sys_parts.push(m.get_content().clone()),
                    LlmMessageRole::User => {
                        let part: Value = json_obj(vec![(JKEY_TEXT, jstr(m.get_content()))]);
                        contents.push(json_obj(vec![
                            (JKEY_ROLE, jstr(JVAL_USER)),
                            (JKEY_PARTS, Value::Array(vec![part])),
                        ]));
                    }
                    LlmMessageRole::Assistant => {
                        let mut parts: Vec<Value> = Vec::new();
                        if !m.get_content().is_empty() {
                            parts.push(json_obj(vec![(JKEY_TEXT, jstr(m.get_content()))]));
                        }
                        for tc in m.get_tool_calls().iter() {
                            let args_val: Value = from_str::<Value>(tc.get_arguments_json())
                                .unwrap_or_else(|_| Value::Object(Map::new()));
                            parts.push(json_obj(vec![(
                                JKEY_FUNCTION_CALL,
                                json_obj(vec![
                                    (JKEY_NAME, jstr(tc.get_name())),
                                    (JKEY_ARGS, args_val),
                                ]),
                            )]));
                        }
                        contents.push(json_obj(vec![
                            (JKEY_ROLE, jstr(JVAL_MODEL)),
                            (JKEY_PARTS, Value::Array(parts)),
                        ]));
                    }
                    LlmMessageRole::Tool => {
                        let resp_val: Value = match from_str::<Value>(m.get_content()) {
                            Ok(val @ Value::Object(_)) => val,
                            Ok(other) => json_obj(vec![(JKEY_OUTPUT, other)]),
                            Err(_) => json_obj(vec![(JKEY_OUTPUT, jstr(m.get_content()))]),
                        };
                        let fn_resp_part: Value = json_obj(vec![(
                            JKEY_FUNCTION_RESPONSE,
                            json_obj(vec![
                                (JKEY_NAME, jstr(m.get_tool_name())),
                                (JKEY_RESPONSE, resp_val),
                            ]),
                        )]);
                        let merged: bool = if let Some(prev) = contents.last_mut()
                            && prev.get(JKEY_ROLE).and_then(|v: &Value| v.as_str())
                                == Some(JVAL_USER)
                            && let Some(parts) = prev
                                .get_mut(JKEY_PARTS)
                                .and_then(|v: &mut Value| v.as_array_mut())
                            && parts
                                .first()
                                .and_then(|p: &Value| p.get(JKEY_FUNCTION_RESPONSE))
                                .is_some()
                        {
                            parts.push(fn_resp_part.clone());
                            true
                        } else {
                            false
                        };
                        if !merged {
                            contents.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_PARTS, Value::Array(vec![fn_resp_part])),
                            ]));
                        }
                    }
                }
            }
            let fn_decls: Vec<Value> = tools
                .iter()
                .filter_map(|t: &Value| {
                    let f: &Value = t.get(JKEY_FUNCTION)?;
                    Some(json_obj(vec![
                        (JKEY_NAME, f.get(JKEY_NAME).cloned().unwrap_or(Value::Null)),
                        (
                            JKEY_DESCRIPTION,
                            f.get(JKEY_DESCRIPTION).cloned().unwrap_or(Value::Null),
                        ),
                        (
                            JKEY_PARAMETERS,
                            f.get(JKEY_PARAMETERS).cloned().unwrap_or(Value::Null),
                        ),
                    ]))
                })
                .collect();
            let tool_wrapper: Value =
                json_obj(vec![(JKEY_FUNCTION_DECLARATIONS, Value::Array(fn_decls))]);
            let gen_cfg: Value = json_obj(vec![
                (JKEY_MAX_OUTPUT_TOKENS_CAMEL, Value::from(max_tokens)),
                (JKEY_TEMPERATURE, Value::from(profile.get_temperature())),
            ]);
            let mut body_entries: Vec<(&str, Value)> = vec![
                (JKEY_CONTENTS, Value::Array(contents)),
                (JKEY_TOOLS, Value::Array(vec![tool_wrapper])),
                (JKEY_GENERATION_CONFIG, gen_cfg),
            ];
            if !sys_parts.is_empty() {
                let sys_part: Value = json_obj(vec![(JKEY_TEXT, jstr(&sys_parts.join("\n\n")))]);
                body_entries.push((
                    JKEY_SYSTEM_INSTRUCTION,
                    json_obj(vec![(JKEY_PARTS, Value::Array(vec![sys_part]))]),
                ));
            }
            let gemini_url: String = if request_stream {
                format!(
                    "{base}/models/{}:streamGenerateContent?alt=sse",
                    profile.get_model_id()
                )
            } else {
                format!("{base}/models/{}:generateContent", profile.get_model_id())
            };
            (gemini_url, json_obj(body_entries))
        }
    };
    if request_stream
        && !matches!(
            profile.get_wire_api(),
            ProviderWireApi::GeminiGenerateContent
        )
        && let Some(obj) = payload.as_object_mut()
    {
        let _: Option<Value> = obj.insert(JKEY_STREAM.to_string(), Value::Bool(true));
        if profile.get_wire_api() == ProviderWireApi::OpenAiChat {
            let _: Option<Value> = obj.insert(
                JKEY_STREAM_OPTIONS.to_string(),
                json_obj(vec![(JKEY_INCLUDE_USAGE, Value::Bool(true))]),
            );
        }
    }
    (url, payload)
}

/// Normalizes raw execution trace spans into panic-free relative timeline windows within `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `Vec<(String, f32, DynamicTone)>` - Ordered tuples of `(span_name, duration_ms, tone)`.
/// - `f32` - Total elapsed turn duration in milliseconds.
///
/// # Returns
///
/// - `Vec<DynamicTraceSpan>` - Clamped trace spans guaranteed never to violate `min <= max` floating-point bounds.
#[must_use]
pub fn build_normalized_trace_spans(
    raw_spans: Vec<(String, f32, DynamicTone)>,
    total_ms: f32,
) -> Vec<DynamicTraceSpan> {
    let safe_total: f32 = if total_ms.is_finite() && total_ms > 0.01 {
        total_ms
    } else {
        0.01
    };
    let mut offset_acc: f32 = 0.0;
    let mut spans: Vec<DynamicTraceSpan> = Vec::with_capacity(raw_spans.len());
    for (name, raw_dur_ms, tone) in raw_spans.into_iter() {
        let dur_ms: f32 = if raw_dur_ms.is_finite() && raw_dur_ms >= 0.0 {
            raw_dur_ms
        } else {
            0.0
        };
        let raw_offset: f32 = if offset_acc.is_finite() {
            offset_acc / safe_total
        } else {
            0.0
        };
        let rel_offset: f32 = raw_offset.clamp(0.0, 0.98);
        let max_width: f32 = (1.0 - rel_offset).max(0.001);
        let min_width: f32 = 0.01_f32.min(max_width);
        let raw_width: f32 = dur_ms / safe_total;
        let rel_width: f32 = if raw_width.is_finite() {
            raw_width.clamp(min_width, max_width)
        } else {
            min_width
        };
        offset_acc += dur_ms;
        spans.push(DynamicTraceSpan::new(
            name, dur_ms, rel_offset, rel_width, tone,
        ));
    }
    spans
}

/// Performs one HTTP turn against `profile` using `http-request` with SSE payload parsing and automatic JSON fallback.
///
/// # Arguments
///
/// - `&HttpClient` - Configured `http-request` HTTP client.
/// - `&ModelProviderProfile` - Active provider profile.
/// - `&str` - Resolved API key secret.
/// - `&[LlmChatMessage]` - Conversation history payload.
/// - `&[Value]` - Tool schema declarations.
/// - `(bool, &AtomicBool)` - Tuple of `(request_stream, cancel_flag)`.
/// - `&mut DeltaFn` - Live delta callback invoked with incoming Markdown text chunks.
///
/// # Returns
///
/// - `Result<(String, Vec<LlmToolCall>, u32, u32), String>` - Assistant text, requested tool calls, prompt tokens, and completion tokens.
#[cfg(not(target_arch = "wasm32"))]
fn call_provider_once_streaming<DeltaFn>(
    client: &HttpClient,
    profile: &ModelProviderProfile,
    resolved_key: &str,
    messages: &[LlmChatMessage],
    tools: &[Value],
    stream_ctrl: (bool, &AtomicBool),
    on_delta: &mut DeltaFn,
) -> Result<(String, Vec<LlmToolCall>, u32, u32), String>
where
    DeltaFn: FnMut(&str),
{
    let (request_stream, cancel_flag): (bool, &AtomicBool) = stream_ctrl;
    let (url, payload): (String, Value) =
        build_provider_request_payload(profile, messages, tools, request_stream);
    let req_bytes: Vec<u8> =
        to_vec(&payload).map_err(|err: Error| format!("encode LLM payload failed: {err}"))?;
    let mut req: RequestBuilder = client.post(&url);
    apply_request_headers(&mut req, profile, resolved_key, true);
    let _: &mut RequestBuilder = req.body(req_bytes);
    let resp: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("HTTP POST `{url}` failed: {err}"))?;
    let status: usize = resp.get_status_code();
    let content_type: String = resp.content_type().unwrap_or("").to_ascii_lowercase();
    if !(200..300).contains(&status) {
        let text_body: String = resp.text();
        let snippet: String = text_body.chars().take(360).collect();
        return Err(format!("Upstream HTTP {status} from `{url}`: {snippet}"));
    }
    let raw_bytes: &[u8] = resp.bytes();
    if content_type.contains(MIME_EVENT_STREAM) {
        let cursor: io::Cursor<&[u8]> = io::Cursor::new(raw_bytes);
        return read_provider_sse_stream(profile.get_wire_api(), cursor, cancel_flag, on_delta);
    }
    let text_body: String = resp.text();
    let trimmed_body: &str = text_body.trim_start();
    if trimmed_body.starts_with(SSE_DATA_PREFIX) || trimmed_body.starts_with(SSE_EVENT_PREFIX) {
        let cursor: io::Cursor<&[u8]> = io::Cursor::new(raw_bytes);
        return read_provider_sse_stream(profile.get_wire_api(), cursor, cancel_flag, on_delta);
    }
    let parsed: Value = from_str::<Value>(&text_body)
        .map_err(|err: Error| format!("invalid JSON response from `{url}`: {err}"))?;
    let result: (String, Vec<LlmToolCall>, u32, u32) = match profile.get_wire_api() {
        ProviderWireApi::OpenAiChat => parse_openai_chat_response(&parsed),
        ProviderWireApi::OpenAiResponses => parse_openai_responses_payload(&parsed),
        ProviderWireApi::AnthropicMessages => parse_anthropic_response(&parsed),
        ProviderWireApi::GeminiGenerateContent => parse_gemini_response(&parsed),
    };
    if !result.0.is_empty() {
        on_delta(result.0.as_str());
    }
    Ok(result)
}

/// Runs a complete multi-turn agentic LLM turn with active plugin tool schemas, optional user persona, live SSE streaming, and plugin tool dispatch.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `(&[PluginToolSpec], Option<&str>)` - Tuple of `(active_plugin_tools, optional_custom_system_persona)`.
/// - `&AtomicBool` - Cancellation flag checked between SSE chunks and tool steps.
/// - `EventFn` - Live streaming event callback receiving incremental Markdown deltas and tool status.
/// - `PluginFn` - Callback routing non-core tool calls to active plugins.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, pending approvals, and mutation flag.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_agent_turn_streaming_with_plugins<EventFn, PluginFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    plugin_context: (&[PluginToolSpec], Option<&str>),
    cancel_flag: &AtomicBool,
    mut on_event: EventFn,
    mut plugin_dispatch: PluginFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    let (plugin_tools, custom_system_persona): (&[PluginToolSpec], Option<&str>) = plugin_context;
    profile.validate()?;
    let resolved_key: String = resolve_profile_api_key(profile);
    let client: HttpClient = build_llm_http_client(LLM_HTTP_TIMEOUT_SECS);
    let tools: Vec<Value> = build_agent_tool_schemas_with_plugins(plugin_tools);
    let mut convo: Vec<LlmChatMessage> = Vec::with_capacity(history.len() + 8);
    let sys_msgs: Vec<LlmChatMessage> =
        compose_system_context_messages(engine, custom_system_persona);
    let sys_len: usize = sys_msgs.len();
    convo.extend(sys_msgs);
    convo.extend(history.iter().cloned());
    let turn_start: Instant = Instant::now();
    let mut total_prompt: u32 = 0;
    let mut total_comp: u32 = 0;
    let mut total_tools: usize = 0;
    let mut workspace_mutated: bool = false;
    let mut raw_spans: Vec<(String, f32, DynamicTone)> = Vec::new();
    let mut pending_approvals: Vec<LlmPendingApproval> = Vec::new();
    let mut suspended_convo: Vec<LlmChatMessage> = Vec::new();
    let mut final_text: String = String::new();
    for step_idx in 0..MAX_AGENT_TOOL_STEPS {
        if cancel_flag.load(Ordering::Acquire) {
            break;
        }
        let step_start: Instant = Instant::now();
        let mut step_emitted: bool = false;
        let (text, calls, p_tok, c_tok): (String, Vec<LlmToolCall>, u32, u32) =
            call_provider_once_streaming(
                &client,
                profile,
                &resolved_key,
                &convo,
                &tools,
                (true, cancel_flag),
                &mut |chunk: &str| {
                    if !step_emitted && step_idx > 0 && !final_text.is_empty() {
                        on_event(LlmStreamEvent::Delta("\n\n".to_string()));
                    }
                    step_emitted = true;
                    on_event(LlmStreamEvent::Delta(chunk.to_string()));
                },
            )?;
        let step_ms: f32 = step_start.elapsed().as_secs_f32() * 1000.0;
        total_prompt = total_prompt.saturating_add(p_tok);
        total_comp = total_comp.saturating_add(c_tok);
        raw_spans.push((
            format!("llm.step.{} ({})", step_idx + 1, profile.get_model_id()),
            step_ms,
            DynamicTone::Primary,
        ));
        if calls.is_empty() || cancel_flag.load(Ordering::Acquire) {
            if !final_text.is_empty() && !text.is_empty() && step_idx > 0 {
                final_text.push_str("\n\n");
                final_text.push_str(&text);
            } else if !text.is_empty() {
                final_text = text;
            }
            break;
        }
        if !text.is_empty() {
            if !final_text.is_empty() {
                final_text.push_str("\n\n");
            }
            final_text.push_str(&text);
        }
        let mut assistant_msg: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Assistant, text.clone());
        assistant_msg.set_tool_calls(calls.clone());
        convo.push(assistant_msg);
        let mut step_paused_for_approval: bool = false;
        for call in calls.iter() {
            if cancel_flag.load(Ordering::Acquire) {
                break;
            }
            on_event(LlmStreamEvent::ToolStarted(call.get_name().clone()));
            let tool_start: Instant = Instant::now();
            let (tool_json, mutated, maybe_approval): (String, bool, Option<LlmPendingApproval>) =
                execute_agent_tool_call_with_plugin(engine, call, &mut plugin_dispatch);
            let tool_ms: f32 = tool_start.elapsed().as_secs_f32() * 1000.0;
            if mutated {
                workspace_mutated = true;
            }
            if let Some(mut approval) = maybe_approval {
                approval.set_tool_call_id(call.get_call_id().clone());
                approval.set_tool_name(call.get_name().clone());
                pending_approvals.push(approval);
                step_paused_for_approval = true;
                raw_spans.push((
                    format!("tool.{} (awaiting approval)", call.get_name()),
                    tool_ms,
                    DynamicTone::Warning,
                ));
                continue;
            }
            total_tools += 1;
            raw_spans.push((
                format!("tool.{}", call.get_name()),
                tool_ms,
                DynamicTone::Success,
            ));
            let mut tool_msg: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Tool, tool_json);
            tool_msg.set_tool_call_id(call.get_call_id().clone());
            tool_msg.set_tool_name(call.get_name().clone());
            convo.push(tool_msg);
        }
        if step_paused_for_approval {
            suspended_convo = convo.get(sys_len..).unwrap_or(&[]).to_vec();
            break;
        }
    }
    let total_ms: f32 = (turn_start.elapsed().as_secs_f32() * 1000.0).max(0.01);
    let spans: Vec<DynamicTraceSpan> = build_normalized_trace_spans(raw_spans, total_ms);
    let mut result: LlmAgentTurnResult = LlmAgentTurnResult::new(
        final_text,
        profile.get_model_id().clone(),
        total_tools,
        turn_start.elapsed().as_millis() as u64,
        total_prompt,
        total_comp,
    );
    result.set_trace_spans(spans);
    result.set_pending_approvals(pending_approvals);
    result.set_workspace_mutated(workspace_mutated);
    result.set_suspended_convo(suspended_convo);
    Ok(result)
}

/// WebAssembly stub returning an unsupported error for native plugin-enabled streaming LLM execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
/// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
/// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
/// - `(&[PluginToolSpec], Option<&str>)` - Plugin tool schemas and optional persona (unused on WebAssembly).
/// - `&AtomicBool` - Cancellation flag (unused on WebAssembly).
/// - `EventFn` - Streaming event callback (unused on WebAssembly).
/// - `PluginFn` - Plugin tool dispatch callback (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub fn run_agent_turn_streaming_with_plugins<EventFn, PluginFn>(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
    _plugin_context: (&[PluginToolSpec], Option<&str>),
    _cancel_flag: &AtomicBool,
    _on_event: EventFn,
    _plugin_dispatch: PluginFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// Runs a streaming multi-turn LLM turn wired directly to a [`PluginRegistry`] for active tool schemas and O(1) plugin tool dispatch.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing core workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `&mut PluginRegistry` - Active microkernel plugin registry supplying enabled tools and dispatch.
/// - `Option<&str>` - Optional user-authored custom system persona (`UserPreferences::custom_system_persona`).
/// - `&AtomicBool` - Cancellation flag checked between SSE chunks and tool steps.
/// - `EventFn` - Live streaming event callback receiving incremental Markdown deltas and tool status.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, pending approvals, and mutation flag.
pub fn run_agent_turn_streaming_with_registry<EventFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    registry: &mut PluginRegistry,
    custom_system_persona: Option<&str>,
    cancel_flag: &AtomicBool,
    on_event: EventFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
{
    let plugin_tools: Vec<PluginToolSpec> = registry
        .active_tools()
        .into_iter()
        .map(|(_, spec): (String, PluginToolSpec)| spec)
        .collect();
    run_agent_turn_streaming_with_plugins(
        engine,
        profile,
        history,
        (&plugin_tools, custom_system_persona),
        cancel_flag,
        on_event,
        |req: &PluginToolCallRequest| registry.dispatch_tool_call(req),
    )
}

/// Runs a complete multi-turn agentic LLM turn against `profile` with live SSE Markdown streaming and tool execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `&AtomicBool` - Cancellation flag checked between SSE chunks and tool steps.
/// - `EventFn` - Live streaming event callback receiving incremental Markdown deltas and tool status.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, pending approvals, and mutation flag.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_agent_turn_streaming<EventFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    cancel_flag: &AtomicBool,
    on_event: EventFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
{
    run_agent_turn_streaming_with_plugins(
        engine,
        profile,
        history,
        (&[], None),
        cancel_flag,
        on_event,
        |_: &PluginToolCallRequest| None,
    )
}

/// Runs a complete multi-turn agentic LLM turn against `profile`, executing real workspace tools under active Permission/YOLO rules with strictly zero built-in system prompts.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, tool trace spans, and mutation flag.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_agent_turn(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
) -> Result<LlmAgentTurnResult, String> {
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    run_agent_turn_streaming(
        engine,
        profile,
        history,
        &cancel_flag,
        |_: LlmStreamEvent| {},
    )
}

/// WebAssembly stub returning an unsupported error for native streaming LLM execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
/// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
/// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
/// - `&AtomicBool` - Cancellation flag (unused on WebAssembly).
/// - `EventFn` - Streaming event callback (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub fn run_agent_turn_streaming<EventFn>(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
    _cancel_flag: &AtomicBool,
    _on_event: EventFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
{
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// WebAssembly stub returning an unsupported error for native multi-turn LLM execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
/// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
/// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub fn run_agent_turn(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
) -> Result<LlmAgentTurnResult, String> {
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}
